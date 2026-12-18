# Agent instructions

Control plane for the WMAS FPGA. Humans own decisions and merges.

1. Numbers that exist in `wmas-spec` params are never hard-coded; read them from the pinned export (`spec.lock`).
2. Spec gaps are reported (docs/decisions.md, or an ECO request against `wmas-spec`), never papered over here.
3. FPGA parameter writes are shadow-register + atomic apply; do not design around glitching writes.
4. Anything assumed about hardware that is not yet specified is marked `ASSUMPTION` in code and listed in `docs/decisions.md`.
5. `cargo test` and `cargo clippy` must pass before a PR.
6. Do not edit generated code (`regmap` output); regenerate it.
