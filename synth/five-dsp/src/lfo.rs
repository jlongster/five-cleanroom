//! The global low-frequency oscillator and the noise source (spec/modulation.md, mixer.md).

use crate::curves::{LFO_RAMP_PEAK, LFO_SQUARE_PEAK, LFO_TRI_NEG};

#[derive(Clone, Copy, Debug, Default)]
pub struct Lfo {
    pub phase: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LfoShape {
    pub ramp: bool,
    pub tri: bool,
    pub square: bool,
}

impl LfoShape {
    /// Mix weights (triangle, square, ramp) for the switches that are on.
    fn weights(self) -> (f32, f32, f32) {
        match (self.tri, self.square, self.ramp) {
            (true, true, true) => (0.6, 0.3, 0.3),
            (true, true, false) => (0.95, 0.5, 0.0),
            (true, false, true) => (0.7, 0.0, 0.5),
            (false, true, true) => (0.0, 0.5, 0.5),
            (t, s, r) => (t as u8 as f32, s as u8 as f32, r as u8 as f32),
        }
    }
}

impl Lfo {
    /// Advances by `inc` cycles and returns the LFO in triangle-peak units: the triangle spans
    /// −0.823 … +1 (rising over the first half), the square 0 … 2.31 (high while the triangle
    /// rises), the ramp 0 … 3.52 (resetting at the triangle's peak).
    #[inline]
    pub fn step(&mut self, inc: f32, s: LfoShape) -> f32 {
        let p = self.phase;
        self.phase = (p + inc).fract();
        let (wt, ws, wr) = s.weights();
        let mut v = 0.0;
        if wt > 0.0 {
            let t = if p < 0.5 { 4.0 * p - 1.0 } else { 3.0 - 4.0 * p };
            v += wt * if t >= 0.0 { t } else { LFO_TRI_NEG * t };
        }
        if ws > 0.0 && p < 0.5 {
            v += ws * LFO_SQUARE_PEAK;
        }
        if wr > 0.0 {
            v += wr * (p + 0.5).fract() * LFO_RAMP_PEAK;
        }
        v
    }
}

/// White noise from a 32-bit xorshift: the sum of three uniforms, near Gaussian, unit variance.
#[derive(Clone, Copy, Debug)]
pub struct Noise {
    state: u32,
}

impl Noise {
    pub fn new(seed: u32) -> Noise {
        Noise { state: seed.max(1) }
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;
        x
    }

    /// Uniform in −1..1.
    #[inline]
    pub fn uniform(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 * (2.0 / 16_777_216.0) - 1.0
    }

    /// Near-Gaussian, unit variance.
    #[inline]
    pub fn next(&mut self) -> f32 {
        self.uniform() + self.uniform() + self.uniform()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(s: LfoShape) -> (f32, f32) {
        let mut l = Lfo::default();
        (0..1000).map(|_| l.step(0.001, s)).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)))
    }

    #[test]
    fn shapes_span_the_spec_ranges_in_semitones() {
        let st = |(a, b): (f32, f32)| (a * 4.01, b * 4.01);
        let (lo, hi) = st(range(LfoShape { tri: true, ..Default::default() }));
        assert!((lo + 3.30).abs() < 0.02 && (hi - 4.01).abs() < 0.02, "{lo} {hi}");
        let (lo, hi) = st(range(LfoShape { square: true, ..Default::default() }));
        assert!(lo.abs() < 1e-6 && (hi - 9.25).abs() < 0.02);
        let (lo, hi) = st(range(LfoShape { ramp: true, ..Default::default() }));
        assert!(lo.abs() < 0.02 && (hi - 14.1).abs() < 0.05);
    }

    #[test]
    fn noise_has_unit_variance() {
        let mut n = Noise::new(7);
        let v: f32 = (0..100_000).map(|_| n.next().powi(2)).sum::<f32>() / 100_000.0;
        assert!((v - 1.0).abs() < 0.02, "{v}");
    }
}
