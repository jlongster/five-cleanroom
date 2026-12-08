//! A 4-pole low-pass ladder in zero-delay-feedback form (Zavalishin, "The Art of VA Filter
//! Design", ch. 5): four trapezoidal one-poles whose global feedback loop is solved per sample.
//!
//! Below self-oscillation it is linear, as the spec measures (no drive, no passband
//! compensation: DC gain 1/(1+k)). For self-oscillation the feedback gain sits a little above
//! 4 and a soft saturator in the feedback path sets the amplitude, so the oscillation is a near
//! sine whose level the caller chooses.
//!
//! The feedback can be delayed by a fraction of a sample or more (`set_delay`): the reference's
//! high-cutoff response is that of a ladder whose feedback lags by about 9 µs (spec/filter.md,
//! fitted in `curves::filter_shape`).

#[derive(Clone, Copy, Debug, Default)]
pub struct Ladder {
    s: [f32; 4],
    g: f32,
    k: f32,
    /// Feedback saturator scale; 0 = linear.
    sat: f32,
    /// Feedback delay in samples (0 = the ideal zero-delay loop), and the last outputs.
    delay: f32,
    hist: [f32; 3],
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
        self.hist = [0.0; 3];
    }

    /// Delays the feedback by `samples` (0 … 3, linear interpolation). Part of a sample is
    /// solved implicitly with the loop.
    #[inline]
    pub fn set_delay(&mut self, samples: f32) {
        self.delay = samples.clamp(0.0, 3.0);
    }

    /// Sets the stages so the digital loop (with its feedback delay) turns through 180° at
    /// `fc`, as the analog design with stage ratio `1/t` does, and scales `k` for the
    /// interpolated delay's small loss there, so the loop's threshold stays where it is.
    #[inline]
    pub fn set_tuned(&mut self, fc: f32, t: f32, k: f32, sat: f32, sr: f32) {
        let fc = fc.clamp(5.0, sr * 0.45);
        let w = std::f32::consts::PI * fc / sr;
        self.g = (w.tan() / t.max(1e-3)).min(20.0);
        let d = self.delay.fract();
        let (s, c) = (2.0 * w).sin_cos();
        let interp = (((1.0 - d) + d * c).powi(2) + (d * s).powi(2)).sqrt();
        self.k = k.max(0.0) / interp.max(0.5);
        self.sat = sat.max(0.0);
    }

    /// The delayed output as `a·y_now + c`.
    #[inline]
    fn delayed(&self) -> (f32, f32) {
        let d = self.delay;
        let [y1, y2, y3] = self.hist;
        if d < 1.0 {
            (1.0 - d, d * y1)
        } else if d < 2.0 {
            (0.0, (2.0 - d) * y1 + (d - 1.0) * y2)
        } else {
            (0.0, (3.0 - d) * y2 + (d - 2.0) * y3)
        }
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
        let (a, c) = self.delayed();
        let u = if self.sat > 0.0 {
            // Feedback through the saturator, evaluated at the linear estimate.
            let kl = self.k.min(4.0);
            let y4 = (g4 * (x - kl * c) + sig) / (1.0 + kl * a * g4);
            let s = self.sat;
            let yd = a * y4 + c;
            x - self.k * s * (((yd / s) + ASYM).tanh() - ASYM.tanh())
        } else {
            let y4 = (g4 * (x - self.k * c) + sig) / (1.0 + self.k * a * g4);
            x - self.k * (a * y4 + c)
        };
        let mut v = u;
        for s in self.s.iter_mut() {
            let w = (v - *s) * gg;
            let y = w + *s;
            *s = y + w;
            v = y;
        }
        self.hist = [v, self.hist[0], self.hist[1]];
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
