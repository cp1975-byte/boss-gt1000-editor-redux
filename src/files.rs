//! What the interface asks of the disk: its saved settings and library, and the files the
//! person opens and saves.

use crate::midi::{hex, unhex};
use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// The person's home folder.
pub fn home() -> PathBuf {
    std::env::home_dir().unwrap_or_else(std::env::temp_dir)
}

/// This program's own folders for what it keeps and for the person's settings.
#[cfg(target_os = "linux")]
pub fn own_folders() -> (PathBuf, PathBuf) {
    (base("XDG_DATA_HOME", ".local/share"), base("XDG_CONFIG_HOME", ".config"))
}

#[cfg(not(target_os = "linux"))]
pub fn own_folders() -> (PathBuf, PathBuf) {
    let root = std::env::var_os("ESTUDIO_GT_HOME").map(PathBuf::from).or_else(dirs::data_dir).unwrap_or_else(home).join("estudio-gt");
    (root.join("data"), root.join("settings"))
}

/// This program's own folder under one of the standard per-user places.
#[cfg(target_os = "linux")]
fn base(var: &str, fallback: &str) -> PathBuf {
    let root = std::env::var_os(var).map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| home().join(fallback));
    root.join("estudio-gt")
}

/// Writes the whole file or leaves the old one as it was.
pub fn replace(path: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(p) = path.parent() {
        fs::create_dir_all(p)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    let temp = path.with_file_name(name);
    let mut f = fs::File::create(&temp)?;
    f.write_all(data)?;
    f.sync_all()?;
    fs::rename(&temp, path)
}

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        Store { dir }
    }

    fn file(&self, key: Option<&str>) -> PathBuf {
        let Some(key) = key else { return self.dir.join("settings.json") };
        let mut safe = String::new();
        for b in key.bytes() {
            if b.is_ascii_alphanumeric() || b == b'_' || b == b'-' {
                safe.push(b as char);
            } else {
                safe.push_str(&format!("%{b:02X}"));
            }
        }
        self.dir.join("library").join(format!("{safe}.txt"))
    }

    /// The saved text, or nothing when it was never saved.
    pub fn get(&self, key: Option<&str>) -> String {
        fs::read_to_string(self.file(key)).unwrap_or_default()
    }

    pub fn set(&self, key: Option<&str>, value: &str) -> Result<(), String> {
        replace(&self.file(key), value.as_bytes()).map_err(|e| e.to_string())
    }
}

pub fn stat(path: &str) -> Result<String, String> {
    let m = fs::metadata(path).map_err(|e| e.to_string())?;
    let name = Path::new(path).file_name().unwrap_or_default().to_string_lossy().into_owned();
    let writable = !m.permissions().readonly();
    Ok(json!({
        "name": name, "path": path, "size": m.len(), "directory": m.is_dir(),
        "readable": true, "writable": writable, "deletable": writable,
    })
    .to_string())
}

pub fn read_string(path: &str) -> Result<String, String> {
    let d = fs::read(path).map_err(|e| e.to_string())?;
    let units = |le: bool| -> Vec<u16> {
        d[2..].chunks_exact(2).map(|c| if le { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) }).collect()
    };
    Ok(match d.get(..2) {
        Some([0xff, 0xfe]) => String::from_utf16_lossy(&units(true)),
        Some([0xfe, 0xff]) => String::from_utf16_lossy(&units(false)),
        _ => String::from_utf8_lossy(d.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&d)).into_owned(),
    })
}

/// Hexadecimal text of a file, or of the part `{offset, length}` asks for.
pub fn read_data(path: &str, part: Option<&str>) -> Result<String, String> {
    let part: Value = part.and_then(|p| serde_json::from_str(p).ok()).unwrap_or(Value::Null);
    let mut f = fs::File::open(path).map_err(|e| e.to_string())?;
    f.seek(SeekFrom::Start(part["offset"].as_u64().unwrap_or(0))).map_err(|e| e.to_string())?;
    let mut d = Vec::new();
    f.take(part["length"].as_u64().unwrap_or(u64::MAX)).read_to_end(&mut d).map_err(|e| e.to_string())?;
    Ok(hex(&d))
}

pub fn write(path: &str, data: &[u8], append: bool) -> Result<(), String> {
    let done = if append {
        fs::OpenOptions::new().append(true).create(true).open(path).and_then(|mut f| f.write_all(data))
    } else {
        replace(Path::new(path), data)
    };
    done.map_err(|e| e.to_string())
}

pub fn write_data(path: &str, data: &str, append: bool) -> Result<(), String> {
    write(path, &unhex(data).ok_or("dados inválidos")?, append)
}

/// `name` with extension `.ext`, unless it already ends in it.
pub fn with_extension(name: &str, ext: &str) -> String {
    let ext = ext.trim_start_matches('.');
    if ext.is_empty() || name.to_lowercase().ends_with(&format!(".{}", ext.to_lowercase())) {
        name.into()
    } else {
        format!("{name}.{ext}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_and_files() {
        let dir = std::env::temp_dir().join(format!("estudio-gt-test-{}", std::process::id()));
        let s = Store::new(dir.clone());
        assert_eq!(s.get(Some("../x")), "");
        s.set(Some("../x"), "olá").unwrap();
        assert_eq!(s.get(Some("../x")), "olá");
        assert!(dir.join("library").join("%2E%2E%2Fx.txt").is_file());
        s.set(Some("../x"), "").unwrap();
        assert_eq!(s.get(Some("../x")), "");

        let f = dir.join("a.bin").to_string_lossy().into_owned();
        write_data(&f, "00FF10", false).unwrap();
        assert_eq!(read_data(&f, None).unwrap(), "00FF10");
        assert_eq!(read_data(&f, Some(r#"{"offset":1,"length":1}"#)).unwrap(), "FF");
        assert!(stat(&f).unwrap().contains("\"size\":3"));
        assert!(stat("/não/existe").is_err());
        write(&f, b"\xef\xbb\xbf{}", false).unwrap();
        assert_eq!(read_string(&f).unwrap(), "{}");
        assert_eq!(with_extension("A.TSL", "tsl"), "A.TSL");
        assert_eq!(with_extension("a.b", "tsl"), "a.b.tsl");
    }
}
