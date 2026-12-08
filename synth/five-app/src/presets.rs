//! Five's factory patches, written for this instrument.

use five_dsp::{P, Params, Patch};

fn patch(name: &str, set: &[(P, f32)]) -> Patch {
    let mut params = Params::default();
    // A little analog spread in every factory sound.
    for (p, v) in [
        (P::DispPitch, 0.12),
        (P::DispPw, 0.07),
        (P::DispCutoff, 0.05),
        (P::DispRes, 0.1),
        (P::DispEnv, 0.06),
        (P::DispMod, 0.1),
        (P::DispLevel, 0.1),
    ] {
        params.set(p, v);
    }
    for &(p, v) in set {
        params.set(p, v);
    }
    Patch { name: name.into(), params }
}

/// Osc frequency knob for a semitone offset.
fn st(s: f32) -> f32 {
    (s + 24.0) / 60.0
}

pub fn factory() -> Vec<Patch> {
    use P::*;
    vec![
        Patch::default(),
        patch(
            "Warm Brass",
            &[
                (OscBSaw, 1.0),
                (OscBFine, 0.556),
                (MixOscB, 0.85),
                (FilterCutoff, 0.58),
                (FilterRes, 0.1),
                (FilterEnvAmt, 0.42),
                (FilterKbd, 1.0),
                (FenvAttack, 0.36),
                (FenvDecay, 0.5),
                (FenvSustain, 0.45),
                (FenvRelease, 0.45),
                (AenvAttack, 0.3),
                (AenvDecay, 0.5),
                (AenvSustain, 0.85),
                (AenvRelease, 0.45),
            ],
        ),
        patch(
            "Glass Strings",
            &[
                (OscASaw, 0.0),
                (OscAPulse, 1.0),
                (OscAPw, 0.3),
                (OscBSaw, 1.0),
                (OscBFine, 0.56),
                (MixOscA, 0.8),
                (MixOscB, 0.8),
                (FilterCutoff, 0.76),
                (FilterEnvAmt, 0.12),
                (FilterKbd, 1.0),
                (FenvAttack, 0.55),
                (FenvSustain, 0.6),
                (FenvRelease, 0.6),
                (AenvAttack, 0.52),
                (AenvSustain, 1.0),
                (AenvRelease, 0.6),
                (WmodPwA, 1.0),
                (LfoFreq, 0.4),
                (DispPitch, 0.3),
            ],
        ),
        patch(
            "Sync Lead",
            &[
                (OscASync, 1.0),
                (OscAFreq, st(19.0)),
                (OscBPulse, 1.0),
                (PmodFenv, 0.4),
                (PmodFreqA, 1.0),
                (FilterCutoff, 0.8),
                (FilterKbd, 1.0),
                (FilterRes, 0.2),
                (FenvDecay, 0.5),
                (FenvSustain, 0.2),
                (FenvRelease, 0.4),
                (AenvSustain, 1.0),
                (AenvRelease, 0.4),
                (Unison, 1.0),
                (UnisonDetune, 0.1),
                (Glide, 0.4),
                (Legato, 1.0),
                (WmodFreqA, 1.0),
                (WmodFreqB, 1.0),
            ],
        ),
        patch(
            "Round Bass",
            &[
                (OscBPulse, 1.0),
                (OscBFreq, st(-12.0)),
                (OscBFine, 0.48),
                (MixOscB, 0.7),
                (FilterCutoff, 0.45),
                (FilterRes, 0.3),
                (FilterEnvAmt, 0.42),
                (FilterKbd, 1.0),
                (FenvDecay, 0.42),
                (FenvSustain, 0.0),
                (FenvRelease, 0.3),
                (AenvDecay, 0.5),
                (AenvSustain, 0.8),
                (AenvRelease, 0.3),
            ],
        ),
        patch(
            "Poly-Mod Bell",
            &[
                (OscASaw, 0.0),
                (OscAPulse, 1.0),
                (OscAPw, 0.48 / 0.98),
                (OscAFreq, st(12.0)),
                (OscBTri, 1.0),
                (OscBFreq, st(19.0)),
                (PmodOscB, 0.3),
                (PmodFreqA, 1.0),
                (FilterCutoff, 0.8),
                (FilterKbd, 1.0),
                (FilterEnvAmt, 0.2),
                (FenvDecay, 0.62),
                (FenvSustain, 0.0),
                (FenvRelease, 0.6),
                (AenvDecay, 0.68),
                (AenvSustain, 0.0),
                (AenvRelease, 0.62),
            ],
        ),
        patch(
            "Wind Sweep",
            &[
                (MixOscA, 0.0),
                (MixNoise, 1.0),
                (FilterCutoff, 0.6),
                (FilterRes, 0.62),
                (OscBTri, 1.0),
                (OscBLowFreq, 1.0),
                (OscBKbd, 0.0),
                (OscBFreq, st(-12.0)),
                (PmodOscB, 0.6),
                (PmodFilter, 1.0),
                (AenvAttack, 0.6),
                (AenvSustain, 1.0),
                (AenvRelease, 0.7),
            ],
        ),
        patch(
            "Whistle",
            &[
                (MixOscA, 0.0),
                (FilterRes, 0.8),
                (FilterCutoff, 0.55),
                (FilterKbd, 1.0),
                (AenvAttack, 0.35),
                (AenvSustain, 0.8),
                (AenvRelease, 0.5),
                (Glide, 0.3),
            ],
        ),
    ]
}
