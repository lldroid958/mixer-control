# Brief: control surface to controller link (RF)

For an engineer or model working on the wireless (RF) link between the control surface and the controller. Read this first. Everything marked ASSUMPTION is an unconfirmed design choice, not a requirement. Design decisions and open questions live in `docs/decisions.md`; unscheduled wants in `docs/backlog.md`.

## Project in one paragraph

`mixer-control` is the control plane for a DIY AES67 mixer built around an Artix-7 FPGA audio engine (spec repo: `diy-aes67-mixer`). A Linux controller (SoM, Rust daemon) holds the scene model, checks it against latency and resource budgets, and compiles it into FPGA register writes and a host graph for a Mac (Apple silicon) running floating point effects. The control surface is a human interface to that controller. It never talks to the FPGA or the Mac directly.

Rules that matter here (`AGENTS.md`): numbers that exist in the spec params (latency budgets, channel counts, link parameters) are read from the pinned export in `spec.lock` and never hard-coded. Spec gaps are reported, not patched. Hardware assumptions not yet specified are marked `ASSUMPTION` and listed in `docs/decisions.md`. Parameter writes to the FPGA are shadow-register + atomic apply.

## Topology

```
 [Control surface] ~~ RF link ~~ [Controller SoM] --Ethernet--+-- [Node N: bridge MCU + Artix-7]
                                                              +-- [Mac host-DSP daemon]
```

- The controller is the single source of truth for the scene.
- The surface sends edits to the controller. The controller updates the scene, runs the checker, writes the FPGA (shadow registers, atomic apply) or sends the Mac its graph update, and sends the confirmed value back to the surface.
- Audio never uses this link. Audio is analog, AES67 (separate VLAN), LVDS between nodes, and Thunderbolt PCIe to the Mac.
- Whether the surface is a web UI client or separate hardware is open (decision 9). The RF link only matters for separate hardware or a wireless client.

## The surface (ASSUMPTION, modelled on the Avid S6L, see decision 9)

Per bank of 8 channels:
- Touch screen on top: each channel's chain as a vertical stack (source, effects tagged FPGA/Mac/external, sends).
- Touch-encoder block below it: 32 encoders, each with its own display.
  - Selecting an effect or the source puts that item's full parameter set on all 32 encoders, with paging.
  - Overview mode (no selection): 4 encoders per channel, user-assignable. Deferred (decision 12).
- 8 motorized faders below that.
- Sends-on-faders mode: selecting a bus makes the faders set each channel's send level to that bus.
- Metering options (LED ladder, meter bridge, screen meters) are deferred (decision 16).

## What crosses the link

Surface to controller:
- Fader, encoder and button changes (parameter ID, new value).
- Touch and release events per control.
- Selection and mode changes (effect selected, bus selected).

Controller to surface:
- Confirmed or corrected parameter values (including recalls and changes from other surfaces or the UI).
- Refusals: the checker rejected a change and the surface must snap back.
- Scene and chain structure to draw the screen (effects, placement tags).
- Meter data: much higher rate than parameters, and loss-tolerant (decision 16, undecided).
- Display data for names, units and parameter definitions (sourcing is partly decided, see decision 13).

Not carried: audio, FPGA register writes, Mac graph data.

## Link behavior the design depends on

- **Local first.** The surface updates its own faders, encoders and displays immediately and sends the change. The link delay is hidden for the operator's own moves.
- **Touch priority.** While a control is touched, the surface ignores incoming values for it, so echoes and recalls cannot fight the operator's hand.
- **Controller authoritative.** After release, the surface accepts the controller's value. A refused change must be corrected.
- **Atomic apply.** Parameter writes on the FPGA take effect at a frame boundary, so late arrival is safe. The RF link need not guarantee exact timing for these.
- **Timed actions.** Scene recall and crossfade are in the backlog. They should be scheduled by the controller with a target time, not triggered by message arrival.
- **Metering is lossy-ok.** Dropped meter frames only reduce display smoothness. Parameter and touch messages must not be lost or reordered.

## Latency (hypothetical, not from the spec)

A 10 ms link was discussed as an example and judged acceptable for control traffic. That number is not a requirement. A real figure must come from the spec params or be chosen and recorded as an `ASSUMPTION`. Control latency is a separate path from the audio latency budget and must not be counted in it. Jitter and loss matter more than a steady delay.

## Open questions for the RF link work

- Is the surface a separate wireless device or a web UI client? Which frequency band and radio technology? Is a wired fallback required?
- Which protocol runs over it: AES70/OCA or a custom versioned binary (protobuf/CBOR)? Decision 1 is open and the RF layer should not prejudge it.
- Reliability classes: reliable ordered channel for parameters, touch and refusals; unreliable channel for meters. Is one transport enough, or two?
- Behavior on link loss and reconnect: the surface must resynchronize its full state from the controller. What happens to touched controls, and what does the operator see? Does the mixer keep running unchanged (it should; audio and scene state live off the surface)?
- Latency and jitter targets, and how they are measured.
- Security: pairing, authentication, preventing an unauthorized device from changing the mixer (especially +48V and levels).
- Multiple surfaces on one controller, and range or coexistence with other radios in a venue.
- Bandwidth: 8-channel bank with 32 encoder displays and meters at a useful refresh rate.

## What not to do

- Do not hard-code spec numbers; read them from the pinned params export.
- Do not design around glitching writes to the FPGA.
- Do not edit generated `regmap` code.
- Raise spec gaps in `docs/decisions.md` or as an ECO request instead of patching them here.
