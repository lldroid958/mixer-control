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

## Cross-project coexistence & Sub-1 GHz RF link

Source: System-Wide Engineering Notice (2026-12-19) — IMDA TS SRD (Issue 1 Rev 3), Row 30b (917–925 MHz). Open design decisions live in `docs/decisions.md` (items 1, 9, 17, 18). Figures quoted from the notice below are unpinned and are not yet in `spec.lock`.

- [ ] **Limit Sub-1 GHz footprint:** Given the notice-cited framed steady-state load of ~16.63 kbps (~3.25% of 512 kbps), evaluate locking `AFA_CH_IDX` to a single guard-spaced slot (e.g. 921 MHz) and demoting Mode B (6.0 MHz) to lab/fallback-only so it does not wipe out Quad-Link `921-A/B` (919.0 / 923.0 MHz) inside the 918–924 MHz cavity-filter passband.
- [ ] **Traffic shaping & header compression:** Enforce `P0`–`P2` reliable / `P3` droppable metering over RF; evaluate stripping/compressing the 28-byte UDP/IPv4 header at the RF edge so small deltas do not inflate airtime (~13x on 1 Hz 3 B deltas).
- [ ] **Regulatory & interlock hooks:** Expose a coordinator-driven `AFA_MASK` / TX-blanking interface compatible with the Quad-Link 16.67 ms (60 Hz) / PTP master tick, to prevent simultaneous co-sited TX bursts (+29.15 dBm EIRP), LNA/ADC compression, `< 1 dB` noise-floor-lift failures, and 915 / 927 MHz IMD3 spurs.
- [ ] **Resolve open RF/control decisions (`docs/decisions.md` items 1, 9, 17, 18):**
  - Form factor & transport: separate wireless hardware vs. web UI client; wired fallback requirement.
  - Protocol & reliability split: AES70/OCA vs. custom binary; dual vs. single transport for reliable control vs. lossy meters.
  - Security: pairing, authentication, and protection against unauthorized writes (especially `+48 V` and output levels).
  - Link-loss behavior: full state resync on reconnect, touched-control handling, and confirmation that audio/scene state keeps running uninterrupted.
- [ ] **Keep control-plane & latency boundaries explicit:** Do not conflate `mixer-control` (Human/Scene Plane) with the WMAS Control Plane (2.4 GHz mesh + in-band Sub-GHz DL control SCs); do not count control-surface latency inside the audio latency budget.
- [ ] **Confirm atomic apply contract with `diy-aes67-mixer`:** All `mixer-control` parameter writes land on shadow registers with frame-boundary atomic apply (AGENTS.md rule 3; no audio glitches from late control arrival).

### Coordination artifacts (owners include `mixer-control`)

- [ ] **Joint Sub-1 GHz `AFA_MASK` & Slot Table** (owners: Quad-Link + `mixer-control`): prevent `921-A/B` ↔ `mixer-control` collisions inside 918–924 MHz.
- [ ] **Pinned `spec.lock` update** (owners: all projects): pin all shared numeric budgets/limits (and any newly formalized RF link params) from a single exported source rather than notice prose.
