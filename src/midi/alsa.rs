//! MIDI ports over ALSA.

use super::{hex, unique_name, Emit, Event, Port, Splitter};
use crate::ffi::{cs, text, Alsa, Ptr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, OnceLock};
use std::thread::{sleep, spawn, JoinHandle};
use std::time::{Duration, Instant};

const OUTPUT: i32 = 0;
const INPUT: i32 = 1;
const NONBLOCK: i32 = 2;

static ALSA: OnceLock<Option<Alsa>> = OnceLock::new();
fn alsa() -> Option<&'static Alsa> {
    ALSA.get_or_init(|| Alsa::load().map_err(|e| eprintln!("{e}")).ok()).as_ref()
}

pub fn ports(input: bool) -> Vec<Port> {
    let Some(a) = alsa() else { return vec![] };
    let stream = if input { INPUT } else { OUTPUT };
    let mut out: Vec<Port> = Vec::new();
    unsafe {
        let mut card = -1;
        while (a.snd_card_next)(&mut card) >= 0 && card >= 0 {
            let mut ctl: Ptr = std::ptr::null_mut();
            if (a.snd_ctl_open)(&mut ctl, cs(&format!("hw:{card}")).as_ptr(), 0) < 0 { continue; }
            let mut name = std::ptr::null_mut();
            let device = if (a.snd_card_get_name)(card, &mut name) >= 0 { text(name) } else { format!("MIDI {card}") };
            let mut info: Ptr = std::ptr::null_mut();
            (a.snd_rawmidi_info_malloc)(&mut info);
            let mut dev = -1;
            while (a.snd_ctl_rawmidi_next_device)(ctl, &mut dev) >= 0 && dev >= 0 {
                (a.snd_rawmidi_info_set_device)(info, dev as u32);
                (a.snd_rawmidi_info_set_stream)(info, stream);
                (a.snd_rawmidi_info_set_subdevice)(info, 0);
                if (a.snd_ctl_rawmidi_info)(ctl, info) < 0 { continue; }
                for sub in 0..(a.snd_rawmidi_info_get_subdevices_count)(info) {
                    (a.snd_rawmidi_info_set_subdevice)(info, sub);
                    if (a.snd_ctl_rawmidi_info)(ctl, info) < 0 { continue; }
                    let mut port = text((a.snd_rawmidi_info_get_subdevice_name)(info));
                    if port.trim().is_empty() { port = text((a.snd_rawmidi_info_get_name)(info)); }
                    if port.trim().is_empty() { port = device.clone(); }
                    let port = unique_name(&out, port);
                    out.push(Port { device: device.clone(), name: port, address: format!("hw:{card},{dev},{sub}") });
                }
            }
            (a.snd_rawmidi_info_free)(info);
            (a.snd_ctl_close)(ctl);
        }
    }
    out
}

struct Handle(Ptr);
unsafe impl Send for Handle {}

unsafe fn open(address: &str, stream: i32) -> Result<Handle, String> {
    let a = alsa().ok_or("sem ALSA")?;
    let mut h: Ptr = std::ptr::null_mut();
    let name = cs(address);
    let none = std::ptr::null_mut();
    // Non-blocking open: a port another program holds fails at once instead of waiting for it.
    let r = if stream == INPUT { (a.snd_rawmidi_open)(&mut h, none, name.as_ptr(), NONBLOCK) } else { (a.snd_rawmidi_open)(none, &mut h, name.as_ptr(), NONBLOCK) };
    if r < 0 { return Err(text((a.snd_strerror)(r))); }
    if stream == OUTPUT { (a.snd_rawmidi_nonblock)(h, 0); }
    Ok(Handle(h))
}

pub struct Input { stop: Arc<AtomicBool>, thread: Option<JoinHandle<()>> }
impl Drop for Input {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() { let _ = t.join(); }
    }
}

pub struct Output { queue: Option<Sender<Vec<u8>>>, thread: Option<JoinHandle<()>> }
impl Drop for Output {
    fn drop(&mut self) {
        self.queue = None; // what is queued is still sent
        if let Some(t) = self.thread.take() { let _ = t.join(); }
    }
}

fn read_loop(h: Handle, stop: Arc<AtomicBool>, emit: Emit) {
    const EAGAIN: isize = -11;
    let a = alsa().unwrap();
    let started = Instant::now();
    let (mut buf, mut splitter, mut out) = ([0u8; 4096], Splitter::default(), Vec::new());
    while !stop.load(Ordering::Relaxed) {
        let n = unsafe { (a.snd_rawmidi_read)(h.0, buf.as_mut_ptr(), buf.len()) };
        if n == EAGAIN || n == 0 { sleep(Duration::from_millis(1)); continue; }
        if n < 0 {
            emit(Event::Error(unsafe { text((a.snd_strerror)(n as i32)) }));
            break;
        }
        for &b in &buf[..n as usize] { splitter.push(b, &mut out); }
        for m in out.drain(..) { emit(Event::Message(hex(&m), started.elapsed().as_millis())); }
    }
    unsafe { (a.snd_rawmidi_close)(h.0) };
}

fn write_loop(h: Handle, queue: Receiver<Vec<u8>>, emit: Emit) {
    let a = alsa().unwrap();
    'all: for msg in queue {
        let mut at = 0;
        while at < msg.len() {
            let n = unsafe { (a.snd_rawmidi_write)(h.0, msg[at..].as_ptr(), msg.len() - at) };
            if n < 0 {
                emit(Event::Error(unsafe { text((a.snd_strerror)(n as i32)) }));
                break 'all;
            }
            at += n as usize;
        }
    }
    unsafe { (a.snd_rawmidi_drain)(h.0); (a.snd_rawmidi_close)(h.0) };
}

pub fn open_input(port: &Port, emit: Emit) -> Result<Input, String> {
    let h = unsafe { open(&port.address, INPUT)? };
    let stop = Arc::new(AtomicBool::new(false));
    let s = stop.clone();
    Ok(Input { stop, thread: Some(spawn(move || read_loop(h, s, emit))) })
}

pub fn open_output(port: &Port, emit: Emit) -> Result<Output, String> {
    let h = unsafe { open(&port.address, OUTPUT)? };
    let (queue, rx) = channel();
    Ok(Output { queue: Some(queue), thread: Some(spawn(move || write_loop(h, rx, emit))) })
}

impl Output {
    pub fn send(&self, message: Vec<u8>) {
        if let Some(q) = &self.queue { let _ = q.send(message); }
    }
}

/// What changes when a unit is plugged in or out: the MIDI nodes the kernel shows.
pub fn plugged() -> Vec<String> {
    let names = std::fs::read_dir("/dev/snd").map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect());
    let mut nodes: Vec<String> = names.unwrap_or_default();
    nodes.retain(|n| n.starts_with("midi"));
    nodes.sort();
    nodes
}
