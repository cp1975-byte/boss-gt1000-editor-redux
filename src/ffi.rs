//! The few system libraries the host uses, opened at run time so that building needs no
//! development packages and a missing library gives a readable message.
#![allow(non_snake_case)]

use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void, CStr, CString};

pub type Ptr = *mut c_void;

extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> Ptr;
    fn dlsym(lib: Ptr, name: *const c_char) -> Ptr;
}

unsafe fn open(name: &str, package: &str) -> Result<Ptr, String> {
    let c = CString::new(name).unwrap();
    let lib = dlopen(c.as_ptr(), 2 | 0x100); // RTLD_NOW | RTLD_GLOBAL
    if lib.is_null() {
        Err(format!("The library {name} is missing. Install the package \"{package}\" and open this again."))
    } else {
        Ok(lib)
    }
}

macro_rules! library {
    ($name:ident, $file:literal, $package:literal, { $( fn $f:ident ( $($t:ty),* $(, ...$va:tt)? ) $(-> $r:ty)?; )* } $(, varargs { $( fn $vf:ident ( $($vt:ty),* ); )* })?) => {
        #[derive(Clone, Copy)]
        pub struct $name { $( pub $f: unsafe extern "C" fn($($t),*) $(-> $r)?, )* $( $( pub $vf: unsafe extern "C" fn($($vt),*, ...), )* )? }
        unsafe impl Send for $name {}
        unsafe impl Sync for $name {}
        impl $name {
            pub fn load() -> Result<Self, String> {
                unsafe {
                    let lib = open($file, $package)?;
                    let find = |n: &str| -> Result<Ptr, String> {
                        let c = CString::new(n).unwrap();
                        let p = dlsym(lib, c.as_ptr());
                        if p.is_null() { Err(format!("The library {} is too old ({n} is missing).", $file)) } else { Ok(p) }
                    };
                    Ok(Self {
                        $( $f: std::mem::transmute::<Ptr, unsafe extern "C" fn($($t),*) $(-> $r)?>(find(stringify!($f))?), )*
                        $( $( $vf: std::mem::transmute::<Ptr, unsafe extern "C" fn($($vt),*, ...)>(find(stringify!($vf))?), )* )?
                    })
                }
            }
        }
    };
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rect { pub x: c_int, pub y: c_int, pub width: c_int, pub height: c_int }

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Geometry {
    pub min_width: c_int, pub min_height: c_int, pub max_width: c_int, pub max_height: c_int,
    pub base_width: c_int, pub base_height: c_int, pub width_inc: c_int, pub height_inc: c_int,
    pub min_aspect: f64, pub max_aspect: f64, pub win_gravity: c_int,
}

#[repr(C)]
pub struct GError { pub domain: u32, pub code: c_int, pub message: *const c_char }

pub type SourceFn = unsafe extern "C" fn(Ptr) -> c_int;
pub type BusFn = unsafe extern "C" fn(Ptr, *const c_char, *const c_char, *const c_char, *const c_char, Ptr, Ptr);

// libgtk-3 pulls in GLib, GObject, GIO, GDK and GdkPixbuf, and dlsym looks through them too.
library!(Gtk, "libgtk-3.so.0", "libgtk-3-0", {
    fn gtk_init_check(*mut c_int, Ptr) -> c_int;
    fn gtk_main();
    fn gtk_main_quit();
    fn gtk_window_new(c_int) -> Ptr;
    fn gtk_window_set_title(Ptr, *const c_char);
    fn gtk_window_set_default_size(Ptr, c_int, c_int);
    fn gtk_window_set_focus_on_map(Ptr, c_int);
    fn gtk_window_set_geometry_hints(Ptr, Ptr, *const Geometry, c_int);
    fn gtk_window_set_icon_name(Ptr, *const c_char);
    fn gtk_icon_theme_get_default() -> Ptr;
    fn gtk_icon_theme_has_icon(Ptr, *const c_char) -> c_int;
    fn gtk_window_move(Ptr, c_int, c_int);
    fn gtk_window_get_position(Ptr, *mut c_int, *mut c_int);
    fn gtk_window_get_size(Ptr, *mut c_int, *mut c_int);
    fn gtk_window_maximize(Ptr);
    fn gtk_window_is_maximized(Ptr) -> c_int;
    fn gtk_window_present(Ptr);
    fn gtk_overlay_new() -> Ptr;
    fn gtk_overlay_add_overlay(Ptr, Ptr);
    fn gtk_container_add(Ptr, Ptr);
    fn gtk_widget_show_all(Ptr);
    fn gtk_widget_show(Ptr);
    fn gtk_widget_hide(Ptr);
    fn gtk_widget_set_no_show_all(Ptr, c_int);
    fn gtk_widget_set_size_request(Ptr, c_int, c_int);
    fn gtk_widget_set_halign(Ptr, c_int);
    fn gtk_widget_set_valign(Ptr, c_int);
    fn gtk_widget_set_margin_start(Ptr, c_int);
    fn gtk_widget_set_margin_top(Ptr, c_int);
    fn gtk_widget_grab_focus(Ptr);
    fn gtk_widget_get_window(Ptr) -> Ptr;
    fn gtk_window_set_transient_for(Ptr, Ptr);
    fn gtk_window_set_modal(Ptr, c_int);
    fn gtk_window_set_resizable(Ptr, c_int);
    fn gtk_container_set_border_width(Ptr, c_uint);
    fn gtk_label_new(*const c_char) -> Ptr;
    fn gtk_dialog_new() -> Ptr;
    fn gtk_dialog_add_button(Ptr, *const c_char, c_int) -> Ptr;
    fn gtk_dialog_get_content_area(Ptr) -> Ptr;
    fn gtk_dialog_set_default_response(Ptr, c_int);
    fn gtk_dialog_run(Ptr) -> c_int;
    fn gtk_widget_destroy(Ptr);
    fn gtk_file_chooser_native_new(*const c_char, Ptr, c_int, *const c_char, *const c_char) -> Ptr;
    fn gtk_native_dialog_run(Ptr) -> c_int;
    fn gtk_file_chooser_get_filename(Ptr) -> *mut c_char;
    fn gtk_file_chooser_set_current_name(Ptr, *const c_char);
    fn gtk_file_chooser_set_current_folder(Ptr, *const c_char) -> c_int;
    fn gtk_file_chooser_set_do_overwrite_confirmation(Ptr, c_int);
    fn gtk_file_chooser_add_filter(Ptr, Ptr);
    fn gtk_file_filter_new() -> Ptr;
    fn gtk_file_filter_set_name(Ptr, *const c_char);
    fn gtk_file_filter_add_pattern(Ptr, *const c_char);
    fn gdk_display_get_default() -> Ptr;
    fn gdk_display_get_monitor_at_point(Ptr, c_int, c_int) -> Ptr;
    fn gdk_monitor_get_workarea(Ptr, *mut Rect);
    fn gdk_window_get_width(Ptr) -> c_int;
    fn gdk_window_get_height(Ptr) -> c_int;
    fn gdk_pixbuf_get_from_window(Ptr, c_int, c_int, c_int, c_int) -> Ptr;
    fn gdk_pixbuf_savev(Ptr, *const c_char, *const c_char, Ptr, Ptr, *mut *mut GError) -> c_int;
    fn g_idle_add(SourceFn, Ptr) -> c_uint;
    fn g_timeout_add(c_uint, SourceFn, Ptr) -> c_uint;
    fn g_free(Ptr);
    fn g_object_unref(Ptr);
    fn g_signal_connect_data(Ptr, *const c_char, Ptr, Ptr, Ptr, c_int) -> c_ulong;
    fn g_set_prgname(*const c_char);
    fn g_app_info_launch_default_for_uri(*const c_char, Ptr, *mut *mut GError) -> c_int;
    fn g_filename_to_uri(*const c_char, *const c_char, *mut *mut GError) -> *mut c_char;
    fn g_get_user_special_dir(c_int) -> *const c_char;
    fn g_bus_get_sync(c_int, Ptr, *mut *mut GError) -> Ptr;
    fn g_dbus_connection_signal_subscribe(Ptr, *const c_char, *const c_char, *const c_char, *const c_char, *const c_char, c_int, BusFn, Ptr, Ptr) -> c_uint;
    fn g_variant_get_child_value(Ptr, c_ulong) -> Ptr;
    fn g_variant_get_boolean(Ptr) -> c_int;
    fn g_variant_unref(Ptr);
    fn g_quark_to_string(u32) -> *const c_char;
}, varargs {
    fn g_object_set(Ptr, *const c_char);
});

library!(WebKit, "libwebkit2gtk-4.1.so.0", "libwebkit2gtk-4.1-0", {
    fn webkit_web_view_new_with_user_content_manager(Ptr) -> Ptr;
    fn webkit_web_view_get_settings(Ptr) -> Ptr;
    fn webkit_web_view_load_uri(Ptr, *const c_char);
    fn webkit_web_view_get_title(Ptr) -> *const c_char;
    fn webkit_web_view_evaluate_javascript(Ptr, *const c_char, isize, *const c_char, *const c_char, Ptr, Ptr, Ptr);
    fn webkit_user_content_manager_new() -> Ptr;
    fn webkit_user_content_manager_add_script(Ptr, Ptr);
    fn webkit_user_content_manager_register_script_message_handler(Ptr, *const c_char) -> c_int;
    fn webkit_user_script_new(*const c_char, c_int, c_int, *const *const c_char, *const *const c_char) -> Ptr;
    fn webkit_javascript_result_get_js_value(Ptr) -> Ptr;
    fn jsc_value_to_string(Ptr) -> *mut c_char;
    fn webkit_script_dialog_get_dialog_type(Ptr) -> c_int;
    fn webkit_script_dialog_get_message(Ptr) -> *const c_char;
    fn webkit_script_dialog_prompt_set_text(Ptr, *const c_char);
    fn webkit_settings_get_user_agent(Ptr) -> *const c_char;
    fn webkit_settings_set_user_agent(Ptr, *const c_char);
    fn webkit_navigation_policy_decision_get_navigation_action(Ptr) -> Ptr;
    fn webkit_navigation_action_get_request(Ptr) -> Ptr;
    fn webkit_uri_request_get_uri(Ptr) -> *const c_char;
    fn webkit_policy_decision_ignore(Ptr);
    fn webkit_web_view_get_context(Ptr) -> Ptr;
    fn webkit_web_context_get_cookie_manager(Ptr) -> Ptr;
    fn webkit_cookie_manager_set_persistent_storage(Ptr, *const c_char, c_int);
});

library!(Alsa, "libasound.so.2", "libasound2", {
    fn snd_card_next(*mut c_int) -> c_int;
    fn snd_card_get_name(c_int, *mut *mut c_char) -> c_int;
    fn snd_ctl_open(*mut Ptr, *const c_char, c_int) -> c_int;
    fn snd_ctl_close(Ptr) -> c_int;
    fn snd_ctl_rawmidi_next_device(Ptr, *mut c_int) -> c_int;
    fn snd_ctl_rawmidi_info(Ptr, Ptr) -> c_int;
    fn snd_rawmidi_info_malloc(*mut Ptr) -> c_int;
    fn snd_rawmidi_info_free(Ptr);
    fn snd_rawmidi_info_set_device(Ptr, c_uint);
    fn snd_rawmidi_info_set_subdevice(Ptr, c_uint);
    fn snd_rawmidi_info_set_stream(Ptr, c_int);
    fn snd_rawmidi_info_get_subdevices_count(Ptr) -> c_uint;
    fn snd_rawmidi_info_get_name(Ptr) -> *const c_char;
    fn snd_rawmidi_info_get_subdevice_name(Ptr) -> *const c_char;
    fn snd_rawmidi_open(*mut Ptr, *mut Ptr, *const c_char, c_int) -> c_int;
    fn snd_rawmidi_close(Ptr) -> c_int;
    fn snd_rawmidi_nonblock(Ptr, c_int) -> c_int;
    fn snd_rawmidi_read(Ptr, *mut u8, usize) -> isize;
    fn snd_rawmidi_write(Ptr, *const u8, usize) -> isize;
    fn snd_rawmidi_drain(Ptr) -> c_int;
    fn snd_strerror(c_int) -> *const c_char;
});

/// A C string for a call; inner NULs, which none of these calls can carry, end the text.
pub fn cs(s: &str) -> CString {
    CString::new(s.split('\0').next().unwrap_or("")).unwrap()
}

/// # Safety
/// `p` is null or a NUL-terminated string that lives for the call.
pub unsafe fn text(p: *const c_char) -> String {
    if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() }
}

#[allow(dead_code)]
pub type Long = c_long;
