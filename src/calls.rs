//! The calls the interface makes to the system it runs on, answered the same way on every
//! system. What needs a window or the system's own dialogs is asked of the `Shell`.

use crate::blocks::Library;
use crate::files::{self, Store};
use crate::host::emit;
use crate::ir::{Converter, Way};
use crate::midi::{Event, Midi};
use serde_json::{json, Value};
use std::path::{Path, PathBuf, MAIN_SEPARATOR, MAIN_SEPARATOR_STR};
use std::sync::Mutex;

/// Smallest (and first) size of the interface, as in the original window.
pub const WIDTH: i32 = 1350;
pub const HEIGHT: i32 = 680;
/// What the interface looks for to know it runs inside a host.
pub const HOST_MARK: &str = "roland.quattro(Win)";
/// What the person is told before choosing how a recording is converted.
#[cfg(target_os = "linux")]
pub const WAYS: &str = "The GT-1000 doesn't keep the IR: it keeps an imitation of it.\n\n\
    \u{2022} Like the original: the same result as the Windows program.\n\
    \u{2022} Closer: the closest, and the slowest. It searches past the original, also with the three\n\
    filters the Windows program leaves empty (most of the unit's own cabinets use them: 747 of 913),\n\
    then moves each echo to the sample that fits best, as in the unit's own cabinets, and tunes the\n\
    levels again. Turn the volume down first.";
#[cfg(target_os = "linux")]
pub const EARLY: &str = "\u{2022} Closer 0.4: the Closer of the first versions (up to 0.4.0). It searches past the original\n\
    but keeps to what the Windows program sends: closer than the original, less than Closer, and quicker.";
#[cfg(target_os = "linux")]
pub const SILENCE: &str = "\u{2022} Keep the silence: like Closer before its last step, but a RAW IR keeps the silence at its\n\
    start (the time the sound took to reach the microphone), so IRs from one session line up as their\n\
    microphones did. It leaves out the four resonances, which can't start late, so it may sound a\n\
    little less like the IR. Turn the volume down first.";
#[cfg(target_os = "linux")]
pub const LONG: &str = "\u{2022} Up to 20 ms: like Closer, but the echoes reach 20 ms instead of 10.4, and at least 4 of the 32\n\
    always come after 10.4 ms. For IRs with sound that late (room, far microphones). The unit's own\n\
    cabinets stop at 11.5 ms and this wasn't measured on a unit: turn the volume down first.";
pub const SHOP: &str = "bosstoneexchange.com";
/// The block library's button and window, and its ready-made blocks, added to the interface.
pub const BLOCK_LIBRARY: &str = concat!(include_str!("ready_blocks.js"), include_str!("blocks.js"));

// What the interface is told about the shop page.
pub const PAGE_LOADED: i32 = 0;
#[cfg(target_os = "linux")]
pub const UNKNOWN_ERROR: i32 = 0x100;
pub const TIMED_OUT: i32 = 0x101;
pub const NO_CONNECTION: i32 = 0x102;

/// What the window does for the interface. Nothing here waits for the person.
pub trait Shell {
    /// Whether the interface wants events.
    fn listen(&self, on: bool);
    fn leave(&self);
    /// Opens a web address or a file with the person's own programs.
    fn open_outside(&self, what: &str);
    /// One of the person's folders: documents, downloads, music, pictures or movies.
    fn folder(&self, which: &str) -> Option<PathBuf>;
    /// Shows a file dialog; `chosen` is told how it ended.
    fn ask_for_file(&self, task: Task);
    fn shop(&self, order: Shop);
}

/// A file dialog: the types to open, or the name and type to save as.
pub enum Task {
    Open(Vec<String>),
    Save(String, String),
}

/// What happens to the view with the tone shop.
pub enum Shop {
    Place { x: i32, y: i32, width: i32, height: i32 },
    Show,
    Hide,
    Open(String),
    Run(String),
}

pub struct Calls {
    midi: Mutex<Midi>,
    store: Store,
    converter: Converter,
    /// How the person asked for the chosen recording to be converted.
    pub way: Mutex<Way>,
    temp: PathBuf,
}

enum Reply {
    Nothing,
    True,
    Text(String),
    Fail(String),
}

impl From<Result<String, String>> for Reply {
    fn from(r: Result<String, String>) -> Self {
        r.map_or_else(Reply::Fail, Reply::Text)
    }
}

impl From<Result<(), String>> for Reply {
    fn from(r: Result<(), String>) -> Self {
        r.map_or_else(Reply::Fail, |_| Reply::Nothing)
    }
}

impl Calls {
    pub fn new(config: &Path) -> Self {
        let midi = Midi::new(|e| match e {
            Event::Message(m, t) => emit(&["midi", "message", &m, &t.to_string()]),
            Event::Changed => emit(&["midi", "changed"]),
            Event::ConnectFailed(endpoint) => emit(&["midi", "connectfailed", &endpoint]),
            Event::Error(e) => {
                eprintln!("MIDI: {e}");
                emit(&["midi", "error", &e])
            }
        });
        Calls {
            midi: Mutex::new(midi),
            store: Store::new(config.to_path_buf()),
            converter: Converter::new(crate::files::own_folders().0.join("known-irs")),
            way: Mutex::default(),
            temp: std::env::temp_dir().join(format!("boss-gt1000-editor-redux-{}", std::process::id())),
        }
    }

    /// The answer to one call, as the interface reads it: the first letter says what kind of
    /// value follows; an unknown one is raised as an error.
    pub fn answer(&self, shell: &dyn Shell, request: &str) -> String {
        match self.call(shell, request) {
            Reply::Nothing => "v".into(),
            Reply::True => "b1".into(),
            Reply::Text(s) => format!("s{s}"),
            Reply::Fail(e) => format!("!{e}"),
        }
    }

    /// Answers one call of the interface: `$$module_function`, then its arguments.
    fn call(&self, shell: &dyn Shell, request: &str) -> Reply {
        let mut parts = request.split('\x0c');
        let name = parts.next().unwrap_or("").trim_start_matches('$');
        let args: Vec<String> = parts.map(decode).collect();
        let first = args.first().map(String::as_str);
        let second = args.get(1).map(String::as_str);
        let (a, b) = (first.unwrap_or(""), second.unwrap_or(""));
        match name {
            "app_ready" => {}
            "app_startevent" => {
                // Asked once without a value to see whether events are pushed, then to start them.
                if first.is_some() {
                    shell.listen(a != "false");
                }
                return Reply::True;
            }
            "app_storage" => {
                return match first {
                    None => Reply::Text(self.store.get(None)),
                    Some(v) => self.store.set(None, v).into(),
                }
            }
            "app_storage2" => {
                return match second {
                    None => Reply::Text(self.store.get(Some(a))),
                    Some(v) => self.store.set(Some(a), v).into(),
                }
            }
            "app_control" => self.control(a),
            "app_exit" => shell.leave(),
            // These do nothing on the desktop original either.
            "app_importfile" | "app_exportfile" => {}

            "midi_inendpoints" => return Reply::Text(self.midi.lock().unwrap().endpoints(true)),
            "midi_outendpoints" => return Reply::Text(self.midi.lock().unwrap().endpoints(false)),
            "midi_inconnect" => self.midi.lock().unwrap().connect(true, a),
            "midi_outconnect" => self.midi.lock().unwrap().connect(false, a),
            "midi_indisconnect" => self.midi.lock().unwrap().disconnect(true, first),
            "midi_outdisconnect" => self.midi.lock().unwrap().disconnect(false, first),
            "midi_send" => self.midi.lock().unwrap().send(a),

            "fs_separator" => return Reply::Text(MAIN_SEPARATOR_STR.into()),
            "fs_path" => return self.folder(shell, a).into(),
            "fs_stat" => return files::stat(a).into(),
            "fs_exec" => shell.open_outside(a),
            "fs_readString" => return files::read_string(a).into(),
            "fs_readData" => return files::read_data(a, second).into(),
            "fs_writeString" => return files::write(a, b.as_bytes(), false).into(),
            "fs_appendString" => return files::write(a, b.as_bytes(), true).into(),
            "fs_writeData" => return files::write_data(a, b, false).into(),
            "fs_appendData" => return files::write_data(a, b, true).into(),
            "fs_openfilename" => shell.ask_for_file(Task::Open(serde_json::from_str(a).unwrap_or_default())),
            "fs_savefilename" => shell.ask_for_file(Task::Save(a.into(), b.into())),

            // The block library, which the original doesn't have.
            "blk_list" => return self.library(shell).list(a).into(),
            "blk_load" => return self.library(shell).load(a, b).into(),
            "blk_save" => {
                let (block, replace) = (args.get(2).map_or("", String::as_str), args.get(3).is_some_and(|r| r == "true"));
                return self.library(shell).save(a, b, block, replace).into();
            }
            "blk_delete" => return self.library(shell).remove(a, b).into(),
            "blk_folder" => {
                let dir = self.library(shell).folder(a);
                return dir.and_then(|d| std::fs::create_dir_all(&d).map(|_| shell.open_outside(&d.to_string_lossy())).map_err(|e| e.to_string())).into();
            }

            "btx_viewPositionConfig" => {
                if let Ok(r) = serde_json::from_str::<Value>(a) {
                    let n = |k: &str| r[k].as_f64().unwrap_or(0.0).round().clamp(0.0, 16384.0) as i32;
                    shell.shop(Shop::Place { x: n("x"), y: n("y"), width: n("width").max(1), height: n("height").max(1) });
                }
            }
            "btx_show" => shell.shop(Shop::Show),
            "btx_hide" => shell.shop(Shop::Hide),
            "btx_openPage" if a.starts_with("https://") => shell.shop(Shop::Open(a.into())),
            "btx_sendMsgToBTX" => shell.shop(Shop::Run(format!("window.onSendMsgToBTX({})", literal(&json!(a))))),
            other => eprintln!("unknown call from the interface: {other}"),
        }
        Reply::Nothing
    }

    /// The block library, in the person's documents. Development builds can be given another
    /// folder for tests.
    fn library(&self, shell: &dyn Shell) -> Library {
        let chosen = if cfg!(debug_assertions) { std::env::var_os("GT1000_REDUX_BLOCKS").map(PathBuf::from) } else { None };
        Library::new(chosen.unwrap_or_else(|| {
            let documents = shell.folder("documents").unwrap_or_else(files::home);
            files::renamed(&documents.join(crate::blocks::OLD_FOLDER), documents.join(crate::blocks::FOLDER))
        }))
    }

    /// One of the person's folders, ending in a separator.
    fn folder(&self, shell: &dyn Shell, which: &str) -> Result<String, String> {
        let path = if which == "temporary" {
            std::fs::create_dir_all(&self.temp).map_err(|e| e.to_string())?;
            self.temp.clone()
        } else {
            shell.folder(which).unwrap_or_else(files::home)
        };
        let path = path.to_string_lossy();
        Ok(format!("{}{MAIN_SEPARATOR_STR}", path.trim_end_matches(MAIN_SEPARATOR)))
    }

    /// `name:{json}` requests, answered with an `app/command` event. Anything else is a hint
    /// the desktop original ignores too.
    fn control(&self, request: &str) {
        let Some((name, body)) = request.split_once(':') else { return };
        let Ok(body) = serde_json::from_str::<Value>(body) else { return };
        let path = body["path"].as_str().unwrap_or("").to_string();
        match (name, body["req"].as_str()) {
            ("wavstat", _) => {
                std::thread::spawn(move || tell("wavstat", crate::ir::describe(&path)));
            }
            ("convert", Some("progress")) => tell("convert", json!({ "progress": self.converter.progress(), "result": 1 })),
            ("convert", Some("cancel")) => self.converter.cancel(),
            ("convert", None) => {
                let _ = std::fs::create_dir_all(&self.temp);
                self.converter.start(path.into(), self.temp.join("RLD00000.tmp"), *self.way.lock().unwrap(), |v| tell("convert", v));
            }
            _ => {}
        }
    }

    /// Ends what is going on, before the program does.
    pub fn close(&self) {
        self.converter.cancel();
        // Closing the output waits for what is queued, so the unit gets the goodbye message.
        self.midi.lock().unwrap().disconnect(false, None);
        self.midi.lock().unwrap().disconnect(true, None);
        let _ = std::fs::remove_dir_all(&self.temp);
    }
}

/// Tells the interface what the person chose in a file dialog; nothing when they cancelled.
pub fn chosen(task: &Task, path: Option<PathBuf>) {
    let mut chosen = path.map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let event = match task {
        Task::Open(_) => "openfilename",
        Task::Save(_, ext) => {
            // Adding the extension makes another name, which the dialog never asked about.
            let full = files::with_extension(&chosen, ext);
            if !chosen.is_empty() && !Path::new(&full).exists() {
                chosen = full;
            }
            "savefilename"
        }
    };
    emit(&["fs", event, &chosen]);
}

/// Whether opening `path` starts a conversion, which the person can have done in two ways.
pub fn is_recording(task: &Task, path: &Path) -> bool {
    matches!(task, Task::Open(_)) && path.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav"))
}

/// File types as the interface names them, without dots or stars.
pub fn plain_types(types: &[String]) -> Vec<&str> {
    types.iter().map(|t| t.trim_start_matches(['*', '.'])).filter(|t| !t.is_empty()).collect()
}

fn tell(name: &str, body: Value) {
    emit(&["app", "command", name, &body.to_string()]);
}

pub fn shop_notice(code: i32) {
    emit(&["btx", "onBtxWebViewNotify", &code.to_string()]);
}

/// Whether a new window of the shop stays in the shop.
pub fn belongs_to_shop(uri: &str) -> bool {
    let site = uri.split('/').nth(2).unwrap_or("");
    uri.starts_with("https://") && (is_shop(uri) || site.ends_with(".roland.com"))
}

/// Whether a page is the shop's own.
pub fn is_shop(uri: &str) -> bool {
    let site = uri.split('/').nth(2).unwrap_or("");
    uri.starts_with("https://") && (site == SHOP || site.ends_with(&format!(".{SHOP}")))
}

pub fn is_web(uri: &str) -> bool {
    uri.starts_with("http://") || uri.starts_with("https://")
}

/// The script that hands waiting events to the interface.
pub fn dispatch(events: &[String]) -> String {
    format!("{}.forEach(function (e) {{ window.$event.dispatch(e); }})", literal(&json!(events)))
}

pub fn load_place(config: &Path) -> Value {
    let saved = std::fs::read_to_string(config.join("window.json")).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok());
    saved.filter(Value::is_object).unwrap_or_else(|| json!({}))
}

/// Remembers where the window is. While maximised, the size it goes back to is kept.
pub fn save_place(config: &Path, (x, y): (i32, i32), (width, height): (i32, i32), maximized: bool) {
    let mut place = if maximized { load_place(config) } else { json!({ "x": x, "y": y, "width": width, "height": height }) };
    place["maximized"] = maximized.into();
    let _ = files::replace(&config.join("window.json"), place.to_string().as_bytes());
}

/// For tests of development builds: a script to run in the interface, and for how many frames.
pub fn test_run() -> Option<(String, u32)> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let script = std::fs::read_to_string(std::env::var_os("GT1000_REDUX_TEST")?).ok()?;
    Some((script, std::env::var("GT1000_REDUX_FRAMES").ok()?.parse().ok()?))
}

/// A value as a JavaScript literal.
fn literal(v: &Value) -> String {
    v.to_string().replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029")
}

/// Undoes `encodeURIComponent`.
pub fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let digit = |i: usize| b.get(i).and_then(|c| (*c as char).to_digit(16));
    let (mut out, mut i) = (Vec::with_capacity(b.len()), 0);
    while i < b.len() {
        match (b[i], digit(i + 1), digit(i + 2)) {
            (b'%', Some(h), Some(l)) => {
                out.push((h * 16 + l) as u8);
                i += 3;
            }
            (c, ..) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_arguments() {
        assert_eq!(decode("a%20b%C3%A9%2"), "a bé%2");
        assert_eq!(decode("100%zz"), "100%zz");
    }

    #[test]
    fn literals_are_safe_javascript() {
        assert_eq!(literal(&json!("a\"\\\u{2028}\u{c}")), "\"a\\\"\\\\\\u2028\\f\"");
    }

    #[test]
    fn knows_the_shop() {
        assert!(is_shop("https://bosstoneexchange.com/x") && is_shop("https://www.bosstoneexchange.com/"));
        assert!(!is_shop("http://bosstoneexchange.com/") && !is_shop("https://evilbosstoneexchange.com/"));
        assert!(belongs_to_shop("https://www.roland.com/a") && !belongs_to_shop("https://roland.com.evil.net/"));
    }
}
