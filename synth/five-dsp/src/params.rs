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
    /// An on/off switch, 0 or 1.
    Switch,
    /// One of several labelled positions, stored as the index.
    Choice(&'static [&'static str]),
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
    /// The largest value the control takes.
    pub fn max(&self) -> f32 {
        match self.kind {
            Kind::Knob | Kind::Bipolar | Kind::Switch => 1.0,
            Kind::Choice(c) => (c.len() - 1) as f32,
        }
    }

    /// Clamps (and for switches and choices rounds) a stored value.
    pub fn sanitize(&self, v: f32) -> f32 {
        let v = if v.is_finite() { v } else { self.default };
        match self.kind {
            Kind::Knob | Kind::Bipolar => v.clamp(0.0, 1.0),
            Kind::Switch => {
                if v >= 0.5 {
                    1.0
                } else {
                    0.0
                }
            }
            Kind::Choice(_) => v.round().clamp(0.0, self.max()),
        }
    }
}

pub const KBD_TRACK: &[&str] = &["Off", "Half", "Full"];
pub const VOICE_COUNTS: &[&str] = &["1", "2", "3", "4", "5", "6", "8", "10", "12", "16"];
pub const VOICE_COUNT_VALUES: &[usize] = &[1, 2, 3, 4, 5, 6, 8, 10, 12, 16];
pub const BEND_RANGES: &[&str] = &["1", "2", "3", "5", "7", "12"];
pub const BEND_RANGE_VALUES: &[f32] = &[1.0, 2.0, 3.0, 5.0, 7.0, 12.0];
pub const UNISON_PRIORITY: &[&str] = &["Last", "Low", "High"];

macro_rules! params {
    ($($v:ident = $id:literal, $name:literal, $sec:ident, $kind:expr, $def:expr;)*) => {
        /// A parameter, by its index into [`PARAMS`].
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(u8)]
        pub enum P { $($v),* }

        pub const PARAMS: &[ParamInfo] = &[
            $(ParamInfo { id: $id, name: $name, section: Section::$sec, kind: $kind, default: $def }),*
        ];

        impl P {
            pub const ALL: &'static [P] = &[$(P::$v),*];
        }
    };
}

params! {
    // Poly-Mod: per-voice sources (filter envelope, osc B) to osc A pitch, osc A width, cutoff.
    PmodFenv = "pmod.filter_env", "Filter Env", PolyMod, Kind::Knob, 0.0;
    PmodOscB = "pmod.osc_b", "Osc B", PolyMod, Kind::Knob, 0.0;
    PmodFreqA = "pmod.freq_a", "Freq A", PolyMod, Kind::Switch, 0.0;
    PmodPwA = "pmod.pw_a", "PW A", PolyMod, Kind::Switch, 0.0;
    PmodFilter = "pmod.filter", "Filter", PolyMod, Kind::Switch, 0.0;
    // LFO: one for all voices.
    LfoFreq = "lfo.freq", "Rate", Lfo, Kind::Knob, 0.5;
    LfoSaw = "lfo.saw", "Saw", Lfo, Kind::Switch, 0.0;
    LfoTri = "lfo.tri", "Triangle", Lfo, Kind::Switch, 1.0;
    LfoSquare = "lfo.square", "Square", Lfo, Kind::Switch, 0.0;
    // Wheel-Mod: LFO/noise blend, scaled by the mod wheel (plus a fixed amount), to destinations.
    WmodMix = "wmod.mix", "LFO / Noise", WheelMod, Kind::Knob, 0.0;
    WmodAmount = "wmod.amount", "Amount", WheelMod, Kind::Knob, 0.0;
    WmodFreqA = "wmod.freq_a", "Freq A", WheelMod, Kind::Switch, 1.0;
    WmodFreqB = "wmod.freq_b", "Freq B", WheelMod, Kind::Switch, 1.0;
    WmodPwA = "wmod.pw_a", "PW A", WheelMod, Kind::Switch, 0.0;
    WmodPwB = "wmod.pw_b", "PW B", WheelMod, Kind::Switch, 0.0;
    WmodFilter = "wmod.filter", "Filter", WheelMod, Kind::Switch, 0.0;
    // Oscillator A.
    OscAFreq = "osc_a.freq", "Frequency", OscA, Kind::Knob, 0.0;
    OscASaw = "osc_a.saw", "Saw", OscA, Kind::Switch, 1.0;
    OscAPulse = "osc_a.pulse", "Pulse", OscA, Kind::Switch, 0.0;
    OscAPw = "osc_a.pw", "Width", OscA, Kind::Knob, 0.5;
    OscASync = "osc_a.sync", "Sync", OscA, Kind::Switch, 0.0;
    // Oscillator B.
    OscBFreq = "osc_b.freq", "Frequency", OscB, Kind::Knob, 0.0;
    OscBFine = "osc_b.fine", "Fine", OscB, Kind::Bipolar, 0.5;
    OscBSaw = "osc_b.saw", "Saw", OscB, Kind::Switch, 1.0;
    OscBTri = "osc_b.tri", "Triangle", OscB, Kind::Switch, 0.0;
    OscBPulse = "osc_b.pulse", "Pulse", OscB, Kind::Switch, 0.0;
    OscBPw = "osc_b.pw", "Width", OscB, Kind::Knob, 0.5;
    OscBLowFreq = "osc_b.low_freq", "Low Freq", OscB, Kind::Switch, 0.0;
    OscBKbd = "osc_b.kbd", "Keyboard", OscB, Kind::Switch, 1.0;
    // Mixer.
    MixOscA = "mix.osc_a", "Osc A", Mixer, Kind::Knob, 1.0;
    MixOscB = "mix.osc_b", "Osc B", Mixer, Kind::Knob, 0.0;
    MixNoise = "mix.noise", "Noise", Mixer, Kind::Knob, 0.0;
    // Filter: 4-pole low-pass.
    FilterCutoff = "filter.cutoff", "Cutoff", Filter, Kind::Knob, 1.0;
    FilterRes = "filter.resonance", "Resonance", Filter, Kind::Knob, 0.0;
    FilterEnvAmt = "filter.env_amount", "Env Amt", Filter, Kind::Knob, 0.0;
    FilterKbd = "filter.kbd", "Keyboard", Filter, Kind::Choice(KBD_TRACK), 0.0;
    FilterVel = "filter.velocity", "Velocity", Filter, Kind::Knob, 0.0;
    // Envelopes.
    FenvAttack = "filter_env.attack", "Attack", FilterEnv, Kind::Knob, 0.0;
    FenvDecay = "filter_env.decay", "Decay", FilterEnv, Kind::Knob, 0.5;
    FenvSustain = "filter_env.sustain", "Sustain", FilterEnv, Kind::Knob, 0.0;
    FenvRelease = "filter_env.release", "Release", FilterEnv, Kind::Knob, 0.3;
    AenvAttack = "amp_env.attack", "Attack", AmpEnv, Kind::Knob, 0.0;
    AenvDecay = "amp_env.decay", "Decay", AmpEnv, Kind::Knob, 0.5;
    AenvSustain = "amp_env.sustain", "Sustain", AmpEnv, Kind::Knob, 1.0;
    AenvRelease = "amp_env.release", "Release", AmpEnv, Kind::Knob, 0.3;
    AmpVel = "amp_env.velocity", "Velocity", AmpEnv, Kind::Knob, 0.0;
    // Voices.
    Glide = "voices.glide", "Glide", Voices, Kind::Knob, 0.0;
    Unison = "voices.unison", "Unison", Voices, Kind::Switch, 0.0;
    UnisonDetune = "voices.unison_detune", "Detune", Voices, Kind::Knob, 0.2;
    UnisonPriority = "voices.unison_priority", "Priority", Voices, Kind::Choice(UNISON_PRIORITY), 0.0;
    VoiceCount = "voices.count", "Voices", Voices, Kind::Choice(VOICE_COUNTS), 4.0;
    Release = "voices.release", "Release", Voices, Kind::Switch, 1.0;
    Vintage = "voices.vintage", "Vintage", Voices, Kind::Knob, 0.2;
    // Master.
    Tune = "master.tune", "Tune", Master, Kind::Bipolar, 0.5;
    BendRange = "master.bend_range", "Bend", Master, Kind::Choice(BEND_RANGES), 1.0;
    Volume = "master.volume", "Volume", Master, Kind::Knob, 0.7;
}

pub const COUNT: usize = PARAMS.len();

impl P {
    pub fn info(self) -> &'static ParamInfo {
        &PARAMS[self as usize]
    }

    pub fn from_id(id: &str) -> Option<P> {
        PARAMS.iter().position(|p| p.id == id).map(|i| P::ALL[i])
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
    #[inline]
    pub fn get(&self, p: P) -> f32 {
        self.values[p as usize]
    }

    #[inline]
    pub fn on(&self, p: P) -> bool {
        self.values[p as usize] >= 0.5
    }

    #[inline]
    pub fn index(&self, p: P) -> usize {
        self.values[p as usize].round().max(0.0) as usize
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
        for (i, p) in PARAMS.iter().enumerate() {
            assert_eq!(P::from_id(p.id), Some(P::ALL[i]), "{}", p.id);
            assert_eq!(P::ALL[i] as usize, i);
            assert_eq!(
                p.sanitize(p.default),
                p.default,
                "default of {} is in range",
                p.id
            );
        }
    }
}
