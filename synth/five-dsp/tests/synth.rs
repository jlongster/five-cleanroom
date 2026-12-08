//! Whole-instrument tests: pitch, polyphony, allocation, release, and no allocation in render.

use five_dsp::{Event, P, Params, Synth};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

struct Counting;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static COUNTING: AtomicBool = AtomicBool::new(false);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if COUNTING.load(Ordering::Relaxed) {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static A: Counting = Counting;

const SR: f32 = 48000.0;

fn synth_with(f: impl FnOnce(&mut Params)) -> Synth {
    let mut p = Params::default();
    p.set(P::Vintage, 0.0);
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

fn freq(x: &[f32]) -> f32 {
    let up: Vec<usize> = x
        .windows(2)
        .enumerate()
        .filter(|(_, w)| w[0] < 0.0 && w[1] >= 0.0)
        .map(|(i, _)| i)
        .collect();
    (up.len() - 1) as f32 * SR / (up[up.len() - 1] - up[0]) as f32
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

#[test]
fn a_note_sounds_at_its_pitch() {
    let mut s = synth_with(|p| {
        p.set(P::OscASaw, 0.0);
        p.set(P::OscAPulse, 1.0);
    });
    s.event(Event::NoteOn { note: 69, vel: 100 });
    let x = render(&mut s, 1.0);
    let f = freq(&x[4800..]);
    assert!((f - 440.0).abs() < 1.0, "{f} Hz");
    let r = rms(&x[4800..]);
    assert!(r > 0.05 && r < 0.5, "rms {r}");
}

#[test]
fn osc_a_frequency_knob_transposes_in_semitones() {
    let mut s = synth_with(|p| {
        p.set(P::OscASaw, 0.0);
        p.set(P::OscAPulse, 1.0);
        p.set(P::OscAFreq, 12.0 / 48.0);
    });
    s.event(Event::NoteOn { note: 57, vel: 100 });
    let x = render(&mut s, 1.0);
    assert!((freq(&x[4800..]) - 440.0).abs() < 1.0);
}

#[test]
fn release_falls_silent_and_frees_the_voice() {
    let mut s = synth_with(|p| p.set(P::AenvRelease, 0.1));
    s.event(Event::NoteOn { note: 60, vel: 100 });
    render(&mut s, 0.2);
    s.event(Event::NoteOff { note: 60 });
    let x = render(&mut s, 3.0);
    assert!(rms(&x[x.len() - 4800..]) < 1e-4);
    assert_eq!(s.active_voices(), 0);
}

#[test]
fn polyphony_is_limited_to_the_voice_count() {
    let mut s = synth_with(|p| p.set(P::VoiceCount, 4.0)); // index 4 = 5 voices
    for n in 0..8 {
        s.event(Event::NoteOn {
            note: 60 + n,
            vel: 100,
        });
    }
    render(&mut s, 0.05);
    assert_eq!(s.active_voices(), 5);
}

#[test]
fn unison_stacks_every_voice_on_one_note() {
    let mut s = synth_with(|p| {
        p.set(P::Unison, 1.0);
        p.set(P::VoiceCount, 4.0);
    });
    render(&mut s, 0.01);
    s.event(Event::NoteOn { note: 60, vel: 100 });
    render(&mut s, 0.05);
    assert_eq!(s.active_voices(), 5);
}

#[test]
fn rendering_never_allocates() {
    let mut s = synth_with(|p| {
        p.set(P::OscASync, 1.0);
        p.set(P::PmodOscB, 0.5);
        p.set(P::PmodFreqA, 1.0);
        p.set(P::MixNoise, 0.5);
    });
    let mut buf = vec![0.0f32; 512];
    let mut st = vec![0.0f32; 1024];
    COUNTING.store(true, Ordering::Relaxed);
    for i in 0..200u32 {
        if i % 10 == 0 {
            s.event(Event::NoteOn {
                note: 40 + (i % 30) as u8,
                vel: 90,
            });
            s.event(Event::Param {
                p: P::FilterCutoff,
                value: (i % 7) as f32 / 7.0,
            });
        }
        if i % 10 == 5 {
            s.event(Event::NoteOff {
                note: 40 + ((i - 5) % 30) as u8,
            });
        }
        s.render(&mut buf);
        s.render_interleaved(&mut st, 2);
    }
    COUNTING.store(false, Ordering::Relaxed);
    assert_eq!(ALLOCS.load(Ordering::Relaxed), 0);
}

#[test]
fn output_stays_finite_and_bounded_under_heavy_modulation() {
    let mut s = synth_with(|p| {
        p.set(P::FilterRes, 1.0);
        p.set(P::MixOscB, 1.0);
        p.set(P::MixNoise, 1.0);
        p.set(P::PmodOscB, 1.0);
        p.set(P::PmodFenv, 1.0);
        p.set(P::PmodFreqA, 1.0);
        p.set(P::PmodFilter, 1.0);
        p.set(P::FilterEnvAmt, 1.0);
        p.set(P::WmodAmount, 1.0);
        p.set(P::WmodFilter, 1.0);
        p.set(P::Volume, 1.0);
    });
    for n in [36, 48, 60, 72, 96] {
        s.event(Event::NoteOn { note: n, vel: 127 });
    }
    let x = render(&mut s, 2.0);
    assert!(x.iter().all(|v| v.is_finite() && v.abs() < 4.0));
}
