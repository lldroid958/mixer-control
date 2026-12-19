# mixer-control

Control surface and control plane for the Artix-7 FPGA audio engine in the `diy-aes67-mixer`.

Per channel: choose the source, build an ordered insert chain (FPGA effects, Apple-silicon host effects, external analog/AES67 inserts), then set sends to busses/aux with levels.
A scene compiler turns that model into FPGA register writes and a host-DSP graph, and a constraint checker rejects scenes that break the latency or resource budget.

## Status

Early scaffold.
Only `crates/scene` has code (model + first checker).
Other crates are placeholders with a README stating their intent.

## Relationship to `diy-aes67-mixer` (spec)

`diy-aes67-mixer` is the frozen, ECO-gated system specification.
This repo is a consumer of it.
Numbers (latency budgets, channel counts, link parameters) are read from the spec's exported params (`make export` -> `params.json`), pinned by commit in `spec.lock`.
Never copy numbers into this repo.
Gaps found in the spec are raised as ECOs / BACKLOG items there (not `wmas-spec`, which this repo does not control), not patched here.

## Layout

```
docs/       architecture, protocol, hardware notes, decisions
schema/     scene interchange schema (placeholder)
crates/
  scene/      scene model, constraint checker, compiler      (started)
  proto/      wire protocol shared by controller and node MCU (placeholder)
  regmap/     FPGA register map bindings (placeholder)
  controller/ SoM daemon + API server                        (placeholder)
  node-fw/    bridge-MCU firmware, one per FPGA board        (placeholder)
  sim/        simulated node/FPGA backend                    (placeholder)
ui/         web UI (placeholder)
```

## Quick start

    cargo test

See `docs/architecture.md`.
