---
created: 2026-12-30
updated: 2026-12-30
type: task
status: done
priority: normal
epic: charging-bench-3-2
labels:
- key:bench-scaffold
- mod:charging_rustbench
- role:scaffolder
- step:3
- ticket
closed: 2026-12-30
closed_by: conductor
---

# charging_rustbench: Skeleton of the mod

Copy the shapes of mods/example_mod; namespace charging_rustbench, depends on inrustrialcraft_2. Done: the empty mod builds.

Size: ~60k tokens.
Read first: spec 1. Overview & Version Target, 6. Complete registry
Files: mods/charging_rustbench/Cargo.toml, mods/charging_rustbench/horizon-registry.toml, mods/charging_rustbench/content/horizon-mod.toml, mods/charging_rustbench/hooks/Cargo.toml, mods/charging_rustbench/hooks/src/lib.rs, mods/charging_rustbench/src/lib.rs

## Comments

### 2026-12-30T08:24:49Z · @scaffolder

[scaffolder] done: Skeleton of charging_rustbench: domain crate, hooks crate and content frame build and validate; nothing is registered yet.
Files: mods/charging_rustbench/Cargo.toml, mods/charging_rustbench/Cargo.lock, mods/charging_rustbench/README.md, mods/charging_rustbench/asset-map.json, mods/charging_rustbench/horizon-registry.toml, mods/charging_rustbench/src/lib.rs, mods/charging_rustbench/hooks/Cargo.toml, mods/charging_rustbench/hooks/Cargo.lock, mods/charging_rustbench/hooks/src/lib.rs, mods/charging_rustbench/content/horizon-mod.toml, mods/charging_rustbench/content/assets/charging_rustbench/lang/en_us.json
CHECK: cargo check and clippy -D warnings on the domain crate pass; hooks_cargo.py charging_rustbench check and clippy pass; cargo fmt --check passes on both; make check-mods passes; make contract-check fails only with the expected 'in the contract, not in the port' for charging_bench_mk1, _mk2, _mk3. cargo test from the brief was not run and there is no tests/ folder: the orchestrator and the user ruled tests out for this slice. Where example_mod differs from the newest mods (serde in the domain crate, native/, comments), mods/advanced_rustchines was followed. Block ids are declared in src/lib.rs (BENCHES); Bench::from_id is the namespace guard, and no hook calls it yet because none handles a block. The inrustrialcraft_2 dependency is stated only in the README and the registry and manifest descriptions: advanced_rustchines' manifest notes that pack_mod.py rejects [dependencies]. No creative tab file yet: it would name blocks that do not exist. No game run, no package built. make fleet-inbox was not run (it changes issues/).

## Resolution

### 2026-12-30T08:24:49Z · @conductor

Skeleton of charging_rustbench: domain crate, hooks crate and content frame build and validate; nothing is registered yet.
