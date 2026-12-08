//! The instrument: five voices, round-robin allocation, unison, glide, the global LFO and
//! wheel-mod, parameter smoothing, oversampled rendering and the output stage. Nothing here
//! allocates after `Synth::new`.

use crate::curves::{self, VOICES};
use crate::lfo::{Lfo, LfoShape, Noise};
use crate::osc::Shape;
use crate::oversample::Decimator;
use crate::params::{COUNT, Kind, P, PARAMS, Params};
use crate::voice::{Ctl, Voice};

pub const MAX_VOICES: usize = VOICES;
/// Output samples per control block.
pub const BLOCK: usize = 32;
const OS: usize = 2;
/// Noise level so that level 10 through the filter at knob 1 gives the spec's 0.152 RMS.
pub const NOISE_CAL: f32 = 0.56;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    NoteOn {
        note: u8,
        vel: u8,
    },
    NoteOff {
        note: u8,
    },
    Param {
        p: P,
        value: f32,
    },
    /// -1..1.
    PitchBend(f32),
    /// 0..1.
    ModWheel(f32),
    Sustain(bool),
    AllNotesOff,
    AllSoundOff,
}

/// A first-order filter in TPT form, low-pass or high-pass output.
#[derive(Clone, Copy, Debug, Default)]
struct OnePole {
    g: f32,
    s: f32,
}

impl OnePole {
    fn new(hz: f32, sr: f32) -> OnePole {
        let g = (std::f32::consts::PI * hz / sr).tan();
        OnePole { g: g / (1.0 + g), s: 0.0 }
    }
    #[inline]
    fn lp(&mut self, x: f32) -> f32 {
        let v = (x - self.s) * self.g;
        let y = v + self.s;
        self.s = y + v;
        y
    }
    #[inline]
    fn hp(&mut self, x: f32) -> f32 {
        x - self.lp(x)
    }
}

pub struct Synth {
    sr: f32,
    target: Params,
    smooth: Params,
    voices: [Voice; VOICES],
    stamp: u64,
    /// Next voice in the rotation.
    rr: usize,
    /// Keys held, in press order (unison priority, legato).
    held: [u8; 128],
    held_len: usize,
    last_note: Option<u8>,
    lfo: Lfo,
    noise: Noise,
    noise_lp: OnePole,
    path_lp: OnePole,
    hp1: OnePole,
    hp2: OnePole,
    wheel: f32,
    bend: f32,
    bend_smooth: f32,
    sustain: bool,
    decim: Decimator,
    mix: [f32; BLOCK * OS],
    wm: [f32; BLOCK * OS],
    nz: [f32; BLOCK * OS],
    unison_note: Option<u8>,
    was_unison: bool,
    peak: f32,
}

impl Synth {
    pub fn new(sample_rate: f32) -> Synth {
        let p = Params::default();
        let os = sample_rate * OS as f32;
        Synth {
            sr: sample_rate,
            target: p,
            smooth: p,
            voices: std::array::from_fn(Voice::new),
            stamp: 0,
            rr: 0,
            held: [0; 128],
            held_len: 0,
            last_note: None,
            lfo: Lfo::default(),
            noise: Noise::new(0x5eed_1234),
            noise_lp: OnePole::new(curves::NOISE_LPF_HZ, os),
            path_lp: OnePole::new(curves::PATH_LPF_HZ, os),
            hp1: OnePole::new(curves::HPF1_HZ, sample_rate),
            hp2: OnePole::new(curves::HPF2_HZ, sample_rate),
            wheel: 0.0,
            bend: 0.0,
            bend_smooth: 0.0,
            sustain: false,
            decim: Decimator::new(),
            mix: [0.0; BLOCK * OS],
            wm: [0.0; BLOCK * OS],
            nz: [0.0; BLOCK * OS],
            unison_note: None,
            was_unison: false,
            peak: 0.0,
        }
    }

    pub fn sample_rate(&self) -> f32 {
        self.sr
    }

    pub fn params(&self) -> &Params {
        &self.target
    }

    /// Sets every parameter at once (a patch load); continuous ones still glide briefly.
    pub fn set_params(&mut self, p: &Params) {
        for (i, v) in p.values.iter().enumerate() {
            self.target.values[i] = PARAMS[i].sanitize(*v);
        }
        self.was_unison = self.target.on(P::Unison);
    }

    /// Sets parameters with no smoothing (offline renders start exactly on the patch).
    pub fn set_params_now(&mut self, p: &Params) {
        self.set_params(p);
        self.smooth = self.target;
    }

    /// The largest absolute output sample since the last call.
    pub fn take_peak(&mut self) -> f32 {
        std::mem::take(&mut self.peak)
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active()).count()
    }

    /// The pitch each voice is at (for tests and displays).
    pub fn voice_notes(&self) -> [Option<u8>; VOICES] {
        std::array::from_fn(|i| self.voices[i].active().then_some(self.voices[i].note))
    }

    /// Each voice's current pitch, semitones (for tests and displays).
    pub fn voice_pitches(&self) -> [f32; VOICES] {
        std::array::from_fn(|i| self.voices[i].pitch)
    }

    /// Each voice's amp-envelope level (for tests and displays).
    pub fn amp_levels(&self) -> [f32; VOICES] {
        std::array::from_fn(|i| self.voices[i].aenv.level)
    }

    fn glide_on(&self) -> bool {
        curves::glide_s(self.target.get(P::Glide)) > 0.0
    }

    pub fn event(&mut self, e: Event) {
        match e {
            Event::NoteOn { note, vel: 0 } => self.note_off(note),
            Event::NoteOn { note, .. } => self.note_on(note),
            Event::NoteOff { note } => self.note_off(note),
            Event::Param { p, value } => self.target.set(p, value),
            Event::PitchBend(b) => self.bend = b.clamp(-1.0, 1.0),
            Event::ModWheel(w) => self.wheel = w.clamp(0.0, 1.0),
            Event::Sustain(on) => {
                self.sustain = on;
                if !on {
                    self.stamp += 1;
                    for v in self.voices.iter_mut() {
                        if v.sustained {
                            v.release(self.stamp);
                        }
                    }
                }
            }
            Event::AllNotesOff => {
                self.held_len = 0;
                self.unison_note = None;
                self.rr = 0;
                self.stamp += 1;
                for v in self.voices.iter_mut() {
                    if v.gate || v.sustained {
                        v.release(self.stamp);
                    }
                }
            }
            Event::AllSoundOff => {
                self.held_len = 0;
                self.unison_note = None;
                self.rr = 0;
                for v in self.voices.iter_mut() {
                    v.kill();
                }
            }
        }
    }

    fn hold(&mut self, note: u8) {
        self.unhold(note);
        if self.held_len < self.held.len() {
            self.held[self.held_len] = note;
            self.held_len += 1;
        }
    }

    fn unhold(&mut self, note: u8) {
        if let Some(i) = self.held[..self.held_len].iter().position(|&n| n == note) {
            self.held.copy_within(i + 1..self.held_len, i);
            self.held_len -= 1;
        }
    }

    /// Where a new note glides from: the previous note, if glide is on (and with Legato, only
    /// when a key is still held).
    fn glide_from(&self, overlapping: bool) -> Option<f32> {
        if !self.glide_on() || (self.target.on(P::Legato) && !overlapping) {
            return None;
        }
        self.last_note.map(|n| n as f32)
    }

    fn note_on(&mut self, note: u8) {
        self.stamp += 1;
        let overlapping = self.held_len > 0;
        self.hold(note);
        let from = self.glide_from(overlapping);
        if self.target.on(P::Unison) {
            let stamp = self.stamp;
            for v in self.voices.iter_mut() {
                v.start(note, stamp, from);
            }
            self.unison_note = Some(note);
            self.last_note = Some(note);
            return;
        }
        let stamp = self.stamp;
        let vs = &mut self.voices;
        let idx = if let Some(i) = vs.iter().position(|v| v.note == note && (v.gate || v.sustained)) {
            // The same key again while it sounds: retrigger its voice.
            i
        } else if let Some(i) = vs.iter().position(|v| v.note == note && !v.gate && !v.sustained && v.active()) {
            // Its previous voice is free (releasing): back to it, without advancing the rotation.
            i
        } else if let Some(i) = (0..VOICES).map(|o| (self.rr + o) % VOICES).find(|&i| !vs[i].gate && !vs[i].sustained) {
            // Round-robin over free voices.
            self.rr = (i + 1) % VOICES;
            i
        } else {
            // All held: steal the oldest.
            let i = (0..VOICES).min_by_key(|&i| vs[i].started).unwrap_or(0);
            self.rr = (i + 1) % VOICES;
            i
        };
        vs[idx].start(note, stamp, from);
        self.last_note = Some(note);
    }

    fn note_off(&mut self, note: u8) {
        self.stamp += 1;
        self.unhold(note);
        let stamp = self.stamp;
        let sustain = self.sustain;
        if self.target.on(P::Unison) {
            match self.held[..self.held_len].last().copied() {
                // Last-note priority with return to keys still held.
                Some(back) if self.unison_note == Some(note) => {
                    // The envelopes retrigger; the return glides unless Legato is on.
                    let glide = self.glide_on() && !self.target.on(P::Legato);
                    for v in self.voices.iter_mut() {
                        let from = glide.then_some(v.pitch);
                        v.start(back, stamp, from);
                    }
                    self.unison_note = Some(back);
                    self.last_note = Some(back);
                }
                Some(_) => {}
                None => {
                    self.unison_note = None;
                    for v in self.voices.iter_mut().filter(|v| v.gate) {
                        if sustain {
                            v.gate = false;
                            v.sustained = true;
                        } else {
                            v.release(stamp);
                        }
                    }
                }
            }
            return;
        }
        for v in self.voices.iter_mut() {
            if v.gate && v.note == note {
                if sustain {
                    v.gate = false;
                    v.sustained = true;
                } else {
                    v.release(stamp);
                }
            }
        }
    }

    fn controls(&mut self) -> Ctl {
        // Smooth knobs over about 10 ms.
        let c = 1.0 - (-(BLOCK as f32) / (0.01 * self.sr)).exp();
        for (i, info) in PARAMS.iter().enumerate().take(COUNT) {
            let t = self.target.values[i];
            let s = &mut self.smooth.values[i];
            match info.kind {
                Kind::Knob | Kind::Bipolar => {
                    *s += (t - *s) * c;
                    if (t - *s).abs() < 1e-6 {
                        *s = t;
                    }
                }
                _ => *s = t,
            }
        }
        self.bend_smooth += (self.bend - self.bend_smooth) * c;
        let p = &self.smooth;
        let os_sr = self.sr * OS as f32;
        let (sa, pa, _) = curves::combo_weights(p.on(P::OscASaw), p.on(P::OscAPulse), false);
        let (sb, pb, tb) = curves::combo_weights(p.on(P::OscBSaw), p.on(P::OscBPulse), p.on(P::OscBTri));
        let a_low = curves::pw_low(p.get(P::OscAPw));
        let b_low = curves::pw_low(p.get(P::OscBPw));
        let glide_s = curves::glide_s(p.get(P::Glide));
        let glide_rate = if glide_s <= 0.0 { f32::INFINITY } else { 12.0 / (glide_s * os_sr) };
        let bend_range = curves::bend_semis(p.step(P::BendRange));
        let tune = 12.0 * (curves::tune_hz(p.get(P::Tune)) / 440.0).log2();
        Ctl {
            os_sr,
            a_semis: curves::osc_semis(p.get(P::OscAFreq)),
            a_shape: Shape { saw: sa * curves::SAW_AMP, pulse: pa * curves::PULSE_AMP, tri: 0.0, duty: a_low },
            sync: p.on(P::OscASync),
            b_semis: curves::osc_semis(p.get(P::OscBFreq)) + curves::fine_semis(p.get(P::OscBFine)),
            b_shape: Shape {
                saw: sb * curves::SAW_AMP,
                pulse: pb * curves::PULSE_AMP,
                tri: tb * curves::TRI_AMP,
                duty: b_low,
            },
            // A unipolar ramp is (saw + 1)/2, a unipolar pulse (pulse + 1)/2.
            b_mod_shape: Shape {
                saw: sb * curves::PMOD_B_SAW * 0.5,
                pulse: pb * curves::PMOD_B_PULSE * 0.5,
                tri: tb,
                duty: b_low,
            },
            b_mod_dc: (sb * curves::PMOD_B_SAW + pb * curves::PMOD_B_PULSE) * 0.5,
            b_low: p.on(P::OscBLowFreq),
            b_kbd: p.on(P::OscBKbd),
            mix_a: curves::mix_gain(p.get(P::MixOscA)),
            mix_b: curves::mix_gain(p.get(P::MixOscB)),
            mix_n: curves::noise_gain(p.get(P::MixNoise)) * NOISE_CAL * (os_sr / 96000.0).sqrt(),
            cutoff_oct: curves::cutoff_hz(p.get(P::FilterCutoff)).log2(),
            res_display: 10.0 * p.get(P::FilterRes),
            env_oct: curves::ENV_OCT_PER_UNIT * 10.0 * p.get(P::FilterEnvAmt),
            kbd_track: p.on(P::FilterKbd),
            pm_env: 10.0 * p.get(P::PmodFenv),
            pm_b: 10.0 * p.get(P::PmodOscB),
            pm_freq_a: p.on(P::PmodFreqA),
            pm_pw_a: p.on(P::PmodPwA),
            pm_filter: p.on(P::PmodFilter),
            wm_freq_a: p.on(P::WmodFreqA),
            wm_freq_b: p.on(P::WmodFreqB),
            wm_pw_a: p.on(P::WmodPwA),
            wm_pw_b: p.on(P::WmodPwB),
            wm_filter: p.on(P::WmodFilter),
            glide_rate,
            pitch_offset: tune + self.bend_smooth * bend_range,
            unison: p.on(P::Unison),
            detune_display: curves::detune_display(p.get(P::UnisonDetune)),
            disp: [
                curves::disp_pitch(p.get(P::DispPitch)),
                p.get(P::DispPw),
                curves::disp_cutoff(p.get(P::DispCutoff)),
                p.get(P::DispRes),
                p.get(P::DispEnv),
                p.get(P::DispMod),
                p.get(P::DispLevel),
            ],
            fenv: [
                curves::attack_s(p.get(P::FenvAttack)),
                curves::decay_s(p.get(P::FenvDecay)),
                p.get(P::FenvSustain),
                curves::release_s(p.get(P::FenvRelease)),
            ],
            aenv: [
                curves::attack_s(p.get(P::AenvAttack)),
                curves::decay_s(p.get(P::AenvDecay)),
                p.get(P::AenvSustain),
                curves::release_s(p.get(P::AenvRelease)),
            ],
        }
    }

    /// Renders mono samples into `out`, replacing its contents.
    pub fn render(&mut self, out: &mut [f32]) {
        for chunk in out.chunks_mut(BLOCK) {
            self.render_block(chunk);
        }
    }

    /// Renders into every channel of an interleaved buffer (the output is mono).
    pub fn render_interleaved(&mut self, out: &mut [f32], channels: usize) {
        let channels = channels.max(1);
        let mut mono = [0.0f32; BLOCK];
        for chunk in out.chunks_mut(BLOCK * channels) {
            let frames = chunk.len() / channels;
            self.render_block(&mut mono[..frames]);
            for (f, &m) in chunk.chunks_mut(channels).zip(mono.iter()) {
                f.fill(m);
            }
        }
    }

    fn render_block(&mut self, out: &mut [f32]) {
        let n = out.len().min(BLOCK);
        let os_n = n * OS;
        let unison = self.target.on(P::Unison);
        if unison != self.was_unison {
            self.was_unison = unison;
            self.event(Event::AllNotesOff);
        }
        let c = self.controls();

        // Shared LFO and noise, then the wheel-mod blend.
        let p = &self.smooth;
        let lfo_inc = curves::lfo_hz(p.get(P::LfoFreq)) / c.os_sr;
        let shape = LfoShape { ramp: p.on(P::LfoSaw), tri: p.on(P::LfoTri), square: p.on(P::LfoSquare) };
        let blend = p.get(P::WmodMix);
        let depth = self.wheel;
        for i in 0..os_n {
            let raw = self.noise.next();
            self.nz[i] = self.noise_lp.lp(raw);
            let l = self.lfo.step(lfo_inc, shape);
            self.wm[i] = ((1.0 - blend) * l + blend * raw * curves::WMOD_NOISE_STD) * depth;
        }

        let volume = curves::volume_gain(p.get(P::Volume));
        let mix = &mut self.mix[..os_n];
        mix.fill(0.0);
        for v in self.voices.iter_mut() {
            if v.active() {
                v.prepare(&c);
                v.render(&c, &self.wm[..os_n], &self.nz[..os_n], mix);
            }
        }
        for x in mix.iter_mut() {
            *x = self.path_lp.lp(*x);
        }

        // Decimate, the two DC-blocking high-passes, master volume.
        let mut peak = self.peak;
        for (i, o) in out[..n].iter_mut().enumerate() {
            let x = self.decim.process(self.mix[2 * i], self.mix[2 * i + 1]);
            let y = self.hp2.hp(self.hp1.hp(x));
            let s = y * volume;
            peak = peak.max(s.abs());
            *o = s;
        }
        self.peak = peak;
    }
}
