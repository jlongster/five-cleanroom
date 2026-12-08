//! Audio out (cpal) and MIDI in (midir). The audio callback owns the `Synth` and reads events
//! from lock-free ring buffers: one written by the UI thread, one by the MIDI threads (which
//! share it behind a mutex that only they take, never the audio thread).

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use five_dsp::{Event, Synth};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

const RING: usize = 4096;

/// The audio thread's side: the synth, its event queues and a preallocated buffer.
struct Render {
    synth: Synth,
    ui_rx: rtrb::Consumer<Event>,
    midi_rx: rtrb::Consumer<Event>,
    scratch: Vec<f32>,
    channels: usize,
    peak: Arc<AtomicU32>,
    voices: Arc<AtomicUsize>,
}

impl Render {
    /// Renders `n` interleaved samples (at most the scratch size).
    fn fill(&mut self, n: usize) -> &[f32] {
        while let Ok(e) = self.ui_rx.pop() {
            self.synth.event(e);
        }
        while let Ok(e) = self.midi_rx.pop() {
            self.synth.event(e);
        }
        let n = n.min(self.scratch.len());
        self.synth
            .render_interleaved(&mut self.scratch[..n], self.channels);
        for x in self.scratch[..n].iter_mut() {
            *x = limit(*x);
        }
        let p = self.synth.take_peak();
        let old = f32::from_bits(self.peak.load(Ordering::Relaxed));
        self.peak.store(old.max(p).to_bits(), Ordering::Relaxed);
        self.voices
            .store(self.synth.active_voices(), Ordering::Relaxed);
        &self.scratch[..n]
    }
}

/// A soft knee above -2 dBFS so a full chord saturates instead of wrapping in the DAC.
#[inline]
fn limit(x: f32) -> f32 {
    const KNEE: f32 = 0.8;
    let a = x.abs();
    if a <= KNEE {
        x
    } else {
        let over = (a - KNEE) / (1.0 - KNEE);
        x.signum() * (KNEE + (1.0 - KNEE) * five_dsp::filter::soft_clip(over).min(1.0))
    }
}

/// What the UI hears from MIDI, to light keys and move the wheels.
#[derive(Clone, Copy, Debug)]
pub enum MidiUi {
    Note(u8, bool),
    Wheel(f32),
    Bend(f32),
}

pub struct Audio {
    _stream: cpal::Stream,
    ui: rtrb::Producer<Event>,
    pub midi_hub: Arc<Mutex<rtrb::Producer<Event>>>,
    peak: Arc<AtomicU32>,
    voices: Arc<AtomicUsize>,
    pub device: String,
    pub sample_rate: u32,
}

impl Audio {
    pub fn start(initial: &five_dsp::Params) -> Result<Audio, String> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or("no audio output device")?;
        let name = device
            .description()
            .map(|d| d.name().to_string())
            .unwrap_or_else(|_| "Output".into());
        let supported = device.default_output_config().map_err(|e| e.to_string())?;
        let format = supported.sample_format();
        let config: cpal::StreamConfig = supported.into();
        let sr = config.sample_rate;
        let channels = config.channels as usize;

        let (ui, ui_rx) = rtrb::RingBuffer::<Event>::new(RING);
        let (midi, midi_rx) = rtrb::RingBuffer::<Event>::new(RING);
        let peak = Arc::new(AtomicU32::new(0));
        let voices = Arc::new(AtomicUsize::new(0));
        let step = 2048 * channels.max(1);
        let mut synth = Synth::new(sr as f32);
        synth.set_params_now(initial);
        let mut r = Render {
            synth,
            ui_rx,
            midi_rx,
            scratch: vec![0.0; step],
            channels,
            peak: peak.clone(),
            voices: voices.clone(),
        };
        let err = |e| eprintln!("five: audio stream error: {e}");
        let stream = match format {
            cpal::SampleFormat::F32 => device.build_output_stream(
                config,
                move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    for chunk in data.chunks_mut(step) {
                        chunk.copy_from_slice(r.fill(chunk.len()));
                    }
                },
                err,
                None,
            ),
            cpal::SampleFormat::I16 => device.build_output_stream(
                config,
                move |data: &mut [i16], _: &cpal::OutputCallbackInfo| {
                    for chunk in data.chunks_mut(step) {
                        let n = chunk.len();
                        for (d, s) in chunk.iter_mut().zip(r.fill(n)) {
                            *d = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
                        }
                    }
                },
                err,
                None,
            ),
            f => return Err(format!("unsupported sample format {f}")),
        }
        .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Audio {
            _stream: stream,
            ui,
            midi_hub: Arc::new(Mutex::new(midi)),
            peak,
            voices,
            device: name,
            sample_rate: sr,
        })
    }

    pub fn send(&mut self, e: Event) {
        let _ = self.ui.push(e);
    }

    /// The loudest sample since the last call.
    pub fn take_peak(&self) -> f32 {
        f32::from_bits(self.peak.swap(0, Ordering::Relaxed))
    }

    pub fn active_voices(&self) -> usize {
        self.voices.load(Ordering::Relaxed)
    }
}

/// Turns a MIDI message into a synth event (and what the UI should show).
pub fn parse_midi(msg: &[u8]) -> Option<(Event, Option<MidiUi>)> {
    let status = *msg.first()?;
    let d1 = msg.get(1).copied().unwrap_or(0);
    let d2 = msg.get(2).copied().unwrap_or(0);
    Some(match status & 0xf0 {
        0x90 if d2 > 0 => (
            Event::NoteOn { note: d1, vel: d2 },
            Some(MidiUi::Note(d1, true)),
        ),
        0x80 | 0x90 => (Event::NoteOff { note: d1 }, Some(MidiUi::Note(d1, false))),
        0xb0 => match d1 {
            1 => (
                Event::ModWheel(d2 as f32 / 127.0),
                Some(MidiUi::Wheel(d2 as f32 / 127.0)),
            ),
            64 => (Event::Sustain(d2 >= 64), None),
            120 => (Event::AllSoundOff, None),
            123 => (Event::AllNotesOff, None),
            _ => return None,
        },
        0xe0 => {
            let v = ((d2 as i32) << 7 | d1 as i32) - 8192;
            let b = (v as f32 / 8192.0).clamp(-1.0, 1.0);
            (Event::PitchBend(b), Some(MidiUi::Bend(b)))
        }
        _ => return None,
    })
}

pub struct Midi {
    _conns: Vec<midir::MidiInputConnection<()>>,
    pub ports: Vec<String>,
}

impl Midi {
    /// Listens on every MIDI input there is.
    pub fn connect_all(
        hub: Arc<Mutex<rtrb::Producer<Event>>>,
        ui: mpsc::Sender<MidiUi>,
        wake: rune::Waker,
    ) -> Result<Midi, String> {
        let probe = midir::MidiInput::new("Five").map_err(|e| e.to_string())?;
        let ports = probe.ports();
        let mut conns = Vec::new();
        let mut names = Vec::new();
        for port in ports.iter() {
            let name = probe.port_name(port).unwrap_or_else(|_| "MIDI".into());
            let mut input = match midir::MidiInput::new("Five") {
                Ok(i) => i,
                Err(_) => continue,
            };
            input.ignore(midir::Ignore::All);
            let (hub, ui, wake) = (hub.clone(), ui.clone(), wake.clone());
            let cb = move |_t: u64, msg: &[u8], _: &mut ()| {
                if let Some((e, show)) = parse_midi(msg) {
                    if let Ok(mut h) = hub.lock() {
                        let _ = h.push(e);
                    }
                    if let Some(s) = show {
                        let _ = ui.send(s);
                        wake();
                    }
                }
            };
            if let Ok(c) = input.connect(port, "five-in", cb, ()) {
                conns.push(c);
                names.push(name);
            }
        }
        Ok(Midi {
            _conns: conns,
            ports: names,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_messages_five_uses() {
        assert!(matches!(
            parse_midi(&[0x90, 60, 100]),
            Some((Event::NoteOn { note: 60, vel: 100 }, _))
        ));
        assert!(matches!(
            parse_midi(&[0x90, 60, 0]),
            Some((Event::NoteOff { note: 60 }, _))
        ));
        assert!(matches!(
            parse_midi(&[0x83, 61, 0]),
            Some((Event::NoteOff { note: 61 }, _))
        ));
        assert!(matches!(parse_midi(&[0xe0, 0, 64]), Some((Event::PitchBend(b), _)) if b == 0.0));
        assert!(matches!(
            parse_midi(&[0xb0, 64, 127]),
            Some((Event::Sustain(true), _))
        ));
        assert!(parse_midi(&[0xf8]).is_none());
    }
}
