//! A band-limited analog-style oscillator: saw, pulse and triangle (any mix), with hard sync and
//! audio-rate pitch modulation.
//!
//! Discontinuities are smoothed with two-sample polynomial BLEP residuals for steps and
//! BLAMP residuals for slope changes (Välimäki et al., "Antialiasing oscillators in subtractive
//! synthesis", 2007; Esqueda et al., "Rounding corners with BLAMP", 2016). Each event lands at
//! its exact fractional time, so sync and FM stay clean. The output runs one sample late, which
//! lets an event correct the sample before it.

/// Waveform weights and pulse duty for one oscillator.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shape {
    pub saw: f32,
    pub pulse: f32,
    pub tri: f32,
    /// Pulse duty, 0..1 (0.5 is square). Clamped away from 0 and 1.
    pub duty: f32,
}

impl Shape {
    #[inline]
    fn value(&self, p: f32) -> f32 {
        let saw = 2.0 * p - 1.0;
        let pulse = if p < self.duty { 1.0 } else { -1.0 };
        let tri = 4.0 * (p - 0.5).abs() - 1.0;
        self.saw * saw + self.pulse * pulse + self.tri * tri
    }

    /// Slope in output units per cycle.
    #[inline]
    fn slope(&self, p: f32) -> f32 {
        2.0 * self.saw + if p < 0.5 { -4.0 } else { 4.0 } * self.tri
    }
}

pub const MIN_DUTY: f32 = 0.002;

#[derive(Clone, Debug, Default)]
pub struct Osc {
    phase: f32,
    held: f32,
    held_corr: f32,
    next_corr: f32,
}

impl Osc {
    pub fn new(phase: f32) -> Osc {
        Osc {
            phase: phase.rem_euclid(1.0),
            ..Default::default()
        }
    }

    pub fn phase(&self) -> f32 {
        self.phase
    }

    pub fn reset(&mut self, phase: f32) {
        *self = Osc::new(phase);
    }

    /// An event `a` samples before the sample being made (0 < a ≤ 1): a value step `h` and a
    /// slope change `ds` (output units per sample).
    #[inline]
    fn event(&mut self, a: f32, h: f32, ds: f32) {
        let b = 1.0 - a;
        self.held_corr += h * 0.5 * a * a + ds * a * a * a * (1.0 / 6.0);
        self.next_corr += -h * 0.5 * b * b + ds * b * b * b * (1.0 / 6.0);
    }

    /// Runs the phase from `t0` to `t1` (fractions of this sample interval), placing every edge
    /// it crosses. Returns the `a` of a wrap, if it wrapped.
    #[inline]
    fn advance(&mut self, s: &Shape, inc: f32, t0: f32, t1: f32) -> Option<f32> {
        let mut wrapped = None;
        let mut t = t0;
        let mut p = self.phase;
        loop {
            let end = p + inc * (t1 - t);
            let seg_end = end.min(1.0);
            // Edges inside (p, seg_end], in order.
            let (e1, e2) = if s.duty <= 0.5 {
                (s.duty, 0.5)
            } else {
                (0.5, s.duty)
            };
            for (i, e) in [e1, e2].into_iter().enumerate() {
                if i == 1 && e == e1 {
                    continue;
                }
                if p < e && e <= seg_end {
                    let te = t + (e - p) / inc;
                    let a = 1.0 - te;
                    if e == s.duty {
                        self.event(a, -2.0 * s.pulse, 0.0);
                    }
                    if e == 0.5 {
                        self.event(a, 0.0, 8.0 * s.tri * inc);
                    }
                }
            }
            if end < 1.0 {
                p = end;
                break;
            }
            let te = t + (1.0 - p) / inc;
            let a = 1.0 - te;
            self.event(a, -2.0 * s.saw + 2.0 * s.pulse, -8.0 * s.tri * inc);
            wrapped = Some(a);
            t = te;
            p = 0.0;
            if t >= t1 {
                break;
            }
        }
        self.phase = p;
        wrapped
    }

    /// Makes one sample. `inc` is cycles per sample (clamped to 0..0.5). `sync` is `a` of a
    /// master's wrap this sample (0 < a ≤ 1), which resets the phase there. Returns the output
    /// (one sample late) and the `a` of this oscillator's own wrap, for a slave.
    #[inline]
    pub fn step(&mut self, s: &Shape, inc: f32, sync: Option<f32>) -> (f32, Option<f32>) {
        let inc = inc.clamp(1e-7, 0.5);
        let s = Shape {
            duty: s.duty.clamp(MIN_DUTY, 1.0 - MIN_DUTY),
            ..*s
        };
        let wrapped = match sync {
            Some(a) => {
                let a = a.clamp(1e-6, 1.0);
                let w = self.advance(&s, inc, 0.0, 1.0 - a);
                let p = self.phase;
                let h = s.value(0.0) - s.value(p);
                let ds = (s.slope(0.0) - s.slope(p)) * inc;
                self.event(a, h, ds);
                self.phase = 0.0;
                self.advance(&s, inc, 1.0 - a, 1.0).or(w)
            }
            None => self.advance(&s, inc, 0.0, 1.0),
        };
        let out = self.held + self.held_corr;
        self.held = s.value(self.phase);
        self.held_corr = self.next_corr;
        self.next_corr = 0.0;
        (out, wrapped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(s: Shape, f: f32, sr: f32, n: usize) -> Vec<f32> {
        let mut o = Osc::new(0.0);
        (0..n).map(|_| o.step(&s, f / sr, None).0).collect()
    }

    /// Energy above `cut` Hz relative to the total, by a plain DFT at harmonic-free bins.
    fn alias_ratio(x: &[f32], sr: f32, f0: f32) -> f32 {
        // Measure energy at frequencies that are not harmonics of f0 (aliases land there).
        let n = x.len();
        let mut total = 0.0f64;
        let mut alias = 0.0f64;
        let bins = 2000;
        for k in 1..bins {
            let f = k as f32 * (sr / 2.0) / bins as f32;
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for (i, &v) in x.iter().enumerate() {
                let w = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / n as f64).cos();
                let ph = 2.0 * std::f64::consts::PI * f as f64 * i as f64 / sr as f64;
                re += v as f64 * w * ph.cos();
                im += v as f64 * w * ph.sin();
            }
            let e = re * re + im * im;
            total += e;
            let h = f / f0;
            if (h - h.round()).abs() > 0.1 {
                alias += e;
            }
        }
        (alias / total) as f32
    }

    #[test]
    fn saw_is_bounded_and_zero_mean() {
        let x = render(
            Shape {
                saw: 1.0,
                duty: 0.5,
                ..Default::default()
            },
            440.0,
            48000.0,
            48000,
        );
        let mean: f32 = x.iter().sum::<f32>() / x.len() as f32;
        assert!(mean.abs() < 0.01, "mean {mean}");
        assert!(x.iter().all(|v| v.abs() < 1.2));
    }

    #[test]
    fn blep_saw_aliases_far_less_than_naive() {
        let sr = 48000.0;
        let f0 = 2637.0;
        let x = render(
            Shape {
                saw: 1.0,
                duty: 0.5,
                ..Default::default()
            },
            f0,
            sr,
            4096,
        );
        let mut p = 0.0f32;
        let naive: Vec<f32> = (0..4096)
            .map(|_| {
                let v = 2.0 * p - 1.0;
                p = (p + f0 / sr).fract();
                v
            })
            .collect();
        let (b, n) = (alias_ratio(&x, sr, f0), alias_ratio(&naive, sr, f0));
        assert!(b < n * 0.3, "blep {b} vs naive {n}");
    }

    #[test]
    fn pulse_duty_sets_the_mean() {
        let x = render(
            Shape {
                pulse: 1.0,
                duty: 0.25,
                ..Default::default()
            },
            100.0,
            48000.0,
            48000,
        );
        let mean: f32 = x.iter().sum::<f32>() / x.len() as f32;
        assert!((mean - (-0.5)).abs() < 0.01, "mean {mean}");
    }

    #[test]
    fn triangle_is_continuous() {
        let x = render(
            Shape {
                tri: 1.0,
                duty: 0.5,
                ..Default::default()
            },
            1000.0,
            48000.0,
            4800,
        );
        let max_step = x[2..]
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0, f32::max);
        assert!(max_step < 4.0 * 1000.0 / 48000.0 * 1.2, "step {max_step}");
    }

    #[test]
    fn sync_locks_the_slave_to_the_master_period() {
        let sr = 48000.0;
        let mut m = Osc::new(0.0);
        let mut s = Osc::new(0.0);
        let sh = Shape {
            saw: 1.0,
            duty: 0.5,
            ..Default::default()
        };
        let mut phases = Vec::new();
        for _ in 0..4800 {
            let (_, w) = m.step(&sh, 100.0 / sr, None);
            s.step(&sh, 370.0 / sr, w);
            if w.is_some() {
                phases.push(s.phase());
            }
        }
        // Right after each master wrap the slave is near phase 0.
        assert!(phases.len() >= 9);
        assert!(phases.iter().all(|&p| p < 370.0 / sr + 1e-4), "{phases:?}");
    }
}
