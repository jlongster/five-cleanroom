# Envelopes

Two identical ADSR generators per voice: the **filter envelope** (`vcf_*`, drives cutoff through the env amount and the Poly-Mod filter-env source) and the **amp envelope** (`vca_*`, the VCA gain). The same laws and time tables hold for both: the filter envelope was measured through the self-oscillation frequency of the filter (in octaves), the amp envelope through the amplitude of a triangle carrier, and the filter-envelope curves agree with the amp-envelope formulas to within 0.02 (attack) and 0.003 (decay, release) of full scale.

Envelope value e runs 0 … 1. The VCA gain is **e itself** (linear: sustain 0.5 gives exactly half the amplitude). The filter envelope adds 1.1135·amount·e octaves to the cutoff.

Plots: `plots/env_shapes.png` (the normalized shapes below), `plots/env_release_measured.png`. Data: `data/env_fits.csv` (per-knob fit parameters).

## Attack

Exponential charge toward a target above the peak, stopping at the peak:

```
e(t) = L − (L − e0)·exp(−t/τA)      until e reaches 1.0, then the decay starts
L = 2.3106     τA = TA / ln(L/(L−1)) = TA / 0.5670
```

TA = attack display value in seconds = the time from 0 to 1.0. e0 = the level at the moment the attack starts (0 for a new note; the current level on a retrigger, see below). The curve is slightly convex: from 0 it reaches 10 % at 0.078·TA, 50 % at 0.430·TA, 90 % at 0.870·TA (measured: 0.078, 0.430, 0.870). Fit: L = 2.3106 ± 0.0001 and t_end = display ± 0.3 % for every knob position from 0.2 to 1.0 (rms error 3e−5 of full scale).

| knob | 0 | 0.05 | 0.1 | 0.2 | 0.3 | 0.4 | 0.5 | 0.6 | 0.7 | 0.8 | 0.9 | 1.0 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| display TA (s) | 0.001 | 0.003 | 0.005 | 0.015 | 0.048 | 0.142 | 0.357 | 1.21 | 3.76 | 9.86 | 20.4 | 35.1 |
| measured 10 %–90 % (s) | 0.0010 | 0.0024 | 0.0036 | 0.0121 | 0.0384 | 0.1126 | 0.2826 | 0.9550 | 2.981 | 7.814 | 16.13 | 27.81 |
| measured time to 99 % (s) | 0.0024 | 0.0030 | 0.0046 | 0.0152 | 0.0480 | 0.1404 | 0.3521 | 1.189 | 3.712 | 9.730 | 20.08 | 34.63 |

The knob→display mapping is a fixed table, not a simple formula (it has bends near knob 0.5 and 0.8); use `data/param_display_tables.csv` (101 points) and interpolate. At the very shortest settings (knob 0) the measured attack is a little slower than displayed (≈ 2.4 ms to 99 % with ≈ 0.8 ms before the level reaches 1 %): treat ~1.5 ms as the practical minimum, with a small onset smoothing.

The peak overshoot is 0.3 % (e reaches 1.003 before the decay starts); it can be ignored.

## Decay and release: logistic-shaped curve

Both decay and release follow the same unit curve g(t):

```
g(t) = 1 / (b + (1 − b)·exp(λ·t))        b = 0.84842     λ = 8.46 / T   (T = display value, s)
decay   : e(t) = S + (e_peak − S)·g(t)    (e_peak = 1 after a normal attack)
release : e(t) = e_rel · g(t)             (e_rel = the level at note-off)
```

g starts with slope −0.152·λ (gentle), then becomes a pure exponential with rate λ (8.69·λ dB per second) once e is small: the curve is "slow at first, then exponential". It reaches −1 dB at 0.070·T, −6 dB at 0.239·T, −20 dB at 0.485·T, −40 dB at 0.766·T, −57 dB at T, −60 dB at 1.04·T and −80 dB at 1.31·T. In other words **the display value is the time to fall by about 57 dB.**

The release fit has rms error < 0.01 dB down to −70 dB at every one of 21 knob positions (b = 0.84842 ± 0.0002, λ·T = 8.46 ± 0.03). Decay toward a sustain level of 0.3 and 0.6: fitted b = 0.84841, λ within 0.1 % of 8.46/T. Release from a sustain of 0.3 or 0.6 is the same curve scaled by that level (0.05 dB rms), not a curve that starts lower on the same trajectory.

| knob | 0 | 0.1 | 0.2 | 0.3 | 0.4 | 0.5 | 0.6 | 0.7 | 0.8 | 0.9 | 1.0 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| decay display (s) | 0.005 | 0.010 | 0.044 | 0.114 | 0.249 | 0.495 | 1.43 | 3.64 | 13.9 | 37.9 | 80.0 |
| decay measured to −20 dB (s) | 0.0054 | 0.0065 | 0.0228 | 0.0569 | 0.1228 | 0.2415 | 0.6965 | 1.765 | 6.744 | 18.31 | 38.51 |
| decay measured to −60 dB (s) | 0.0145 | 0.0123 | 0.0471 | 0.1202 | 0.2610 | 0.5160 | 1.491 | 3.781 | 14.46 | 39.26 | 82.57 |
| release display (s) | 0.004 | 0.005 | 0.008 | 0.018 | 0.052 | 0.170 | 0.579 | 1.99 | 6.87 | 23.7 | 82.0 |
| release measured to −20 dB (s) | 0.0027 | 0.0031 | 0.0045 | 0.0093 | 0.0259 | 0.0832 | 0.2808 | 0.9659 | 3.331 | 11.51 | 39.75 |
| release measured to −60 dB (s) | 0.0049 | 0.0058 | 0.0088 | 0.0190 | 0.0546 | 0.1775 | 0.6019 | 2.070 | 7.143 | 24.67 | 85.25 |

(Decay times include the ~2 ms minimum attack before the decay starts. The decay knob 0–0.05 entries are limited by that.) The mappings for decay and release differ (their display tables are different); use the CSV tables.

## Sustain

`vca_sustain`, `vcf_sustain`: 0 … 1 = knob, linear (measured amp levels 0.05, 0.10, … 1.00 to ±0.0002). Sustain 0 is silence.

## Gate behaviour

- **Note-on retrigger while the envelope is not at 0** (re-press during release, or a stolen voice): the attack restarts **from the current level**, not from 0. Example: attack 1.21 s, released to 0.72, re-pressed: rises from 0.72 to 0.99 in 0.398 s (formula: τA·ln((L−0.72)/(L−1)) = 0.413 s).
- **Note-off during attack or decay**: the release starts from the current level (release formula with e_rel = current level).
- Re-pressing a key that is still held retriggers the same voice (voices.md).
- Unison: every new note retriggers both envelopes (attack from the current level) whether Legato is on or off (voices.md).
- There is no release on/off switch: release always applies.

## Velocity

No velocity response by default: amp level is identical (±0.0001) for velocities 1 to 127, and filter brightness is identical (RMS within 0.2 %). Velocity reaches parameters only through the optional extended mod section (extras.md), whose amounts are 0 by default.

## Uncertainty

Time measurements ±0.1 ms (Hilbert envelope of a 4.2 kHz carrier, band-passed with zero phase). Shapes: rms errors as stated. Filter envelope via self-oscillation frequency: shapes ±0.02 of full scale at times shorter than ~20 ms (limited by the oscillation period), ±0.003 at longer times.