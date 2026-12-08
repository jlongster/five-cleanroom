# Five: implementation status

Implementation team's progress report. Reads only `spec/` and the top-level README.

## Layout

| Crate | What |
| --- | --- |
| `five-dsp` | The sound engine. No UI deps; real-time safe (no allocation, locks or blocking in `Synth::render`, checked by a counting-allocator test). |
| `five-render` | Offline renderer: patch JSON + note list → WAV. |
| `five-app` | The desktop app (binary `five`): Rune UI, cpal audio out, midir MIDI in, on-screen and computer keyboard, patch open/save. |

## Spec status: fitted to SPEC v1

Every control now uses the reference's knob convention (host-normalized 0..1), so a knob value means the same thing in Five and in the spec. Patch files, `five-render --set` and patch JSON accept Five's ids **or the reference's host ids** from spec/parameters.md (`P::from_id`, `REFERENCE_IDS`). `five-render spec-init …` renders from the spec's measurement init patch.

| Area | Spec source | Five | Checked by |
| --- | --- | --- | --- |
| Control set | parameters.md | 5 fixed voices; velocity, voice count, release switch, unison priority, single vintage knob dropped; Legato, Bend range, 7 dispersion amounts added | `params.rs` |
| Osc waveforms | oscillators.md | rising saw ±0.61, pulse ±0.38 (low first, display % = low fraction, 100 % silent), triangle ±0.465 max at reset, fixed combination weights; ×1.03 to undo the filter's k = 0.03 | `spec.rs: bare_waveform_amplitudes`, `osc.rs` tests |
| Tuning | oscillators.md | −24…+36 st, fine ±60.12 ct, master tune 400–480 Hz, deterministic pitch-tracking error table, Lo-Freq ÷32, keyboard-off 92.17 Hz, free-running phase, sync | `c4_sounds_with_the_measured_tracking_error`, `frequency_knob_…`, `osc_b_keyboard_off_and_lo_freq`, `sync_output_period_is_osc_b` |
| Mixer | mixer.md | linear osc levels, noise audio-taper table, one shared near-Gaussian noise source with an extra 14 kHz roll-off, noise level calibrated to 0.152 RMS | `osc_levels_are_linear_and_noise_follows_its_taper` |
| Filter | filter.md | linear ZDF ladder, fc = 6.9·900^knob, measured k table, no passband compensation, key follow on/off from note 36, env amount 1.1135 oct/unit, at high cutoffs a **ladder with delayed feedback** (8.93 µs, stage cutoff raised so the loop still oscillates at the nominal cutoff, feedback scaled to that loop's threshold, fitted to every Q6/Q9 case), self-oscillation from display 6.9 with level from the RMS table (tanh feedback saturator, slight even-harmonic asymmetry) | `cutoff_knob_is_the_self_oscillation_frequency`, `self_oscillation_level_grows_with_resonance`, `self_oscillation_fades_above_9_khz`, `key_follow_…`, `env_amount_…`, `response_at_high_cutoffs_matches_the_measured_table`, `high_cutoff_response_with_resonance_matches_the_grid` (every row under 1.1 dB rms; knob 1.0, resonance 3–6.8 under 1.0, mean under 0.9), `high_cutoff_full_resolution_cases` (all 30 cases of `filter_hicut_fullres.csv` under 1.0 dB), filter unit tests (−3 dB at 0.435·fc, −12 dB at fc, passband 1/(1+k)) |
| Envelopes | envelopes.md | attack toward L = 2.3106 from the current level; logistic decay/release (b = 0.84842, λ = 8.46/T); time tables from `param_display_tables.csv` (101 points); sustain linear; release always on | `env.rs` tests (convexity, −1/−6/−20/−40/−60 dB milestones, retrigger), `attack_reaches_…`, `release_times_…`, `sustain_is_linear_gain` |
| LFO / wheel | modulation.md | free-running, rate table, asymmetric triangle (−0.823), unipolar square and ramp, combined weights, LFO↔noise crossfade, depth linear in the wheel; depths 4.01 st, 4.29 oct, 0.43 duty per triangle peak | `lfo.rs` tests, `lfo_rate_display_table` |
| Poly-Mod | modulation.md | filter env 3.663 st / 0.299 duty / 1.753 oct per unit; Osc B: triangle ±0.707 st, saw unipolar 0 … +1.866 st, pulse 0 / +1.208 st per unit, combinations by the mix weights; PW and cutoff scale the same way (Q8) | `poly_mod_filter_env_to_osc_a_pitch`, `osc_b_poly_mod_scale_and_polarity_per_waveform` |
| Voices | voices.md | round-robin with return-to-free-voice, held-key retrigger, steal releasing then oldest, rotation reset on all-notes-off; unison all 5, last-note priority with return (the return retriggers the envelopes; it glides with Legato off and jumps with Legato on, Q7), detune −7.1/−4.25/0/+4.25/+7.1 ct per display unit; glide constant rate (s per octave) from the last played note, Legato; bend ±range | `free_voices_rotate_…`, `stealing_…`, `unison_is_last_note_priority_with_return`, `unison_return_retriggers_and_glides_unless_legato`, `glide_is_constant_rate_…`, `legato_…`, `bend_shifts_by_the_range` |
| Dispersion | voices.md | the measured per-voice offset table × display (pitch A/B, cutoff, PW, level, env times, mod depth; resonance offsets inferred roughly) | — (static tables) |
| Output | signal_flow.md | mono; 17 kHz one-pole path roll-off; HPF 5.3 Hz + 7.5 Hz after the VCA; master volume table in dB; no limiter in five-dsp/five-render | `one_saw_voice_level_at_c2_c4_c6` (0.347/0.340/0.302 RMS), `master_volume_display_is_the_gain` |

Not built (spec: optional, extras.md): effects, arpeggiator, chord memory, extended mod matrix (velocity/aftertouch routing), macros, tempo-synced LFO.

### Known gaps and guesses

- Resonance dispersion offsets are inferred from the measured level changes (spec says "very roughly"); envelope dispersion scales all segment times (spec measured release only).
- LFO combinations other than triangle+square use guessed weights; noise as a wheel-mod source uses std 0.45 triangle-peak units (spec: uncertain).
- The pitch-tracking error is applied per control block from the voice's base pitch, so fast pitch modulation doesn't move it.
- Self-oscillation above ~9 kHz is not limited the way the reference is (it keeps oscillating).
- High cutoffs with resonance are now within the measurement's own noise: knob 1.0, resonance 3 / 5 / 6 / 6.5 / 6.8 went 1.61 / 2.85 / 3.36 / 3.52 / 3.78 dB rms (one ladder) → 1.39 / 2.02 / 2.20 / 2.31 / 2.45 (two-part model, replaced) → 0.82 / 0.87 / 0.89 / 0.78 / 0.88 (delayed feedback).
- Self-oscillation above 9 kHz now fades like the reference (filter.md "High cutoffs"): the oscillation stays near 9 kHz and fades out by 18 kHz. Before → after (key follow, resonance 10; spec in brackets): nominal 9.25 kHz 9238 Hz / 0.683 → 9238 Hz / 0.731 RMS [9.25 kHz, 0.74]; 11.8 kHz 11771 Hz / 0.655 → 9074 Hz / 0.533 [0.54]; 13.1 kHz 13058 Hz / 0.639 → 8989 Hz / 0.503 [9.0 kHz, 0.51]; 18 kHz 0.577 → 0.000 [silent]; 25 kHz 0.215 → 0.000 [silent]. Between the measured points (9.25–13.1 kHz, 13.1–18 kHz) frequency and level are interpolated, since the spec has nothing there.

## Engine notes

PolyBLEP/BLAMP oscillators at 2× oversampling with a 63-tap Kaiser half-band decimator; ZDF/TPT ladder; parameters smoothed over 10 ms; 32-sample control blocks.

## How to run

```sh
cd synth
cargo test --release -p five-dsp              # unit tests, whole-synth tests, spec tests (tests/spec.rs)
cargo test -p five-app                        # UI interaction tests and an MCP round trip
cargo run --release -p five-app               # the app (binary: five)
cargo run --release -p five-render -- spec-init "0 60 100 1" --set filter_resonance=1 -o out.wav
cargo run -p five-app -- --snap panel.png [--scene brass|playing]   # headless UI render
```

`five-render` notes: lines `time note velocity duration`, or `time param <id> <value>`, `time wheel v`, `time bend v`, `time sustain 0|1`, `time length secs`; also JSON (see `five-render/src/main.rs`). `--set id=value` overrides a parameter (Five or reference id); `--bits 32f|24|16`; `--sr`.

App keys: `A W S E D F T G Y H U J K O L P ; '` play (C to F), `Z`/`X` octave, ⌘O open, ⌘S save, ⇧⌘S save as. Knobs: drag vertically, scroll, double-click resets. The app adds a soft knee above −0.4 dBFS (the reference has none) so a loud chord doesn't hard-clip at the device.

## MCP server (agents drive Five)

The app serves an MCP server named **five** (Streamable HTTP, JSON responses, `five-app/src/mcp.rs`). It starts with the app (`FIVE_MCP=0` turns it off) and listens on `127.0.0.1:7355` and the Mac's Tailscale address (`http://100.109.145.97:7355/mcp`; `FIVE_MCP_ADDRS` overrides). Auth is a bearer token from `~/.config/five/mcp-token`, made on first run. Requests go to the UI thread, so the panel and keys follow every change.

| Tool | What |
| --- | --- |
| `list_parameters` | every control: id, reference id, section, kind, range, default, value, display, unit (`section` filter) |
| `get_patch` | current patch: name, unsaved changes, each value and display, the patch JSON |
| `set_parameters` | `{params: {id: knob 0..1 \| {"display": n} \| "on"/"off"}}`; Five or reference ids |
| `init_patch` | load Init |
| `list_patches`, `load_patch`, `save_patch` | factory patches and `~/Music/Five/Patches/*.json`; load by name or patch JSON |
| `play`, `stop_all` | play notes/chords live in the app for a duration (names or numbers) |
| `render` | offline render (current, named or JSON patch, per-render overrides, notes or a score) to `~/Music/Five/Renders`, with URLs (`GET /renders/<file>?token=…`) and an analysis: peak/RMS, pitch (YIN), spectral centroid, octave bands, RMS envelope every 0.1 s |

The render tool and `five-render` share `five_dsp::score`; the analysis is `five_dsp::analysis`. On jamesbox it is in `~/.config/opencode/opencode.jsonc` as `mcp.servers.five` with the token copied to `~/.config/opencode/five-mcp.token`. Start it by starting the app on the Mac: `cd ~/projects/five-cleanroom/synth && nohup ./target/release/five > ~/Library/Logs/five.log 2>&1 &` (the log says where it listens).

## macOS

Built and run on James's Mac (`cargo build --release -p five-app -p five-render`, Rust 1.99.1): the window opens, audio starts on the default output (48 kHz), MIDI inputs are listened to. The UI is idle between events; the audio thread costs about 0.3 % of a core with no notes and about 1 % per sounding voice.

## Log

- 2026-12-08: workspace, DSP building blocks with unit tests, synth + allocation, five-render, Rune app shell with panel, keyboard, wheels, audio/MIDI plumbing, patch save/load, factory patches. Questions Q1–Q5.
- 2026-12-08: macOS release build and run verified.
- 2026-12-08: MCP server "five" in the app (10 tools), shared score/analysis in five-dsp, note names in scores; verified from jamesbox over the tailnet.
- 2026-12-08: self-oscillation fades above 9 kHz (to silence by 18 kHz), from filter.md's measured points; allocation test counts per thread. Builds and tests on worker boxes.
- 2026-12-08: Q9 data: replaced the two-part filter with a ladder whose feedback lags 8.93 µs (three global constants), fitted to the full-resolution cases; 29 spec tests.
- 2026-12-08: two-part filter at high cutoffs with resonance (see Known gaps for before/after); Q9 asked.
- 2026-12-08: Q6–Q8 answers applied: Osc B Poly-Mod scaling and polarity, unison return retrigger and Legato-dependent glide, high-cutoff widening refit (1.197×) and resonance grid. 28 spec tests.
- 2026-12-08: SPEC v1 fitted: new control set with the reference's knob convention and ids, all curves from the spec tables, oscillator amplitudes and combination weights, envelope laws, linear ladder with calibrated self-oscillation, round-robin allocation, unison, constant-rate glide, Legato, dispersion, output stage. 25 spec-table tests. Panel regrouped (Envelopes, Vintage). Questions Q6–Q8.