# Five: implementation status

Implementation team's progress report. Reads only `spec/` and the top-level README.

## Layout

| Crate | What |
| --- | --- |
| `five-dsp` | The sound engine. No UI deps; real-time safe (no allocation, locks or blocking in `Synth::render`, checked by a counting-allocator test). |
| `five-render` | Offline renderer: patch JSON + note list → WAV. |
| `five-app` | The desktop app (binary `five`): Rune UI, cpal audio out, midir MIDI in, on-screen and computer keyboard, patch open/save. |

## Engine (five-dsp)

- **Oscillators** (`osc.rs`): phase-accumulator saw / pulse / triangle (any mix), PolyBLEP steps and PolyBLAMP corners placed at their exact sub-sample time, hard sync (A slaved to B) with BLEP-corrected resets, audio-rate FM (poly-mod).
- **Filter** (`filter.rs`): 4-pole ZDF/TPT ladder low-pass (Zavalishin), feedback solved per sample, saturating input stage, partial passband compensation. Self-oscillates above k≈4.
- **Envelopes** (`env.rs`): RC-style exponential ADSR; attack aims at 1.3 and stops at 1.0; decay/release times are "90 % of the way".
- **Voice** (`voice.rs`): osc A + osc B + noise → mixer → ladder → VCA; poly-mod (filter env and osc B → freq A / PW A / cutoff); wheel-mod (LFO↔noise blend × wheel → freq A/B, PW A/B, cutoff); keyboard tracking off/half/full; velocity to cutoff and level; per-voice "vintage" spread.
- **Synth** (`synth.rs`): up to 16 voices (choice 1–16), round-robin allocation (longest-released first, oldest stolen), same-key retrigger, sustain pedal, unison (last/low/high priority, detune spread), glide, pitch bend range, 10 ms knob smoothing, 2× oversampling with a 63-tap Kaiser half-band decimator, DC blocker.
- **Parameters** (`params.rs`): one table of every control (id, name, section, kind, default). Values are knob positions (0..1, switches 0/1, choices by index). `curves.rs` maps positions to physical units through interpolated tables, so fitting to the spec is editing tables.
- **Patches** (`patch.rs`): JSON `{"format":"five-patch","version":1,"name":…,"params":{id: value}}`; unknown ids ignored, missing ones default.

## Spec status

- `spec/README.md` does not exist yet; no "SPEC v1 READY". Every curve in `curves.rs` is a first guess from the 1978 hardware's published ranges, **not** yet fitted to the spec.

| Area | Source |
| --- | --- |
| Cutoff, resonance, env amount curves | guess |
| Envelope times | guess |
| LFO rate, glide | guess |
| Osc ranges, PW, low-freq mode | guess |
| Poly-mod / wheel-mod depths | guess |
| Mixer / output levels | guess |
| Voice allocation, unison priority | guess |

## How to run

```sh
cd synth
cargo test -p five-dsp -p five-app                 # DSP + UI interaction tests
cargo run --release -p five-app                    # the app (binary: five)
cargo run --release -p five-render -- init "0 60 100 1; 0.5 64 100 1" -o out.wav
cargo run -p five-app -- --snap panel.png [--scene brass|playing]   # headless UI render
```

`five-render` notes: lines `time note velocity duration`, or `time param <id> <value>`, `time wheel v`, `time bend v`, `time sustain 0|1`, `time length secs`; also JSON (see `five-render/src/main.rs`). `--set id=value` overrides a patch parameter; `--bits 32f|24|16`; `--sr`.

App keys: `A W S E D F T G Y H U J K O L P ; '` play (C to F), `Z`/`X` octave, ⌘O open, ⌘S save, ⇧⌘S save as. Knobs: drag vertically, scroll, double-click resets.

## macOS

Built and run on James's Mac (`cargo build --release -p five-app -p five-render`, Rust 1.99.1): the window opens, audio starts on the default output (48 kHz), MIDI inputs are listened to (none were connected). The UI is idle between events (no frame loop at rest); the audio thread costs about 0.3 % of a core with no notes and about 1 % per sounding voice.

## Log

- 2026-12-08: workspace, DSP building blocks with unit tests, synth + allocation, five-render, Rune app shell with panel, keyboard, wheels, audio/MIDI plumbing, patch save/load, factory patches. Waiting on spec. Questions Q1–Q5 asked in spec/QUESTIONS.md.
- 2026-12-08: macOS release build and run verified; soft output limiter in the app (not in five-dsp/five-render, so renders stay measurable).