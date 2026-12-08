# Signal flow, output stage and levels

## Per-voice chain

```
            ┌──────────── Poly-Mod (filter env, Osc B) ────────────┐
            │                                                      ▼
 Osc B ──┬──► (sync) ──► Osc A ──► Mixer A ─┐                  cutoff, Osc A pitch, Osc A PW
         └──────────────────────► Mixer B ──┼──► 4-pole LPF ──► VCA ──► HPF 5.3 Hz ──► HPF 7.5 Hz ──► Σ voices ──► master volume ──► L = R
 Noise (one shared source) ─────► Mixer N ──┘      ▲                ▲
                                                   │                │
                                       filter env × amount     amp env (gain = env value)
                                       + key track + LFO
```

- 5 voices. Every voice has its own Osc A, Osc B, filter, two envelopes and VCA. The LFO and the noise generator are shared (see modulation.md and mixer.md).
- The two high-pass stages come **after the VCA**: when a note starts at a non-zero point of a waveform, the output shows a step that decays over tens of ms (visible in `plots/osc_phase_at_noteon.png`, where the first saw reset drops to −0.97 instead of −0.57).
- The output is mono: L and R are identical sample for sample in every test, including chords and unison. No stereo spread exists in the synth part (effects can add it, see extras.md).

## DC-blocking high-pass (after the VCA)

Two cascaded first-order high-pass filters. A fit to the step response (Osc B pulse in Lo-Freq mode at its slowest, so the input is a series of steps) gives **f1 = 5.3 Hz, f2 = 7.5 Hz** (rms fit error 0.005 of a 0.76 step; a single first-order stage fits 7× worse). The two stages make the small undershoot after each step in `plots/osc_lofreq_square.png`.

They also explain the low-frequency loss on saw harmonics (filter open, dB relative to ideal 1/n):

| frequency | 8.2 Hz | 16.4 Hz | 24.5 Hz | 32.7 Hz | 41 Hz | ≥ 65 Hz |
|---|---|---|---|---|---|---|
| measured | −4.25 | −1.29 | −0.59 | −0.33 | −0.20 | ≤ −0.1 |
| two first-order HPFs (5.3 + 7.5 Hz) | −4.2 | −1.3 | −0.6 | −0.33 | −0.21 | ≤ −0.1 |

It is also why low notes look "curved": at C2 the saw is bowed and the pulse tops tilt (`plots/osc_waveforms.png`).

## Fixed path response (high end)

With the VCF pushed fully open (key follow on, very high note, so cutoff sits far above 20 kHz), the oscillator path still rolls off gently at the top. Measured on saw harmonics, Osc B fixed at 92 Hz (dB relative to 1/n, normalized at 150–300 Hz):

| Hz | 1k | 3k | 5k | 8k | 10k | 12k | 15k | 18k | 20k | 22k |
|---|---|---|---|---|---|---|---|---|---|---|
| saw harmonics | 0.0 | −0.08 | −0.24 | −0.64 | −1.02 | −1.49 | −2.38 | −3.52 | −4.44 | −6.09 |

A single first-order low-pass at 17 kHz gives −0.35/−1.2/−2.5/−3.9 dB at 5/10/15/20 kHz, within 0.6 dB of this up to 20 kHz (it falls faster than that above 20 kHz). It cannot be told whether this loss sits in the oscillators (band-limiting) or after the VCF; one 1-pole LPF at ≈17 kHz after the VCF is a good stand-in. The noise source has extra high-frequency loss on top of this (see mixer.md). Plot: `plots/path_open_response.png`.

## Master volume

`master_volume_db`: the output gain in dB is exactly the display value (−60 … 0 dB; measured within ±0.03 dB at 21 points). The knob→dB curve is not linear (table in parameters.md; knob 0.5 = −10.9 dB, 0.75 = −3.51 dB). The reference's startup value is −13.1 dB (knob 0.452).

There is **no limiter or clipper** on the output: 4 saw voices peaked at 3.6 (+11 dBFS) with no compression, and summing is linear (see mixer.md).

## Levels (answers Q3)

One voice, Osc A saw only, level 10, filter at the default "max" (knob 1 = 6214 Hz, key follow off), resonance 0, master volume 0 dB, sustain 1:

| note | RMS | RMS dBFS | peak |
|---|---|---|---|
| 36 (C2) | 0.347 | −9.2 | 0.711 |
| 60 (C4) | 0.340 | −9.4 | 0.585 |
| 84 (C6) | 0.302 | −10.4 | 0.498 |

At the reference's default master volume (−13.1 dB) subtract 13.1 dB (C4: −22.5 dBFS RMS). The peak at C2 is higher only because the DC-blocker bows the waveform.

Amplitudes of the bare waveforms (level 10, master 0 dB) from their fundamentals: saw ±0.61, 50 % pulse ±0.38, triangle ±0.465 (see oscillators.md). One self-oscillating filter voice: 0.74 RMS (sine, peak 1.05).

Unison stacks 5 voices with no gain compensation (5 coherent noise voices = +13.7 dB; 5 detuned saws ≈ +4.4 dB RMS, varying with phase).