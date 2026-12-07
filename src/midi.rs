//! MIDI: lists ports, opens them, and turns what arrives into whole messages (the interface
//! expects each SysEx in one piece). Each system's own way to reach the ports is in a module.

#[cfg(target_os = "linux")]
#[path = "midi/alsa.rs"]
mod system;
#[cfg(not(target_os = "linux"))]
#[path = "midi/portable.rs"]
mod system;

use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use std::thread::{sleep, spawn};
use std::time::Duration;
use system::{Input, Output};

#[derive(Clone, PartialEq, Debug)]
pub struct Port { pub device: String, pub name: String, pub address: String }

/// Two identical units get "(2)" so each keeps a name of its own.
fn unique_name(so_far: &[Port], name: String) -> String {
    let same = so_far.iter().filter(|p| p.name == name || p.name.starts_with(&format!("{name} ("))).count();
    if same > 0 { format!("{name} ({})", same + 1) } else { name }
}

fn to_json(ports: &[Port]) -> String {
    Value::from(ports.iter().enumerate().map(|(i, p)| json!({
        "MIDIDeviceNameKey": p.device,
        "MIDIEntityNameKey": p.name,
        "MIDIEndpointUIDKey": p.name,
        "MIDIEndpointIndexKey": i.to_string(),
    })).collect::<Vec<_>>()).to_string()
}

/// Splits a MIDI byte stream into messages: running status is filled in, realtime bytes inside
/// a SysEx are lifted out, and clock and active sensing, which the interface ignores, are dropped.
#[derive(Default)]
pub struct Splitter { current: Vec<u8>, status: u8 }

impl Splitter {
    pub fn push(&mut self, byte: u8, out: &mut Vec<Vec<u8>>) {
        match byte {
            0xf8 | 0xfe => {}
            0xf9..=0xff => out.push(vec![byte]),
            0xf7 => {
                if self.current.first() == Some(&0xf0) {
                    self.current.push(byte);
                    out.push(std::mem::take(&mut self.current));
                }
                self.current.clear();
            }
            0x80..=0xf6 => {
                self.current = vec![byte];
                self.status = if byte < 0xf0 { byte } else { 0 };
                if byte == 0xf6 { out.push(std::mem::take(&mut self.current)); }
            }
            _ => {
                if self.current.is_empty() {
                    if self.status == 0 { return; }
                    self.current.push(self.status);
                }
                self.current.push(byte);
                let need = match self.current[0] { 0xf0 => return, 0xc0..=0xdf | 0xf1 | 0xf3 => 2, _ => 3 };
                if self.current.len() == need { out.push(std::mem::take(&mut self.current)); }
            }
        }
    }
}

pub fn hex(d: &[u8]) -> String {
    const H: &[u8; 16] = b"0123456789ABCDEF";
    let mut s = String::with_capacity(d.len() * 2);
    for b in d { s.push(H[(b >> 4) as usize] as char); s.push(H[(b & 15) as usize] as char); }
    s
}

pub fn unhex(s: &str) -> Option<Vec<u8>> {
    let b: Option<Vec<u8>> = s.bytes().filter(|c| !c.is_ascii_whitespace()).map(|c| (c as char).to_digit(16).map(|v| v as u8)).collect();
    let b = b?;
    (b.len() % 2 == 0).then(|| b.chunks(2).map(|c| c[0] << 4 | c[1]).collect())
}

#[derive(Debug)]
pub enum Event { Message(String, u128), Changed, ConnectFailed(String), Error(String) }

type Emit = Arc<dyn Fn(Event) + Send + Sync>;

pub struct Midi { emit: Emit, inputs: HashMap<String, Input>, outputs: HashMap<String, Output> }

impl Midi {
    pub fn new(emit: impl Fn(Event) + Send + Sync + 'static) -> Self {
        let emit: Emit = Arc::new(emit);
        let notify = emit.clone();
        let mut before = system::plugged();
        spawn(move || loop {
            sleep(Duration::from_millis(700));
            if system::plugged() != before {
                sleep(Duration::from_millis(500)); // let the system finish setting it up
                before = system::plugged();
                notify(Event::Changed);
            }
        });
        Midi { emit, inputs: HashMap::new(), outputs: HashMap::new() }
    }

    pub fn endpoints(&self, input: bool) -> String { to_json(&system::ports(input)) }

    pub fn connect(&mut self, input: bool, endpoint: &str) {
        let uid = uid(endpoint);
        if if input { self.inputs.contains_key(&uid) } else { self.outputs.contains_key(&uid) } { return; }
        let port = system::ports(input).into_iter().find(|p| p.name == uid).ok_or("a porta já não existe".to_string());
        let emit = self.emit.clone();
        let opened = port.and_then(|p| if input {
            system::open_input(&p, emit).map(|i| { self.inputs.insert(uid.clone(), i); })
        } else {
            system::open_output(&p, emit).map(|o| { self.outputs.insert(uid.clone(), o); })
        });
        if let Err(e) = opened {
            eprintln!("MIDI {uid}: {e}");
            (self.emit)(Event::ConnectFailed(endpoint.into()));
        }
    }

    /// Closes one port, or every port in that direction when none is named.
    pub fn disconnect(&mut self, input: bool, endpoint: Option<&str>) {
        match (input, endpoint.map(uid)) {
            (true, Some(u)) => { self.inputs.remove(&u); }
            (true, None) => self.inputs.clear(),
            (false, Some(u)) => { self.outputs.remove(&u); }
            (false, None) => self.outputs.clear(),
        }
    }

    pub fn send(&self, message: &str) {
        let Some(bytes) = unhex(message) else { return };
        for o in self.outputs.values() { o.send(bytes.clone()); }
    }
}

fn uid(endpoint: &str) -> String {
    serde_json::from_str::<Value>(endpoint).ok().and_then(|v| v["MIDIEndpointUIDKey"].as_str().map(str::to_owned)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn split(b: &[u8]) -> Vec<String> {
        let (mut s, mut o) = (Splitter::default(), vec![]);
        for &x in b { s.push(x, &mut o); }
        o.iter().map(|m| hex(m)).collect()
    }
    #[test]
    fn splits_streams() {
        assert_eq!(split(&[0xf0, 0x41, 0xf8, 0x10, 0xf7]), ["F04110F7"]);
        assert_eq!(split(&[0xb0, 1, 2, 3, 4, 0xfe, 0xc0, 5, 6]), ["B00102", "B00304", "C005", "C006"]);
        assert_eq!(split(&[1, 2, 0xf7, 0xfa]), ["FA"]);
        assert_eq!(split(&[0xf0, 1, 0x90, 60, 100]), ["903C64"]);
    }
    #[test]
    fn hex_round_trip() {
        assert_eq!(unhex("f0 7E7f"), Some(vec![0xf0, 0x7e, 0x7f]));
        assert_eq!(unhex("F"), None);
        assert_eq!(hex(&[0, 255]), "00FF");
    }
}
