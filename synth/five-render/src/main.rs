//! `five-render`: renders a Five patch playing a note list to a WAV file, offline and
//! sample-accurately, for comparing against the spec's measurements.
//!
//! ```text
//! five-render PATCH NOTES -o out.wav [--sr 48000] [--tail 2] [--bits 32f|24|16] [--set id=value]...
//! ```
//!
//! PATCH is a patch JSON file, `init` for the default patch, or `spec-init` for the spec's
//! measurement init patch (spec/README.md: the default with master volume at 0 dB). Patch files
//! and `--set` take Five's ids or the reference's host ids (spec/parameters.md). NOTES is a file or an inline
//! string in the score format of `five_dsp::score` (text lines or JSON; notes by number or
//! name).

use five_dsp::score::Score;
use five_dsp::{P, Patch};
use std::process::ExitCode;

struct Args {
    patch: String,
    notes: String,
    out: String,
    sr: u32,
    tail: f64,
    bits: String,
    sets: Vec<(P, f32)>,
}

const USAGE: &str = "usage: five-render PATCH|init|spec-init NOTES -o out.wav [--sr 48000] [--tail 2] [--bits 32f|24|16] [--set id=value]...";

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
    Ok(Args { patch, notes, out: out.ok_or(USAGE)?, sr, tail, bits, sets })
}

fn run() -> Result<(), String> {
    let args = parse_args()?;
    let mut patch = if args.patch == "init" {
        Patch::default()
    } else if args.patch == "spec-init" {
        Patch { name: "Spec init".into(), params: five_dsp::Params::spec_init() }
    } else {
        let s = std::fs::read_to_string(&args.patch).map_err(|e| format!("{}: {e}", args.patch))?;
        Patch::from_json(&s).map_err(|e| format!("{}: {e}", args.patch))?
    };
    for (p, v) in &args.sets {
        patch.params.set(*p, *v);
    }
    let src = std::fs::read_to_string(&args.notes).unwrap_or_else(|_| args.notes.clone());
    let score = Score::parse(&src)?;
    let out = score.render(&patch.params, args.sr, args.tail)?;
    let sr = args.sr as f64;
    let total = out.len();

    let spec =
        |bits, fmt| hound::WavSpec { channels: 1, sample_rate: args.sr, bits_per_sample: bits, sample_format: fmt };
    let werr = |e: hound::Error| format!("{}: {e}", args.out);
    match args.bits.as_str() {
        "32f" | "32" => {
            let mut w = hound::WavWriter::create(&args.out, spec(32, hound::SampleFormat::Float)).map_err(werr)?;
            for s in &out {
                w.write_sample(*s).map_err(werr)?;
            }
            w.finalize().map_err(werr)?;
        }
        "24" | "16" => {
            let b: u16 = args.bits.parse().unwrap();
            let max = ((1i64 << (b - 1)) - 1) as f32;
            let mut w = hound::WavWriter::create(&args.out, spec(b, hound::SampleFormat::Int)).map_err(werr)?;
            for s in &out {
                w.write_sample((s.clamp(-1.0, 1.0) * max).round() as i32).map_err(werr)?;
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
