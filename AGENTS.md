# Agent instructions

Control plane for the Artix-7 FPGA in the `diy-aes67-mixer`. Humans own decisions and merges.

1. Numbers that exist in `diy-aes67-mixer` params are never hard-coded; read them from the pinned export (`spec.lock`).
2. Spec gaps are reported (docs/decisions.md, or an ECO request against `diy-aes67-mixer`), never papered over here.
3. FPGA parameter writes are shadow-register + atomic apply; do not design around glitching writes.
4. Anything assumed about hardware that is not yet specified is marked `ASSUMPTION` in code and listed in `docs/decisions.md`.
5. `cargo test` and `cargo clippy` must pass before a PR.
6. Do not edit generated code (`regmap` output); regenerate it.
