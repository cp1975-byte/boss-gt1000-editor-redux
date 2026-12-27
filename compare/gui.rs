//! What the two comparison programs share: the pitch plot, choosing a file and --screenshot.

use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Pos2, Shape, Stroke, Vec2};
use std::path::{Path, PathBuf};

pub const BG: Color32 = Color32::from_rgb(22, 24, 28);
pub const PANEL: Color32 = Color32::from_rgb(32, 35, 41);
pub const WARN: Color32 = Color32::from_rgb(230, 90, 120);
pub const F_MIN: f32 = 20.0;
pub const F_MAX: f32 = 20000.0;
pub const POINTS: usize = 256;

pub fn pitches() -> Vec<f32> {
    (0..POINTS).map(|i| F_MIN * (F_MAX / F_MIN).powf(i as f32 / (POINTS - 1) as f32)).collect()
}

/// The system's own dialog for one file; nothing when the person cancels.
pub fn pick_file(title: &str, types: &[&str]) -> Option<PathBuf> {
    rfd::FileDialog::new().set_title(title).add_filter(types.join(", "), types).pick_file()
}

/// Takes the picture for --screenshot once the window has settled, then closes it.
pub struct Shot {
    path: Option<PathBuf>,
    started: std::time::Instant,
    frame: u32,
    sent: bool,
}

impl Shot {
    pub fn new(path: Option<PathBuf>) -> Self {
        Shot { path, started: std::time::Instant::now(), frame: 0, sent: false }
    }

    pub fn update(&mut self, ctx: &egui::Context, busy: bool) {
        let Some(path) = self.path.clone() else { return };
        self.frame += 1;
        ctx.request_repaint();
        let waited = self.started.elapsed().as_secs_f32();
        if self.frame >= 120 && (!busy || waited > 150.0) && !self.sent {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            self.sent = true;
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

/// Opens a program's window. For a picture it stays behind the others.
pub fn run(title: &'static str, name: &str, shot: bool, app: impl FnOnce() -> Box<dyn eframe::App> + 'static) -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default().with_inner_size([1280.0, 800.0]).with_min_inner_size([900.0, 600.0]).with_title(title);
    if shot {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions { viewport, ..Default::default() };
    #[cfg(target_os = "macos")]
    if shot {
        options.event_loop_builder = Some(Box::new(|b| {
            use eframe::egui_winit::winit::platform::macos::EventLoopBuilderExtMacOS;
            b.with_activate_ignoring_other_apps(false);
        }));
    }
    eframe::run_native(
        name,
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(app())
        }),
    )
}

pub fn mean_between(v: &[f32], freqs: &[f32], lo: f32, hi: f32) -> f32 {
    let s: Vec<f32> = v.iter().zip(freqs).filter(|(_, f)| (lo..=hi).contains(*f)).map(|(d, _)| *d).collect();
    s.iter().sum::<f32>() / s.len().max(1) as f32
}

/// Pitch plot, log axis; curves are (values, colour, width, legend).
pub fn plot(ui: &mut egui::Ui, freqs: &[f32], height: f32, dmin: f32, dmax: f32, step: f32, curves: &[(Vec<f32>, Color32, f32, String)]) {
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
