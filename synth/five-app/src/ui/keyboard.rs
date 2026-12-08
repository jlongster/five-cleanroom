//! The on-screen keyboard and the pitch and mod wheels.

use super::widgets::pal;
use crate::App;
use rune::{Cursor, Drag, El, Phase, Tx, col, el, oklch, row, text};

pub const LOW: u8 = 36;
pub const HIGH: u8 = 96;
const WHITE_W: f32 = 33.0;
const WHITE_H: f32 = 118.0;
const BLACK_W: f32 = 19.0;
const BLACK_H: f32 = 74.0;

fn is_black(n: u8) -> bool {
    matches!(n % 12, 1 | 3 | 6 | 8 | 10)
}

fn white_index(n: u8) -> usize {
    (LOW..n).filter(|&m| !is_black(m)).count()
}

fn whites() -> usize {
    white_index(HIGH) + 1
}

fn black_x(n: u8) -> f32 {
    white_index(n + 1) as f32 * WHITE_W - BLACK_W / 2.0
}

/// The key under a point in the keyboard's own coordinates.
pub fn note_at(x: f32, y: f32) -> Option<u8> {
    if x < 0.0 || y < 0.0 || y > WHITE_H {
        return None;
    }
    if y <= BLACK_H {
        for n in LOW..=HIGH {
            if is_black(n) {
                let bx = black_x(n);
                if x >= bx && x < bx + BLACK_W {
                    return Some(n);
                }
            }
        }
    }
    let i = (x / WHITE_W) as usize;
    (LOW..=HIGH).filter(|&n| !is_black(n)).nth(i)
}

pub fn keyboard(s: &App) -> El {
    let w = whites() as f32 * WHITE_W;
    let lit = oklch(0.78, 0.12, 48.0);
    let mut keys = el()
        .key("keyboard")
        .role("group")
        .label("Keyboard")
        .size(w, WHITE_H)
        .cursor(Cursor::Pointer)
        .on_drag(|s: &mut App, d: &mut Drag, tx: &mut Tx| {
            let at = note_at(d.x, d.y);
            match d.phase {
                Phase::Down => {
                    if let Some(n) = at {
                        s.pointer_note = Some(n);
                        s.press(n, 100);
                    }
                }
                Phase::Move => {
                    if at != s.pointer_note {
                        if let Some(old) = s.pointer_note.take() {
                            s.release(old);
                        }
                        if let Some(n) = at {
                            s.pointer_note = Some(n);
                            s.press(n, 100);
                        }
                    }
                    tx.instant();
                }
                Phase::Up => {
                    if let Some(old) = s.pointer_note.take() {
                        s.release(old);
                    }
                }
            }
        });
    for n in (LOW..=HIGH).filter(|&n| !is_black(n)) {
        let on = s.lit[n as usize] > 0;
        let mut k = el()
            .key(format!("key/{n}"))
            .size(WHITE_W - 1.0, WHITE_H)
            .absolute(white_index(n) as f32 * WHITE_W, 0.0)
            .radius(4.0)
            .gradient(
                if on { lit } else { oklch(0.95, 0.008, 85.0) },
                if on {
                    oklch(0.7, 0.13, 48.0)
                } else {
                    oklch(0.86, 0.01, 85.0)
                },
            );
        if n % 12 == 0 {
            k = k.child(
                text(format!("C{}", n as i32 / 12 - 1))
                    .font(rune::TextStyle::new(9.0, 600.0))
                    .color(oklch(0.45, 0.01, 252.0))
                    .absolute(4.0, WHITE_H - 16.0),
            );
        }
        keys = keys.child(k);
    }
    for n in (LOW..=HIGH).filter(|&n| is_black(n)) {
        let on = s.lit[n as usize] > 0;
        keys = keys.child(
            el().key(format!("key/{n}"))
                .size(BLACK_W, BLACK_H)
                .absolute(black_x(n), 0.0)
                .radius(3.0)
                .gradient(
                    if on { lit } else { oklch(0.3, 0.01, 252.0) },
                    if on {
                        oklch(0.62, 0.13, 48.0)
                    } else {
                        oklch(0.17, 0.01, 252.0)
                    },
                )
                .shadow(2.0, 4.0, pal::shadow()),
        );
    }
    keys
}

fn wheel(
    key: &'static str,
    label: &'static str,
    v: f32,
    bipolar: bool,
    set: fn(&mut App, f32),
    spring: bool,
) -> El {
    let (w, h) = (26.0, WHITE_H - 20.0);
    let t = if bipolar { (v + 1.0) / 2.0 } else { v };
    let y = (1.0 - t) * (h - 14.0);
    let acc = oklch(0.76, 0.13, 150.0);
    let strip = el()
        .key(key)
        .role("slider")
        .label(label)
        .size(w, h)
        .radius(7.0)
        .gradient(pal::cap(), oklch(0.2, 0.012, 252.0))
        .border(1.0, pal::panel_edge())
        .cursor(Cursor::Pointer)
        .on_drag(move |s: &mut App, d: &mut Drag, tx: &mut Tx| {
            let range = if bipolar { 2.0 } else { 1.0 };
            let lo = if bipolar { -1.0 } else { 0.0 };
            match d.phase {
                Phase::Down => d.data = if bipolar { s.bend } else { s.wheel },
                Phase::Move => {
                    set(s, (d.data - d.dy / (h - 14.0) * range).clamp(lo, 1.0));
                    tx.instant();
                }
                Phase::Up => {
                    if spring {
                        set(s, 0.0);
                    }
                }
            }
        })
        .child(
            el().size(w - 6.0, 12.0)
                .absolute(3.0, y + 1.0)
                .radius(4.0)
                .fill(if t.abs() > 0.0 { acc } else { pal::muted() }),
        );
    col()
        .gap(4.0)
        .items_center()
        .child(strip)
        .child(text(label).font(super::widgets::LABEL).color(pal::muted()))
}

pub fn wheels(s: &App) -> El {
    row()
        .gap(8.0)
        .child(wheel(
            "wheel/bend",
            "Bend",
            s.bend,
            true,
            App::set_bend,
            true,
        ))
        .child(wheel(
            "wheel/mod",
            "Mod",
            s.wheel,
            false,
            App::set_wheel,
            false,
        ))
}
