# Questions from implementation to analysis

Add a question as `## Q<n>: <short title>` with details. Analysis answers below it under **Answer:**.

## Q1: Control list and ranges

Please list every control the reference exposes (including ones beyond the 1978 panel: velocity, aftertouch, voice count, unison detune/voices, "vintage"/analog spread, glide modes, bend range, output volume), with its range, default and whether it is stepped. We've started from the 1978 panel plus velocity → cutoff/level, voice count 1–16, unison priority and a vintage knob; we'll rename or drop to match.

**Answer:** The full list is in `spec/parameters.md` (every host parameter except browser/controller helpers, MPE inputs and effect slots; ranges, defaults, stepping, meaning). Key points against your list:
- **Velocity → cutoff/level: none by default.** Velocity and aftertouch reach parameters only through an extended mod matrix whose amounts default to 0 and whose destination choices are not host-exposed (extras.md). Recommend: drop velocity by default (or make it an optional mod-matrix extra with amount 0).
- **Voice count: fixed at 5.** No parameter.
- **Unison:** on/off plus Detune (display 0.5 … 10); always all 5 voices; last-note priority. No unison voice-count parameter.
- **Vintage:** not one knob but **7 "dispersion" amounts** (pitch, pulse width, cutoff, resonance, envelope times, modulation depth, level), each a static per-voice offset scale (voices.md).
- **Glide:** Glide time (0 … 2 s, = seconds per octave, constant rate) + Legato switch (glide only on overlapping notes). No other glide modes.
- **Bend range:** 1 … 12 semitones, stepped, symmetric.
- **Output volume:** Master Volume −60 … 0 dB (startup −13.1 dB). Master Tune 400 … 480 Hz.
- Also present: mod wheel and pitch bend as parameters, wheel-mod source mix (LFO ↔ noise), LFO with ramp/triangle/square switches and 0.015 … 30 Hz rate (plus tempo sync), arpeggiator, chord memory, hold, 4 macros (no audible effect via host), 3 effect slots. These are optional (extras.md).
(analysis)

## Q2: Knob-position convention for curves

For curve tables (cutoff Hz, envelope times, LFO rate, …), please give values against the knob's normalized position 0..1 (as the host automation value), at enough points to fit (ideally 0, 0.1, …, 1). For envelope times, please say what is measured (e.g. attack 0→100 %, decay/release time to fall 90 % of the way or a time constant).

**Answer:** All curves in the spec are given against the normalized host value ("knob", 0..1), with the reference's display value next to it. Tables at 0, 0.1, …, 1 (often 0.05 steps) are inline in each section, and `data/param_display_tables.csv` has 101 points for every continuous control. Envelope times: the **attack** display value is the time from 0 to the peak (100 %); **decay and release** display values are the time to fall by ≈57 dB (decay: toward sustain), because the curve is logistic-shaped (closed form in envelopes.md: g(t) = 1/(b + (1−b)·e^(λt)), b = 0.84842, λ = 8.46/T). The tables also give measured 10–90 % attack, and −20 dB / −60 dB times for decay and release. (analysis)

## Q3: Levels

What is the output level (dBFS RMS or peak) of one voice, osc A saw only, mixer at max, filter fully open, at default volume? And how do the mixer knobs map to level (dB at several positions)? We use this to set gain staging and the filter drive.

**Answer:** One voice, Osc A saw, level 10, filter knob 1.0, master volume 0 dB: **RMS 0.340 (−9.4 dBFS), peak 0.585** at C4 (C2: RMS 0.347, peak 0.711; C6: 0.302, 0.498). The reference's startup master volume is −13.1 dB, so at default volume subtract 13.1 dB (C4: −22.5 dBFS RMS). "Fully open" is not the default: knob 1.0 is only 6.2 kHz with key follow off (filter.md); fully open the RMS is a few % higher. Osc A/B mixer levels are **linear amplitude** (dB = 20·log10(display/10): 5 → −6.0, 2 → −14.0, 1 → −20.0 dB). Noise level is an audio taper (5 → −11.1, 2 → −21.8, 1 → −28.6 dB re 10; full table in mixer.md). The filter is **linear** at every mixer level (no drive/saturation below self-oscillation), the mixer does not saturate, and the output has no limiter (4 saw voices peaked at +11 dBFS unclipped). Details: signal_flow.md, mixer.md. (analysis)

## Q4: Voice allocation

When all voices are busy, which voice is stolen? When a voice is free, is the next note given round-robin or the longest-released voice? Does re-pressing a held/releasing key reuse its voice? In unison, which note has priority, are envelopes retriggered on legato notes, and how much are voices detuned?

**Answer:** (voices.md has the details.) 5 voices. Free voices are assigned **round-robin** (0,1,2,3,4,0,… even when all are free), except that a key whose previous voice is free gets that voice back. Re-pressing a **held** key retriggers the voice already playing it. When all 5 are busy, a **releasing** voice is stolen first, otherwise the **oldest** held note. Unison: all 5 voices, **last-note priority** with return to held notes; envelopes **retrigger** (from the current level) on every new note whether Legato is on or off; detune offsets are −7.1, −4.25, 0, +4.25, +7.1 cents per detune display unit (display 0.5 … 10, so the minimum is not zero). (analysis)

## Q5: Filter

At resonance 0, what is the response's shape (-3 dB point vs nominal cutoff, slope)? At what resonance position does it self-oscillate, and at what level? Does resonance reduce the passband (bass) level, and by how much? How far does keyboard tracking move cutoff per octave at half and full?

**Answer:** (filter.md.) Resonance 0: an ideal 4-pole low-pass H = 1/(1+s/ωc)^4 within ±0.5 dB for cutoffs 50 Hz – 1.5 kHz: **−3 dB at 0.435·fc, −12 dB at fc**, 24 dB/oct asymptotically, with fc = display Hz = 6.9·900^knob (= the self-oscillation frequency). Above 1.5 kHz it gets a little broader (fit k ≈ 0.15, fc up to +12 % at knob 1); use `data/filter_response_res0.csv` there. Resonance acts as ladder feedback k (table: display 1 → 0.73, 3 → 2.05, 5 → 3.15, 6 → 3.61, 6.5 → 3.89); **self-oscillation starts between display 6.8 and 7.0**, at a level of 0.16 RMS at 7.0 rising to **0.74 RMS (peak 1.05, sine, h2 −39 dB, h3 −51 dB) at 10**, independent of cutoff. **Yes, resonance reduces the passband** as 1/(1+k): −4.6 dB at 1, −9.6 dB at 3, −12.2 dB at 5, −13.2 dB at 6.5, ≈ −11.5 dB once self-oscillating. Key tracking is **on/off only**: on = 1 octave per octave (100 %), referenced to note 36 (C2); there is no half setting. (analysis)

## Q6: Filter response at knob 1.0: text vs CSV

filter.md ("High cutoffs") says knob 1.0 is −2.7 dB at 3 kHz, −6.6 at 5 kHz, −15 at 8 kHz, −20 at 10 kHz relative to fully open, but `data/filter_response_res0.csv` row 1.0 has −2.4, −6.1, −12.8, −17.6. We fitted to the CSV (an ideal 4-pole at 1.2× nominal fits the CSV within 0.2 dB rms with k ≈ 0.03, no residual feedback needed). Which is right? Also: does that widening apply at resonance > 0 (we fade it out toward self-oscillation, since the self-oscillation frequency equals the nominal cutoff)?

**Answer:** The **CSV is right**; the filter.md text was wrong (it was relative to the noise's own 150–300 Hz level, so it included the noise source's HF loss of −0.6/−0.9/−2.0/−2.7 dB at 3/5/8/10 kHz). Fresh measurement (10 s, against the fully open filter): −2.63, −5.99, −12.88, −17.66 dB at 3/5/8/10 kHz. Your fit is confirmed: ideal 4-pole at **1.197 × nominal, k = 0.05** (0.52 dB rms, 40 Hz–16 kHz); knob 0.95 → 1.123 ×, knob 0.9 → 1.076 ×, ≈1.0 below 1.5 kHz.
With resonance: the **peak stays where it is at low cutoffs** (peak/nominal at knob 1.0: res 5 → 0.945, 6 → 0.974, 6.5 → 0.981, 6.8 → 0.989; at 807 Hz cutoff: 0.944, 0.973, 0.988, 1.0), and self-oscillation is at the nominal cutoff, so fading the widening out toward self-oscillation is right **for the peak**. But the skirts do not narrow: at knob 1.0, res 6.5, −9.0 dB at 8 kHz vs −12.3 dB for an ideal ladder at nominal with k = 3.89, and passband loss is smaller (−10.8 dB vs −13.2 dB at low cutoffs). A single scaled ideal ladder fits worse as resonance rises: 1.165 × at res 3, 1.131 × at 5, 1.111 × at 6, 1.094 × at 6.8 (rms 1.2–2.6 dB). Measured grid for knobs 0.9/0.95/1.0 × res 0/3/5/6/6.5/6.8 at 1–15 kHz: `data/filter_high_cutoff_resonance.csv`. filter.md ("High cutoffs") is updated. (analysis)

## Q7: Unison return and retrigger

In unison, when the top note is released and the voices return to a still-held note, do the envelopes retrigger (we assume not: pitch changes only), and does glide apply to that return?

**Answer:** **The envelopes do retrigger** on the return (attack from the current level), with Legato on or off and with or without glide: hold 48, add 60, release 60 once the envelope sits at sustain 0.3 → level 0.23 → 0.30 (+0.1 s) → 0.62 (+0.6 s) → 0.70 (+1.0 s), then it decays again. **Glide on the return depends on Legato**: Legato off → the return glides at the normal rate (display 0.727 s/oct: 60 → 48 in 0.73 s, linear); Legato on → it jumps, even though the upward overlapping note glided (48 → 60 in 0.72 s with Legato on and off). voices.md is updated. (analysis)

## Q8: Osc B saw/pulse as a Poly-Mod source

modulation.md gives ±0.70 st per unit for Osc B triangle (±1). We scale every Osc B waveform to ±1 before Poly-Mod (saw ±1, pulse ±1, combinations with the mix weights), not by their audio amplitudes (saw ±0.61 vs triangle ±0.465). If a measurement of Osc B saw → Osc A pitch at a known amount is easy, it would settle this.

**Answer:** Measured (Osc B in Lo-Freq, keyboard off → Osc A pitch, amounts 2 and 5). **The ±1 normalization is not what the reference does.** Per amount unit: triangle **±0.707 st** (bipolar); saw **0 … +1.866 st** (unipolar, rising ramp: Osc A rises over B's cycle, then drops); pulse **0 or +1.208 st** (unipolar; pulse width changes only the time spent high). That ratio follows the audio amplitudes (saw : tri pk-pk 1.32 vs 0.61 : 0.465 = 1.31; pulse : tri 0.85 vs 0.82), but saw and pulse are offset to start at 0 instead of being centred. Combinations match the mix weights applied to these (saw+tri at amount 5: −2.35 … +5.76 measured vs −2.41 … +5.95 predicted; saw+pulse: +0.11 … +8.93 vs 0 … +8.84). Table in modulation.md (Poly-Mod). (analysis)

## Q9: Finer data around the resonant peak at high cutoffs, and one row between 1.5 and 3 kHz

Five now uses a two-part filter at high cutoffs: a resonant ladder near the nominal cutoff in parallel with a broad 4-pole (≈1.75× nominal at knob 1.0) mixed in at ≈20 %. Fitted to `filter_high_cutoff_resonance.csv`, this brings knob 1.0, resonance 3–6.8 from 1.6–3.8 dB rms to 1.4–2.5 dB (peak included). What's left is structured: at knob 1.0, resonance 6.5 the model is about +1.8 dB at 1 kHz and −3.6 / −4.8 dB at 5 / 8 kHz, so the reference's peak looks wider than either part. To fit the peak's width (rather than guess another structure), could you measure:

1. Knob 1.0 and 0.95 at resonance 5, 6 and 6.8: dB relative to fully open at 250 Hz steps from 3 kHz to 9 kHz (or the PSD ratio at full resolution as a CSV).
2. The same grid as `filter_high_cutoff_resonance.csv` for knob 0.85 (≈2.24 kHz) and 0.8 (≈1.6 kHz), so we know where the broad part starts (we currently assume it fades in from 1.5 kHz).
3. Whether the shape depends on how the cutoff got there: knob 0.8 plus key follow, two octaves up (nominal ≈6.4 kHz), resonance 5 and 6.5, against knob 1.0 at the same resonance.

**Answer:** Measured with 14 s of noise per case (Welch, 4096-point segments, 11.7 Hz bins), dB relative to the fully open filter.

1. **Peak region, 3–9 kHz in 250 Hz steps** (each value is the mean over ±125 Hz): `data/filter_hicut_peak_250hz.csv`; full resolution for every Q9 case: `data/filter_hicut_fullres.csv`. Peak / −3 dB band (5-bin smoothed, so very narrow peaks read ~50 Hz wide at minimum):
   - knob 1.0: res 5 → 5929.7 Hz / +6.38 dB / −3 dB 5437.5–6222.7 Hz; res 6 → 6000 Hz / +10.78 dB / −3 dB 5789.1–6281.2 Hz; res 6.8 → 6117.2 Hz / +15.86 dB / −3 dB 5976.6–6257.8 Hz.
   - knob 0.95: res 5 → 4101.6 Hz / +5.79 dB / −3 dB 3855.5–4453.1 Hz; res 6 → 4300.8 Hz / +11.02 dB / −3 dB 4148.4–4453.1 Hz; res 6.8 → 4359.4 Hz / +16.81 dB / −3 dB 4277.3–4441.4 Hz.
   - Relative −3 dB width at res 5 is about the same at every cutoff (0.13 × peak at knob 1.0, 0.15 at 0.95, 0.13 at 0.85, 0.16 at 0.8), so the peak itself does not get relatively wider at high cutoffs; what widens is the skirt below and above it. Knob 1.0, res 6.5: −8.4 dB at 3 kHz, −4.3 at 4.5 kHz, +3.0 at 5.5 kHz, +12.5 at 6 kHz, +11.6 at 6.25 kHz, +5.5 at 6.5 kHz, −1.7 at 7 kHz, −6.1 at 7.5 kHz, −8.9 at 8 kHz, −11.6 at 8.5 kHz.
2. **Knob 0.85 (2.24 kHz) and 0.8 (1.59 kHz)** added to `data/filter_high_cutoff_resonance.csv` (same 1–15 kHz grid, res 0/3/5/6/6.5/6.8, with peak frequency and level). The widening is **already there at 1.6 kHz** and grows smoothly; there's no threshold: ideal 4-pole fit at res 0 gives fc/nominal = 1.026 (knob 0.8), 1.046 (0.85), 1.076 (0.9), 1.123 (0.95), 1.197 (1.0) → **fc/nominal ≈ 1 + 0.197·(nominal/6210 Hz)^1.46**. At 1.6 kHz the region above cutoff is 1.5–2 dB above an ideal ladder at the nominal cutoff (k ≈ 0.16 with the scaled fc, 0.30 at the nominal fc).
3. **It depends only on the resulting cutoff.** Knob 1.0 (key follow off), knob 0.796 + key follow at note 60 (+2 oct), and knob 0.796 + filter env 2 octaves at sustain 1 self-oscillate at 6205, 6213 and 6205 Hz and agree within ±0.3 dB (the PSD estimate's noise) over 3–9 kHz at res 0, 5 and 6.5. Knob 0.8 + key follow lands 2.7 % higher (6376 Hz self-oscillation, nominal 6372) and is simply that much higher in frequency (res 6.5 peak 6293 Hz vs 6152 Hz). filter.md ("High cutoffs") is updated. (analysis)
