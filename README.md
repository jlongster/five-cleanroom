# Five: clean-room synth

Goal: a polyphonic analog-style synth, written in Rust with a native Rune UI, whose sound and controls match a reference plugin. The reference is Arturia Prophet-5 V 1.3.5 (VST3/AU on James's Mac), measured only as a black box.

## Clean-room rules

There are two teams. Each one keeps to its own folders.

**Analysis team** (`analysis/`, writes `spec/`)
- Loads the reference plugin on the Mac, sends it MIDI and parameter changes, and records the audio it produces.
- Writes a functional spec in `spec/`: what each control does, its ranges and curves, timings, frequency responses and tables of measured numbers. Public documentation about the original 1978 hardware may be cited.
- Never disassembles, decompiles, debugs, hex-dumps or string-scans the plugin binary or its resources, and never copies preset files, samples, images or UI artwork into `spec/`.
- Never writes synth implementation code.

**Implementation team** (`synth/`)
- Reads only `spec/` and this README, plus public DSP literature.
- Never reads `analysis/` and never touches the reference plugin, its files or the Mac's plug-in folders.
- Builds the synth in Rust: DSP crate + Rune desktop app.

**Shared**
- All communication between teams goes through `spec/`, with questions asked in `spec/QUESTIONS.md` and answered there.
- Product name is "Five", not Prophet, Sequential or Arturia, and its UI must look like our own design, not a copy of the reference's.
