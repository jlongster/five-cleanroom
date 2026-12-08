//! Five's sound engine: a polyphonic analog-style synthesizer voice architecture.
//!
//! Real-time safe: after [`Synth::new`] nothing allocates, locks or blocks. Feed it
//! [`Event`]s and call [`Synth::render`] from the audio thread.

pub mod curves;
pub mod env;
pub mod filter;
pub mod lfo;
pub mod osc;
pub mod oversample;
pub mod params;
#[cfg(feature = "patch")]
pub mod patch;
pub mod synth;
pub mod tables;
pub mod voice;

pub use params::{COUNT, Kind, P, PARAMS, ParamInfo, Params, Section};
#[cfg(feature = "patch")]
pub use patch::Patch;
pub use synth::{BLOCK, Event, MAX_VOICES, Synth};
