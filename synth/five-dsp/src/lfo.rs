//! The global low-frequency oscillator and the noise source.

#[derive(Clone, Copy, Debug, Default)]
pub struct Lfo {
    pub phase: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LfoShape {
    pub saw: bool,
    pub tri: bool,
    pub square: bool,
}

impl Lfo {
    /// Advances by `inc` cycles and returns the sum of the enabled shapes, each ±1. With
    /// several on, the sum is scaled back so the peak stays at 1.
    #[inline]
    pub fn step(&mut self, inc: f32, s: LfoShape) -> f32 {
        let p = self.phase;
        self.phase = (p + inc).fract();
        let mut v = 0.0;
        let mut n = 0.0;
        if s.saw {
            v += 2.0 * p - 1.0;
            n += 1.0;
        }
        if s.tri {
            v += 4.0 * (p - 0.5).abs() - 1.0;
            n += 1.0;
        }
        if s.square {
            v += if p < 0.5 { 1.0 } else { -1.0 };
            n += 1.0;
        }
        if n > 1.0 { v / n } else { v }
    }
}

/// White noise from a 32-bit xorshift, uniform in -1..1.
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

    #[inline]
    pub fn next(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 * (2.0 / 16_777_216.0) - 1.0
    }
}
