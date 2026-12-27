//! Goes on from the original's result to settings that sound closer to the recording. This is
//! this host's own method; the original has nothing like it.
//!
//! What goes to the unit keeps the original's form: the same parts, settings inside the ranges
//! the original searches, echoes only at the places it uses. The differences are that closeness
//! is judged in proportion to how loud each pitch is, at pitches spread evenly by ear, and that
//! echoes and resonance levels are worked out together for each choice of settings.
//!
//! The experimental ways also use the three filters the original always leaves empty. The unit's
//! own cabinets use them, and its firmware loads a person's IR the same way (see MECHANICS.md).

use super::*;
use std::collections::HashMap;
use std::sync::Mutex;

/// Pitches compared, evenly spread by ear between these two (Hz).
pub(super) const PITCHES: usize = 500;
const LOWEST: f64 = 40.0;
const HIGHEST: f64 = 20000.0;
/// Pitches quieter than the loudest by more than this many dB count less and less.
const QUIET: f64 = 15.0;
/// No echo is stronger than the original gives cabinet-like sounds.
const STRONGEST: f64 = 1.3;
/// The highest level the original gives a resonance (dB).
const RING_TOP: i32 = 7;
/// Random changes tried: rounds, and how many in each.
const ROUNDS: usize = 300;
const TRIES: usize = 256;
/// The experimental way searches this many times from different places, and keeps the best.
const STARTS: usize = 4;
/// Settings without and with the filters the original leaves empty.
const USUAL: usize = 16;
const ALL: usize = 25;
/// Together those filters change no pitch by more than this many dB either way, so a unit that
/// skips them can't play anything much louder than meant. More room gave nothing clear.
const EXTRA_MOST: i32 = 6;

/// High-pass pitch and width; peak and shelf pitch, width and gain; each resonance's pitch and
/// ms; pitch, width and gain of a peak in each filter the original leaves empty.
type Settings = [i32; ALL];
const RANGES: [(i32, i32); ALL] = [
    (20, 300), (50, 500),
    (200, 2000), (20, 400), (-24, 0),
    (1000, 10000), (50, 400), (-90, 0),
    (50, 400), (5, 230), (50, 400), (5, 230), (50, 400), (5, 230), (50, 400), (5, 230),
    (80, 12000), (30, 1200), (-EXTRA_MOST, EXTRA_MOST),
    (80, 12000), (30, 1200), (-EXTRA_MOST, EXTRA_MOST),
    (80, 12000), (30, 1200), (-EXTRA_MOST, EXTRA_MOST),
];

impl Complex {
    const ZERO: Complex = Complex { re: 0.0, im: 0.0 };

    fn times(self, o: Complex) -> Complex {
        Complex { re: self.re * o.re - self.im * o.im, im: self.re * o.im + self.im * o.re }
    }

    /// The real part of `self` times the mirror image of `o`.
    fn along(self, o: Complex) -> f64 {
        self.re * o.re + self.im * o.im
    }
}

fn filters(s: &Settings) -> [Biquad; 3] {
    [
        Biquad::high_pass(warp(s[0]), s[1]),
        Biquad::peak(warp(s[2]), s[3], gain(s[4])),
        Biquad::half_shelf(warp(s[5]), s[6], gain(s[7])),
    ]
}

/// The peaks in the filters the original leaves empty. One without gain stays empty.
fn extras(s: &Settings) -> [Biquad; 3] {
    [0, 1, 2].map(|i| match s[USUAL + 3 * i..] {
        [_, _, 0, ..] => Biquad::NOTHING,
        [f, q, g, ..] => Biquad::peak(warp(f), q, gain(g)),
        _ => unreachable!(),
    })
}

fn ring(s: &Settings, i: usize) -> Ring {
    Ring::new(s[8 + 2 * i], s[9 + 2 * i])
}

/// How much an error counts at each pitch, from the recording's power there: in proportion, but
/// less at pitches quieter than the loudest by more than `quiet` dB.
pub(super) fn weights(power: impl Iterator<Item = f64> + Clone, quiet: f64) -> Vec<f64> {
    let least = power.clone().fold(0.0, f64::max) * 10f64.powf(-quiet / 10.0);
    power.map(|p| 1.0 / p.max(least)).collect()
}

/// The recording's level at each pitch compared.
pub(super) fn levels(goal: &[f64]) -> Vec<f32> {
    Goal::new(goal, ECHO_SPAN, true, 0).sound.iter().map(|c| c.along(*c).sqrt() as f32).collect()
}

/// The sums of `solve` that go over every place: for each pitch, what each place has in common
/// with the first place and with each resonance, and with what is wanted.
fn add_pitches(across: &(Vec<f64>, Vec<f64>), first: &[Complex], rings: [&[Complex]; 4], loud: &[f64], wanted: &[Complex], sums: [&mut [f64]; 6]) {
    let [apart, b0, b1, b2, b3, gone] = sums;
    let n = apart.len();
    let (b0, b1, b2, b3, gone) = (&mut b0[..n], &mut b1[..n], &mut b2[..n], &mut b3[..n], &mut gone[..n]);
    for i in 0..PITCHES {
        let (re, im) = (&across.0[i * n..(i + 1) * n], &across.1[i * n..(i + 1) * n]);
        let (l, w, f) = (loud[i], wanted[i], first[i]);
        let [r0, r1, r2, r3] = rings.map(|r| r[i]);
        for k in 0..n {
            let (pr, pi) = (re[k], im[k]);
            apart[k] += (f.re * pr + f.im * pi) * l;
            b0[k] += (r0.re * pr + r0.im * pi) * l;
            b1[k] += (r1.re * pr + r1.im * pi) * l;
            b2[k] += (r2.re * pr + r2.im * pi) * l;
            b3[k] += (r3.re * pr + r3.im * pi) * l;
            gone[k] += pr * w.re + pi * w.im;
        }
    }
}

/// The recording at the pitches compared.
struct Goal {
    /// sin and cos of each pitch's turn and of twice it, worked out once (every filter needs them).
    trig: Vec<[f64; 4]>,
    sound: Vec<Complex>,
    weight: Vec<f64>,
    /// What an echo at each place does at each pitch.
    places: Vec<Vec<Complex>>,
    /// The same, pitch by pitch (all places at one pitch side by side), split into the real and
    /// imaginary parts: the sums over pitches then run for every place at once.
    across: (Vec<f64>, Vec<f64>),
    /// Whether the four resonances are used.
    rings: bool,
    /// At least this many echoes come after `ECHO_SPAN`.
    late: usize,
    /// How far each choice of settings already tried came: searches try many twice.
    tried: Mutex<HashMap<Settings, f64>>,
}

/// One choice of settings at those pitches: the filters, and the four resonances before them.
struct Shape {
    filter: Vec<Complex>,
    /// Whether the extra filters keep to `EXTRA_MOST`.
    safe: bool,
    rings: Vec<Vec<Complex>>,
}

/// Echo levels by place, then the four resonance levels.
type Levels = Vec<f64>;

impl Goal {
    /// Echoes go up to `span` samples.
    fn new(goal: &[f64], span: usize, rings: bool, late: usize) -> Self {
        let turn = |i: usize| 2.0 * PI / RATE * LOWEST * (HIGHEST / LOWEST).powf(i as f64 / (PITCHES - 1) as f64);
        let turns: Vec<f64> = (0..PITCHES).map(turn).collect();
        let at = |w: f64, n: usize| {
            let (sin, cos) = (w * n as f64).sin_cos();
            Complex { re: cos, im: -sin }
        };
        let hear = |&w: &f64| {
            goal.iter().enumerate().fold(Complex::ZERO, |sum, (n, v)| {
                let t = at(w, n);
                Complex { re: sum.re + v * t.re, im: sum.im + v * t.im }
            })
        };
        let sound: Vec<Complex> = turns.iter().map(hear).collect();
        let power = |c: &Complex| c.along(*c);
        let places: Vec<Vec<Complex>> = (0..span.div_ceil(ECHO_STEP)).map(|k| turns.iter().map(|&w| at(w, k * ECHO_STEP)).collect()).collect();
        let across = (0..PITCHES).flat_map(|i| places.iter().map(move |p| p[i])).map(|c| (c.re, c.im)).unzip();
        Goal {
            across,
            trig: turns.iter().map(|w| { let ((s1, c1), (s2, c2)) = (w.sin_cos(), (2.0 * w).sin_cos()); [s1, c1, s2, c2] }).collect(),
            weight: weights(sound.iter().map(power), QUIET),
            places,
            rings,
            late,
            tried: Mutex::new(HashMap::new()),
            sound,
        }
    }

    fn response(&self, f: &Biquad) -> Vec<Complex> {
        let one = |&[s1, c1, s2, c2]: &[f64; 4]| {
            let top = Complex { re: f.b[0] + f.b[1] * c1 + f.b[2] * c2, im: -f.b[1] * s1 - f.b[2] * s2 };
            let bottom = Complex { re: 1.0 - f.a[0] * c1 - f.a[1] * c2, im: f.a[0] * s1 + f.a[1] * s2 };
            let size = bottom.along(bottom);
            top.times(Complex { re: bottom.re / size, im: -bottom.im / size })
        };
        self.trig.iter().map(one).collect()
    }

    fn shape(&self, s: &Settings) -> Shape {
        let [high_pass, peak, shelf] = filters(s).map(|f| self.response(&f));
        let rings = (0..4).map(|i| {
            let (b, a) = ring(s, i).as_filter();
            self.response(&Biquad { b, a })
        });
        let mut filter: Vec<Complex> = (0..PITCHES).map(|i| high_pass[i].times(peak[i]).times(shelf[i].times(shelf[i]))).collect();
        let mut safe = true;
        if s[USUAL..].chunks(3).any(|e| e[2] != 0) {
            let [a, b, c] = extras(s).map(|f| self.response(&f));
            let most = gain(EXTRA_MOST) * 1.001;
            for (i, f) in filter.iter_mut().enumerate() {
                let extra = a[i].times(b[i]).times(c[i]);
                let size = extra.along(extra).sqrt();
                safe &= size <= most && size >= 1.0 / most;
                *f = f.times(extra);
            }
        }
        Shape {
            filter,
            safe,
            rings: rings.collect(),
        }
    }

    /// How far `levels` through `shape` is from the recording (mean squared, as a proportion).
    fn error(&self, shape: &Shape, levels: &Levels) -> f64 {
        let parts: Vec<_> = self.places.iter().chain(&shape.rings).zip(levels).filter(|(_, v)| **v != 0.0).collect();
        let one = |i: usize| {
            let dry = parts.iter().fold(Complex::ZERO, |sum, (p, v)| Complex { re: sum.re + *v * p[i].re, im: sum.im + *v * p[i].im });
            let wet = dry.times(shape.filter[i]);
            let off = Complex { re: wet.re - self.sound[i].re, im: wet.im - self.sound[i].im };
            off.along(off) * self.weight[i]
        };
        (0..PITCHES).map(one).sum::<f64>() / PITCHES as f64
    }

    /// The closest echoes and resonance levels for these settings: each time the echo that helps
    /// most is added and all levels follow (least squares, by growing a Cholesky factor).
    fn solve(&self, s: &Settings) -> (f64, Levels) {
        let shape = self.shape(s);
        let places = self.places.len();
        let parts = places + 4;
        let picks = ECHOES + if self.rings { 4 } else { 0 };
        if !shape.safe {
            return (f64::INFINITY, Vec::new());
        }
        let loud: Vec<f64> = shape.filter.iter().zip(&self.weight).map(|(f, w)| f.along(*f) * w).collect();
        let wanted: Vec<Complex> = (0..PITCHES)
            .map(|i| {
                let f = shape.filter[i];
                let c = self.sound[i].times(Complex { re: f.re, im: -f.im });
                Complex { re: c.re * self.weight[i], im: c.im * self.weight[i] }
            })
            .collect();
        let part = |k: usize| if k < places { &self.places[k] } else { &shape.rings[k - places] };
        let common = |a: &[Complex], b: &[Complex]| a.iter().zip(b).zip(&loud).map(|((a, b), w)| a.along(*b) * w).sum::<f64>();
        // Every sum below adds its terms in pitch order, like one sum at a time would, so the
        // results are the same to the last bit; it only goes through the pitches once.
        let zero: f64 = std::iter::empty::<f64>().sum();
        // Two echoes have in common only what their distance says.
        let mut apart = vec![zero; places];
        let mut beside: Vec<Vec<f64>> = vec![vec![zero; parts]; 4];
        let mut missing = vec![zero; parts];
        {
            let [b0, b1, b2, b3] = &mut beside[..] else { unreachable!() };
            let sums = [&mut apart[..], &mut b0[..places], &mut b1[..places], &mut b2[..places], &mut b3[..places], &mut missing[..places]];
            let rings = [0, 1, 2, 3].map(|r| &shape.rings[r][..]);
            add_pitches(&self.across, &self.places[0], rings, &loud, &wanted, sums);
        }
        for (r, row) in beside.iter_mut().enumerate() {
            for k in places..parts {
                row[k] = common(&shape.rings[r], part(k));
            }
        }
        for k in places..parts {
            missing[k] = part(k).iter().zip(&wanted).map(|(p, w)| p.along(*w)).sum();
        }
        let shared = |a: usize, b: usize| match (a < places, b < places) {
            (true, true) => apart[a.abs_diff(b)],
            (true, false) => beside[b - places][a],
            _ => beside[a - places][b],
        };

        // Keeps near-copies from cancelling each other with huge levels.
        let calm = 1e-6 * apart[0];
        let mut own: Vec<f64> = (0..parts).map(|k| shared(k, k) + calm).collect();
        // The growing factor, one row of `parts` per step.
        let mut factor: Vec<f64> = vec![0.0; picks * parts];
        let mut chosen: Vec<usize> = Vec::with_capacity(picks);
        let mut taken = vec![false; parts];
        let mut levels = Vec::with_capacity(picks);
        let mut before = vec![zero; parts];
        // The first place after `ECHO_SPAN`, and how many echoes still have to go there.
        let (after, mut owed) = (ECHO_SPAN.div_ceil(ECHO_STEP), self.late);
        for step in 0..picks {
            let helps = |k: usize| missing[k] * missing[k] / own[k];
            let k = if self.rings && step < 4 {
                places + step
            } else {
                // The last ones go there when the search hasn't put enough there by itself.
                let from = if owed > 0 && picks - step <= owed { after } else { 0 };
                let free = (from..places).filter(|k| !taken[*k]);
                free.max_by(|a, b| helps(*a).total_cmp(&helps(*b))).unwrap()
            };
            let size = own[k].max(calm).sqrt();
            let go = missing[k] / size;
            before.iter_mut().for_each(|b| *b = zero);
            for j in 0..step {
                let row = &factor[j * parts..(j + 1) * parts];
                let a = row[k];
                before.iter_mut().zip(row).for_each(|(b, r)| *b += a * r);
            }
            let row = &mut factor[step * parts..(step + 1) * parts];
            for c in 0..parts {
                let v = (shared(k, c) - before[c]) / size;
                row[c] = v;
                own[c] = (own[c] - v * v).max(calm);
                missing[c] -= v * go;
            }
            row[k] = size;
            if (after..places).contains(&k) {
                owed = owed.saturating_sub(1);
            }
            chosen.push(k);
            taken[k] = true;
            levels.push(go);
        }
        for i in (0..picks).rev() {
            levels[i] /= factor[i * parts + chosen[i]];
            for j in 0..i {
                levels[j] -= factor[j * parts + chosen[i]] * levels[i];
            }
        }

        let mut all = vec![0.0; parts];
        chosen.iter().zip(&levels).for_each(|(k, v)| all[*k] = *v);
        // The unit's memory has room for exactly `ECHOES` of them.
        let fits = all[..places].iter().filter(|v| **v as f32 != 0.0).count() == ECHOES
            && all[..places].iter().all(|v| v.abs() <= STRONGEST)
            && all[places..].iter().all(|v| v.abs() <= gain(RING_TOP));
        (if fits { self.error(&shape, &all) } else { f64::INFINITY }, all)
    }

    /// The best of `tries`, if it is better than `best`.
    fn pick(&self, job: &Job, tries: &[Settings], best: &mut Found) -> Result<bool, Refused> {
        // Settings tried before are not worked out again; their levels are, if they win.
        let found = job.spread(tries.len(), 0, |i| {
            if let Some(error) = self.tried.lock().unwrap().get(&tries[i]) {
                return (*error, None);
            }
            let (error, levels) = self.solve(&tries[i]);
            self.tried.lock().unwrap().insert(tries[i], error);
            (error, Some(levels))
        })?;
        let before = best.error;
        for (s, (error, levels)) in tries.iter().zip(found) {
            if error < best.error {
                let levels = levels.unwrap_or_else(|| self.solve(s).1);
                *best = Found { error, settings: *s, levels };
            }
        }
        Ok(best.error < before * 0.9995)
    }

    /// Moves one of the first `free` settings at a time, in smaller and smaller steps.
    fn settle(&self, job: &Job, best: &mut Found, free: usize) -> Result<(), Refused> {
        let mut reach = 0.3;
        while reach > 0.004 {
            let mut tries = Vec::new();
            for (i, (low, high)) in RANGES.into_iter().enumerate().take(free) {
                let now = best.settings[i];
                // In proportion to the setting; gains, which pass through 0, by a fixed size.
                let size = reach * if low < 0 { 24.0 } else { now as f64 };
                for part in [-1.0, -0.5, 0.5, 1.0] {
                    let mut s = best.settings;
                    let step = (part * size).abs().max(1.0).copysign(part);
                    s[i] = (now as f64 + step).round().clamp(low as f64, high as f64) as i32;
                    if s[i] != now {
                        tries.push(s);
                    }
                }
            }
            if !self.pick(job, &tries, best)? {
                reach *= 0.5;
            }
        }
        Ok(())
    }

    /// Tries random changes to the first `free` settings, then settles. `done` is told after
    /// each round.
    fn search(&self, job: &Job, best: &mut Found, free: usize, dice: &mut Dice, mut done: impl FnMut()) -> Result<(), Refused> {
        self.settle(job, best, free)?;
        for _ in 0..ROUNDS {
            let tries: Vec<Settings> = (0..TRIES).map(|n| dice.shake(&best.settings, n, free)).collect();
            self.pick(job, &tries, best)?;
            done();
        }
        self.settle(job, best, free)
    }
}

#[derive(Clone)]
struct Found {
    error: f64,
    settings: Settings,
    levels: Levels,
}

/// Evenly spread numbers from 0 to 1, the same every time so that a sound always converts alike.
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    /// `s` with about a quarter of its first `free` settings moved, by less for a higher `n`.
    fn shake(&mut self, s: &Settings, n: usize, free: usize) -> Settings {
        let reach = 0.5f64.powi((n % 8) as i32);
        let mut out = *s;
        for (v, (low, high)) in out.iter_mut().zip(RANGES).take(free) {
            if self.roll() < 0.25 {
                *v = (*v as f64 + (self.roll() - 0.5) * reach * (high - low) as f64).round() as i32;
                *v = (*v).clamp(low, high);
            }
        }
        out
    }
}

/// A fit at least as close as `fit`, by this module's measure, with echoes up to `span` samples.
/// Without `rings` it leaves the four resonances silent and searches again from the start.
pub(super) fn improve(job: &Job, goal: &[f64], fit: Fit, span: usize, rings: bool) -> Result<Fit, Refused> {
    let goal = Goal::new(goal, span, rings, job.way.late());
    let places = goal.places.len();
    let [(hf, hq, _), (pf, pq, pg), (sf, sq, sg)] = fit.settings;
    let r = &fit.rings;
    let mut start: Settings = [
        hf, hq, pf, pq, pg, sf, sq, sg,
        r[0].pitch, r[0].ms, r[1].pitch, r[1].ms, r[2].pitch, r[2].ms, r[3].pitch, r[3].ms,
        300, 100, 0, 1500, 100, 0, 6000, 100, 0,
    ];
    start.iter_mut().zip(RANGES).for_each(|(v, (low, high))| *v = (*v).clamp(low, high));

    let (error, levels) = goal.solve(&start);
    let first = Found { error, settings: start, levels };
    let mut dice = Dice(88_172_645_463_325_252);
    // The early closer way (0.4.0 and before) searches once, inside the original's filters; the
    // others search fully, and the closer way then tunes the result (tune.rs).
    let starts = if job.way == Way::EarlyCloser { 0 } else { STARTS };
    let mut rounds = 0;
    let mut done = || {
        job.polished.store((100 * rounds / ((1 + starts) * ROUNDS)) as i32, Relaxed);
        rounds += 1;
    };
    let mut best = first.clone();
    goal.search(job, &mut best, USUAL, &mut dice, &mut done)?;
    // One search goes on from the closer way's result, so this is never further off than that.
    let usual = best.clone();
    for n in 0..starts {
        let mut found = if n == 0 { usual.clone() } else { first.clone() };
        goal.search(job, &mut found, ALL, &mut dice, &mut done)?;
        if found.error < best.error {
            best = found;
        }
    }

    if !rings && !best.error.is_finite() {
        return Err(Refused::Unsupported);
    }
    let mut before: Levels = (0..places).map(|k| fit.echoes.get(k * ECHO_STEP).copied().unwrap_or(0.0)).collect();
    before.extend(r.iter().map(|r| r.level));
    // The original's result has no late echoes, so the 20 ms way can't fall back on it.
    if job.way.late() > 0 && !best.error.is_finite() {
        return Err(Refused::Unsupported);
    }
    if rings && job.way.late() == 0 && best.error >= goal.error(&goal.shape(&start), &before) {
        return Ok(fit);
    }
    let [high_pass, peak, shelf] = filters(&best.settings);
    let mut echoes = vec![0.0; span];
    (0..places).for_each(|k| echoes[k * ECHO_STEP] = best.levels[k]);
    let rings = [0, 1, 2, 3].map(|i| Ring { level: best.levels[places + i], ..ring(&best.settings, i) });
    Ok(Fit { extras: extras(&best.settings), high_pass, peak, shelf, rings, echoes, ..fit })
}
