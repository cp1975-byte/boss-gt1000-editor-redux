//! Output compare: a separate program that draws what each AIRD OUTPUT SELECT of the GT-1000 does to
//! the sound, as curves over one another. Everything is worked out from the firmware file the person
//! has (gt1000_sys_v402.zip from the BOSS site); none of it is kept in this program. Only version 4.02
//! is known. docs/output-modes.md says what the curves mean, MECHANICS.md where the records are.
//!
//!     cargo run --release --features compare --bin output-compare [-- <gt1000_sys_v402.zip>]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[allow(dead_code)]
mod factory;
#[allow(dead_code)]
mod gui;

use eframe::egui::{self, Color32};
use gui::*;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

/// AIRD OUTPUT SELECT as the unit lists it, and the group of records each one uses.
const OUTPUTS: [(&str, usize); 43] = [
    ("LINE/PHONES", 33),
    ("RECORDING", 34),
    ("JC-120 RETURN", 1),
    ("JC-120 INPUT", 0),
    ("Blues Cube Tour410 RETURN", 7),
    ("Blues Cube Tour410 INPUT", 6),
    ("Blues Cube Artist212 RETURN", 9),
    ("Blues Cube Artist212 INPUT", 8),
    ("WAZA Amp 412 RETURN", 5),
    ("WAZA Amp 412 INPUT", 4),
    ("WAZA Amp 212 RETURN", 3),
    ("WAZA Amp 212 INPUT", 2),
    ("KATANA-100/212 RETURN", 15),
    ("KATANA-100/212 INPUT", 14),
    ("KATANA-100 RETURN", 13),
    ("KATANA-100 INPUT", 12),
    ("TUBE COMBO 212 RETURN", 19),
    ("TUBE COMBO 212 INPUT", 18),
    ("TUBE COMBO 112 RETURN", 17),
    ("TUBE COMBO 112 INPUT", 16),
    ("TUBE STACK 412 RETURN", 11),
    ("TUBE STACK 412 INPUT", 10),
    ("USER 1", 35),
    ("USER 2", 36),
    ("KATANA-50 INPUT", 20),
    ("NEXTONE-Artist RETURN", 21),
    ("NEXTONE-Stage RETURN", 22),
    ("MUSTANG 212 RETURN", 23),
    ("Hot Rod Deluxe RETURN", 17),
    ("Twin Reverb INPUT", 18),
    ("AC30 INPUT", 24),
    ("JCM2000 412 RETURN", 11),
    ("JVM410H 412 RETURN", 25),
    ("Rectifier 412 RETURN", 26),
    ("TriAmp 412 RETURN", 27),
    ("BASS AMP WITH TWEETER", 28),
    ("BASS AMP NO TWEETER", 29),
    ("KATANA-100/212 MkII POWER AMP IN", 32),
    ("KATANA-100 MkII POWER AMP IN", 31),
    ("KATANA-50 MkII POWER AMP IN", 30),
    ("KATANA-100/212 GEN 3 POWER AMP IN", 32),
    ("KATANA-100 GEN 3 POWER AMP IN", 31),
    ("KATANA-50 GEN 3 POWER AMP IN", 30),
];
/// AIRD PREAMP TYPE as the unit lists it, and the number of its ORIGINAL cabinet.
const AMPS: [(&str, usize); 32] = [
    ("TRANSPARENT", 4),
    ("NATURAL", 6),
    ("BOUTIQUE", 2),
    ("SUPREME", 10),
    ("MAXIMUM", 10),
    ("JUGGERNAUT", 10),
    ("X-CRUNCH", 2),
    ("X-HI GAIN", 10),
    ("X-MODDED", 10),
    ("JC-120", 5),
    ("TWIN COMBO", 9),
    ("DELUXE COMBO", 3),
    ("TWEED COMBO", 1),
    ("DIAMOND AMP", 0),
    ("BRIT STACK", 7),
    ("RECTI STACK", 8),
    ("MATCH COMBO", 2),
    ("BG COMBO", 11),
    ("ORNG STACK", 12),
    ("BGNR UB METAL", 13),
    ("NATURAL BASS", 17),
    ("X-DRIVE BASS", 18),
    ("CONCERT", 19),
    ("X-ULTRA", 14),
    ("X-OPTIMA", 15),
    ("X-TITAN", 16),
    ("STUDIO BASS", 20),
    ("SILVER TUBE", 21),
    ("CLASSIC BLUE", 22),
    ("SOLID STACK", 23),
    ("FAT TUBE", 24),
    ("DARK DRV", 25),
];
/// The ORIGINAL cabinets of the guitar amp types, for the mean.
const GUITAR: [usize; 15] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 19];
const FLAT: usize = 1;
const GROUPS: usize = 33;
const CABINETS: usize = 26;
const RATE: f64 = 96000.0;

/// Where version 4.02 keeps what is needed: in C1A, the cabinet records (119 numbers each) and two
/// filters for each cabinet and mic distance; in C1B, three filters for each cabinet and group, and the
/// list of the outputs' names, which also tells that it is this version.
const RECORDS: usize = 0x167DBC;
const DISTANCES: usize = 0x1D8ED0;
const EXTRAS: usize = 0x1D004;
const NAMES: usize = 0x68A50;

const COLORS: [Color32; 8] = [
    Color32::from_rgb(77, 178, 255),
    Color32::from_rgb(255, 159, 67),
    Color32::from_rgb(120, 220, 110),
    Color32::from_rgb(240, 130, 190),
    Color32::from_rgb(240, 210, 80),
    Color32::from_rgb(170, 140, 255),
    Color32::from_rgb(90, 220, 200),
    Color32::from_rgb(255, 110, 100),
];
const BANDS: [(f32, f32, &str); 5] =
    [(60.0, 120.0, "60-120 Hz"), (120.0, 500.0, "120-500 Hz"), (500.0, 2000.0, "500 Hz-2 kHz"), (2000.0, 4000.0, "2-4 kHz"), (4000.0, 8000.0, "4-8 kHz")];

/// Why an output has no curve.
fn missing(i: usize) -> Option<&'static str> {
    match OUTPUTS[i].0 {
        "LINE/PHONES" => Some("It isn't a correction: it plays the amp's ORIGINAL cabinet with a microphone."),
        "USER 1" | "USER 2" => Some("Its data is in the unit, not in the firmware file."),
        "BASS AMP NO TWEETER" => Some("One of its filters isn't understood well enough to draw it."),
        _ => None,
    }
}

type Complex = (f64, f64);

fn times(a: Complex, b: Complex) -> Complex {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

/// b0, b1, b2, a1, a2 at `w` radians per sample.
fn filter(c: &[f64], w: f64) -> Complex {
    let ((s1, c1), (s2, c2)) = (w.sin_cos(), (2.0 * w).sin_cos());
    let top = (c[0] + c[1] * c1 + c[2] * c2, -c[1] * s1 - c[2] * s2);
    let bottom = (1.0 - c[3] * c1 - c[4] * c2, c[3] * s1 + c[4] * s2);
    let size = bottom.0 * bottom.0 + bottom.1 * bottom.1;
    times(top, (bottom.0 / size, -bottom.1 / size))
}

fn db(c: Complex) -> f64 {
    10.0 * (c.0 * c.0 + c.1 * c.1).max(1e-18).log10()
}

/// What a cabinet record plays at `w`: seven filters after 32 echoes and four resonances.
fn record(v: &[f64], w: f64) -> Complex {
    let mut dry = (0.0, 0.0);
    for (level, place) in v[55..87].iter().zip(&v[87..119]) {
        let (s, c) = (w * (place * 16384.0).round()).sin_cos();
        dry = (dry.0 + level * c, dry.1 - level * s);
    }
    for r in v[35..55].chunks(5) {
        let push = r[0] * r[1];
        let h = filter(&[push, -push, 0.0, (r[2] - r[3]) * r[1] + 2.0, -(r[2] * r[1] + 1.0)], w);
        dry = (dry.0 + r[4] * h.0, dry.1 + r[4] * h.1);
    }
    v[..35].chunks(5).fold(dry, |acc, c| times(acc, filter(c, w)))
}

/// Every output's curve for every ORIGINAL cabinet: `curves[group][cabinet]`, in dB.
struct Modes {
    source: String,
    curves: Vec<Vec<Vec<f32>>>,
}

fn read(path: &Path, freqs: &[f32]) -> Result<Modes, String> {
    let tar = factory::unpack(path)?;
    let part = |name: &str| factory::tar_member(&tar, name).ok_or(format!("no {name} part in the firmware"));
    let (c1a, c1b) = (part("C1A")?, part("C1B")?);
    let names: Vec<&str> = OUTPUTS.iter().map(|o| o.0).collect();
    if c1b.get(NAMES..).is_none_or(|b| !b.starts_with(names.join("\x01").as_bytes())) {
        return Err("only version 4.02 is known (gt1000_sys_v402.zip)".into());
    }
    let numbers = |data: &[u8], at: usize, count: usize| -> Result<Vec<f64>, String> {
        let bytes = data.get(at..at + count * 4).ok_or("the firmware is cut short")?;
        Ok(bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64).collect())
    };
    let records = numbers(c1a, RECORDS, GROUPS * CABINETS * 119)?;
    let distances = numbers(c1a, DISTANCES, CABINETS * 30)?;
    let extras = numbers(c1b, EXTRAS, CABINETS * GROUPS * 15)?;
    // Smoothed over a third of an octave: worked out at more pitches than are drawn.
    const FINE: usize = 5;
    let edge = 2f32.powf(1.0 / 6.0);
    let fine: Vec<f32> = (0..freqs.len() * FINE).map(|i| 15.0 * (26000.0f32 / 15.0).powf(i as f32 / (freqs.len() * FINE - 1) as f32)).collect();
    let around: Vec<(usize, usize)> = freqs.iter().map(|f| (fine.partition_point(|g| *g < f / edge), fine.partition_point(|g| *g <= f * edge))).collect();
    let curve = |group: usize, cabinet: usize| -> Vec<f32> {
        // Two groups (WAZA Amp 412) use cabinet 2 in place of four others.
        let used = if matches!(group, 4 | 5) && matches!(cabinet, 0 | 1 | 7 | 10) { 2 } else { cabinet };
        let at = (group * CABINETS + used) * 119;
        let own = &extras[(cabinet * GROUPS + group) * 15..][..15];
        let near = &distances[used * 30..][..10];
        let all: Vec<f64> = fine
            .iter()
            .map(|f| {
                let w = 2.0 * std::f64::consts::PI * *f as f64 / RATE;
                let rest = own.chunks(5).chain(near.chunks(5)).fold((1.0, 0.0), |acc, c| times(acc, filter(c, w)));
                db(times(record(&records[at..at + 119], w), rest))
            })
            .collect();
        around.iter().map(|&(a, b)| (all[a..b].iter().sum::<f64>() / (b - a) as f64) as f32).collect()
    };
    let curves = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..GROUPS).map(|g| scope.spawn({ let curve = &curve; move || (0..CABINETS).map(|c| curve(g, c)).collect::<Vec<_>>() })).collect();
        runs.into_iter().map(|r| r.join().expect("a curve failed")).collect()
    });
    let source = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    Ok(Modes { source, curves })
}

impl Modes {
    /// Output `i` for amp type `amp` (nothing: the mean over the guitar cabinets), 0 dB on average from
    /// 250 Hz to 2 kHz. RECORDING stands for SP TYPE OFF, which changes nothing.
    fn curve(&self, i: usize, amp: Option<usize>, freqs: &[f32]) -> Vec<f32> {
        if i == FLAT {
            return vec![0.0; freqs.len()];
        }
        let cabinets = amp.map_or(GUITAR.to_vec(), |a| vec![AMPS[a].1]);
        let mut sum = vec![0.0; freqs.len()];
        for c in &cabinets {
            let one = &self.curves[OUTPUTS[i].1][*c];
            let level = mean_between(one, freqs, 250.0, 2000.0);
            sum.iter_mut().zip(one).for_each(|(s, v)| *s += (v - level) / cabinets.len() as f32);
        }
        sum
    }
}

struct App {
    freqs: Vec<f32>,
    fw_path: String,
    modes: Option<Result<Modes, String>>,
    rx: Option<Receiver<Result<Modes, String>>>,
    /// The outputs shown, each with its colour.
    shown: Vec<(usize, usize)>,
    amp: Option<usize>,
    against: usize,
    shot: Shot,
}

impl App {
    fn new(firmware: Option<PathBuf>, shot: Option<PathBuf>) -> Self {
        let at = |name: &str| OUTPUTS.iter().position(|o| o.0 == name).unwrap_or(FLAT);
        let mut app = App {
            freqs: pitches(),
            fw_path: firmware.or_else(factory::find_firmware).map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
            modes: None,
            rx: None,
            shown: ["JC-120 RETURN", "KATANA-100/212 RETURN", "TUBE STACK 412 RETURN", "TUBE STACK 412 INPUT"].iter().enumerate().map(|(c, n)| (at(n), c)).collect(),
            amp: None,
            against: FLAT,
            shot: Shot::new(shot),
        };
        app.read();
        app
    }

    fn read(&mut self) {
        let path = PathBuf::from(self.fw_path.trim());
        if path.as_os_str().is_empty() {
            return;
        }
        let (tx, rx) = channel();
        let freqs = self.freqs.clone();
        std::thread::spawn(move || {
            let _ = tx.send(read(&path, &freqs));
        });
        self.rx = Some(rx);
    }

    fn top(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Firmware:").color(Color32::WHITE));
            ui.add(egui::TextEdit::singleline(&mut self.fw_path).hint_text("gt1000_sys_v402.zip from the BOSS site").desired_width(420.0));
            if ui.button("Open…").clicked() {
                if let Some(p) = pick_file("Choose the GT-1000 firmware", &["zip", "bin"]) {
                    self.fw_path = p.to_string_lossy().to_string();
                    self.read();
                }
            }
            if ui.add_enabled(self.rx.is_none(), egui::Button::new("Read")).clicked() {
                self.read();
            }
        });
        ui.horizontal(|ui| {
            ui.label("Amp type in the patch:");
            let name = |a: Option<usize>| a.map_or("Mean of the guitar amps", |a| AMPS[a].0);
            egui::ComboBox::from_id_salt("amp").width(210.0).selected_text(name(self.amp)).show_ui(ui, |ui| {
                for a in std::iter::once(None).chain((0..AMPS.len()).map(Some)) {
                    ui.selectable_value(&mut self.amp, a, name(a));
                }
            });
            ui.add_space(12.0);
            ui.label("Compared with:");
            let name = |i: usize| if i == FLAT { "RECORDING, SP TYPE OFF (flat)" } else { OUTPUTS[i].0 };
            egui::ComboBox::from_id_salt("against").width(270.0).selected_text(name(self.against)).show_ui(ui, |ui| {
                for i in std::iter::once(FLAT).chain((0..OUTPUTS.len()).filter(|i| *i != FLAT && missing(*i).is_none())) {
                    ui.selectable_value(&mut self.against, i, name(i));
                }
            });
        });
    }

    /// The list of outputs to show or hide.
    fn list(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(format!("Outputs ({} of {} at most)", self.shown.len(), COLORS.len())).color(Color32::WHITE));
            if ui.small_button("Clear").clicked() {
                self.shown.clear();
            }
        });
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for (i, (name, _)) in OUTPUTS.iter().enumerate() {
                if i == FLAT {
                    continue;
                }
                let at = self.shown.iter().position(|s| s.0 == i);
                let mut on = at.is_some();
                let text = egui::RichText::new(*name).color(at.map_or(Color32::LIGHT_GRAY, |k| COLORS[self.shown[k].1]));
                let free = (0..COLORS.len()).find(|c| self.shown.iter().all(|s| s.1 != *c));
                let why = missing(i);
                let row = ui.add_enabled(why.is_none() && (on || free.is_some()), egui::Checkbox::new(&mut on, text));
                let row = row.on_disabled_hover_text(why.unwrap_or("Hide another one first."));
                if row.changed() {
                    match (at, free) {
                        (Some(k), _) => drop(self.shown.remove(k)),
                        (None, Some(c)) => self.shown.push((i, c)),
                        _ => {}
                    }
                }
            }
        });
    }

    fn curves(&self, ui: &mut egui::Ui) {
        let modes = match (&self.modes, &self.rx) {
            (_, Some(_)) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("reading the output modes from the firmware…");
                });
                return;
            }
            (Some(Ok(m)), _) => m,
            (Some(Err(e)), _) => {
                ui.label(egui::RichText::new(format!("Couldn't: {e}")).color(WARN));
                return;
            }
            (None, _) => {
                ui.label(egui::RichText::new("Press Open and choose the GT-1000 firmware, gt1000_sys_v402.zip from the BOSS site.\nThe curves are worked out from it each time.").size(16.0).color(Color32::LIGHT_GRAY));
                return;
            }
        };
        let base = modes.curve(self.against, self.amp, &self.freqs);
        let drawn: Vec<(usize, Color32, Vec<f32>)> = self
            .shown
            .iter()
            .map(|&(i, c)| (i, COLORS[c], modes.curve(i, self.amp, &self.freqs).iter().zip(&base).map(|(a, b)| a - b).collect()))
            .collect();
        let lines: Vec<_> = drawn.iter().map(|(i, c, v)| (v.clone(), *c, 2.0, OUTPUTS[*i].0.to_string())).collect();
        let below = 88.0 + 21.0 * drawn.len() as f32;
        plot(ui, &self.freqs, (ui.available_height() - below).max(220.0), -30.0, 18.0, 6.0, &lines);
        ui.add_space(6.0);
        egui::Frame::new().fill(PANEL).inner_margin(8.0).corner_radius(6).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::Grid::new("bands").num_columns(1 + BANDS.len()).spacing([22.0, 3.0]).show(ui, |ui| {
                ui.label(egui::RichText::new("Mean difference (dB)").strong().color(Color32::WHITE));
                for (_, _, name) in BANDS {
                    ui.label(egui::RichText::new(name).strong().color(Color32::WHITE));
                }
                ui.end_row();
                for (i, c, v) in &drawn {
                    ui.label(egui::RichText::new(OUTPUTS[*i].0).color(*c));
                    for (low, high, _) in BANDS {
                        ui.label(format!("{:+.1}", mean_between(v, &self.freqs, low, high)));
                    }
                    ui.end_row();
                }
            });
            ui.small(egui::RichText::new(format!("Worked out from {}, not measured on a unit. Only the shape is compared: each curve is 0 dB on average from 250 Hz to 2 kHz, smoothed over a third of an octave.", modes.source)).color(Color32::GRAY));
        });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(r) = self.rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.modes = Some(r);
            self.rx = None;
        }
        if self.rx.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if let Some(p) = ctx.input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone())) {
            self.fw_path = p.to_string_lossy().to_string();
            self.read();
        }
        egui::TopBottomPanel::top("top").frame(egui::Frame::new().fill(PANEL).inner_margin(8.0)).show(ctx, |ui| {
            ui.heading(egui::RichText::new("GT-1000 output compare").color(Color32::WHITE));
            ui.add_space(4.0);
            self.top(ui);
        });
        egui::SidePanel::left("outputs").exact_width(290.0).resizable(false).frame(egui::Frame::new().fill(BG).inner_margin(12.0)).show(ctx, |ui| self.list(ui));
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(12.0)).show(ctx, |ui| self.curves(ui));
        let busy = self.rx.is_some();
        self.shot.update(ctx, busy);
    }
}

const USAGE: &str = "Usage: output-compare [<gt1000_sys_v402.zip>] [--screenshot <image.png>] [--report <gt1000_sys_v402.zip>]";

/// For the command line: the table for every output, without a window.
fn report(path: &Path) -> Result<(), String> {
    let freqs = pitches();
    let modes = read(path, &freqs)?;
    println!("Output | {}", BANDS.map(|b| b.2).join(" | "));
    for i in (0..OUTPUTS.len()).filter(|i| missing(*i).is_none()) {
        let v = modes.curve(i, None, &freqs);
        println!("{} | {}", OUTPUTS[i].0, BANDS.map(|(low, high, _)| format!("{:+.1}", mean_between(&v, &freqs, low, high))).join(" | "));
    }
    Ok(())
}

fn main() -> eframe::Result<()> {
    let mut args = std::env::args().skip(1);
    let (mut firmware, mut shot) = (None, None);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--screenshot" => shot = args.next().map(PathBuf::from),
            "--report" => {
                if let Err(e) = report(Path::new(&args.next().unwrap_or_default())) {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
                return Ok(());
            }
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => firmware = Some(PathBuf::from(a)),
        }
    }
    gui::run("GT-1000 output compare", "output-compare", shot.is_some(), move || Box::new(App::new(firmware, shot)))
}
