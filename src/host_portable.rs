//! The window on Windows and macOS: the interface and the tone shop in the system's own web
//! views. The interface is served to its view under a private address, and its calls to the
//! host are requests to that address that wait for the answer.

use crate::calls::*;
use crate::files;
use crate::ir::Way;
use serde_json::Value;
use std::borrow::Cow;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant, SystemTime};
use tao::dpi::{LogicalPosition, LogicalSize, PhysicalPosition};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy};
use tao::window::{Window, WindowBuilder};
use wry::http::{Request, Response};
use wry::{NewWindowResponse, PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};

const SCHEME: &str = "estudio";
const CALL: &str = "/$call";
/// Where the interface is, as the view knows it.
#[cfg(windows)]
const HERE: &str = "http://estudio.localhost";
#[cfg(not(windows))]
const HERE: &str = "estudio://localhost";

/// The browser the views say they are. With "Chrome" the interface uses Ctrl to pick several
/// patches; without it, Command.
#[cfg(windows)]
const AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36";
#[cfg(not(windows))]
const AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";

/// The interface calls the host through `prompt`, which must answer before it returns.
const BRIDGE: &str = r#"(function () {
    var ask = window.prompt;
    window.$$prompt = true;
    window.prompt = function (text) {
        if (String(text).slice(0, 2) !== '$$') return ask.apply(window, arguments);
        var call = new XMLHttpRequest();
        call.open('POST', '/$call?KEY', false);
        call.send(text);
        return call.responseText;
    };
})();"#;

/// The shop's pages post messages the way they do inside the original for Windows.
const SHOP_BRIDGE: &str = r#"(function () {
    if (window.chrome && window.chrome.webview) return;
    window.chrome = window.chrome || {};
    window.chrome.webview = { postMessage: function (m) { window.ipc.postMessage(typeof m === 'string' ? m : JSON.stringify(m)); } };
})();"#;

/// What has to happen on the window's own thread.
enum Act {
    Deliver,
    Close,
    Leave,
    Ask(Task),
    Shop(Shop),
    Title(String),
    Front,
}

static QUEUE: Mutex<Vec<String>> = Mutex::new(Vec::new());
static WAKE: OnceLock<Mutex<EventLoopProxy<Act>>> = OnceLock::new();

fn soon(act: Act) {
    if let Some(wake) = WAKE.get() {
        let _ = wake.lock().unwrap().send_event(act);
    }
}

/// Queues an event for the interface. Callable from any thread; order is kept.
pub fn emit(parts: &[&str]) {
    let mut queue = QUEUE.lock().unwrap();
    queue.push(parts.join("\x0c"));
    if queue.len() == 1 {
        soon(Act::Deliver);
    }
}

/// Shows the window; another start of the program calls this instead of opening twice.
pub fn bring_to_front() {
    soon(Act::Front);
}

/// Asks where the installed Windows program is.
pub fn ask_for_program(_: &Screen, reason: &str) -> Option<PathBuf> {
    let title = format!("{reason} Choose the GT-1000 editor for Windows: the .zip downloaded from BOSS, its installer or the installed .exe");
    // Some systems show no title on a file dialog, so it is said first.
    rfd::MessageDialog::new().set_title("Boss GT-1000 Editor Redux").set_description(&title).show();
    rfd::FileDialog::new().set_title(&title).add_filter("*.zip, *.exe", &["zip", "exe"]).pick_file()
}

/// Tells the person why the program can't go on.
#[cfg_attr(debug_assertions, allow(dead_code))]
pub fn complain(message: &str) {
    rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("Boss GT-1000 Editor Redux").set_description(message).show();
}

#[derive(Default)]
struct Live {
    started: AtomicBool,
}

impl Shell for Live {
    fn listen(&self, on: bool) {
        self.started.store(on, Relaxed);
        soon(Act::Deliver);
    }

    fn leave(&self) {
        soon(Act::Leave);
    }

    fn open_outside(&self, what: &str) {
        open_outside(what);
    }

    fn folder(&self, which: &str) -> Option<PathBuf> {
        match which {
            "documents" => dirs::document_dir(),
            "downloads" => dirs::download_dir(),
            "music" => dirs::audio_dir(),
            "pictures" => dirs::picture_dir(),
            "movies" => dirs::video_dir(),
            _ => None,
        }
    }

    fn ask_for_file(&self, task: Task) {
        soon(Act::Ask(task));
    }

    fn shop(&self, order: Shop) {
        soon(Act::Shop(order));
    }
}

fn open_outside(what: &str) {
    if what.is_empty() || !(is_web(what) || Path::new(what).exists()) {
        return;
    }
    let mut open = if cfg!(windows) {
        let mut c = std::process::Command::new("rundll32.exe");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else {
        std::process::Command::new("open")
    };
    if let Err(e) = open.arg(what).spawn() {
        eprintln!("couldn't open {what}: {e}");
    }
}

fn kind(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "html" | "htm" | "div" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

/// The file an address inside the interface stands for; nothing when it would leave the folder.
fn file_for(ui: &Path, address: &str) -> Option<PathBuf> {
    let name = decode(address.trim_start_matches('/'));
    let safe = name.split('/').all(|part| part != ".." && !part.contains(['\\', ':']));
    safe.then(|| ui.join(name)).filter(|p| p.is_file())
}

/// A secret for this run, from the system's randomness that seeds the standard hasher.
fn new_key() -> String {
    use std::hash::{BuildHasher, RandomState};
    (0..2).map(|i| format!("{:016x}", RandomState::new().hash_one(i))).collect()
}

/// Answers the interface's view: its calls, and its own files.
fn serve(calls: &Calls, live: &Live, ui: &Path, key: &str, request: Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    let reply = |status: u16, kind: &str, body: Vec<u8>| {
        Response::builder().status(status).header("Content-Type", kind).header("Cache-Control", "no-store").body(Cow::Owned(body)).unwrap()
    };
    let address = request.uri().path();
    if address == CALL {
        // Only the interface itself knows the key, not a page it might show.
        if request.uri().query() != Some(key) || request.method() != "POST" {
            return reply(403, "text/plain", Vec::new());
        }
        let answer = calls.answer(live, &String::from_utf8_lossy(request.body()));
        return reply(200, "text/plain; charset=utf-8", answer.into_bytes());
    }
    match file_for(ui, address).and_then(|p| Some((kind(&p), std::fs::read(&p).ok()?))) {
        Some((kind, body)) => reply(200, kind, body),
        None => reply(404, "text/plain", Vec::new()),
    }
}

fn interface_view(window: &Window, web: &mut WebContext, calls: Arc<Calls>, live: Arc<Live>, ui: PathBuf) -> wry::Result<WebView> {
    let key = new_key();
    let debug = cfg!(debug_assertions) && std::env::var_os("GT1000_REDUX_DEBUG").is_some();
    WebViewBuilder::new_with_web_context(web)
        .with_bounds(whole(window))
        .with_user_agent(format!("{AGENT} {HOST_MARK}"))
        .with_initialization_script_for_main_only(BRIDGE.replace("KEY", &key), true)
        .with_initialization_script_for_main_only(BLOCK_LIBRARY, true)
        .with_custom_protocol(SCHEME.into(), move |_, request| serve(&calls, &live, &ui, &key, request))
        .with_document_title_changed_handler(|title| soon(Act::Title(title)))
        // Web addresses never replace the interface.
        .with_navigation_handler(|uri| {
            if is_web(&uri) && !uri.starts_with(&format!("{HERE}/")) {
                open_outside(&uri);
                return false;
            }
            true
        })
        .with_new_window_req_handler(|uri, _| {
            if is_web(&uri) {
                open_outside(&uri);
            }
            NewWindowResponse::Deny
        })
        .with_background_throttling(wry::BackgroundThrottlingPolicy::Disabled)
        .with_accept_first_mouse(true)
        .with_autoplay(true)
        .with_clipboard(true)
        .with_devtools(debug)
        .with_url(format!("{SCHEME}://localhost/index.html"))
        .build_as_child(window)
}

fn shop_view(window: &Window, web: &mut WebContext) -> wry::Result<WebView> {
    WebViewBuilder::new_with_web_context(web)
        .with_bounds(whole(window))
        .with_visible(false)
        .with_focused(false)
        .with_user_agent(format!("{AGENT} {HOST_MARK}"))
        .with_initialization_script_for_main_only(SHOP_BRIDGE, true)
        .with_ipc_handler(|message| {
            if is_shop(&message.uri().to_string()) {
                emit(&["btx", "onSendMsgToBTS", message.body()]);
            }
        })
        .with_on_page_load_handler(|event, uri| {
            if matches!(event, PageLoadEvent::Finished) && is_web(&uri) {
                shop_notice(PAGE_LOADED);
            }
        })
        .with_new_window_req_handler(|uri, _| {
            if belongs_to_shop(&uri) {
                soon(Act::Shop(Shop::Open(uri)));
            } else if is_web(&uri) {
                open_outside(&uri);
            }
            NewWindowResponse::Deny
        })
        .with_clipboard(true)
        .with_url("about:blank")
        .build_as_child(window)
}

fn whole(window: &Window) -> Rect {
    Rect { position: LogicalPosition::new(0, 0).into(), size: window.inner_size().into() }
}

/// Whether the shop can be reached. The views don't say why a page failed to load.
fn reach(uri: &str) -> Result<(), i32> {
    let site = uri.split('/').nth(2).unwrap_or("");
    let found = (site, 443).to_socket_addrs().map_err(|_| NO_CONNECTION)?;
    let mut why = NO_CONNECTION;
    for at in found {
        match TcpStream::connect_timeout(&at, Duration::from_secs(10)) {
            Ok(_) => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut => why = TIMED_OUT,
            Err(_) => why = NO_CONNECTION,
        }
    }
    Err(why)
}

/// Shows the open or save dialog; nothing when the person cancels.
fn choose(window: &Window, calls: &Calls, live: &Live, config: &Path, task: &Task) -> Option<PathBuf> {
    let memory = config.join("last-folder");
    let last = std::fs::read_to_string(&memory).ok().map(PathBuf::from).filter(|p| p.is_dir());
    let mut dialog = rfd::FileDialog::new().set_parent(window);
    if let Some(folder) = last.or_else(|| live.folder("documents")) {
        dialog = dialog.set_directory(folder);
    }
    let filter = |dialog: rfd::FileDialog, types: &[String]| {
        let types = plain_types(types);
        let label = types.iter().map(|t| format!("*.{t}")).collect::<Vec<_>>().join(", ");
        if types.is_empty() { dialog } else { dialog.add_filter(label, &types) }
    };
    let chosen = match task {
        Task::Open(types) => filter(dialog, types).pick_file(),
        Task::Save(name, ext) => {
            let name = files::with_extension(&name.replace(['/', '\\', ':'], "-"), ext);
            filter(dialog, std::slice::from_ref(ext)).set_file_name(name).save_file()
        }
    }?;
    if let Some(dir) = chosen.parent() {
        let _ = files::replace(&memory, dir.to_string_lossy().as_bytes());
    }
    if is_recording(task, &chosen) {
        *calls.way.lock().unwrap() = ask_how_to_convert(window)?;
    }
    Some(chosen)
}

/// How to convert a recording; nothing when the person closed or cancelled a question. The
/// system's message has room for three buttons, so the other ways are more questions.
fn ask_how_to_convert(window: &Window) -> Option<Way> {
    let closer = ask(window, WAYS, "Use the closer conversion? (Up to 20 ms and its other variants are asked next.)", ["Closer", "Like the original"])?;
    if !closer {
        return Some(Way::Original);
    }
    let long = ask(window, &LONG.replace('\n', " "), "Let the echoes reach 20 ms?", ["Up to 20 ms", "Closer"])?;
    if long {
        return Some(Way::Long);
    }
    let early = ask(window, &EARLY.replace('\n', " "), "Use the Closer of version 0.4?", ["Closer 0.4", "Closer"])?;
    if early {
        return Some(Way::EarlyCloser);
    }
    let silence = ask(window, &SILENCE.replace('\n', " "), "Keep the silence at the start of a RAW IR?", ["Keep the silence", "Closer"])?;
    Some(if silence { Way::KeepSilence } else { Way::Closer })
}

/// Whether the person picked the first of two buttons; nothing when they cancelled.
fn ask(window: &Window, words: &str, question: &str, [yes, no]: [&str; 2]) -> Option<bool> {
    use rfd::{MessageButtons, MessageDialogResult};
    // Windows has fixed names for these buttons.
    let (words, buttons) = if cfg!(windows) {
        (format!("{words}\n\n{question}\nYes: {yes}. No: {no}."), MessageButtons::YesNoCancel)
    } else {
        (words.to_string(), MessageButtons::YesNoCancelCustom(yes.into(), no.into(), "Cancel".into()))
    };
    match rfd::MessageDialog::new().set_parent(window).set_title("Convert IR").set_description(words).set_buttons(buttons).show() {
        MessageDialogResult::Yes => Some(true),
        MessageDialogResult::No => Some(false),
        MessageDialogResult::Custom(s) if s == yes => Some(true),
        MessageDialogResult::Custom(s) if s == no => Some(false),
        _ => None,
    }
}

fn open_window(events: &EventLoop<Act>, place: &Value) -> Result<Window, String> {
    let n = |k: &str| place[k].as_i64();
    let mut area = LogicalSize::new(WIDTH as f64, HEIGHT as f64);
    let spot = n("x").zip(n("y"));
    let there = spot.and_then(|(x, y)| events.monitor_from_point(x as f64, y as f64));
    if let Some(m) = there.clone().or_else(|| events.primary_monitor()) {
        area = m.size().to_logical(m.scale_factor());
    }
    // On a smaller screen the window may shrink to fit it.
    let (least_w, least_h) = (area.width.min(WIDTH as f64), area.height.min(HEIGHT as f64));
    let size = |k: &str, least: f64| (n(k).unwrap_or(0) as f64).max(least);
    let mut window = WindowBuilder::new()
        .with_title("Boss GT-1000 Editor Redux")
        .with_min_inner_size(LogicalSize::new(least_w, least_h))
        .with_inner_size(LogicalSize::new(size("width", least_w), size("height", least_h)))
        .with_maximized(place["maximized"] == true);
    // A place on a screen that is gone is forgotten.
    if let (Some((x, y)), Some(_)) = (spot, there) {
        window = window.with_position(PhysicalPosition::new(x as i32, y as i32));
    }
    window.build(events).map_err(|e| e.to_string())
}

fn remember_place(window: &Window, config: &Path) {
    let at = window.outer_position().unwrap_or_default();
    let size = window.inner_size().to_logical::<i32>(window.scale_factor());
    save_place(config, (at.x, at.y), (size.width, size.height), window.is_maximized());
}

/// The computer woke up: the unit has to be connected again. Seen as time that passed while
/// this thread didn't run.
fn watch_sleep() {
    const STEP: Duration = Duration::from_secs(2);
    spawn(|| loop {
        let (clock, steady) = (SystemTime::now(), Instant::now());
        sleep(STEP);
        let passed = clock.elapsed().unwrap_or_default().max(steady.elapsed());
        if passed > STEP + Duration::from_secs(10) {
            emit(&["app", "command", "wakeup", ""]);
        }
    });
}

/// Copying, pasting and quitting by keyboard need a menu on macOS.
#[cfg(target_os = "macos")]
fn menu() -> Option<muda::Menu> {
    use muda::accelerator::{Accelerator, Code, Modifiers};
    use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem as Item, Submenu};
    let menu = Menu::new();
    // The only item of our own. The system's would end the program without telling the unit.
    let quit = MenuItem::new("Quit", true, Some(Accelerator::new(Modifiers::META, Code::KeyQ)));
    MenuEvent::set_event_handler(Some(Arc::new(|_| soon(Act::Close))));
    let app = Submenu::with_items("Boss GT-1000 Editor Redux", true, &[&Item::hide(None), &Item::separator(), &quit]).ok()?;
    let edit = Submenu::with_items(
        "Edit",
        true,
        &[&Item::undo(None), &Item::redo(None), &Item::separator(), &Item::cut(None), &Item::copy(None), &Item::paste(None), &Item::select_all(None)],
    )
    .ok()?;
    menu.append_items(&[&app, &edit]).ok()?;
    menu.init_for_nsapp();
    Some(menu)
}

/// What has to exist before any dialog or window does.
pub struct Screen(EventLoop<Act>);

pub fn prepare() -> Result<Screen, String> {
    let events = EventLoopBuilder::<Act>::with_user_event().build();
    let _ = WAKE.set(Mutex::new(events.create_proxy()));
    Ok(Screen(events))
}

pub fn run(Screen(events): Screen, ui: &Path, data: &Path, config: PathBuf, shot: Option<PathBuf>) -> Result<i32, String> {
    if shot.is_some() {
        return Err("--screenshot only works on Linux.".into());
    }
    let window = open_window(&events, &load_place(&config))?;
    let calls = Arc::new(Calls::new(&config));
    let live = Arc::new(Live::default());
    let mut web = WebContext::new(Some(data.join("browser")));
    let failed = |e: wry::Error| format!("Couldn't open the editor's window: {e}");
    let view = interface_view(&window, &mut web, calls.clone(), live.clone(), ui.to_path_buf()).map_err(failed)?;
    let shop = shop_view(&window, &mut web).map_err(failed)?;
    #[cfg(target_os = "macos")]
    let _menu = menu();
    watch_sleep();
    let mut test = test_run().map(|(script, _)| script);
    let mut leaving = false;

    events.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }, .. } => {
                let _ = view.set_bounds(whole(&window));
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => soon(Act::Close),
            Event::UserEvent(act) => match act {
                // Events wait until the interface says it listens.
                Act::Deliver if live.started.load(Relaxed) => {
                    let waiting = std::mem::take(&mut *QUEUE.lock().unwrap());
                    if !waiting.is_empty() {
                        let _ = view.evaluate_script(&dispatch(&waiting));
                    }
                    if let Some(script) = test.take() {
                        let _ = view.evaluate_script(&script);
                    }
                }
                Act::Deliver => {}
                Act::Ask(task) => chosen(&task, choose(&window, &calls, &live, &config, &task)),
                Act::Title(title) => window.set_title(&title),
                Act::Front => {
                    window.set_minimized(false);
                    window.set_focus();
                }
                Act::Shop(order) => {
                    let done = match order {
                        Shop::Place { x, y, width, height } => {
                            shop.set_bounds(Rect { position: LogicalPosition::new(x, y).into(), size: LogicalSize::new(width, height).into() })
                        }
                        Shop::Show => shop.set_visible(true),
                        Shop::Hide => shop.set_visible(false).and_then(|_| view.focus()),
                        Shop::Run(script) => shop.evaluate_script(&script),
                        Shop::Open(uri) => {
                            spawn({
                                let uri = uri.clone();
                                move || reach(&uri).unwrap_or_else(shop_notice)
                            });
                            shop.load_url(&uri)
                        }
                    };
                    if let Err(e) = done {
                        eprintln!("shop: {e}");
                    }
                }
                Act::Close if live.started.load(Relaxed) && !leaving => {
                    leaving = true;
                    // The interface tells the unit it is leaving, then asks to exit.
                    emit(&["app", "command", "exit", ""]);
                    spawn(|| {
                        sleep(Duration::from_secs(3));
                        soon(Act::Leave);
                    });
                }
                Act::Close | Act::Leave => {
                    remember_place(&window, &config);
                    calls.close();
                    *flow = ControlFlow::Exit;
                }
            },
            _ => {}
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_only_its_own_folder() {
        let dir = std::env::temp_dir().join(format!("boss-gt1000-editor-redux-ui-{}", std::process::id()));
        files::replace(&dir.join("ui/a b.js"), b"1").unwrap();
        files::replace(&dir.join("secret"), b"2").unwrap();
        let ui = dir.join("ui");
        assert!(file_for(&ui, "/a%20b.js").is_some());
        for bad in ["/../secret", "/%2e%2e/secret", "/..%5csecret", "/C:/Windows/win.ini", "/", "/none"] {
            assert!(file_for(&ui, bad).is_none(), "{bad}");
        }
    }
}
