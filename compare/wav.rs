//! Reads the IR as it is, to draw it next to what the unit makes of it.

pub struct Ir {
    pub name: String,
    pub rate: u32,
    pub samples: Vec<f32>,
}

fn u16le(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn u32le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

pub fn parse(name: &str, b: &[u8]) -> Result<Ir, String> {
    if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return Err("not a .wav file".into());
    }
    let mut pos = 12;
    let (mut fmt, mut ch, mut rate, mut bits) = (0u16, 0u16, 0u32, 0u16);
    let mut data: Option<&[u8]> = None;
    while pos + 8 <= b.len() {
        let id = &b[pos..pos + 4];
        let len = u32le(b, pos + 4) as usize;
        let body = pos + 8;
        let end = (body + len).min(b.len());
        if id == b"fmt " && len >= 16 {
            fmt = u16le(b, body);
            ch = u16le(b, body + 2);
            rate = u32le(b, body + 4);
            bits = u16le(b, body + 14);
            if fmt == 0xFFFE && len >= 26 {
                fmt = u16le(b, body + 24);
            }
        } else if id == b"data" {
            data = Some(&b[body..end]);
        }
        pos = body + len + (len & 1);
    }
    let data = data.ok_or("the .wav has no sound in it")?;
    if ch == 0 || rate == 0 {
        return Err("the .wav has no format".into());
    }
    let bps = (bits / 8) as usize;
    let frame = bps * ch as usize;
    if frame == 0 {
        return Err("unsupported format".into());
    }
    let n = (data.len() / frame).min(65536);
    let mut samples = Vec::with_capacity(n);
    for i in 0..n {
        let o = i * frame; // first channel only
        let v = match (fmt, bits) {
            (1, 16) => i16::from_le_bytes([data[o], data[o + 1]]) as f32 / 32768.0,
            (1, 24) => {
                let x = ((data[o] as i32) << 8 | (data[o + 1] as i32) << 16 | (data[o + 2] as i32) << 24) >> 8;
                x as f32 / 8_388_608.0
            }
            (1, 32) => i32::from_le_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]]) as f32 / 2_147_483_648.0,
            (3, 32) => f32::from_le_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]]),
            (1, 8) => (data[o] as f32 - 128.0) / 128.0,
            _ => return Err(format!("unsupported format ({bits} bits, type {fmt})")),
        };
        samples.push(v);
    }
    if samples.is_empty() {
        return Err("the .wav is empty".into());
    }
    Ok(Ir { name: name.to_string(), rate, samples })
}

/// Magnitude response in dB at each frequency (direct DFT, first 8192 samples).
pub fn response(ir: &Ir, freqs: &[f32]) -> Vec<f32> {
    let n = ir.samples.len().min(8192);
    let x = &ir.samples[..n];
    freqs
        .iter()
        .map(|&f| {
            if f >= ir.rate as f32 / 2.0 {
                return -60.0;
            }
            let w = 2.0 * std::f64::consts::PI * f as f64 / ir.rate as f64;
            let (mut re, mut im) = (0.0f64, 0.0f64);
            let (c, s) = (w.cos(), w.sin());
            let (mut cr, mut ci) = (1.0f64, 0.0f64);
            for &v in x {
                re += v as f64 * cr;
                im -= v as f64 * ci;
                let nr = cr * c - ci * s;
                ci = cr * s + ci * c;
                cr = nr;
            }
            (20.0 * (re * re + im * im).sqrt().max(1e-9).log10()) as f32
        })
        .collect()
}
