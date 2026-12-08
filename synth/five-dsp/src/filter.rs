//! A 4-pole low-pass ladder in zero-delay-feedback form (Zavalishin, "The Art of VA Filter
//! Design", ch. 5): four trapezoidal one-poles whose global feedback loop is solved per sample.
//!
//! Below self-oscillation it is linear, as the spec measures (no drive, no passband
//! compensation: DC gain 1/(1+k)). For self-oscillation the feedback gain sits a little above
//! 4 and a soft saturator in the feedback path sets the amplitude, so the oscillation is a near
//! sine whose level the caller chooses.

#[derive(Clone, Copy, Debug, Default)]
pub struct Ladder {
    s: [f32; 4],
    g: f32,
    k: f32,
    /// Feedback saturator scale; 0 = linear.
    sat: f32,
}

/// Cheap tanh, exact enough for a saturator (Padé 3/2, clamped).
#[inline]
pub fn soft_clip(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

/// Feedback gain while self-oscillating.
pub const OSC_K: f32 = 4.4;
/// Even-harmonic asymmetry of the saturator.
pub const ASYM: f32 = 0.03;

impl Ladder {
    pub fn reset(&mut self) {
        self.s = [0.0; 4];
    }

    /// Sets every stage to `a`, so a self-oscillating filter starts at once.
    pub fn excite(&mut self, a: f32) {
        self.s = [a; 4];
    }

    /// Cutoff in Hz at `sr`, feedback `k`, and the saturator scale (0 for a linear filter).
    #[inline]
    pub fn set(&mut self, cutoff: f32, k: f32, sat: f32, sr: f32) {
        let fc = cutoff.clamp(5.0, sr * 0.45);
        self.g = (std::f32::consts::PI * fc / sr).tan();
        self.k = k.max(0.0);
        self.sat = sat.max(0.0);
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
        let u = if self.sat > 0.0 {
            // Feedback through the saturator, evaluated at the linear estimate.
            let y4 = (g4 * x + sig) / (1.0 + 4.0 * g4);
            let s = self.sat;
            x - self.k * s * (((y4 / s) + ASYM).tanh() - ASYM.tanh())
        } else {
            let y4 = (g4 * x + sig) / (1.0 + self.k * g4);
            x - self.k * y4
        };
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
        l.set(cutoff, k, 0.0, sr);
        let n = (sr * 0.5) as usize;
        let mut peak = 0.0f32;
        for i in 0..n {
            let x = 0.05 * (2.0 * std::f64::consts::PI * f as f64 * i as f64 / sr as f64).sin() as f32;
            let y = l.process(x);
            if i > n / 2 {
                peak = peak.max(y.abs());
            }
        }
        peak / 0.05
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
    fn spec_response_shape_at_resonance_0() {
        // filter.md: −3 dB at 0.435·fc, −12 dB at fc.
        let db = |f| 20.0 * gain_at(f, 1000.0, 0.0, 96000.0).log10();
        assert!((db(435.0) + 3.0).abs() < 0.3, "{}", db(435.0));
        assert!((db(1000.0) + 12.0).abs() < 0.3, "{}", db(1000.0));
    }

    #[test]
    fn passband_falls_as_one_over_one_plus_k() {
        for k in [0.73f32, 2.05, 3.15, 3.89] {
            let g = gain_at(20.0, 800.0, k, 96000.0);
            let want = 1.0 / (1.0 + k);
            assert!((g / want - 1.0).abs() < 0.03, "k {k}: {g} vs {want}");
        }
    }

    #[test]
    fn saturated_feedback_self_oscillates_at_cutoff() {
        let sr = 96000.0;
        let mut l = Ladder::default();
        l.set(1000.0, OSC_K, 1.0, sr);
        let mut y = Vec::new();
        let mut x = 0.001;
        for _ in 0..(sr as usize) {
            y.push(l.process(x));
            x = 0.0;
        }
        let tail = &y[y.len() / 2..];
        let crossings = tail.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        let f = crossings as f32 / 0.5;
        assert!((f - 1000.0).abs() < 5.0, "oscillates at {f} Hz");
    }
}
