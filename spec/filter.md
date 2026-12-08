# Filter (VCF)

A 4-pole (24 dB/octave) resonant low-pass with ladder-style global feedback: no passband-gain compensation, so the bass drops as resonance rises, and it self-oscillates with a clean sine. It is linear below self-oscillation (no level-dependent drive or saturation). Its response does not depend on the sample rate.

Plots: `plots/filter_cutoff_curve.png`, `plots/filter_response_res0.png`, `plots/filter_response_resonance.png`, `plots/filter_k_vs_res.png`, `plots/filter_selfosc_amp.png`. Data: `data/filter_response_res0.csv` (measured dB at 23 frequencies for 41 cutoff positions), `data/filter_response_resonance.csv` (21 resonance positions × 4 cutoffs), `data/filter_fit_res0.csv`, `data/filter_fit_resonance.csv`, `data/filter_selfosc.csv`.

How it was measured: white noise in, PSD of the output divided by the PSD with the filter fully open (key follow on, very high note), so the noise colour and the fixed path cancel. Self-oscillation (resonance 10, no input) gives the cutoff frequency directly.

## Model

Per voice:

```
H(s) = 1 / ((1 + s/ωc)^4 + k)          ωc = 2π·fc
```

k = feedback (0 … 4), DC gain = 1/(1 + k). At k = 4 the poles reach the jω axis at exactly ωc, so the self-oscillation frequency equals fc. This ideal analog model matches the measured magnitude within ±0.5 dB (the estimate's noise) from 50 Hz to 1.5 kHz cutoff at any resonance below self-oscillation; above 1.5 kHz see "High cutoffs".

## Cutoff

`filter_frequency_hz`: **fc = 6.9 · 900^knob Hz** (6.9 Hz … 6.21 kHz). This is the displayed value, and it is the measured self-oscillation frequency to within 0.2 % over the whole range (least-squares: log2 fc = 9.8115·knob + 2.7876, i.e. 6.90·2^(9.8115·knob)).

| knob | 0 | 0.1 | 0.2 | 0.3 | 0.4 | 0.5 | 0.6 | 0.7 | 0.8 | 0.9 | 1.0 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| display Hz | 6.90 | 13.6 | 26.9 | 53.2 | 105 | 207 | 409 | 808 | 1595 | 3148 | 6214 |
| self-osc Hz | 6.89 | 13.63 | 26.92 | 53.15 | 104.92 | 207.10 | 408.74 | 806.61 | 1591.6 | 3141.3 | 6204.7 |
| fitted fc at res 0 | – | – | 22.6 | 49.8 | 105.6 | 209.4 | 415.3 | 820.8 | 1597.7 | 3192.9 | 6983 |

(Fits below ≈ 50 Hz are poorly constrained: few measurement points lie above the DC-blocker and the noise floor. Use the self-oscillation row.)

With resonance 0: −3 dB at 0.435·fc, −12 dB at fc, then 24 dB/oct. Measured slope at cutoff 409 Hz: −22.7 dB/oct over 1–3 kHz, −25 dB/oct over 3–5 kHz, −27 dB/oct over 5–10 kHz and −33 dB/oct over 10–20 kHz (the extra steepening at the top is the fixed path and noise roll-off, see mixer.md).

Note: with key follow off, knob 1.0 (6.2 kHz) is the **highest** cutoff, so the reference's "filter wide open" still darkens a saw audibly (−6 dB at 5 kHz). Only key follow, the envelope, LFO or Poly-Mod push the cutoff higher.

### High cutoffs

- From ≈1.5 kHz up, the measured response at resonance 0 is broader than the ideal 4-pole at the nominal cutoff. It is still very close to an **ideal 4-pole with almost no feedback at a higher cutoff**: fresh fit (10 s of noise, 40 Hz – 16 kHz, gain fixed at 0 dB) gives **fc = 1.197 × nominal, k = 0.05** at knob 1.0 (rms error 0.52 dB), **1.123 ×, k = 0.07** at knob 0.95, **1.076 ×, k = 0.09** at knob 0.9; below about 1.5 kHz the ratio is ≈1.0. At knob 1.0 the response relative to fully open is −0.3 dB at 1 kHz, −1.25 at 2 kHz, −2.6 at 3 kHz, −4.3 at 4 kHz, −6.0 at 5 kHz, −8.3 at 6 kHz, −12.9 at 8 kHz, −17.7 at 10 kHz, −22.3 at 12 kHz, −28.8 at 15 kHz (these match `data/filter_response_res0.csv` within 0.5 dB; an earlier version of this paragraph gave figures that included the noise source's own HF loss and was wrong). The fitted-fc column in the cutoff table above came from a fit with a free gain term and is less reliable than these.
- **With resonance** the resonant peak does **not** move up with the widening: it sits at the same fraction of the nominal cutoff as at low cutoffs (peak / nominal at knob 1.0: res 5 → 0.945, 6 → 0.974, 6.5 → 0.981, 6.8 → 0.989; at knob 0.7: 0.944, 0.973, 0.988, 1.0), and self-oscillation is at the nominal cutoff. But the skirts stay broad: at knob 1.0, res 6.5, the response at 8 kHz is −9.0 dB where an ideal ladder at the nominal cutoff (k = 3.89) gives −12.3 dB, and the passband loss is smaller than at low cutoffs (−10.8 dB at 1 kHz vs −13.2 dB at 807 Hz cutoff). A single fitted "ideal ladder at a scaled cutoff" shrinks from 1.197 × (res 0) to 1.165 × (res 3), 1.131 × (res 5), 1.111 × (res 6), 1.094 × (res 6.8) at knob 1.0, but fits get worse with resonance (rms 1.2 → 2.6 dB) because the peak and the skirts disagree. Measured dB at 1–15 kHz for knobs 0.9/0.95/1.0 × resonance 0/3/5/6/6.5/6.8: `data/filter_high_cutoff_resonance.csv`.
- **How the widening grows with cutoff** (resonance 0, ideal 4-pole fitted with gain fixed at 0 dB): fc/nominal = 1.026 at 1.59 kHz (knob 0.8, k 0.16), 1.046 at 2.24 kHz (0.85, k 0.13), 1.076 at 3.15 kHz, 1.123 at 4.42 kHz, 1.197 at 6.21 kHz (k 0.05). Fit: **fc/nominal ≈ 1 + 0.197·(nominal / 6210 Hz)^1.46** (within 0.003). At 1.6 kHz the response above cutoff is already 1.5–2 dB above an ideal ladder at the nominal cutoff. It depends only on the resulting cutoff, not on how it got there: knob 1.0, knob 0.796 + key follow 2 octaves up, and knob 0.796 + envelope 2 octaves (all self-oscillating at 6205–6213 Hz) agree within ±0.3 dB at resonance 0, 5 and 6.5. Fine data around the peak: `data/filter_hicut_peak_250hz.csv` (250 Hz steps, 3–9 kHz) and `data/filter_hicut_fullres.csv` (11.7 Hz bins, 0.5–16 kHz, all Q9 cases).
- Pushed with key follow / modulation: nominal 8 kHz → best-fit fc 9.6 kHz, 10 kHz → 12.9 kHz, 12 kHz → 16.9 kHz, 16 kHz → 26.8 kHz; above about 20 kHz nominal the filter is effectively out of the audio band. The shape stays the same.
- **Self-oscillation only works up to about 9–12 kHz.** Measured: key-tracked to a nominal 9.25 kHz it oscillates normally (0.74 RMS); at a nominal 13.1 kHz it oscillates at only 9.0 kHz and 0.51 RMS; at a nominal ≥ 18 kHz it is silent. Through the envelope: nominal 11.8 kHz oscillates (0.54 RMS), nominal ≥ 25 kHz silent.

## Resonance

`filter_resonance`: display 0 … 10 = 10·knob. Measured feedback k (model fit, average of cutoffs 291 Hz and 807 Hz; the 105 Hz and 2.2 kHz cutoffs agree within ±0.1):

| display | 0 | 0.5 | 1 | 1.5 | 2 | 2.5 | 3 | 3.5 | 4 | 4.5 | 5 | 5.5 | 6 | 6.5 | 7 … 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| k | 0.03 | 0.37 | 0.73 | 1.09 | 1.44 | 1.77 | 2.05 | 2.35 | 2.65 | 2.90 | 3.15 | 3.37 | 3.61 | 3.89 | 4 (self-oscillation) |

Fit for display ≤ 6.5, x = knob: k = 0.7170x³ − 3.2540x² + 7.7324x + 0.0101.

Measured at cutoff 807 Hz (dB relative to fully open):

| res display | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 6.5 | 7 | 8 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| passband (20 Hz … fc/6) | −0.5 | −4.6 | −7.6 | −9.6 | −10.8 | −12.2 | −12.9 | −13.2 | −12.8 | −11.5 | −11.5 |
| peak level | +0.4 | −2.9 | −2.6 | −1.6 | +1.6 | +5.5 | +11.3 | +15.9 | +23.1 | +32.3 | +36.5 |
| peak frequency (Hz) | – | 434 | 516 | 609 | 715 | 762 | 785 | 797 | 809 | 809 | 809 |

The passband follows 1/(1+k) (−14 dB at k = 4) up to display 6.5. Above 7 the "peak" is the self-oscillation, not a response.

### Self-oscillation

- Threshold: between display **6.8 and 7.0**. At 6.8 nothing (output < 3e−7); at 7.0 it oscillates. Self-oscillation needs no input: it starts by itself within ≈ 10 ms of note-on (the VCA gates it like any other signal).
- Frequency = fc (table above); it drops very slightly with more resonance (807.44 Hz at 7.0 → 806.61 Hz at 10, −0.1 %).
- Amplitude (RMS, master 0 dB, sustain 1) grows with resonance above the threshold and is independent of cutoff from 13 Hz to 6 kHz (0.73–0.74 at display 10; 0.60–0.69 below 13 Hz, partly the DC-blocker):

| res display | 7.0 | 7.2 | 7.4 | 7.6 | 7.8 | 8.0 | 8.4 | 8.8 | 9.2 | 9.6 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| RMS | 0.162 | 0.252 | 0.317 | 0.371 | 0.417 | 0.458 | 0.530 | 0.592 | 0.646 | 0.695 | 0.740 |

- Waveform: nearly a pure sine. At display 10: peak 1.05, 2nd harmonic −38.8 dB, 3rd −50.7 dB, at every cutoff. So the limiting is soft and slightly asymmetric (even harmonic stronger than odd).

## Linearity / drive

At cutoff 807 Hz, resonance 0, 5 and 6.5, a saw+triangle mix at mixer levels 1, 3, 5, 7 and 10: every harmonic's level relative to the input level is the same to 0.1 dB. The filter does not saturate or compress below self-oscillation, and mixer level does not change the tone. (Match this: do not add input saturation to the filter that would be audible at these levels.)

## Keyboard tracking

`filter_key_follow`: on/off only (no half setting exists). **On = 100 %**: cutoff moves one octave per octave, referenced to **note 36 (C2)**: fc = fc_knob · 2^((note − 36)/12). Measured at knob 0.6 (409 Hz): note 24 → 204.3 Hz, 36 → 408.7, 48 → 817.7, 60 → 1635.5, 72 → 3272, 84 → 6552, 90 → 9274 Hz. **Off**: cutoff independent of the note (408.74 Hz from note 24 to 108). Pitch bend was not checked as a tracking source.

## Envelope amount

`filter_envelope_modulation` (labelled "Filter Envelope Modulation"; display 0 … 10 = 10·knob, unipolar, no inversion): adds **1.1135 octaves per display unit × envelope value (0…1)** to the cutoff, in octaves (exponential). With sustain = 1 so the envelope sits at 1.0:

| amount | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---|---|---|---|---|---|---|---|
| fc from 53.15 Hz base | 53.15 | 114.98 | 248.72 | 537.93 | 1163.2 | 2515.5 | 5444.1 | 11793 |
| octaves added | 0 | 1.113 | 2.226 | 3.339 | 4.452 | 5.565 | 6.679 | 7.794 |

(From a 207 Hz base: 447.9, 968.7, 2094.6, 4532, 9816 Hz for 1…5.) Full scale 10 = 11.1 octaves. Envelope shapes: envelopes.md. Velocity does not change the amount.

## Other cutoff modulation (see modulation.md)

- Wheel-mod LFO (switch `filter_lfo_modulation`, depth by the mod wheel): triangle at full wheel spans −3.67 … +4.29 octaves.
- Poly-Mod filter env: 1.753 octaves per unit; Poly-Mod Osc B: ±0.24 octaves per unit.
- All cutoff modulations add in octaves: log2 fc = log2 fc_knob + keytrack + 1.1135·amt·env + LFO + Poly-Mod + per-voice dispersion offset.

## Uncertainty

Magnitude estimates ±0.5 dB rms (Welch PSD, 4096-point segments, 6 s of noise); values below about −100 dB in the CSV tables are the measurement floor. Cutoff from self-oscillation: < 0.01 %. k fits ±0.05 (±0.1 across cutoffs).