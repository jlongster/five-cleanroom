//! A quick look at rendered audio, for agents that can't listen: level, pitch, brightness, a
//! coarse spectrum and how the level moves over time.

/// What `analyze` measures.
#[derive(Clone, Debug, Default)]
pub struct Analysis {
    pub seconds: f32,
    pub peak_dbfs: f32,
    /// RMS over the whole render and over its loudest 0.5 s.
    pub rms_dbfs: f32,
    pub loudest_rms_dbfs: f32,
    /// Fundamental of the loudest 0.5 s, if it has a clear one.
    pub pitch_hz: Option<f32>,
    /// Spectral centroid of the loudest 0.5 s.
    pub centroid_hz: f32,
    /// Octave bands (centre Hz, dB relative to the strongest band) of the loudest 0.5 s.
    pub octave_bands: Vec<(f32, f32)>,
    /// RMS in dBFS every 0.1 s.
    pub envelope_dbfs: Vec<f32>,
}

fn db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}

fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * std::f32::consts::PI / len as f32;
        for start in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (s, c) = (ang * k as f32).sin_cos();
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
            }
        }
        len <<= 1;
    }
}

/// Fundamental by the YIN cumulative-mean difference (de Cheveigné & Kawahara 2002).
fn pitch(x: &[f32], sr: f32) -> Option<f32> {
    let max_lag = ((sr / 30.0) as usize).min(x.len() / 2);
    let min_lag = (sr / 5000.0) as usize;
    let w = x.len() - max_lag;
    let mut d = vec![0.0f32; max_lag + 1];
    for (lag, dl) in d.iter_mut().enumerate().skip(1) {
        *dl = (0..w).map(|i| (x[i] - x[i + lag]).powi(2)).sum();
    }
    let mut cum = 0.0;
    let mut dn = vec![1.0f32; max_lag + 1];
    for lag in 1..=max_lag {
        cum += d[lag];
        dn[lag] = if cum > 0.0 { d[lag] * lag as f32 / cum } else { 1.0 };
    }
    let mut lag = min_lag.max(2);
    while lag < max_lag {
        if dn[lag] < 0.15 {
            while lag + 1 < max_lag && dn[lag + 1] < dn[lag] {
                lag += 1;
            }
            // Parabolic interpolation.
            let (a, b, c) = (dn[lag - 1], dn[lag], dn[lag + 1]);
            let off = 0.5 * (a - c) / (a - 2.0 * b + c);
            return Some(sr / (lag as f32 + off.clamp(-1.0, 1.0)));
        }
        lag += 1;
    }
    None
}

pub fn analyze(x: &[f32], sr: u32) -> Analysis {
    let srf = sr as f32;
    if x.is_empty() {
        return Analysis::default();
    }
    let rms = |s: &[f32]| (s.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / s.len().max(1) as f64).sqrt() as f32;
    let hop = (srf * 0.1) as usize;
    let envelope_dbfs: Vec<f32> = x.chunks(hop.max(1)).map(|c| (db(rms(c)) * 10.0).round() / 10.0).collect();
    // The loudest half second.
    let win = ((srf * 0.5) as usize).min(x.len());
    let mut best = (0, 0.0f64);
    let step = (win / 4).max(1);
    let mut i = 0;
    while i + win <= x.len() {
        let e: f64 = x[i..i + win].iter().map(|v| (*v as f64).powi(2)).sum();
        if e > best.1 {
            best = (i, e);
        }
        i += step;
    }
    let seg = &x[best.0..best.0 + win];
    // Spectrum of the segment (up to 16384 points, Hann).
    let n = (seg.len().next_power_of_two() / if seg.len().is_power_of_two() { 1 } else { 2 }).clamp(256, 16384);
    let n = n.min(seg.len().next_power_of_two());
    let mut re = vec![0.0f32; n];
    let mut im = vec![0.0f32; n];
    for k in 0..n.min(seg.len()) {
        let w = 0.5 - 0.5 * (2.0 * std::f32::consts::PI * k as f32 / n as f32).cos();
        re[k] = seg[k] * w;
    }
    fft(&mut re, &mut im);
    let bin = srf / n as f32;
    let power: Vec<f32> = (0..n / 2).map(|k| re[k] * re[k] + im[k] * im[k]).collect();
    let total: f32 = power.iter().sum();
    let centroid_hz =
        if total > 0.0 { power.iter().enumerate().map(|(k, p)| k as f32 * bin * p).sum::<f32>() / total } else { 0.0 };
    let centres = [31.5f32, 63.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];
    let bands: Vec<f32> = centres
        .iter()
        .map(|c| {
            let (lo, hi) = (c / 2f32.sqrt(), c * 2f32.sqrt());
            power
                .iter()
                .enumerate()
                .filter(|(k, _)| (*k as f32 * bin) >= lo && (*k as f32 * bin) < hi)
                .map(|(_, p)| *p)
                .sum()
        })
        .collect();
    let top = bands.iter().cloned().fold(1e-30f32, f32::max);
    let octave_bands = centres
        .iter()
        .zip(bands)
        .map(|(c, b)| (*c, ((10.0 * (b / top).max(1e-12).log10()) * 10.0).round() / 10.0))
        .collect();
    let p_seg = &seg[..seg.len().min((srf * 0.2) as usize + (srf / 30.0) as usize)];
    Analysis {
        seconds: x.len() as f32 / srf,
        peak_dbfs: db(x.iter().fold(0.0f32, |m, v| m.max(v.abs()))),
        rms_dbfs: db(rms(x)),
        loudest_rms_dbfs: db(rms(seg)),
        pitch_hz: if rms(seg) > 1e-4 { pitch(p_seg, srf) } else { None },
        centroid_hz,
        octave_bands,
        envelope_dbfs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_level_pitch_and_brightness_of_a_sine() {
        let sr = 48000;
        let x: Vec<f32> =
            (0..sr).map(|i| 0.5 * (2.0 * std::f32::consts::PI * 440.0 * i as f32 / sr as f32).sin()).collect();
        let a = analyze(&x, sr as u32);
        assert!((a.peak_dbfs + 6.02).abs() < 0.1);
        assert!((a.rms_dbfs + 9.03).abs() < 0.1);
        assert!((a.pitch_hz.unwrap() - 440.0).abs() < 0.5, "{:?}", a.pitch_hz);
        assert!((a.centroid_hz - 440.0).abs() < 20.0, "{}", a.centroid_hz);
        assert_eq!(a.octave_bands.iter().find(|b| b.1 == 0.0).unwrap().0, 500.0);
    }
}
