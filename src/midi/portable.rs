//! MIDI ports over the system's own service: WinMM on Windows, Core MIDI on macOS.

use super::{hex, unique_name, Emit, Event, Port, Splitter};
use midir::{MidiInput, MidiInputConnection, MidiOutput};
use std::sync::mpsc::{channel, Sender};
use std::thread::{spawn, JoinHandle};
use std::time::Instant;

const NAME: &str = "boss-gt1000-editor-redux";

pub fn ports(input: bool) -> Vec<Port> {
    let names: Vec<(String, String)> = if input {
        MidiInput::new(NAME).map(|m| m.ports().iter().filter_map(|p| Some((m.port_name(p).ok()?, p.id()))).collect())
    } else {
        MidiOutput::new(NAME).map(|m| m.ports().iter().filter_map(|p| Some((m.port_name(p).ok()?, p.id()))).collect())
    }
    .unwrap_or_default();
    let mut out = Vec::new();
    for (device, address) in names {
        let name = unique_name(&out, device.clone());
        out.push(Port { device, name, address });
    }
    out
}

/// What changes when a unit is plugged in or out.
pub fn plugged() -> Vec<String> {
    [true, false].into_iter().flat_map(|input| ports(input).into_iter().map(move |p| format!("{input} {}", p.address))).collect()
}

pub struct Input {
    _open: MidiInputConnection<()>,
}

pub fn open_input(port: &Port, emit: Emit) -> Result<Input, String> {
    let midi = MidiInput::new(NAME).map_err(|e| e.to_string())?;
    let found = midi.find_port_by_id(&port.address).ok_or("the port is gone")?;
    let started = Instant::now();
    let (mut splitter, mut out) = (Splitter::default(), Vec::new());
    let heard = move |_, bytes: &[u8], _: &mut ()| {
        for &b in bytes { splitter.push(b, &mut out); }
        for m in out.drain(..) { emit(Event::Message(hex(&m), started.elapsed().as_millis())); }
    };
    let open = midi.connect(&found, NAME, heard, ()).map_err(|e| e.to_string())?;
    Ok(Input { _open: open })
}

pub struct Output { queue: Option<Sender<Vec<u8>>>, thread: Option<JoinHandle<()>> }

impl Output {
    pub fn send(&self, message: Vec<u8>) {
        if let Some(q) = &self.queue { let _ = q.send(message); }
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        self.queue = None; // what is queued is still sent
        if let Some(t) = self.thread.take() { let _ = t.join(); }
    }
}

pub fn open_output(port: &Port, emit: Emit) -> Result<Output, String> {
    let midi = MidiOutput::new(NAME).map_err(|e| e.to_string())?;
    let found = midi.find_port_by_id(&port.address).ok_or("the port is gone")?;
    let mut open = midi.connect(&found, NAME).map_err(|e| e.to_string())?;
    let (queue, waiting) = channel::<Vec<u8>>();
    let thread = spawn(move || {
        for message in waiting {
            if let Err(e) = open.send(&message) {
                emit(Event::Error(e.to_string()));
                break;
            }
        }
    });
    Ok(Output { queue: Some(queue), thread: Some(thread) })
}
