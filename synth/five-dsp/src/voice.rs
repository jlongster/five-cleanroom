//! One voice: two oscillators, noise, mixer, ladder filter, two envelopes and the poly-mod
//! routing, run at the oversampled rate (spec/signal_flow.md).

use crate::curves as c;
use crate::env::Env;
use crate::filter::{Ladder, OSC_K};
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
    /// Osc B as the Poly-Mod source (triangle ±1, saw and pulse unipolar): the waveform part
    /// and its DC offset.
    pub b_mod_shape: Shape,
    pub b_mod_dc: f32,
    pub b_low: bool,
    pub b_kbd: bool,
    pub mix_a: f32,
    pub mix_b: f32,
    pub mix_n: f32,
    /// log2 of the cutoff knob's Hz.
    pub cutoff_oct: f32,
    pub res_display: f32,
    /// Octaves at full filter envelope.
    pub env_oct: f32,
    pub kbd_track: bool,
    /// Poly-Mod amounts, display units 0 … 10.
    pub pm_env: f32,
    pub pm_b: f32,
    pub pm_freq_a: bool,
    pub pm_pw_a: bool,
    pub pm_filter: bool,
    pub wm_freq_a: bool,
    pub wm_freq_b: bool,
    pub wm_pw_a: bool,
    pub wm_pw_b: bool,
    pub wm_filter: bool,
    /// Glide speed in semitones per sample (infinite = none).
    pub glide_rate: f32,
    /// Tune plus pitch bend, semitones.
    pub pitch_offset: f32,
    pub unison: bool,
    pub detune_display: f32,
    /// Dispersion displays: pitch, pw, cutoff, resonance, env, mod, level.
    pub disp: [f32; 7],
    /// Envelope times in seconds and sustain: (a, d, s, r).
    pub fenv: [f32; 4],
    pub aenv: [f32; 4],
}

#[derive(Clone, Debug, Default)]
pub struct Voice {
    /// Which of the five voices this is (picks its dispersion offsets).
    pub index: usize,
    pub note: u8,
    pub gate: bool,
    /// Held by the sustain pedal after its key came up.
    pub sustained: bool,
    pub started: u64,
    pub released: u64,
    /// Current and target pitch in semitones (MIDI note numbers).
    pub pitch: f32,
    pub target: f32,
    osc_a: Osc,
    osc_b: Osc,
    osc_b_mod: Osc,
    filt: Ladder,
    pub fenv: Env,
    pub aenv: Env,
    ob_mod_last: f32,
    /// A new note: nudge a self-oscillating filter so it starts at once.
    kick: bool,
    // Per-block values.
    off_a: f32,
    off_b: f32,
}

#[inline]
fn note_hz(n: f32) -> f32 {
    440.0 * ((n - 69.0) * (1.0 / 12.0)).exp2()
}

/// The steady self-oscillation peak at the filter output is about 0.603·sat (feedback 4.4, tanh).
const SAT_PER_PEAK: f32 = 1.0 / 0.603;
pub const SELF_OSC_CAL: f32 = 0.943;

impl Voice {
    pub fn new(index: usize) -> Voice {
        // Free-running oscillators start at different phases per voice.
        let pa = (index as f32 * 0.37 + 0.11).fract();
        let pb = (index as f32 * 0.61 + 0.29).fract();
        Voice { index, osc_a: Osc::new(pa), osc_b: Osc::new(pb), osc_b_mod: Osc::new(pb), ..Default::default() }
    }

    pub fn active(&self) -> bool {
        self.aenv.active()
    }

    /// Gate on at `note`, gliding from `from` if given.
    pub fn start(&mut self, note: u8, stamp: u64, from: Option<f32>) {
        self.note = note;
        self.target = note as f32;
        self.pitch = from.unwrap_or(self.target);
        self.gate = true;
        self.sustained = false;
        self.started = stamp;
        self.kick = true;
        self.fenv.gate_on();
        self.aenv.gate_on();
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

    /// Per-block setup: envelope times with this voice's spread, and pitch offsets.
    pub fn prepare(&mut self, c: &Ctl) {
        let i = self.index % c::VOICES;
        let s = (1.0 + c::DISP_ENV[i] * c.disp[4]).max(0.05);
        let [fa, fd, fs, fr] = c.fenv;
        let [aa, ad, as_, ar] = c.aenv;
        self.fenv.set(fa * s, fd * s, fs, fr * s, c.os_sr);
        self.aenv.set(aa * s, ad * s, as_, ar * s, c.os_sr);
        let uni = if c.unison { c::UNISON_CENTS[i] * c.detune_display * 0.01 } else { 0.0 };
        let base = c.pitch_offset + uni;
        let a = base + c.a_semis + c::DISP_PITCH_A_CENTS[i] * c.disp[0] * 0.01;
        let b = base + c.b_semis + c::DISP_PITCH_B_CENTS[i] * c.disp[0] * 0.01
            - if c.b_low { c::LOW_FREQ_SEMIS } else { 0.0 };
        let b_note = if c.b_kbd { self.pitch } else { c::KBD_OFF_NOTE };
        // The tracking error follows the sounding pitch (ignoring fast modulation).
        let b_err = c::tracking_error_semis(b_note + b);
        self.off_a = a + c::tracking_error_semis(self.pitch + a);
        self.off_b = b + b_err;
    }

    /// Adds this voice's output to `out` (oversampled), with `wm` the wheel-mod signal already
    /// scaled by the wheel (triangle-peak units) and `noise` the shared noise source.
    pub fn render(&mut self, c: &Ctl, wm: &[f32], noise: &[f32], out: &mut [f32]) {
        if !self.active() {
            return;
        }
        let i = self.index % c::VOICES;
        let inv_sr = 1.0 / c.os_sr;
        let mod_scale = 1.0 + c::DISP_MOD[i] * c.disp[5];
        self.filt.set_delay(c::FEEDBACK_DELAY_S * c.os_sr);
        let level = 1.0 + c::DISP_LEVEL[i] * c.disp[6];
        let pw_off = -c::DISP_PW_HIGH[i] * c.disp[1];
        let cut_base = c.cutoff_oct + c::DISP_CUTOFF_CENTS[i] * c.disp[2] / 1200.0;
        let res = (c.res_display + c::DISP_RES[i] * c.disp[3]).clamp(0.0, 10.0);
        let self_osc = res >= c::SELF_OSC_DISPLAY;
        let (k_lin, sat) = if self_osc {
            let rms = c::lerp_table(c::SELF_OSC_RMS, res);
            (OSC_K, rms * std::f32::consts::SQRT_2 * SAT_PER_PEAK * SELF_OSC_CAL)
        } else {
            (c::resonance_k(res), 0.0)
        };
        let b_mod = c.pm_b > 0.0;
        for n in 0..out.len() {
            if self.pitch != self.target {
                let d = self.target - self.pitch;
                self.pitch = if d.abs() <= c.glide_rate { self.target } else { self.pitch + c.glide_rate * d.signum() };
            }
            let fe = self.fenv.step();
            let ae = self.aenv.step();
            let w = wm[n] * mod_scale;
            let pe = c.pm_env * fe;
            let pb = c.pm_b * (self.ob_mod_last + c.b_mod_dc);

            let mut b_note = if c.b_kbd { self.pitch } else { c::KBD_OFF_NOTE } + self.off_b;
            let mut b_shape = c.b_shape;
            b_shape.duty += pw_off;
            if c.wm_freq_b {
                b_note += w * c::WMOD_FREQ_SEMIS;
            }
            if c.wm_pw_b {
                b_shape.duty += w * c::WMOD_PW;
            }
            let inc_b = note_hz(b_note) * inv_sr;
            let (ob, wrap) = self.osc_b.step(&b_shape, inc_b, None);
            if b_mod {
                let mut ms = c.b_mod_shape;
                ms.duty = b_shape.duty;
                self.ob_mod_last = self.osc_b_mod.step(&ms, inc_b, None).0;
            }

            let mut a_note = self.pitch + self.off_a;
            let mut a_shape = c.a_shape;
            a_shape.duty += pw_off;
            if c.pm_freq_a {
                a_note += pe * c::PMOD_ENV_SEMIS + pb * c::PMOD_B_SEMIS;
            }
            if c.pm_pw_a {
                a_shape.duty += pe * c::PMOD_ENV_PW + pb * c::PMOD_B_PW;
            }
            if c.wm_freq_a {
                a_note += w * c::WMOD_FREQ_SEMIS;
            }
            if c.wm_pw_a {
                a_shape.duty += w * c::WMOD_PW;
            }
            a_shape.duty = a_shape.duty.max(0.0);
            let (oa, _) = self.osc_a.step(&a_shape, note_hz(a_note) * inv_sr, if c.sync { wrap } else { None });

            let mix = oa * c.mix_a + ob * c.mix_b + noise[n] * c.mix_n;
            if self.kick {
                if self_osc {
                    self.filt.excite(0.05 * sat);
                }
                self.kick = false;
            }

            let mut cut = cut_base + c.env_oct * fe;
            if c.kbd_track {
                cut += (self.pitch - c::TRACK_REF_NOTE) * (1.0 / 12.0);
            }
            if c.pm_filter {
                let b_oct = if pb >= 0.0 { c::PMOD_B_OCT_UP } else { c::PMOD_B_OCT_DOWN };
                cut += pe * c::PMOD_ENV_OCT + pb * b_oct;
            }
            if c.wm_filter {
                cut += w * c::WMOD_FILTER_OCT;
            }
            let fc = cut.clamp(1.0, 16.0).exp2();
            let fade = if self_osc { c::lerp_table(c::SELF_OSC_FADE, fc) } else { 0.0 };
            let y = if fade > 0.0 {
                // Above about 9 kHz the oscillation stays near 9 kHz and fades out by 18 kHz.
                let f_osc = if fc > 9250.0 { c::lerp_table(c::SELF_OSC_FREQ, fc) } else { fc };
                let sh = c::filter_shape(f_osc);
                let s = sat * fade * c::self_osc_path_comp(f_osc);
                self.filt.set_tuned(f_osc, sh.t, k_lin * sh.k_mul, s, c.os_sr);
                self.filt.process(mix)
            } else if self_osc {
                // Too high to oscillate: a resonant filter just below the threshold.
                let sh = c::filter_shape(fc);
                let k = c::resonance_k(c::SELF_OSC_DISPLAY) * sh.k_mul * c::lerp_table(c::FEEDBACK_K_MUL, fc);
                self.filt.set_tuned(fc, sh.t, k, 0.0, c.os_sr);
                self.filt.process(mix)
            } else {
                let sh = c::filter_shape(fc);
                let k = k_lin * sh.k_mul * c::lerp_table(c::FEEDBACK_K_MUL, fc);
                self.filt.set_tuned(fc, sh.t, k, 0.0, c.os_sr);
                self.filt.process(mix)
            };
            out[n] += y * ae * level;
        }
    }
}
