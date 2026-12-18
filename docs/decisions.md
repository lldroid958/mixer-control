# Decisions

## Decided

- Separate repo from `wmas-spec`; consumes its exported params.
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
7. Latency target and channel/bus counts (from `wmas-spec` params).
