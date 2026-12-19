# ECO request (draft): control and labeling metadata for the control surface

From: `mixer-control`
To: `diy-aes67-mixer` (preamp, FPGA DSP contracts).
Status: DRAFT. Not filed. The spec repos are ECO-gated and were not edited.
Pinned against: see `spec.lock`.

## Problem

The control surface (8 channel strips, 32 encoders each with a small display, touch screen, fader displays) must show names, units and ranges for every parameter and value.
The frozen DSP contracts and `params/analog_frontend.yaml` define quantized internals and test ranges, not user-facing control metadata.
`mixer-control` cannot invent this metadata (AGENTS.md rules 1 and 2), so it is requested here.

## Requested labeling and control metadata

For each FPGA effect (`biquad_cascade`: bell, low_shelf, high_shelf, hpf, lpf; `compressor`; delay; later SRC/reverb) and each analog front-end control, the spec should define:

1. **Stable parameter ID** that survives spec revisions (needed for encoder assignments, decisions item 12).
2. **Display name**, with a short form for the encoder display. The maximum characters per encoder display are ASSUMPTION until the display is chosen; the spec should give the long and short names and let the surface truncate.
3. **Unit and display scaling**: dB, Hz, ms, ratio `x:1`, and the mapping (linear, log, or stepped).
4. **Range, step and default** at the user level (for example compressor `threshold_db`, `ratio`, `knee_db`, `attack_ms`, `release_ms`, `makeup_db`, `rms_ms`). Today the contract lists ranges only as `parameter_ranges`, with no step or default.
5. **Enumerated value labels**: compressor `detector_mode` (peak, rms), EQ `types`, preamp mode.
6. **Grouping and order** for paging 32 encoders (for example EQ band 1..N, compressor main/ballistics).
7. **Meter and readout definitions**: compressor gain-reduction meter (Q9.15 dB), clip/saturation flag, per-channel meter source, and the "Ping Insert" latency readout.
8. **Analog front-end control labels** (THAT6263 gain, `-20 dB` pad `K_LINE`, `+48 V` `K_48V`, vocal transformer matrix on Ch 1-4): label text, the gain range and step (blocked on GAP-06), and which state is shown while the `+48 V` mute/discharge sequence runs (10-20 ms fade, 200-500 ms discharge, both `PENDING_MEASUREMENT`).
9. **Source and destination naming**: whether `src_id` / `dst_id` carry a user name, a default name (for example `A:In 3`, `B:Out 9`, bus 1-32) and a maximum length, and where that name is stored (scene, console or unit). Stacking uses `A:` / `B:` prefixes, so labels must stay unambiguous across units.
10. **Processing location tag** per chain node (FPGA, host/Mac, external insert) as defined by the spec, so the surface badge matches.

## Spec gaps found while reading (not fixed here)

- There is no "preamp bypass" control in the spec, but the surface layout assumed one. Request: confirm it does not exist, and `mixer-control` drops it.
- `SCENE_RELAY` over `UDP 0xDFAC` (GAP-05, DEFERRED) toggles `+48 V` with no ACK or safe-state policy. The surface needs that before it can show confirmed phantom state.
- No spec statement on label storage or color assignment (channel color, bus color) for sends-on-faders mode.
- Whether the half-band FIR, crossbar and other non-user-facing blocks expose any user parameters. Assumed none.

## Not requested

- Surface mechanical or BOM details. They stay in `mixer-control` (`docs/bom-control-surface.md`).
