//! Runs the GT-1000 editor the person already owns, on Linux, Windows and macOS.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod blocks;
mod bundle;
mod calls;
#[cfg(target_os = "linux")]
mod ffi;
mod files;
#[cfg(target_os = "linux")]
mod host;
#[cfg(not(target_os = "linux"))]
#[path = "host_portable.rs"]
mod host;
mod ir;
mod midi;
mod single;

use std::path::{Path, PathBuf};

const USAGE: &str = "Usage: boss-gt1000-editor-redux [--program <editor.exe|installer.exe|download.zip>] [--screenshot <image.png>] [--convert-ir <sound.wav> <output.bin>] [--convert-ir-20ms <sound.wav> <output.bin>]";

fn main() {
    let mut args = std::env::args().skip(1);
    let (mut shot, mut program) = (None, None);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--screenshot" => shot = Some(PathBuf::from(args.next().unwrap_or_else(|| fail(USAGE)))),
            "--program" => program = Some(PathBuf::from(args.next().unwrap_or_else(|| fail(USAGE)))),
            "--convert-ir" | "--convert-ir-20ms" => match (args.next(), args.next()) {
                (Some(input), Some(output)) => {
                    let way = if a == "--convert-ir-20ms" { ir::Way::Long } else { ir::Way::Original };
                    if let Err(e) = ir::convert_file(Path::new(&input), Path::new(&output), way) {
                        fail(&e)
                    }
                    return;
                }
                _ => fail(USAGE),
            },
            _ => fail(USAGE),
        }
    }
    let (data, config) = files::own_folders();
    if shot.is_none() && single::shown_by_first_copy(&config) {
        return;
    }
    let screen = host::prepare().unwrap_or_else(|e| fail(&e));
    for d in [&data, &config] {
        if let Err(e) = std::fs::create_dir_all(d) {
            fail(&format!("Couldn't create {}: {e}", d.display()));
        }
    }
    let ui = interface(&screen, &data, program, shot.is_some());
    std::process::exit(host::run(screen, &ui, &data, config, shot).unwrap_or_else(|e| fail(&e)));
}

/// The unpacked interface: from the installed program or BOSS's download when one is in reach,
/// else the one kept from before, else from a file the person picks.
fn interface(screen: &host::Screen, data: &Path, program: Option<PathBuf>, quiet: bool) -> PathBuf {
    let asked = program.is_some();
    let mut reason = "Couldn't find the editor.".to_string();
    if let Some(exe) = program.or_else(bundle::find_installed) {
        if asked || bundle::unpacked(data).is_none() || bundle::is_newer(data, &exe) {
            match bundle::install(data, &exe) {
                Ok(ui) => return ui,
                Err(e) if asked => fail(&e),
                Err(e) => {
                    eprintln!("{}: {e}", exe.display());
                    reason = format!("Couldn't open {}: {e}.", exe.display());
                }
            }
        }
    }
    if let Some(ui) = bundle::unpacked(data) {
        return ui;
    }
    if quiet {
        fail("Couldn't find the editor for Windows, installed or downloaded.");
    }
    loop {
        let Some(exe) = host::ask_for_program(screen, &reason) else { std::process::exit(1) };
        match bundle::install(data, &exe) {
            Ok(ui) => return ui,
            Err(e) => reason = format!("That didn't work: {e}."),
        }
    }
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    // Started by a double click there, with nowhere to read the line above.
    #[cfg(not(any(target_os = "linux", debug_assertions)))]
    host::complain(message);
    std::process::exit(1)
}
