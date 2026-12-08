//! How each control's value reads on the panel.

use five_dsp::curves as c;
use five_dsp::{Kind, P};

fn hz(f: f32) -> String {
    if f >= 1000.0 {
        format!("{:.1} kHz", f / 1000.0)
    } else if f >= 10.0 {
        format!("{f:.0} Hz")
    } else {
        format!("{f:.2} Hz")
    }
}

fn secs(s: f32) -> String {
    if s < 1.0 {
        format!("{:.0} ms", s * 1000.0)
    } else {
        format!("{s:.2} s")
    }
}

fn pct(v: f32) -> String {
    format!("{:.0}%", v * 100.0)
}

pub fn value(p: P, v: f32) -> String {
    match p.info().kind {
        Kind::Switch => return if v >= 0.5 { "On".into() } else { "Off".into() },
        Kind::Choice(labels) => {
            return labels
                .get(v.round() as usize)
                .copied()
                .unwrap_or("?")
                .into();
        }
        _ => {}
    }
    match p {
        P::FilterCutoff => hz(c::cutoff_hz(v)),
        P::LfoFreq => hz(c::lfo_hz(v)),
        P::FenvAttack | P::AenvAttack => secs(c::attack_s(v)),
        P::FenvDecay | P::AenvDecay => secs(c::decay_s(v)),
        P::FenvRelease | P::AenvRelease => secs(c::release_s(v)),
        P::Glide => {
            if v <= 0.0 {
                "Off".into()
            } else {
                secs(c::glide_s(v))
            }
        }
        P::OscAFreq | P::OscBFreq => {
            let st = c::osc_semis(v) as i32;
            let names = [
                "C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B",
            ];
            format!("+{st} st · {}", names[(st % 12) as usize])
        }
        P::OscBFine => format!("{:+.0} ct", c::fine_semis(v) * 100.0),
        P::Tune => format!("{:+.0} ct", (v * 2.0 - 1.0) * c::TUNE_SEMIS * 100.0),
        P::OscAPw | P::OscBPw => format!("{:.0}%", c::pw_duty(v) * 100.0),
        P::Volume => {
            if v <= 0.0 {
                "-∞ dB".into()
            } else {
                format!("{:.1} dB", 20.0 * c::volume_gain(v).log10())
            }
        }
        P::UnisonDetune => format!("{:.0} ct", c::lerp_table(c::UNISON_DETUNE_CENTS, v)),
        _ => pct(v),
    }
}
