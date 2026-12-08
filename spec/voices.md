# Voices

## Polyphony

**5 voices**, fixed (no host parameter changes it). Holding 6 or more notes leaves exactly 5 sounding.

## Allocation and stealing (answers Q4)

Measured by giving each voice a recognizable pitch offset (pitch dispersion 1.0) and watching which voice plays each note.

- **Free voices are assigned round-robin**: voice 0, 1, 2, 3, 4, 0, … in order of note-ons, even when every voice is free (non-overlapping notes 60, 62, 64, 66, 67, 69, 71, 72 went to voices 0, 1, 2, 3, 4, 0, 1, 2).
- **Exception, same key again**: if the key's previous voice is free (released), the note goes back to that voice without advancing the rotation (… 60 → v3, 62 → v4, 60 → v3, 60 → v3, then 64 → v0). If another note has used that voice since, normal rotation applies.
- **Re-pressing a key that is still held** retriggers the voice that is already playing it (no second voice; the envelopes restart from their current level). The first note-off for that key then releases it.
- **Stealing when all 5 voices are busy**: a **releasing** voice is taken first (5 held, one released, new note → the released one is replaced; the oldest held note keeps playing). If all 5 are held, the **oldest** note is stolen. The stolen voice's envelopes restart from their current level (envelopes.md); how quickly the old note is cut was not measured.
- After an all-notes-off/all-sound-off the rotation restarts at voice 0.

## Unison

`unison` on: **all 5 voices** play one note (monophonic).
- **Note priority: last note**, with return to still-held notes: hold 60, add 64 → 64, add 55 → 55, release 55 → back to 64, release 64 → back to 60.
- **Detune** `detune` (display 0.5 … 10, linear: display = 0.5 + 9.5·knob): the five voices sit at symmetric offsets **−7.1, −4.25, 0, +4.25, +7.1 cents per display unit** (ratio 0.6 between inner and outer pairs). Measured at C7: display 0.5 → −3.56, −2.12, 0, +2.11, +3.54 cents; 2.88 → −20.4, −12.2, 0, +12.2, +20.4; 5.25 → −37.2, −22.3, 0, +22.3, +37.2; 10 → inner pair ±42.6 (outer pair ≈ ±71, outside the analysis window). The minimum (0.5) is not zero detune. Per-voice dispersion offsets add on top.
- **Level**: the 5 voices are simply summed (no gain compensation; see signal_flow.md).
- **Envelopes retrigger on every new unison note**, from their current level, with Legato on or off (measured with the noise source so the level reading does not depend on oscillator phases).
- **Returning to a still-held note** (the top note is released): the voices change pitch **and the envelopes retrigger** (attack from the current level: hold 48, add 60, release 60 after the envelope settled at sustain 0.3 → level 0.23 → 0.30 after 0.1 s, 0.62 after 0.6 s, 0.70 after 1.0 s, then decays again), with Legato on or off and with or without glide.
- **Glide on the return** follows the Legato switch: Legato **off** → the return glides at the normal rate (display 0.727 s/oct: 60 → 48 over 0.73 s, linear); Legato **on** → the return jumps immediately (no glide), even though the upward overlapping note did glide.
- **Stereo**: none; unison output is mono like everything else.

## Glide

`glide_s`: display 0 … 2.0. **Constant rate, linear in pitch: the display value is the time to glide 12 semitones.** Measured with display 0.727: 6 semitones 50 % point at 0.185 s, 12 st at 0.365 s, 24 st at 0.730 s. For a 12-st glide at displays 0.152 / 0.436 / 1.21 / 2.00 s: 99 % point at 0.154 / 0.434 / 1.20 / 1.99 s, 50 % point at 0.078 / 0.222 / 0.612 / 1.010 s (linear: 50 % at half the time). Display table (knob 0, 0.1, … 1): 0, 0.009, 0.023, 0.047, 0.087, 0.152, 0.259, 0.436, 0.727, 1.21, 2.00 s.

Glide is per voice and starts from the **last played note's pitch** (the previous note of the instrument, not of that voice): in poly mode, a new note on a different voice still glides from the previous note's pitch.

**Legato** (`legato`):
- Off: glide on every new note (poly and unison).
- On: glide only when the new note overlaps a held note (legato playing); separated notes jump to pitch. Measured in poly mode with 2 notes: separated → no glide; overlapping → glide over the full time.
- Envelope retriggering is not changed by Legato in the cases measured.

Unison (measured with the filter lowered to 148 Hz so the fundamental dominates): an overlapping upward note glides at the same constant rate with Legato off or on (48 → 60 in 0.72 s at display 0.727). For the return to a held note see Unison above. Uncertainty ±10 ms.

## Pitch bend

`pitch_bend_range_semitones`: 1 … 12, stepped. Bend (`pitch_bend` parameter or MIDI pitch wheel; identical) shifts both oscillators by ±range semitones exactly (range 2: −1.972 / +2.036 st measured, i.e. ±2.00 around the +3 cent tracking offset at C4). Symmetric up and down. Whether bend also moves the filter key tracking was not checked.

## Velocity and aftertouch

No effect by default on level, filter or anything else (velocity 1 vs 127 identical). Both can be routed only through the optional extended mod section (extras.md).

## Per-voice "dispersion" (vintage) offsets

Seven controls give each voice a **fixed, static** offset (it does not change from note to note, does not drift, and depends only on the voice number 0–4; repeated renders give identical values). Each offset scales linearly with the control's **display** value (several controls have a non-linear knob→display table; see parameters.md). Measured per voice at display 1.0, with the other dispersions 0:

| control (display range) | quantity | voice 0 | voice 1 | voice 2 | voice 3 | voice 4 |
|---|---|---|---|---|---|---|
| `oscillators_pitch_dispersion` (0…1) | Osc A pitch, cents | +9.77 | −15.47 | +4.89 | −17.91 | +5.70 |
| same | Osc B pitch, cents | 0.00 | +16.28 | +9.77 | −20.35 | −4.07 |
| `filter_cutoff_dispersion` (0…1) | cutoff, cents (at 409 Hz) | 0 | −61.7 | +109.5 | −87.4 | +29.3 |
| `oscillators_pulse_width_dispersion` (0…1) | pulse high fraction (from 0.495) | −0.088 | +0.070 | −0.097 | +0.143 | −0.086 |
| `level_dispersion` (0…1) | voice level | −22.1 % | +18.2 % | 0 | +9.8 % | −20.1 % |
| `envelope_times_dispersion` (0…1) | release time (to −20 dB) | 0 | −49 % | +13.7 % | +31 % | +10.9 % |
| `filter_resonance_dispersion` (0…1) | output RMS at cutoff 807 Hz, resonance 6 | +40.6 % | −29.3 % | −47.3 % | +13.1 % | 0 |
| `modulations_dispersion` (0…1) | LFO pitch depth | 0 | +5.3 % | +1.7 % | −6.2 % | −3.6 % |

- The pitch offset is constant in cents across the keyboard (voice 2 at 1.0: +4.88 cents at notes 36, 60 and 84).
- Checks of linearity in display value: pitch at knob 0.5 (display 0.269): +2.63, −4.16, +1.31, −4.82, +1.53 cents (0.269 × the 1.0 values); cutoff at display 0.223: 0, −13.6, +24.8, −19.1, +6.7 cents; PW and level at display 0.5: half the 1.0 values.
- The resonance row is the effect on the output level of a resonant setting (not k itself): it implies per-voice resonance offsets of very roughly ±1 display unit at dispersion 1. The envelope row was measured on the release only; assume all four segment times of both envelopes scale by the same per-voice factor (unverified).
- The reference's **startup patch** has these at: pitch 0.044, PW 0.068, cutoff 0.011, resonance 0.116, envelopes 0.060, modulations 0.116, level 0.108 (display values). So a default patch has voices spread by about ±0.8 cents in pitch, ±1 cent in cutoff, ±0.01 in PW, ±2 % in level.
- In unison each of the 5 voices keeps its own offsets.

Five does not need the exact numbers per voice; it needs the same magnitudes and the fact that they are static per voice. Using this table reproduces the reference exactly.