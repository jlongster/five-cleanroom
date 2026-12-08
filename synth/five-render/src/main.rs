//! `five-render`: renders a Five patch playing a note list to a WAV file, offline and
//! sample-accurately, for comparing against the spec's measurements.
//!
//! ```text
//! five-render PATCH NOTES -o out.wav [--sr 48000] [--tail 2] [--bits 32f|24|16] [--set id=value]...
//! ```
//!
//! PATCH is a patch JSON file, or `init` for the default patch. NOTES is a file or an inline
//! string, either JSON or lines of text:
//!
//! ```text
//! # time  note  velocity  duration      (seconds)
//! 0.0     60    100       1.0
//! 0.5     param filter.cutoff 0.25      # a control change at 0.5 s
//! 1.0     wheel 0.8                     # also: bend -1..1, sustain 0|1
//! ```
//!
//! JSON: `{"notes": [{"t": 0, "note": 60, "vel": 100, "dur": 1}],
//!         "events": [{"t": 0.5, "param": "filter.cutoff", "value": 0.25}], "length": 3}`.

use five_dsp::{Event, P, Patch, Synth};
use serde::Deserialize;
use std::process::ExitCode;

#[derive(Deserialize, Default)]
struct NoteList {
    #[serde(default)]
    notes: Vec<Note>,
    #[serde(default)]
    events: Vec<Ctl>,
    #[serde(default)]
    length: Option<f64>,
}

#[derive(Deserialize)]
struct Note {
    t: f64,
    note: u8,
    #[serde(default = "default_vel")]
    vel: u8,
    dur: f64,
}

fn default_vel() -> u8 {
    100
}

#[derive(Deserialize)]
struct Ctl {
    t: f64,
    #[serde(default)]
    param: Option<String>,
    #[serde(default)]
    wheel: Option<f32>,
    #[serde(default)]
    bend: Option<f32>,
    #[serde(default)]
    sustain: Option<bool>,
    #[serde(default)]
    value: f32,
}

struct Args {
    patch: String,
    notes: String,
    out: String,
    sr: u32,
    tail: f64,
    bits: String,
    sets: Vec<(P, f32)>,
}

const USAGE: &str = "usage: five-render PATCH|init NOTES -o out.wav [--sr 48000] [--tail 2] [--bits 32f|24|16] [--set id=value]...";

fn parse_args() -> Result<Args, String> {
    let mut a = std::env::args().skip(1);
    let mut pos = Vec::new();
    let mut out = None;
    let (mut sr, mut tail, mut bits, mut sets) = (48000, 2.0, "32f".to_string(), Vec::new());
    while let Some(x) = a.next() {
        let mut val = || a.next().ok_or(format!("{x} needs a value"));
        match x.as_str() {
            "-o" | "--out" => out = Some(val()?),
            "--sr" => sr = val()?.parse().map_err(|e| format!("--sr: {e}"))?,
            "--tail" => tail = val()?.parse().map_err(|e| format!("--tail: {e}"))?,
            "--bits" => bits = val()?,
            "--set" => {
                let v = val()?;
                let (id, value) = v.split_once('=').ok_or("--set takes id=value")?;
                let p = P::from_id(id).ok_or(format!("unknown parameter {id}"))?;
                sets.push((p, value.parse().map_err(|e| format!("--set {id}: {e}"))?));
            }
            "-h" | "--help" => return Err(USAGE.into()),
            _ => pos.push(x),
        }
    }
    if pos.len() != 2 {
        return Err(USAGE.into());
    }
    let notes = pos.pop().unwrap();
    let patch = pos.pop().unwrap();
    Ok(Args {
        patch,
        notes,
        out: out.ok_or(USAGE)?,
        sr,
        tail,
        bits,
        sets,
    })
}

fn parse_text(s: &str) -> Result<NoteList, String> {
    let mut l = NoteList::default();
    for (i, line) in s.split(['\n', ';']).enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let w: Vec<&str> = line.split_whitespace().collect();
        let err = |m: &str| format!("note line {}: {m}: {line}", i + 1);
        let num = |j: usize| -> Result<f64, String> {
            w.get(j)
                .ok_or_else(|| err("too short"))?
                .parse::<f64>()
                .map_err(|e| err(&e.to_string()))
        };
        let t = num(0)?;
        match w.get(1).copied() {
            Some("param") => {
                let id = w.get(2).ok_or_else(|| err("param needs an id"))?;
                l.events.push(Ctl {
                    t,
                    param: Some(id.to_string()),
                    wheel: None,
                    bend: None,
                    sustain: None,
                    value: num(3)? as f32,
                })
            }
            Some("wheel") => l.events.push(Ctl {
                t,
                param: None,
                wheel: Some(num(2)? as f32),
                bend: None,
                sustain: None,
                value: 0.0,
            }),
            Some("bend") => l.events.push(Ctl {
                t,
                param: None,
                wheel: None,
                bend: Some(num(2)? as f32),
                sustain: None,
                value: 0.0,
            }),
            Some("sustain") => l.events.push(Ctl {
                t,
                param: None,
                wheel: None,
                bend: None,
                sustain: Some(num(2)? > 0.5),
                value: 0.0,
            }),
            Some("length") => l.length = Some(num(2)?),
            _ => l.notes.push(Note {
                t,
                note: num(1)? as u8,
                vel: num(2)? as u8,
                dur: num(3)?,
            }),
        }
    }
    Ok(l)
}

fn run() -> Result<(), String> {
    let args = parse_args()?;
    let mut patch = if args.patch == "init" {
        Patch::default()
    } else {
        let s = std::fs::read_to_string(&args.patch).map_err(|e| format!("{}: {e}", args.patch))?;
        Patch::from_json(&s).map_err(|e| format!("{}: {e}", args.patch))?
    };
    for (p, v) in &args.sets {
        patch.params.set(*p, *v);
    }
    let src = std::fs::read_to_string(&args.notes).unwrap_or_else(|_| args.notes.clone());
    let list: NoteList = if src.trim_start().starts_with('{') {
        serde_json::from_str(&src).map_err(|e| format!("notes: {e}"))?
    } else {
        parse_text(&src)?
    };

    let sr = args.sr as f64;
    let mut events: Vec<(u64, u8, Event)> = Vec::new();
    let at = |t: f64| (t.max(0.0) * sr).round() as u64;
    let mut end = 0.0f64;
    for n in &list.notes {
        // Order within a sample: offs before params before ons, so a repeated note retriggers.
        events.push((
            at(n.t),
            2,
            Event::NoteOn {
                note: n.note,
                vel: n.vel.max(1),
            },
        ));
        events.push((at(n.t + n.dur), 0, Event::NoteOff { note: n.note }));
        end = end.max(n.t + n.dur);
    }
    for c in &list.events {
        let e = if let Some(id) = &c.param {
            Event::Param {
                p: P::from_id(id).ok_or(format!("unknown parameter {id}"))?,
                value: c.value,
            }
        } else if let Some(w) = c.wheel {
            Event::ModWheel(w)
        } else if let Some(b) = c.bend {
            Event::PitchBend(b)
        } else if let Some(s) = c.sustain {
            Event::Sustain(s)
        } else {
            return Err(format!("event at {} does nothing", c.t));
        };
        events.push((at(c.t), 1, e));
        end = end.max(c.t);
    }
    events.sort_by_key(|e| (e.0, e.1));
    let total = at(list.length.unwrap_or(end + args.tail));

    let mut synth = Synth::new(args.sr as f32);
    synth.set_params_now(&patch.params);
    let mut out = vec![0.0f32; total as usize];
    let mut pos = 0u64;
    let mut next = events.iter().peekable();
    while pos < total {
        while let Some((t, _, e)) = next.peek() {
            if *t > pos {
                break;
            }
            synth.event(*e);
            next.next();
        }
        let stop = next.peek().map_or(total, |e| e.0.min(total));
        synth.render(&mut out[pos as usize..stop as usize]);
        pos = stop;
    }

    let spec = |bits, fmt| hound::WavSpec {
        channels: 1,
        sample_rate: args.sr,
        bits_per_sample: bits,
        sample_format: fmt,
    };
    let werr = |e: hound::Error| format!("{}: {e}", args.out);
    match args.bits.as_str() {
        "32f" | "32" => {
            let mut w = hound::WavWriter::create(&args.out, spec(32, hound::SampleFormat::Float))
                .map_err(werr)?;
            for s in &out {
                w.write_sample(*s).map_err(werr)?;
            }
            w.finalize().map_err(werr)?;
        }
        "24" | "16" => {
            let b: u16 = args.bits.parse().unwrap();
            let max = ((1i64 << (b - 1)) - 1) as f32;
            let mut w = hound::WavWriter::create(&args.out, spec(b, hound::SampleFormat::Int))
                .map_err(werr)?;
            for s in &out {
                w.write_sample((s.clamp(-1.0, 1.0) * max).round() as i32)
                    .map_err(werr)?;
            }
            w.finalize().map_err(werr)?;
        }
        b => return Err(format!("--bits {b}: use 32f, 24 or 16")),
    }
    let peak = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    eprintln!(
        "{}: {:.3} s, {} Hz, peak {:.1} dBFS",
        args.out,
        total as f64 / sr,
        args.sr,
        20.0 * peak.max(1e-9).log10()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("five-render: {e}");
            ExitCode::FAILURE
        }
    }
}
