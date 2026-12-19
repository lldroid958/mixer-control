# Backlog

Items wanted but not yet designed. Open design questions live in `docs/decisions.md`.

## Scenes

- Save and recall scenes (the scene model already exists in `crates/scene`).
- Crossfade between scenes.
  - Not designed yet. Parameter writes to the FPGA are shadow-register + atomic apply (AGENTS.md rule 3), so a crossfade cannot be a stream of glitching writes. How a crossfade is realised is open: ramps on the FPGA side, stepped atomic applies, or host-side only.
  - Open: which parameters can crossfade (levels and sends, versus effect parameters, effect on/off and chain changes, source changes), and the interaction with the latency/resource checker when the two scenes have different chains.

## Offline editing

- Build and edit each channel's effect bank (chain) and its parameters offline on a PC, without a connected controller or FPGA.
  - Needs the scene model and constraint checker to run standalone, with the same parameter definitions as the surface.
  - Needs a scene interchange format (`schema/`) and a way to load a scene onto the controller.
  - Open: whether the offline editor is the web UI running locally or a separate tool, and what the `sim` crate provides.
