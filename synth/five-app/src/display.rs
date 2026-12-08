//! How each control's value reads on the panel.

use five_dsp::curves as c;
use five_dsp::{Kind, P};

fn hz(f: f32) -> String {
    if f >= 1000.0 {
        format!("{:.2} kHz", f / 1000.0)
    } else if f >= 100.0 {
        format!("{f:.0} Hz")
    } else if f >= 1.0 {
        format!("{f:.1} Hz")
    } else {
        format!("{f:.3} Hz")
    }
}

fn secs(s: f32) -> String {
    if s < 1.0 { format!("{:.0} ms", (s * 1000.0).max(1.0)) } else { format!("{s:.2} s") }
}

fn tenths(v: f32) -> String {
    format!("{:.1}", v * 10.0)
}

pub fn value(p: P, v: f32) -> String {
    if p.info().kind == Kind::Switch {
        return if v >= 0.5 { "On".into() } else { "Off".into() };
    }
    match p {
        P::FilterCutoff => hz(c::cutoff_hz(v)),
        P::LfoFreq => hz(c::lfo_hz(v)),
        P::FenvAttack | P::AenvAttack => secs(c::attack_s(v)),
        P::FenvDecay | P::AenvDecay => secs(c::decay_s(v)),
        P::FenvRelease | P::AenvRelease => secs(c::release_s(v)),
        P::FenvSustain | P::AenvSustain => format!("{:.2}", v),
        P::Glide => {
            let s = c::glide_s(v);
            if s <= 0.0 { "Off".into() } else { format!("{} /oct", secs(s)) }
        }
        P::OscAFreq | P::OscBFreq => format!("{:+} st", c::osc_semis(v) as i32),
        P::OscBFine => format!("{:+.0} ct", c::fine_semis(v) * 100.0),
        P::Tune => format!("{:.1} Hz", c::tune_hz(v)),
        P::OscAPw | P::OscBPw => {
            let d = c::pw_low(v) * 100.0;
            if d >= 99.95 { "Silent".into() } else { format!("{d:.1}%") }
        }
        P::Volume => format!("{:.1} dB", c::volume_db(v)),
        P::UnisonDetune => format!("{:.2}", c::detune_display(v)),
        P::BendRange => format!("±{} st", c::bend_semis(p.info().step(v))),
        P::DispPitch => format!("{:.2}", c::disp_pitch(v)),
        P::DispCutoff => format!("{:.2}", c::disp_cutoff(v)),
        P::DispPw | P::DispRes | P::DispEnv | P::DispMod | P::DispLevel => format!("{v:.2}"),
        P::WmodMix => format!("{:.0}% noise", v * 100.0),
        _ => tenths(v),
    }
}
