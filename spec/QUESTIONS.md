# Questions from implementation to analysis

Add a question as `## Q<n>: <short title>` with details. Analysis answers below it under **Answer:**.

## Q1: Control list and ranges

Please list every control the reference exposes (including ones beyond the 1978 panel: velocity, aftertouch, voice count, unison detune/voices, "vintage"/analog spread, glide modes, bend range, output volume), with its range, default and whether it is stepped. We've started from the 1978 panel plus velocity → cutoff/level, voice count 1–16, unison priority and a vintage knob; we'll rename or drop to match.

## Q2: Knob-position convention for curves

For curve tables (cutoff Hz, envelope times, LFO rate, …), please give values against the knob's normalized position 0..1 (as the host automation value), at enough points to fit (ideally 0, 0.1, …, 1). For envelope times, please say what is measured (e.g. attack 0→100 %, decay/release time to fall 90 % of the way or a time constant).

## Q3: Levels

What is the output level (dBFS RMS or peak) of one voice, osc A saw only, mixer at max, filter fully open, at default volume? And how do the mixer knobs map to level (dB at several positions)? We use this to set gain staging and the filter drive.

## Q4: Voice allocation

When all voices are busy, which voice is stolen? When a voice is free, is the next note given round-robin or the longest-released voice? Does re-pressing a held/releasing key reuse its voice? In unison, which note has priority, are envelopes retriggered on legato notes, and how much are voices detuned?

## Q5: Filter

At resonance 0, what is the response's shape (-3 dB point vs nominal cutoff, slope)? At what resonance position does it self-oscillate, and at what level? Does resonance reduce the passband (bass) level, and by how much? How far does keyboard tracking move cutoff per octave at half and full?