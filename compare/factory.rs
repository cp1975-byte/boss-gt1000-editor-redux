//! The GT-1000's own cabinets, read each time from the firmware file the person has
//! (gt1000_sys_v402.zip from the BOSS site, or the GT-1000_UPA_up.bin inside it). No cabinet data
//! is kept in this program.
//!
//! The cabinets are records of the same 119 numbers a converted IR has, one after another (476
//! bytes each), in BG709_C1A_up.bin. In firmware 4.02 the longest run starts at byte 0x167DBC
//! (address 0x0C267DBC) and holds 972 records, 740 of them different (MECHANICS.md).

use std::io::Read;
use std::path::{Path, PathBuf};

pub struct Factory {
    pub source: String,
    /// byte offset of the table inside BG709_C1A_up.bin
    pub offset: usize,
    /// every record in the table (with repeats)
    pub count: usize,
    /// the records once each
    pub unique: Vec<Vec<f32>>,
}

fn inflate_zip_entry(zip: &[u8]) -> Result<Vec<u8>, String> {
    // Sizes come from the zip's directory at the end: the header before each file may say 0
    // (the firmware zip does, and keeps the real sizes after the data and in the directory).
    let u16_at = |o: usize| zip.get(o..o + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize).unwrap_or(0);
    let u32_at = |o: usize| zip.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).unwrap_or(0);
    let end = (0..zip.len().saturating_sub(21)).rev().take(70000).find(|&i| zip[i..i + 4] == [0x50, 0x4b, 0x05, 0x06]).ok_or("the zip has no directory")?;
    let (entries, mut at) = (u16_at(end + 10), u32_at(end + 16));
    for _ in 0..entries {
        if zip.get(at..at + 4) != Some(&[0x50, 0x4b, 0x01, 0x02]) {
            break;
        }
        let (method, size, name_len, extra_len, note_len, local) =
            (u16_at(at + 10), u32_at(at + 20), u16_at(at + 28), u16_at(at + 30), u16_at(at + 32), u32_at(at + 42));
        let name = String::from_utf8_lossy(zip.get(at + 46..at + 46 + name_len).unwrap_or(&[])).to_ascii_lowercase();
        at += 46 + name_len + extra_len + note_len;
        if !name.ends_with(".bin") {
            continue;
        }
        let data = local + 30 + u16_at(local + 26) + u16_at(local + 28);
        let body = zip.get(data..data + size).ok_or("the zip is cut short")?;
        return match method {
            0 => Ok(body.to_vec()),
            8 => {
                let mut out = Vec::new();
                flate2::read::DeflateDecoder::new(body).read_to_end(&mut out).map_err(|e| format!("zip: {e}"))?;
                Ok(out)
            }
            m => Err(format!("the zip uses compression {m}")),
        };
    }
    Err("no firmware .bin inside the zip".into())
}

/// One of the parts `unpack` gives, by a piece of its name.
pub fn tar_member<'a>(tar: &'a [u8], part: &str) -> Option<&'a [u8]> {
    let mut at = 0usize;
    while at + 512 <= tar.len() {
        let h = &tar[at..at + 512];
        if h.iter().all(|b| *b == 0) {
            return None;
        }
        let name = String::from_utf8_lossy(&h[..100]).trim_end_matches('\0').to_string();
        let size_txt = String::from_utf8_lossy(&h[124..136]).trim_matches(|c: char| c == '\0' || c == ' ').to_string();
        let size = usize::from_str_radix(&size_txt, 8).ok()?;
        let data = at + 512;
        if name.contains(part) {
            return tar.get(data..data + size);
        }
        at = data + size.div_ceil(512) * 512;
    }
    None
}

/// 32 echo times, first at 0, each a whole sample below 1300 (sample/16384).
fn echo_times_at(f: &[f32], i: usize) -> bool {
    if f[i] != 0.0 {
        return false;
    }
    f[i..i + 32].iter().all(|&t| {
        let v = t * 16384.0;
        v.is_finite() && (0.0..=1300.0).contains(&v) && (v - v.round()).abs() < 1e-3
    })
}

fn find_table(c1a: &[u8]) -> Option<(usize, usize)> {
    let f: Vec<f32> = c1a.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    if f.len() < 200 {
        return None;
    }
    let mut starts: Vec<usize> = Vec::new();
    for i in 87..=f.len() - 32 {
        if echo_times_at(&f, i) && f[i - 87..i].iter().any(|v| *v != 0.0) {
            starts.push(i - 87);
        }
    }
    // longest run of records one after another
    let (mut best, mut run_start, mut run_len, mut last) = ((0usize, 0usize), 0usize, 0usize, usize::MAX);
    for s in starts {
        if last != usize::MAX && s == last + 119 {
            run_len += 1;
        } else if last == usize::MAX || s > last + 119 || s < last {
            run_start = s;
            run_len = 1;
        } else {
            continue;
        }
        last = s;
        if run_len > best.1 {
            best = (run_start, run_len);
        }
    }
    (best.1 >= 20).then_some((best.0 * 4, best.1))
}

/// The firmware's parts, one after another, from the .zip or the .bin inside it.
pub fn unpack(path: &Path) -> Result<Vec<u8>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("couldn't open {}: {e}", path.display()))?;
    if bytes.starts_with(b"PK") { inflate_zip_entry(&bytes) } else { Ok(bytes) }
}

pub fn load(path: &Path) -> Result<Factory, String> {
    let tar = unpack(path)?;
    let c1a = tar_member(&tar, "C1A").ok_or("no C1A part in the firmware")?;
    let (offset, count) = find_table(c1a).ok_or("no cabinet table in the firmware")?;
    let mut unique: Vec<Vec<f32>> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for k in 0..count {
        let rec: Vec<f32> = c1a[offset + k * 476..offset + (k + 1) * 476]
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        let key: Vec<u32> = rec.iter().map(|x| x.to_bits()).collect();
        if seen.insert(key) {
            unique.push(rec);
        }
    }
    let source = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    Ok(Factory { source, offset, count, unique })
}

/// Where the firmware file is likely to be: GT_FIRMWARE, then the usual download folders.
pub fn find_firmware() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("GT_FIRMWARE") {
        return Some(PathBuf::from(p));
    }
    let mut dirs = vec![PathBuf::from(".")];
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        let home = PathBuf::from(home);
        for d in ["Downloads", "Transferências", "Descargas", "Téléchargements", "Desktop"] {
            dirs.push(home.join(d));
        }
    }
    for d in dirs {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        let mut found: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                let n = p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
                (n.starts_with("gt1000_sys") && n.ends_with(".zip")) || n == "gt-1000_upa_up.bin"
            })
            .collect();
        found.sort();
        if let Some(p) = found.pop() {
            return Some(p);
        }
    }
    None
}

/// Loudness of a response in dB: the average power over 80 Hz-8 kHz, every frequency
/// band of the same musical width counting the same (like pink noise through it).
pub fn level(curve_db: &[f32], freqs: &[f32]) -> f32 {
    let (mut s, mut n) = (0.0f64, 0.0f64);
    for (d, f) in curve_db.iter().zip(freqs) {
        if (80.0..=8000.0).contains(f) {
            s += 10f64.powf(*d as f64 / 10.0);
            n += 1.0;
        }
    }
    (10.0 * (s / n.max(1.0)).log10()) as f32
}

/// Average dB over 200-300 Hz (where the converter sets its level).
pub fn low_level(curve_db: &[f32], freqs: &[f32]) -> f32 {
    let v: Vec<f32> = curve_db.iter().zip(freqs).filter(|(_, f)| (200.0..=300.0).contains(*f)).map(|(d, _)| *d).collect();
    v.iter().sum::<f32>() / (v.len().max(1) as f32)
}
