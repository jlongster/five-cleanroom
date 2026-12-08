//! Knob position → physical value. Every mapping is a table of (position, value) points,
//! interpolated linearly or in the log domain, so it can be fitted to measured numbers.
//!
//! Until the spec's tables land these are first guesses from the 1978 hardware's published
//! ranges; `STATUS.md` says which curves come from the spec.

/// Piecewise-linear interpolation over `(x, y)` points sorted by `x`; clamps outside.
pub fn lerp_table(t: &[(f32, f32)], x: f32) -> f32 {
    let n = t.len();
    if x <= t[0].0 {
        return t[0].1;
    }
    if x >= t[n - 1].0 {
        return t[n - 1].1;
    }
    let mut i = 1;
    while i < n - 1 && t[i].0 < x {
        i += 1;
    }
    let (x0, y0) = t[i - 1];
    let (x1, y1) = t[i];
    let f = if x1 > x0 { (x - x0) / (x1 - x0) } else { 0.0 };
    y0 + (y1 - y0) * f
}

/// Interpolation of positive values in the log domain (exponential between points).
pub fn log_table(t: &[(f32, f32)], x: f32) -> f32 {
    let n = t.len();
    if x <= t[0].0 {
        return t[0].1;
    }
    if x >= t[n - 1].0 {
        return t[n - 1].1;
    }
    let mut i = 1;
    while i < n - 1 && t[i].0 < x {
        i += 1;
    }
    let (x0, y0) = t[i - 1];
    let (x1, y1) = t[i];
    let f = if x1 > x0 { (x - x0) / (x1 - x0) } else { 0.0 };
    (y0.ln() + (y1.ln() - y0.ln()) * f).exp()
}

/// Filter cutoff knob → Hz, before keyboard tracking (at the tracking reference note).
pub const CUTOFF_HZ: &[(f32, f32)] = &[(0.0, 20.0), (1.0, 20480.0)];
/// Resonance knob → ladder feedback gain (4 = self-oscillation threshold).
pub const RESONANCE_K: &[(f32, f32)] = &[(0.0, 0.0), (0.85, 3.9), (1.0, 4.4)];
/// Filter env amount knob → octaves of cutoff sweep at full envelope.
pub const FILTER_ENV_OCT: &[(f32, f32)] = &[(0.0, 0.0), (1.0, 8.0)];
/// Filter velocity knob → octaves added at full velocity.
pub const FILTER_VEL_OCT: &[(f32, f32)] = &[(0.0, 0.0), (1.0, 4.0)];

/// Envelope knobs → seconds. Attack: 0 → 100 %. Decay and release: the time to fall 90 % of
/// the way to their target (see `env`).
pub const ATTACK_S: &[(f32, f32)] = &[(0.0, 0.001), (1.0, 10.0)];
pub const DECAY_S: &[(f32, f32)] = &[(0.0, 0.002), (1.0, 15.0)];
pub const RELEASE_S: &[(f32, f32)] = &[(0.0, 0.002), (1.0, 15.0)];
/// Release time when the panel's Release switch is off.
pub const RELEASE_OFF_S: f32 = 0.004;

/// LFO rate knob → Hz.
pub const LFO_HZ: &[(f32, f32)] = &[(0.0, 0.05), (1.0, 25.0)];
/// Glide knob → seconds for a one-octave move to get 90 % of the way.
pub const GLIDE_S: &[(f32, f32)] = &[(0.0, 0.0), (0.01, 0.003), (1.0, 4.0)];

/// Oscillator frequency knobs → semitones above the base pitch (stepped to semitones).
pub const OSC_SEMIS: f32 = 48.0;
/// Osc B fine → ± semitones.
pub const FINE_SEMIS: f32 = 1.0;
/// Pulse-width knob → duty cycle (0.5 is square).
pub const PW_DUTY: &[(f32, f32)] = &[(0.0, 0.02), (0.5, 0.5), (1.0, 0.98)];
/// Osc B low-frequency mode: semitones subtracted.
pub const LOW_FREQ_SEMIS: f32 = 60.0;
/// The note osc B sits on when it doesn't follow the keyboard.
pub const KBD_OFF_NOTE: f32 = 48.0;
/// Keyboard tracking reference note (the cutoff knob's Hz hold at this note).
pub const TRACK_REF_NOTE: f32 = 60.0;

/// Mixer knob → linear gain.
pub const MIX_GAIN: &[(f32, f32)] = &[(0.0, 0.0), (1.0, 1.0)];
pub const MIX_CURVE: f32 = 2.0;

/// Poly-mod depths at full knob: osc A pitch (semitones), osc A width (duty), cutoff (octaves),
/// for a full-scale source (envelope at 1, osc B at ±1).
pub const PMOD_FREQ_SEMIS: f32 = 48.0;
pub const PMOD_PW: f32 = 0.48;
pub const PMOD_FILTER_OCT: f32 = 6.0;

/// Wheel-mod depths at full wheel: pitch (semitones), width (duty), cutoff (octaves).
pub const WMOD_FREQ_SEMIS: f32 = 12.0;
pub const WMOD_PW: f32 = 0.45;
pub const WMOD_FILTER_OCT: f32 = 4.0;

/// Unison detune knob → spread in cents between the outermost voices.
pub const UNISON_DETUNE_CENTS: &[(f32, f32)] = &[(0.0, 0.0), (1.0, 50.0)];
/// Vintage knob → per-voice spread: pitch (cents), cutoff (octaves), envelope times (fraction).
pub const VINTAGE_CENTS: f32 = 8.0;
pub const VINTAGE_CUTOFF_OCT: f32 = 0.15;
pub const VINTAGE_ENV: f32 = 0.08;
/// Master tune → ± semitones.
pub const TUNE_SEMIS: f32 = 1.0;
/// Volume knob → dB (bottom is silence).
pub const VOLUME_DB: &[(f32, f32)] = &[(0.0, -60.0), (0.5, -14.0), (1.0, 0.0)];

pub fn cutoff_hz(k: f32) -> f32 {
    log_table(CUTOFF_HZ, k)
}
pub fn resonance_k(k: f32) -> f32 {
    lerp_table(RESONANCE_K, k)
}
pub fn attack_s(k: f32) -> f32 {
    log_table(ATTACK_S, k)
}
pub fn decay_s(k: f32) -> f32 {
    log_table(DECAY_S, k)
}
pub fn release_s(k: f32) -> f32 {
    log_table(RELEASE_S, k)
}
pub fn lfo_hz(k: f32) -> f32 {
    log_table(LFO_HZ, k)
}
pub fn glide_s(k: f32) -> f32 {
    if k <= 0.0 {
        0.0
    } else {
        log_table(&GLIDE_S[1..], k)
    }
}
pub fn osc_semis(k: f32) -> f32 {
    (k.clamp(0.0, 1.0) * OSC_SEMIS).round()
}
pub fn fine_semis(k: f32) -> f32 {
    (k * 2.0 - 1.0) * FINE_SEMIS
}
pub fn pw_duty(k: f32) -> f32 {
    lerp_table(PW_DUTY, k)
}
pub fn mix_gain(k: f32) -> f32 {
    lerp_table(MIX_GAIN, k.powf(MIX_CURVE))
}
pub fn volume_gain(k: f32) -> f32 {
    if k <= 0.0 {
        0.0
    } else {
        10f32.powf(lerp_table(VOLUME_DB, k) / 20.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_interpolate_and_clamp() {
        let t = &[(0.0, 1.0), (0.5, 3.0), (1.0, 5.0)];
        assert_eq!(lerp_table(t, -1.0), 1.0);
        assert_eq!(lerp_table(t, 0.25), 2.0);
        assert_eq!(lerp_table(t, 2.0), 5.0);
        let l = &[(0.0, 10.0), (1.0, 1000.0)];
        assert!((log_table(l, 0.5) - 100.0).abs() < 1e-2);
    }

    #[test]
    fn osc_knobs_step_in_semitones() {
        assert_eq!(osc_semis(0.0), 0.0);
        assert_eq!(osc_semis(1.0), 48.0);
        assert_eq!(osc_semis(0.25 + 0.001), 12.0);
    }
}
