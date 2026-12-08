# Mixer and noise

Three level knobs feed the filter: Osc A, Osc B, Noise. Plot: `plots/noise_psd.png`.

## Osc A / Osc B levels

`vco_1_level`, `vco_2_level`: display 0 … 10 = 10·knob. **Linear amplitude**: gain = display/10, i.e. dB = 20·log10(display/10). Measured RMS of a saw at C3 for display 0, 0.5, 1, … 10: 0, 0.0173, 0.0345, 0.0518, 0.0690, … 0.3451, a straight line within 0.1 %. Triangle on Osc B: same, and its 2nd harmonic stays below −110 dB at every level, so the mixer adds no distortion.

| display | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| dB | −∞ | −20.0 | −14.0 | −10.5 | −8.0 | −6.0 | −4.4 | −3.1 | −1.9 | −0.9 | 0 |

## Noise level

`noise_level`: display 0 … 10 = 10·knob, but the gain is **not** linear (audio taper). Measured RMS at the output (filter knob 1.0) and dB relative to level 10:

| display | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| RMS | 0 | 0.00564 | 0.01230 | 0.02067 | 0.03032 | 0.04210 | 0.05718 | 0.07341 | 0.09602 | 0.11972 | 0.15119 |
| dB re 10 | −∞ | −28.56 | −21.79 | −17.28 | −13.96 | −11.10 | −8.45 | −6.28 | −3.94 | −2.03 | 0 |

Interpolate this table (in dB) for intermediate positions.

## Noise source

- **White** from 100 Hz to 3 kHz (slope −0.6 dB/oct, flat within ±1 dB). Below that the output DC-blocker cuts it (−7.7 dB at 20 Hz, −2.6 dB at 50 Hz); above it, the noise rolls off faster than the oscillators do.
- With the VCF fully open, noise PSD relative to 1 kHz: 3 kHz −0.6, 5 kHz −0.9, 8 kHz −2.0, 10 kHz −2.7, 12 kHz −3.4, 15 kHz −5.3, 18 kHz −7.2, 20 kHz −8.5, 22 kHz −10.6 dB. Compared with the oscillator path (signal_flow.md) the noise has an extra ≈ −1.7 dB at 10 kHz and −4.1 dB at 20 kHz: about one extra first-order low-pass at ≈ 14 kHz on the noise source only.
- Amplitude distribution close to Gaussian (kurtosis −0.21, skew −0.01 after the filters); RMS 0.152 at level 10 measured through the VCF at knob 1.0 (6214 Hz).
- **One noise generator is shared by all voices**: in unison, 5 voices of noise sum coherently (+13.7 dB, i.e. ×4.9, against ×2.2 for independent sources). The same noise feeds the wheel-mod source mix (modulation.md).
- The noise sequence is deterministic but its exact samples need not be matched.

## Summing

The mixer sums linearly. Osc A saw + Osc B saw at incommensurate pitches: RMS 0.476 vs 0.487 expected for uncorrelated signals (−0.2 dB, within the estimate's error for a 2.7 s window), intermodulation products −71 dB re the harmonics. With A + B + noise all at 10 the sum peaked at 1.51 with no clipping. There is no mixer saturation, and the filter itself is linear below self-oscillation (filter.md), so the "drive" of the filter does not change with mixer level.