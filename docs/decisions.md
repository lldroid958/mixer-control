# Decisions

## Decided

- Separate repo from the spec repo `diy-aes67-mixer`; consumes its exported params. The control surface does not control or depend on `wmas-spec`.
- Controller: Linux SoM (CM5 for prototype, i.MX8M Plus for production), Rust daemon.
- Control transport: Ethernet to every node; per-node bridge MCU with SPI to the Artix-7.
- Daisy chain carries audio over LVDS; control stays on Ethernet.
- Language: Rust for daemon, compiler, node firmware; TypeScript for the web UI.

## Open

1. Protocol: AES70/OCA vs custom versioned binary (protobuf/CBOR). Evaluate OCA first.
2. Who owns PTP/AES67: FPGA, dedicated block, or elsewhere.
3. Chain size and hot-plug behavior.
4. Prototype hardware: dev board + MCU vs custom PCB.
5. FPGA register map source of truth (generate `regmap` from it).
6. Sideband control slot in the LVDS link format (spec question).
7. Latency target and channel/bus counts (from `diy-aes67-mixer` params).
8. Host graph format (Mac effects, parameters per effect) and controller-to-Mac wire protocol; whether live Mac parameter changes follow the same shadow + atomic-apply rule as the FPGA.
9. Control surface layout (S6L-style), ASSUMPTION: a bank of 8 channels has one touch screen on top, one touch-encoder block (32 encoders, each with its own display) below it, and 8 motorized faders below that. The screen shows each channel's chain as a vertical stack of effects (the graph). Selecting an effect takes over all encoders in the block for that effect's full parameter set, with paging if it has more than 32 parameters. Open: bank size and encoder count (modelled on the S6L, to be confirmed against Avid documentation), surface-to-controller transport (is the surface a web UI client, or a separate device?), and how effect parameter definitions (names, ranges, units, grouping) are sourced for both FPGA and Mac effects.
10. Preamp / input controls: the preamp front end is specified in the spec repo (`diy-aes67-mixer`, `docs/01`, `02`, `08`; `params.json` `analog_frontend`): `THAT6263` gain (-8 to +34 dB, 3 dB steps) or `THAT1580`/`PGA2500`, `-20 dB` pad (`K_LINE`), `+48 V` (`K_48V`) with fade/discharge sequencing, and a `4x2` vocal transformer matrix on Ch 1-4. Spec gaps: GAP-06 (preamp part choice is OPEN, so gain range and step are not final), pad and phantom values are `PENDING_MEASUREMENT`, and the spec has no "preamp bypass" control (that control in the layout section is an ASSUMPTION to drop or raise as an ECO). Ranges, steps and the +48V sequence must be read from the pinned params export, not copied. `spec.lock` is still `TODO-pin-after-first-export`.
11. Control path for analog preamp settings: bridge MCU / preamp path vs FPGA register map (`regmap`).
12. Deferred: custom layout banks and fader layers/banking (they overlap), including overview-mode encoder assignments (4 user-assignable per channel, ASSUMPTION, see layout section): storage scope (scene, user or console), stable parameter IDs, and behavior when the assigned effect is removed or moved between FPGA and Mac. To be revisited later.
13. Source of FPGA DSP function definitions: `diy-aes67-mixer`, `fpga/golden/contracts/*.yaml` (`biquad_cascade`, `compressor`, `halfband_fir`, `tdm_crossbar_router`) and `docs/11`. Per strip: HPF, 4 PEQ, compressor, delay; per bus: 4 PEQ and compressor; plus Main and matrix. Later: SRC and reverb. The contracts give internal formats and test ranges only, not user-facing metadata (names, units, steps, defaults, grouping). Labeling requirements are drafted in `docs/eco-requests/ECO-REQ-001-control-surface-labeling.md` and are NOT yet filed against the spec repo. This resolves the "how effect parameter definitions are sourced" part of item 9 for FPGA effects only. Mac effects are still open.
14. Spec pin: `spec.lock` pins `diy-aes67-mixer` at a commit on an unmerged feature branch. Re-pin after it merges to main.
15. `AGENTS.md` now names `diy-aes67-mixer` as the spec repo and the target FPGA (the Artix-7), not WMAS.
16. Deferred: channel level metering (surface option and metering data source; see layout section).
17. Sub-1 GHz RF coexistence and regulatory baseline (from System-Wide Engineering Notice, 2026-12-19):
    - **Regulatory baseline:** Singapore IMDA TS SRD (Issue 1 Rev 3), Row 30b (917–925 MHz).
    - **Spectrum contention:** If a Sub-1 GHz control RF link is used, it shares the 918–924 MHz cavity-filter passband with Quad-Link Hybrid RF Video (`921-A` @ 919.0 MHz, `921-B` @ 923.0 MHz, 2.0 MHz BW each). Simultaneous co-sited TX bursts (+29.15 dBm EIRP cited in notice) risk LNA/ADC compression, `< 1 dB` noise-floor-lift failures, and 915 / 927 MHz IMD3 spurs.
    - **Timing mismatch:** Quad-Link uses a 16.67 ms (60 Hz) master frame tick; the notice cites 5.00 ms (Mode A: 919/921/923 MHz) or 20.00 ms (Mode B: 6.0 MHz @ 921 MHz or 2x3.0 MHz AFA) superframes for the `mixer-control` RF link.
    - **Spec gap / unpinned parameters:** `AFA_CH_IDX`, `AFA_MASK`, Mode A/B definitions, `P0`–`P3` framing, `~16.63 kbps` steady-state load (`~3.25%` of `512 kbps`), and the `28-byte` UDP/IPv4 header overhead are referenced in the notice but do not yet exist in this repo or in `spec.lock`. They must be pinned or formally defined before implementation (AGENTS.md rules 1 and 2).
    - **Open:** Whether to lock `AFA_CH_IDX` to a single guard-spaced slot (e.g. 921 MHz) and demote Mode B (6.0 MHz) to lab/fallback-only so it does not wipe out `921-A/B`; how to expose a coordinator-driven `AFA_MASK` / TX-blanking interface compatible with the Quad-Link 60 Hz / PTP master tick.
18. Control RF transport, reliability, security, and link-loss behavior (consolidates `docs/brief-rf-link.md` open questions into `docs/decisions.md` per notice Section 3.B):
    - **Form factor & wired fallback:** separate wireless hardware vs. web UI client (extends item 9), and whether a wired fallback is required.
    - **Transport reliability split:** dual vs. single transport for reliable ordered control (`P0`–`P2`: parameters, touch, refusals) vs. droppable metering (`P3`). Complements item 1 (AES70/OCA vs. custom binary).
    - **Security:** pairing, authentication, and protection against unauthorized writes (especially `+48 V` and output levels).
    - **Link-loss & reconnect:** full state resync on reconnect, touched-control handling, operator indication, and confirmation that audio and scene state continue uninterrupted off-surface.
    - **Control-plane & latency boundaries:** `mixer-control` (Human/Scene Plane: `SCENE_RECALL`, `scene_epoch`, `PARAM_DELTA`, `P0`–`P3`) stays strictly separate from the WMAS Control Plane (2.4 GHz mesh + in-band Sub-GHz DL control SCs). Control-surface latency is separate from the audio latency budget and must not be counted inside it.

### Control surface bank layout (ASSUMPTION, see open item 9)

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  TOUCH SCREEN (one per 8-channel bank)                                       │
│                                                                              │
│  CH1      CH2      CH3      CH4      CH5      CH6      CH7      CH8           │
│ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐     │
│ │Source│ │Source│ │Source│ │Source│ │Source│ │Source│ │Source│ │Source│     │
│ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤     │
│ │ EQ   │ │ EQ   │ │ EQ   │ │ EQ   │ │ EQ   │ │ EQ   │ │ EQ   │ │ EQ   │     │
│ │ FPGA │ │ FPGA │ │ FPGA │ │ FPGA │ │ FPGA │ │ FPGA │ │ FPGA │ │ FPGA │     │
│ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤     │
│ │ Comp │ │ Comp │ │ Comp │ │      │ │ Comp │ │ Comp │ │      │ │ Comp │     │
│ │ FPGA │ │ FPGA │ │ FPGA │ │      │ │ FPGA │ │ FPGA │ │      │ │ FPGA │     │
│ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤     │
│ │Reverb│ │      │ │ Ext  │ │      │ │Reverb│ │      │ │      │ │      │     │
│ │ MAC  │ │      │ │insert│ │      │ │ MAC  │ │      │ │      │ │      │     │
│ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤ ├──────┤     │
│ │Sends │ │Sends │ │Sends │ │Sends │ │Sends │ │Sends │ │Sends │ │Sends │     │
│ └──────┘ └──────┘ └──────┘ └──────┘ └──────┘ └──────┘ └──────┘ └──────┘     │
│  Effects stack vertically in chain order; tap one to select it.              │
└──────────────────────────────────────────────────────────────────────────────┘
┌──────────────────────────────────────────────────────────────────────────────┐
│  TOUCH ENCODER BLOCK: 32 encoders, each with its own display                 │
│  Selecting an effect takes over all encoders for that effect's parameters.   │
│                                                                              │
│   ◯   ◯   ◯   ◯   ◯   ◯   ◯   ◯                                             │
│   ◯   ◯   ◯   ◯   ◯   ◯   ◯   ◯                                             │
│   ◯   ◯   ◯   ◯   ◯   ◯   ◯   ◯                                             │
│   ◯   ◯   ◯   ◯   ◯   ◯   ◯   ◯                                             │
│  [ Page 1/N ]  [ Bypass ]  [ Copy ]  [ Paste ]                               │
└──────────────────────────────────────────────────────────────────────────────┘
┌──────────────────────────────────────────────────────────────────────────────┐
│  FADERS: 8 motorized, each with select / solo / mute / meter                 │
└──────────────────────────────────────────────────────────────────────────────┘
```

**Input (source) tab, ASSUMPTION:** the Source block at the top of each channel's stack is selectable like an effect. Selecting it puts the input controls on the encoders, shown according to the source type:

| Source | Controls |
|---|---|
| Analog input | analog gain, +48V, pad, preamp bypass, digital gain |
| AES67 stream | digital gain |
| LVDS input from a linked node | digital gain |
| Host return | digital gain |

Open: which analog controls exist depends on the preamp hardware, which is not specified. Controls absent on a given input are hidden. The preamp ranges, steps and any +48V safety behavior (for example, mute while switching) must come from `diy-aes67-mixer` params or be raised as a spec gap. Analog gain and +48V probably live in the bridge MCU or a preamp control path rather than in the FPGA register map; that is also undecided.

**Overview mode (no effect selected), ASSUMPTION:** the 32 encoders are split into 8 columns of 4, one column per channel. Each of a channel's 4 encoders is user-assignable to any parameter of any effect on that channel (source/input controls, FPGA, Mac or external). Selecting an effect leaves overview mode and takes over all 32 encoders as described above.

Open: where assignments are stored (per scene, per user, or per console). Assignments need stable parameter IDs that survive chain edits, and a rule for when an assigned effect is removed or moved between FPGA and Mac. Parameter definitions are shared, so an assigned encoder behaves the same for FPGA and Mac effects.

**Sends on faders, ASSUMPTION:** selecting a bus or aux puts the 8 faders of the bank into sends-on-faders mode. Each fader then sets that channel's send level to the selected bus, and the motorized faders move to the send values. Pre/post and pan for the send go on the encoders. The touch screen and fader displays show the mode clearly (for example, a bus colour) so a send is never mistaken for a channel level. A mode button returns to normal channel levels. This uses the existing scene model (send: target bus, level, pre/post, pan) and needs no model change.

Open: how a bus is selected (dedicated buttons, touch screen, or both), what the screen shows in this mode, and whether selecting a bus also brings up that bus's processing.

Fader banking for channels (paging through channel groups) and any user-defined layers are deferred together with custom layout banks (open item 12), because they overlap. Only sends-on-faders is assumed for now.

**Channel level metering, decision deferred:** options considered are (1) LED ladder beside each fader (S6L style), (2) meter bridge at the top (DiGiCo style), (3) meters on the touch screen channel stacks, (4) small meters on the encoder displays, (5) colour or brightness cues on the channel strip display, (6) dedicated full-screen meter views, (7) a secondary display or web UI client. Consoles typically combine a ladder or bridge with touch screen meters. Open: which option(s) to use, and where meter data comes from (FPGA, Mac and external inserts produce levels in different places; a metering stream at a higher rate than parameter control is likely needed, separate from it).
