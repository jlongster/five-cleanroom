# Extras (optional)

These exist in the reference but are not part of the core 1978 design. Five may skip them or make its own versions. Only parameter lists and quick observations, no detailed measurements.

## Effects

Three effect slots (`fx1_*`, `fx2_*`, `fx3_*`, plus `fx_routing` serial/parallel). Each slot has parameters for every effect type (reverb, delay, chorus, flanger, phaser, distortion/wavefolder, compressor, bit crusher, multi-mode filter, parametric EQ, stereo pan, a "JUN-6" style chorus, tape echo, pitch-shift delay, multiband compressor, "BL-20" flanger), with dry/wet and bypass per slot. **The effect type of each slot is not exposed as a host parameter**, so it could not be switched from the host. In the startup patch the slots are bypassed or at 0 % wet in our measurements (all spec measurements were made with all three slots bypassed and at 0 % wet). The effects are the only place stereo could come from.

## Arpeggiator

`arp_on_off`, `arp_rate_unsynced_hz` (0.05–31.5 Hz), `arp_rate_synced`, `rate_type`, `pattern` (5 patterns, first is "Up"), `arp_octave_range` (1–4), `arp_repeat` (1–4), `arp_gate` (5–100 %). Not measured.

## Chord memory, hold

`chord_mode_on_off`, `hold` (sustain latch). Not measured.

## Extended modulation section

A second LFO (`lfo_2_*`: rate 0.01–80 Hz, synced rates, amplitude, initial phase), a function generator (`function_*`), and modulation amounts (−1 … +1, centre = 0, with a non-linear taper: knob 0.6 → 0.023, 0.7 → 0.074, 0.8 → 0.187, 0.9 → 0.439) for: LFO 2 (2 destinations), function (2), velocity (3), aftertouch (3), mod wheel (3), keyboard tracking (3), MPE slide (2). **The destinations of these slots are not exposed as host parameters**; with all amounts at 0 (the measurement state) they do nothing. This is where the reference's velocity and aftertouch response lives; by default there is none.

`modulations_section_on_off` and `keyboard_section_on_off` are UI section toggles; switching them made no audible difference in the init patch.

## Macros

`brightness`, `timbre`, `time`, `movement` (0–1). Changing them through the host changed neither the sound nor any other parameter's value in our tests. Optional.