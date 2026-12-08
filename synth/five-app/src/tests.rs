use super::*;
use rune::{Env, Runtime};

fn rt() -> Runtime<App> {
    let env = Env {
        system_dark: true,
        scale: 2.0,
    };
    let mut rt = Runtime::new(App::new(), ui::view, (1350.0, 740.0), env);
    rt.frame(0.0);
    rt
}

fn step(rt: &mut Runtime<App>) {
    for _ in 0..3 {
        rt.frame(1.0 / 60.0);
    }
}

#[test]
fn dragging_a_knob_up_turns_it_up() {
    let mut rt = rt();
    let (x, y) = rt.find("filter.resonance").unwrap();
    rt.pointer_down(x, y);
    for i in 1..=10 {
        rt.pointer_move(x, y - 9.0 * i as f32);
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(x, y - 90.0);
    step(&mut rt);
    let v = rt.state.patch.params.get(P::FilterRes);
    assert!((v - 0.5).abs() < 0.02, "resonance {v}");
    assert!(rt.state.dirty);
}

#[test]
fn switches_toggle() {
    let mut rt = rt();
    assert!(!rt.state.patch.params.on(P::OscASync));
    let (x, y) = rt.find("osc_a.sync").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    step(&mut rt);
    assert!(rt.state.patch.params.on(P::OscASync));
}

#[test]
fn the_on_screen_keyboard_plays_and_glides_between_keys() {
    let mut rt = rt();
    let (x, y) = rt.find("key/60").unwrap();
    let y = y + 40.0; // below the black keys
    rt.pointer_down(x, y);
    step(&mut rt);
    assert_eq!(rt.state.lit[60], 1);
    rt.pointer_move(x + 33.0, y);
    step(&mut rt);
    assert_eq!(rt.state.lit[60], 0);
    assert_eq!(rt.state.lit[62], 1);
    rt.pointer_up(x + 33.0, y);
    step(&mut rt);
    assert!(rt.state.lit.iter().all(|&n| n == 0));
}

#[test]
fn presets_step_and_wrap() {
    let mut s = App::new();
    s.step_preset(-1);
    assert_eq!(s.preset, s.presets.len() - 1);
    s.step_preset(1);
    assert_eq!(s.patch.name, "Init");
}

#[test]
fn computer_keys_map_like_a_piano() {
    assert_eq!(key_semitone('a'), Some(0));
    assert_eq!(key_semitone('w'), Some(1));
    assert_eq!(key_semitone('k'), Some(12));
    assert_eq!(key_semitone('q'), None);
}
