//! The last step of the closer way: it starts from what the experimental way sends and keeps its
//! form (the same seven filters and four resonances, 32 echoes, inside the same limits). Only two
//! things change:
//!
//! 1. Where the echoes are: any sample below `ECHO_SPAN`, not only every `ECHO_STEP`th. The unit's
//!    own cabinets do the same: of their 31042 echoes in firmware 4.02, 13437 are not on a
//!    multiple of 7.
//! 2. How loud the echoes and resonances are, so that the curve in dB comes close to the IR's both
//!    pitch by pitch and smoothed by thirds of an octave. Big differences (deep notches, the steep
//!    fall above the cabinet's top) count only in proportion (`ROBUST`), so they don't pull the
//!    rest away.
//!
//! The result is then set to the experimental way's level at 200-300 Hz, where every way sets its
//! level, and kept only if it is closer to the recording than the experimental result by another
//! measure (`apart`); otherwise the experimental result is sent. MECHANICS.md has the results.

use super::*;

/// Pitches compared, evenly spread by ear.
const POINTS: usize = 400;
const LOW: f64 = 40.0;
const HIGH: f64 = 20000.0;
/// Smoothed comparison: a third of an octave around each pitch.
const THIRD: f64 = 1.0 / 3.0;
const DB: f64 = 8.685889638065035; // 20 / ln 10

struct Problem {
    /// Filters' response at each pitch.
    filter: Vec<Complex>,
    /// Resonances' response at each pitch.
    rings: Vec<Vec<Complex>>,
    /// Pitch of each point (radians per sample at RATE).
    turns: Vec<f64>,
    /// Target in dB at each point.
    target: Vec<f64>,
    weight: Vec<f64>,
    /// For each point, the points within a third of an octave around it.
    window: Vec<(usize, usize)>,
    smooth_weight: f64,
    /// sin and cos of each point's turn times each echo place, worked out once: `wave[place][point]`.
    wave: Vec<Vec<(f64, f64)>>,
}

struct State {
    places: Vec<usize>,
    /// Echo levels then the 4 resonance levels, then the overall dB offset.
    x: Vec<f64>,
}

fn cmul(a: Complex, b: Complex) -> Complex {
    Complex { re: a.re * b.re - a.im * b.im, im: a.re * b.im + a.im * b.re }
}

fn resp(f: &Biquad, w: f64) -> Complex {
    let ((s1, c1), (s2, c2)) = (w.sin_cos(), (2.0 * w).sin_cos());
    let top = Complex { re: f.b[0] + f.b[1] * c1 + f.b[2] * c2, im: -f.b[1] * s1 - f.b[2] * s2 };
    let bottom = Complex { re: 1.0 - f.a[0] * c1 - f.a[1] * c2, im: f.a[0] * s1 + f.a[1] * s2 };
    let size = bottom.re * bottom.re + bottom.im * bottom.im;
    cmul(top, Complex { re: bottom.re / size, im: -bottom.im / size })
}

impl Problem {
    fn n(&self) -> usize {
        self.turns.len()
    }

    /// dB at each point, and the dry sum D at each point.
    fn model(&self, s: &State) -> (Vec<f64>, Vec<Complex>) {
        let e = s.places.len();
        let mut db = Vec::with_capacity(self.n());
        let mut dry = Vec::with_capacity(self.n());
        for i in 0..self.n() {
            let mut d = Complex { re: 0.0, im: 0.0 };
            for k in 0..e {
                let (sn, cs) = self.wave[s.places[k]][i];
                d.re += s.x[k] * cs;
                d.im -= s.x[k] * sn;
            }
            for j in 0..4 {
                d.re += s.x[e + j] * self.rings[j][i].re;
                d.im += s.x[e + j] * self.rings[j][i].im;
            }
            let h = cmul(d, self.filter[i]);
            let p = (h.re * h.re + h.im * h.im).max(1e-30);
            db.push(0.5 * DB * p.ln() + s.x[e + 4]);
            dry.push(d);
        }
        (db, dry)
    }

    /// `sound` (at `RATE`) at each point.
    fn hear(&self, sound: &[f64]) -> Vec<Complex> {
        let at = |w: &f64| {
            sound.iter().enumerate().fold(Complex { re: 0.0, im: 0.0 }, |sum, (n, v)| {
                let (sn, cs) = (w * n as f64).sin_cos();
                Complex { re: sum.re + v * cs, im: sum.im - v * sn }
            })
        };
        self.turns.iter().map(at).collect()
    }

    /// `count` echoes on any sample, with the resonances, that come close to `sound`: each time the
    /// one that helps most. Points count in proportion to how loud they are, less and less from
    /// `quiet` dB under the loudest. At least `late` echoes come after `ECHO_SPAN`.
    fn choose(&self, sound: &[Complex], quiet: f64, count: usize, late: usize) -> Option<State> {
        let power = |c: &Complex| c.re * c.re + c.im * c.im;
        let floor = sound.iter().map(power).fold(0.0, f64::max) * 10f64.powf(-quiet / 10.0);
        let weight: Vec<f64> = sound.iter().map(|c| 1.0 / (power(c) + floor).sqrt()).collect();
        // Real parts then imaginary parts, weighted.
        let row = |v: &dyn Fn(usize) -> Complex| -> Vec<f64> {
            let all: Vec<Complex> = (0..self.n()).map(v).collect();
            all.iter().zip(&weight).map(|(c, w)| c.re * w).chain(all.iter().zip(&weight).map(|(c, w)| c.im * w)).collect()
        };
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
        let echo = |k: usize| row(&|i| cmul(Complex { re: self.wave[k][i].1, im: -self.wave[k][i].0 }, self.filter[i]));
        let span = self.wave.len();
        let parts: Vec<Vec<f64>> = (0..span).map(echo).chain((0..4).map(|j| row(&|i| cmul(self.rings[j][i], self.filter[i])))).collect();
        let wanted = row(&|i| sound[i]);

        let size: Vec<f64> = parts.iter().map(|p| dot(p, p)).collect();
        // What of each part, and of the sound, the chosen ones don't cover yet.
        let mut own = size.clone();
        let mut missing: Vec<f64> = parts.iter().map(|p| dot(p, &wanted)).collect();
        let mut chosen: Vec<usize> = Vec::new();
        let mut basis: Vec<Vec<f64>> = Vec::new();
        for step in 0..count + 4 {
            let k = if step < 4 {
                span + step
            } else {
                let owed = late.saturating_sub(chosen.iter().filter(|k| (ECHO_SPAN..span).contains(k)).count());
                let from = if owed > 0 && count + 4 - step <= owed { ECHO_SPAN } else { 0 };
                let helps = |k: usize| missing[k] * missing[k] / own[k].max(1e-6 * size[k]);
                (from..span).filter(|k| !chosen.contains(k)).max_by(|a, b| helps(*a).total_cmp(&helps(*b)))?
            };
            let mut q = parts[k].clone();
            for b in &basis {
                let along = dot(b, &q);
                q.iter_mut().zip(b).for_each(|(q, b)| *q -= along * b);
            }
            let length = dot(&q, &q).sqrt().max(1e-12);
            q.iter_mut().for_each(|v| *v /= length);
            let left = dot(&q, &wanted);
            for (j, p) in parts.iter().enumerate() {
                let along = dot(&q, p);
                own[j] -= along * along;
                missing[j] -= along * left;
            }
            chosen.push(k);
            basis.push(q);
        }
        // All levels together; the small addition keeps near-copies from cancelling each other.
        let mut a: Vec<Vec<f64>> = chosen.iter().map(|i| chosen.iter().map(|j| dot(&parts[*i], &parts[*j])).collect()).collect();
        for (i, row) in a.iter_mut().enumerate() {
            row[i] += 1e-6 * size[0];
        }
        let levels = gauss(a, chosen.iter().map(|k| dot(&parts[*k], &wanted)).collect())?;
        let x = levels[4..].iter().chain(&levels[..4]).copied().chain([0.0]).collect();
        let mut s = State { places: chosen[4..].to_vec(), x };
        clamp(&mut s);
        Some(s)
    }

    /// `s` with echo `k` at each of the few places where a new one would help most, silent there
    /// until the levels are worked out again. At least `late` echoes stay after `ECHO_SPAN`.
    fn elsewhere(&self, s: &State, k: usize, late: usize) -> Vec<State> {
        let mut without = State { places: s.places.clone(), x: s.x.clone() };
        without.x[k] = 0.0;
        let (db, dry) = self.model(&without);
        let raw: Vec<f64> = db.iter().zip(&self.target).map(|(m, t)| m - t).collect();
        // Big differences pull only in proportion, as in `loss`; the smoothed ones pull too.
        let calm = |r: f64| r.clamp(-ROBUST, ROBUST);
        let pull: Vec<f64> = raw.iter().zip(self.smooth(&raw)).zip(&self.weight).map(|((r, m), w)| w * (calm(*r) + self.smooth_weight * calm(m))).collect();
        let others = s.places.iter().enumerate().filter(|(i, place)| *i != k && **place >= ECHO_SPAN).count();
        let from = if others < late { ECHO_SPAN } else { 0 };
        let mut help: Vec<(f64, usize)> = (from..self.wave.len())
            .filter(|n| !s.places.contains(n))
            .map(|n| {
                let (mut along, mut size) = (0.0, 0.0);
                for (i, d) in dry.iter().enumerate() {
                    let (sn, cs) = self.wave[n][i];
                    // The change is taken as small; near a deep notch it isn't, so those count less.
                    let j = (d.re * cs - d.im * sn) / (d.re * d.re + d.im * d.im + 1e-3);
                    along += pull[i] * j;
                    size += self.weight[i] * j * j;
                }
                (along * along / size.max(1e-30), n)
            })
            .collect();
        help.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut picked: Vec<usize> = Vec::new();
        for (_, n) in help {
            if picked.iter().all(|q| q.abs_diff(n) > 6) {
                picked.push(n);
                if picked.len() == ELSEWHERE {
                    break;
                }
            }
        }
        picked
            .into_iter()
            .map(|n| {
                let mut t = State { places: without.places.clone(), x: without.x.clone() };
                t.places[k] = n;
                t
            })
            .collect()
    }

    fn smooth(&self, v: &[f64]) -> Vec<f64> {
        self.window.iter().map(|&(a, b)| v[a..=b].iter().sum::<f64>() / (b - a + 1) as f64).collect()
    }

    /// Residuals (point by point, then smoothed), already weighted.
    fn residuals(&self, db: &[f64]) -> Vec<f64> {
        let raw: Vec<f64> = db.iter().zip(&self.target).map(|(m, t)| m - t).collect();
        let sm = self.smooth(&raw);
        let ws = self.smooth_weight.sqrt();
        raw.iter().zip(&self.weight).map(|(r, w)| r * w.sqrt())
            .chain(sm.iter().zip(&self.weight).map(|(r, w)| r * w.sqrt() * ws))
            .collect()
    }

    /// Levenberg-Marquardt on the levels, places and offset fixed. (Moving the offset too would let
    /// every level shrink or grow together for nothing, and the limits would then cut them.)
    fn solve_levels(&self, s: &mut State, steps: usize) -> f64 {
        let e = s.places.len();
        let m = e + 4;
        let n = self.n();
        let mut mu = 1e-3;
        let (mut db, mut dry) = self.model(s);
        let mut res = self.residuals(&db);
        let mut err = loss(&res);
        for _ in 0..steps {
            // Jacobian of dB at each point.
            let mut jac = vec![vec![0.0; m]; n];
            for i in 0..n {
                let d = dry[i];
                let size = (d.re * d.re + d.im * d.im).max(1e-30);
                for k in 0..e {
                    let (sn, cs) = self.wave[s.places[k]][i];
                    // Re(conj(D) * basis) / |D|^2, basis = cs - j sn
                    jac[i][k] = DB * (d.re * cs - d.im * sn) / size;
                }
                for j in 0..4 {
                    let b = self.rings[j][i];
                    jac[i][e + j] = DB * (d.re * b.re + d.im * b.im) / size;
                }
            }
            // Weighted rows: raw part then smoothed part.
            let ws = self.smooth_weight.sqrt();
            let mut rows: Vec<Vec<f64>> = Vec::with_capacity(2 * n);
            for i in 0..n {
                rows.push(jac[i].iter().map(|v| v * self.weight[i].sqrt()).collect());
            }
            for (i, &(a, b)) in self.window.iter().enumerate() {
                let cnt = (b - a + 1) as f64;
                let mut row = vec![0.0; m];
                for r in &jac[a..=b] {
                    for c in 0..m {
                        row[c] += r[c] / cnt;
                    }
                }
                rows.push(row.iter().map(|v| v * self.weight[i].sqrt() * ws).collect());
            }
            let mut jtj = vec![vec![0.0; m]; m];
            let mut jtr = vec![0.0; m];
            for (row, r) in rows.iter().zip(&res) {
                // Reweighted so that each step heads for the smaller `loss`, not for squares.
                let k = if r.abs() <= ROBUST { 1.0 } else { ROBUST / r.abs() };
                for a in 0..m {
                    if row[a] == 0.0 {
                        continue;
                    }
                    jtr[a] += k * row[a] * r;
                    for b in a..m {
                        jtj[a][b] += k * row[a] * row[b];
                    }
                }
            }
            for a in 0..m {
                for b in 0..a {
                    jtj[a][b] = jtj[b][a];
                }
            }
            let mut improved = false;
            for _ in 0..8 {
                let mut a = jtj.clone();
                for (i, row) in a.iter_mut().enumerate() {
                    row[i] += mu * (jtj[i][i] + 1e-9);
                }
                let Some(delta) = gauss(a, jtr.iter().map(|v| -v).collect()) else { break };
                let mut trial = State { places: s.places.clone(), x: s.x.clone() };
                for (v, d) in trial.x.iter_mut().zip(&delta) {
                    *v += d;
                }
                clamp(&mut trial);
                let (tdb, tdry) = self.model(&trial);
                let tres = self.residuals(&tdb);
                let terr = loss(&tres);
                if terr < err {
                    *s = trial;
                    db = tdb;
                    dry = tdry;
                    res = tres;
                    err = terr;
                    mu = (mu * 0.3).max(1e-7);
                    improved = true;
                    break;
                }
                mu *= 10.0;
            }
            if !improved {
                break;
            }
        }
        let _ = db;
        err
    }
}

/// Differences up to this many dB count as their square, bigger ones only in proportion, so that a
/// few deep notches or the steep fall above the cabinet's top don't pull the rest away.
const ROBUST: f64 = 1.0;
/// How many other places are tried for an echo at a time.
const ELSEWHERE: usize = 6;
/// The 20 ms way chooses its echoes once for each of these (dB under the loudest pitch).
const QUIETS: [f64; 5] = [15.0, 20.0, 25.0, 30.0, 35.0];

/// How far off a fit is: the sum of the differences counted as `ROBUST` says (Huber).
fn loss(res: &[f64]) -> f64 {
    res.iter().map(|r| if r.abs() <= ROBUST { 0.5 * r * r } else { ROBUST * (r.abs() - 0.5 * ROBUST) }).sum()
}

/// The same limits the closer ways keep to (the unit's own cabinets go further: echoes up to 2.03,
/// resonance levels up to 1.78).
fn clamp(s: &mut State) {
    let e = s.places.len();
    for v in &mut s.x[..e] {
        *v = v.clamp(-1.3, 1.3);
    }
    let top = gain(7);
    for v in &mut s.x[e..e + 4] {
        *v = v.clamp(-top, top);
    }
}

fn gauss(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() < 1e-18 {
            return None;
        }
        a.swap(c, p);
        b.swap(c, p);
        for r in c + 1..n {
            let f = a[r][c] / a[c][c];
            if f != 0.0 {
                for k in c..n {
                    a[r][k] -= f * a[c][k];
                }
                b[r] -= f * b[c];
            }
        }
    }
    let mut x = vec![0.0; n];
    for r in (0..n).rev() {
        let s: f64 = (r + 1..n).map(|k| a[r][k] * x[k]).sum();
        x[r] = (b[r] - s) / a[r][r];
    }
    Some(x)
}

/// How wide around each point the recording is heard, in octaves, and in how many pitches.
const SPREAD: f64 = 1.0 / 24.0;
const AROUND: usize = 9;
/// The check at the end: pitches from 60 Hz to 10 kHz.
const CHECKED: usize = 1500;

/// The recording's power at `f` Hz.
fn power_at(x: &[f64], rate: f64, f: f64) -> f64 {
    let w = 2.0 * PI * f / rate;
    let (mut re, mut im) = (0.0, 0.0);
    for (n, s) in x.iter().enumerate() {
        let (sn, cs) = (w * n as f64).sin_cos();
        re += s * cs;
        im -= s * sn;
    }
    re * re + im * im
}

/// How much of a sound at `level` dB is heard at `f` Hz, as a proportion: loudness grows with the 0.3
/// power of the intensity, and the ear hears low and very high pitches less (half the A-weighting,
/// between a quiet and a loud room).
fn heard(f: f64, level: f64) -> f64 {
    let g = f * f;
    let a = 12194f64.powi(2) * g * g / ((g + 20.6f64.powi(2)) * ((g + 107.7f64.powi(2)) * (g + 737.9f64.powi(2))).sqrt() * (g + 12194f64.powi(2)));
    10f64.powf(0.03 * (level + 0.5 * (20.0 * a.log10() + 2.0)))
}

/// `heard` for a curve in dB at `pitches`, each level smoothed by a third of an octave; 1 on average.
fn hearing(pitches: &[f64], curve: &[f64]) -> Vec<f64> {
    let edge = 2f64.powf(THIRD / 2.0);
    let power: Vec<f64> = curve.iter().map(|d| 10f64.powf(d / 10.0)).collect();
    let mut out: Vec<f64> = pitches
        .iter()
        .map(|f| {
            let (a, b) = (pitches.partition_point(|g| *g < f / edge), pitches.partition_point(|g| *g <= f * edge));
            heard(*f, 10.0 * (power[a..b].iter().sum::<f64>() / (b - a) as f64).max(1e-30).log10())
        })
        .collect();
    let mean = out.iter().sum::<f64>() / out.len() as f64;
    out.iter_mut().for_each(|v| *v /= mean);
    out
}

/// Mean difference in dB, 60 Hz-10 kHz, between what `sent` plays and the recording, once their
/// overall levels are matched. By `ear`, each pitch counts for as much as is heard of it.
pub(super) fn apart(sent: &[f32], x: &[f64], rate: f64, ear: bool) -> f64 {
    let pitches: Vec<f64> = (0..CHECKED).map(|i| 60.0 * (10000.0f64 / 60.0).powf(i as f64 / (CHECKED - 1) as f64)).collect();
    let played = played_db(sent, &pitches);
    let real: Vec<f64> = pitches.iter().map(|&f| 0.5 * DB * power_at(x, rate, f).max(1e-30).ln()).collect();
    let weight = if ear { hearing(&pitches, &real) } else { vec![1.0; CHECKED] };
    let off = played.iter().zip(&real).zip(&weight).map(|((a, b), w)| w * (b - a)).sum::<f64>() / CHECKED as f64;
    played.iter().zip(&real).zip(&weight).map(|((a, b), w)| w * (a + off - b).abs()).sum::<f64>() / CHECKED as f64
}

/// What the unit plays with `sent` at each pitch (Hz), in dB.
fn played_db(sent: &[f32], pitches: &[f64]) -> Vec<f64> {
    let v: Vec<f64> = sent.iter().map(|x| *x as f64).collect();
    let filters: Vec<Biquad> = (0..7).map(|i| Biquad { b: [v[i * 5], v[i * 5 + 1], v[i * 5 + 2]], a: [v[i * 5 + 3], v[i * 5 + 4]] }).collect();
    let rings: Vec<(Biquad, f64)> = (0..4)
        .map(|i| {
            let c = &v[35 + i * 5..40 + i * 5];
            let (b, a) = Ring { scale: c[0], drive: c[1], hold: c[2], leak: c[3], ..Ring::default() }.as_filter();
            (Biquad { b, a }, c[4])
        })
        .collect();
    let heard = (v.len() - 55) / 2;
    let (levels, places) = (&v[55..55 + heard], &v[55 + heard..]);
    pitches
        .iter()
        .map(|f| {
            let w = 2.0 * PI * f / RATE;
            let mut dry = Complex { re: 0.0, im: 0.0 };
            for (l, t) in levels.iter().zip(places) {
                let (sn, cs) = (w * (t * 16384.0).round()).sin_cos();
                dry.re += l * cs;
                dry.im -= l * sn;
            }
            for (r, l) in &rings {
                let h = resp(r, w);
                dry.re += l * h.re;
                dry.im += l * h.im;
            }
            let out = filters.iter().fold(dry, |acc, b| cmul(acc, resp(b, w)));
            0.5 * DB * (out.re * out.re + out.im * out.im).max(1e-30).ln()
        })
        .collect()
}

/// The level in dB at 200-300 Hz of `s` as it would be sent (without the free offset).
fn low_level(p: &Problem, s: &State) -> f64 {
    let e = s.places.len();
    let mut plain = State { places: s.places.clone(), x: s.x.clone() };
    plain.x[e + 4] = 0.0;
    let (db, _) = p.model(&plain);
    let low: Vec<f64> = p.turns.iter().zip(&db).filter(|(w, _)| (200.0..=300.0).contains(&(**w * RATE / (2.0 * PI)))).map(|(_, d)| *d).collect();
    low.iter().sum::<f64>() / low.len().max(1) as f64
}

/// Starts from `sent` (the experimental way's 119 numbers) and the recording `x` at `rate`, and
/// returns new 119 numbers.
///
/// The 20 ms way also gives the recording as `goal` (minimum phase, at `RATE`). Only the filters and
/// resonances' pitches of `sent` are kept then: the echoes are chosen again among all samples, a few
/// times, and the closest result is sent. `sent` itself counts too when enough of its echoes are late.
pub(super) fn tune(job: &Job, sent: &[f32], x: &[f64], rate: f64, goal: Option<&[f64]>) -> Result<Vec<f32>, Refused> {
    if sent.len() < 57 || (sent.len() - 55) % 2 != 0 {
        return Err(Refused::Unsupported);
    }
    let v: Vec<f64> = sent.iter().map(|x| *x as f64).collect();
    let biquads: Vec<Biquad> = (0..7).map(|i| Biquad { b: [v[i * 5], v[i * 5 + 1], v[i * 5 + 2]], a: [v[i * 5 + 3], v[i * 5 + 4]] }).collect();
    let ring_filters: Vec<Biquad> = (0..4)
        .map(|i| {
            let c = &v[35 + i * 5..40 + i * 5];
            let (b, a) = Ring { scale: c[0], drive: c[1], hold: c[2], leak: c[3], ..Ring::default() }.as_filter();
            Biquad { b, a }
        })
        .collect();
    let ring_levels: Vec<f64> = (0..4).map(|i| v[39 + i * 5]).collect();
    // Echoes the experimental way left silent aren't sent, so there are as many as it found.
    let heard = (v.len() - 55) / 2;
    let places: Vec<usize> = v[55 + heard..].iter().map(|t| (t * 16384.0).round().max(0.0) as usize).collect();
    let levels: Vec<f64> = v[55..55 + heard].to_vec();

    let freqs: Vec<f64> = (0..POINTS).map(|i| LOW * (HIGH / LOW).powf(i as f64 / (POINTS - 1) as f64)).collect();
    let turns: Vec<f64> = freqs.iter().map(|f| 2.0 * PI * f / RATE).collect();
    // Each point is the recording's power around it (SPREAD of an octave), so that the fit
    // doesn't follow the finest ripples of a long recording between the points.
    let target: Vec<f64> = freqs
        .iter()
        .map(|f| {
            let around = |k: usize| f * 2f64.powf(SPREAD * (k as f64 / (AROUND - 1) as f64 - 0.5));
            let power: f64 = (0..AROUND).map(|k| power_at(x, rate, around(k))).sum();
            0.5 * DB * (power / AROUND as f64).max(1e-30).ln()
        })
        .collect();
    let mut weight: Vec<f64> = freqs.iter().map(|&f| if (60.0..=10000.0).contains(&f) { 1.0 } else { 0.3 }).collect();
    let ear = goal.is_some();
    if ear {
        weight.iter_mut().zip(hearing(&freqs, &target)).for_each(|(w, h)| *w *= h);
    }
    let edge = 2f64.powf(THIRD / 2.0); // a third of an octave around each pitch
    let window: Vec<(usize, usize)> = freqs
        .iter()
        .map(|f| (freqs.partition_point(|g| *g < f / edge), freqs.partition_point(|g| *g <= f * edge) - 1))
        .collect();
    let p = Problem {
        filter: turns.iter().map(|&w| biquads.iter().fold(Complex { re: 1.0, im: 0.0 }, |acc, b| cmul(acc, resp(b, w)))).collect(),
        rings: ring_filters.iter().map(|b| turns.iter().map(|&w| resp(b, w)).collect()).collect(),
        turns,
        target,
        weight,
        window,
        smooth_weight: 1.0,
        wave: Vec::new(),
    };
    let span = job.way.span();
    let p = Problem { wave: (0..span).map(|n| p.turns.iter().map(|w| (w * n as f64).sin_cos()).collect()).collect(), ..p };
    let stop = || if job.cancelled.load(Relaxed) { Err(Refused::Cancelled) } else { Ok(()) };

    let first = State { places, x: levels.into_iter().chain(ring_levels).chain([0.0]).collect() };
    let level = low_level(&p, &first);
    // Never further from the recording than where it started, measured another way than the
    // search's own (as the closer search keeps the original's result when it finds nothing better).
    let mut best = (apart(sent, x, rate, ear), sent.to_vec());
    let mut starts = Vec::new();
    if let Some(goal) = goal {
        // `sent` counts only when enough of its own echoes are late.
        let enough = first.places.iter().filter(|k| **k >= ECHO_SPAN).count() >= job.way.late();
        if !enough {
            best = (f64::INFINITY, Vec::new());
        }
        let sound = p.hear(goal);
        for quiet in QUIETS {
            stop()?;
            starts.extend(p.choose(&sound, quiet, first.places.len(), job.way.late()));
        }
        if enough {
            starts.push(first);
        }
    } else {
        starts.push(first);
    }
    for s in starts {
        let out = refine(job, &p, s, sent, level)?;
        let off = apart(&out, x, rate, ear);
        if off < best.0 {
            best = (off, out);
        }
    }
    if best.1.is_empty() { Err(Refused::Unsupported) } else { Ok(best.1) }
}

/// Tunes the levels and moves the echoes from where `s` has them, and returns the 119 numbers,
/// with the filters of `sent` and `level` dB at 200-300 Hz.
fn refine(job: &Job, p: &Problem, mut s: State, sent: &[f32], level: f64) -> Result<Vec<f32>, Refused> {
    let span = job.way.span();
    let stop = || if job.cancelled.load(Relaxed) { Err(Refused::Cancelled) } else { Ok(()) };
    // The recording's own level is not the unit's: start from the offset that matches best.
    {
        let (db, _) = p.model(&s);
        let (mut a, mut c) = (0.0, 0.0);
        for ((m, t), w) in db.iter().zip(&p.target).zip(&p.weight) {
            a += w * (t - m);
            c += w;
        }
        let e = s.places.len();
        s.x[e + 4] = a / c;
    }
    let mut err = p.solve_levels(&mut s, 40);

    // Echo places: try the samples nearby.
    for _ in 0..3 {
        let mut moved = false;
        for k in 0..s.places.len() {
            stop()?;
            let now = s.places[k] as i64;
            // An echo that has to be late stays late.
            let from = if job.way.late() > 0 && s.places[k] >= ECHO_SPAN { ECHO_SPAN as i64 } else { 0 };
            let places: Vec<usize> = (-6..=6)
                .map(|step| now + step)
                .filter(|&place| place >= from && place < span as i64 && !s.places.contains(&(place as usize)))
                .map(|place| place as usize)
                .collect();
            // Every place is tried at once, on its own processor; the first best one wins, as it
            // would one after another.
            let tried: Vec<(f64, State)> = std::thread::scope(|scope| {
                let runs: Vec<_> = places
                    .iter()
                    .map(|&place| {
                        let mut t = State { places: s.places.clone(), x: s.x.clone() };
                        t.places[k] = place;
                        scope.spawn(move || (p.solve_levels(&mut t, 4), t))
                    })
                    .collect();
                runs.into_iter().map(|r| r.join().expect("a try stopped")).collect()
            });
            let mut best: Option<(f64, State)> = None;
            for (e, t) in tried {
                if e < best.as_ref().map_or(err, |b| b.0) {
                    best = Some((e, t));
                }
            }
            if let Some((e, t)) = best {
                if e < err * 0.9999 {
                    (s, err, moved) = (t, e, true);
                }
            }
        }
        // The 20 ms way also tries each echo, the weakest first, anywhere else.
        if job.way.late() > 0 {
            let mut order: Vec<usize> = (0..s.places.len()).collect();
            order.sort_by(|a, b| s.x[*a].abs().total_cmp(&s.x[*b].abs()));
            for k in order {
                stop()?;
                let tries = p.elsewhere(&s, k, job.way.late());
                let tried: Vec<(f64, State)> = std::thread::scope(|scope| {
                    let runs: Vec<_> = tries.into_iter().map(|mut t| scope.spawn(move || (p.solve_levels(&mut t, 5), t))).collect();
                    runs.into_iter().map(|r| r.join().expect("a try stopped")).collect()
                });
                if let Some((e, t)) = tried.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)) {
                    if e < err * 0.9999 {
                        (s, err, moved) = (t, e, true);
                    }
                }
            }
        }
        err = p.solve_levels(&mut s, 30);
        if !moved {
            break;
        }
    }

    // Back to the experimental way's level, then to the unit's layout.
    let e = s.places.len();
    let scale = 10f64.powf((level - low_level(p, &s)) / 20.0);
    s.x[..e + 4].iter_mut().for_each(|v| *v *= scale);
    clamp(&mut s);
    let mut out: Vec<f32> = sent[..55].to_vec();
    for j in 0..4 {
        out[39 + j * 5] = s.x[e + j] as f32;
    }
    let mut echoes: Vec<(usize, f64)> = s.places.iter().copied().zip(s.x[..e].iter().copied()).collect();
    echoes.sort_by_key(|(p, _)| *p);
    out.extend(echoes.iter().map(|(_, l)| *l as f32));
    out.extend(echoes.iter().map(|(p, _)| (*p as f64 / 16384.0) as f32));
    Ok(out)
}
