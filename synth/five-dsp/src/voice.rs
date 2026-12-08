//! One voice: two oscillators, noise, mixer, ladder filter, two envelopes and the poly-mod
//! routing, run at the oversampled rate.

use crate::curves::{
    KBD_OFF_NOTE, LOW_FREQ_SEMIS, PMOD_FILTER_OCT, PMOD_FREQ_SEMIS, PMOD_PW, TRACK_REF_NOTE,
    WMOD_FILTER_OCT, WMOD_FREQ_SEMIS, WMOD_PW,
};
use crate::env::Env;
use crate::filter::Ladder;
use crate::lfo::Noise;
use crate::osc::{Osc, Shape};

/// Per-block controls in physical units, shared by every voice.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ctl {
    pub os_sr: f32,
    pub a_semis: f32,
    pub a_shape: Shape,
    pub sync: bool,
    pub b_semis: f32,
    pub b_shape: Shape,
    pub b_low: bool,
    pub b_kbd: bool,
    pub mix_a: f32,
    pub mix_b: f32,
    pub mix_n: f32,
    /// log2 of the cutoff in Hz at the tracking reference note.
    pub cutoff_oct: f32,
    pub k: f32,
    pub fenv_oct: f32,
    pub kbd_track: f32,
    pub vel_oct: f32,
    pub amp_vel: f32,
    pub pm_fenv: f32,
    pub pm_oscb: f32,
    pub pm_freq_a: bool,
    pub pm_pw_a: bool,
    pub pm_filter: bool,
    pub wm_freq_a: bool,
    pub wm_freq_b: bool,
    pub wm_pw_a: bool,
    pub wm_pw_b: bool,
    pub wm_filter: bool,
    /// Per-sample pitch smoothing toward the target note (1 = no glide).
    pub glide: f32,
    /// Tune plus pitch bend, semitones.
    pub pitch_offset: f32,
    pub vintage: f32,
    /// Envelope times in seconds: filter (a, d, r), amp (a, d, r), and sustains.
    pub fenv: [f32; 4],
    pub aenv: [f32; 4],
}

/// A voice's fixed analog spread, from its seed (each in -1..1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Slop {
    pub pitch_a: f32,
    pub pitch_b: f32,
    pub cutoff: f32,
    pub env: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Voice {
    pub note: u8,
    pub gate: bool,
    /// Held by the sustain pedal after its key came up.
    pub sustained: bool,
    pub vel: f32,
    pub started: u64,
    pub released: u64,
    /// Current and target pitch in semitones (MIDI note numbers).
    pub pitch: f32,
    pub target: f32,
    /// Unison offset in semitones.
    pub detune: f32,
    pub slop: Slop,
    osc_a: Osc,
    osc_b: Osc,
    filt: Ladder,
    pub fenv: Env,
    pub aenv: Env,
    ob_last: f32,
    fresh: bool,
}

#[inline]
fn note_hz(n: f32) -> f32 {
    440.0 * ((n - 69.0) * (1.0 / 12.0)).exp2()
}

impl Voice {
    pub fn new(seed: u32) -> Voice {
        let mut r = Noise::new(seed.wrapping_mul(2_654_435_761).wrapping_add(12345));
        for _ in 0..4 {
            r.next_u32();
        }
        let slop = Slop {
            pitch_a: r.next(),
            pitch_b: r.next(),
            cutoff: r.next(),
            env: r.next(),
        };
        Voice {
            slop,
            osc_a: Osc::new(r.next() * 0.5 + 0.5),
            osc_b: Osc::new(r.next() * 0.5 + 0.5),
            fresh: true,
            ..Default::default()
        }
    }

    pub fn active(&self) -> bool {
        self.aenv.active()
    }

    pub fn start(&mut self, note: u8, vel: f32, stamp: u64, glide: bool) {
        self.note = note;
        self.target = note as f32;
        if !glide || self.fresh {
            self.pitch = self.target;
        }
        self.fresh = false;
        self.vel = vel;
        self.gate = true;
        self.sustained = false;
        self.started = stamp;
        self.fenv.gate_on();
        self.aenv.gate_on();
    }

    /// Moves to a new note without retriggering the envelopes (legato).
    pub fn retarget(&mut self, note: u8, glide: bool) {
        self.note = note;
        self.target = note as f32;
        if !glide {
            self.pitch = self.target;
        }
    }

    pub fn release(&mut self, stamp: u64) {
        self.gate = false;
        self.sustained = false;
        self.released = stamp;
        self.fenv.gate_off();
        self.aenv.gate_off();
    }

    pub fn kill(&mut self) {
        self.gate = false;
        self.sustained = false;
        self.fenv.kill();
        self.aenv.kill();
        self.filt.reset();
    }

    /// Sets the envelopes from the block's times, with this voice's spread.
    pub fn prepare(&mut self, c: &Ctl, release_on: bool, release_off_s: f32) {
        let s = 1.0 + self.slop.env * c.vintage * crate::curves::VINTAGE_ENV;
        let rel = |r: f32| if release_on { r * s } else { release_off_s };
        let [fa, fd, fs, fr] = c.fenv;
        let [aa, ad, as_, ar] = c.aenv;
        self.fenv.set(fa * s, fd * s, fs, rel(fr), c.os_sr);
        self.aenv.set(aa * s, ad * s, as_, rel(ar), c.os_sr);
    }

    /// Adds this voice's output to `out` (oversampled), with `wm` the wheel-mod signal already
    /// scaled by the wheel and `noise` the shared noise source.
    pub fn render(&mut self, c: &Ctl, wm: &[f32], noise: &[f32], out: &mut [f32]) {
        if !self.active() {
            return;
        }
        let inv_sr = 1.0 / c.os_sr;
        let cents = c.vintage * crate::curves::VINTAGE_CENTS * 0.01;
        let off_a = c.pitch_offset + self.detune + self.slop.pitch_a * cents + c.a_semis;
        let off_b = c.pitch_offset + self.detune + self.slop.pitch_b * cents + c.b_semis
            - if c.b_low { LOW_FREQ_SEMIS } else { 0.0 };
        let cut_base = c.cutoff_oct
            + self.slop.cutoff * c.vintage * crate::curves::VINTAGE_CUTOFF_OCT
            + c.vel_oct * self.vel;
        let amp = 1.0 - c.amp_vel * (1.0 - self.vel);
        for i in 0..out.len() {
            self.pitch += (self.target - self.pitch) * c.glide;
            let fe = self.fenv.step();
            let ae = self.aenv.step();
            let w = wm[i];
            let pm = c.pm_fenv * fe + c.pm_oscb * self.ob_last;

            let mut b_note = if c.b_kbd { self.pitch } else { KBD_OFF_NOTE } + off_b;
            let mut b_shape = c.b_shape;
            if c.wm_freq_b {
                b_note += w * WMOD_FREQ_SEMIS;
            }
            if c.wm_pw_b {
                b_shape.duty += w * WMOD_PW;
            }
            let (ob, wrap) = self.osc_b.step(&b_shape, note_hz(b_note) * inv_sr, None);

            let mut a_note = self.pitch + off_a;
            let mut a_shape = c.a_shape;
            if c.pm_freq_a {
                a_note += pm * PMOD_FREQ_SEMIS;
            }
            if c.pm_pw_a {
                a_shape.duty += pm * PMOD_PW;
            }
            if c.wm_freq_a {
                a_note += w * WMOD_FREQ_SEMIS;
            }
            if c.wm_pw_a {
                a_shape.duty += w * WMOD_PW;
            }
            let (oa, _) = self.osc_a.step(
                &a_shape,
                note_hz(a_note) * inv_sr,
                if c.sync { wrap } else { None },
            );
            self.ob_last = ob;

            let mix = oa * c.mix_a + ob * c.mix_b + noise[i] * c.mix_n;

            let mut cut = cut_base
                + c.fenv_oct * fe
                + c.kbd_track * (self.pitch - TRACK_REF_NOTE) * (1.0 / 12.0);
            if c.pm_filter {
                cut += pm * PMOD_FILTER_OCT;
            }
            if c.wm_filter {
                cut += w * WMOD_FILTER_OCT;
            }
            self.filt.set(cut.clamp(2.0, 15.5).exp2(), c.k, c.os_sr);
            let y = self.filt.process(mix * 0.5);
            out[i] += y * ae * amp;
        }
    }
}
