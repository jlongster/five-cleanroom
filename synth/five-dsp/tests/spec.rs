//! Checks against the spec's measured tables (spec/*.md). Each test names its source.

use five_dsp::{Event, P, Params, Synth};

const SR: f32 = 48000.0;

fn synth(f: impl FnOnce(&mut Params)) -> Synth {
    let mut p = Params::spec_init();
    f(&mut p);
    let mut s = Synth::new(SR);
    s.set_params_now(&p);
    s
}

fn render(s: &mut Synth, secs: f32) -> Vec<f32> {
    let mut v = vec![0.0; (secs * SR) as usize];
    s.render(&mut v);
    v
}

fn play(f: impl FnOnce(&mut Params), note: u8, secs: f32) -> Vec<f32> {
    let mut s = synth(f);
    s.event(Event::NoteOn { note, vel: 100 });
    render(&mut s, secs)
}

/// Frequency from interpolated rising zero crossings.
fn freq(x: &[f32]) -> f32 {
    let mut t = Vec::new();
    for i in 1..x.len() {
        if x[i - 1] < 0.0 && x[i] >= 0.0 {
            t.push(i as f32 - 1.0 + x[i - 1] / (x[i - 1] - x[i]));
        }
    }
    (t.len() - 1) as f32 * SR / (t[t.len() - 1] - t[0])
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt() as f32
}

fn db(x: f32) -> f32 {
    20.0 * x.log10()
}

fn close(got: f32, want: f32, tol: f32, what: &str) {
    assert!((got - want).abs() <= tol, "{what}: got {got}, spec {want} (±{tol})");
}

fn tail(x: &[f32], secs: f32) -> &[f32] {
    &x[x.len() - (secs * SR) as usize..]
}

// --- signal_flow.md: levels ---

#[test]
fn one_saw_voice_level_at_c2_c4_c6() {
    for (note, want) in [(36u8, 0.347f32), (60, 0.340), (84, 0.302)] {
        let x = play(|_| {}, note, 1.5);
        close(rms(tail(&x, 1.0)), want, want * 0.04, &format!("RMS at note {note}"));
    }
}

#[test]
fn master_volume_display_is_the_gain() {
    let full = rms(tail(&play(|_| {}, 60, 1.0), 0.5));
    for (k, want) in [(0.5f32, -10.9f32), (0.75, -3.51), (0.452, -13.1)] {
        let x = play(|p| p.set(P::Volume, k), 60, 1.0);
        close(db(rms(tail(&x, 0.5)) / full), want, 0.15, &format!("volume knob {k}"));
    }
}

// --- oscillators.md ---

#[test]
fn c4_sounds_with_the_measured_tracking_error() {
    // 262.108 Hz instead of 261.626 Hz.
    let x = play(
        |p| {
            p.set(P::OscASaw, 0.0);
            p.set(P::OscAPulse, 1.0);
        },
        60,
        2.0,
    );
    close(freq(tail(&x, 1.5)), 262.108, 0.05, "C4 Hz");
}

#[test]
fn frequency_knob_semitones_fine_and_master_tune() {
    let pulse = |p: &mut Params| {
        p.set(P::OscASaw, 0.0);
        p.set(P::OscAPulse, 1.0);
    };
    let base = freq(tail(&play(pulse, 48, 2.0), 1.5));
    let up = freq(tail(
        &play(
            |p| {
                pulse(p);
                p.set(P::OscAFreq, 36.0 / 60.0);
            },
            48,
            2.0,
        ),
        1.5,
    ));
    // +12 st; the tracking error at the higher pitch differs (+1.29 → +3.19 cents).
    close(1200.0 * (up / base).log2(), 1201.9, 0.3, "+12 st in cents");
    let tuned = freq(tail(
        &play(
            |p| {
                pulse(p);
                p.set(P::Tune, 1.0);
            },
            48,
            2.0,
        ),
        1.5,
    ));
    close(tuned / base, 480.0 / 440.0, 2e-4, "master tune 480 Hz");
    // Osc B fine: ±60.12 cents at the ends.
    let b = |fine: f32| {
        freq(tail(
            &play(
                |p| {
                    p.set(P::MixOscA, 0.0);
                    p.set(P::MixOscB, 1.0);
                    p.set(P::OscBPulse, 1.0);
                    p.set(P::OscBFine, fine);
                },
                48,
                2.0,
            ),
            1.5,
        ))
    };
    close(1200.0 * (b(1.0) / b(0.5)).log2(), 60.12, 0.2, "fine +");
}

#[test]
fn osc_b_keyboard_off_and_lo_freq() {
    let b = |f: &dyn Fn(&mut Params), note: u8, secs: f32| {
        let x = play(
            |p| {
                p.set(P::MixOscA, 0.0);
                p.set(P::MixOscB, 1.0);
                p.set(P::OscBPulse, 1.0);
                f(p);
            },
            note,
            secs,
        );
        freq(tail(&x, secs - 0.5))
    };
    close(b(&|p| p.set(P::OscBKbd, 0.0), 72, 2.0), 92.17, 0.1, "keyboard off");
    close(b(&|p| p.set(P::OscBLowFreq, 1.0), 72, 4.0), 16.34, 0.05, "Lo-Freq note 72");
}

#[test]
fn sync_output_period_is_osc_b() {
    let x = play(
        |p| {
            p.set(P::OscASaw, 0.0);
            p.set(P::OscAPulse, 1.0);
            p.set(P::OscASync, 1.0);
            p.set(P::OscAFreq, 31.0 / 60.0);
        },
        48,
        2.0,
    );
    // Note 48 = 130.81 Hz nominal, +1.29 cents.
    close(freq(tail(&x, 1.5)), 130.91, 0.1, "synced period");
}

#[test]
fn bare_waveform_amplitudes() {
    // h1 amplitudes: saw 0.388, pulse 50 % 0.484, triangle 0.377 (−8.23, −6.25, −8.46 dB).
    let h1 = |x: &[f32], f: f32| {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, v) in x.iter().enumerate() {
            let ph = 2.0 * std::f64::consts::PI * f as f64 * i as f64 / SR as f64;
            re += *v as f64 * ph.cos();
            im += *v as f64 * ph.sin();
        }
        (2.0 * (re * re + im * im).sqrt() / x.len() as f64) as f32
    };
    let f = 262.108;
    let n = (SR / f * 200.0).round() as usize;
    let saw = play(|_| {}, 60, 1.5);
    close(db(h1(&saw[saw.len() - n..], f)), -8.23, 0.15, "saw h1 dB");
    let pulse = play(
        |p| {
            p.set(P::OscASaw, 0.0);
            p.set(P::OscAPulse, 1.0);
            p.set(P::OscAPw, 0.48 / 0.98);
        },
        60,
        1.5,
    );
    close(db(h1(&pulse[pulse.len() - n..], f)), -6.25, 0.15, "pulse h1 dB");
}

// --- mixer.md ---

#[test]
fn osc_levels_are_linear_and_noise_follows_its_taper() {
    let full = rms(tail(&play(|_| {}, 48, 1.0), 0.5));
    let half = rms(tail(&play(|p| p.set(P::MixOscA, 0.5), 48, 1.0), 0.5));
    close(db(half / full), -6.02, 0.05, "Osc A level 5");
    let noise = |k: f32| {
        rms(tail(
            &play(
                |p| {
                    p.set(P::MixOscA, 0.0);
                    p.set(P::MixNoise, k);
                },
                60,
                2.0,
            ),
            1.5,
        ))
    };
    let n10 = noise(1.0);
    close(n10, 0.152, 0.008, "noise RMS at level 10");
    close(db(noise(0.5) / n10), -11.10, 0.3, "noise level 5");
}

// --- filter.md ---

fn self_osc(f: impl FnOnce(&mut Params), note: u8) -> (f32, f32) {
    let x = play(
        |p| {
            p.set(P::MixOscA, 0.0);
            p.set(P::FilterRes, 1.0);
            f(p);
        },
        note,
        2.0,
    );
    let t = tail(&x, 1.0);
    (freq(t), rms(t))
}

#[test]
fn cutoff_knob_is_the_self_oscillation_frequency() {
    for (k, hz) in [(0.3f32, 53.15f32), (0.5, 207.10), (0.7, 806.61), (0.9, 3141.3), (1.0, 6204.7)] {
        let (f, _) = self_osc(|p| p.set(P::FilterCutoff, k), 60);
        close(f, hz, hz * 0.01, &format!("self-osc Hz at knob {k}"));
    }
}

#[test]
fn self_oscillation_level_grows_with_resonance() {
    for (res, want) in [(0.7f32, 0.162f32), (0.8, 0.458), (1.0, 0.740)] {
        let (_, r) = self_osc(
            |p| {
                p.set(P::FilterCutoff, 0.7);
                p.set(P::FilterRes, res);
            },
            60,
        );
        close(r, want, want * 0.12, &format!("self-osc RMS at resonance {}", res * 10.0));
    }
    // Below the threshold (6.8): nothing.
    let x = play(
        |p| {
            p.set(P::MixOscA, 0.0);
            p.set(P::FilterRes, 0.68);
        },
        60,
        1.0,
    );
    assert!(rms(tail(&x, 0.5)) < 1e-4);
}

#[test]
fn key_follow_is_one_octave_per_octave_from_note_36() {
    for (note, hz) in [(36u8, 408.7f32), (60, 1635.5), (72, 3272.0)] {
        let (f, _) = self_osc(
            |p| {
                p.set(P::FilterCutoff, 0.6);
                p.set(P::FilterKbd, 1.0);
            },
            note,
        );
        close(f, hz, hz * 0.01, &format!("key follow at note {note}"));
    }
}

#[test]
fn env_amount_adds_1_1135_octaves_per_unit() {
    for (amt, hz) in [(0.1f32, 114.98f32), (0.3, 537.93), (0.5, 2515.5)] {
        let (f, _) = self_osc(
            |p| {
                p.set(P::FilterCutoff, 0.3);
                p.set(P::FilterEnvAmt, amt);
            },
            60,
        );
        close(f, hz, hz * 0.015, &format!("env amount {}", amt * 10.0));
    }
}

/// Average Hann-windowed power at `f` over 4096-sample segments.
fn band_power(x: &[f32], f: f32) -> f64 {
    let n = 4096;
    let mut total = 0.0;
    let mut count = 0;
    for seg in x.chunks_exact(n) {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, v) in seg.iter().enumerate() {
            let w = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / n as f64).cos();
            let ph = 2.0 * std::f64::consts::PI * f as f64 * i as f64 / SR as f64;
            re += *v as f64 * w * ph.cos();
            im += *v as f64 * w * ph.sin();
        }
        total += re * re + im * im;
        count += 1;
    }
    total / count as f64
}

#[test]
fn response_at_high_cutoffs_matches_the_measured_table() {
    // data/filter_response_res0.csv, dB relative to fully open, resonance 0.
    let noise = |knob: f32, open: bool| {
        let x = play(
            |p| {
                p.set(P::MixOscA, 0.0);
                p.set(P::MixNoise, 1.0);
                p.set(P::FilterCutoff, knob);
                if open {
                    p.set(P::FilterKbd, 1.0);
                    p.set(P::FilterCutoff, 1.0);
                }
            },
            if open { 127 } else { 60 },
            4.0,
        );
        x[(0.5 * SR) as usize..].to_vec()
    };
    let open = noise(1.0, true);
    let rows: [(f32, [(f32, f32); 5]); 2] = [
        (1.0, [(1000.0, -0.1), (3000.0, -2.4), (5000.0, -6.1), (8000.0, -12.8), (10000.0, -17.6)]),
        (0.9, [(1500.0, -3.2), (2000.0, -4.8), (3000.0, -9.7), (5000.0, -19.5), (8000.0, -32.2)]),
    ];
    for (knob, points) in rows {
        let x = noise(knob, false);
        for (f, want) in points {
            let got = 10.0 * (band_power(&x, f) / band_power(&open, f)).log10() as f32;
            close(got, want, 1.0, &format!("knob {knob} at {f} Hz"));
        }
    }
}

#[test]
fn resonance_display_maps_to_the_measured_feedback() {
    use five_dsp::curves::resonance_k;
    for (d, k) in [(1.0f32, 0.73f32), (3.0, 2.05), (5.0, 3.15), (6.5, 3.89)] {
        close(resonance_k(d), k, 0.01, &format!("k at {d}"));
    }
}

// --- envelopes.md ---

fn amp_env(f: impl FnOnce(&mut Params), gate: f32, secs: f32) -> Vec<f32> {
    // A triangle on Osc B at a high pitch as the carrier; envelope by 2-cycle peak tracking.
    let mut s = synth(|p| {
        p.set(P::MixOscA, 0.0);
        p.set(P::MixOscB, 1.0);
        p.set(P::OscBTri, 1.0);
        p.set(P::FilterKbd, 1.0);
        f(p);
    });
    s.event(Event::NoteOn { note: 96, vel: 100 });
    let mut x = render(&mut s, gate);
    s.event(Event::NoteOff { note: 96 });
    x.extend(render(&mut s, secs - gate));
    let w = (SR / 2093.0 * 2.0) as usize;
    (0..x.len()).map(|i| x[i.saturating_sub(w)..=i].iter().fold(0.0f32, |m, v| m.max(v.abs()))).collect()
}

fn first_at(e: &[f32], from: usize, pred: impl Fn(f32) -> bool) -> f32 {
    (from..e.len()).find(|&i| pred(e[i])).unwrap() as f32 / SR
}

#[test]
fn attack_reaches_the_peak_at_the_display_time() {
    for (k, ta) in [(0.5f32, 0.357f32), (0.6, 1.21)] {
        let e = amp_env(|p| p.set(P::AenvAttack, k), 3.0, 3.0);
        let peak = e[(2.5 * SR) as usize];
        let t99 = first_at(&e, 0, |v| v >= 0.99 * peak);
        let want = ta * 0.9862; // 99 % of the way, from the attack law
        close(t99, want, want * 0.03, &format!("attack knob {k}"));
    }
}

#[test]
fn release_times_to_minus_20_and_minus_60_db() {
    for (k, t20, t60) in [(0.5f32, 0.0832f32, 0.1775f32), (0.6, 0.2808, 0.6019)] {
        let e = amp_env(|p| p.set(P::AenvRelease, k), 0.5, 2.0);
        let gate = (0.5 * SR) as usize;
        let top = e[gate - 10];
        let a = first_at(&e, gate, |v| v <= top * 0.1) - 0.5;
        let b = first_at(&e, gate, |v| v <= top * 0.001) - 0.5;
        close(a, t20, t20 * 0.04 + 0.001, &format!("release {k} to −20 dB"));
        close(b, t60, t60 * 0.04 + 0.001, &format!("release {k} to −60 dB"));
    }
}

#[test]
fn sustain_is_linear_gain() {
    let full = rms(tail(&play(|_| {}, 60, 1.0), 0.5));
    let half = rms(tail(&play(|p| p.set(P::AenvSustain, 0.5), 60, 1.0), 0.5));
    close(half / full, 0.5, 0.005, "sustain 0.5");
}

// --- modulation.md ---

#[test]
fn poly_mod_filter_env_to_osc_a_pitch() {
    let pulse = |p: &mut Params| {
        p.set(P::OscASaw, 0.0);
        p.set(P::OscAPulse, 1.0);
    };
    let base = freq(tail(&play(pulse, 48, 2.0), 1.0));
    let modded = freq(tail(
        &play(
            |p| {
                pulse(p);
                p.set(P::PmodFenv, 0.1);
                p.set(P::PmodFreqA, 1.0);
            },
            48,
            2.0,
        ),
        1.0,
    ));
    // +3.663 st (and the tracking error moves with the pitch, ≈ +0.6 cents more).
    close(12.0 * (modded / base).log2(), 3.669, 0.03, "poly-mod env amount 1");
}

#[test]
fn lfo_rate_display_table() {
    use five_dsp::curves::lfo_hz;
    for (k, hz) in [(0.0f32, 0.015f32), (0.5, 0.894), (0.8, 7.39), (1.0, 30.0)] {
        close(lfo_hz(k), hz, hz * 0.005, &format!("LFO knob {k}"));
    }
}

// --- voices.md ---

#[test]
fn free_voices_rotate_and_a_key_returns_to_its_free_voice() {
    let mut s = synth(|p| p.set(P::AenvRelease, 0.6));
    let mut seq = Vec::new();
    for n in [60u8, 62, 64, 66, 67, 69, 71, 72] {
        s.event(Event::NoteOn { note: n, vel: 100 });
        render(&mut s, 0.01);
        seq.push(s.voice_notes().iter().position(|v| *v == Some(n)).unwrap());
        s.event(Event::NoteOff { note: n });
        render(&mut s, 0.01);
    }
    assert_eq!(seq, [0, 1, 2, 3, 4, 0, 1, 2]);
    // 72 was on voice 2; again: back to voice 2 without advancing.
    s.event(Event::NoteOn { note: 72, vel: 100 });
    render(&mut s, 0.01);
    assert_eq!(s.voice_notes()[2], Some(72));
    s.event(Event::NoteOn { note: 40, vel: 100 });
    render(&mut s, 0.01);
    assert_eq!(s.voice_notes()[3], Some(40));
}

#[test]
fn stealing_takes_a_releasing_voice_before_the_oldest_held() {
    let mut s = synth(|p| p.set(P::AenvRelease, 0.8));
    for n in [60u8, 62, 64, 66, 67] {
        s.event(Event::NoteOn { note: n, vel: 100 });
        render(&mut s, 0.01);
    }
    s.event(Event::NoteOff { note: 64 });
    render(&mut s, 0.01);
    s.event(Event::NoteOn { note: 70, vel: 100 });
    render(&mut s, 0.01);
    let v = s.voice_notes();
    assert!(v.contains(&Some(60)) && v.contains(&Some(70)) && !v.contains(&Some(64)), "{v:?}");
    s.event(Event::NoteOn { note: 72, vel: 100 });
    render(&mut s, 0.01);
    assert!(!s.voice_notes().contains(&Some(60)), "the oldest held note is stolen");
}

#[test]
fn unison_is_last_note_priority_with_return() {
    let mut s = synth(|p| p.set(P::Unison, 1.0));
    render(&mut s, 0.01);
    let note = |s: &Synth| s.voice_notes()[0];
    s.event(Event::NoteOn { note: 60, vel: 100 });
    s.event(Event::NoteOn { note: 64, vel: 100 });
    render(&mut s, 0.01);
    assert_eq!(note(&s), Some(64));
    assert_eq!(s.active_voices(), 5);
    s.event(Event::NoteOn { note: 55, vel: 100 });
    s.event(Event::NoteOff { note: 55 });
    render(&mut s, 0.01);
    assert_eq!(note(&s), Some(64));
    s.event(Event::NoteOff { note: 64 });
    render(&mut s, 0.01);
    assert_eq!(note(&s), Some(60));
}

#[test]
fn glide_is_constant_rate_seconds_per_octave() {
    // Display 0.727 s (knob 0.8): 12 st takes 0.727 s, halfway at half the time.
    let mut s = synth(|p| p.set(P::Glide, 0.8));
    s.event(Event::NoteOn { note: 48, vel: 100 });
    render(&mut s, 0.1);
    s.event(Event::NoteOff { note: 48 });
    s.event(Event::NoteOn { note: 60, vel: 100 });
    let v = s.voice_notes().iter().position(|n| *n == Some(60)).unwrap();
    render(&mut s, 0.3635);
    close(s.voice_pitches()[v], 54.0, 0.05, "halfway");
    render(&mut s, 0.37);
    close(s.voice_pitches()[v], 60.0, 1e-3, "arrived");
}

#[test]
fn legato_glides_only_between_overlapping_notes() {
    let mut s = synth(|p| {
        p.set(P::Glide, 0.8);
        p.set(P::Legato, 1.0);
    });
    s.event(Event::NoteOn { note: 48, vel: 100 });
    render(&mut s, 0.1);
    s.event(Event::NoteOff { note: 48 });
    s.event(Event::NoteOn { note: 60, vel: 100 });
    render(&mut s, 0.01);
    let v = s.voice_notes().iter().position(|n| *n == Some(60)).unwrap();
    close(s.voice_pitches()[v], 60.0, 1e-3, "separated: jumps");
    s.event(Event::NoteOn { note: 72, vel: 100 });
    render(&mut s, 0.1);
    let v = s.voice_notes().iter().position(|n| *n == Some(72)).unwrap();
    assert!(s.voice_pitches()[v] < 63.0, "overlapping: glides");
}

#[test]
fn bend_shifts_by_the_range() {
    let pulse = |p: &mut Params| {
        p.set(P::OscASaw, 0.0);
        p.set(P::OscAPulse, 1.0);
    };
    let base = freq(tail(&play(pulse, 60, 1.5), 1.0));
    let mut s = synth(pulse);
    s.event(Event::PitchBend(1.0));
    s.event(Event::NoteOn { note: 60, vel: 100 });
    let x = render(&mut s, 1.5);
    // Range 2 st by default; the tracking error at the bent pitch is a little higher.
    close(12.0 * (freq(tail(&x, 1.0)) / base).log2(), 2.007, 0.02, "bend +2");
}
#[test]
#[ignore]
fn debug_self_osc() {
    for k in [0.1f32, 0.2, 0.3, 0.4, 0.5, 0.7, 0.9, 1.0] {
        let (f, r) = self_osc(|p| p.set(P::FilterCutoff, k), 60);
        println!("knob {k}: {f} Hz (nominal {}) rms {r}", five_dsp::curves::cutoff_hz(k));
    }
}

// --- Q6: high cutoffs with resonance (data/filter_high_cutoff_resonance.csv) ---

const HIGH_GRID: &str = include_str!("../../../spec/data/filter_high_cutoff_resonance.csv");

#[test]
fn high_cutoff_response_with_resonance_matches_the_grid() {
    let noise = |knob: f32, res: f32, open: bool| {
        let x = play(
            |p| {
                p.set(P::MixOscA, 0.0);
                p.set(P::MixNoise, 1.0);
                p.set(P::FilterCutoff, if open { 1.0 } else { knob });
                p.set(P::FilterRes, if open { 0.0 } else { res });
                if open {
                    p.set(P::FilterKbd, 1.0);
                }
            },
            if open { 127 } else { 60 },
            6.0,
        );
        x[(0.5 * SR) as usize..].to_vec()
    };
    let open = noise(1.0, 0.0, true);
    let mut lines = HIGH_GRID.lines();
    let head: Vec<&str> = lines.next().unwrap().split(',').collect();
    let freqs: Vec<(usize, f32)> = head
        .iter()
        .enumerate()
        .filter_map(|(i, h)| h.strip_suffix("Hz").and_then(|f| f.parse().ok()).map(|f| (i, f)))
        .filter(|(_, f)| *f >= 1000.0)
        .collect();
    let col = |name: &str| head.iter().position(|h| *h == name).unwrap();
    let (ck, rk, ph, pd) = (col("cutoff_knob"), col("res_knob"), col("peak_hz"), col("peak_db"));
    // Before the delayed-feedback model, one ladder (and then the two-part model) left
    // 1.4 … 3.8 dB here at knob 1.0 with resonance; the measurement's own noise is ±0.5 dB.
    let best = [1.1f32; 18];
    let mut band = Vec::new();
    for (line, fit) in lines.zip(best) {
        let r: Vec<&str> = line.split(',').collect();
        let (knob, res): (f32, f32) = (r[ck].parse().unwrap(), r[rk].parse().unwrap());
        let x = noise(knob, res, false);
        let mut err = 0.0;
        for &(i, f) in &freqs {
            let want: f32 = r[i].parse().unwrap();
            let got = 10.0 * (band_power(&x, f) / band_power(&open, f)).log10() as f32;
            err += (got - want).powi(2);
            if std::env::var_os("FIVE_GRID").is_some() {
                eprintln!("  {f}: got {got:.2} want {want}");
            }
        }
        let rms_points = (err / freqs.len() as f32).sqrt();
        let mut n = freqs.len() as f32;
        if res > 0.0 {
            // The resonant peak too.
            let (f, want): (f32, f32) = (r[ph].parse().unwrap(), r[pd].parse().unwrap());
            let got = 10.0 * (band_power(&x, f) / band_power(&open, f)).log10() as f32;
            err += (got - want).powi(2);
            n += 1.0;
        }
        let rms = (err / n).sqrt();
        eprintln!("knob {knob} res {res}: rms {rms:.2} dB with the peak, {rms_points:.2} without");
        assert!(rms <= fit, "knob {knob} res {res}: rms error {rms} dB");
        if knob == 1.0 && res >= 0.3 {
            band.push(rms);
        }
    }
    // The band a single ladder couldn't match (knob 1.0, resonance 3 … 6.8): was 1.6 … 3.8 dB.
    assert!(band.iter().all(|&r| r < 1.0), "knob 1.0 band: {band:?}");
    let mean = band.iter().sum::<f32>() / band.len() as f32;
    assert!(mean < 0.9, "knob 1.0 band mean {mean}");
}

// --- Q8: Osc B as a Poly-Mod source ---

/// 1st and 99th percentile of Osc A's per-cycle pitch, semitones re its unmodulated pitch.
fn pm_pitch_range(b: impl Fn(&mut Params), amount: f32) -> (f32, f32) {
    let setup = |p: &mut Params| {
        p.set(P::OscASaw, 0.0);
        p.set(P::OscAPulse, 1.0);
        p.set(P::OscBLowFreq, 1.0);
        p.set(P::OscBKbd, 0.0);
        p.set(P::PmodFreqA, 1.0);
        b(p);
    };
    let base = freq(tail(&play(|p| setup(p), 72, 1.5), 1.0));
    let x = play(
        |p| {
            setup(p);
            p.set(P::PmodOscB, amount);
        },
        72,
        3.0,
    );
    let x = tail(&x, 2.4);
    let mut t = Vec::new();
    for i in 1..x.len() {
        if x[i - 1] < 0.0 && x[i] >= 0.0 {
            t.push(i as f32 - 1.0 + x[i - 1] / (x[i - 1] - x[i]));
        }
    }
    let mut st: Vec<f32> = t.windows(2).map(|w| 12.0 * (SR / (w[1] - w[0]) / base).log2()).collect();
    st.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (st[st.len() / 100], st[st.len() * 99 / 100])
}

#[test]
fn osc_b_poly_mod_scale_and_polarity_per_waveform() {
    // modulation.md, amount 5: triangle −3.53 … +3.54, saw +0.14 … +9.47, pulse 0 … +6.03.
    for (name, set, lo, hi) in [
        ("triangle", P::OscBTri, -3.53f32, 3.54f32),
        ("saw", P::OscBSaw, 0.14, 9.47),
        ("pulse", P::OscBPulse, 0.0, 6.03),
    ] {
        let (a, b) = pm_pitch_range(|p| p.set(set, 1.0), 0.5);
        close(a, lo, 0.35, &format!("{name} low"));
        close(b, hi, 0.35, &format!("{name} high"));
    }
}

// --- Q7: unison return to a held note ---

#[test]
fn unison_return_retriggers_and_glides_unless_legato() {
    for legato in [false, true] {
        let mut s = synth(|p| {
            p.set(P::Unison, 1.0);
            p.set(P::Glide, 0.8);
            p.set(P::Legato, if legato { 1.0 } else { 0.0 });
            p.set(P::AenvAttack, 0.6);
            p.set(P::AenvDecay, 0.3);
            p.set(P::AenvSustain, 0.3);
        });
        s.event(Event::NoteOn { note: 48, vel: 100 });
        render(&mut s, 0.1);
        s.event(Event::NoteOn { note: 60, vel: 100 });
        render(&mut s, 3.0);
        close(s.amp_levels()[2], 0.3, 0.01, "settled at sustain");
        s.event(Event::NoteOff { note: 60 });
        render(&mut s, 0.6);
        assert!(s.amp_levels()[2] > 0.5, "the return retriggers (level {})", s.amp_levels()[2]);
        let p = s.voice_pitches()[2];
        if legato {
            close(p, 48.0, 1e-3, "Legato on: the return jumps");
        } else {
            assert!(p > 48.5, "Legato off: the return glides ({p})");
        }
    }
}

// --- Q9: full-resolution high-cutoff responses (data/filter_hicut_fullres.csv) ---

const FULLRES: &str = include_str!("../../../spec/data/filter_hicut_fullres.csv");

#[test]
fn high_cutoff_full_resolution_cases() {
    let render_noise = |set: &dyn Fn(&mut Params), note: u8| {
        let x = play(
            |p| {
                p.set(P::MixOscA, 0.0);
                p.set(P::MixNoise, 1.0);
                set(p);
            },
            note,
            3.0,
        );
        x[(0.5 * SR) as usize..].to_vec()
    };
    let open = render_noise(
        &|p| {
            p.set(P::FilterCutoff, 1.0);
            p.set(P::FilterKbd, 1.0);
        },
        127,
    );
    let mut lines = FULLRES.lines();
    let names: Vec<&str> = lines.next().unwrap().split(',').skip(1).collect();
    let rows: Vec<Vec<f32>> = lines.map(|l| l.split(',').map(|v| v.parse().unwrap_or(f32::NAN)).collect()).collect();
    let mut worst = 0.0f32;
    for (ci, name) in names.iter().enumerate() {
        // Which setting: knobK_resR, kf_resR (0.796 + key follow at note 60), knob0.8_kf_resR
        // (0.8 + key follow), env_resR (0.796 + 2 octaves of envelope); _ref rows repeat knob 1.0.
        let res: f32 = name.split("_res").nth(1).unwrap().trim_end_matches("_ref").parse().unwrap();
        let (knob, kf, env) = if let Some(k) =
            name.strip_prefix("knob").and_then(|n| n.split('_').next()).filter(|_| !name.contains("_kf"))
        {
            (k.parse::<f32>().unwrap(), false, false)
        } else if name.starts_with("knob0.8_kf") {
            (0.8, true, false)
        } else if name.starts_with("kf") {
            (0.796, true, false)
        } else {
            (0.796, false, true)
        };
        let x = render_noise(
            &|p| {
                p.set(P::FilterCutoff, knob);
                p.set(P::FilterRes, res / 10.0);
                p.set(P::FilterKbd, if kf { 1.0 } else { 0.0 });
                if env {
                    p.set(P::FilterEnvAmt, 2.0 / five_dsp::curves::ENV_OCT_PER_UNIT / 10.0);
                }
            },
            if kf { 60 } else { 36 },
        );
        // 24 points per octave from 500 Hz to 15 kHz, skipping the measurement floor.
        let (mut err, mut n) = (0.0f32, 0);
        let mut next = 500.0f32;
        for r in &rows {
            let (f, want) = (r[0], r[ci + 1]);
            if f < next || f > 15000.0 || !(want > -60.0) {
                continue;
            }
            next = f * 2f32.powf(1.0 / 24.0);
            let got = 10.0 * (band_power(&x, f) / band_power(&open, f)).log10() as f32;
            err += (got - want).powi(2);
            n += 1;
        }
        let rms = (err / n as f32).sqrt();
        eprintln!("{name}: rms {rms:.2} dB over {n} points");
        worst = worst.max(rms);
        assert!(rms < 1.0, "{name}: rms error {rms} dB");
    }
    eprintln!("worst {worst:.2} dB");
}

// --- Self-oscillation at high cutoffs (filter.md "High cutoffs") ---

/// Cutoff knob that, with key follow at note 60 (two octaves up), gives `nominal` Hz.
fn knob_for(nominal: f32) -> f32 {
    ((nominal / 4.0) / 6.9).ln() / 900f32.ln()
}

fn high_self_osc(nominal: f32) -> (f32, f32) {
    let x = play(
        |p| {
            p.set(P::MixOscA, 0.0);
            p.set(P::FilterRes, 1.0);
            p.set(P::FilterKbd, 1.0);
            p.set(P::FilterCutoff, knob_for(nominal));
        },
        60,
        2.0,
    );
    let t = tail(&x, 1.0);
    let r = rms(t);
    (if r > 0.01 { freq(t) } else { 0.0 }, r)
}

#[test]
#[ignore]
fn debug_high_self_osc() {
    for nominal in [6210.0f32, 8000.0, 9250.0, 10000.0, 11800.0, 13100.0, 15000.0, 18000.0, 25000.0] {
        let (f, r) = high_self_osc(nominal);
        println!("nominal {nominal}: {f:.0} Hz, rms {r:.3}");
    }
}
#[test]
fn self_oscillation_fades_above_9_khz() {
    // filter.md "High cutoffs": nominal 9.25 kHz oscillates normally (0.74 RMS), 13.1 kHz only at
    // 9.0 kHz and 0.51 RMS, 11.8 kHz (via the envelope) 0.54 RMS, 18 kHz and up silent.
    let (f, r) = high_self_osc(9250.0);
    close(f, 9250.0, 9250.0 * 0.015, "9.25 kHz frequency");
    close(r, 0.74, 0.74 * 0.08, "9.25 kHz level");
    let (_, r) = high_self_osc(11800.0);
    close(r, 0.54, 0.54 * 0.1, "11.8 kHz level");
    let (f, r) = high_self_osc(13100.0);
    close(f, 9000.0, 9000.0 * 0.02, "13.1 kHz oscillates at 9 kHz");
    close(r, 0.51, 0.51 * 0.1, "13.1 kHz level");
    for nominal in [18000.0f32, 25000.0] {
        let (_, r) = high_self_osc(nominal);
        assert!(r < 0.01, "silent at {nominal} Hz: rms {r}");
    }
    // Through the envelope, as the spec measured: 11.8 kHz oscillates, 25 kHz is silent.
    let env = |nominal: f32| {
        let base = 6210.0f32;
        let x = play(
            |p| {
                p.set(P::MixOscA, 0.0);
                p.set(P::FilterRes, 1.0);
                p.set(P::FilterCutoff, 1.0);
                p.set(P::FilterEnvAmt, (nominal / base).log2() / five_dsp::curves::ENV_OCT_PER_UNIT / 10.0);
            },
            60,
            2.0,
        );
        rms(tail(&x, 1.0))
    };
    close(env(11800.0), 0.54, 0.54 * 0.1, "11.8 kHz via the envelope");
    assert!(env(25000.0) < 0.01, "25 kHz via the envelope is silent");
}
