//! A 4-pole low-pass ladder in zero-delay-feedback form (Zavalishin, "The Art of VA Filter
//! Design", ch. 5): four trapezoidal one-poles whose global feedback loop is solved per sample,
//! with a saturating input stage so high resonance stays bounded and self-oscillates cleanly.

#[derive(Clone, Copy, Debug, Default)]
pub struct Ladder {
    s: [f32; 4],
    g: f32,
    k: f32,
    comp: f32,
}

/// Cheap tanh, exact enough for a saturator (Padé 3/2, clamped).
#[inline]
pub fn soft_clip(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

/// How much of the passband the resonance takes away is given back (0 none, 1 all).
pub const BASS_COMP: f32 = 0.5;

impl Ladder {
    pub fn reset(&mut self) {
        self.s = [0.0; 4];
    }

    /// Cutoff in Hz at `sr` and feedback `k` (0..~4.5; 4 is the self-oscillation threshold).
    #[inline]
    pub fn set(&mut self, cutoff: f32, k: f32, sr: f32) {
        let fc = cutoff.clamp(5.0, sr * 0.45);
        self.g = (std::f32::consts::PI * fc / sr).tan();
        self.k = k.max(0.0);
        self.comp = 1.0 + BASS_COMP * self.k;
    }

    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let g = self.g;
        let gg = g / (1.0 + g);
        let b = 1.0 / (1.0 + g);
        let [s1, s2, s3, s4] = self.s;
        let g2 = gg * gg;
        let g4 = g2 * g2;
        // y4 = G^4 u + S, with S the states' contribution through the remaining stages.
        let sig = gg * gg * gg * b * s1 + g2 * b * s2 + gg * b * s3 + b * s4;
        let x = x * self.comp;
        let y4_lin = (g4 * x + sig) / (1.0 + self.k * g4);
        let u = soft_clip(x - self.k * y4_lin);
        let mut v = u;
        for s in self.s.iter_mut() {
            let w = (v - *s) * gg;
            let y = w + *s;
            *s = y + w;
            v = y;
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gain_at(f: f32, cutoff: f32, k: f32, sr: f32) -> f32 {
        let mut l = Ladder::default();
        l.set(cutoff, k, sr);
        let n = (sr * 0.5) as usize;
        let mut peak = 0.0f32;
        for i in 0..n {
            let x =
                0.05 * (2.0 * std::f64::consts::PI * f as f64 * i as f64 / sr as f64).sin() as f32;
            let y = l.process(x);
            if i > n / 2 {
                peak = peak.max(y.abs());
            }
        }
        peak / 0.05 / l.comp
    }

    #[test]
    fn four_poles_give_24_db_per_octave() {
        let sr = 96000.0;
        let a = gain_at(4000.0, 500.0, 0.0, sr);
        let b = gain_at(8000.0, 500.0, 0.0, sr);
        let db = 20.0 * (a / b).log10();
        assert!((db - 24.0).abs() < 2.0, "{db} dB/oct");
    }

    #[test]
    fn unresonant_cutoff_is_minus_12_db_at_fc() {
        // Four coincident one-poles: each -3 dB at fc.
        let g = gain_at(1000.0, 1000.0, 0.0, 96000.0);
        let db = 20.0 * g.log10();
        assert!((db + 12.0).abs() < 1.0, "{db}");
    }

    #[test]
    fn high_feedback_self_oscillates_near_cutoff() {
        let sr = 96000.0;
        let mut l = Ladder::default();
        l.set(1000.0, 4.3, sr);
        let mut y = Vec::new();
        let mut x = 0.01;
        for _ in 0..(sr as usize) {
            y.push(l.process(x));
            x = 0.0;
        }
        let tail = &y[y.len() / 2..];
        let peak = tail.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(peak > 0.1 && peak < 3.0, "peak {peak}");
        let crossings = tail
            .windows(2)
            .filter(|w| w[0] < 0.0 && w[1] >= 0.0)
            .count();
        let f = crossings as f32 / 0.5;
        assert!((f - 1000.0).abs() < 100.0, "oscillates at {f} Hz");
    }
}
