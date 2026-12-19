# Architecture

## Physical topology

```
 [Controller SoM] --Ethernet (control VLAN)--+-- [Switch] --+-- [Node 1: bridge MCU + Artix-7]
 Linux, Rust daemon, web UI                  |              +-- [Node 2: bridge MCU + Artix-7]
                                             |              +-- [Node N ...]
                                             +-- [Mac (Apple silicon) host-DSP daemon]

 Nodes are daisy-chained over LVDS for audio.
 AES67/PTP audio is on a separate VLAN.
 Mac <-> FPGA audio runs over Thunderbolt PCIe.
```

- The controller is a separate chassis and processor from every FPGA board.
- Each FPGA board has a small bridge MCU (STM32H5/H7 class) with Ethernet.
  It talks to the Artix-7 over SPI/QSPI and exposes the register file over the network.
- Control uses Ethernet to every node.
  Control-over-LVDS is a possible later option; reserve a sideband slot in the link format (raise against `diy-aes67-mixer`).
- The Mac is a peer, not a slave: the controller sends it the host half of the compiled graph.

## Scene model

Channel: `source -> ordered chain of nodes -> fader -> sends`.

- Source: analog input, AES67 stream, LVDS input from a linked node, host return.
- Chain node: FPGA effect (EQ, comp, ...), host effect (floating point, Mac), or external insert (analog or AES67 send/return).
- Send: target bus, level, pre/post fader, pan.
- Bus: group, aux or main, with its own optional chain.

## Compiler and checker

1. Place each chain node on FPGA, host or external.
2. Insert a PCIe hop wherever the chain crosses FPGA <-> host, and a convert hop for AES67/analog inserts.
3. Sum latency per path; flag paths exceeding the budget and compute delay compensation for parallel paths.
4. Check FPGA resource limits (DSP slices, BRAM, routing), clock-domain crossings, and fallback on host dropout.
5. Emit register writes (via `regmap`) and a host graph.

## Register-write rule

Parameter writes go to shadow registers and take effect atomically at a sample/frame boundary.
A scene change SHALL NOT glitch audio.

## Open decisions

See `docs/decisions.md`.
