# Parameters

All controls the reference exposes to a host, apart from preset-browser and hardware-controller helpers, MPE per-channel inputs, and the effect-slot parameters (those are in [extras.md](extras.md)). 601 host parameters exist in total.

- **knob** = normalized host value 0..1. **Display** = the reference's own value text. "Default" is the reference's startup patch, which is a sound, not an init patch.
- Continuous controls: the full knob→display table (101 points) is in `data/param_display_tables.csv`. Formulas for the important ones are in the section files.
- Stepped controls: on/off switches are 2 steps (knob 0 = Off, 1 = On). For a stepped control with N steps, step i sits at knob i/(N−1).
- **No host parameters exist for:** voice count (always 5), number of unison voices (always all 5), filter key-follow amount (on/off only), velocity or aftertouch routing (they reach destinations only through the extended mod-matrix amounts, which are all 0 by default; their destination choices are not exposed), or the amp-envelope release on/off switch of the 1978 panel (release always applies).

## Answer to Q1 in short

Front-panel controls of the 1978 design, plus: master tune, master volume, glide and legato, unison and unison detune, pitch-bend range 1–12, mod wheel and bend as parameters, 7 "dispersion" (vintage) amounts, 4 macros, an arpeggiator, chord memory, an extended mod section (a second LFO, a function generator, and amounts for velocity, aftertouch, wheel, key-tracking and MPE slide), and 3 effect slots. Polyphony is fixed at 5. No velocity response by default.

| id | name | display range | stepping | default | meaning (measured) | spec |
|---|---|---|---|---|---|---|
| `vco_1_frequency_semitones` | VCO 1 Frequency | -24 … 36 | 61 steps | -12 (knob 0.200) | Osc A frequency, semitone steps. knob=(st+24)/60 | [oscillators.md](oscillators.md) |
| `vco_1_pulse_width` | VCO 1 Pulse Width | 2.00 … 100 | continuous | 50.5 (knob 0.495) | Osc A pulse width. Display % = fraction of the cycle the pulse is LOW; 100 % = silent | [oscillators.md](oscillators.md) |
| `sawon1` | SawOn1 | Off … On | 2 steps | On (knob 1.000) | Osc A sawtooth on/off | [oscillators.md](oscillators.md) |
| `vco_1_square` | VCO 1 Square | Off … On | 2 steps | Off (knob 0.000) | Osc A pulse on/off | [oscillators.md](oscillators.md) |
| `vco_1_sync` | VCO 1 Sync | Off … On | 2 steps | Off (knob 0.000) | Osc A hard-synced to Osc B | [oscillators.md](oscillators.md) |
| `vco_2_frequency_semitones` | VCO 2 Frequency | -24 … 36 | 61 steps | 0 (knob 0.400) | Osc B frequency, semitone steps | [oscillators.md](oscillators.md) |
| `vco_2_fine_tune_cents` | VCO 2 Fine Tune | -0.600 … 0.600 | continuous | 0.000 (knob 0.500) | Osc B fine tune. Display unit is semitones (±0.6 = ±60 cents), linear | [oscillators.md](oscillators.md) |
| `vco_2_pulse_width` | VCO 2 Pulse Width | 2.00 … 100 | continuous | 50.5 (knob 0.495) | Osc B pulse width (as Osc A) | [oscillators.md](oscillators.md) |
| `vco_2_saw` | VCO 2 Saw | Off … On | 2 steps | Off (knob 0.000) | Osc B saw on/off | [oscillators.md](oscillators.md) |
| `vco_2_triangle` | VCO 2 Triangle | Off … On | 2 steps | Off (knob 0.000) | Osc B triangle on/off | [oscillators.md](oscillators.md) |
| `vco_2_square` | VCO 2 Square | Off … On | 2 steps | Off (knob 0.000) | Osc B pulse on/off | [oscillators.md](oscillators.md) |
| `vco_2_lfo_mode` | VCO 2 LFO Mode | Off … On | 2 steps | Off (knob 0.000) | Osc B Lo-Freq mode (÷32) | [oscillators.md](oscillators.md) |
| `vco_2_key_follow` | VCO 2 Key Follow | Off … On | 2 steps | On (knob 1.000) | Osc B keyboard tracking on/off | [oscillators.md](oscillators.md) |
| `osc_2` | Osc 2 | 0.000 … 10.0 | continuous | 0.000 (knob 0.000) | Poly-Mod amount from Osc B (0..10) | [modulation.md](modulation.md) |
| `vco_1_level` | VCO 1 Level | 0.000 … 10.0 | continuous | 10.0 (knob 1.000) | Mixer Osc A level, linear amplitude display/10 | [mixer.md](mixer.md) |
| `vco_2_level` | VCO 2 Level | 0.000 … 10.0 | continuous | 10.0 (knob 1.000) | Mixer Osc B level, linear | [mixer.md](mixer.md) |
| `noise_level` | Noise Level | 0.000 … 10.0 | continuous | 0.000 (knob 0.000) | Mixer noise level, audio taper (table in mixer.md) | [mixer.md](mixer.md) |
| `mw_lfo_vco_1_pulse_width_modulation` | MW/LFO VCO 1 Pulse Width Modulation | Off … On | 2 steps | Off (knob 0.000) | Wheel-mod destination PW A | [modulation.md](modulation.md) |
| `mw_lfo_vco_2_pulse_width_modulation` | MW/LFO VCO 2 Pulse Width Modulation | Off … On | 2 steps | Off (knob 0.000) | Wheel-mod destination PW B | [modulation.md](modulation.md) |
| `mw_lfo_vco_1_frequency_modulation` | MW/LFO VCO 1 Frequency Modulation | Off … On | 2 steps | On (knob 1.000) | Wheel-mod destination Freq A | [modulation.md](modulation.md) |
| `mw_lfo_vco_2_frequency_modulation` | MW/LFO VCO 2 Frequency Modulation | Off … On | 2 steps | On (knob 1.000) | Wheel-mod destination Freq B | [modulation.md](modulation.md) |
| `filter_frequency_hz` | Filter Frequency | 6.90 … 6214 | continuous | 6.90 (knob 0.000) | Cutoff. Display Hz = 6.9·900^knob = self-oscillation frequency | [filter.md](filter.md) |
| `filter_resonance` | Filter Resonance | 0.000 … 10.0 | continuous | 0.050 (knob 0.004) | Resonance 0..10; self-oscillates from ≈6.9 | [filter.md](filter.md) |
| `filter_key_follow` | Filter Key Follow | Off … On | 2 steps | On (knob 1.000) | Filter keyboard tracking on/off (100 %, reference note 36) | [filter.md](filter.md) |
| `filter_lfo_modulation` | Filter LFO Modulation | Off … On | 2 steps | Off (knob 0.000) | Wheel-mod destination filter | [modulation.md](modulation.md) |
| `filter_envelope_modulation` | Filter Envelope Modulation | 0.000 … 10.0 | continuous | 7.00 (knob 0.700) | VCF envelope amount 0..10 (1.1135 octaves per unit) | [filter.md](filter.md) |
| `filter_envelope` | Filter Envelope | 0.000 … 10.0 | continuous | 0.000 (knob 0.000) | Poly-Mod amount from the filter envelope (0..10). Not the VCF env amount | [modulation.md](modulation.md) |
| `vcf_attack_s` | VCF Attack | 0.001 … 35.1 | continuous | 0.064 (knob 0.328) | Filter env attack, display = time to peak (s) | [envelopes.md](envelopes.md) |
| `vcf_decay_s` | VCF Decay | 0.005 … 80.0 | continuous | 1.15 (knob 0.568) | Filter env decay (s) | [envelopes.md](envelopes.md) |
| `vcf_sustain` | VCF Sustain | 0.000 … 1.00 | continuous | 0.500 (knob 0.502) | Filter env sustain 0..1 | [envelopes.md](envelopes.md) |
| `vcf_release_s` | VCF Release | 0.004 … 82.0 | continuous | 0.083 (knob 0.442) | Filter env release (s) | [envelopes.md](envelopes.md) |
| `vca_attack_s` | VCA Attack | 0.001 … 35.1 | continuous | 0.072 (knob 0.344) | Amp env attack (s) | [envelopes.md](envelopes.md) |
| `vca_decay_s` | VCA Decay | 0.005 … 80.0 | continuous | 0.384 (knob 0.456) | Amp env decay (s) | [envelopes.md](envelopes.md) |
| `vca_sustain` | VCA Sustain | 0.000 … 1.00 | continuous | 0.620 (knob 0.620) | Amp env sustain 0..1 (linear gain) | [envelopes.md](envelopes.md) |
| `vca_release_s` | VCA Release | 0.004 … 82.0 | continuous | 0.037 (knob 0.368) | Amp env release (s) | [envelopes.md](envelopes.md) |
| `lfo_rate_type` | LFO Rate Type | Hz … Sync Dotted | 4 steps | Hz (knob 0.000) | LFO rate mode: Hz or tempo sync (sync not measured) | [modulation.md](modulation.md) |
| `lfo_rate_unsynced_hz` | LFO Rate Unsynced | 0.015 … 30.0 | continuous | 4.68 (knob 0.736) | LFO rate, display Hz exact | [modulation.md](modulation.md) |
| `lfo_rate_synced` | LFO Rate Synced | 8 … 1/32 | 9 steps | 1 (knob 0.375) | LFO synced rate (optional) | [extras.md](extras.md) |
| `lfo_ramp` | LFO Ramp | Off … On | 2 steps | Off (knob 0.000) | LFO ramp waveform on/off | [modulation.md](modulation.md) |
| `lfo_triangle` | LFO Triangle | Off … On | 2 steps | On (knob 1.000) | LFO triangle on/off | [modulation.md](modulation.md) |
| `lfo_square` | LFO Square | Off … On | 2 steps | Off (knob 0.000) | LFO square on/off | [modulation.md](modulation.md) |
| `lfo_modwheel_modulation_source` | LFO ModWheel Modulation Source | 0.000 … 1.00 | continuous | 0.000 (knob 0.000) | Wheel-mod source mix: 0 = LFO, 1 = noise | [modulation.md](modulation.md) |
| `lfo_lfo_waveform` | LFO LFO Waveform | Sine … SmoothSampleAndHold | 7 steps | Triangle (knob 0.167) | Selector with 7 names; had NO audible effect on the LFO in any test (the three toggles decide the shape) | [modulation.md](modulation.md) |
| `arp_on_off` | Arp On/Off | Off … On | 2 steps | Off (knob 0.000) | Arpeggiator (optional) | [extras.md](extras.md) |
| `arp_rate_unsynced_hz` | Arp Rate Unsynced | 0.050 … 31.5 | continuous | 5.79 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `arp_rate_synced` | Arp Rate Synced | 1 … 1/64 | 7 steps | 1/8 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `arp_repeat` | Arp Repeat | 1 … 4 | 4 steps | 1 (knob 0.000) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `arp_octave_range` | Arp Octave Range | 1 … 4 | 4 steps | 1 (knob 0.000) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `arp_gate` | Arp Gate | 5.00 … 100 | continuous | 100 (knob 1.000) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `rate_type` | Rate Type | Hz … Sync Dotted | 4 steps | Hz (knob 0.000) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `pattern` | Pattern | Up … Random | 5 steps | Up (knob 0.000) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `lfo_2_initial_phase` | LFO 2 Initial Phase | 0.000 … 360 | continuous | 0.000 (knob 0.000) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `lfo_2_rate_unsynced_hz` | LFO 2 Rate Unsynced | 0.010 … 80.0 | continuous | 0.237 (knob 0.071) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `lfo_2_rate_synced` | LFO 2 Rate Synced | 8 … 1/32 | 9 steps | 1/4 (knob 0.625) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `lfo_2_amp` | LFO 2 Amp | 0.000 … 100 | continuous | 100 (knob 1.000) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `function_rate_unsynced_hz` | Function Rate Unsynced | 0.010 … 80.0 | continuous | 0.237 (knob 0.071) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `function_rate_synced` | Function Rate Synced | 8 … 1/32 | 9 steps | 1/4 (knob 0.625) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `function_amplitude` | Function Amplitude | -100 … 100 | continuous | 100 (knob 1.000) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `function_tool` | Function Tool | Free … Ramp Down | 4 steps | Free (knob 0.000) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `lfo2_dest_1_amount` | Lfo2 Dest 1 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `lfo2_dest_2_amount` | Lfo2 Dest 2 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `function_dest_1_amount` | Function Dest 1 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `function_dest_2_amount` | Function Dest 2 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `velocity_dest_1_amount` | Velocity Dest 1 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `velocity_dest_2_amount` | Velocity Dest 2 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `velocity_dest_3_amount` | Velocity Dest 3 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `aftertouch_dest_1_amount` | Aftertouch Dest 1 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `aftertouch_dest_2_amount` | Aftertouch Dest 2 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `aftertouch_dest_3_amount` | Aftertouch Dest 3 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `modwheel_dest_1_amount` | ModWheel Dest 1 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `modwheel_dest_2_amount` | ModWheel Dest 2 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `modwheel_dest_3_amount` | ModWheel Dest 3 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `keyboard_tracking_dest_1_amount` | Keyboard Tracking Dest 1 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `keyboard_tracking_dest_2_amount` | Keyboard Tracking Dest 2 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `keyboard_tracking_dest_3_amount` | Keyboard Tracking Dest 3 Amount | -1.000 … 1.00 | continuous | 0.000 (knob 0.500) | (extended mod section / arp: optional) | [extras.md](extras.md) |
| `freq_1` | Freq 1 | Off … On | 2 steps | Off (knob 0.000) | Poly-Mod destination: Osc A frequency | [modulation.md](modulation.md) |
| `pulse_width_1` | Pulse Width 1 | Off … On | 2 steps | Off (knob 0.000) | Poly-Mod destination: Osc A pulse width | [modulation.md](modulation.md) |
| `filter_cutoff` | Filter (Cutoff) | Off … On | 2 steps | Off (knob 0.000) | Poly-Mod destination: filter cutoff | [modulation.md](modulation.md) |
| `master_tune_hz` | Master Tune | 400 … 480 | continuous | 440 (knob 0.500) | A4 reference 400..480 Hz, linear | [oscillators.md](oscillators.md) |
| `unison` | Unison | Off … On | 2 steps | Off (knob 0.000) | Unison on/off | [voices.md](voices.md) |
| `detune` | Detune | 0.500 … 10.0 | continuous | 5.25 (knob 0.500) | Unison detune 0.5..10 | [voices.md](voices.md) |
| `master_volume_db` | Master Volume | -60.0 … 0.000 | continuous | -13.2 (knob 0.452) | Master volume, display dB exact | [signal_flow.md](signal_flow.md) |
| `legato` | Legato | Off … On | 2 steps | Off (knob 0.000) | Legato (glide only on overlapping notes) | [voices.md](voices.md) |
| `glide_s` | Glide | 0.000 … 2.00 | continuous | 0.000 (knob 0.000) | Glide, display = seconds per octave | [voices.md](voices.md) |
| `pitch_bend_range_semitones` | Pitch Bend Range | 1 … 12 | 12 steps | 2 (knob 0.091) | Bend range 1..12 semitones, stepped | [voices.md](voices.md) |
| `modulations_section_on_off` | Modulations Section On/Off | Off … On | 2 steps | On (knob 1.000) | UI section toggle; no audible effect found | [extras.md](extras.md) |
| `keyboard_section_on_off` | Keyboard Section On/Off | Off … On | 2 steps | On (knob 1.000) | UI section toggle; no audible effect found | [extras.md](extras.md) |
| `mod_wheel` | Mod Wheel | 0.000 … 1.00 | continuous | 0.000 (knob 0.000) | Mod wheel position (same as MIDI CC1) | [modulation.md](modulation.md) |
| `chord_mode_on_off` | Chord Mode ON/OFF | Off … On | 2 steps | Off (knob 0.000) | Chord memory (optional) | [extras.md](extras.md) |
| `oscillators_pitch_dispersion` | Oscillators Pitch Dispersion | 0.000 … 1.00 | continuous | 0.044 (knob 0.124) | Vintage: per-voice pitch offset scale | [voices.md](voices.md) |
| `oscillators_pulse_width_dispersion` | Oscillators Pulse Width Dispersion | 0.000 … 1.00 | continuous | 0.070 (knob 0.068) | Vintage: per-voice PW offset scale | [voices.md](voices.md) |
| `filter_cutoff_dispersion` | Filter Cutoff Dispersion | 0.000 … 1.00 | continuous | 0.012 (knob 0.048) | Vintage: per-voice cutoff offset scale | [voices.md](voices.md) |
| `filter_resonance_dispersion` | Filter Resonance Dispersion | 0.000 … 1.00 | continuous | 0.115 (knob 0.116) | Vintage: per-voice resonance offset scale | [voices.md](voices.md) |
| `envelope_times_dispersion` | Envelope Times Dispersion | 0.000 … 1.00 | continuous | 0.060 (knob 0.060) | Vintage: per-voice env time scale | [voices.md](voices.md) |
| `modulations_dispersion` | Modulations Dispersion | 0.000 … 1.00 | continuous | 0.115 (knob 0.116) | Vintage: per-voice mod depth scale | [voices.md](voices.md) |
| `level_dispersion` | Level Dispersion | 0.000 … 1.00 | continuous | 0.110 (knob 0.108) | Vintage: per-voice level scale | [voices.md](voices.md) |
| `brightness` | Brightness | 0.000 … 1.00 | continuous | 0.000 (knob 0.000) | Macro; changing it via the host changed nothing audible | [extras.md](extras.md) |
| `timbre` | Timbre | 0.000 … 1.00 | continuous | 0.000 (knob 0.000) | Macro; no audible effect via host | [extras.md](extras.md) |
| `time` | Time | 0.000 … 1.00 | continuous | 0.525 (knob 0.524) | Macro; no audible effect via host | [extras.md](extras.md) |
| `movement` | Movement | 0.000 … 1.00 | continuous | 0.000 (knob 0.000) | Macro; no audible effect via host | [extras.md](extras.md) |
| `pitch_bend` | Pitch Bend | -1.00 … 1.00 | continuous | -1.00 (knob 0.000) | Pitch bend position −1..+1 (same as MIDI pitch wheel) | [voices.md](voices.md) |
| `aftertouch` | AfterTouch | 0.000 … 1.00 | continuous | 0.000 (knob 0.000) | Aftertouch (no default destination) | [voices.md](voices.md) |
| `hold` | Hold | Off … On | 2 steps | Off (knob 0.000) | Sustain/hold | [voices.md](voices.md) |

## Display mappings for the main continuous controls (knob 0, 0.05, …, 1)

These come from the host's parameter display text. The spec sections show that the displayed values are physically accurate wherever we checked (cutoff Hz = self-oscillation Hz; LFO Hz; envelope seconds; glide seconds per octave; dB; semitones).

| id | 0.00 | 0.05 | 0.10 | 0.15 | 0.20 | 0.25 | 0.30 | 0.35 | 0.40 | 0.45 | 0.50 | 0.55 | 0.60 | 0.65 | 0.70 | 0.75 | 0.80 | 0.85 | 0.90 | 0.95 | 1.00 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `filter_frequency_hz` | 6.90 | 9.70 | 13.6 | 19.2 | 26.9 | 37.9 | 53.2 | 74.8 | 105 | 148 | 207 | 291 | 409 | 575 | 808 | 1135 | 1595 | 2241 | 3148 | 4423 | 6214 |
| `vcf_attack_s` | 0.001 | 0.003 | 0.005 | 0.009 | 0.015 | 0.022 | 0.048 | 0.075 | 0.142 | 0.249 | 0.357 | 0.781 | 1.21 | 2.20 | 3.76 | 5.33 | 9.86 | 14.4 | 20.4 | 27.7 | 35.1 |
| `vcf_decay_s` | 0.005 | 0.008 | 0.010 | 0.022 | 0.044 | 0.065 | 0.114 | 0.163 | 0.249 | 0.372 | 0.495 | 0.964 | 1.43 | 2.32 | 3.64 | 4.95 | 13.9 | 22.9 | 37.9 | 58.9 | 80.0 |
| `vcf_release_s` | 0.004 | 0.004 | 0.005 | 0.006 | 0.008 | 0.011 | 0.018 | 0.030 | 0.052 | 0.093 | 0.170 | 0.313 | 0.579 | 1.07 | 1.99 | 3.70 | 6.87 | 12.8 | 23.7 | 44.1 | 82.0 |
| `lfo_rate_unsynced_hz` | 0.015 | 0.026 | 0.043 | 0.066 | 0.099 | 0.145 | 0.211 | 0.305 | 0.438 | 0.626 | 0.894 | 1.27 | 1.81 | 2.58 | 3.66 | 5.20 | 7.39 | 10.5 | 14.9 | 21.1 | 30.0 |
| `glide_s` | 0.000 | 0.004 | 0.009 | 0.015 | 0.023 | 0.034 | 0.047 | 0.065 | 0.087 | 0.115 | 0.152 | 0.199 | 0.259 | 0.336 | 0.436 | 0.563 | 0.727 | 0.938 | 1.21 | 1.55 | 2.00 |
| `master_volume_db` | -60.0 | -51.2 | -43.6 | -37.1 | -31.5 | -26.7 | -22.5 | -19.0 | -15.9 | -13.2 | -10.9 | -8.98 | -7.29 | -5.84 | -4.59 | -3.51 | -2.58 | -1.79 | -1.10 | -0.509 | 0.000 |
| `detune` | 0.500 | 0.975 | 1.45 | 1.93 | 2.40 | 2.88 | 3.35 | 3.83 | 4.30 | 4.78 | 5.25 | 5.72 | 6.20 | 6.67 | 7.15 | 7.62 | 8.10 | 8.57 | 9.05 | 9.52 | 10.0 |
| `oscillators_pitch_dispersion` | 0.000 | 0.016 | 0.035 | 0.055 | 0.077 | 0.102 | 0.129 | 0.159 | 0.192 | 0.228 | 0.269 | 0.314 | 0.363 | 0.418 | 0.478 | 0.545 | 0.619 | 0.700 | 0.790 | 0.890 | 1.00 |
| `filter_cutoff_dispersion` | 0.000 | 0.012 | 0.025 | 0.041 | 0.058 | 0.078 | 0.100 | 0.125 | 0.154 | 0.186 | 0.223 | 0.264 | 0.311 | 0.365 | 0.425 | 0.494 | 0.571 | 0.659 | 0.759 | 0.872 | 1.00 |
| `vco_1_pulse_width` | 2.00 | 6.90 | 11.8 | 16.7 | 21.6 | 26.5 | 31.4 | 36.3 | 41.2 | 46.1 | 51.0 | 55.9 | 60.8 | 65.7 | 70.6 | 75.5 | 80.4 | 85.3 | 90.2 | 95.1 | 100 |
| `pitch_bend_range_semitones` | 1 | 2 | 2 | 3 | 3 | 4 | 4 | 5 | 5 | 6 | 6 | 7 | 8 | 8 | 9 | 9 | 10 | 10 | 11 | 11 | 12 |

Amp-envelope attack/decay/release (`vca_*`) map exactly like the filter-envelope ones (`vcf_*`). Levels, resonance, env amounts, sustain and the remaining dispersion amounts are linear: display = 10·knob (or 1·knob).
