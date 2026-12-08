//! The parameter table: every control on the panel, its id (used in patch JSON), its section,
//! its kind and its default. Values are stored as the control's position: knobs 0..=1, switches
//! 0 or 1, choices their index. `curves` turns positions into physical units.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    PolyMod,
    Lfo,
    WheelMod,
    OscA,
    OscB,
    Mixer,
    Filter,
    FilterEnv,
    AmpEnv,
    Voices,
    Vintage,
    Master,
}

impl Section {
    pub const ALL: &'static [Section] = &[
        Section::PolyMod,
        Section::Lfo,
        Section::WheelMod,
        Section::OscA,
        Section::OscB,
        Section::Mixer,
        Section::Filter,
        Section::FilterEnv,
        Section::AmpEnv,
        Section::Voices,
        Section::Vintage,
        Section::Master,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Section::PolyMod => "Poly-Mod",
            Section::Lfo => "LFO",
            Section::WheelMod => "Wheel",
            Section::OscA => "Osc A",
            Section::OscB => "Osc B",
            Section::Mixer => "Mixer",
            Section::Filter => "Filter",
            Section::FilterEnv => "Filter Env",
            Section::AmpEnv => "Amp Env",
            Section::Voices => "Voices",
            Section::Vintage => "Vintage",
            Section::Master => "Master",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// A continuous knob, 0..=1.
    Knob,
    /// A knob centred on zero (drawn from the middle), still stored 0..=1.
    Bipolar,
    /// A knob with `n` detents: step i sits at i/(n-1).
    Stepped(u32),
    /// An on/off switch, 0 or 1.
    Switch,
}

#[derive(Clone, Copy, Debug)]
pub struct ParamInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub section: Section,
    pub kind: Kind,
    pub default: f32,
}

impl ParamInfo {
    /// Clamps (and for stepped controls and switches rounds) a stored value.
    pub fn sanitize(&self, v: f32) -> f32 {
        let v = if v.is_finite() { v.clamp(0.0, 1.0) } else { self.default };
        match self.kind {
            Kind::Knob | Kind::Bipolar => v,
            Kind::Switch => {
                if v >= 0.5 {
                    1.0
                } else {
                    0.0
                }
            }
            Kind::Stepped(n) => {
                let m = (n.max(2) - 1) as f32;
                (v * m).round() / m
            }
        }
    }

    /// The step index of a stepped control.
    pub fn step(&self, v: f32) -> u32 {
        match self.kind {
            Kind::Stepped(n) => (v.clamp(0.0, 1.0) * (n.max(2) - 1) as f32).round() as u32,
            _ => (v >= 0.5) as u32,
        }
    }
}

macro_rules! params {
    ($($v:ident = $id:literal, $alias:literal, $name:literal, $sec:ident, $kind:expr, $def:expr;)*) => {
        /// A parameter, by its index into [`PARAMS`].
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum P { $($v),* }

        pub const PARAMS: &[ParamInfo] = &[
            $(ParamInfo { id: $id, name: $name, section: Section::$sec, kind: $kind, default: $def }),*
        ];

        /// The reference instrument's host id for each parameter (spec/parameters.md), so patches
        /// and renders can be written with either. Values mean the same knob position.
        pub const REFERENCE_IDS: &[&str] = &[$($alias),*];

        impl P {
            pub const ALL: &'static [P] = &[$(P::$v),*];
        }
    };
}

// Defaults are the spec's measurement init patch (spec/README.md), except master volume.
params! {
    // Poly-Mod: per-voice sources (filter envelope, osc B) to osc A pitch, osc A width, cutoff.
    PmodFenv = "pmod.filter_env", "filter_envelope", "Filter Env", PolyMod, Kind::Knob, 0.0;
    PmodOscB = "pmod.osc_b", "osc_2", "Osc B", PolyMod, Kind::Knob, 0.0;
    PmodFreqA = "pmod.freq_a", "freq_1", "Freq A", PolyMod, Kind::Switch, 0.0;
    PmodPwA = "pmod.pw_a", "pulse_width_1", "PW A", PolyMod, Kind::Switch, 0.0;
    PmodFilter = "pmod.filter", "filter_cutoff", "Filter", PolyMod, Kind::Switch, 0.0;
    // LFO: one for all voices, free-running.
    LfoFreq = "lfo.rate", "lfo_rate_unsynced_hz", "Rate", Lfo, Kind::Knob, 0.7;
    LfoSaw = "lfo.ramp", "lfo_ramp", "Ramp", Lfo, Kind::Switch, 0.0;
    LfoTri = "lfo.tri", "lfo_triangle", "Triangle", Lfo, Kind::Switch, 1.0;
    LfoSquare = "lfo.square", "lfo_square", "Square", Lfo, Kind::Switch, 0.0;
    // Wheel-Mod: LFO/noise blend, scaled by the mod wheel, to destinations.
    WmodMix = "wmod.mix", "lfo_modwheel_modulation_source", "LFO / Noise", WheelMod, Kind::Knob, 0.0;
    WmodFreqA = "wmod.freq_a", "mw_lfo_vco_1_frequency_modulation", "Freq A", WheelMod, Kind::Switch, 0.0;
    WmodFreqB = "wmod.freq_b", "mw_lfo_vco_2_frequency_modulation", "Freq B", WheelMod, Kind::Switch, 0.0;
    WmodPwA = "wmod.pw_a", "mw_lfo_vco_1_pulse_width_modulation", "PW A", WheelMod, Kind::Switch, 0.0;
    WmodPwB = "wmod.pw_b", "mw_lfo_vco_2_pulse_width_modulation", "PW B", WheelMod, Kind::Switch, 0.0;
    WmodFilter = "wmod.filter", "filter_lfo_modulation", "Filter", WheelMod, Kind::Switch, 0.0;
    // Oscillator A.
    OscAFreq = "osc_a.freq", "vco_1_frequency_semitones", "Frequency", OscA, Kind::Stepped(61), 0.4;
    OscASaw = "osc_a.saw", "sawon1", "Saw", OscA, Kind::Switch, 1.0;
    OscAPulse = "osc_a.pulse", "vco_1_square", "Pulse", OscA, Kind::Switch, 0.0;
    OscAPw = "osc_a.pw", "vco_1_pulse_width", "Width", OscA, Kind::Knob, 0.495;
    OscASync = "osc_a.sync", "vco_1_sync", "Sync", OscA, Kind::Switch, 0.0;
    // Oscillator B.
    OscBFreq = "osc_b.freq", "vco_2_frequency_semitones", "Frequency", OscB, Kind::Stepped(61), 0.4;
    OscBFine = "osc_b.fine", "vco_2_fine_tune_cents", "Fine", OscB, Kind::Bipolar, 0.5;
    OscBSaw = "osc_b.saw", "vco_2_saw", "Saw", OscB, Kind::Switch, 0.0;
    OscBTri = "osc_b.tri", "vco_2_triangle", "Triangle", OscB, Kind::Switch, 0.0;
    OscBPulse = "osc_b.pulse", "vco_2_square", "Pulse", OscB, Kind::Switch, 0.0;
    OscBPw = "osc_b.pw", "vco_2_pulse_width", "Width", OscB, Kind::Knob, 0.495;
    OscBLowFreq = "osc_b.low_freq", "vco_2_lfo_mode", "Lo Freq", OscB, Kind::Switch, 0.0;
    OscBKbd = "osc_b.kbd", "vco_2_key_follow", "Keyboard", OscB, Kind::Switch, 1.0;
    // Mixer.
    MixOscA = "mix.osc_a", "vco_1_level", "Osc A", Mixer, Kind::Knob, 1.0;
    MixOscB = "mix.osc_b", "vco_2_level", "Osc B", Mixer, Kind::Knob, 0.0;
    MixNoise = "mix.noise", "noise_level", "Noise", Mixer, Kind::Knob, 0.0;
    // Filter: 4-pole low-pass.
    FilterCutoff = "filter.cutoff", "filter_frequency_hz", "Cutoff", Filter, Kind::Knob, 1.0;
    FilterRes = "filter.resonance", "filter_resonance", "Resonance", Filter, Kind::Knob, 0.0;
    FilterEnvAmt = "filter.env_amount", "filter_envelope_modulation", "Env Amt", Filter, Kind::Knob, 0.0;
    FilterKbd = "filter.kbd", "filter_key_follow", "Key Follow", Filter, Kind::Switch, 0.0;
    // Envelopes.
    FenvAttack = "filter_env.attack", "vcf_attack_s", "Attack", FilterEnv, Kind::Knob, 0.0;
    FenvDecay = "filter_env.decay", "vcf_decay_s", "Decay", FilterEnv, Kind::Knob, 0.0;
    FenvSustain = "filter_env.sustain", "vcf_sustain", "Sustain", FilterEnv, Kind::Knob, 1.0;
    FenvRelease = "filter_env.release", "vcf_release_s", "Release", FilterEnv, Kind::Knob, 0.0;
    AenvAttack = "amp_env.attack", "vca_attack_s", "Attack", AmpEnv, Kind::Knob, 0.0;
    AenvDecay = "amp_env.decay", "vca_decay_s", "Decay", AmpEnv, Kind::Knob, 0.0;
    AenvSustain = "amp_env.sustain", "vca_sustain", "Sustain", AmpEnv, Kind::Knob, 1.0;
    AenvRelease = "amp_env.release", "vca_release_s", "Release", AmpEnv, Kind::Knob, 0.0;
    // Voices.
    Glide = "voices.glide", "glide_s", "Glide", Voices, Kind::Knob, 0.0;
    Legato = "voices.legato", "legato", "Legato", Voices, Kind::Switch, 0.0;
    Unison = "voices.unison", "unison", "Unison", Voices, Kind::Switch, 0.0;
    UnisonDetune = "voices.unison_detune", "detune", "Detune", Voices, Kind::Knob, 0.5;
    BendRange = "voices.bend_range", "pitch_bend_range_semitones", "Bend", Voices, Kind::Stepped(12), 1.0 / 11.0;
    // Vintage: static per-voice offsets.
    DispPitch = "vintage.pitch", "oscillators_pitch_dispersion", "Pitch", Vintage, Kind::Knob, 0.0;
    DispPw = "vintage.pw", "oscillators_pulse_width_dispersion", "Width", Vintage, Kind::Knob, 0.0;
    DispCutoff = "vintage.cutoff", "filter_cutoff_dispersion", "Cutoff", Vintage, Kind::Knob, 0.0;
    DispRes = "vintage.resonance", "filter_resonance_dispersion", "Reso", Vintage, Kind::Knob, 0.0;
    DispEnv = "vintage.env", "envelope_times_dispersion", "Env", Vintage, Kind::Knob, 0.0;
    DispMod = "vintage.mod", "modulations_dispersion", "Mod", Vintage, Kind::Knob, 0.0;
    DispLevel = "vintage.level", "level_dispersion", "Level", Vintage, Kind::Knob, 0.0;
    // Master.
    Tune = "master.tune", "master_tune_hz", "Tune", Master, Kind::Bipolar, 0.5;
    Volume = "master.volume", "master_volume_db", "Volume", Master, Kind::Knob, 0.452;
}

pub const COUNT: usize = PARAMS.len();

impl P {
    pub fn info(self) -> &'static ParamInfo {
        &PARAMS[self as usize]
    }

    /// By Five's id or the reference's host id.
    pub fn from_id(id: &str) -> Option<P> {
        PARAMS
            .iter()
            .position(|p| p.id == id)
            .or_else(|| REFERENCE_IDS.iter().position(|r| *r == id))
            .map(|i| P::ALL[i])
    }

    pub fn from_index(i: usize) -> Option<P> {
        P::ALL.get(i).copied()
    }
}

/// A full set of control positions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    pub values: [f32; COUNT],
}

impl Default for Params {
    fn default() -> Self {
        let mut values = [0.0; COUNT];
        for (v, p) in values.iter_mut().zip(PARAMS) {
            *v = p.default;
        }
        Params { values }
    }
}

impl Params {
    /// The spec's measurement init patch: the defaults with master volume at 0 dB.
    pub fn spec_init() -> Params {
        let mut p = Params::default();
        p.set(P::Volume, 1.0);
        p
    }

    #[inline]
    pub fn get(&self, p: P) -> f32 {
        self.values[p as usize]
    }

    #[inline]
    pub fn on(&self, p: P) -> bool {
        self.values[p as usize] >= 0.5
    }

    /// The step index of a stepped control.
    #[inline]
    pub fn step(&self, p: P) -> u32 {
        p.info().step(self.values[p as usize])
    }

    pub fn set(&mut self, p: P, v: f32) {
        self.values[p as usize] = p.info().sanitize(v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_round_trip() {
        assert_eq!(REFERENCE_IDS.len(), PARAMS.len());
        for (i, p) in PARAMS.iter().enumerate() {
            assert_eq!(P::from_id(p.id), Some(P::ALL[i]), "{}", p.id);
            assert_eq!(P::from_id(REFERENCE_IDS[i]), Some(P::ALL[i]), "{}", REFERENCE_IDS[i]);
            assert_eq!(P::ALL[i] as usize, i);
            assert!((p.sanitize(p.default) - p.default).abs() < 1e-6, "default of {} is in range", p.id);
        }
    }

    #[test]
    fn stepped_controls_snap_to_their_detents() {
        let i = P::OscAFreq.info();
        assert_eq!(i.step(0.4), 24);
        assert!((i.sanitize(0.405) - 0.4).abs() < 1e-6);
        assert_eq!(P::BendRange.info().step(1.0 / 11.0), 1);
    }
}
