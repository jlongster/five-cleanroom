//! The ADSR the spec measures (spec/envelopes.md).
//!
//! Attack charges toward L = 2.3106 and stops at 1, from wherever the level is. Decay and
//! release follow the logistic-shaped g(t) = 1 / (b + (1 − b)·e^(λt)), b = 0.84842,
//! λ = 8.46 / T: gentle at first, then exponential; T is the time to fall about 57 dB.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Stage {
    #[default]
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

pub const ATTACK_TARGET: f32 = 2.3106;
pub const LOGISTIC_B: f32 = 0.84842;
pub const LOGISTIC_LT: f32 = 8.46;
/// The shortest attack that is actually reached (spec: knob 0 measures ≈2.4 ms to 99 %).
pub const MIN_ATTACK_S: f32 = 0.0015;
/// Below this in release the envelope is idle (−100 dB).
pub const FLOOR: f32 = 1e-5;

/// Per-sample coefficient for an attack that rises from 0 to 1 in `secs`.
#[inline]
pub fn attack_coef(secs: f32, sr: f32) -> f32 {
    let n = (secs.max(MIN_ATTACK_S) * sr).max(1.0);
    let tau = n / (ATTACK_TARGET / (ATTACK_TARGET - 1.0)).ln();
    1.0 - (-1.0 / tau).exp()
}

/// Per-sample growth of e^(λt) for a decay or release of `secs`.
#[inline]
pub fn logistic_rate(secs: f32, sr: f32) -> f32 {
    (LOGISTIC_LT / (secs.max(1e-4) * sr)).exp()
}

/// The unit decay/release curve at time t for display time T.
pub fn g(t: f32, secs: f32) -> f32 {
    1.0 / (LOGISTIC_B + (1.0 - LOGISTIC_B) * (LOGISTIC_LT * t / secs).exp())
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Env {
    pub level: f32,
    pub stage: Stage,
    attack: f32,
    decay: f32,
    release: f32,
    sustain: f32,
    /// e^(λt) of the current decay or release.
    e: f32,
    /// The level the decay or release started from.
    from: f32,
}

impl Env {
    /// Sets the stage times (seconds) and sustain level.
    pub fn set(&mut self, a: f32, d: f32, s: f32, r: f32, sr: f32) {
        self.attack = attack_coef(a, sr);
        self.decay = logistic_rate(d, sr);
        self.sustain = s.clamp(0.0, 1.0);
        self.release = logistic_rate(r, sr);
    }

    /// Gate on: attack from wherever the level is.
    pub fn gate_on(&mut self) {
        self.stage = Stage::Attack;
    }

    /// Gate off: release from wherever the level is.
    pub fn gate_off(&mut self) {
        if self.stage != Stage::Idle {
            self.stage = Stage::Release;
            self.from = self.level;
            self.e = 1.0;
        }
    }

    pub fn kill(&mut self) {
        self.stage = Stage::Idle;
        self.level = 0.0;
    }

    pub fn active(&self) -> bool {
        self.stage != Stage::Idle
    }

    #[inline]
    fn curve(&mut self, rate: f32) -> f32 {
        self.e *= rate;
        1.0 / (LOGISTIC_B + (1.0 - LOGISTIC_B) * self.e)
    }

    #[inline]
    pub fn step(&mut self) -> f32 {
        match self.stage {
            Stage::Idle => {}
            Stage::Attack => {
                self.level += (ATTACK_TARGET - self.level) * self.attack;
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = Stage::Decay;
                    self.from = 1.0;
                    self.e = 1.0;
                }
            }
            Stage::Decay => {
                let g = self.curve(self.decay);
                self.level = self.sustain + (self.from - self.sustain) * g;
                if g < 1e-7 {
                    self.stage = Stage::Sustain;
                }
            }
            Stage::Sustain => self.level = self.sustain,
            Stage::Release => {
                let g = self.curve(self.release);
                self.level = self.from * g;
                if self.level < FLOOR || g < 1e-7 {
                    self.level = 0.0;
                    self.stage = Stage::Idle;
                }
            }
        }
        self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48000.0;

    fn time_to(e: &mut Env, until: impl Fn(&Env) -> bool) -> f32 {
        let mut n = 0;
        while !until(e) && n < 10_000_000 {
            e.step();
            n += 1;
        }
        n as f32 / SR
    }

    #[test]
    fn attack_reaches_peak_at_its_display_time_and_is_convex() {
        for ta in [0.015f32, 0.357, 1.21] {
            let mut e = Env::default();
            e.set(ta, 1.0, 0.5, 1.0, SR);
            e.gate_on();
            let t10 = time_to(&mut e, |e| e.level >= 0.1);
            let t50 = t10 + time_to(&mut e, |e| e.level >= 0.5);
            let t = t50 + time_to(&mut e, |e| e.stage != Stage::Attack);
            assert!((t / ta - 1.0).abs() < 0.01, "{ta}: {t}");
            assert!((t10 / ta - 0.078).abs() < 0.005 && (t50 / ta - 0.430).abs() < 0.005, "{t10} {t50}");
        }
    }

    #[test]
    fn release_shape_matches_the_spec_milestones() {
        // −1 dB at 0.070·T, −6 at 0.239·T, −20 at 0.485·T, −40 at 0.766·T, −60 at 1.04·T.
        let t = 0.579;
        let mut e = Env::default();
        e.set(0.001, 0.1, 1.0, t, SR);
        e.gate_on();
        for _ in 0..48000 {
            e.step();
        }
        e.gate_off();
        let mut elapsed = 0.0;
        for (db, at) in [(-1.0f32, 0.070), (-6.0, 0.239), (-20.0, 0.485), (-40.0, 0.766), (-60.0, 1.04)] {
            let lin = 10f32.powf(db / 20.0);
            elapsed += time_to(&mut e, |e| e.level <= lin);
            assert!((elapsed / t - at).abs() < 0.01, "{db} dB at {} T", elapsed / t);
        }
    }

    #[test]
    fn decay_falls_to_sustain_and_release_scales_from_it() {
        let mut e = Env::default();
        e.set(0.001, 0.2, 0.3, 0.2, SR);
        e.gate_on();
        for _ in 0..(SR as usize) {
            e.step();
        }
        assert!((e.level - 0.3).abs() < 1e-4);
        e.gate_off();
        let t = time_to(&mut e, |e| e.level <= 0.3 * 0.1);
        assert!((t / 0.2 - 0.485).abs() < 0.01, "{t}");
        let t = time_to(&mut e, |e| !e.active());
        assert!(t < 1.0);
    }

    #[test]
    fn retrigger_attacks_from_the_current_level() {
        // envelopes.md: attack 1.21 s, from 0.72 to the peak takes τA·ln((L−0.72)/(L−1)).
        let mut e = Env::default();
        e.set(1.21, 1.0, 1.0, 1.0, SR);
        e.level = 0.72;
        e.stage = Stage::Release;
        e.gate_on();
        let t = time_to(&mut e, |e| e.stage != Stage::Attack);
        let tau = 1.21 / (ATTACK_TARGET / (ATTACK_TARGET - 1.0)).ln();
        let want = tau * ((ATTACK_TARGET - 0.72) / (ATTACK_TARGET - 1.0)).ln();
        assert!((t - want).abs() < 0.002, "{t} vs {want}");
    }
}
