//! IR compare: a separate program that shows, for one .wav, how close each of the four
//! conversions comes to the IR, and how loud the result is next to the GT-1000's own cabinets.
//! It uses the editor's own conversion (src/ir.rs) and draws what the unit would play with the
//! 119 numbers each way sends. Build and run:
//!
//!     cargo run --release --features compare --bin ir-compare [-- <ir.wav>]
//!
//! The ready-made files call it boss-gt1000-ir-compare.
#![allow(dead_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[path = "../src/ir.rs"]
mod ir;
mod factory;
mod wav;

/// What src/ir.rs asks of the editor's files module, nothing more.
mod files {
    pub fn replace(path: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p)?;
        }
        let mut name = path.file_name().unwrap_or_default().to_os_string();
        name.push(".part");
        let temp = path.with_file_name(name);
        std::fs::write(&temp, data)?;
        std::fs::rename(&temp, path)
    }
}

use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Shape, Stroke, Vec2};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

const BG: Color32 = Color32::from_rgb(22, 24, 28);
const PANEL: Color32 = Color32::from_rgb(32, 35, 41);
const RAW: Color32 = Color32::from_rgb(70, 200, 230);
const WARN: Color32 = Color32::from_rgb(230, 90, 120);
const F_MIN: f32 = 20.0;
const F_MAX: f32 = 20000.0;
const POINTS: usize = 256;

const WAYS: [(&str, ir::Way, &str); 4] = [
    ("Like the original", ir::Way::Original, "the same as the Windows program"),
    ("Closer", ir::Way::Closer, "a longer search with all filters, then every echo on its best sample and the levels tuned"),
    ("Closer 0.4", ir::Way::EarlyCloser, "the Closer of 0.4.0 and before: searches longer, same filters as the original"),
    ("Keep the silence", ir::Way::KeepSilence, "like Closer before its last step, keeping a RAW IR's silence"),
];
const COLORS: [Color32; 4] = [
    Color32::from_rgb(120, 220, 110),
    Color32::from_rgb(240, 200, 80),
    Color32::from_rgb(220, 110, 240),
    Color32::from_rgb(255, 120, 90),
];
/// The quicker ways first.
const ORDER: [usize; 4] = [0, 2, 1, 3];

fn pitches() -> Vec<f32> {
    (0..POINTS).map(|i| F_MIN * (F_MAX / F_MIN).powf(i as f32 / (POINTS - 1) as f32)).collect()
}

enum State {
    Waiting,
    Done { curve: Vec<f32>, secs: f32 },
    Failed(String),
}

type WayMsg = (usize, Result<(Vec<f32>, f32), String>);

/// Converts the IR all four ways in the background. Results are remembered in the temp folder,
/// as the editor remembers them, so opening the same IR again is quick.
fn convert_all(path: PathBuf) -> Receiver<WayMsg> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let known = std::env::temp_dir().join("boss-gt1000-ir-compare-known");
        for i in ORDER {
            let t = std::time::Instant::now();
            let r = ir::numbers(&path, WAYS[i].1, Some(known.clone()));
            if tx.send((i, r.map(|v| (v, t.elapsed().as_secs_f32())))).is_err() {
                return;
            }
        }
    });
    rx
}

struct Factory {
    source: String,
    offset: usize,
    count: usize,
    /// loudness of each different cabinet, dB, sorted
    levels: Vec<f32>,
    /// at each pitch: lowest, 10 %, middle, 90 %, highest (dB)
    bands: [Vec<f32>; 5],
    low_middle: f32,
}

fn read_factory(path: PathBuf, freqs: Vec<f32>) -> Result<Factory, String> {
    let f = factory::load(&path)?;
    let curves: Vec<Vec<f32>> = f.unique.iter().map(|r| ir::response(r, &freqs)).collect();
    let mut levels: Vec<f32> = curves.iter().map(|c| factory::level(c, &freqs)).collect();
    levels.sort_by(|a, b| a.total_cmp(b));
    let mut lows: Vec<f32> = curves.iter().map(|c| factory::low_level(c, &freqs)).collect();
    lows.sort_by(|a, b| a.total_cmp(b));
    let n = curves.len();
    let pick = |v: &[f32], q: f32| v[((n - 1) as f32 * q).round() as usize];
    let mut bands: [Vec<f32>; 5] = Default::default();
    for k in 0..freqs.len() {
        let mut col: Vec<f32> = curves.iter().map(|c| c[k]).collect();
        col.sort_by(|a, b| a.total_cmp(b));
        for (b, q) in bands.iter_mut().zip([0.0, 0.1, 0.5, 0.9, 1.0]) {
            b.push(pick(&col, q));
        }
    }
    Ok(Factory { source: f.source, offset: f.offset, count: f.count, levels, bands, low_middle: pick(&lows, 0.5) })
}

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Match,
    Loudness,
}

struct App {
    tab: Tab,
    freqs: Vec<f32>,
    ir_path: String,
    folder_wavs: Vec<PathBuf>,
    loaded: Option<(String, Vec<f32>)>,
    ways: Vec<State>,
    way_rx: Option<Receiver<WayMsg>>,
    show: [bool; 4],
    msg: String,
    fw_path: String,
    factory: Option<Result<Factory, String>>,
    fw_rx: Option<Receiver<Result<Factory, String>>>,
    started: std::time::Instant,
    shot: Option<PathBuf>,
    frame: u32,
    shot_sent: bool,
}

impl App {
    fn new(ir: Option<PathBuf>, firmware: Option<PathBuf>, tab: Tab, shot: Option<PathBuf>) -> Self {
        let mut app = App {
            tab,
            freqs: pitches(),
            ir_path: String::new(),
            folder_wavs: Vec::new(),
            loaded: None,
            ways: (0..4).map(|_| State::Waiting).collect(),
            way_rx: None,
            show: [true, true, true, false],
            msg: String::new(),
            fw_path: firmware.or_else(factory::find_firmware).map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
            factory: None,
            fw_rx: None,
            started: std::time::Instant::now(),
            shot,
            frame: 0,
            shot_sent: false,
        };
        if let Some(p) = ir {
            app.load(&p);
        }
        app.read_firmware();
        app
    }

    /// Every .wav in the folder of the IR shown.
    fn scan_folder(&mut self) {
        let dir = Path::new(&self.ir_path).parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."));
        let mut wavs: Vec<PathBuf> = std::fs::read_dir(&dir)
            .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("wav"))).collect())
            .unwrap_or_default();
        wavs.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
        self.folder_wavs = wavs;
    }

    fn load(&mut self, path: &Path) {
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(e) => {
                self.msg = format!("Couldn't open {}: {e}", path.display());
                return;
            }
        };
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        match wav::parse(&name, &bytes) {
            Ok(w) => {
                self.msg = format!("{} ({} samples, {} Hz)", w.name, w.samples.len(), w.rate);
                self.loaded = Some((w.name.clone(), wav::response(&w, &self.freqs)));
                self.ir_path = path.to_string_lossy().to_string();
                self.ways = (0..4).map(|_| State::Waiting).collect();
                self.way_rx = Some(convert_all(path.to_path_buf()));
                self.scan_folder();
            }
            Err(e) => self.msg = format!("Couldn't read {name}: {e}"),
        }
    }

    fn read_firmware(&mut self) {
        let path = self.fw_path.trim().to_string();
        if path.is_empty() {
            return;
        }
        let (tx, rx) = channel();
        let freqs = self.freqs.clone();
        std::thread::spawn(move || {
            let _ = tx.send(read_factory(PathBuf::from(path), freqs));
        });
        self.fw_rx = Some(rx);
    }

    fn poll(&mut self) {
        if let Some(rx) = &self.way_rx {
            while let Ok((i, r)) = rx.try_recv() {
                self.ways[i] = match r {
                    Ok((sent, secs)) => State::Done { curve: ir::response(&sent, &self.freqs), secs },
                    Err(e) => State::Failed(e),
                };
            }
        }
        if let Some(rx) = &self.fw_rx {
            if let Ok(r) = rx.try_recv() {
                self.factory = Some(r);
                self.fw_rx = None;
            }
        }
    }

    fn busy(&self) -> bool {
        self.fw_rx.is_some() || (self.loaded.is_some() && self.ways.iter().any(|w| matches!(w, State::Waiting)))
    }

    /// The raw IR, shifted to average 0 dB over 200 Hz-5 kHz.
    fn raw(&self) -> Option<Vec<f32>> {
        let (_, raw) = self.loaded.as_ref()?;
        let off = mean_between(raw, &self.freqs, 200.0, 5000.0);
        Some(raw.iter().map(|v| v - off).collect())
    }

    /// A way's curve, shifted the same way as the raw IR's (only the shape is compared).
    fn shaped(&self, i: usize) -> Option<Vec<f32>> {
        let State::Done { curve, .. } = &self.ways[i] else { return None };
        let off = mean_between(curve, &self.freqs, 200.0, 5000.0);
        Some(curve.iter().map(|v| v - off).collect())
    }

    /// Mean and largest difference from the IR, 60 Hz-10 kHz, in dB.
    fn error(&self, i: usize) -> Option<(f32, f32)> {
        let (c, raw) = (self.shaped(i)?, self.raw()?);
        let d: Vec<f32> = c.iter().zip(&raw).zip(&self.freqs).filter(|(_, f)| (60.0..=10000.0).contains(*f)).map(|((a, b), _)| (a - b).abs()).collect();
        Some((d.iter().sum::<f32>() / d.len().max(1) as f32, d.iter().fold(0.0, |m: f32, v| m.max(*v))))
    }

    /// Loudness (80 Hz-8 kHz) and level at 200-300 Hz as the unit would play the way's result.
    fn loudness(&self, i: usize) -> Option<(f32, f32)> {
        let State::Done { curve, .. } = &self.ways[i] else { return None };
        Some((factory::level(curve, &self.freqs), factory::low_level(curve, &self.freqs)))
    }

    fn ir_bar(&mut self, ui: &mut egui::Ui) {
        let mut pick: Option<PathBuf> = None;
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("IR:").color(Color32::WHITE));
            let current = self.loaded.as_ref().map(|(n, _)| n.clone()).unwrap_or("(no IR yet)".into());
            egui::ComboBox::from_id_salt("wavs").width(300.0).selected_text(current.chars().take(40).collect::<String>()).show_ui(ui, |ui| {
                if self.folder_wavs.is_empty() {
                    ui.label("no other .wav in this folder");
                }
                for p in &self.folder_wavs {
                    let n = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    if ui.selectable_label(n == current, &n).clicked() {
                        pick = Some(p.clone());
                    }
                }
            });
            ui.add(egui::TextEdit::singleline(&mut self.ir_path).hint_text("path of a .wav").desired_width(420.0));
            if ui.button("Load").clicked() {
                pick = Some(PathBuf::from(self.ir_path.trim()));
            }
            if ui.button("Browse…").clicked() {
                pick = ask("IR (.wav)", &["wav", "WAV"], &self.ir_path).or(pick.take());
            }
        });
        if let Some(p) = pick {
            self.load(&p);
        }
        ui.horizontal(|ui| {
            ui.label("Show:");
            for (i, (name, _, _)) in WAYS.iter().enumerate() {
                ui.checkbox(&mut self.show[i], egui::RichText::new(*name).color(COLORS[i]));
            }
        });
        if !self.msg.is_empty() {
            ui.small(&self.msg);
        }
    }

    fn match_ui(&mut self, ui: &mut egui::Ui) {
        self.ir_bar(ui);
        let (Some((name, _)), Some(raw)) = (self.loaded.clone(), self.raw()) else {
            ui.add_space(40.0);
            ui.label(egui::RichText::new("Drop an IR (.wav) on this window, or press Browse.").size(16.0).color(Color32::LIGHT_GRAY));
            return;
        };
        let mut curves = vec![(raw.clone(), RAW, 2.0, format!("raw IR: {}", name.chars().take(30).collect::<String>()))];
        let mut diffs = Vec::new();
        for (i, (wname, _, _)) in WAYS.iter().enumerate() {
            if let (true, Some(c)) = (self.show[i], self.shaped(i)) {
                diffs.push((c.iter().zip(&raw).map(|(a, b)| a - b).collect(), COLORS[i], 1.5, String::new()));
                curves.push((c, COLORS[i], 2.0, format!("GT-1000 · {wname}")));
            }
        }
        ui.add_space(6.0);
        let main_h = (ui.available_height() - 330.0).max(220.0);
        plot(ui, &self.freqs, main_h, -36.0, 12.0, 6.0, &curves);
        ui.add_space(4.0);
        ui.label(egui::RichText::new("Difference from the raw IR (each conversion minus the IR)").color(Color32::WHITE));
        plot(ui, &self.freqs, 110.0, -12.0, 12.0, 6.0, &diffs);
        ui.add_space(6.0);
        egui::Frame::new().fill(PANEL).inner_margin(8.0).corner_radius(6).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::Grid::new("ways").num_columns(5).spacing([18.0, 3.0]).show(ui, |ui| {
                for h in ["Way", "What it does", "Mean difference", "Largest difference", "Time"] {
                    ui.label(egui::RichText::new(h).strong().color(Color32::WHITE));
                }
                ui.end_row();
                for (i, (wname, _, what)) in WAYS.iter().enumerate() {
                    ui.label(egui::RichText::new(*wname).color(COLORS[i]));
                    ui.label(*what);
                    match (&self.ways[i], self.error(i)) {
                        (State::Done { secs, .. }, Some((m, x))) => {
                            ui.label(format!("{m:.2} dB"));
                            ui.label(format!("{x:.1} dB"));
                            ui.label(if *secs < 0.05 { "remembered".to_string() } else { format!("{secs:.1} s") });
                        }
                        (State::Failed(e), _) => {
                            ui.label(format!("failed: {e}"));
                            ui.label("");
                            ui.label("");
                        }
                        _ => {
                            ui.spinner();
                            ui.label("working…");
                            ui.label("");
                        }
                    }
                    ui.end_row();
                }
            });
            ui.small(egui::RichText::new("Each curve is what the GT-1000 would play with the 119 numbers that way sends (filters, 4 resonances, 32 echoes), worked out at 96 kHz. Differences are measured from 60 Hz to 10 kHz, on the level of each pitch only (not on timing). Not measured on a unit.").color(Color32::GRAY));
        });
    }

    fn loudness_ui(&mut self, ui: &mut egui::Ui) {
        self.ir_bar(ui);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Firmware:").color(Color32::WHITE));
            ui.add(egui::TextEdit::singleline(&mut self.fw_path).hint_text("path of gt1000_sys_v402.zip from the BOSS site").desired_width(420.0));
            if ui.add_enabled(self.fw_rx.is_none(), egui::Button::new("Read cabinets")).clicked() {
                self.read_firmware();
            }
            if ui.add_enabled(self.fw_rx.is_none(), egui::Button::new("Browse…")).clicked() {
                if let Some(p) = ask("GT-1000 firmware (.zip, .bin)", &["zip", "bin"], &self.fw_path) {
                    self.fw_path = p.to_string_lossy().to_string();
                    self.read_firmware();
                }
            }
        });
        let fv = match (&self.factory, &self.fw_rx) {
            (_, Some(_)) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("reading the factory cabinets from the firmware…");
                });
                return;
            }
            (Some(Ok(fv)), _) => fv,
            (Some(Err(e)), _) => {
                ui.label(egui::RichText::new(format!("Couldn't: {e}")).color(WARN));
                return;
            }
            (None, _) => {
                ui.label("Press Browse and choose the firmware file (gt1000_sys_v402.zip, from the BOSS site).");
                return;
            }
        };
        ui.small(format!("{} different factory cabinets ({} records in {}, at C1A + 0x{:X}).", fv.levels.len(), fv.count, fv.source, fv.offset));
        let grey = |v: u8| Color32::from_rgb(v, v, v + 8);
        let mut curves = vec![
            (fv.bands[0].clone(), grey(70), 1.0, String::new()),
            (fv.bands[4].clone(), grey(70), 1.0, "factory: lowest / highest".to_string()),
            (fv.bands[1].clone(), grey(130), 1.5, String::new()),
            (fv.bands[3].clone(), grey(130), 1.5, "factory: 80 % lie between these".to_string()),
            (fv.bands[2].clone(), Color32::WHITE, 2.5, "factory: middle".to_string()),
        ];
        for (i, (wname, _, _)) in WAYS.iter().enumerate() {
            if let (true, State::Done { curve, .. }) = (self.show[i], &self.ways[i]) {
                curves.push((curve.clone(), COLORS[i], 2.0, format!("your IR on the GT · {wname}")));
            }
        }
        let main_h = (ui.available_height() - 330.0).max(220.0);
        plot(ui, &self.freqs, main_h, -36.0, 18.0, 6.0, &curves);
        ui.add_space(4.0);
        ui.label(egui::RichText::new("Loudness of each factory cabinet (bars) and of your IR (lines)").color(Color32::WHITE));
        let marks: Vec<(f32, Color32)> = (0..4).filter(|&i| self.show[i]).filter_map(|i| self.loudness(i).map(|(l, _)| (l, COLORS[i]))).collect();
        histogram(ui, 120.0, &fv.levels, &marks);
        ui.add_space(6.0);
        let n = fv.levels.len();
        let middle = fv.levels[(n - 1) / 2];
        let below = |l: f32| 100.0 * fv.levels.iter().filter(|&&x| x < l).count() as f32 / n as f32;
        egui::Frame::new().fill(PANEL).inner_margin(8.0).corner_radius(6).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::Grid::new("loud").num_columns(5).spacing([22.0, 3.0]).show(ui, |ui| {
                for h in ["", "Loudness (80 Hz-8 kHz)", "vs the middle cabinet", "Louder than", "Level at 200-300 Hz"] {
                    ui.label(egui::RichText::new(h).strong().color(Color32::WHITE));
                }
                ui.end_row();
                ui.label("Factory: lowest / middle / highest");
                ui.label(format!("{:+.1} / {:+.1} / {:+.1} dB", fv.levels[0], middle, fv.levels[n - 1]));
                ui.label("");
                ui.label("");
                ui.label(format!("{:+.1} dB (middle)", fv.low_middle));
                ui.end_row();
                for (i, (wname, _, _)) in WAYS.iter().enumerate() {
                    ui.label(egui::RichText::new(format!("Your IR · {wname}")).color(COLORS[i]));
                    match (&self.ways[i], self.loudness(i)) {
                        (State::Done { .. }, Some((l, low))) => {
                            ui.label(format!("{l:+.1} dB"));
                            ui.label(format!("{:+.1} dB", l - middle));
                            ui.label(format!("{:.0} % of the factory cabinets", below(l)));
                            ui.label(format!("{low:+.1} dB"));
                        }
                        (State::Failed(e), _) => {
                            ui.label(format!("failed: {e}"));
                            ui.label("");
                            ui.label("");
                            ui.label("");
                        }
                        _ if self.loaded.is_none() => {
                            ui.label("load an IR above");
                            ui.label("");
                            ui.label("");
                            ui.label("");
                        }
                        _ => {
                            ui.spinner();
                            ui.label("working…");
                            ui.label("");
                            ui.label("");
                        }
                    }
                    ui.end_row();
                }
            });
            ui.small(egui::RichText::new("Loudness = average power from 80 Hz to 8 kHz, every octave counting the same (as pink noise), worked out from each cabinet's 119 numbers and from your IR's conversion, with no level changed. Which record belongs to which SP TYPE or MIC isn't known, and the patch, amp and MIC LEVEL change the final volume. Not measured on a unit.").color(Color32::GRAY));
        });
    }
}

/// The system's own window to choose a file, opened in the folder of the one in use.
fn ask(what: &str, kinds: &[&str], now: &str) -> Option<PathBuf> {
    let mut window = rfd::FileDialog::new().add_filter(what, kinds);
    if let Some(folder) = Path::new(now.trim()).parent().filter(|p| p.is_dir()) {
        window = window.set_directory(folder);
    }
    window.pick_file()
}

/// The window's icon: two curves on a dark square, as in linux/boss-gt1000-ir-compare.svg.
fn icon() -> egui::IconData {
    const N: usize = 64;
    let mut rgba = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let (u, v) = (x as f32 / (N - 1) as f32, y as f32 / (N - 1) as f32);
            let wave = |shift: f32| 0.5 - 0.2 * ((u - shift) * 9.0).sin();
            let far = |a: f32| (v - a).abs();
            let c = if !(0.1..=0.9).contains(&u) {
                [43, 36, 64, 255]
            } else if far(wave(0.0)) < 0.05 {
                [RAW.r(), RAW.g(), RAW.b(), 255]
            } else if far(wave(0.1)) < 0.05 {
                [255, 159, 67, 255]
            } else {
                [43, 36, 64, 255]
            };
            rgba.extend(c);
        }
    }
    egui::IconData { rgba, width: N as u32, height: N as u32 }
}

fn mean_between(v: &[f32], freqs: &[f32], lo: f32, hi: f32) -> f32 {
    let s: Vec<f32> = v.iter().zip(freqs).filter(|(_, f)| (lo..=hi).contains(*f)).map(|(d, _)| *d).collect();
    s.iter().sum::<f32>() / s.len().max(1) as f32
}

/// Pitch plot, log axis; curves are (values, colour, width, legend).
fn plot(ui: &mut egui::Ui, freqs: &[f32], height: f32, dmin: f32, dmax: f32, step: f32, curves: &[(Vec<f32>, Color32, f32, String)]) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), egui::Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(16, 18, 21));
    let inner = rect.shrink2(Vec2::new(46.0, 22.0));
    let fx = |f: f32| inner.left() + inner.width() * (f / F_MIN).ln() / (F_MAX / F_MIN).ln();
    let dy = |d: f32| inner.bottom() - inner.height() * ((d.clamp(dmin, dmax) - dmin) / (dmax - dmin));
    let grid = Stroke::new(1.0_f32, Color32::from_rgb(45, 48, 55));
    for f in [20.0, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10000.0, 20000.0] {
        let x = fx(f);
        p.line_segment([Pos2::new(x, inner.top()), Pos2::new(x, inner.bottom())], grid);
        let t = if f >= 1000.0 { format!("{}k", f / 1000.0) } else { format!("{f}") };
        p.text(Pos2::new(x, inner.bottom() + 4.0), Align2::CENTER_TOP, t, FontId::proportional(11.0), Color32::GRAY);
    }
    let mut d = dmin;
    while d <= dmax + 0.01 {
        let y = dy(d);
        let st = if d.abs() < 0.01 { Stroke::new(1.0_f32, Color32::from_rgb(90, 94, 104)) } else { grid };
        p.line_segment([Pos2::new(inner.left(), y), Pos2::new(inner.right(), y)], st);
        p.text(Pos2::new(inner.left() - 6.0, y), Align2::RIGHT_CENTER, format!("{d:+.0}"), FontId::proportional(11.0), Color32::GRAY);
        d += step;
    }
    p.text(Pos2::new(inner.left() - 40.0, inner.top() - 16.0), Align2::LEFT_TOP, "dB", FontId::proportional(11.0), Color32::GRAY);
    let mut ly = inner.top() + 6.0;
    for (vals, col, w, name) in curves {
        let pts: Vec<Pos2> = freqs.iter().zip(vals).map(|(&f, &v)| Pos2::new(fx(f), dy(v))).collect();
        p.add(Shape::line(pts, Stroke::new(*w, *col)));
        if !name.is_empty() {
            p.line_segment([Pos2::new(inner.right() - 300.0, ly + 7.0), Pos2::new(inner.right() - 276.0, ly + 7.0)], Stroke::new(3.0_f32, *col));
            p.text(Pos2::new(inner.right() - 270.0, ly), Align2::LEFT_TOP, name, FontId::proportional(12.5), Color32::WHITE);
            ly += 19.0;
        }
    }
}

/// Bars: how many values fall in each 1 dB step; upright lines for `marks`.
fn histogram(ui: &mut egui::Ui, height: f32, values: &[f32], marks: &[(f32, Color32)]) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), egui::Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(16, 18, 21));
    let inner = rect.shrink2(Vec2::new(46.0, 18.0));
    let all = || values.iter().chain(marks.iter().map(|(m, _)| m));
    let lo = all().fold(f32::MAX, |a, b| a.min(*b)).floor() - 1.0;
    let hi = all().fold(f32::MIN, |a, b| a.max(*b)).ceil() + 1.0;
    let bins = (hi - lo).max(1.0) as usize;
    let mut count = vec![0usize; bins];
    for v in values {
        count[((v - lo).floor() as usize).min(bins - 1)] += 1;
    }
    let top = *count.iter().max().unwrap_or(&1) as f32;
    let x = |d: f32| inner.left() + inner.width() * (d - lo) / (hi - lo);
    for (k, c) in count.iter().enumerate() {
        let h = inner.height() * *c as f32 / top.max(1.0);
        let r = Rect::from_min_max(Pos2::new(x(lo + k as f32) + 1.0, inner.bottom() - h), Pos2::new(x(lo + k as f32 + 1.0) - 1.0, inner.bottom()));
        p.rect_filled(r, CornerRadius::same(1), Color32::from_rgb(120, 124, 136));
    }
    let mut d = lo;
    while d <= hi + 0.01 {
        if (d as i32) % 2 == 0 {
            p.text(Pos2::new(x(d), inner.bottom() + 2.0), Align2::CENTER_TOP, format!("{d:+.0}"), FontId::proportional(11.0), Color32::GRAY);
        }
        d += 1.0;
    }
    p.text(Pos2::new(inner.right(), inner.bottom() + 2.0), Align2::RIGHT_TOP, "dB", FontId::proportional(11.0), Color32::GRAY);
    p.text(Pos2::new(inner.left() - 40.0, inner.top()), Align2::LEFT_TOP, format!("{}", top as usize), FontId::proportional(11.0), Color32::GRAY);
    for (m, col) in marks {
        p.line_segment([Pos2::new(x(*m), inner.top() - 6.0), Pos2::new(x(*m), inner.bottom())], Stroke::new(3.0_f32, *col));
    }
}

/// A PNG of the window, for --screenshot (8-bit RGBA, no filter).
fn save_png(path: &Path, w: usize, h: usize, rgba: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    fn crc(data: &[u8]) -> u32 {
        let mut c = 0xFFFF_FFFFu32;
        for b in data {
            c ^= *b as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            }
        }
        !c
    }
    let mut raw = Vec::with_capacity((w * 4 + 1) * h);
    for row in rgba.chunks_exact(w * 4) {
        raw.push(0);
        raw.extend_from_slice(row);
    }
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(&raw)?;
    let data = z.finish()?;
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8], body: &[u8]| {
        out.extend((body.len() as u32).to_be_bytes());
        let mut c = kind.to_vec();
        c.extend_from_slice(body);
        out.extend(&c);
        out.extend(crc(&c).to_be_bytes());
    };
    let mut head = Vec::new();
    head.extend((w as u32).to_be_bytes());
    head.extend((h as u32).to_be_bytes());
    head.extend([8, 6, 0, 0, 0]);
    chunk(b"IHDR", &head);
    chunk(b"IDAT", &data);
    chunk(b"IEND", &[]);
    std::fs::write(path, out)
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll();
        if self.busy() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
        for d in ctx.input(|i| i.raw.dropped_files.clone()) {
            if let Some(p) = d.path {
                self.load(&p);
            }
        }
        egui::TopBottomPanel::top("top").frame(egui::Frame::new().fill(PANEL).inner_margin(8.0)).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(egui::RichText::new("GT-1000 IR compare").color(Color32::WHITE));
                ui.add_space(20.0);
                ui.selectable_value(&mut self.tab, Tab::Match, "Raw IR vs GT-1000");
                ui.selectable_value(&mut self.tab, Tab::Loudness, "Loudness: factory cabinets vs IR");
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(12.0)).show(ctx, |ui| match self.tab {
            Tab::Match => self.match_ui(ui),
            Tab::Loudness => self.loudness_ui(ui),
        });

        if let Some(path) = self.shot.clone() {
            self.frame += 1;
            ctx.request_repaint();
            let waited = self.started.elapsed().as_secs_f32();
            if self.frame >= 120 && (!self.busy() || waited > 150.0) && !self.shot_sent {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                self.shot_sent = true;
            }
            let shots: Vec<_> = ctx.input(|i| i.raw.events.iter().filter_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None }).collect());
            if let Some(img) = shots.into_iter().next() {
                let [w, h] = img.size;
                let px: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
                if let Err(e) = save_png(&path, w, h, &px) {
                    eprintln!("screenshot: {e}");
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if waited > 200.0 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

/// For the command line: how far each way comes from each IR, without a window.
fn report(files: Vec<PathBuf>) {
    let freqs = pitches();
    let known = std::env::temp_dir().join("boss-gt1000-ir-compare-known");
    println!("IR | way | mean dB | largest dB | seconds (60 Hz-10 kHz)");
    for path in files {
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let raw = match std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| wav::parse(&name, &b)) {
            Ok(w) => wav::response(&w, &freqs),
            Err(e) => {
                println!("{name} | {e}");
                continue;
            }
        };
        let shift = |c: &[f32]| {
            let off = mean_between(c, &freqs, 200.0, 5000.0);
            c.iter().map(|v| v - off).collect::<Vec<f32>>()
        };
        let raw = shift(&raw);
        for i in ORDER {
            let t = std::time::Instant::now();
            match ir::numbers(&path, WAYS[i].1, Some(known.clone())) {
                Ok(sent) => {
                    let c = shift(&ir::response(&sent, &freqs));
                    let d: Vec<f32> = c.iter().zip(&raw).zip(&freqs).filter(|(_, f)| (60.0..=10000.0).contains(*f)).map(|((a, b), _)| (a - b).abs()).collect();
                    let mean = d.iter().sum::<f32>() / d.len() as f32;
                    let most = d.iter().fold(0.0f32, |m, v| m.max(*v));
                    println!("{name} | {} | {mean:.2} | {most:.1} | {:.1}", WAYS[i].0, t.elapsed().as_secs_f32());
                }
                Err(e) => println!("{name} | {} | {e}", WAYS[i].0),
            }
        }
    }
}

const USAGE: &str = "Usage: ir-compare [<ir.wav>] [--firmware <gt1000_sys_v402.zip>] [--loudness] [--screenshot <image.png>] [--report <ir.wav>...]";

fn main() -> eframe::Result<()> {
    let mut args = std::env::args().skip(1);
    let (mut ir, mut firmware, mut shot, mut tab) = (None, None, None, Tab::Match);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--firmware" => firmware = args.next().map(PathBuf::from),
            "--screenshot" => shot = args.next().map(PathBuf::from),
            "--loudness" => tab = Tab::Loudness,
            "--report" => {
                report(args.by_ref().map(PathBuf::from).collect());
                return Ok(());
            }
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => ir = Some(PathBuf::from(a)),
        }
    }
    let mut viewport = egui::ViewportBuilder::default().with_inner_size([1280.0, 800.0]).with_min_inner_size([900.0, 600.0]).with_title("GT-1000 IR compare").with_app_id("boss-gt1000-ir-compare").with_icon(icon());
    if shot.is_some() {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions { viewport, ..Default::default() };
    #[cfg(target_os = "macos")]
    if shot.is_some() {
        options.event_loop_builder = Some(Box::new(|b| {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            b.with_activate_ignoring_other_apps(false);
        }));
    }
    eframe::run_native(
        "ir-compare",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(App::new(ir, firmware, tab, shot)))
        }),
    )
}
