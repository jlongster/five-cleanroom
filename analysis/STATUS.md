# Analysis team status

**SPEC v1 READY** (spec/README.md). Q1–Q8 answered in spec/QUESTIONS.md (Q6–Q8 with new measurements: `m_q6_q8.py`, `m_q7b.py`, `out/q6_q8.json`).

## Host
- Python 3.12 venv + Spotify pedalboard 0.9.26 on the Mac (`~/five-analysis`). Loads the VST3 as an instrument and renders MIDI offline (48 kHz by default; 44.1/96 kHz checked).
- Gotcha: `process(..., reset=True)` makes the plugin revert to its stored state and drops host parameter edits. All renders use `reset=False`. Voices are cleared with CC123/CC120 plus 0.3 s of settle time before each measurement.
- 601 host parameters (many are FX, browser or MPE). Display mappings: `analysis/mac/param_maps.json`, `spec/data/param_display_tables.csv`.
- Copies of all scripts and results: `analysis/mac/` (`five.py` = host + analysis helpers; `m_*.py` = measurement campaigns; `a_*.py` = fits; `t_*.py` = one-off checks; `out/` = JSON results and plots). Large .npy/.npz raw arrays stay on the Mac only.

## Progress
- [x] Host built, parameters listed, middle C rendered
- [x] Oscillators: waveforms, PW, combined waveforms, tuning/tracking, ranges, fine, master tune, sync, Lo-Freq, key follow, phase, aliasing, DC
- [x] Mixer/noise: levels, taper, spectrum, distribution, shared noise, summing linearity
- [x] Output stage: 2× DC-blocking HPF (5.3/7.5 Hz) after the VCA, fixed HF path response, master volume, mono
- [x] Filter: cutoff curve, response at res 0, resonance → k, passband loss, self-oscillation threshold/amplitude/purity, key tracking, env amount, high-cutoff behaviour, linearity, sample-rate independence
- [x] Envelopes: closed-form attack (RC toward 2.3106) and logistic decay/release (b = 0.84842, λ = 8.46/T), times, sustain, retrigger, velocity; filter env = same laws
- [x] LFO, wheel mod, Poly-Mod
- [x] Voices: polyphony 5, allocation/stealing, unison, glide/legato, per-voice dispersion tables, bend, velocity/aftertouch, stereo, levels
- [~] Extras (FX, arp, mod matrix, macros): listed only (optional)

## Known gaps / lower confidence
- Wheel-mod noise source depth; combined LFO waveform weights.
- Resonance dispersion expressed only as output-level change.
