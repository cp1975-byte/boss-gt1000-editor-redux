//! Finds the editor for Windows the person already has, installed or as BOSS's own download (the
//! `.zip` or the installer inside it), and unpacks its interface into their own data folder.
//! Nothing of it ships with this program.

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

/// Each file of a ZIP, as its name and its unpacked bytes, until `each` says to stop.
fn zip_files(z: &[u8], damaged: &str, mut each: impl FnMut(&str, Vec<u8>) -> Result<bool, String>) -> Result<(), String> {
    let bad = || damaged.to_string();
    let end = (0..z.len().saturating_sub(21)).rev().find(|&i| &z[i..i + 4] == b"PK\x05\x06").ok_or_else(bad)?;
    let count = u16le(z, end + 10).ok_or_else(bad)?;
    let mut at = u32le(z, end + 16).ok_or_else(bad)?;
    for _ in 0..count {
        if z.get(at..at + 4) != Some(b"PK\x01\x02") { return Err(bad()); }
        let f = |o| u16le(z, at + o).ok_or_else(bad);
        let g = |o| u32le(z, at + o).ok_or_else(bad);
        let (method, packed, size, n, extra, comment, local) = (f(10)?, g(20)?, g(24)?, f(28)?, f(30)?, f(32)?, g(42)?);
        let name = String::from_utf8_lossy(z.get(at + 46..at + 46 + n).ok_or_else(bad)?).replace('\\', "/");
        at += 46 + n + extra + comment;
        if name.is_empty() || name.ends_with('/') { continue; }
        let data = local + 30 + u16le(z, local + 26).ok_or_else(bad)? + u16le(z, local + 28).ok_or_else(bad)?;
        let raw = z.get(data..data + packed).ok_or_else(bad)?;
        let mut out = Vec::with_capacity(size.min(64 << 20));
        match method {
            0 => out.extend_from_slice(raw),
            8 => { flate2::read::DeflateDecoder::new(raw).take(256 << 20).read_to_end(&mut out).map_err(|_| bad())?; }
            _ => return Err(bad()),
        }
        if out.len() != size { return Err(bad()); }
        if !each(&name, out)? { break; }
    }
    Ok(())
}

/// Unpacks a ZIP's files under `PREFIX` into `to`. Refuses names that would leave the folder.
fn unzip(z: &[u8], to: &Path) -> Result<usize, String> {
    let damaged = "the interface inside the program is damaged";
    let mut written = 0;
    zip_files(z, damaged, |name, out| {
        let Some(rel) = name.strip_prefix(PREFIX) else { return Ok(true) };
        if rel.is_empty() { return Ok(true); }
        if rel.starts_with('/') || rel.split('/').any(|p| p == ".." || p.contains(':')) { return Err(damaged.into()); }
        let path = to.join(rel);
        fs::create_dir_all(path.parent().unwrap()).and_then(|_| fs::write(&path, out)).map_err(|e| format!("couldn't save the interface: {e}"))?;
        written += 1;
        Ok(true)
    })?;
    Ok(written)
}

/// Whether a file name is the editor's own program, as the installer names it.
fn is_editor_name(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    low.ends_with(".exe") && low.contains("gt-1000") && !low.contains("install") && !low.contains("unins")
}

/// Whether a file name is the installer BOSS ships the editor in.
fn is_installer_name(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    low.ends_with(".exe") && low.contains("gt-1000") && low.contains("install")
}

/// The editor's program out of BOSS's installer (an Inno Setup program).
fn from_installer(bytes: Vec<u8>) -> Option<Vec<u8>> {
    let mut inno = inno::Inno::new(std::io::Cursor::new(bytes)).ok()?;
    // The program goes to the top of the install folder; its interface has more files beside it.
    let found = inno
        .filtered_files(|e| e.file().normalized_destination().is_some_and(|d| !d.contains('/') && !d.contains('\\') && is_editor_name(&d)))
        .next()?
        .ok()?
        .1;
    Some(found)
}

/// The editor's program out of BOSS's download (a ZIP with the installer).
fn from_download(z: &[u8]) -> Result<Vec<u8>, String> {
    let mut found = None;
    zip_files(z, "the downloaded file is damaged", |name, out| {
        let file = name.rsplit('/').next().unwrap_or(name);
        if is_editor_name(file) || is_installer_name(file) {
            found = Some(out);
            return Ok(false);
        }
        Ok(true)
    })?;
    found.ok_or_else(|| "this download doesn't have the GT-1000 editor for Windows".into())
}

/// The editor's program, from the program itself, its installer or BOSS's download.
fn editor_program(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    let bytes = if bytes.starts_with(b"PK\x03\x04") { from_download(&bytes)? } else { bytes };
    if resource(&bytes, RESOURCE_TYPE, RESOURCE_NAME).is_some() { return Ok(bytes); }
    from_installer(bytes).ok_or_else(|| "this file isn't the GT-1000 editor for Windows, its installer or its download".into())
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
    downloaded()
}

/// The person's downloads folder.
fn downloads() -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        let home = PathBuf::from(std::env::var_os("HOME")?);
        // The folder the desktop names in user-dirs.dirs, as "$HOME/..." or a full path.
        let named = fs::read_to_string(home.join(".config/user-dirs.dirs")).ok().and_then(|t| {
            let line = t.lines().find(|l| l.trim_start().starts_with("XDG_DOWNLOAD_DIR="))?;
            let v = line.split_once('=')?.1.trim().trim_matches('"');
            Some(match v.strip_prefix("$HOME") { Some(rest) => home.join(rest.trim_start_matches('/')), None => PathBuf::from(v) })
        });
        named.filter(|p| p.is_dir()).or_else(|| Some(home.join("Downloads")))
    }
    #[cfg(not(target_os = "linux"))]
    { dirs::download_dir() }
}

/// The newest of BOSS's downloads of the editor in the downloads folder: the ZIP as it comes
/// (gt1000_bts_w….zip), unpacked or not.
pub fn downloaded() -> Option<PathBuf> {
    let dir = downloads()?;
    let is_it = |p: &Path| {
        let name = p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        (name.ends_with(".zip") && name.contains("gt1000") && name.contains("_w")) || is_installer_name(&name)
    };
    let mut found: Vec<PathBuf> = Vec::new();
    for e in fs::read_dir(&dir).ok()?.flatten() {
        let p = e.path();
        if p.is_file() && is_it(&p) { found.push(p); }
        // The folder the ZIP unpacks into, with the installer inside.
        else if p.is_dir() && p.file_name().is_some_and(|n| n.to_string_lossy().to_ascii_lowercase().contains("gt1000")) {
            found.extend(fs::read_dir(&p).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file() && is_it(p)));
        }
    }
    found.into_iter().max_by_key(|p| fs::metadata(p).and_then(|m| m.modified()).ok())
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

/// Unpacks the interface of `exe` (the program, its installer or BOSS's download), replacing an
/// older one only once the new one is complete.
pub fn install(data: &Path, exe: &Path) -> Result<PathBuf, String> {
    let bytes = fs::read(exe).map_err(|e| format!("couldn't read {}: {e}", exe.display()))?;
    let program = editor_program(bytes)?;
    let zip = resource(&program, RESOURCE_TYPE, RESOURCE_NAME).ok_or("this file isn't the GT-1000 editor for Windows")?;
    let (dir, fresh, old) = (data.join("ui"), data.join("ui.new"), data.join("ui.old"));
    let _ = fs::remove_dir_all(&fresh);
    unzip(zip, &fresh)?;
    if !fresh.join("index.html").is_file() { return Err("the installed program doesn't have the expected interface".into()); }
    let _ = fs::remove_dir_all(&old);
    if dir.exists() { fs::rename(&dir, &old).map_err(|e| e.to_string())?; }
    fs::rename(&fresh, &dir).map_err(|e| e.to_string())?;
    let _ = fs::remove_dir_all(&old);
    if let Some(s) = stamp(exe) { let _ = fs::write(data.join("ui.source"), s); }
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs with BOSS's download in GT1000_REDUX_DOWNLOAD (gt1000_bts_w….zip), which can't ship here.
    #[test]
    fn unpacks_boss_download_and_installer() {
        let Some(zip) = std::env::var_os("GT1000_REDUX_DOWNLOAD").map(PathBuf::from) else { return };
        let tmp = std::env::temp_dir().join(format!("boss-gt1000-editor-redux-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        // The ZIP as it comes.
        let ui = install(&tmp.join("a"), &zip).unwrap();
        assert!(ui.join("index.html").is_file());
        // The installer inside it.
        let mut installer = None;
        zip_files(&fs::read(&zip).unwrap(), "damaged", |name, out| {
            installer = Some(out);
            assert!(is_installer_name(name));
            Ok(false)
        })
        .unwrap();
        let exe = tmp.join("BOSS TONE STUDIO for GT-1000 Installer.exe");
        fs::create_dir_all(&tmp).unwrap();
        fs::write(&exe, installer.unwrap()).unwrap();
        let ui2 = install(&tmp.join("b"), &exe).unwrap();
        // The program inside the installer, as an installed copy would be.
        let program = editor_program(fs::read(&exe).unwrap()).unwrap();
        let installed = tmp.join("BOSS TONE STUDIO for GT-1000.exe");
        fs::write(&installed, program).unwrap();
        let ui3 = install(&tmp.join("c"), &installed).unwrap();
        let count = |d: &Path| fs::read_dir(d).unwrap().count();
        assert_eq!(count(&ui), count(&ui2));
        assert_eq!(count(&ui), count(&ui3));
        // Something else is refused.
        let other = tmp.join("other.exe");
        fs::write(&other, b"MZ nothing").unwrap();
        assert!(install(&tmp.join("d"), &other).is_err());
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn names() {
        assert!(is_editor_name("BOSS TONE STUDIO for GT-1000.exe"));
        assert!(!is_editor_name("BOSS TONE STUDIO for GT-1000 Installer.exe"));
        assert!(is_installer_name("BOSS TONE STUDIO for GT-1000 Installer.exe"));
        assert!(!is_editor_name("unins000.exe"));
    }
}
