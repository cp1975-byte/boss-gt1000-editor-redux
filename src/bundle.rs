//! Finds the editor the person already has installed for Windows and unpacks its interface
//! into their own data folder. Nothing of it ships with this program.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

const RESOURCE_TYPE: &str = "ZHTML";
const RESOURCE_NAME: &str = "BUNDLE";
const PREFIX: &str = "html/";

fn u16le(d: &[u8], at: usize) -> Option<usize> { Some(u16::from_le_bytes(d.get(at..at + 2)?.try_into().ok()?) as usize) }
fn u32le(d: &[u8], at: usize) -> Option<usize> { Some(u32::from_le_bytes(d.get(at..at + 4)?.try_into().ok()?) as usize) }

/// The bytes of one named resource of a Windows program.
fn resource<'a>(d: &'a [u8], kind: &str, name: &str) -> Option<&'a [u8]> {
    let pe = u32le(d, 0x3c)?;
    if d.get(pe..pe + 4)? != b"PE\0\0" { return None; }
    let sections = u16le(d, pe + 6)?;
    let optional = pe + 24;
    let table = optional + u16le(d, pe + 20)?;
    let dirs = optional + if u16le(d, optional)? == 0x20b { 112 } else { 96 };
    let root_rva = u32le(d, dirs + 16)?;
    let offset = |rva: usize| (0..sections).find_map(|i| {
        let s = table + 40 * i;
        let (va, raw, at) = (u32le(d, s + 12)?, u32le(d, s + 16)?, u32le(d, s + 20)?);
        (rva >= va && rva < va + raw).then(|| at + rva - va)
    });
    let root = offset(root_rva)?;
    // Each level is a directory: named entries first, then numbered ones.
    let child = |dir: usize, want: Option<&str>| -> Option<usize> {
        let (named, ids) = (u16le(d, dir + 12)?, u16le(d, dir + 14)?);
        (0..named + ids).find_map(|i| {
            let e = dir + 16 + 8 * i;
            if let Some(want) = want {
                let n = u32le(d, e)?;
                if n & 0x8000_0000 == 0 { return None; }
                let s = root + (n & 0x7fff_ffff);
                let len = u16le(d, s)?;
                let units: Option<Vec<u16>> = (0..len).map(|k| u16le(d, s + 2 + 2 * k).map(|v| v as u16)).collect();
                if String::from_utf16_lossy(&units?) != want { return None; }
            }
            Some(root + (u32le(d, e + 4)? & 0x7fff_ffff))
        })
    };
    let leaf = child(child(child(root, Some(kind))?, Some(name))?, None)?;
    let (at, len) = (offset(u32le(d, leaf)?)?, u32le(d, leaf + 4)?);
    d.get(at..at + len)
}

/// Unpacks a ZIP's files under `PREFIX` into `to`. Refuses names that would leave the folder.
fn unzip(z: &[u8], to: &Path) -> Result<usize, String> {
    let bad = || "a interface dentro do programa está danificada".to_string();
    let end = (0..z.len().saturating_sub(21)).rev().find(|&i| &z[i..i + 4] == b"PK\x05\x06").ok_or_else(bad)?;
    let count = u16le(z, end + 10).ok_or_else(bad)?;
    let mut at = u32le(z, end + 16).ok_or_else(bad)?;
    let mut written = 0;
    for _ in 0..count {
        if z.get(at..at + 4) != Some(b"PK\x01\x02") { return Err(bad()); }
        let f = |o| u16le(z, at + o).ok_or_else(bad);
        let g = |o| u32le(z, at + o).ok_or_else(bad);
        let (method, packed, size, n, extra, comment, local) = (f(10)?, g(20)?, g(24)?, f(28)?, f(30)?, f(32)?, g(42)?);
        let name = String::from_utf8_lossy(z.get(at + 46..at + 46 + n).ok_or_else(bad)?).replace('\\', "/");
        at += 46 + n + extra + comment;
        let Some(rel) = name.strip_prefix(PREFIX) else { continue };
        if rel.is_empty() || rel.ends_with('/') { continue; }
        if rel.starts_with('/') || rel.split('/').any(|p| p == ".." || p.contains(':')) { return Err(bad()); }
        let data = local + 30 + u16le(z, local + 26).ok_or_else(bad)? + u16le(z, local + 28).ok_or_else(bad)?;
        let raw = z.get(data..data + packed).ok_or_else(bad)?;
        let mut out = Vec::with_capacity(size.min(64 << 20));
        match method {
            0 => out.extend_from_slice(raw),
            8 => { flate2::read::DeflateDecoder::new(raw).take(256 << 20).read_to_end(&mut out).map_err(|_| bad())?; }
            _ => return Err(bad()),
        }
        if out.len() != size { return Err(bad()); }
        let path = to.join(rel);
        fs::create_dir_all(path.parent().unwrap()).and_then(|_| fs::write(&path, out)).map_err(|e| format!("não consegui guardar a interface: {e}"))?;
        written += 1;
    }
    Ok(written)
}

/// The drives of this computer.
#[cfg(windows)]
fn drives() -> Vec<PathBuf> {
    ('C'..='Z').map(|letter| PathBuf::from(format!("{letter}:\\"))).collect()
}

/// Places a Windows partition or a Wine folder usually shows up.
#[cfg(not(windows))]
fn drives() -> Vec<PathBuf> {
    let list = |p: &Path| -> Vec<PathBuf> { fs::read_dir(p).map(|d| d.flatten().map(|e| e.path()).collect()).unwrap_or_default() };
    let mut out = Vec::new();
    for base in ["/media", "/run/media"] {
        for user in list(Path::new(base)) { out.extend(list(&user)); out.push(user); }
    }
    out.extend(list(Path::new("/mnt")));
    out.push("/mnt".into());
    if let Some(home) = std::env::var_os("HOME") { out.push(Path::new(&home).join(".wine/drive_c")); }
    out
}

/// Looks for the installed editor without touching anything.
pub fn find_installed() -> Option<PathBuf> {
    for drive in drives() {
        for programs in ["Program Files (x86)", "Program Files"] {
            let Ok(apps) = fs::read_dir(drive.join(programs).join("BOSS")) else { continue };
            for app in apps.flatten().filter(|a| a.file_name().to_string_lossy().contains("GT-1000")) {
                let exe = fs::read_dir(app.path()).ok().and_then(|d| d.flatten().map(|e| e.path())
                    .find(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")) && p.to_string_lossy().contains("GT-1000")));
                if exe.is_some() { return exe; }
            }
        }
    }
    None
}

fn stamp(exe: &Path) -> Option<String> {
    let m = fs::metadata(exe).ok()?;
    let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    Some(format!("{}-{t}", m.len()))
}

/// The folder with a complete unpacked interface, if one is there.
pub fn unpacked(data: &Path) -> Option<PathBuf> {
    let dir = data.join("ui");
    dir.join("index.html").is_file().then_some(dir)
}

/// Whether `exe` is not the one the unpacked interface came from.
pub fn is_newer(data: &Path, exe: &Path) -> bool {
    stamp(exe).is_some_and(|s| fs::read_to_string(data.join("ui.source")).map_or(true, |old| old != s))
}

/// Unpacks the interface of `exe`, replacing an older one only once the new one is complete.
pub fn install(data: &Path, exe: &Path) -> Result<PathBuf, String> {
    let bytes = fs::read(exe).map_err(|e| format!("não consegui ler o programa instalado: {e}"))?;
    let zip = resource(&bytes, RESOURCE_TYPE, RESOURCE_NAME).ok_or("este ficheiro não é o editor da GT-1000 para Windows")?;
    let (dir, fresh, old) = (data.join("ui"), data.join("ui.new"), data.join("ui.old"));
    let _ = fs::remove_dir_all(&fresh);
    unzip(zip, &fresh)?;
    if !fresh.join("index.html").is_file() { return Err("o programa instalado não tem a interface esperada".into()); }
    let _ = fs::remove_dir_all(&old);
    if dir.exists() { fs::rename(&dir, &old).map_err(|e| e.to_string())?; }
    fs::rename(&fresh, &dir).map_err(|e| e.to_string())?;
    let _ = fs::remove_dir_all(&old);
    if let Some(s) = stamp(exe) { let _ = fs::write(data.join("ui.source"), s); }
    Ok(dir)
}
