//! Turns a cabinet recording (a .wav impulse response) into the 119 numbers the unit's own
//! cabinet block takes. Every constant and rule is in MECHANICS.md, with where it was read.
//!
//! The unit doesn't play the recording: it runs a high-pass, two equal shelves, one peak, four
//! low resonances and 32 echoes. The work here is finding settings for those that come closest:
//! the way the original does, and optionally further (`closer`, then `tune` for the closer way).

// The paths are spelled out so that the comparison program (compare/main.rs) can use this file too.
#[path = "ir/closer.rs"]
mod closer;
#[path = "ir/known.rs"]
mod known;
#[path = "ir/tune.rs"]
mod tune;

use serde_json::{json, Value};
use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

const RATE: f64 = 96000.0;
/// Longest part of a recording used, in samples at `RATE`.
const LONGEST: f64 = 16384.0;
/// Transforms are at least this many times longer than the sound.
const PADDING: f64 = 35.0;
/// Below this the recording isn't trusted and falls at 12 dB per octave.
const LOW_LIMIT: f64 = 30.0;
/// The closer ways skip what comes before the sound: anything this much fainter than its peak.
const WAIT: f64 = 0.001;
/// A recording that starts later than this many samples at `RATE` has a silence to keep (RAW);
/// one that starts sooner is taken as minimum phase (MPT). About 0.1 ms.
const SILENCE_LEAST: usize = 10;
/// The longest silence kept, in samples at `RATE` (5 ms): the echoes after it need room.
const SILENCE_MOST: usize = 480;
/// Stands for the logarithm of silence.
const LOG_FLOOR: f64 = -110.0;
/// What an error starts from before anything was tried.
const WORST: f64 = 1000.0;
const ECHO_SPAN: usize = 999;
/// The 20 ms way's echoes stay below this many samples at `RATE` (20 ms), and at least `LATE` of
/// them come after `ECHO_SPAN`, where the other ways stop.
const LONG_SPAN: usize = 1920;
const LATE: usize = 4;
/// Further than this from the recording (dB), the 20 ms way searches its filters again.
const FAR: f64 = 1.2;
const ECHO_STEP: usize = 7;
const ECHOES: usize = 32;

// ---------------------------------------------------------------- the .wav file

#[derive(Debug, PartialEq)]
enum Refused {
    NotFound,
    Unsupported,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Format {
    tag: u16,
    channels: u16,
    rate: u32,
    block: u16,
    bits: u16,
}

/// The sound's format and its data; nothing when it isn't a .wav file. Data cut short comes
/// with the length it should have had.
fn parse(file: &[u8]) -> Option<(Format, &[u8], usize)> {
    if file.get(..4)? != b"RIFF" || file.get(8..12)? != b"WAVE" {
        return None;
    }
    let u16_at = |b: &[u8], i: usize| Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?));
    let u32_at = |b: &[u8], i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?));
    let (mut at, mut format) = (12, None);
    loop {
        let name = file.get(at..at + 4)?;
        let size = u32_at(file, at + 4)? as usize;
        let body = &file[at + 8..file.len().min((at + 8).saturating_add(size))];
        if name == b"fmt " {
            format = Some(Format {
                tag: u16_at(body, 0)?,
                channels: u16_at(body, 2)?,
                rate: u32_at(body, 4)?,
                block: u16_at(body, 12)?,
                bits: u16_at(body, 14)?,
            });
        } else if name == b"data" {
            if let Some(f) = format.filter(|f| f.block > 0) {
                return Some((f, body, size));
            }
        }
        at = at.checked_add(8)?.checked_add(size)?.checked_add(size & 1)?;
    }
}

/// The part of the left channel that is used, between -1 and 1, its sample rate and how many
/// samples of silence were skipped at its start.
fn left_channel(file: &[u8], way: Way) -> Result<(Vec<f64>, f64, usize), Refused> {
    let (f, data, size) = parse(file).ok_or(Refused::Unsupported)?;
    let width = f.bits as usize / 8;
    let known = matches!((f.tag, f.bits), (1, 8 | 16 | 24 | 32) | (3, 32));
    let shaped = matches!(f.channels, 1 | 2) && f.block as usize == width * f.channels as usize;
    if !known || !shaped || f.rate == 0 || data.len() < size {
        return Err(Refused::Unsupported);
    }
    let one = |b: &[u8]| match (f.tag, width) {
        (3, _) => f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64,
        (_, 1) => (b[0] as f64 - 128.0) / 128.0,
        (_, 2) => i16::from_le_bytes([b[0], b[1]]) as f64 / 32768.0,
        (_, 3) => (i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 8) as f64 / 8388608.0,
        _ => i32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64 / 2147483648.0,
    };
    let rate = f.rate as f64;
    let most = (rate * LONGEST / RATE + 0.5) as usize;
    let mut x: Vec<f64> = data.chunks_exact(f.block as usize).map(one).collect();
    let mut skipped = 0;
    if way != Way::Original {
        // A recording that isn't minimum phase (RAW) starts late. The delay goes away further
        // on, but here it would push the end of the sound out of the part that is used.
        let peak = x.iter().fold(0.0, |p: f64, v| p.max(v.abs()));
        let start = x.iter().position(|v| v.abs() > WAIT * peak).unwrap_or(0);
        x.drain(..start);
        skipped = start;
    }
    x.truncate(most);
    // Silence has no level to adjust to, and would make every number that follows invalid.
    if !x.iter().all(|v| v.is_finite()) || x.iter().all(|v| *v == 0.0) {
        return Err(Refused::Unsupported);
    }
    Ok((x, rate, skipped))
}

/// What the interface asks about a file before converting it.
pub fn describe(path: &str) -> Value {
    let file = std::fs::read(path).unwrap_or_default();
    match parse(&file) {
        Some((f, _, size)) => json!({
            "format": f.tag, "channels": f.channels, "bits": f.bits, "sampleRate": f.rate,
            "samples": size / f.block as usize, "result": 1,
        }),
        None => json!({ "result": 0 }),
    }
}

// ---------------------------------------------------------------- progress and shared work

/// Where each stage starts (percent) and how many steps it has.
const STAGES: [(i32, i32); 17] = [
    (0, 0), (0, 24), (3, 6), (4, 0), (4, 0), (4, 18), (6, 90), (28, 36), (32, 90),
    (32, 0), (32, 0), (34, 702), (50, 702), (67, 702), (83, 702), (100, 1), (100, 1),
];

/// How a recording is converted.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Way {
    #[default]
    Original,
    /// The experimental way's result, then every echo moved to the sample that fits best and the
    /// levels tuned again (`tune`): the closest, and the slowest.
    Closer,
    /// Not offered after 0.5.0: the search the closer way starts from (it goes on past the
    /// original's search and also uses filters the original leaves empty).
    Experimental,
    /// Experimental, keeping the silence at the start of a RAW recording.
    KeepSilence,
    /// The closer way of 0.4.0 and before: the closer search alone, inside what the original sends.
    EarlyCloser,
    /// Like the closer way, but every echo is chosen again, up to 20 ms, and some of them always
    /// come past where the others stop. (5 and 6 marked results of its first searches, never released.)
    Long = 7,
}

impl Way {
    /// Echoes stay below this many samples.
    fn span(self) -> usize {
        if self == Way::Long { LONG_SPAN } else { ECHO_SPAN }
    }

    /// How many echoes have to come after `ECHO_SPAN`.
    fn late(self) -> usize {
        if self == Way::Long { LATE } else { 0 }
    }
}

#[derive(Default)]
struct Job {
    cancelled: AtomicBool,
    stage: AtomicUsize,
    step: AtomicI32,
    shown: AtomicI32,
    way: Way,
    /// Where earlier results of the closer ways are kept.
    known: Option<PathBuf>,
    /// How far the search past the original's is (percent).
    polished: AtomicI32,
}

impl Job {
    fn enter(&self, stage: usize) -> Result<(), Refused> {
        self.step.store(0, Relaxed);
        self.stage.store(stage, Relaxed);
        if self.cancelled.load(Relaxed) { Err(Refused::Cancelled) } else { Ok(()) }
    }

    fn percent(&self) -> i32 {
        let stage = self.stage.load(Relaxed).min(15);
        let ((start, steps), (next, _)) = (STAGES[stage], STAGES[stage + 1]);
        let part = if steps > 0 { self.step.load(Relaxed).min(steps) as f64 / steps as f64 } else { 0.0 };
        let mut now = (start as f64 + part * (next - start) as f64) as i32;
        if stage < 15 {
            // 100 tells the interface that the file is there.
            let polished = self.polished.load(Relaxed);
            now = match self.way {
                Way::Original => now,
                // The closer way tunes for a few seconds more after the experimental search.
                Way::Closer | Way::Long => (now + 4 * polished) / 5 * 9 / 10,
                Way::Experimental | Way::KeepSilence => (now + 4 * polished) / 5,
                Way::EarlyCloser => (now + polished) / 2,
            }
            .min(99);
        }
        self.shown.fetch_max(now.clamp(1, 100), Relaxed).max(now.clamp(1, 100))
    }

    /// `f(0)..f(n - 1)` worked out on every processor, in order. Stops early when cancelled.
    fn spread<T: Send>(&self, n: usize, steps: i32, f: impl Fn(usize) -> T + Sync) -> Result<Vec<T>, Refused> {
        let next = AtomicUsize::new(0);
        let done = Mutex::new(Vec::with_capacity(n));
        let workers = std::thread::available_parallelism().map_or(1, |p| p.get()).min(n.max(1));
        std::thread::scope(|s| {
            for _ in 0..workers {
                s.spawn(|| loop {
                    let i = next.fetch_add(1, Relaxed);
                    if i >= n || self.cancelled.load(Relaxed) {
                        break;
                    }
                    let r = f(i);
                    done.lock().unwrap().push((i, r));
                    self.step.fetch_add(steps, Relaxed);
                });
            }
        });
        let mut done = done.into_inner().unwrap();
        if done.len() < n {
            return Err(Refused::Cancelled);
        }
        done.sort_by_key(|(i, _)| *i);
        Ok(done.into_iter().map(|(_, r)| r).collect())
    }
}

/// The closest settings so far. A later equal one replaces an earlier one.
#[derive(Clone, Copy)]
struct Best<T> {
    error: f64,
    at: T,
}

impl<T: Copy> Best<T> {
    fn offer(&mut self, error: f64, at: T) {
        if error <= self.error {
            *self = Best { error, at };
        }
    }
}

fn grid(from: i32, to: i32, step: i32) -> impl Iterator<Item = i32> + Clone {
    (from..=to).step_by(step as usize)
}

// ---------------------------------------------------------------- spectrum

#[derive(Clone, Copy)]
struct Complex {
    re: f64,
    im: f64,
}

/// In place, for a power of two. `sign` is -1 forwards; +1 backwards (scaled back too).
fn transform(x: &mut [Complex], sign: f64) {
    let n = x.len();
    let shift = usize::BITS - n.trailing_zeros();
    for i in 1..n {
        let j = i.reverse_bits() >> shift;
        if i < j {
            x.swap(i, j);
        }
    }
    let turn: Vec<Complex> = (0..n / 2)
        .map(|k| (sign * 2.0 * PI * k as f64 / n as f64).sin_cos())
        .map(|(im, re)| Complex { re, im })
        .collect();
    let mut half = 1;
    while half < n {
        let stride = n / (2 * half);
        for block in x.chunks_exact_mut(2 * half) {
            let (low, high) = block.split_at_mut(half);
            for (k, (a, b)) in low.iter_mut().zip(high).enumerate() {
                let w = turn[k * stride];
                let t = Complex { re: b.re * w.re - b.im * w.im, im: b.re * w.im + b.im * w.re };
                *b = Complex { re: a.re - t.re, im: a.im - t.im };
                *a = Complex { re: a.re + t.re, im: a.im + t.im };
            }
        }
        half *= 2;
    }
    if sign > 0.0 {
        x.iter_mut().for_each(|v| *v = Complex { re: v.re / n as f64, im: v.im / n as f64 });
    }
}

fn spectrum(x: &[f64]) -> Vec<Complex> {
    let n = 1usize << (x.len() as f64 * PADDING).log2().ceil() as u32;
    let mut s: Vec<Complex> = x.iter().map(|&re| Complex { re, im: 0.0 }).collect();
    s.resize(n, Complex { re: 0.0, im: 0.0 });
    transform(&mut s, -1.0);
    s
}

/// The same loudness at each pitch with no delay left in it: everything happens as early as it
/// can (the folded real cepstrum).
fn without_delay(s: &mut [Complex]) {
    let n = s.len();
    for v in s.iter_mut() {
        let power = v.re * v.re + v.im * v.im;
        *v = Complex { re: if power > 0.0 { 0.5 * power.ln() } else { LOG_FLOOR }, im: 0.0 };
    }
    transform(s, 1.0);
    for (i, v) in s.iter_mut().enumerate() {
        let keep = if i == 0 || i == n / 2 { 1.0 } else if i < n / 2 { 2.0 } else { 0.0 };
        *v = Complex { re: v.re * keep, im: 0.0 };
    }
    transform(s, -1.0);
    for v in s.iter_mut() {
        let (im, re) = v.im.sin_cos();
        let size = v.re.exp();
        *v = Complex { re: size * re, im: size * im };
    }
}

fn sound(mut s: Vec<Complex>, length: usize) -> Vec<f64> {
    transform(&mut s, 1.0);
    s[..length].iter().map(|v| v.re).collect()
}

fn sinc(x: f64) -> f64 {
    if x == 0.0 { 1.0 } else { x.sin() / x }
}

/// The recording at `RATE`.
fn resample(job: &Job, x: Vec<f64>, rate: f64) -> Result<Vec<f64>, Refused> {
    if rate == RATE {
        return Ok(x);
    }
    let mut s = spectrum(&x);
    without_delay(&mut s);
    let x = sound(s, x.len());
    let length = ((RATE / rate * x.len() as f64 + 0.5) as usize).max(1);
    let parts = length.div_ceil(1000);
    let out = job.spread(parts, 1, |p| {
        (p * 1000..length.min((p + 1) * 1000))
            .map(|n| {
                if length < x.len() {
                    x.iter().enumerate().map(|(i, v)| v * sinc((i as f64 * RATE / rate - n as f64) * PI)).sum::<f64>()
                } else {
                    let at = n as f64 * rate / RATE;
                    rate / RATE * x.iter().enumerate().map(|(i, v)| v * sinc((i as f64 - at) * PI)).sum::<f64>()
                }
            })
            .collect::<Vec<f64>>()
    })?;
    Ok(out.concat())
}

/// What the filters have to imitate, and whether the recording is loud above 1 kHz.
fn target(x: &[f64]) -> (Vec<f64>, bool) {
    let mut s = spectrum(x);
    let n = s.len();
    let bin = RATE / n as f64;
    let edge = s[(LOW_LIMIT / bin).ceil() as usize];
    s[0] = Complex { re: 0.0, im: 0.0 };
    for k in 1..n / 2 {
        let f = k as f64 * bin;
        if f >= LOW_LIMIT {
            break;
        }
        let gain = (f / LOW_LIMIT).powi(2);
        s[k] = Complex { re: edge.re * gain, im: edge.im * gain };
        s[n - k] = Complex { re: s[k].re, im: -s[k].im };
    }
    without_delay(&mut s);
    let at = |f: f64| (n as f64 * f / RATE + 0.5) as usize;
    let size = |v: &Complex| (v.re * v.re + v.im * v.im).sqrt();
    let reference = &s[at(200.0)..at(300.0)];
    let level = reference.len() as f64 / reference.iter().map(size).sum::<f64>();
    s.iter_mut().for_each(|v| *v = Complex { re: v.re * level, im: v.im * level });
    let bright = s[at(1000.0)..n / 2].iter().any(|v| size(v) > gain(4));
    (sound(s, x.len()), bright)
}

// ---------------------------------------------------------------- the unit's filters

/// 6 dB is a doubling here, exactly.
fn gain(db: i32) -> f64 {
    2f64.powf(db as f64 / 6.0)
}

/// y = b0·x + b1·x₁ + b2·x₂ + a1·y₁ + a2·y₂
#[derive(Clone, Copy)]
struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
}

/// A pitch as the filters want it, from Hz.
fn warp(f: i32) -> f64 {
    (f as f64 * PI / RATE).tan()
}

impl Biquad {
    const NOTHING: Biquad = Biquad { b: [1.0, 0.0, 0.0], a: [0.0, 0.0] };

    /// `q` is in hundredths, here and below.
    fn high_pass(w: f64, q: i32) -> Self {
        let (ww, r) = (w * w, w / (q as f64 / 100.0));
        let d = 1.0 / (ww + r + 1.0);
        Biquad { b: [d, -2.0 * d, d], a: [(ww - 1.0) * -2.0 * d, -(ww - r + 1.0) * d] }
    }

    /// One of the two equal halves of a high shelf of gain `g`.
    fn half_shelf(w: f64, q: i32, g: f64) -> Self {
        let (q, ww, each) = (q as f64 / 100.0, w * w, g.sqrt());
        let k = q * w * w;
        let d = 1.0 / (q + w + k);
        let r = each.sqrt() * w;
        Biquad {
            b: [(each * q + r + k) * d, (ww - each) * q * 2.0 * d, (each * q - r + k) * d],
            a: [(ww - 1.0) * q * -2.0 * d, -(q - w + k) * d],
        }
    }

    fn peak(w: f64, q: i32, g: f64) -> Self {
        let (q, ww) = (q as f64 / 100.0, w * w);
        let (top, bottom) = if g >= 1.0 { (w * g / q, w / q) } else { (w / q, w / g / q) };
        let d = 1.0 / (ww + bottom + 1.0);
        let m = (ww - 1.0) * 2.0 * d;
        Biquad { b: [(top + ww + 1.0) * d, m, (ww - top + 1.0) * d], a: [-m, -(ww - bottom + 1.0) * d] }
    }

    fn run(&self, x: &[f64], y: &mut [f64]) {
        let ([b0, b1, b2], [a1, a2]) = (self.b, self.a);
        let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
        for (x, y) in x.iter().zip(y) {
            *y = b0 * x + b1 * x1 + b2 * x2 + a1 * y1 + a2 * y2;
            (x2, x1, y2, y1) = (x1, *x, y1, *y);
        }
    }

    /// What has to go in for `x` to come out.
    fn undo(&self, x: &[f64]) -> Vec<f64> {
        let ([b0, b1, b2], [a1, a2]) = (self.b, self.a);
        let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
        x.iter()
            .map(|&x| {
                let y = (x - a1 * x1 - a2 * x2 - b1 * y1 - b2 * y2) / b0;
                (x2, x1, y2, y1) = (x1, x, y1, y);
                y
            })
            .collect()
    }

    fn numbers(&self) -> [f64; 5] {
        [self.b[0], self.b[1], self.b[2], self.a[0], self.a[1]]
    }
}

/// A low resonance that rings beside the direct sound, as the unit stores it.
#[derive(Clone, Copy, Default)]
struct Ring {
    pitch: i32,
    ms: i32,
    scale: f64,
    drive: f64,
    hold: f64,
    leak: f64,
    level: f64,
}

impl Ring {
    /// `ms` is how long it takes to fall by 60 dB (a factor of 1024, twice, in power).
    fn new(f: i32, ms: i32) -> Self {
        let fall = 1024f64.powf(-2.0 / (ms as f64 / 1000.0 * RATE)).ln();
        let w = f as f64 * 2.0 * PI / RATE;
        let q = -w / fall;
        let (sin, cos) = w.sin_cos();
        let (half, t) = (fall * 0.5, 4.0 * q * q);
        // The resonance's two poles: their sum, and minus their product.
        let sum = if q < 0.5 {
            let r = (1.0 - t).sqrt();
            ((1.0 + r) * half).exp() + ((1.0 - r) * half).exp()
        } else {
            2.0 * half.exp() * ((t - 1.0).sqrt() * half).cos()
        };
        let product = -fall.exp();
        let far = 2.0 * cos - sum;
        let above = (far * sin).powi(2) + (far * cos - 1.0 - product).powi(2);
        let below = ((2.0 * cos - 1.0) * sin).powi(2) + ((2.0 * cos + 1.0) * (cos - 1.0)).powi(2);
        let scale = if q < 0.5f64.sqrt() {
            (sum + 1.0 - product) * 0.25
        } else {
            (-sum * sum - 4.0 * product).sqrt() * 0.5 * (product + 1.0) / (1.0 - sum - product)
        };
        let drive = (above / below).sqrt() / scale;
        Ring { pitch: f, ms, scale, drive, hold: -(product + 1.0) / drive, leak: (1.0 - sum - product) / drive, level: 0.0 }
    }

    /// The same resonance at level 1, as a biquad's `b` and `a`.
    fn as_filter(&self) -> ([f64; 3], [f64; 2]) {
        let push = self.scale * self.drive;
        ([push, -push, 0.0], [(self.hold - self.leak) * self.drive + 2.0, -(self.hold * self.drive + 1.0)])
    }

    /// What it adds at level 1.
    fn run(&self, x: &[f64], y: &mut [f64]) {
        let one = (self.hold - self.leak) * self.drive + 2.0;
        let two = self.hold * self.drive + 1.0;
        let (mut u1, mut y1, mut y2) = (0.0, 0.0, 0.0);
        for (x, y) in x.iter().zip(y) {
            let u = self.scale * x * self.drive;
            *y = (u - u1) + one * y1 - two * y2;
            (u1, y2, y1) = (u, y1, *y);
        }
    }
}

// ---------------------------------------------------------------- finding the settings

/// How far apart two sounds are (sum of squared differences, added up four by four).
fn distance(a: &[f64], b: &[f64]) -> f64 {
    let sq = |(a, b): (&f64, &f64)| (a - b) * (a - b);
    let (fa, fb) = (a.chunks_exact(4), b.chunks_exact(4));
    let rest: Vec<f64> = fa.remainder().iter().zip(fb.remainder()).map(sq).collect();
    let mut e = 0.0;
    for (a, b) in fa.zip(fb) {
        e += sq((&a[0], &b[0])) + sq((&a[1], &b[1])) + sq((&a[2], &b[2])) + sq((&a[3], &b[3]));
    }
    rest.iter().fold(e, |e, v| e + v)
}

/// A pitch (Hz), a width (hundredths) and a gain (dB).
type Setting = (i32, i32, i32);

struct Fit {
    /// The three filters the original leaves empty.
    extras: [Biquad; 3],
    /// The settings of the high-pass, the peak and the shelf.
    settings: [Setting; 3],
    high_pass: Biquad,
    peak: Biquad,
    shelf: Biquad,
    rings: [Ring; 4],
    echoes: Vec<f64>,
}

/// Tries `widths` × `gains` at each of `pitches`, on all processors, against `best`.
fn scan<F: Fn(Setting, &mut [Vec<f64>; 3]) -> f64 + Sync>(
    job: &Job,
    best: &mut Best<Setting>,
    length: usize,
    (pitches, widths, gains): ([i32; 3], [i32; 3], [i32; 3]),
    error: F,
) -> Result<(), Refused> {
    let pitches: Vec<i32> = grid(pitches[0], pitches[1], pitches[2]).collect();
    let found = job.spread(pitches.len(), 1, |i| {
        let mut room = [(); 3].map(|_| vec![0.0; length]);
        let mut near = Best { error: f64::INFINITY, at: (0, 0, 0) };
        for q in grid(widths[0], widths[1], widths[2]) {
            for g in grid(gains[0], gains[1], gains[2]) {
                let at = (pitches[i], q, g);
                near.offer(error(at, &mut room), at);
            }
        }
        near
    })?;
    found.into_iter().for_each(|b| best.offer(b.error, b.at));
    Ok(())
}

fn fit(job: &Job, goal: &[f64], bright: bool) -> Result<Fit, Refused> {
    let n = goal.len();
    let run = |f: &Biquad, x: &[f64]| {
        let mut y = vec![0.0; n];
        f.run(x, &mut y);
        y
    };
    let mut click = vec![0.0; n];
    click[0] = 1.0;

    job.enter(4)?;
    let mut best = Best { error: WORST, at: (0, 0, 0) };
    scan(job, &mut best, n, ([20, 300, 10], [50, 500, 15], [0, 0, 1]), |(f, q, _), [a, ..]| {
        Biquad::high_pass(warp(f), q).run(&click, a);
        distance(goal, a)
    })?;
    let passed = run(&Biquad::high_pass(warp(best.at.0), best.at.1), &click);

    let shelf_of = |(f, q, g): Setting| Biquad::half_shelf(warp(f), q, gain(g));
    let peak_of = |(f, q, g): Setting| Biquad::peak(warp(f), q, gain(g));
    let (shelf_at, peak_at);
    if bright {
        job.enter(8)?;
        scan(job, &mut best, n, ([1000, 10000, 100], [50, 400, 10], [-90, 0, 3]), |at, [a, b, _]| {
            let s = shelf_of(at);
            s.run(&passed, a);
            s.run(a, b);
            distance(goal, b)
        })?;
        shelf_at = best.at;
        let shelf = shelf_of(shelf_at);
        job.enter(9)?;
        let shelved = run(&shelf, &run(&shelf, &passed));
        scan(job, &mut best, n, ([200, 2000, 50], [20, 400, 10], [-18, 0, 1]), |at, [a, ..]| {
            peak_of(at).run(&shelved, a);
            distance(goal, a)
        })?;
        peak_at = best.at;
    } else {
        // A steep shelf and a dip together, coarsely; then each again, finely, beside the other.
        job.enter(5)?;
        let tops: Vec<i32> = grid(2000, 10000, 500).collect();
        let found = job.spread(tops.len(), 1, |i| {
            let mut room = [(); 2].map(|_| vec![0.0; n]);
            let mut near = Best { error: f64::INFINITY, at: ((0, 0, 0), (0, 0, 0)) };
            for q in grid(50, 400, 150) {
                let top = (tops[i], q, -90);
                let s = shelf_of(top);
                let [a, b] = &mut room;
                s.run(&passed, a);
                s.run(a, b);
                for f in grid(200, 2000, 200) {
                    for (q, g) in grid(50, 400, 150).flat_map(|q| grid(-18, -3, 3).map(move |g| (q, g))) {
                        peak_of((f, q, g)).run(b, a);
                        near.offer(distance(goal, a), (top, (f, q, g)));
                    }
                }
            }
            near
        })?;
        let mut both = Best { error: best.error, at: None };
        found.into_iter().for_each(|b| both.offer(b.error, Some(b.at)));
        let dip = both.at.map_or(Biquad::NOTHING, |(_, dip)| peak_of(dip));
        best = Best { error: both.error, at: both.at.map_or(best.at, |(top, _)| top) };

        job.enter(6)?;
        scan(job, &mut best, n, ([1000, 10000, 100], [50, 400, 10], [-90, -3, 3]), |at, [a, b, c]| {
            let s = shelf_of(at);
            s.run(&passed, a);
            s.run(a, b);
            dip.run(b, c);
            distance(goal, c)
        })?;
        shelf_at = best.at;
        let shelf = shelf_of(shelf_at);
        job.enter(7)?;
        let shelved = run(&shelf, &run(&shelf, &passed));
        scan(job, &mut best, n, ([200, 2000, 50], [20, 400, 10], [-24, 0, 1]), |at, [a, ..]| {
            peak_of(at).run(&shelved, a);
            distance(goal, a)
        })?;
        peak_at = best.at;
    }

    let (shelf, peak) = (shelf_of(shelf_at), peak_of(peak_at));

    job.enter(10)?;
    let shaped = run(&peak, &run(&shelf, &run(&shelf, &click)));
    scan(job, &mut best, n, ([20, 300, 1], [50, 500, 10], [0, 0, 1]), |(f, q, _), [a, ..]| {
        Biquad::high_pass(warp(f), q).run(&shaped, a);
        distance(goal, a)
    })?;
    let high_pass = Biquad::high_pass(warp(best.at.0), best.at.1);
    let base = run(&high_pass, &shaped);

    let mut rings = [Ring::default(); 4];
    let mut mix = base.clone();
    let mut ring = Best { error: best.error, at: rings[0] };
    for (i, slot) in rings.iter_mut().enumerate() {
        job.enter(11 + i)?;
        find_ring(job, goal, &base, &mix, &mut ring)?;
        *slot = ring.at;
        let mut add = vec![0.0; n];
        slot.run(&base, &mut add);
        mix.iter_mut().zip(&add).for_each(|(m, a)| *m += slot.level * a);
    }

    // What is still missing, brought back to before the filters, becomes the echoes.
    let mut left = shelf.undo(&shelf.undo(&peak.undo(&high_pass.undo(goal))));
    let mut add = vec![0.0; n];
    for r in &rings {
        r.run(&click, &mut add);
        left.iter_mut().zip(&add).for_each(|(l, a)| *l -= r.level * a);
    }
    Ok(Fit { extras: [Biquad::NOTHING; 3], settings: [best.at, peak_at, shelf_at], high_pass, peak, shelf, rings, echoes: echoes(&left) })
}

/// The resonance, fed with `base` and added to `mix`, that comes closest to `goal`.
fn find_ring(job: &Job, goal: &[f64], base: &[f64], mix: &[f64], best: &mut Best<Ring>) -> Result<(), Refused> {
    let missing: Vec<f64> = goal.iter().zip(mix).map(|(g, m)| g - m).collect();
    let now = distance(goal, mix);
    let pitches: Vec<i32> = grid(50, 400, 1).collect();
    let found = job.spread(pitches.len(), 2, |i| {
        let mut y = vec![0.0; base.len()];
        // Added as it is, and upside down.
        let mut near = [Best { error: f64::INFINITY, at: Ring::default() }; 2];
        for ms in grid(5, 230, 15) {
            let ring = Ring::new(pitches[i], ms);
            ring.run(base, &mut y);
            // The error is a parabola in the level, so one pass answers for every level.
            let (mut along, mut size) = (0.0, 0.0);
            for (m, y) in missing.iter().zip(&y) {
                along += m * y;
                size += y * y;
            }
            for (near, sign) in near.iter_mut().zip([1.0, -1.0]) {
                let error = |db: i32| {
                    let level = sign * gain(db);
                    (now - 2.0 * level * along + level * level * size, level)
                };
                let mut rough = Best { error: WORST, at: -42 };
                grid(-42, 3, 5).for_each(|db| rough.offer(error(db).0, db));
                for db in rough.at - 4..=rough.at + 4 {
                    let (e, level) = error(db);
                    near.offer(e, Ring { level, ..ring });
                }
            }
        }
        near
    })?;
    for side in 0..2 {
        found.iter().for_each(|b| best.offer(b[side].error, b[side].at));
    }
    Ok(())
}

/// Smooths what is left down to one value in `ECHO_STEP` and keeps the `ECHOES` strongest.
fn echoes(left: &[f64]) -> Vec<f64> {
    let mut out: Vec<f64> = (0..left.len().min(ECHO_SPAN))
        .map(|i| {
            if i % ECHO_STEP != 0 {
                return 0.0;
            }
            left.iter().enumerate().map(|(j, v)| v * sinc((j as f64 - i as f64) * PI / ECHO_STEP as f64)).sum()
        })
        .collect();
    let mut sizes: Vec<f64> = out.iter().map(|v: &f64| v.abs()).collect();
    sizes.sort_by(|a, b| b.total_cmp(a));
    if let Some(&limit) = sizes.get(ECHOES) {
        out.iter_mut().filter(|v| v.abs() <= limit).for_each(|v| *v = 0.0);
    }
    out
}

/// The numbers in the order the unit's memory has them.
fn layout(fit: &Fit) -> Vec<f32> {
    let mut out = Vec::with_capacity(119);
    for f in fit.extras.iter().chain([&fit.high_pass, &fit.peak, &fit.shelf, &fit.shelf]) {
        out.extend(f.numbers());
    }
    for r in &fit.rings {
        out.extend([r.scale, r.drive, r.hold, r.leak, r.level]);
    }
    let heard = || fit.echoes.iter().enumerate().filter(|(_, v)| **v != 0.0);
    out.extend(heard().map(|(_, v)| *v));
    out.extend(heard().map(|(i, _)| i as f64 / 16384.0));
    out.into_iter().map(|v| v as f32).collect()
}

fn convert(job: &Job, input: &Path) -> Result<Vec<u8>, Refused> {
    let file = std::fs::read(input).map_err(|_| Refused::NotFound)?;
    let (x, rate, skipped) = left_channel(&file, job.way)?;
    // The silence in the unit's samples. Without one, the way that keeps it is the experimental.
    let silence = ((skipped as f64 * RATE / rate).round() as usize).min(SILENCE_MOST);
    let keeps = job.way == Way::KeepSilence && silence >= SILENCE_LEAST;
    let way = if job.way == Way::KeepSilence && !keeps { Way::Experimental } else { job.way };
    // The closer way and the 20 ms one tune against the recording as it is.
    let recording = if matches!(way, Way::Closer | Way::Long) { x.clone() } else { Vec::new() };
    job.enter(1)?;
    let x = resample(job, x, rate)?;
    job.enter(2)?;
    let (goal, bright) = target(&x);
    if !goal.iter().all(|v| v.is_finite()) {
        return Err(Refused::Unsupported);
    }
    let bytes = |sent: Vec<f32>| sent.iter().flat_map(|v| v.to_le_bytes()).collect();
    if job.way == Way::Original {
        return Ok(bytes(layout(&fit(job, &goal, bright)?)));
    }
    if keeps {
        // The resonances can't start late, so they are left out, and the echoes come after the
        // silence. Not remembered: the same recording searches to the same numbers anyway.
        let mut found = closer::improve(job, &goal, fit(job, &goal, bright)?, ECHO_SPAN - silence, false)?;
        found.echoes.splice(0..0, vec![0.0; silence]);
        return Ok(bytes(layout(&found)));
    }
    let levels = closer::levels(&goal);
    let remembered = |way| job.known.as_ref().and_then(|file| known::find(file, way, &levels));
    if let Some(sent) = remembered(way) {
        return Ok(bytes(sent));
    }
    let keep = |way, sent: &[f32]| {
        if let Some(file) = &job.known {
            known::keep(file, way, &levels, sent);
        }
    };
    if way == Way::EarlyCloser {
        let sent = layout(&closer::improve(job, &goal, fit(job, &goal, bright)?, ECHO_SPAN, true)?);
        keep(Way::EarlyCloser, &sent);
        return Ok(bytes(sent));
    }
    // The closer way and the 20 ms one start from the experimental way's result, found again only if needed.
    let experimental = match remembered(Way::Experimental) {
        Some(sent) => sent,
        None => {
            let sent = layout(&closer::improve(job, &goal, fit(job, &goal, bright)?, ECHO_SPAN, true)?);
            keep(Way::Experimental, &sent);
            sent
        }
    };
    if !matches!(way, Way::Closer | Way::Long) {
        return Ok(bytes(experimental));
    }
    let mut sent = tune::tune(job, &experimental, &recording, rate, (way == Way::Long).then_some(&goal))?;
    if way == Way::Long && tune::apart(&sent, &recording, rate, false) > FAR {
        // Those filters were chosen for echoes that end sooner; a recording with a lot of late
        // sound needs its own.
        let own = layout(&closer::improve(job, &goal, fit(job, &goal, bright)?, LONG_SPAN, true)?);
        let other = tune::tune(job, &own, &recording, rate, Some(&goal))?;
        if tune::apart(&other, &recording, rate, true) < tune::apart(&sent, &recording, rate, true) {
            sent = other;
        }
    }
    keep(way, &sent);
    Ok(bytes(sent))
}

// ---------------------------------------------------------------- what the interface calls

pub struct Converter {
    job: Mutex<Arc<Job>>,
    known: PathBuf,
}

impl Converter {
    /// `known` is the file that remembers earlier results.
    pub fn new(known: PathBuf) -> Self {
        Converter { job: Mutex::default(), known }
    }

    pub fn progress(&self) -> i32 {
        self.job.lock().unwrap().percent()
    }

    pub fn cancel(&self) {
        self.job.lock().unwrap().cancelled.store(true, Relaxed);
    }

    /// Converts in the background and calls `answer` once, from another thread.
    pub fn start(&self, input: PathBuf, output: PathBuf, way: Way, answer: impl Fn(Value) + Send + 'static) {
        self.cancel();
        let job = Arc::new(Job { way, known: Some(self.known.clone()), ..Job::default() });
        let _ = std::fs::remove_file(&output); // never mistaken for this one's result
        *self.job.lock().unwrap() = job.clone();
        std::thread::spawn(move || {
            let done = convert(&job, &input).and_then(|d| crate::files::replace(&output, &d).map_err(|_| Refused::NotFound));
            // 100% only now: the interface reads the file as soon as it sees that.
            let done = done.and_then(|()| job.enter(15));
            answer(match done {
                Ok(()) => json!({ "load": "finished", "path": output.to_string_lossy(), "result": 1 }),
                Err(Refused::Cancelled) => json!({ "cancel": "aborted", "result": 1 }),
                Err(Refused::Unsupported) => json!({ "load": "unsupported", "result": 0 }),
                Err(Refused::NotFound) => json!({ "load": "notfound", "result": 0 }),
            });
        });
    }
}

/// For the comparison program: the numbers one way sends.
#[cfg(feature = "compare")]
#[allow(dead_code)] // used by compare/main.rs only
pub fn numbers(input: &Path, way: Way, known: Option<PathBuf>) -> Result<Vec<f32>, String> {
    let job = Job { way, known, ..Job::default() };
    let data = convert(&job, input).map_err(|e| match e {
        Refused::NotFound => format!("Couldn't read {}.", input.display()),
        _ => "This sound file can't be used: it must be an 8, 16, 24 or 32-bit .wav, mono or stereo.".to_string(),
    })?;
    Ok(data.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect())
}

/// For the comparison program: how loud the unit plays each pitch (Hz) with `sent`, in dB.
/// out = filters · (echoes + Σ level · resonance), as in MECHANICS.md.
#[cfg(feature = "compare")]
#[allow(dead_code)] // used by compare/main.rs only
pub fn response(sent: &[f32], pitches: &[f32]) -> Vec<f32> {
    let v: Vec<f64> = sent.iter().map(|x| *x as f64).collect();
    if v.len() < 57 {
        return vec![LOG_FLOOR as f32; pitches.len()];
    }
    let filters: Vec<Biquad> = (0..7).map(|i| Biquad { b: [v[i * 5], v[i * 5 + 1], v[i * 5 + 2]], a: [v[i * 5 + 3], v[i * 5 + 4]] }).collect();
    let rings: Vec<(Biquad, f64)> = (0..4)
        .map(|i| {
            let c = &v[35 + i * 5..40 + i * 5];
            let (b, a) = Ring { scale: c[0], drive: c[1], hold: c[2], leak: c[3], ..Ring::default() }.as_filter();
            (Biquad { b, a }, c[4])
        })
        .collect();
    let heard = (v.len() - 55) / 2;
    let (levels, places) = (&v[55..55 + heard], &v[55 + heard..55 + 2 * heard]);
    let mul = |a: Complex, b: Complex| Complex { re: a.re * b.re - a.im * b.im, im: a.re * b.im + a.im * b.re };
    let at = |f: &Biquad, w: f64| {
        let ((s1, c1), (s2, c2)) = (w.sin_cos(), (2.0 * w).sin_cos());
        let top = Complex { re: f.b[0] + f.b[1] * c1 + f.b[2] * c2, im: -f.b[1] * s1 - f.b[2] * s2 };
        let bottom = Complex { re: 1.0 - f.a[0] * c1 - f.a[1] * c2, im: f.a[0] * s1 + f.a[1] * s2 };
        let size = bottom.re * bottom.re + bottom.im * bottom.im;
        mul(top, Complex { re: bottom.re / size, im: -bottom.im / size })
    };
    pitches
        .iter()
        .map(|&f| {
            let w = 2.0 * PI * f as f64 / RATE;
            let mut dry = Complex { re: 0.0, im: 0.0 };
            for (l, t) in levels.iter().zip(places) {
                let (s, c) = (w * (t * 16384.0).round()).sin_cos();
                dry.re += l * c;
                dry.im -= l * s;
            }
            for (r, l) in &rings {
                let h = at(r, w);
                dry.re += l * h.re;
                dry.im += l * h.im;
            }
            let out = filters.iter().fold(dry, |acc, b| mul(acc, at(b, w)));
            (10.0 * (out.re * out.re + out.im * out.im).max(1e-12).log10()) as f32
        })
        .collect()
}

/// For the command line: the same conversion, waited for.
pub fn convert_file(input: &Path, output: &Path, way: Way) -> Result<(), String> {
    let data = convert(&Job { way, ..Job::default() }, input).map_err(|e| match e {
        Refused::NotFound => format!("Couldn't read {}.", input.display()),
        _ => "This sound file can't be used: it must be an 8, 16, 24 or 32-bit .wav, mono or stereo.".to_string(),
    })?;
    crate::files::replace(output, &data).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(tag: u16, bits: u16, channels: u16, rate: u32, data: &[u8]) -> Vec<u8> {
        let block = channels * bits / 8;
        let mut f = b"RIFF\0\0\0\0WAVEjunk\x03\0\0\0abc\0fmt \x10\0\0\0".to_vec();
        f.extend(tag.to_le_bytes());
        f.extend(channels.to_le_bytes());
        f.extend(rate.to_le_bytes());
        f.extend((rate * block as u32).to_le_bytes());
        f.extend(block.to_le_bytes());
        f.extend(bits.to_le_bytes());
        f.extend(b"data");
        f.extend((data.len() as u32).to_le_bytes());
        f.extend(data);
        f
    }

    #[test]
    fn reads_every_sample_size() {
        let half = |tag, bits, data: &[u8]| left_channel(&wav(tag, bits, 1, 48000, data), Way::Original).unwrap().0[0];
        assert_eq!(half(1, 8, &[192]), 0.5);
        assert_eq!(half(1, 16, &[0, 0xc0]), -0.5);
        assert_eq!(half(1, 24, &[0, 0, 0xc0]), -0.5);
        assert_eq!(half(1, 32, &[0, 0, 0, 0x40]), 0.5);
        assert_eq!(half(3, 32, &0.5f32.to_le_bytes()), 0.5);
        let stereo = left_channel(&wav(1, 8, 2, 48000, &[192, 0, 64, 0]), Way::Original).unwrap();
        assert_eq!(stereo, (vec![0.5, -0.5], 48000.0, 0));
    }

    #[test]
    fn refuses_what_it_cannot_use() {
        let refused = |f: &[u8]| left_channel(f, Way::Original) == Err(Refused::Unsupported);
        assert!(refused(b""));
        assert!(refused(b"RIFF\0\0\0\0WAVEfmt \xff\xff\xff\xff"));
        assert!(refused(&wav(1, 12, 1, 48000, &[1, 2, 3])));
        assert!(refused(&wav(2, 16, 1, 48000, &[1, 2])));
        assert!(refused(&wav(1, 16, 3, 48000, &[1; 6])));
        assert!(refused(&wav(1, 16, 1, 48000, &[0; 64])));
        let whole = wav(1, 16, 1, 48000, &[1; 64]);
        assert!(refused(&whole[..whole.len() - 2]));
        assert_eq!(convert(&Job::default(), Path::new("/não/existe")), Err(Refused::NotFound));
    }

    /// Not part of the usual run: how close both ways come for the .wav named in `IR`.
    #[test]
    #[ignore]
    fn judge_a_recording() {
        let (x, rate, skipped) = left_channel(&std::fs::read(std::env::var("IR").unwrap()).unwrap(), Way::Closer).unwrap();
        println!("silence at the start: {:.2} ms", skipped as f64 / rate * 1000.0);
        let job = Job::default();
        let (goal, bright) = target(&resample(&job, x, rate).unwrap());
        let first = fit(&job, &goal, bright).unwrap();
        let time = |sent: &[f32]| distance(&played(sent, goal.len()), &goal) / goal.iter().map(|v| v * v).sum::<f64>();
        let tell = |name: &str, sent: &[f32]| println!("{name}: {:.2} dB, {:.4} in time", decibels_apart(&played(sent, 16384), &goal), time(sent));
        tell("original", &layout(&first));
        let started = std::time::Instant::now();
        for (way, rings) in [(Way::Closer, true), (Way::Experimental, true), (Way::KeepSilence, false)] {
            let job = Job { way, ..Job::default() };
            let first = fit(&job, &goal, bright).unwrap();
            tell(format!("{way:?}").as_str(), &layout(&closer::improve(&job, &goal, first, ECHO_SPAN, rings).unwrap()));
            println!("{:.1} s so far", started.elapsed().as_secs_f64());
        }
    }

    /// The same cabinet as it was recorded (RAW: it starts late, and its low pitches later still)
    /// and minimum phase (MPT) must ask the same of the filters.
    #[test]
    fn raw_and_mpt_are_alike() {
        let mpt: Vec<f64> = (0..20000).map(|i| i as f64).map(|i| 0.5 * (-i / 1500.0).exp() * (i / 90.0).cos()).collect();
        let c = -0.95;
        let (mut x1, mut y1) = (0.0, 0.0);
        let late_lows = mpt.iter().map(|&x| {
            y1 = c * x + x1 - c * y1;
            x1 = x;
            y1
        });
        let file = |x: &[f64]| wav(3, 32, 1, 96000, &x.iter().flat_map(|v| (*v as f32).to_le_bytes()).collect::<Vec<_>>());
        let wait = [0.0, 1e-5].repeat(9000); // 188 ms of faint noise, longer than what is used
        let raw = file(&wait.into_iter().chain(late_lows).collect::<Vec<_>>());
        let goal = |f: &[u8]| target(&left_channel(f, Way::Closer).unwrap().0).0;
        let [from_raw, from_mpt] = [&raw, &file(&mpt)].map(|f| goal(f));
        let apart = decibels_apart(&from_raw, &from_mpt);
        assert!(apart < 0.01, "{apart} dB");

        // So what was made of one is used for the other, but not for another way or sound.
        let memory = std::env::temp_dir().join(format!("boss-gt1000-editor-redux-known-{}", std::process::id()));
        let _ = std::fs::remove_file(&memory);
        let sent: Vec<f32> = (0..119).map(|i| i as f32).collect();
        let found = |way, goal: &[f64]| known::find(&memory, way, &closer::levels(goal));
        assert_eq!(found(Way::Closer, &from_mpt), None);
        known::keep(&memory, Way::Closer, &closer::levels(&from_raw), &sent);
        assert_eq!(found(Way::Closer, &from_mpt), Some(sent));
        assert_eq!(found(Way::Experimental, &from_mpt), None);
        let mut other = from_mpt.clone();
        Biquad::peak(warp(1000), 100, gain(1)).run(&from_mpt, &mut other);
        assert_eq!(found(Way::Closer, &other), None);
        std::fs::write(&memory, b"cut short").unwrap();
        assert_eq!(found(Way::Closer, &from_mpt), None);
        std::fs::remove_file(&memory).unwrap();
        // The original's way keeps the wait, as the original does.
        assert_eq!(left_channel(&raw, Way::Original).unwrap().0[1], 1e-5f32 as f64);
    }

    /// The expected numbers came out of the original program's own routine, given the same sound.
    #[test]
    fn agrees_with_the_original() {
        let x: Vec<f64> = (0..500).map(|i| i as f64).map(|i| (4e6 * (-i / 60.0).exp() * (i / 9.0).cos()).round() / 8388608.0).collect();
        let job = Job::default();
        let (goal, bright) = target(&resample(&job, x, 48000.0).unwrap());
        let out = layout(&fit(&job, &goal, bright).unwrap());
        assert_eq!(out.len(), 119);
        for (i, v) in [
            (15, 0.994_763_9), (18, 1.989_336), (20, 0.995_543_6), (23, 1.985_829_7), (25, 0.426_283_36), (30, 0.426_283_36),
            (35, 0.906_965_8), (36, 0.031_385_55), (37, -0.907_043_46), (38, 0.021_524_167), (39, 0.890_898_7), (44, -1.587_401),
            (49, 0.629_960_5), (54, -1.781_797_4), (55, 3.083_617_4), (86, 0.189_645_81), (88, 0.000_427_246), (118, 0.021_789_55),
        ] {
            assert!((out[i] - v as f32).abs() < 2e-6, "{i}: {} instead of {v}", out[i]);
        }
    }

    /// What the unit would play for a click, from the numbers it is sent.
    fn played(sent: &[f32], length: usize) -> Vec<f64> {
        let v: Vec<f64> = sent.iter().map(|v| *v as f64).collect();
        let mut click = vec![0.0; length];
        click[0] = 1.0;
        let (mut y, mut add) = (vec![0.0; length], vec![0.0; length]);
        (0..ECHOES).for_each(|i| y[(v[87 + i] * 16384.0).round() as usize] += v[55 + i]);
        for r in v[35..55].chunks(5) {
            let ring = Ring { scale: r[0], drive: r[1], hold: r[2], leak: r[3], level: r[4], ..Ring::default() };
            ring.run(&click, &mut add);
            y.iter_mut().zip(&add).for_each(|(y, a)| *y += ring.level * a);
        }
        for f in v[..35].chunks(5) {
            let x = y.clone();
            Biquad { b: [f[0], f[1], f[2]], a: [f[3], f[4]] }.run(&x, &mut y);
        }
        y
    }

    /// Mean difference in dB between two sounds, 80 Hz to 5 kHz in twelfths of an octave.
    fn decibels_apart(a: &[f64], b: &[f64]) -> f64 {
        let bands = |x: &[f64]| -> Vec<f64> {
            let mut s: Vec<Complex> = x.iter().map(|&re| Complex { re, im: 0.0 }).collect();
            s.resize(1 << 17, Complex { re: 0.0, im: 0.0 });
            transform(&mut s, -1.0);
            let bin = |step: f64| (80.0 * 2f64.powf(step / 12.0) / RATE * s.len() as f64) as usize;
            (0..72)
                .map(|i| &s[bin(i as f64 - 0.5)..bin(i as f64 + 0.5) + 1])
                .map(|band| 10.0 * (band.iter().map(|v| v.re * v.re + v.im * v.im).sum::<f64>() / band.len() as f64).log10())
                .collect()
        };
        (bands(a).iter().zip(bands(b)).map(|(a, b)| (a - b) * (a - b)).sum::<f64>() / 72.0).sqrt()
    }

    /// A RAW recording keeps its silence, without resonances; an MPT one converts as the
    /// experimental way does.
    #[test]
    fn keeps_the_silence_of_a_raw_recording() {
        let mpt: Vec<f64> = (0..6000).map(|i| i as f64).map(|i| 0.5 * (-i / 400.0).exp() * (i / 40.0).cos()).collect();
        let raw: Vec<f64> = vec![0.0; 150].into_iter().chain(mpt.iter().copied()).collect();
        let dir = std::env::temp_dir().join(format!("boss-gt1000-editor-redux-silence-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = |name: &str, x: &[f64]| {
            let path = dir.join(name);
            std::fs::write(&path, wav(3, 32, 1, 96000, &x.iter().flat_map(|v| (*v as f32).to_le_bytes()).collect::<Vec<_>>())).unwrap();
            path
        };
        let (raw, mpt) = (file("raw.wav", &raw), file("mpt.wav", &mpt));
        let numbers = |way, path: &Path| {
            let data = convert(&Job { way, ..Job::default() }, path).unwrap();
            data.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect::<Vec<f32>>()
        };
        let kept = numbers(Way::KeepSilence, &raw);
        assert_eq!(kept.len(), 119);
        assert!(kept[35..55].chunks(5).all(|r| r[4] == 0.0));
        let at: Vec<usize> = kept[87..].iter().map(|p| (p * 16384.0).round() as usize).collect();
        assert!(at.iter().all(|p| *p >= 150 && (p - 150) % ECHO_STEP == 0 && *p < ECHO_SPAN), "{at:?}");
        let heard = played(&kept, 4000);
        assert!(heard[..150].iter().all(|v| *v == 0.0));
        assert!(heard[150..170].iter().any(|v| v.abs() > 0.01));
        assert_eq!(numbers(Way::KeepSilence, &mpt), numbers(Way::Experimental, &mpt));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn closer_is_closer_and_keeps_the_form() {
        // Like a cabinet: a low bump, a few dips and peaks, little above 5 kHz.
        let mut x = vec![0.0; 3000];
        x[0] = 1.0;
        let top = Biquad::half_shelf(warp(5000), 110, gain(-50));
        let bends = [(310, 500, 4), (520, 700, -7), (900, 600, 5), (1300, 900, -6), (2600, 150, 6), (3400, 800, -5)];
        let mut parts = vec![Biquad::high_pass(warp(95), 130), top, top];
        parts.extend(bends.map(|(f, q, g)| Biquad::peak(warp(f), q, gain(g))));
        for f in parts {
            let before = x.clone();
            f.run(&before, &mut x);
        }
        let (goal, bright) = target(&x);
        let plain = layout(&fit(&Job::default(), &goal, bright).unwrap());
        let before = decibels_apart(&played(&plain, 16384), &goal);
        for way in [Way::EarlyCloser, Way::Closer, Way::Experimental] {
            let job = Job { way, ..Job::default() };
            let sent = layout(&closer::improve(&job, &goal, fit(&job, &goal, bright).unwrap(), ECHO_SPAN, true).unwrap());
            assert_eq!(sent.len(), 119);
            assert!(job.percent() < 100);
            assert!(sent.iter().all(|v| v.is_finite()));
            assert!(sent[87..].iter().all(|p| (p * 16384.0) as usize % ECHO_STEP == 0 && *p * 16384.0 < ECHO_SPAN as f32));
            let after = decibels_apart(&played(&sent, 16384), &goal);
            println!("{way:?}: {before:.2} dB, then {after:.2} dB");
            assert!(after < 0.6 * before, "{way:?}: {before} dB, then {after} dB");
            // Only the early closer way leaves the filters the original leaves empty...
            assert_eq!(sent[..15] == plain[..15], way == Way::EarlyCloser);
            // ...and a unit that skips them plays no pitch much louder than meant.
            let mut skipped = sent.clone();
            skipped[..15].copy_from_slice(&plain[..15]);
            let loudest = |s: &[f32]| spectrum(&played(s, 16384)).iter().map(|c| c.re * c.re + c.im * c.im).fold(0.0, f64::max).sqrt();
            assert!(loudest(&skipped) <= 2.01 * loudest(&sent));
        }
    }

    /// The closer way's last step stays inside what the unit takes, keeps the level, and comes
    /// closer than where it started.
    #[test]
    fn tuning_stays_inside_the_limits() {
        let mut x: Vec<f64> = (0..4000).map(|i| if i == 0 { 1.0 } else { 0.0 }).collect();
        let bends = [(95, 130, 0), (900, 600, 5), (2600, 150, 6), (3400, 800, -5), (4100, 300, 4)];
        let mut parts = vec![Biquad::high_pass(warp(bends[0].0), bends[0].1)];
        parts.extend(bends[1..].iter().map(|&(f, q, g)| Biquad::peak(warp(f), q, gain(g))));
        for f in parts {
            let before = x.clone();
            f.run(&before, &mut x);
        }
        let job = Job { way: Way::Experimental, ..Job::default() };
        let (goal, bright) = target(&x);
        let start = layout(&closer::improve(&job, &goal, fit(&job, &goal, bright).unwrap(), ECHO_SPAN, true).unwrap());
        let sent = tune::tune(&job, &start, &x, RATE, None).unwrap();
        assert_eq!(sent.len(), 119);
        assert_eq!(sent[..35], start[..35]);
        assert!(sent.iter().all(|v| v.is_finite()));
        assert!(sent[55..87].iter().all(|l| l.abs() <= 1.3));
        assert!(sent[87..].iter().all(|p| *p * 16384.0 < ECHO_SPAN as f32 && (p * 16384.0).fract() == 0.0));
        let pitches: Vec<f64> = (0..200).map(|i| 60.0 * (10000.0f64 / 60.0).powf(i as f64 / 199.0)).collect();
        let curve = |sent: &[f32]| {
            let played = played(sent, 16384);
            let s = spectrum(&played);
            let n = s.len() as f64;
            pitches.iter().map(|f| { let c = s[(f / RATE * n).round() as usize]; 10.0 * (c.re * c.re + c.im * c.im).max(1e-30).log10() }).collect::<Vec<f64>>()
        };
        let want: Vec<f64> = { let s = spectrum(&x); let n = s.len() as f64; pitches.iter().map(|f| { let c = s[(f / RATE * n).round() as usize]; 10.0 * (c.re * c.re + c.im * c.im).max(1e-30).log10() }).collect() };
        let low = |c: &[f64]| { let v: Vec<f64> = pitches.iter().zip(c).filter(|(f, _)| (200.0..=300.0).contains(*f)).map(|(_, d)| *d).collect(); v.iter().sum::<f64>() / v.len() as f64 };
        let apart = |c: &[f64]| { let off = low(&want) - low(c); c.iter().zip(&want).map(|(a, b)| (a + off - b).abs()).sum::<f64>() / c.len() as f64 };
        let (before, after) = (curve(&start), curve(&sent));
        assert!((low(&before) - low(&after)).abs() < 0.3, "{} then {} dB", low(&before), low(&after));
        assert!(apart(&after) <= apart(&before) + 0.05, "{} then {} dB", apart(&before), apart(&after));
    }

    /// The 20 ms way always puts echoes past where the others stop, never past 20 ms, and keeps
    /// the form of what the unit takes, even for a sound that is over long before.
    #[test]
    fn long_way_reaches_past_the_others() {
        let mpt: Vec<f64> = (0..4000).map(|i| i as f64).map(|i| 0.5 * (-i / 150.0).exp() * (i / 40.0).cos()).collect();
        let path = std::env::temp_dir().join(format!("boss-gt1000-editor-redux-long-{}.wav", std::process::id()));
        std::fs::write(&path, wav(3, 32, 1, 96000, &mpt.iter().flat_map(|v| (*v as f32).to_le_bytes()).collect::<Vec<_>>())).unwrap();
        let data = convert(&Job { way: Way::Long, ..Job::default() }, &path).unwrap();
        std::fs::remove_file(&path).ok();
        let sent: Vec<f32> = data.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        assert_eq!(sent.len(), 119);
        assert!(sent.iter().all(|v| v.is_finite()));
        assert!(sent[55..87].iter().all(|l| l.abs() <= 1.3));
        let at: Vec<usize> = sent[87..].iter().map(|p| (p * 16384.0).round() as usize).collect();
        assert!(at.windows(2).all(|p| p[0] < p[1]), "{at:?}");
        assert!(at.iter().all(|p| *p < LONG_SPAN), "{at:?}");
        assert!(at.iter().filter(|p| **p >= ECHO_SPAN).count() >= LATE, "{at:?}");
    }

    /// Not part of the usual run: the closer and 20 ms ways for each .wav named in `IRS` (with :).
    #[test]
    #[ignore]
    fn judge_the_long_way() {
        for name in std::env::var("IRS").unwrap().split(':') {
            let (x, rate, _) = left_channel(&std::fs::read(name).unwrap(), Way::Closer).unwrap();
            let (goal, _) = target(&resample(&Job::default(), x.clone(), rate).unwrap());
            for way in [Way::Closer, Way::Long] {
                let started = std::time::Instant::now();
                let known = std::env::var_os("KNOWN").map(PathBuf::from);
                let data = convert(&Job { way, known, ..Job::default() }, Path::new(name)).unwrap();
                let sent: Vec<f32> = data.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
                let at: Vec<usize> = sent[87..].iter().map(|p| (p * 16384.0).round() as usize).collect();
                let late = at.iter().filter(|p| **p >= ECHO_SPAN).count();
                println!(
                    "{name} {way:?}: {:.2} dB from the IR, {:.2} by ear, last echo {:.1} ms, {late} late, {:.4} in time, {:.0} s",
                    tune::apart(&sent, &x, rate, false), tune::apart(&sent, &x, rate, true), *at.last().unwrap() as f64 / 96.0,
                    distance(&played(&sent, goal.len()), &goal) / goal.iter().map(|v| v * v).sum::<f64>(),
                    started.elapsed().as_secs_f64()
                );
            }
        }
    }

    #[test]
    fn progress_and_cancelling() {
        let job = Job::default();
        assert_eq!(job.percent(), 1);
        job.enter(11).unwrap();
        job.step.store(351, Relaxed);
        assert_eq!(job.percent(), 42);
        job.enter(5).unwrap();
        assert_eq!(job.percent(), 42);
        job.enter(14).unwrap();
        job.step.store(702, Relaxed);
        assert_eq!(job.percent(), 99);
        job.enter(15).unwrap();
        assert_eq!(job.percent(), 100);
        job.cancelled.store(true, Relaxed);
        assert_eq!(job.enter(1), Err(Refused::Cancelled));
        assert_eq!(job.spread(5, 1, |i| i), Err(Refused::Cancelled));
    }
}
