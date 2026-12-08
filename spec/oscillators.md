# Oscillators

Two oscillators per voice. **Osc A**: sawtooth, pulse (either or both), hard sync to Osc B. **Osc B**: sawtooth, triangle, pulse (any combination), Lo-Freq mode, keyboard tracking on/off, fine tune. Both are band-limited, free-running, and their combined waveforms are fixed weighted sums. Osc A and Osc B behave identically wherever both have the feature (harmonic levels agree to 0.01 dB).

Plots: `plots/osc_waveforms.png` (one averaged cycle of each waveform at C2 and C4), `plots/osc_sync_waveforms.png`, `plots/osc_pw_duty.png`, `plots/osc_keytrack_cents.png`, `plots/osc_phase_at_noteon.png`. Data: `data/osc_single_cycles.csv` (512-point averaged cycles), `data/osc_harmonics.csv` (first 40 harmonics in dB), `data/osc_keytrack.csv`.

## Waveforms

All at level 10, master volume 0 dB, filter knob 1.0 (6214 Hz, so harmonics above ~3 kHz are already lowered by the VCF and the fixed path, see filter.md and signal_flow.md). Phase 0 is the saw reset.

| wave | shape | amplitude (from fundamental) | DC | notes |
|---|---|---|---|---|
| saw | **rising** ramp, fast fall at the reset | ±0.61 (h1 = −8.23 dB = 0.388) | 0 | harmonics follow 1/n: h2 −6.08, h3 −9.70, h4 −12.34 dB re h1 at C4 (ideal −6.02, −9.54, −12.04) |
| pulse 50 % | low for the first half after the reset, high for the second half | ±0.38 (h1 = −6.25 dB) | 0 | even harmonics −36 dB re h1 (measured at the default knob 0.495 = display 50.5 %, i.e. high for 49.5 % of the cycle) |
| triangle (B only) | maximum at the saw reset, minimum at phase 0.5 | ±0.465 (h1 = −8.46 dB) | 0 | odd harmonics ∝ 1/n²: h3 −19.35 dB, h5 −28.8 dB re h1; even harmonics < −110 dB |

The DC column is 0 because the output DC-blocker removes any DC; to match, generate the waveforms with zero mean (or with any DC, it is removed anyway).

### Harmonic levels (dB re full scale, one cycle-averaged, osc A/B identical)

| wave @ note | h1 | h2 | h3 | h4 | h5 | h6 | h7 | h8 | h9 | h10 |
|---|---|---|---|---|---|---|---|---|---|---|
| saw @ 36 | −8.29 | −14.25 | −17.77 | −20.27 | −22.22 | −23.81 | −25.17 | −26.35 | −27.39 | −28.33 |
| saw @ 60 | −8.23 | −14.31 | −17.93 | −20.57 | −22.69 | −24.49 | −26.08 | −27.53 | −28.88 | −30.15 |
| pulse 50 @ 36 | −6.32 | −42.33 | −15.80 | −42.34 | −20.27 | −42.36 | −23.25 | −42.41 | −25.50 | −42.47 |
| tri @ 36 | −8.52 | < −120 | −27.65 | < −120 | −36.77 | < −120 | −42.99 | < −120 | −47.85 | < −120 |
| tri @ 60 | −8.46 | < −150 | −27.81 | < −150 | −37.23 | < −150 | −43.89 | < −150 | −49.32 | < −150 |

At C6 (84) the upper harmonics fall faster because of the filter at 6.2 kHz (rows in `data/osc_harmonics.csv`).

### Aliasing

Inharmonic energy (everything not at a harmonic of f0, relative to the harmonic energy): −66.6 dB at C6, −76.5 dB at C7, −65 dB at notes 102 and 108, for both saw and pulse. Treat the oscillators as properly band-limited (PolyBLEP-class or better, or oversampled).

## Combined waveforms

Selecting several waveforms on one oscillator gives a **fixed weighted sum** of the single waveforms (each taken at the amplitudes above), not a plain sum and not a max. Fits over whole averaged cycles, rms error < 0.003 (signal rms ≈ 0.3):

| selection | output = |
|---|---|
| saw + pulse (A or B) | 0.755·saw + 0.297·pulse |
| saw + tri (B) | 0.253·saw + 1.015·tri |
| tri + pulse (B) | 1.000·tri + 0.25·pulse |
| saw + tri + pulse (B) | 0.164·saw + 0.993·tri + 0.073·pulse |
| none selected | silent (the oscillator still runs and still drives sync and Poly-Mod) |

The weights do not depend on pulse width (saw+pulse at PW 11.8/26.5/51/75.5/90.2 %: w_saw 0.7553–0.7554, w_pulse 0.296–0.300) or on pitch (C2 and C4 identical).

## Pulse width

`vco_1_pulse_width`, `vco_2_pulse_width`: display 2 … 100 %, linear in the knob (display = 2 + 98·knob). **Measured fraction of the cycle that is high = 1 − display/100** (fit: high = 0.99957 − 0.009992·display; error < 0.003). At the reset the pulse goes low and stays low for display % of the cycle.

- Display 100 % (knob 1.0): silent.
- Display 2 % (knob 0): very narrow pulse, RMS 0.090 at C3.
- The pulse switches between two fixed levels 0.765 apart (±0.38 around its mean) at every width; the DC-blocker moves the centre line so the mean is 0. Measured peaks include edge overshoot (peak-to-peak 0.73–0.87). RMS vs width at C3: 2 %: 0.090, 11.8 %: 0.240, 26.5 %: 0.332, 51 %: 0.378, 75.5 %: 0.325, 95.1 %: 0.155.
- The comparator is applied to the saw: the pulse edges line up with the saw reset (falling edge) and with phase = display/100 (rising edge).

## Pitch

### Frequency controls

- **Frequency** (A and B): 61 steps, −24 … +36 semitones, knob = (st + 24)/60. Each step is exactly one equal-tempered semitone (deviation ≤ 0.01 semitone beyond the tracking error below).
- **Fine** (B only): display −0.6 … +0.6 (the unit is **semitones**: ±60 cents), linear: cents = 120.24·(knob − 0.5) (measured −60.12 … +60.12, linear to 0.05 cents).
- **Master tune**: A4 = 400 … 480 Hz, linear in the knob (display = 400 + 80·knob). The frequency scales by display/440 (measured to 0.01 %).
- **Key follow** (B only, on by default): see below. Osc A always tracks the keyboard.
- Pitch bend: see voices.md. Glide: voices.md.

Nominal frequency: `f = tune · 2^((note − 69 + st + fine_semitones)/12)` with tune = master-tune display (440 at the centre), times the tracking error below.

### Pitch-tracking error (deterministic)

The reference is slightly out of tune in a smooth, repeatable way that depends on the resulting **frequency** (not on the key: Osc A at note 48 with +36 st shows the same error as note 84 with 0 st). Measured on one voice with dispersion 0 (cents):

| note | 12 | 24 | 36 | 42 | 48 | 54 | 60 | 66 | 72 | 78 | 84 | 90 | 96 | 100 | 102 | 104 | 106 | 108 | 110 | 112 | ≥ 114 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| cents | −0.73 | −0.45 | +0.17 | +0.64 | +1.29 | +2.13 | +3.19 | +4.45 | +5.77 | +6.88 | +7.22 | +6.00 | +2.70 | −0.29 | −1.71 | −2.87 | −3.68 | −4.23 | −5.17 | −8.25 | −15.8 |

Above about 5.6 kHz the error is a constant −15.8 cents. Fit for notes 12–112, x = (note − 60)/12: cents ≈ 0.009829x⁵ − 0.020677x⁴ − 0.373206x³ − 0.090588x² + 2.984977x + 3.720351 (rms residual 0.58 cents; use the table for better accuracy). Osc B at the same pitch is within 0.2 cents of Osc A (C4: +2.99 vs +3.19). Each voice adds its own dispersion offset on top of this (voices.md); at the reference's default dispersion that offset is a few cents.

This error is small. Matching it is optional, but it is part of the reference's sound (for example C4 = 262.108 Hz instead of 261.626 Hz).

There is **no random pitch drift**: with dispersion 0, the frequency over a held 10 s note is constant to 0.001 cents, and repeated notes have identical pitch. All "analog" variation is the static per-voice dispersion offsets (voices.md).

### Phase at note-on

The oscillators are **free-running**: their phase is not reset at note-on (three consecutive notes on the same voice start at different points of the cycle; `plots/osc_phase_at_noteon.png`).

## Sync (Osc A)

`vco_1_sync`: hard sync. Osc A's phase is reset at every cycle of Osc B. The output period is always Osc B's period (measured: output f0 = 130.896 Hz = Osc B's for every A setting from 0 to +36 st). Sync works when Osc B is silent in the mixer and also when no Osc B waveform is selected. A's waveform within each B cycle is its normal saw (or pulse) at A's own frequency, cut off at B's reset (`plots/osc_sync_waveforms.png`). RMS with A saw, B at C3: A = B+0: 0.346, +7 st: 0.329, +12: 0.341, +24: 0.328, +36: 0.304. The reset is band-limited like the normal saw reset.

## Osc B Lo-Freq mode

`vco_2_lfo_mode`: Osc B runs **32× slower** (5 octaves down; measured −2 to −6 cents from an exact factor of 32). Keyboard tracking still applies if it is on. Measured (key follow on): note 48 + 0 st → 4.085 Hz; note 72 + 0 st → 16.34 Hz; note 48 −24 st → 1.021 Hz; note 72 +36 st → 130.9 Hz. Waveforms keep their shape. Used mainly as a Poly-Mod source.

## Osc B keyboard off

`vco_2_key_follow` = off: Osc B ignores the note. Its frequency is **92.17 Hz · 2^(st/12)** (the pitch of note ≈ 41.95, about F♯2 −5 cents), for every note (23.03 Hz at −24 st, 740.05 Hz at +36 st). In Lo-Freq mode with keyboard off: 2.878 Hz · 2^(st/12) (0.7195 Hz at −24 st, 23.03 Hz at +36 st). Pitch bend and glide were not checked in this mode.

## Uncertainty

Frequencies: < 0.01 cents (deterministic, 0.3–1.5 s windows). Harmonic levels: ±0.02 dB. Waveform combination weights: ±0.003. Pulse duty: ±0.002 (1/2048-cycle resolution).