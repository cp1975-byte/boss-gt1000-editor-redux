//! Remembers what the closer ways made of each recording, so that the RAW and MPT versions of one
//! get the same numbers. Their searches have many about equally close ends, and a difference too
//! small to hear in the recording is enough to reach another one, which can be heard.

use super::*;

/// Changes whenever the searches do, so that their older results aren't used again.
const VERSION: u32 = 1;
/// Two recordings are the same cabinet when the levels at the pitches compared differ by less
/// (mean squared, as a proportion). RAW and MPT of a real one: 0.00002; a change of 0.25 dB
/// around one pitch: about 0.0001.
const SAME: f64 = 0.0001;
/// Here pitches count fully down to this many dB under the loudest, so that recordings that only
/// differ where they are faint stay apart.
const FAINT: f64 = 40.0;
const SENT: usize = 119;
const ENTRY: usize = 1 + closer::PITCHES + SENT;
/// The oldest are forgotten after this many.
const MOST: usize = 500;

/// One after another: how it was made, the recording's levels, the numbers for the unit.
fn entries(file: &Path) -> Vec<Vec<f32>> {
    let data = std::fs::read(file).unwrap_or_default();
    let numbers = |e: &[u8]| e.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
    let all = data.chunks_exact(4 * ENTRY).map(numbers);
    all.filter(|e: &Vec<f32>| (e[0] as u32) / 10 == VERSION && e.iter().all(|v| v.is_finite())).collect()
}

fn mark(way: Way) -> f32 {
    (VERSION * 10 + way as u32) as f32
}

fn apart(a: &[f32], b: &[f32]) -> f64 {
    let weight = closer::weights(a.iter().map(|v| (*v as f64).powi(2)), FAINT);
    let off = a.iter().zip(b).zip(&weight).map(|((a, b), w)| (*a as f64 - *b as f64).powi(2) * w);
    off.sum::<f64>() / a.len() as f64
}

/// What `way` made before of the same cabinet, whose levels are `levels`.
pub(super) fn find(file: &Path, way: Way, levels: &[f32]) -> Option<Vec<f32>> {
    let same = entries(file).into_iter().filter(|e| e[0] == mark(way)).map(|e| (apart(levels, &e[1..1 + levels.len()]), e));
    let (off, e) = same.min_by(|a, b| a.0.total_cmp(&b.0))?;
    (off < SAME).then(|| e[ENTRY - SENT..].to_vec())
}

/// A file that can't be written only means searching again next time.
pub(super) fn keep(file: &Path, way: Way, levels: &[f32], sent: &[f32]) {
    let mut all = entries(file);
    all.push([&[mark(way)], levels, sent].concat());
    let recent = &all[all.len().saturating_sub(MOST)..];
    let data: Vec<u8> = recent.iter().flatten().flat_map(|v| v.to_le_bytes()).collect();
    if let Err(e) = crate::files::replace(file, &data) {
        eprintln!("{}: {e}", file.display());
    }
}
