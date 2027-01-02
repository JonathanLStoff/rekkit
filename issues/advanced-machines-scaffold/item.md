---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: advanced-machines-3-2
labels:
- key:machines-scaffold
- mod:advanced_rustchines
- role:scaffolder
- step:3
- ticket
closed: 2026-12-29
closed_by: conductor
---

# advanced_rustchines: Scaffold the mod: crate, manifest, hooks crate

The skeleton, copied from mods/example_mod. Namespace advanced_rustchines, depends on inrustrialcraft_2. Done: the crates build.

Size: ~60k tokens.
Read first: spec 1. Overview & Version Target
Files: mods/advanced_rustchines/Cargo.toml, mods/advanced_rustchines/horizon-registry.toml, mods/advanced_rustchines/content/horizon-mod.toml, mods/advanced_rustchines/hooks/Cargo.toml, mods/advanced_rustchines/hooks/src/lib.rs, mods/advanced_rustchines/src/lib.rs

## Comments

### 2026-12-29T22:37:18Z · @scaffolder

[scaffolder] done: The skeleton an interrupted worker left in mods/advanced_rustchines meets the ticket: both crates build. No mod file needed a change. Only edit: section 10 of the outline, which said IC2's recipe lists, EU buffer and blast 'should be shared' although they already are.
Files: planning/mods/advanced_rustchines.md
EXISTED: domain crate (Machine, MACHINES, Machine::from_id as namespace guard), hooks crate (mod_api::Hooks through horizon_mod, rekkit_hooks, rekkit_core; logging only), content/horizon-mod.toml, horizon-registry.toml, asset-map.json, README, both Cargo.lock files. No native/ folder, no Cargo.toml or .rs under content/. MANIFEST: the source horizon-mod.toml has no game or revision; package-mod writes [native] game = 26.4.1 and the horizon/mixins revisions into target/package only. CHECKS: cargo check, clippy --all-targets -D warnings and fmt --check pass on both crates; make check-mods passes; make package-mod assembles; make contract-check exits 1 with 4 problems, all 'in the contract, not in the port' (3 machines, refined_iron_dust), expected here. NOT RUN: cargo test (the brief lists it; the lead said no test suites), native build, game. DEPENDENCY: that the mod needs inrustrialcraft_2 is only a comment in the manifest, because its note says pack_mod.py rejects [dependencies]; nothing enforces it at load. READY NOW (once this ticket is closed): advanced-machines-extract (was blocked only by this one), advanced-machines-contracts, advanced-machines-contracts-2 (never blocked by it; contract_b does not exist yet). STILL BLOCKED: advanced-machines-speed (both contracts tickets), advanced-machines-blocks (both contracts tickets and extract), advanced-machines-block (blocks, speed), advanced-machines-loop (block). TRACKER: the earlier worker's report is a comment on the step story advanced-machines-2-2, not on this ticket. This ticket's epic is advanced-machines-3-2 (step 3), while the scaffold step is 2-2. FOR advanced-machines-block: its Files leave out mods/advanced_rustchines/hooks/Cargo.toml, but storing state with rekkit_hooks::machine load/store needs serde (IC2's hooks have serde = 1, serde_json = 1, log = 0.4): add that file to the ticket.

## Resolution

### 2026-12-29T22:37:18Z · @conductor

The skeleton an interrupted worker left in mods/advanced_rustchines meets the ticket: both crates build. No mod file needed a change. Only edit: section 10 of the outline, which said IC2's recipe lists,
