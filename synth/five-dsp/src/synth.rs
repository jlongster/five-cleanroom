//! The instrument: voice allocation, unison, the global LFO and wheel-mod, parameter
//! smoothing, oversampled rendering. Nothing here allocates after `Synth::new`.

use crate::curves;
use crate::lfo::{Lfo, LfoShape, Noise};
use crate::osc::Shape;
use crate::oversample::Decimator;
use crate::params::{BEND_RANGE_VALUES, COUNT, Kind, P, PARAMS, Params, VOICE_COUNT_VALUES};
use crate::voice::{Ctl, Voice};

pub const MAX_VOICES: usize = 16;
/// Output samples per control block.
pub const BLOCK: usize = 32;
const OS: usize = 2;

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

pub struct Synth {
    sr: f32,
    target: Params,
    smooth: Params,
    voices: [Voice; MAX_VOICES],
    stamp: u64,
    /// Keys held, in press order (for unison priority).
    held: [u8; 128],
    held_len: usize,
    lfo: Lfo,
    noise: Noise,
    wheel: f32,
    bend: f32,
    bend_smooth: f32,
    sustain: bool,
    decim: Decimator,
    dc_x: f32,
    dc_y: f32,
    mix: [f32; BLOCK * OS],
    wm: [f32; BLOCK * OS],
    nz: [f32; BLOCK * OS],
    /// The note unison voices are on, if any.
    unison_note: Option<u8>,
    was_unison: bool,
    peak: f32,
}

impl Synth {
    pub fn new(sample_rate: f32) -> Synth {
        let p = Params::default();
        Synth {
            sr: sample_rate,
            target: p,
            smooth: p,
            voices: std::array::from_fn(|i| Voice::new(i as u32 + 1)),
            stamp: 0,
            held: [0; 128],
            held_len: 0,
            lfo: Lfo::default(),
            noise: Noise::new(0x5eed_1234),
            wheel: 0.0,
            bend: 0.0,
            bend_smooth: 0.0,
            sustain: false,
            decim: Decimator::new(),
            dc_x: 0.0,
            dc_y: 0.0,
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

    fn voice_count(&self) -> usize {
        VOICE_COUNT_VALUES[self
            .target
            .index(P::VoiceCount)
            .min(VOICE_COUNT_VALUES.len() - 1)]
        .min(MAX_VOICES)
    }

    fn glide_on(&self) -> bool {
        self.target.get(P::Glide) > 0.0
    }

    pub fn event(&mut self, e: Event) {
        match e {
            Event::NoteOn { note, vel: 0 } => self.note_off(note),
            Event::NoteOn { note, vel } => self.note_on(note, vel as f32 / 127.0),
            Event::NoteOff { note } => self.note_off(note),
            Event::Param { p, value } => {
                self.target.set(p, value);
                if p == P::VoiceCount {
                    let n = self.voice_count();
                    self.stamp += 1;
                    for v in self.voices[n..].iter_mut() {
                        if v.gate {
                            v.release(self.stamp);
                        }
                    }
                }
            }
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
                self.stamp += 1;
                for v in self.voices.iter_mut() {
                    if v.gate {
                        v.release(self.stamp);
                    }
                }
            }
            Event::AllSoundOff => {
                self.held_len = 0;
                self.unison_note = None;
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

    fn unison_pick(&self) -> Option<u8> {
        let h = &self.held[..self.held_len];
        match self.target.index(P::UnisonPriority) {
            1 => h.iter().copied().min(),
            2 => h.iter().copied().max(),
            _ => h.last().copied(),
        }
    }

    fn note_on(&mut self, note: u8, vel: f32) {
        self.stamp += 1;
        self.hold(note);
        if self.target.on(P::Unison) {
            self.unison_update(Some(vel));
            return;
        }
        let n = self.voice_count();
        let glide = self.glide_on();
        let stamp = self.stamp;
        let vs = &mut self.voices[..n];
        // The same key again: retrigger its voice.
        let idx = vs
            .iter()
            .position(|v| v.note == note && (v.gate || v.sustained))
            // A free voice: the one released longest ago (idle voices first).
            .or_else(|| {
                vs.iter()
                    .enumerate()
                    .filter(|(_, v)| !v.gate && !v.sustained)
                    .min_by_key(|(_, v)| (v.active(), v.released))
                    .map(|(i, _)| i)
            })
            // Otherwise steal the oldest note.
            .or_else(|| {
                vs.iter()
                    .enumerate()
                    .min_by_key(|(_, v)| v.started)
                    .map(|(i, _)| i)
            });
        if let Some(i) = idx {
            vs[i].start(note, vel, stamp, glide);
        }
    }

    fn note_off(&mut self, note: u8) {
        self.stamp += 1;
        self.unhold(note);
        if self.target.on(P::Unison) {
            self.unison_update(None);
            return;
        }
        let stamp = self.stamp;
        let sustain = self.sustain;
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

    /// Puts every unison voice on the priority note. `vel` is a new key's velocity.
    fn unison_update(&mut self, vel: Option<f32>) {
        let n = self.voice_count();
        let glide = self.glide_on();
        let stamp = self.stamp;
        let spread = curves::lerp_table(
            curves::UNISON_DETUNE_CENTS,
            self.target.get(P::UnisonDetune),
        ) * 0.01;
        match self.unison_pick() {
            Some(note) => {
                let retrigger = vel.is_some() || self.unison_note.is_none();
                let vel = vel.unwrap_or(self.voices[0].vel);
                for (i, v) in self.voices[..n].iter_mut().enumerate() {
                    v.detune = if n > 1 {
                        (i as f32 / (n - 1) as f32 - 0.5) * spread
                    } else {
                        0.0
                    };
                    if retrigger && self.unison_note != Some(note) || !v.gate {
                        v.start(note, vel, stamp, glide);
                    } else {
                        v.retarget(note, glide);
                    }
                }
                self.unison_note = Some(note);
            }
            None => {
                self.unison_note = None;
                let sustain = self.sustain;
                for v in self.voices[..n].iter_mut().filter(|v| v.gate) {
                    if sustain {
                        v.gate = false;
                        v.sustained = true;
                    } else {
                        v.release(stamp);
                    }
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
        let a_duty = curves::pw_duty(p.get(P::OscAPw));
        let b_duty = curves::pw_duty(p.get(P::OscBPw));
        let sw = |q: P| if p.on(q) { 1.0 } else { 0.0 };
        let glide_s = curves::glide_s(p.get(P::Glide));
        let glide = if glide_s <= 0.0 {
            1.0
        } else {
            crate::env::coef_for(glide_s, os_sr)
        };
        let bend_range = BEND_RANGE_VALUES[p.index(P::BendRange).min(BEND_RANGE_VALUES.len() - 1)];
        Ctl {
            os_sr,
            a_semis: curves::osc_semis(p.get(P::OscAFreq)),
            a_shape: Shape {
                saw: sw(P::OscASaw),
                pulse: sw(P::OscAPulse),
                tri: 0.0,
                duty: a_duty,
            },
            sync: p.on(P::OscASync),
            b_semis: curves::osc_semis(p.get(P::OscBFreq)) + curves::fine_semis(p.get(P::OscBFine)),
            b_shape: Shape {
                saw: sw(P::OscBSaw),
                pulse: sw(P::OscBPulse),
                tri: sw(P::OscBTri),
                duty: b_duty,
            },
            b_low: p.on(P::OscBLowFreq),
            b_kbd: p.on(P::OscBKbd),
            mix_a: curves::mix_gain(p.get(P::MixOscA)),
            mix_b: curves::mix_gain(p.get(P::MixOscB)),
            mix_n: curves::mix_gain(p.get(P::MixNoise)),
            cutoff_oct: curves::cutoff_hz(p.get(P::FilterCutoff)).log2(),
            k: curves::resonance_k(p.get(P::FilterRes)),
            fenv_oct: curves::lerp_table(curves::FILTER_ENV_OCT, p.get(P::FilterEnvAmt)),
            kbd_track: p.index(P::FilterKbd) as f32 * 0.5,
            vel_oct: curves::lerp_table(curves::FILTER_VEL_OCT, p.get(P::FilterVel)),
            amp_vel: p.get(P::AmpVel),
            pm_fenv: p.get(P::PmodFenv),
            pm_oscb: p.get(P::PmodOscB),
            pm_freq_a: p.on(P::PmodFreqA),
            pm_pw_a: p.on(P::PmodPwA),
            pm_filter: p.on(P::PmodFilter),
            wm_freq_a: p.on(P::WmodFreqA),
            wm_freq_b: p.on(P::WmodFreqB),
            wm_pw_a: p.on(P::WmodPwA),
            wm_pw_b: p.on(P::WmodPwB),
            wm_filter: p.on(P::WmodFilter),
            glide,
            pitch_offset: (p.get(P::Tune) * 2.0 - 1.0) * curves::TUNE_SEMIS
                + self.bend_smooth * bend_range,
            vintage: p.get(P::Vintage),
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

    /// Renders into every channel of an interleaved buffer.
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
        let c = self.controls();
        let unison = self.target.on(P::Unison);
        if unison != self.was_unison {
            self.was_unison = unison;
            self.event(Event::AllNotesOff);
            for v in self.voices.iter_mut() {
                v.detune = 0.0;
            }
        }

        // Global LFO and noise, then the wheel-mod blend.
        let p = &self.smooth;
        let lfo_inc = curves::lfo_hz(p.get(P::LfoFreq)) / c.os_sr;
        let shape = LfoShape {
            saw: p.on(P::LfoSaw),
            tri: p.on(P::LfoTri),
            square: p.on(P::LfoSquare),
        };
        let blend = p.get(P::WmodMix);
        let depth = (self.wheel + p.get(P::WmodAmount)).min(1.0);
        for i in 0..os_n {
            let nz = self.noise.next();
            self.nz[i] = nz;
            let l = self.lfo.step(lfo_inc, shape);
            self.wm[i] = ((1.0 - blend) * l + blend * nz) * depth;
        }

        let release_on = p.on(P::Release);
        let volume = curves::volume_gain(p.get(P::Volume));
        let mix = &mut self.mix[..os_n];
        mix.fill(0.0);
        for v in self.voices.iter_mut() {
            if v.active() {
                v.prepare(&c, release_on, curves::RELEASE_OFF_S);
                v.render(&c, &self.wm[..os_n], &self.nz[..os_n], mix);
            }
        }

        // Decimate, block DC (about 5 Hz), set the level.
        let r = 1.0 - 2.0 * std::f32::consts::PI * 5.0 / self.sr;
        let mut peak = self.peak;
        for (i, o) in out[..n].iter_mut().enumerate() {
            let x = self.decim.process(self.mix[2 * i], self.mix[2 * i + 1]);
            let y = x - self.dc_x + r * self.dc_y;
            self.dc_x = x;
            self.dc_y = y;
            let s = y * volume * OUTPUT_GAIN;
            peak = peak.max(s.abs());
            *o = s;
        }
        self.peak = peak;
    }
}

/// Headroom: one voice at full mixer and open filter peaks near -12 dBFS.
pub const OUTPUT_GAIN: f32 = 0.7;
