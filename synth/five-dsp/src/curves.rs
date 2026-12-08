//! Knob position → physical value, fitted to the spec (spec/*.md). Every function takes the
//! host-normalized knob 0..1.

use crate::tables;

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

/// A 101-point knob table (knob 0, 0.01, …, 1), interpolated linearly or in log.
fn knob_table(t: &[f32; 101], k: f32, log: bool) -> f32 {
    let x = k.clamp(0.0, 1.0) * 100.0;
    let i = (x.floor() as usize).min(99);
    let f = x - i as f32;
    let (a, b) = (t[i], t[i + 1]);
    if log && a > 0.0 && b > 0.0 { (a.ln() + (b.ln() - a.ln()) * f).exp() } else { a + (b - a) * f }
}

// --- Oscillators (spec/oscillators.md) ---

/// Frequency knobs: 61 steps, -24 … +36 semitones.
pub fn osc_semis(k: f32) -> f32 {
    (k.clamp(0.0, 1.0) * 60.0).round() - 24.0
}
/// Osc B fine: cents = 120.24·(knob − 0.5).
pub fn fine_semis(k: f32) -> f32 {
    1.2024 * (k - 0.5)
}
/// Pulse-width knob → the fraction of the cycle the pulse is low after the reset (display/100).
pub fn pw_low(k: f32) -> f32 {
    (2.0 + 98.0 * k.clamp(0.0, 1.0)) / 100.0
}
/// Master tune knob → A4 in Hz.
pub fn tune_hz(k: f32) -> f32 {
    400.0 + 80.0 * k.clamp(0.0, 1.0)
}

/// Waveform peak amplitudes at level 10 (saw, pulse, triangle): the spec's ±0.61, ±0.3825,
/// ±0.465 are measured through the filter at resonance 0 (k = 0.03), so 3 % more here.
pub const SAW_AMP: f32 = 0.61 * 1.03;
pub const PULSE_AMP: f32 = 0.3825 * 1.03;
pub const TRI_AMP: f32 = 0.465 * 1.03;

/// Weights of each waveform when several are on: (saw, pulse, tri) multipliers.
pub fn combo_weights(saw: bool, pulse: bool, tri: bool) -> (f32, f32, f32) {
    match (saw, pulse, tri) {
        (true, true, false) => (0.755, 0.297, 0.0),
        (true, false, true) => (0.253, 0.0, 1.015),
        (false, true, true) => (0.0, 0.25, 1.0),
        (true, true, true) => (0.164, 0.073, 0.993),
        (s, p, t) => (s as u8 as f32, p as u8 as f32, t as u8 as f32),
    }
}

/// Osc B Lo-Freq mode: 32× slower.
pub const LOW_FREQ_SEMIS: f32 = 60.0;
/// The note osc B sits on with keyboard off (92.17 Hz measured, tracking error included).
pub const KBD_OFF_NOTE: f32 = 41.94;

/// Deterministic pitch-tracking error, cents, against the resulting pitch as a note number.
const TRACK_ERR: &[(f32, f32)] = &[
    (12.0, -0.73),
    (24.0, -0.45),
    (36.0, 0.17),
    (42.0, 0.64),
    (48.0, 1.29),
    (54.0, 2.13),
    (60.0, 3.19),
    (66.0, 4.45),
    (72.0, 5.77),
    (78.0, 6.88),
    (84.0, 7.22),
    (90.0, 6.00),
    (96.0, 2.70),
    (100.0, -0.29),
    (102.0, -1.71),
    (104.0, -2.87),
    (106.0, -3.68),
    (108.0, -4.23),
    (110.0, -5.17),
    (112.0, -8.25),
    (114.0, -15.8),
];
pub fn tracking_error_semis(note: f32) -> f32 {
    lerp_table(TRACK_ERR, note) * 0.01
}

// --- Mixer (spec/mixer.md) ---

/// Osc levels are linear amplitude.
pub fn mix_gain(k: f32) -> f32 {
    k.clamp(0.0, 1.0)
}
/// Noise level, dB re level 10 at display 0, 1, …, 10.
const NOISE_DB: [f32; 11] = [-200.0, -28.56, -21.79, -17.28, -13.96, -11.10, -8.45, -6.28, -3.94, -2.03, 0.0];
pub fn noise_gain(k: f32) -> f32 {
    if k <= 0.0 {
        return 0.0;
    }
    let x = k.clamp(0.0, 1.0) * 10.0;
    let i = (x.floor() as usize).min(9);
    let f = x - i as f32;
    let db = if i == 0 {
        // Below display 1, fall off as amplitude (no sudden −∞).
        return 10f32.powf(NOISE_DB[1] / 20.0) * f;
    } else {
        NOISE_DB[i] + (NOISE_DB[i + 1] - NOISE_DB[i]) * f
    };
    10f32.powf(db / 20.0)
}

// --- Filter (spec/filter.md) ---

/// Cutoff knob → Hz: 6.9·900^knob (the self-oscillation frequency).
pub fn cutoff_hz(k: f32) -> f32 {
    6.9 * 900f32.powf(k.clamp(0.0, 1.0))
}
/// Measured feedback k against the resonance display 0 … 6.5; above, self-oscillation.
const RES_K: &[(f32, f32)] = &[
    (0.0, 0.03),
    (0.5, 0.37),
    (1.0, 0.73),
    (1.5, 1.09),
    (2.0, 1.44),
    (2.5, 1.77),
    (3.0, 2.05),
    (3.5, 2.35),
    (4.0, 2.65),
    (4.5, 2.90),
    (5.0, 3.15),
    (5.5, 3.37),
    (6.0, 3.61),
    (6.5, 3.89),
    (6.85, 3.995),
];
/// The resonance display where self-oscillation starts.
pub const SELF_OSC_DISPLAY: f32 = 6.9;
/// Linear feedback for a resonance display below self-oscillation.
pub fn resonance_k(display: f32) -> f32 {
    lerp_table(RES_K, display.min(SELF_OSC_DISPLAY))
}
/// Self-oscillation RMS at the output against the resonance display.
pub const SELF_OSC_RMS: &[(f32, f32)] = &[
    (6.9, 0.08),
    (7.0, 0.162),
    (7.2, 0.252),
    (7.4, 0.317),
    (7.6, 0.371),
    (7.8, 0.417),
    (8.0, 0.458),
    (8.4, 0.530),
    (8.8, 0.592),
    (9.2, 0.646),
    (9.6, 0.695),
    (10.0, 0.740),
];
/// Self-oscillation can't follow the cutoff past about 9 kHz (filter.md "High cutoffs"): key-tracked
/// to a nominal 9.25 kHz it oscillates normally (0.74 RMS), at a nominal 13.1 kHz only at 9.0 kHz
/// and 0.51 RMS, through the envelope at a nominal 11.8 kHz at 0.54 RMS, and from 18 kHz it is
/// silent. The frequency it oscillates at, against the nominal cutoff:
pub const SELF_OSC_FREQ: &[(f32, f32)] = &[(0.0, 0.0), (9250.0, 9250.0), (13100.0, 9000.0), (100000.0, 9000.0)];
/// ...and its level relative to the normal self-oscillation level.
pub const SELF_OSC_FADE: &[(f32, f32)] = &[(9250.0, 1.0), (11800.0, 0.73), (13100.0, 0.69), (18000.0, 0.0)];
/// The output's fixed top-end roll-off is part of those measured levels at every cutoff, so above
/// 6.2 kHz the oscillator is made that much stronger to land on them.
pub fn self_osc_path_comp(f: f32) -> f32 {
    let f = f.max(6210.0);
    ((1.0 + (f / PATH_LPF_HZ).powi(2)) / (1.0 + (6210.0 / PATH_LPF_HZ).powi(2))).sqrt()
}

/// Octaves of cutoff per env-amount display unit at full envelope.
pub const ENV_OCT_PER_UNIT: f32 = 1.1135;
/// Key follow reference note (cutoff = knob Hz at this note).
pub const TRACK_REF_NOTE: f32 = 36.0;
/// The reference's high-cutoff response (spec/filter.md "High cutoffs", data/filter_hicut_fullres.csv,
/// data/filter_high_cutoff_resonance.csv) fits a ladder whose feedback lags by `FEEDBACK_DELAY_S`,
/// with its stage cutoff raised so the loop still oscillates at the nominal cutoff, and the
/// feedback scaled to that loop's threshold (0.57 dB rms over every Q6/Q9 case). The lag is
/// negligible at low cutoffs, where this is the ideal ladder.
pub const FEEDBACK_DELAY_S: f32 = 8.93e-6;
/// The fitted feedback scale against the nominal cutoff (1 where the k table was measured).
pub const FEEDBACK_K_MUL: &[(f32, f32)] =
    &[(500.0, 1.0), (1593.1, 0.975), (2238.5, 0.97), (3145.3, 0.96), (4419.6, 0.955), (6210.0, 0.945)];

/// The filter's shape at nominal cutoff `fc`: stage cutoff (Hz) and the feedback multiplier
/// that keeps the loop's self-oscillation threshold at k = 4.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilterShape {
    pub stage_hz: f32,
    /// tan(π/4 − π·fc·T/2): the nominal cutoff over the stage cutoff.
    pub t: f32,
    pub k_mul: f32,
}

pub fn filter_shape(fc: f32) -> FilterShape {
    // 4·atan(fc / stage) + 2π·fc·T = π  ⇒  stage = fc / tan(π/4 − π·fc·T/2).
    let half = (std::f32::consts::PI * fc * FEEDBACK_DELAY_S * 0.5).min(0.7);
    let t = (std::f32::consts::FRAC_PI_4 - half).tan();
    let inv_r2 = t * t;
    let threshold = (1.0 + inv_r2) * (1.0 + inv_r2);
    FilterShape { stage_hz: fc / t, t, k_mul: threshold / 4.0 }
}

// --- Envelopes (spec/envelopes.md) ---

pub fn attack_s(k: f32) -> f32 {
    knob_table(&tables::ATTACK_S, k, true)
}
pub fn decay_s(k: f32) -> f32 {
    knob_table(&tables::DECAY_S, k, true)
}
pub fn release_s(k: f32) -> f32 {
    knob_table(&tables::RELEASE_S, k, true)
}

// --- Modulation (spec/modulation.md) ---

pub fn lfo_hz(k: f32) -> f32 {
    knob_table(&tables::LFO_HZ, k, true)
}
/// LFO depths at full wheel, per unit of the (asymmetric) LFO signal: the triangle's positive
/// peak is 1, its negative peak −0.823.
pub const LFO_TRI_NEG: f32 = 0.823;
pub const WMOD_FREQ_SEMIS: f32 = 4.01;
pub const WMOD_FILTER_OCT: f32 = 4.29;
/// Positive LFO widens the low part (raises the PW display).
pub const WMOD_PW: f32 = 0.43;
/// Square and ramp peaks, in triangle-peak units (9.25 and 14.1 semitones).
pub const LFO_SQUARE_PEAK: f32 = 9.25 / 4.01;
pub const LFO_RAMP_PEAK: f32 = 14.1 / 4.01;
/// Noise as a wheel-mod source: its standard deviation in triangle-peak units.
pub const WMOD_NOISE_STD: f32 = 0.45;

/// Poly-Mod per display unit: filter env → pitch (st), PW (low fraction), cutoff (oct).
pub const PMOD_ENV_SEMIS: f32 = 3.663;
pub const PMOD_ENV_PW: f32 = 0.299;
pub const PMOD_ENV_OCT: f32 = 1.753;
/// Osc B → pitch (st), PW (low fraction), cutoff (oct, up / down), per unit of the triangle
/// (±1). Saw and pulse are unipolar sources (spec/modulation.md, Q8): saw 0 → 1.866 st and pulse
/// 0 / 1.208 st per unit, i.e. these multiples of the triangle's unit.
pub const PMOD_B_SEMIS: f32 = 0.707;
pub const PMOD_B_SAW: f32 = 1.866 / 0.707;
pub const PMOD_B_PULSE: f32 = 1.208 / 0.707;
pub const PMOD_B_PW: f32 = 0.058;
pub const PMOD_B_OCT_UP: f32 = 0.250;
pub const PMOD_B_OCT_DOWN: f32 = 0.224;

// --- Voices (spec/voices.md) ---

pub const VOICES: usize = 5;
/// Glide display: seconds per 12 semitones (constant rate).
pub fn glide_s(k: f32) -> f32 {
    knob_table(&tables::GLIDE_S, k, false)
}
/// Unison detune display 0.5 … 10.
pub fn detune_display(k: f32) -> f32 {
    0.5 + 9.5 * k.clamp(0.0, 1.0)
}
/// Unison offsets per detune display unit, cents, voice 0 … 4.
pub const UNISON_CENTS: [f32; 5] = [-7.1, -4.25, 0.0, 4.25, 7.1];
pub fn bend_semis(step: u32) -> f32 {
    (step + 1) as f32
}

/// Per-voice offsets at dispersion display 1.0 (spec/voices.md).
pub const DISP_PITCH_A_CENTS: [f32; 5] = [9.77, -15.47, 4.89, -17.91, 5.70];
pub const DISP_PITCH_B_CENTS: [f32; 5] = [0.0, 16.28, 9.77, -20.35, -4.07];
pub const DISP_CUTOFF_CENTS: [f32; 5] = [0.0, -61.7, 109.5, -87.4, 29.3];
/// High-fraction offsets (so low fraction moves the other way).
pub const DISP_PW_HIGH: [f32; 5] = [-0.088, 0.070, -0.097, 0.143, -0.086];
pub const DISP_LEVEL: [f32; 5] = [-0.221, 0.182, 0.0, 0.098, -0.201];
/// Envelope time factor offsets (measured on release to −20 dB).
pub const DISP_ENV: [f32; 5] = [0.0, -0.49, 0.137, 0.31, 0.109];
/// Resonance display offsets (inferred from the level change; rough).
pub const DISP_RES: [f32; 5] = [0.9, -0.7, -1.1, 0.3, 0.0];
pub const DISP_MOD: [f32; 5] = [0.0, 0.053, 0.017, -0.062, -0.036];

pub fn disp_pitch(k: f32) -> f32 {
    knob_table(&tables::DISP_PITCH, k, false)
}
pub fn disp_cutoff(k: f32) -> f32 {
    knob_table(&tables::DISP_CUTOFF, k, false)
}

// --- Output (spec/signal_flow.md) ---

/// Master volume knob → dB.
pub fn volume_db(k: f32) -> f32 {
    knob_table(&tables::VOLUME_DB, k, false)
}
pub fn volume_gain(k: f32) -> f32 {
    10f32.powf(volume_db(k) / 20.0)
}
/// Two DC-blocking high-passes after the VCA, and the fixed top-end roll-off.
pub const HPF1_HZ: f32 = 5.3;
pub const HPF2_HZ: f32 = 7.5;
pub const PATH_LPF_HZ: f32 = 17000.0;
/// Extra roll-off on the noise source only.
pub const NOISE_LPF_HZ: f32 = 14000.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_interpolate_and_clamp() {
        let t = &[(0.0, 1.0), (0.5, 3.0), (1.0, 5.0)];
        assert_eq!(lerp_table(t, -1.0), 1.0);
        assert_eq!(lerp_table(t, 0.25), 2.0);
        assert_eq!(lerp_table(t, 2.0), 5.0);
    }

    #[test]
    fn osc_knobs_step_in_semitones() {
        assert_eq!(osc_semis(0.0), -24.0);
        assert_eq!(osc_semis(0.4), 0.0);
        assert_eq!(osc_semis(1.0), 36.0);
    }
}
