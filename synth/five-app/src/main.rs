//! Five: a polyphonic analog-style synthesizer.
//!
//! `cargo run -p five-app --release` opens the window and plays through the default audio output,
//! listening on every MIDI input. Headless: `five --snap panel.png [--scene brass]`.

mod display;
mod engine;
mod mcp;
mod presets;
#[cfg(test)]
mod tests;
mod ui;

use engine::{Audio, Midi, MidiUi};
use five_dsp::{Event, P, Patch};
use rune::{App as RuneApp, AppSpec, FileDialogOptions, Key, KeyEvent, Tx, Waker};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

pub struct App {
    pub patch: Patch,
    pub presets: Vec<Patch>,
    pub preset: usize,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub audio: Option<Audio>,
    pub midi: Option<Midi>,
    pub midi_rx: Option<mpsc::Receiver<MidiUi>>,
    pub status: String,
    /// Computer-keyboard octave shift.
    pub octave: i32,
    /// Computer keys held, and the note each started.
    pub held: Vec<(char, u8)>,
    /// How many sources hold each key down (pointer, computer keys, MIDI).
    pub lit: [u8; 128],
    pub pointer_note: Option<u8>,
    pub wheel: f32,
    pub bend: f32,
    pub meter: f32,
    /// Requests from the MCP server, and the notes it asked to play with when to release them.
    pub mcp_rx: Option<mpsc::Receiver<mcp::Request>>,
    pub mcp_offs: Vec<(f64, u8)>,
    pub clock: f64,
}

impl App {
    fn new() -> App {
        let presets = presets::factory();
        App {
            patch: presets[0].clone(),
            presets,
            preset: 0,
            path: None,
            dirty: false,
            audio: None,
            midi: None,
            midi_rx: None,
            status: "Audio off".into(),
            octave: 0,
            held: Vec::new(),
            lit: [0; 128],
            pointer_note: None,
            wheel: 0.0,
            bend: 0.0,
            meter: 0.0,
            mcp_rx: None,
            mcp_offs: Vec::new(),
            clock: 0.0,
        }
    }

    pub fn send(&mut self, e: Event) {
        if let Some(a) = &mut self.audio {
            a.send(e);
        }
    }

    pub fn set_param(&mut self, p: P, v: f32) {
        let v = p.info().sanitize(v);
        if self.patch.params.get(p) != v {
            self.patch.params.set(p, v);
            self.dirty = true;
            self.send(Event::Param { p, value: v });
        }
    }

    fn load(&mut self, patch: Patch) {
        self.patch = patch;
        self.dirty = false;
        for (i, &p) in P::ALL.iter().enumerate() {
            let value = self.patch.params.values[i];
            self.send(Event::Param { p, value });
        }
    }

    pub fn init_patch(&mut self) {
        self.path = None;
        self.load(Patch::default());
    }

    pub fn step_preset(&mut self, d: i32) {
        let n = self.presets.len() as i32;
        self.preset = (self.preset as i32 + d).rem_euclid(n) as usize;
        self.path = None;
        self.load(self.presets[self.preset].clone());
    }

    pub fn press(&mut self, note: u8, vel: u8) {
        self.lit[note as usize] = self.lit[note as usize].saturating_add(1);
        self.send(Event::NoteOn { note, vel });
    }

    pub fn release(&mut self, note: u8) {
        self.lit[note as usize] = self.lit[note as usize].saturating_sub(1);
        self.send(Event::NoteOff { note });
    }

    pub fn set_bend(&mut self, b: f32) {
        self.bend = b;
        self.send(Event::PitchBend(b));
    }

    pub fn set_wheel(&mut self, w: f32) {
        self.wheel = w;
        self.send(Event::ModWheel(w));
    }

    fn release_computer_keys(&mut self) {
        for (_, n) in std::mem::take(&mut self.held) {
            self.release(n);
        }
    }

    pub fn open_dialog(&mut self, tx: &mut Tx) {
        let o = FileDialogOptions { title: "Open Patch".into(), ..Default::default() }.filter("Five patch", &["json"]);
        tx.open_file(o, |s: &mut App, r, _| match r {
            Ok(Some(path)) => {
                match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| Patch::from_json(&t)) {
                    Ok(p) => {
                        s.load(p);
                        s.status = format!("Opened {}", path.display());
                        s.path = Some(path);
                    }
                    Err(e) => s.status = format!("Couldn't open: {e}"),
                }
            }
            Ok(None) => {}
            Err(e) => s.status = e.to_string(),
        });
    }

    pub fn save(&mut self, tx: &mut Tx) {
        match self.path.clone() {
            Some(p) => self.write_to(p),
            None => self.save_dialog(tx),
        }
    }

    pub fn save_dialog(&mut self, tx: &mut Tx) {
        let o = FileDialogOptions {
            title: "Save Patch".into(),
            file_name: Some(format!("{}.json", self.patch.name)),
            ..Default::default()
        }
        .filter("Five patch", &["json"]);
        tx.save_file(o, |s: &mut App, r, _| match r {
            Ok(Some(path)) => s.write_to(path),
            Ok(None) => {}
            Err(e) => s.status = e.to_string(),
        });
    }

    fn write_to(&mut self, path: PathBuf) {
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
            self.patch.name = stem.to_string();
        }
        match std::fs::write(&path, self.patch.to_json()) {
            Ok(()) => {
                self.dirty = false;
                self.status = format!("Saved {}", path.display());
                self.path = Some(path);
            }
            Err(e) => self.status = format!("Couldn't save: {e}"),
        }
    }

    fn connect_midi(&mut self, wake: Waker) {
        let Some(a) = &self.audio else { return };
        let (tx, rx) = mpsc::channel();
        match Midi::connect_all(a.midi_hub.clone(), tx, wake) {
            Ok(m) => {
                self.midi = Some(m);
                self.midi_rx = Some(rx);
            }
            Err(e) => eprintln!("five: MIDI unavailable: {e}"),
        }
        self.update_status();
    }

    fn snapshot(&self) -> mcp::Snapshot {
        mcp::Snapshot {
            patch: self.patch.clone(),
            dirty: self.dirty,
            status: self.status.clone(),
            sounding: (0..128u8).filter(|&n| self.lit[n as usize] > 0).collect(),
            factory: self.presets.iter().map(|p| p.name.clone()).collect(),
            factory_patches: self.presets.clone(),
        }
    }

    /// Applies what the MCP server asked for; true when anything on screen changed.
    fn serve_mcp(&mut self) -> bool {
        let Some(rx) = &self.mcp_rx else { return false };
        let reqs: Vec<mcp::Request> = rx.try_iter().collect();
        let mut changed = false;
        for r in reqs {
            match r.cmd {
                mcp::Cmd::Snapshot => {}
                mcp::Cmd::Set(list) => {
                    for (p, v) in list {
                        self.set_param(p, v);
                    }
                    changed = true;
                }
                mcp::Cmd::Load(p) => {
                    self.path = None;
                    self.load(p);
                    changed = true;
                }
                mcp::Cmd::Play { notes, vel, secs } => {
                    for n in notes {
                        self.press(n, vel);
                        self.mcp_offs.push((self.clock + secs as f64, n));
                    }
                    changed = true;
                }
                mcp::Cmd::StopAll => {
                    self.mcp_offs.clear();
                    self.held.clear();
                    self.lit = [0; 128];
                    self.send(Event::AllNotesOff);
                    changed = true;
                }
            }
            let _ = r.reply.send(self.snapshot());
        }
        changed
    }

    fn update_status(&mut self) {
        let audio = match &self.audio {
            Some(a) => format!("{} · {:.1} kHz", a.device, a.sample_rate as f32 / 1000.0),
            None => "Audio off".into(),
        };
        let midi = match &self.midi {
            Some(m) if m.ports.len() == 1 => format!("MIDI: {}", m.ports[0]),
            Some(m) if !m.ports.is_empty() => format!("MIDI: {} inputs", m.ports.len()),
            _ => "No MIDI input".into(),
        };
        self.status = format!("{audio}  ·  {midi}");
    }
}

/// Computer keys → semitones above C, two rows like a piano.
fn key_semitone(c: char) -> Option<i32> {
    "awsedftgyhujkolp;'".find(c).map(|i| i as i32)
}

fn on_key(s: &mut App, ev: &KeyEvent, tx: &mut Tx) -> bool {
    match &ev.key {
        Key::Command('s') if ev.mods.shift => {
            s.save_dialog(tx);
            true
        }
        Key::Command('s') => {
            s.save(tx);
            true
        }
        Key::Command('o') => {
            s.open_dialog(tx);
            true
        }
        Key::Text(t) if !ev.mods.cmd && !ev.mods.ctrl => {
            let Some(c) = t.chars().next().map(|c| c.to_ascii_lowercase()) else {
                return false;
            };
            if s.held.iter().any(|(h, _)| *h == c) {
                return true; // key repeat
            }
            match c {
                'z' => s.octave = (s.octave - 1).max(-3),
                'x' => s.octave = (s.octave + 1).min(3),
                _ => {
                    let Some(st) = key_semitone(c) else {
                        return false;
                    };
                    let n = (60 + 12 * s.octave + st).clamp(0, 127) as u8;
                    s.held.push((c, n));
                    s.press(n, 100);
                }
            }
            true
        }
        _ => false,
    }
}

fn on_key_up(s: &mut App, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    if let Key::Text(t) = &ev.key {
        if let Some(c) = t.chars().next().map(|c| c.to_ascii_lowercase()) {
            if let Some(i) = s.held.iter().position(|(h, _)| *h == c) {
                let (_, n) = s.held.remove(i);
                s.release(n);
                return true;
            }
        }
    }
    false
}

fn setup(s: &mut App, wake: Waker) {
    if rune::tooling::headless_run().is_some() {
        return;
    }
    match Audio::start(&s.patch.params) {
        Ok(a) => s.audio = Some(a),
        Err(e) => s.status = format!("Audio unavailable: {e}"),
    }
    s.connect_midi(wake.clone());
    eprintln!("five: {}", s.status);
    if std::env::var("FIVE_MCP").as_deref() != Ok("0") {
        let (tx, rx) = mpsc::channel();
        s.mcp_rx = Some(rx);
        std::thread::spawn(move || match mcp::start(tx, wake) {
            Ok(addrs) => eprintln!(
                "five: MCP server on {}",
                addrs.iter().map(|a| format!("http://{a}/mcp")).collect::<Vec<_>>().join(", ")
            ),
            Err(e) => eprintln!("five: MCP server not started: {e}"),
        });
    }
}

fn poll(s: &mut App, t: f64, tx: &mut Tx) -> bool {
    s.clock = t;
    let mut changed = s.serve_mcp();
    if !s.mcp_offs.is_empty() {
        let due: Vec<u8> = s.mcp_offs.iter().filter(|(at, _)| *at <= t).map(|(_, n)| *n).collect();
        s.mcp_offs.retain(|(at, _)| *at > t);
        for n in due {
            s.release(n);
            changed = true;
        }
        if let Some(next) = s.mcp_offs.iter().map(|(at, _)| *at).reduce(f64::min) {
            tx.wake_after(Duration::from_secs_f64((next - t).max(0.001)));
        }
    }
    if let Some(rx) = &s.midi_rx {
        let msgs: Vec<MidiUi> = rx.try_iter().collect();
        for m in msgs {
            changed = true;
            match m {
                MidiUi::Note(n, true) => s.lit[n as usize] = s.lit[n as usize].saturating_add(1),
                MidiUi::Note(n, false) => s.lit[n as usize] = s.lit[n as usize].saturating_sub(1),
                MidiUi::Wheel(w) => s.wheel = w,
                MidiUi::Bend(b) => s.bend = b,
            }
        }
    }
    if let Some(a) = &s.audio {
        let peak = a.take_peak();
        let m = peak.max(s.meter * 0.75);
        let m = if m < 1e-4 { 0.0 } else { m };
        if (m - s.meter).abs() > 1e-3 || (m == 0.0) != (s.meter == 0.0) {
            changed = true;
        }
        s.meter = m;
        if std::env::var_os("FIVE_DEBUG").is_some() {
            eprintln!("five: peak {peak:.5} voices {}", a.active_voices());
        }
        if m > 0.0 || a.active_voices() > 0 {
            tx.wake_after(Duration::from_millis(50));
        }
    }
    changed
}

fn main() {
    let spec = AppSpec::<App> {
        min_size: Some((1320.0, 660.0)),
        scenes: &[
            ("brass", |s| {
                s.preset = 1;
                s.patch = s.presets[1].clone();
            }),
            ("playing", |s| {
                s.patch = s.presets[3].clone();
                for n in [48, 55, 60, 64, 67] {
                    s.lit[n] = 1;
                }
                s.wheel = 0.4;
                s.bend = 0.3;
                s.meter = 0.3;
                s.status = "Built-in Output · 48.0 kHz  ·  MIDI: Keystation 49".into();
            }),
        ],
        setup: Some(setup),
        poll: Some(poll),
        on_key: Some(on_key),
        ..AppSpec::new("Five", (1350.0, 680.0), App::new, ui::view)
    };
    RuneApp::new(spec)
        .on_key_up_capture(on_key_up)
        .on_focus(|s: &mut App, focused, _| {
            if !focused {
                s.release_computer_keys();
            }
        })
        .run();
}
