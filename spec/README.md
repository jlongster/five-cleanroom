SPEC v1 READY

# Five: functional spec (from black-box measurements)

This folder describes, control by control, how the reference instrument behaves, so that Five can be built to match it without access to the reference. Everything here comes from rendering the reference through a host and measuring its audio output (see "Method"), plus public knowledge of the 1978 hardware's architecture.

## Index

| File | Contents |
|---|---|
| [parameters.md](parameters.md) | Every host-exposed control: id, range, default, stepping, knob→display mapping, and which spec section covers it |
| [signal_flow.md](signal_flow.md) | Voice architecture and the order of blocks; output stage (DC-blocking high-pass, fixed path response, master volume, mono output); levels |
| [oscillators.md](oscillators.md) | Osc A / Osc B: waveforms, amplitudes, combined waveforms, pulse width, tuning, pitch-tracking error, ranges, fine tune, sync, Lo-Freq, keyboard on/off, phase, aliasing |
| [mixer.md](mixer.md) | Osc A / Osc B / Noise levels, noise spectrum and distribution, summing linearity |
| [filter.md](filter.md) | 4-pole low-pass: cutoff curve, response shape, resonance, passband loss, self-oscillation, key tracking, env amount, linearity |
| [envelopes.md](envelopes.md) | Filter and amp ADSR: curve shapes as closed-form formulas, time tables, sustain, retrigger, velocity |
| [modulation.md](modulation.md) | LFO (rate, shapes, free-running), wheel mod (source mix, destinations, depths), Poly-Mod (sources, destinations, depths) |
| [voices.md](voices.md) | Polyphony, allocation and stealing, unison (detune, priority), glide/legato, per-voice "dispersion" (vintage) offsets, pitch bend, velocity/aftertouch |
| [extras.md](extras.md) | Optional: effects, arpeggiator, extended mod matrix, macros |
| [QUESTIONS.md](QUESTIONS.md) | Questions from implementation, with answers |
| `data/*.csv` | Measured tables (full resolution) referenced from the sections |
| `plots/*.png` | Measured plots referenced from the sections |

## Conventions

- **knob** = the host's normalized parameter value, 0..1 (what a DAW automates). **display** = the value the reference shows for that knob position (its own units: Hz, s, dB, 0..10 ...). Every curve is given against the knob, and the display value is listed next to it. Full knob→display tables (101 points per continuous control) are in `data/param_display_tables.csv`.
- Notes are MIDI note numbers; A4 = 69 = 440 Hz unless master tune is changed. "Cents error" is relative to 12-TET.
- Levels are digital full scale (1.0 = 0 dBFS) at **master volume 0 dB** unless stated. The reference's own startup patch uses master volume −13.1 dB.
- All measurements were made at 48 kHz unless stated. The reference sounds the same at 44.1, 48 and 96 kHz (filter responses agree within 0.5 dB to 20 kHz, pitch within 0.001 cents), so Five should be sample-rate independent (oversample where needed).

## Measurement "init patch"

Unless a section says otherwise, each measurement started from this patch and changed one thing:
Osc A saw on, pulse off, level 10, freq 0 semitones, sync off; Osc B all waveforms off, level 0, freq 0, fine 0, keyboard on, Lo-Freq off; noise 0; all Poly-Mod amounts 0 and destinations off; wheel-mod destinations off, wheel 0; filter cutoff knob 1.0 (display 6214 Hz), resonance 0, key follow off, env amount 0; both envelopes A=min, D=min, S=1, R=min; unison/legato/glide off; all "dispersion" (vintage) amounts 0; effects bypassed; master volume 0 dB. Note on velocity 100.

## Method (for the record)

Offline host (Python + pedalboard) on the Mac. Before each measurement: all-sound-off, set parameters, 0.3 s settle, then render MIDI. Analysis with numpy/scipy: high-resolution frequency estimation (DTFT peak search), phase-coherent cycle averaging, harmonic projection, Welch PSD with white noise as the probe for filter responses (ratio against the fully-open path), Hilbert envelopes, self-oscillation frequency tracking. The reference is deterministic: with dispersion 0, repeated renders give identical pitch to < 0.01 cents. Uncertainties are given per section.

## Summary of the instrument (what to build)

5-voice polyphonic subtractive synth. Per voice: Osc A (saw, pulse, hard-sync to B) and Osc B (saw, triangle, pulse, Lo-Freq mode, keyboard on/off) → mixer with a shared white-noise source → 4-pole (24 dB/oct) resonant low-pass ladder filter that self-oscillates → VCA → two first-order DC-blocking high-pass stages (≈5.3 Hz and 7.5 Hz). Two ADSR generators (filter, amp) with a "charge toward 2.31× target" attack and a logistic-shaped decay/release. Poly-Mod routes filter-env and Osc B to Osc A pitch, Osc A pulse width and cutoff. One global LFO (ramp/triangle/square, 0.015–30 Hz) mixed with noise, scaled by the mod wheel, routed to Osc A/B pitch, A/B pulse width and cutoff. Unison stacks all 5 voices with symmetric detune. Glide is constant-rate (seconds per octave). Each voice has fixed per-voice "vintage" offsets of pitch, pulse width, cutoff, resonance, envelope times, mod depth and level. Output is mono (identical L and R).