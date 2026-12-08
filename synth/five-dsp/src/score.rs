//! Offline rendering of a "score": notes and control changes at times in seconds, rendered
//! sample-accurately. Shared by `five-render` and the app's MCP render tool.
//!
//! Text form, one item per line (or `;`):
//!
//! ```text
//! # time  note  velocity  duration      (seconds; notes as numbers or names: 60, C4, F#3, Bb2)
//! 0.0     60    100       1.0
//! 0.5     param filter.cutoff 0.25      # a control change at 0.5 s
//! 1.0     wheel 0.8                     # also: bend -1..1, sustain 0|1, length <secs>
//! ```
//!
//! JSON: `{"notes": [{"t": 0, "note": 60, "vel": 100, "dur": 1}],
//!         "events": [{"t": 0.5, "param": "filter.cutoff", "value": 0.25}], "length": 3}`.

use crate::{Event, P, Params, Synth};
use serde::Deserialize;

#[derive(Deserialize, Default, Clone, Debug)]
pub struct Score {
    #[serde(default)]
    pub notes: Vec<Note>,
    #[serde(default)]
    pub events: Vec<Ctl>,
    #[serde(default)]
    pub length: Option<f64>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Note {
    pub t: f64,
    #[serde(deserialize_with = "de_note")]
    pub note: u8,
    #[serde(default = "default_vel")]
    pub vel: u8,
    pub dur: f64,
}

fn default_vel() -> u8 {
    100
}

fn de_note<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u8, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum N {
        Num(f64),
        Name(String),
    }
    match N::deserialize(d)? {
        N::Num(n) => Ok(n.clamp(0.0, 127.0) as u8),
        N::Name(s) => note_number(&s).ok_or_else(|| serde::de::Error::custom(format!("not a note: {s}"))),
    }
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Ctl {
    pub t: f64,
    #[serde(default)]
    pub param: Option<String>,
    #[serde(default)]
    pub wheel: Option<f32>,
    #[serde(default)]
    pub bend: Option<f32>,
    #[serde(default)]
    pub sustain: Option<bool>,
    #[serde(default)]
    pub value: f32,
}

/// A note number from a number ("60") or a name ("C4", "F#3", "Bb2"; C4 = 60).
pub fn note_number(s: &str) -> Option<u8> {
    let s = s.trim();
    if let Ok(n) = s.parse::<f64>() {
        return (0.0..=127.0).contains(&n).then_some(n as u8);
    }
    let mut c = s.chars();
    let base = match c.next()?.to_ascii_uppercase() {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest: String = c.collect();
    let (acc, oct) = if let Some(r) = rest.strip_prefix('#').or_else(|| rest.strip_prefix('♯')) {
        (1, r)
    } else if let Some(r) = rest.strip_prefix('b').or_else(|| rest.strip_prefix('♭')) {
        (-1, r)
    } else {
        (0, rest.as_str())
    };
    let oct: i32 = oct.parse().ok()?;
    let n = (oct + 1) * 12 + base + acc;
    (0..=127).contains(&n).then_some(n as u8)
}

/// The name of a note number ("C4" for 60).
pub fn note_name(n: u8) -> String {
    const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    format!("{}{}", NAMES[n as usize % 12], n as i32 / 12 - 1)
}

impl Score {
    /// A chord: every note at once for `dur` seconds.
    pub fn chord(notes: &[u8], vel: u8, dur: f64) -> Score {
        Score { notes: notes.iter().map(|&note| Note { t: 0.0, note, vel, dur }).collect(), ..Default::default() }
    }

    /// Parses JSON (starting with `{`) or the text form.
    pub fn parse(src: &str) -> Result<Score, String> {
        if src.trim_start().starts_with('{') {
            serde_json::from_str(src).map_err(|e| format!("score: {e}"))
        } else {
            parse_text(src)
        }
    }

    /// When the last note ends or the last event happens.
    pub fn end(&self) -> f64 {
        let n = self.notes.iter().map(|n| n.t + n.dur).fold(0.0, f64::max);
        self.events.iter().map(|c| c.t).fold(n, f64::max)
    }

    /// Renders mono samples at `sr`, for the score's length or its end plus `tail` seconds.
    pub fn render(&self, params: &Params, sr: u32, tail: f64) -> Result<Vec<f32>, String> {
        let srf = sr as f64;
        let at = |t: f64| (t.max(0.0) * srf).round() as u64;
        let mut events: Vec<(u64, u8, Event)> = Vec::new();
        for n in &self.notes {
            // Within a sample: offs, then params, then ons, so a repeated note retriggers.
            events.push((at(n.t), 2, Event::NoteOn { note: n.note, vel: n.vel.max(1) }));
            events.push((at(n.t + n.dur), 0, Event::NoteOff { note: n.note }));
        }
        for c in &self.events {
            let e = if let Some(id) = &c.param {
                Event::Param { p: P::from_id(id).ok_or(format!("unknown parameter {id}"))?, value: c.value }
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
        }
        events.sort_by_key(|e| (e.0, e.1));
        let total = at(self.length.unwrap_or(self.end() + tail)).min(sr as u64 * 120);
        let mut synth = Synth::new(sr as f32);
        synth.set_params_now(params);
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
        Ok(out)
    }
}

fn parse_text(s: &str) -> Result<Score, String> {
    let mut l = Score::default();
    for (i, line) in s.split(['\n', ';']).enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let w: Vec<&str> = line.split_whitespace().collect();
        let err = |m: &str| format!("score line {}: {m}: {line}", i + 1);
        let num = |j: usize| -> Result<f64, String> {
            w.get(j).ok_or_else(|| err("too short"))?.parse::<f64>().map_err(|e| err(&e.to_string()))
        };
        let t = num(0)?;
        let ctl = Ctl { t, ..Default::default() };
        match w.get(1).copied() {
            Some("param") => {
                let id = w.get(2).ok_or_else(|| err("param needs an id"))?;
                l.events.push(Ctl { param: Some(id.to_string()), value: num(3)? as f32, ..ctl })
            }
            Some("wheel") => l.events.push(Ctl { wheel: Some(num(2)? as f32), ..ctl }),
            Some("bend") => l.events.push(Ctl { bend: Some(num(2)? as f32), ..ctl }),
            Some("sustain") => l.events.push(Ctl { sustain: Some(num(2)? > 0.5), ..ctl }),
            Some("length") => l.length = Some(num(2)?),
            Some(n) => {
                let note = note_number(n).ok_or_else(|| err("not a note"))?;
                l.notes.push(Note { t, note, vel: num(2)? as u8, dur: num(3)? })
            }
            None => return Err(err("too short")),
        }
    }
    Ok(l)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_names_round_trip() {
        assert_eq!(note_number("C4"), Some(60));
        assert_eq!(note_number("A4"), Some(69));
        assert_eq!(note_number("F#3"), Some(54));
        assert_eq!(note_number("Bb2"), Some(46));
        assert_eq!(note_number("64"), Some(64));
        assert_eq!(note_name(61), "C#4");
    }

    #[test]
    fn parses_text_and_json() {
        let a = Score::parse("0 C4 100 1; 0.5 param filter.cutoff 0.3; 1 wheel 0.5").unwrap();
        assert_eq!(a.notes.len(), 1);
        assert_eq!(a.events.len(), 2);
        let b = Score::parse(r#"{"notes": [{"t": 0, "note": "E4", "dur": 1}]}"#).unwrap();
        assert_eq!(b.notes[0].note, 64);
        let x = Score::chord(&[60, 64], 100, 0.5).render(&Params::default(), 48000, 0.5).unwrap();
        assert_eq!(x.len(), 48000);
    }
}
