//! An analog-style ADSR: each stage is an RC charge toward a target, so segments are
//! exponential. Attack aims past full scale and stops at it (a comparator), which gives the
//! slightly convex attack of capacitor-based envelope generators.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Stage {
    #[default]
    Idle,
    Attack,
    Decay,
    Release,
}

/// Attack aims at this level and switches to decay on reaching 1.
pub const ATTACK_TARGET: f32 = 1.3;
/// Decay and release times are measured to this fraction of the way (90 %).
pub const TIME_FRACTION: f32 = 0.9;
/// Below this in release the envelope is idle (-80 dB).
pub const FLOOR: f32 = 1e-4;

/// Per-sample coefficient for a one-pole that gets `TIME_FRACTION` of the way in `secs`.
#[inline]
pub fn coef_for(secs: f32, sr: f32) -> f32 {
    let n = (secs * sr).max(1.0);
    1.0 - (-(-(1.0 - TIME_FRACTION).ln()) / n).exp()
}

/// Coefficient for an attack that rises from 0 to 1 in `secs`.
#[inline]
pub fn attack_coef(secs: f32, sr: f32) -> f32 {
    let n = (secs * sr).max(1.0);
    let tau = n / (ATTACK_TARGET / (ATTACK_TARGET - 1.0)).ln();
    1.0 - (-1.0 / tau).exp()
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Env {
    pub level: f32,
    pub stage: Stage,
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
}

impl Env {
    /// Sets stage coefficients from times in seconds.
    pub fn set(&mut self, a: f32, d: f32, s: f32, r: f32, sr: f32) {
        self.attack = attack_coef(a, sr);
        self.decay = coef_for(d, sr);
        self.sustain = s.clamp(0.0, 1.0);
        self.release = coef_for(r, sr);
    }

    /// Gate on: attack from wherever the level is (no reset to zero, as analog envelopes).
    pub fn gate_on(&mut self) {
        self.stage = Stage::Attack;
    }

    pub fn gate_off(&mut self) {
        if self.stage != Stage::Idle {
            self.stage = Stage::Release;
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
    pub fn step(&mut self) -> f32 {
        match self.stage {
            Stage::Idle => {}
            Stage::Attack => {
                self.level += (ATTACK_TARGET - self.level) * self.attack;
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => self.level += (self.sustain - self.level) * self.decay,
            Stage::Release => {
                self.level += -self.level * self.release;
                if self.level < FLOOR {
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

    #[test]
    fn stage_times_match_their_settings() {
        let sr = 48000.0;
        let mut e = Env::default();
        e.set(0.1, 0.5, 0.0, 0.3, sr);
        e.gate_on();
        let mut n = 0;
        while e.stage == Stage::Attack {
            e.step();
            n += 1;
        }
        assert!(
            (n as f32 / sr - 0.1).abs() < 0.002,
            "attack {}",
            n as f32 / sr
        );
        n = 0;
        while e.level > 0.1 {
            e.step();
            n += 1;
        }
        assert!(
            (n as f32 / sr - 0.5).abs() < 0.005,
            "decay {}",
            n as f32 / sr
        );
    }

    #[test]
    fn release_reaches_idle() {
        let sr = 48000.0;
        let mut e = Env::default();
        e.set(0.001, 0.1, 1.0, 0.05, sr);
        e.gate_on();
        for _ in 0..4800 {
            e.step();
        }
        assert!((e.level - 1.0).abs() < 1e-3);
        e.gate_off();
        let mut n = 0;
        while e.level > 0.1 {
            e.step();
            n += 1;
        }
        assert!((n as f32 / sr - 0.05).abs() < 0.001);
        for _ in 0..48000 {
            e.step();
        }
        assert!(!e.active());
    }
}
