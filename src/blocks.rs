//! The block library: the settings of one block of a patch (an amp, a delay, an FX...) kept as a
//! file of its own, to load into any patch later. One folder per kind of block, so the files can
//! be shared and sorted with the person's own programs.

use crate::files;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// The folder the library goes in, inside the person's documents.
pub const FOLDER: &str = "Boss GT-1000 Editor Redux Blocks";
/// The folder's name up to 0.3.0, before the program was renamed; moved to `FOLDER` when found.
pub const OLD_FOLDER: &str = "Estudio GT Blocks";
pub const EXTENSION: &str = "gtblock";
/// What a block file says it is. Kept from the program's old name, so files from before the
/// rename and after it are the same.
pub const MARK: &str = "estudio-gt block";
/// A block file is a few kilobytes at most; anything much bigger isn't one.
const LARGEST: u64 = 256 * 1024;
const LONGEST_NAME: usize = 60;

/// The kinds of block the library keeps, and the folder each kind goes in.
pub const KINDS: [(&str, &str); 11] = [
    ("comp", "Compressor"),
    ("dist", "Distortion"),
    ("preamp", "Preamp"),
    ("ns", "Noise suppressor"),
    ("eq", "Equalizer"),
    ("delay", "Delay"),
    ("mdly", "Master delay"),
    ("chorus", "Chorus"),
    ("fx", "FX"),
    ("reverb", "Reverb"),
    ("pedal", "Pedal FX"),
];

pub struct Library {
    root: PathBuf,
}

impl Library {
    pub fn new(root: PathBuf) -> Self {
        Library { root }
    }

    /// The folder of one kind of block.
    pub fn folder(&self, kind: &str) -> Result<PathBuf, String> {
        let (_, name) = KINDS.iter().find(|(k, _)| *k == kind).ok_or("unknown kind of block")?;
        Ok(self.root.join(name))
    }

    fn file(&self, kind: &str, name: &str) -> Result<PathBuf, String> {
        Ok(self.folder(kind)?.join(format!("{}.{EXTENSION}", file_name(name)?)))
    }

    /// The saved blocks of one kind, by name: `[{"name", "saved"}]`.
    pub fn list(&self, kind: &str) -> Result<String, String> {
        let dir = self.folder(kind)?;
        let mut found = Vec::new();
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION)) {
                continue;
            }
            let Some(name) = path.file_stem().map(|s| s.to_string_lossy().into_owned()) else { continue };
            // A file that isn't a block of this kind is left out, not refused.
            let Ok(block) = read(&path, kind) else { continue };
            found.push(json!({ "name": name, "saved": block["saved"].as_str().unwrap_or("") }));
        }
        found.sort_by_key(|b| b["name"].as_str().unwrap_or("").to_lowercase());
        Ok(Value::Array(found).to_string())
    }

    /// Keeps a block. An existing one of that name is only replaced when asked to.
    pub fn save(&self, kind: &str, name: &str, block: &str, replace: bool) -> Result<(), String> {
        let path = self.file(kind, name)?;
        if path.exists() && !replace {
            return Err("exists".into());
        }
        let block: Value = serde_json::from_str(block).map_err(|_| "the block's settings are damaged")?;
        check(&block, kind)?;
        let text = serde_json::to_string_pretty(&block).map_err(|e| e.to_string())?;
        files::replace(&path, text.as_bytes()).map_err(|e| format!("couldn't save the block: {e}"))
    }

    pub fn load(&self, kind: &str, name: &str) -> Result<String, String> {
        Ok(read(&self.file(kind, name)?, kind)?.to_string())
    }

    pub fn remove(&self, kind: &str, name: &str) -> Result<(), String> {
        fs::remove_file(self.file(kind, name)?).map_err(|e| format!("couldn't delete the block: {e}"))
    }
}

fn read(path: &Path, kind: &str) -> Result<Value, String> {
    let size = fs::metadata(path).map_err(|_| "that block isn't there any more")?.len();
    if size > LARGEST {
        return Err("this file isn't a block".into());
    }
    let text = fs::read_to_string(path).map_err(|e| format!("couldn't read the block: {e}"))?;
    let block: Value = serde_json::from_str(&text).map_err(|_| "this file isn't a block")?;
    check(&block, kind)?;
    Ok(block)
}

/// Whether a block is one of ours, of this kind, with settings the unit can take: each part
/// is pairs of hexadecimal digits, each below 80 as every value sent to the unit must be.
fn check(block: &Value, kind: &str) -> Result<(), String> {
    if block["format"] != MARK || block["version"] != 1 {
        return Err("this file isn't a block".into());
    }
    if block["kind"] != kind {
        return Err("this block is of another kind".into());
    }
    let parts = block["parts"].as_object().filter(|p| !p.is_empty()).ok_or("the block has no settings")?;
    for (name, data) in parts {
        let data = data.as_str().unwrap_or("");
        let fine = !name.is_empty()
            && name.bytes().all(|b| b.is_ascii_alphanumeric())
            && !data.is_empty()
            && data.len() % 2 == 0
            && data.as_bytes().chunks(2).all(|p| matches!(p[0], b'0'..=b'7') && p[1].is_ascii_hexdigit());
        if !fine {
            return Err("the block's settings are damaged".into());
        }
    }
    Ok(())
}

/// The file name for a block's name: what no system allows in a file name is changed, and
/// names Windows keeps for itself get a mark.
pub fn file_name(name: &str) -> Result<String, String> {
    let mut safe: String = name
        .trim()
        .chars()
        .map(|c| if c.is_control() || r#"/\:*?"<>|"#.contains(c) { '_' } else { c })
        .take(LONGEST_NAME)
        .collect();
    safe = safe.trim().trim_start_matches('.').trim_end_matches(['.', ' ']).to_string();
    if safe.is_empty() {
        return Err("give the block a name".into());
    }
    let stem = safe.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
        || ((stem.starts_with("COM") || stem.starts_with("LPT")) && stem.len() == 4 && stem.as_bytes()[3].is_ascii_digit());
    if reserved {
        safe.insert(0, '_');
    }
    Ok(safe)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(kind: &str, data: &str) -> String {
        json!({ "format": MARK, "version": 1, "kind": kind, "name": "x", "saved": "2026-12-08", "parts": { "main": data } }).to_string()
    }

    #[test]
    fn names_are_safe_file_names() {
        assert_eq!(file_name("  Plexi / crunch: 2  ").unwrap(), "Plexi _ crunch_ 2");
        assert_eq!(file_name("..hidden").unwrap(), "hidden");
        assert_eq!(file_name("con").unwrap(), "_con");
        assert_eq!(file_name("COM1.old").unwrap(), "_COM1.old");
        assert_eq!(file_name("Comet").unwrap(), "Comet");
        assert!(file_name(" ... ").is_err());
        assert_eq!(file_name(&"a".repeat(200)).unwrap().len(), LONGEST_NAME);
    }

    #[test]
    fn keeps_lists_loads_and_deletes_blocks() {
        let dir = std::env::temp_dir().join(format!("boss-gt1000-editor-redux-blocks-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let lib = Library::new(dir.clone());
        assert_eq!(lib.list("preamp").unwrap(), "[]");
        lib.save("preamp", "Bright lead", &block("preamp", "0001647F"), false).unwrap();
        lib.save("preamp", "amber", &block("preamp", "0002"), false).unwrap();
        assert!(dir.join("Preamp").join("Bright lead.gtblock").is_file());
        // Asked before replacing, then replaced.
        assert_eq!(lib.save("preamp", "amber", &block("preamp", "0003"), false), Err("exists".into()));
        lib.save("preamp", "amber", &block("preamp", "0004"), true).unwrap();
        let list: Value = serde_json::from_str(&lib.list("preamp").unwrap()).unwrap();
        assert_eq!(list.as_array().unwrap().iter().map(|b| b["name"].as_str().unwrap()).collect::<Vec<_>>(), ["amber", "Bright lead"]);
        let loaded: Value = serde_json::from_str(&lib.load("preamp", "amber").unwrap()).unwrap();
        assert_eq!(loaded["parts"]["main"], "0004");
        // Other kinds and other files in the folder are left out.
        fs::write(dir.join("Preamp").join("notes.gtblock"), "hello").unwrap();
        fs::write(dir.join("Preamp").join("readme.txt"), "hello").unwrap();
        assert_eq!(lib.list("delay").unwrap(), "[]");
        assert_eq!(serde_json::from_str::<Value>(&lib.list("preamp").unwrap()).unwrap().as_array().unwrap().len(), 2);
        lib.remove("preamp", "amber").unwrap();
        assert!(lib.load("preamp", "amber").is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn refuses_what_the_unit_cant_take() {
        let lib = Library::new(std::env::temp_dir().join("boss-gt1000-editor-redux-never-written"));
        assert!(lib.folder("../x").is_err());
        assert!(check(&serde_json::from_str(&block("preamp", "0080")).unwrap(), "preamp").is_err());
        assert!(check(&serde_json::from_str(&block("preamp", "001")).unwrap(), "preamp").is_err());
        assert!(check(&serde_json::from_str(&block("preamp", "00zz")).unwrap(), "preamp").is_err());
        assert!(check(&serde_json::from_str(&block("delay", "0001")).unwrap(), "preamp").is_err());
        assert!(check(&serde_json::from_str(&block("preamp", "7F00")).unwrap(), "preamp").is_ok());
        assert!(lib.save("preamp", "x", "not json", false).is_err());
    }
}
