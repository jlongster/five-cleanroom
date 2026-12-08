# Modulation: LFO, wheel mod, Poly-Mod

Plots: `plots/lfo_shapes.png`. Measured mostly through Osc A's pitch (per-cycle frequency of a C5 saw, in semitones), the pulse duty, and the filter's self-oscillation frequency (in octaves).

## LFO

One LFO shared by all voices, **free-running** (its phase is not reset by note-on: three notes started at 0.05 s, 0.83 s and 1.97 s caught it at different points). It only reaches destinations through the wheel-mod section.

### Rate

`lfo_rate_unsynced_hz`: the display is the true rate (measured within 0.5 % at 21 positions):

| knob | 0 | 0.1 | 0.2 | 0.3 | 0.4 | 0.5 | 0.6 | 0.7 | 0.8 | 0.9 | 1.0 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Hz | 0.015 | 0.043 | 0.099 | 0.211 | 0.438 | 0.894 | 1.81 | 3.66 | 7.39 | 14.9 | 30.0 |

Between table points the curve is smooth, roughly exponential above knob 0.3 (ratio 2.02–2.07 per 0.1 knob); interpolate log(Hz), or use the 101-point table in `data/param_display_tables.csv`. Tempo sync (`lfo_rate_type`, `lfo_rate_synced`) exists but was not measured (extras.md).

### Waveforms

Three switches, `lfo_ramp`, `lfo_triangle`, `lfo_square`, choose the shape. The selector `lfo_lfo_waveform` (Sine/Triangle/Saw/Ramp/Square/S&H/Smooth S&H) had **no effect** on the sound in any test; ignore it. With no switch on, there is no LFO modulation.

Measured at full mod wheel into Osc A frequency (semitones; one LFO cycle = phase 0…1, phase 0 = triangle minimum):

| switch | shape | range at wheel 1 (semitones) |
|---|---|---|
| triangle | bipolar triangle, linear in semitones; rising for phase 0–0.5, falling 0.5–1 | **−3.30 … +4.01** (7.31 peak-to-peak, centre +0.36) |
| square | unipolar: 0 for one half, high for the other; high while the triangle rises | **0 … +9.25** |
| ramp | unipolar rising sawtooth; it resets (falls) when the triangle peaks | **0 … +14.1** |
| triangle + square | ≈ 0.95·triangle + 0.5·square | −2.9 … +8.7 |
| all three | — (see plot) | −0.4 … +9.9 |

Use the triangle row as the reference depth. The triangle's negative half is 0.823× its positive half. The measured depth falls slightly at the fastest rates (7.37 st pk-pk at ≤ 0.3 Hz, 7.15 at 7.4 Hz, 6.58 at 30 Hz), partly from the measuring method (a per-cycle pitch at 523 Hz smooths a 30 Hz LFO); assume it is constant.

## Wheel mod

The mod wheel (`mod_wheel` parameter, or MIDI CC 1 with the same result: 7.30 vs 7.29 st pk-pk at full) scales one modulation signal, which goes to every destination switched on.

- **Source mix** `lfo_modwheel_modulation_source`: 0 = LFO only, 1 = noise only. In between, the LFO part shrinks and the noise part grows (assume a linear crossfade: out = (1−m)·LFO + m·noise). Noise as a modulator is the shared noise generator (mixer.md), so it is the same random signal for all voices; at mix 1 and full wheel its standard deviation in Osc A pitch was 1.8 semitones as seen through C5 pitch periods (that rate smooths it; uncertain).
- **Depth** is linear in wheel position: triangle pk-pk into pitch = 7.29 × wheel semitones (0.76 at 0.1, 3.67 at 0.5, 7.29 at 1.0).
- **Destinations** (switches; all share the one depth):

| switch | destination | triangle at full wheel |
|---|---|---|
| `mw_lfo_vco_1_frequency_modulation` | Osc A pitch | −3.30 … +4.01 semitones |
| `mw_lfo_vco_2_frequency_modulation` | Osc B pitch | −3.30 … +3.97 semitones |
| `mw_lfo_vco_1_pulse_width_modulation` | Osc A pulse width | ±0.39 of the cycle (0.074 … 0.855 high fraction around 0.495); positive LFO makes the pulse narrower-high (larger PW display) |
| `mw_lfo_vco_2_pulse_width_modulation` | Osc B pulse width | as A (not separately measured) |
| `filter_lfo_modulation` | cutoff | −3.67 … +4.29 octaves (0.40 octave pk per 0.1 wheel; wheel 0 = none) |

PW modulation depth vs wheel (triangle, PW 50 %): wheel 0.05: 0.477–0.516, 0.1: 0.453–0.531, 0.3: 0.371–0.605, 1.0: 0.074–0.855. Pulse width cannot pass 100 % (silent) or 0.

Pitch modulation is exponential (in semitones), filter modulation in octaves, PW modulation linear in duty.

## Poly-Mod

Two sources, each with its own amount (0 … 10 = 10·knob, unipolar):
- **Filter envelope** × `filter_envelope` (labelled "Filter Envelope"; not the VCF env amount). Uses the per-voice filter envelope value 0…1. The VCF env amount knob does not change it.
- **Osc B** × `osc_2` (labelled "Osc 2"). Uses the per-voice Osc B waveform as selected on Osc B (any mix of saw/tri/pulse), independent of the Osc B mixer level (all tests had Osc B level 0). Works with Osc B in Lo-Freq mode.

Their sum goes to each destination whose switch is on: `freq_1` (Osc A pitch), `pulse_width_1` (Osc A pulse width), `filter_cutoff` (cutoff).

Measured depths per amount unit (display unit, 0…10):

| source → destination | per unit | checks |
|---|---|---|
| filter env → Osc A pitch | **+3.663 semitones** × env | amount 1…10 at sustain 1: +3.67, 7.34, 11.00, 14.66, 18.32, 21.98, 25.65, 29.29, 32.95, 36.63 st; amount 3 at sustain 0.5: +5.50 st |
| filter env → Osc A PW | high fraction **−0.299** × env (PW display +29.9 % per unit) | amount 1: 0.495 → 0.196; amount ≥ 2 at sustain 1: pulse goes to 100 % = silent |
| filter env → cutoff | **+1.753 octaves** × env | 0.25 → 0.4385, 1 → 1.754, 2 → 3.507, 3 → 5.260 octaves (linear) |
| Osc B → Osc A pitch | **±0.70 semitones** × B | Osc B triangle in Lo-Freq: amount 1 → −0.67…+0.78 (incl. +0.06 base), 5 → −3.44…+3.60, 10 → −6.88…+7.15 st |
| Osc B → Osc A PW | **±0.058** high fraction × B | amount 5, triangle: 0.20 … 0.79 |
| Osc B → cutoff | **−0.224 … +0.250 octaves** × B | amount 2: ±0.47, 5: −1.36…+1.47, 10: −2.24…+2.50 octaves |

Here B is the Osc B waveform scaled to ±1 (triangle peak = ±1). At audio rate, Osc B → Osc A pitch is exponential FM: with Osc B saw at the same pitch, Osc A's average frequency rises with the amount (C3, amount 4: Osc A cycles span 158–173 Hz instead of 130.9 Hz). Osc B → pitch with Osc B saw or pulse was not mapped as carefully as the triangle; assume the same ±0.70 st per unit for a ±1 waveform (uncertain ±20 %).

Combined with sync this gives the classic sweeping sync sound: Poly-Mod filter env → Osc A pitch with sync on.

## Uncertainty

Semitone depths ±0.02 st; octave depths ±0.01 oct; duty ±0.005. LFO shape weights for combined waveforms are rough (±0.05).