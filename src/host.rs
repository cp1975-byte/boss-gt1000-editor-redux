//! The window on Linux: GTK, with the interface and the tone shop in WebKit views.

use crate::ffi::{cs, text, GError, Geometry, Gtk, Ptr, Rect, SourceFn, WebKit};
use crate::calls::*;
use crate::files;
use crate::ir::Way;
use serde_json::Value;
use std::cell::Cell;
use std::ffi::{c_char, c_int, c_uint};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::{Mutex, OnceLock};

/// Frames drawn before `--screenshot` takes its picture, and the time between them.
const SHOT_FRAMES: u32 = 120;
const SHOT_TICK_MS: u32 = 30;
/// Ticks `--screenshot` waits for the interface to start before it takes the picture anyway.
const SHOT_PATIENCE: u32 = 1000;

/// The accept button's answer from GTK's file dialogs.
const ACCEPT: c_int = -3;

pub struct Host {
    gtk: Gtk,
    wk: WebKit,
    window: Ptr,
    view: Ptr,
    shop: Ptr,
    calls: Calls,
    config: PathBuf,
    started: Cell<bool>,
    leaving: Cell<bool>,
    shop_failed: Cell<bool>,
    shot: Option<PathBuf>,
    frames: Cell<u32>,
    waited: Cell<u32>,
    status: Cell<i32>,
}
// Only the GTK thread touches the host; other threads go through `QUEUE`.
unsafe impl Send for Host {}
unsafe impl Sync for Host {}

static HOST: OnceLock<Host> = OnceLock::new();
static QUEUE: Mutex<Vec<String>> = Mutex::new(Vec::new());
static WAKE: OnceLock<unsafe extern "C" fn(SourceFn, Ptr) -> c_uint> = OnceLock::new();

fn host() -> &'static Host {
    HOST.get().expect("host not started")
}

/// Runs `f` on the GTK thread soon. Callable from any thread.
fn soon(f: SourceFn, data: Ptr) {
    if let Some(wake) = WAKE.get() {
        unsafe { wake(f, data) };
    }
}

/// Queues an event for the interface. Callable from any thread; order is kept.
pub fn emit(parts: &[&str]) {
    let mut queue = QUEUE.lock().unwrap();
    queue.push(parts.join("\x0c"));
    if queue.len() == 1 {
        soon(deliver, null_mut());
    }
}

unsafe extern "C" fn deliver(_: Ptr) -> c_int {
    let h = host();
    // Events wait until the interface says it listens.
    if h.started.get() {
        let events = std::mem::take(&mut *QUEUE.lock().unwrap());
        if !events.is_empty() {
            h.run(h.view, &dispatch(&events));
        }
    }
    0
}

impl Host {
    unsafe fn run(&self, view: Ptr, script: &str) {
        let source = script.as_ptr() as *const c_char;
        (self.wk.webkit_web_view_evaluate_javascript)(view, source, script.len() as isize, null(), null(), null_mut(), null_mut(), null_mut());
    }

    unsafe fn file_uri(&self, path: &str) -> String {
        let p = (self.gtk.g_filename_to_uri)(cs(path).as_ptr(), null(), null_mut());
        let uri = text(p);
        (self.gtk.g_free)(p as Ptr);
        uri
    }

    unsafe fn save_place(&self) {
        let g = &self.gtk;
        let (mut x, mut y, mut w, mut h) = (0, 0, 0, 0);
        (g.gtk_window_get_position)(self.window, &mut x, &mut y);
        (g.gtk_window_get_size)(self.window, &mut w, &mut h);
        save_place(&self.config, (x, y), (w, h), (g.gtk_window_is_maximized)(self.window) != 0);
    }

    /// Shows the open or save dialog; nothing when the person cancels.
    unsafe fn choose(&self, task: &Task) -> Option<PathBuf> {
        let g = &self.gtk;
        let (save, types) = match task {
            Task::Open(types) => (false, types.clone()),
            Task::Save(_, ext) => (true, vec![ext.clone()]),
        };
        let title = cs(if save { "Save as" } else { "Open" });
        let d = (g.gtk_file_chooser_native_new)(title.as_ptr(), self.window, save as c_int, null(), null());
        add_filter(g, d, &types);
        let memory = self.config.join("last-folder");
        let last = std::fs::read_to_string(&memory).ok().filter(|p| Path::new(p).is_dir());
        if let Some(p) = last.map(PathBuf::from).or_else(|| self.folder("documents")) {
            (g.gtk_file_chooser_set_current_folder)(d, cs(&p.to_string_lossy()).as_ptr());
        }
        if let Task::Save(name, ext) = task {
            let name = files::with_extension(&name.replace('/', "-"), ext);
            (g.gtk_file_chooser_set_current_name)(d, cs(&name).as_ptr());
            (g.gtk_file_chooser_set_do_overwrite_confirmation)(d, 1);
        }
        let mut chosen = picked(g, d);
        if let Some(dir) = chosen.as_ref().and_then(|c| c.parent()) {
            let _ = files::replace(&memory, dir.to_string_lossy().as_bytes());
        }
        if chosen.as_ref().is_some_and(|p| is_recording(task, p)) {
            match self.ask_how_to_convert() {
                Some(way) => *self.calls.way.lock().unwrap() = way,
                None => chosen = None,
            }
        }
        chosen
    }

    /// How to convert a recording; nothing when the person closed the question.
    unsafe fn ask_how_to_convert(&self) -> Option<Way> {
        const ORIGINAL: c_int = 1;
        const CLOSER: c_int = 2;
        const EARLY_CLOSER: c_int = 3;
        const SILENT: c_int = 4;
        const LONG_ECHOES: c_int = 5;
        let g = &self.gtk;
        let d = (g.gtk_dialog_new)();
        (g.gtk_window_set_title)(d, c"Convert IR".as_ptr());
        (g.gtk_window_set_transient_for)(d, self.window);
        (g.gtk_window_set_modal)(d, 1);
        (g.gtk_window_set_resizable)(d, 0);
        let words = cs(&format!("{WAYS}\n{EARLY}\n{SILENCE}\n{LONG}"));
        let label = (g.gtk_label_new)(words.as_ptr());
        (g.gtk_container_set_border_width)((g.gtk_dialog_get_content_area)(d), 18);
        (g.gtk_container_add)((g.gtk_dialog_get_content_area)(d), label);
        (g.gtk_dialog_add_button)(d, c"Up to 20 ms".as_ptr(), LONG_ECHOES);
        (g.gtk_dialog_add_button)(d, c"Keep the silence".as_ptr(), SILENT);
        (g.gtk_dialog_add_button)(d, c"Closer 0.4".as_ptr(), EARLY_CLOSER);
        (g.gtk_dialog_add_button)(d, c"Like the original".as_ptr(), ORIGINAL);
        (g.gtk_dialog_add_button)(d, c"Closer".as_ptr(), CLOSER);
        (g.gtk_dialog_set_default_response)(d, CLOSER);
        (g.gtk_widget_show_all)(d);
        let answer = (g.gtk_dialog_run)(d);
        (g.gtk_widget_destroy)(d);
        match answer {
            ORIGINAL => Some(Way::Original),
            CLOSER => Some(Way::Closer),
            EARLY_CLOSER => Some(Way::EarlyCloser),
            SILENT => Some(Way::KeepSilence),
            LONG_ECHOES => Some(Way::Long),
            _ => None,
        }
    }
}

impl Shell for Host {
    fn listen(&self, on: bool) {
        self.started.set(on);
        soon(deliver, null_mut());
    }

    fn leave(&self) {
        soon(leave, null_mut());
    }

    fn open_outside(&self, what: &str) {
        unsafe {
            let uri = if is_web(what) { what.to_string() } else { self.file_uri(what) };
            if !uri.is_empty() {
                (self.gtk.g_app_info_launch_default_for_uri)(cs(&uri).as_ptr(), null_mut(), null_mut());
            }
        }
    }

    fn folder(&self, which: &str) -> Option<PathBuf> {
        let number = match which {
            "documents" => 1,
            "downloads" => 2,
            "music" => 3,
            "pictures" => 4,
            "movies" => 7,
            _ => return None,
        };
        let path = unsafe { text((self.gtk.g_get_user_special_dir)(number)) };
        (!path.is_empty()).then(|| path.into())
    }

    fn ask_for_file(&self, task: Task) {
        soon(run_task, Box::into_raw(Box::new(task)) as Ptr);
    }

    fn shop(&self, order: Shop) {
        let (g, shop) = (&self.gtk, self.shop);
        unsafe {
            match order {
                Shop::Place { x, y, width, height } => {
                    (g.gtk_widget_set_margin_start)(shop, x);
                    (g.gtk_widget_set_margin_top)(shop, y);
                    (g.gtk_widget_set_size_request)(shop, width, height);
                }
                Shop::Show => (g.gtk_widget_show)(shop),
                Shop::Hide => (g.gtk_widget_hide)(shop),
                Shop::Open(uri) => (self.wk.webkit_web_view_load_uri)(shop, cs(&uri).as_ptr()),
                Shop::Run(script) => self.run(shop, &script),
            }
        }
    }
}

unsafe fn add_filter(g: &Gtk, dialog: Ptr, types: &[String]) {
    let types = plain_types(types);
    if types.is_empty() {
        return;
    }
    let f = (g.gtk_file_filter_new)();
    let label = types.iter().map(|t| format!("*.{t}")).collect::<Vec<_>>().join(", ");
    (g.gtk_file_filter_set_name)(f, cs(&label).as_ptr());
    for t in types {
        let mut pattern = String::from("*.");
        for c in t.chars() {
            if c.is_ascii_alphabetic() {
                pattern.push_str(&format!("[{}{}]", c.to_ascii_lowercase(), c.to_ascii_uppercase()));
            } else {
                pattern.push(c);
            }
        }
        (g.gtk_file_filter_add_pattern)(f, cs(&pattern).as_ptr());
    }
    (g.gtk_file_chooser_add_filter)(dialog, f);
}

/// Runs a file dialog and lets go of it.
unsafe fn picked(g: &Gtk, dialog: Ptr) -> Option<PathBuf> {
    let mut chosen = None;
    if (g.gtk_native_dialog_run)(dialog) == ACCEPT {
        let p = (g.gtk_file_chooser_get_filename)(dialog);
        if !p.is_null() {
            chosen = Some(PathBuf::from(text(p)));
            (g.g_free)(p as Ptr);
        }
    }
    (g.g_object_unref)(dialog);
    chosen
}

unsafe extern "C" fn run_task(data: Ptr) -> c_int {
    let task = Box::from_raw(data as *mut Task);
    chosen(&task, host().choose(&task));
    0
}

unsafe extern "C" fn leave(_: Ptr) -> c_int {
    let h = host();
    h.save_place();
    h.calls.close();
    (h.gtk.gtk_main_quit)();
    0
}

unsafe extern "C" fn on_close(_: Ptr, _: Ptr, _: Ptr) -> c_int {
    let h = host();
    if h.started.get() && !h.leaving.replace(true) {
        // The interface tells the unit it is leaving, then asks to exit half a second later.
        emit(&["app", "command", "exit", ""]);
        (h.gtk.g_timeout_add)(3000, leave, null_mut());
    } else {
        leave(null_mut());
    }
    1
}

unsafe extern "C" fn on_dialog(_: Ptr, dialog: Ptr, _: Ptr) -> c_int {
    const PROMPT: c_int = 2;
    let h = host();
    if (h.wk.webkit_script_dialog_get_dialog_type)(dialog) != PROMPT {
        return 0;
    }
    let request = text((h.wk.webkit_script_dialog_get_message)(dialog));
    if !request.starts_with("$$") {
        return 0;
    }
    let reply = h.calls.answer(h, &request);
    (h.wk.webkit_script_dialog_prompt_set_text)(dialog, cs(&reply).as_ptr());
    1
}

unsafe extern "C" fn on_title(view: Ptr, _: Ptr, _: Ptr) {
    let h = host();
    (h.gtk.gtk_window_set_title)(h.window, cs(&text((h.wk.webkit_web_view_get_title)(view))).as_ptr());
}

/// Web addresses never replace the interface, and new windows of the shop stay in the shop
/// when they belong to it.
unsafe extern "C" fn on_policy(view: Ptr, decision: Ptr, kind: c_int, _: Ptr) -> c_int {
    const NAVIGATE: c_int = 0;
    const NEW_WINDOW: c_int = 1;
    let h = host();
    if kind != NAVIGATE && kind != NEW_WINDOW {
        return 0;
    }
    let action = (h.wk.webkit_navigation_policy_decision_get_navigation_action)(decision);
    let uri = text((h.wk.webkit_uri_request_get_uri)((h.wk.webkit_navigation_action_get_request)(action)));
    if view == h.shop {
        if kind == NAVIGATE {
            return 0;
        }
        if belongs_to_shop(&uri) {
            (h.wk.webkit_web_view_load_uri)(view, cs(&uri).as_ptr());
        } else if is_web(&uri) {
            h.open_outside(&uri);
        }
    } else {
        if !is_web(&uri) {
            return 0;
        }
        h.open_outside(&uri);
    }
    (h.wk.webkit_policy_decision_ignore)(decision);
    1
}

unsafe extern "C" fn on_shop_load(_: Ptr, event: c_int, _: Ptr) {
    const STARTED: c_int = 0;
    const FINISHED: c_int = 3;
    let h = host();
    if event == STARTED {
        h.shop_failed.set(false);
    } else if event == FINISHED && !h.shop_failed.get() {
        shop_notice(PAGE_LOADED);
    }
}

unsafe extern "C" fn on_shop_failed(_: Ptr, _: c_int, uri: *const c_char, error: *const GError, _: Ptr) -> c_int {
    const CANCELLED: c_int = 302;
    const G_IO_TIMED_OUT: c_int = 24;
    let h = host();
    let (domain, code) = (text((h.gtk.g_quark_to_string)((*error).domain)), (*error).code);
    h.shop_failed.set(true);
    // A page that another one replaced, or one handed to the browser, isn't a failure.
    if domain.to_lowercase().contains("policy") || domain.to_lowercase().contains("webkit") && code == CANCELLED {
        return 1;
    }
    eprintln!("shop: {} ({domain} {code}) {}", text((*error).message), text(uri));
    shop_notice(match domain.as_str() {
        "g-io-error-quark" if code == G_IO_TIMED_OUT => TIMED_OUT,
        "g-tls-error-quark" => UNKNOWN_ERROR,
        _ => NO_CONNECTION,
    });
    1
}

unsafe extern "C" fn on_shop_message(_: Ptr, result: Ptr, _: Ptr) {
    let h = host();
    let p = (h.wk.jsc_value_to_string)((h.wk.webkit_javascript_result_get_js_value)(result));
    emit(&["btx", "onSendMsgToBTS", &text(p)]);
    (h.gtk.g_free)(p as Ptr);
}

/// The computer woke up: the unit has to be connected again, as on Windows.
unsafe extern "C" fn on_sleep(_: Ptr, _: *const c_char, _: *const c_char, _: *const c_char, _: *const c_char, args: Ptr, _: Ptr) {
    let h = host();
    let v = (h.gtk.g_variant_get_child_value)(args, 0);
    let going_to_sleep = (h.gtk.g_variant_get_boolean)(v) != 0;
    (h.gtk.g_variant_unref)(v);
    if !going_to_sleep {
        emit(&["app", "command", "wakeup", ""]);
    }
}

/// Counts frames for `--screenshot`, then saves the window's picture and leaves as usual.
unsafe extern "C" fn on_tick(_: Ptr) -> c_int {
    let h = host();
    if !h.started.get() && h.waited.get() < SHOT_PATIENCE {
        h.waited.set(h.waited.get() + 1);
        return 1;
    }
    h.frames.set(h.frames.get() + 1);
    let test = test_run();
    if let (70, Some((script, _))) = (h.frames.get(), &test) {
        h.run(h.view, script);
    }
    if h.frames.get() < test.map_or(SHOT_FRAMES, |(_, frames)| frames) {
        return 1;
    }
    let (g, path) = (&h.gtk, h.shot.as_ref().unwrap());
    let win = (g.gtk_widget_get_window)(h.window);
    let picture = (g.gdk_pixbuf_get_from_window)(win, 0, 0, (g.gdk_window_get_width)(win), (g.gdk_window_get_height)(win));
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let file = cs(&path.to_string_lossy());
    let saved = !picture.is_null() && (g.gdk_pixbuf_savev)(picture, file.as_ptr(), c"png".as_ptr(), null_mut(), null_mut(), null_mut()) != 0;
    if !saved {
        eprintln!("couldn't save the picture of the window");
        h.status.set(1);
    }
    on_close(null_mut(), null_mut(), null_mut());
    0
}

unsafe extern "C" fn present(_: Ptr) -> c_int {
    let h = host();
    (h.gtk.gtk_window_present)(h.window);
    0
}

/// Shows the window; another start of the program calls this instead of opening twice.
pub fn bring_to_front() {
    if HOST.get().is_some() {
        soon(present, null_mut());
    }
}

/// Asks where the installed Windows program is.
pub fn ask_for_program(Screen(g, _): &Screen, reason: &str) -> Option<PathBuf> {
    unsafe {
        let title = cs(&format!("{reason} Choose the GT-1000 editor for Windows: the .zip downloaded from BOSS, its installer or the installed .exe"));
        let d = (g.gtk_file_chooser_native_new)(title.as_ptr(), null_mut(), 0, null(), null());
        add_filter(g, d, &["zip".into(), "exe".into()]);
        picked(g, d)
    }
}

unsafe fn turn(g: &Gtk, settings: Ptr, property: &str, on: bool) {
    (g.g_object_set)(settings, cs(property).as_ptr(), on as c_int, null::<c_char>());
}

/// The view with the interface, marked so that it uses the synchronous host calls.
unsafe fn interface_view(g: &Gtk, wk: &WebKit) -> Ptr {
    let manager = (wk.webkit_user_content_manager_new)();
    let mark = (wk.webkit_user_script_new)(c"window.$$prompt = true;".as_ptr(), 0, 0, null(), null());
    (wk.webkit_user_content_manager_add_script)(manager, mark);
    const TOP_FRAME: c_int = 1;
    const AT_END: c_int = 1;
    let library = cs(BLOCK_LIBRARY);
    (wk.webkit_user_content_manager_add_script)(manager, (wk.webkit_user_script_new)(library.as_ptr(), TOP_FRAME, AT_END, null(), null()));
    let view = (wk.webkit_web_view_new_with_user_content_manager)(manager);
    let s = (wk.webkit_web_view_get_settings)(view);
    // The interface is local files that also ask the maker's servers for manuals and links.
    turn(g, s, "allow-file-access-from-file-urls", true);
    turn(g, s, "allow-universal-access-from-file-urls", true);
    turn(g, s, "disable-web-security", true);
    turn(g, s, "media-playback-requires-user-gesture", false);
    let debug = std::env::var_os("GT1000_REDUX_DEBUG").is_some();
    turn(g, s, "enable-developer-extras", debug);
    turn(g, s, "enable-write-console-messages-to-stdout", debug);
    // With "Chrome" in the name the interface uses Ctrl to pick several patches, as on Windows.
    let agent = text((wk.webkit_settings_get_user_agent)(s));
    (wk.webkit_settings_set_user_agent)(s, cs(&format!("{agent} Chrome/120.0 {HOST_MARK}")).as_ptr());
    view
}

/// The tone shop: its pages post messages the way they do inside the Windows program.
unsafe fn shop_view(g: &Gtk, wk: &WebKit, data: &Path) -> Ptr {
    let manager = (wk.webkit_user_content_manager_new)();
    let shim = c"window.chrome = window.chrome || {}; window.chrome.webview = { postMessage: function (m) { window.webkit.messageHandlers.shop.postMessage(typeof m === 'string' ? m : JSON.stringify(m)); } };";
    let sites = [cs(&format!("https://{SHOP}/*")), cs(&format!("https://*.{SHOP}/*"))];
    let allowed = [sites[0].as_ptr(), sites[1].as_ptr(), null()];
    (wk.webkit_user_content_manager_add_script)(manager, (wk.webkit_user_script_new)(shim.as_ptr(), 1, 0, allowed.as_ptr(), null()));
    connect(g, manager, "script-message-received::shop", on_shop_message as *const () as Ptr);
    (wk.webkit_user_content_manager_register_script_message_handler)(manager, c"shop".as_ptr());
    let shop = (wk.webkit_web_view_new_with_user_content_manager)(manager);
    let s = (wk.webkit_web_view_get_settings)(shop);
    let agent = text((wk.webkit_settings_get_user_agent)(s));
    (wk.webkit_settings_set_user_agent)(s, cs(&format!("{agent} {HOST_MARK}")).as_ptr());
    // Signing in lasts between starts.
    let cookies = (wk.webkit_web_context_get_cookie_manager)((wk.webkit_web_view_get_context)(shop));
    (wk.webkit_cookie_manager_set_persistent_storage)(cookies, cs(&data.join("cookies.sqlite").to_string_lossy()).as_ptr(), 1);
    shop
}

unsafe fn connect(g: &Gtk, object: Ptr, signal: &str, f: Ptr) {
    (g.g_signal_connect_data)(object, cs(signal).as_ptr(), f, null_mut(), null_mut(), 0);
}

unsafe fn place_window(g: &Gtk, window: Ptr, place: &Value) {
    let n = |k: &str| place[k].as_i64().map(|v| v as c_int);
    let mut area = Rect { x: 0, y: 0, width: WIDTH, height: HEIGHT };
    let monitor = (g.gdk_display_get_monitor_at_point)((g.gdk_display_get_default)(), n("x").unwrap_or(0), n("y").unwrap_or(0));
    if !monitor.is_null() {
        (g.gdk_monitor_get_workarea)(monitor, &mut area);
    }
    // On a smaller screen the window may shrink to fit it.
    let least = Geometry { min_width: WIDTH.min(area.width), min_height: HEIGHT.min(area.height), ..Default::default() };
    const MIN_SIZE: c_int = 2;
    (g.gtk_window_set_geometry_hints)(window, null_mut(), &least, MIN_SIZE);
    (g.gtk_window_set_default_size)(window, n("width").unwrap_or(0).max(least.min_width), n("height").unwrap_or(0).max(least.min_height));
    if let (Some(x), Some(y)) = (n("x"), n("y")) {
        (g.gtk_window_move)(window, x, y);
    }
    if place["maximized"] == true {
        (g.gtk_window_maximize)(window);
    }
}

/// What has to exist before any dialog or window does.
pub struct Screen(Gtk, WebKit);

pub fn prepare() -> Result<Screen, String> {
    let (gtk, wk) = (Gtk::load()?, WebKit::load()?);
    unsafe {
        (gtk.g_set_prgname)(c"boss-gt1000-editor-redux".as_ptr());
        if (gtk.gtk_init_check)(null_mut(), null_mut()) == 0 {
            return Err("There is no graphical desktop to open the window on.".into());
        }
    }
    Ok(Screen(gtk, wk))
}

pub fn run(Screen(gtk, wk): Screen, ui: &Path, data: &Path, config: PathBuf, shot: Option<PathBuf>) -> Result<i32, String> {
    const START: c_int = 1;
    unsafe {
        let view = interface_view(&gtk, &wk);
        let shop = shop_view(&gtk, &wk, data);
        let window = (gtk.gtk_window_new)(0);
        // Our own icon is there when a package installed it.
        let own = (gtk.gtk_icon_theme_has_icon)((gtk.gtk_icon_theme_get_default)(), c"boss-gt1000-editor-redux".as_ptr()) != 0;
        let icon = if own { c"boss-gt1000-editor-redux" } else { c"audio-x-generic" };
        (gtk.gtk_window_set_icon_name)(window, icon.as_ptr());
        let overlay = (gtk.gtk_overlay_new)();
        (gtk.gtk_container_add)(overlay, view);
        (gtk.gtk_overlay_add_overlay)(overlay, shop);
        (gtk.gtk_widget_set_halign)(shop, START);
        (gtk.gtk_widget_set_valign)(shop, START);
        (gtk.gtk_widget_set_no_show_all)(shop, 1);
        (gtk.gtk_container_add)(window, overlay);
        place_window(&gtk, window, &load_place(&config));
        let quiet = shot.is_some();
        if quiet {
            (gtk.gtk_window_set_focus_on_map)(window, 0);
        }

        let _ = WAKE.set(gtk.g_idle_add);
        let h = HOST.get_or_init(|| Host {
            gtk,
            wk,
            window,
            view,
            shop,
            calls: Calls::new(&config),
            config,
            started: Cell::new(false),
            leaving: Cell::new(false),
            shop_failed: Cell::new(false),
            shot,
            frames: Cell::new(0),
            waited: Cell::new(0),
            status: Cell::new(0),
        });

        let g = &h.gtk;
        connect(g, window, "delete-event", on_close as *const () as Ptr);
        connect(g, view, "script-dialog", on_dialog as *const () as Ptr);
        connect(g, view, "notify::title", on_title as *const () as Ptr);
        connect(g, view, "decide-policy", on_policy as *const () as Ptr);
        connect(g, shop, "decide-policy", on_policy as *const () as Ptr);
        connect(g, shop, "load-changed", on_shop_load as *const () as Ptr);
        connect(g, shop, "load-failed", on_shop_failed as *const () as Ptr);
        const SYSTEM_BUS: c_int = 1;
        let bus = (g.g_bus_get_sync)(SYSTEM_BUS, null_mut(), null_mut());
        if !bus.is_null() {
            (g.g_dbus_connection_signal_subscribe)(
                bus,
                c"org.freedesktop.login1".as_ptr(),
                c"org.freedesktop.login1.Manager".as_ptr(),
                c"PrepareForSleep".as_ptr(),
                c"/org/freedesktop/login1".as_ptr(),
                null(),
                0,
                on_sleep,
                null_mut(),
                null_mut(),
            );
        }

        let start = h.file_uri(&ui.join("index.html").to_string_lossy());
        (h.wk.webkit_web_view_load_uri)(view, cs(&start).as_ptr());
        (g.gtk_widget_show_all)(window);
        (g.gtk_widget_grab_focus)(view);
        if quiet {
            (g.g_timeout_add)(SHOT_TICK_MS, on_tick, null_mut());
        }
        (g.gtk_main)();
        Ok(h.status.get())
    }
}
