//! 2× oversampling: voices run at twice the output rate and a linear-phase half-band FIR
//! (windowed sinc, Kaiser window) brings the mix back down.

pub const TAPS: usize = 63;

#[derive(Clone, Debug)]
pub struct Decimator {
    /// Non-zero odd-index taps (the half-band's other taps are zero but the centre).
    coef: [f32; TAPS],
    buf: [f32; 2 * TAPS],
    pos: usize,
}

fn bessel_i0(x: f64) -> f64 {
    let mut sum = 1.0;
    let mut term = 1.0;
    let mut k = 1.0;
    while term > 1e-12 * sum {
        term *= (x / (2.0 * k)) * (x / (2.0 * k));
        sum += term;
        k += 1.0;
    }
    sum
}

impl Default for Decimator {
    fn default() -> Self {
        Decimator::new()
    }
}

impl Decimator {
    pub fn new() -> Decimator {
        let beta = 9.0;
        let m = (TAPS - 1) as f64 / 2.0;
        let mut coef = [0.0f32; TAPS];
        let mut sum = 0.0;
        for (i, c) in coef.iter_mut().enumerate() {
            let n = i as f64 - m;
            let sinc = if n == 0.0 {
                0.5
            } else {
                (std::f64::consts::PI * n / 2.0).sin() / (std::f64::consts::PI * n)
            };
            let r = n / m;
            let w = bessel_i0(beta * (1.0 - r * r).max(0.0).sqrt()) / bessel_i0(beta);
            *c = (sinc * w) as f32;
            sum += sinc * w;
        }
        for c in coef.iter_mut() {
            *c /= sum as f32;
        }
        Decimator {
            coef,
            buf: [0.0; 2 * TAPS],
            pos: 0,
        }
    }

    #[inline]
    fn push(&mut self, x: f32) {
        self.buf[self.pos] = x;
        self.buf[self.pos + TAPS] = x;
        self.pos = if self.pos + 1 == TAPS {
            0
        } else {
            self.pos + 1
        };
    }

    /// Takes two input samples and gives one output sample.
    #[inline]
    pub fn process(&mut self, a: f32, b: f32) -> f32 {
        self.push(a);
        self.push(b);
        let w = &self.buf[self.pos..self.pos + TAPS];
        let mut acc = 0.0;
        for (x, c) in w.iter().zip(self.coef.iter()) {
            acc += x * c;
        }
        acc
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gain(f: f32) -> f32 {
        let sr2 = 96000.0;
        let mut d = Decimator::new();
        let mut peak = 0.0f32;
        for i in 0..4000 {
            let x = |j: usize| (2.0 * std::f32::consts::PI * f * j as f32 / sr2).sin();
            let y = d.process(x(2 * i), x(2 * i + 1));
            if i > 200 {
                peak = peak.max(y.abs());
            }
        }
        peak
    }

    #[test]
    fn passes_audio_and_stops_images() {
        assert!((gain(1000.0) - 1.0).abs() < 0.01);
        assert!(gain(18000.0) > 0.9);
        assert!(gain(30000.0) < 0.01, "{}", gain(30000.0));
    }
}
