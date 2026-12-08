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

/// The control's value in its display units, as a number, and the unit.
pub fn number(p: P, v: f32) -> (f32, &'static str) {
    match p.info().kind {
        Kind::Switch => return (if v >= 0.5 { 1.0 } else { 0.0 }, "on/off"),
        _ => {}
    }
    match p {
        P::FilterCutoff => (c::cutoff_hz(v), "Hz"),
        P::LfoFreq => (c::lfo_hz(v), "Hz"),
        P::FenvAttack | P::AenvAttack => (c::attack_s(v), "s"),
        P::FenvDecay | P::AenvDecay => (c::decay_s(v), "s"),
        P::FenvRelease | P::AenvRelease => (c::release_s(v), "s"),
        P::FenvSustain | P::AenvSustain => (v, "level 0-1"),
        P::Glide => (c::glide_s(v), "s per octave"),
        P::OscAFreq | P::OscBFreq => (c::osc_semis(v), "semitones"),
        P::OscBFine => (c::fine_semis(v) * 100.0, "cents"),
        P::Tune => (c::tune_hz(v), "Hz (A4)"),
        P::OscAPw | P::OscBPw => (c::pw_low(v) * 100.0, "% low (100 = silent)"),
        P::Volume => (c::volume_db(v), "dB"),
        P::UnisonDetune => (c::detune_display(v), "0.5-10"),
        P::BendRange => (c::bend_semis(p.info().step(v)) as f32, "semitones"),
        P::DispPitch => (c::disp_pitch(v), "0-1"),
        P::DispCutoff => (c::disp_cutoff(v), "0-1"),
        P::DispPw | P::DispRes | P::DispEnv | P::DispMod | P::DispLevel => (v, "0-1"),
        P::WmodMix => (v * 100.0, "% noise"),
        _ => (v * 10.0, "0-10"),
    }
}

/// The knob position (0..1) that shows `target` in display units (every display rises with
/// the knob, so a bisection finds it); clamped to the control's range.
pub fn knob_for(p: P, target: f32) -> f32 {
    if p.info().kind == Kind::Switch {
        return if target >= 0.5 { 1.0 } else { 0.0 };
    }
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    if target <= number(p, 0.0).0 {
        return 0.0;
    }
    if target >= number(p, 1.0).0 {
        return 1.0;
    }
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if number(p, mid).0 < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    p.info().sanitize(0.5 * (lo + hi))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_units_invert() {
        for (p, d) in [(P::FilterCutoff, 1000.0f32), (P::AenvRelease, 0.5), (P::Volume, -6.0), (P::FilterRes, 6.5)] {
            let k = knob_for(p, d);
            assert!((number(p, k).0 - d).abs() / d.abs() < 1e-3, "{p:?}");
        }
        assert_eq!(c::osc_semis(knob_for(P::OscAFreq, 7.0)), 7.0);
    }
}
