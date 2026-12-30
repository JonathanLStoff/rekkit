---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: advanced-machines
labels:
- mod:advanced_machines
- step:2
- story
blocked_by: ['@advanced-machines-1']
---

# advanced_machines: 2 Scaffold

## Description

## Comments

### 2026-12-29T22:24:22Z · @scaffolder

[scaffolder] done: Skeleton of mods/advanced_machines in the 26.4.1 single-package shape (as additional_pipes): domain crate with Machine::from_id (the advanced_machines: namespace guard), hooks crate with logging only, content manifest, registry page, asset map, README. cargo check, clippy -D warnings, rustfmt, version-sync --check and check-mods pass; package-mod assembles it. contract-check: the 4 expected 'in the contract, not in the port'.
Files: mods/advanced_machines/Cargo.toml, mods/advanced_machines/Cargo.lock, mods/advanced_machines/src/lib.rs, mods/advanced_machines/README.md, mods/advanced_machines/asset-map.json, mods/advanced_machines/horizon-registry.toml, mods/advanced_machines/content/horizon-mod.toml, mods/advanced_machines/hooks/Cargo.toml, mods/advanced_machines/hooks/Cargo.lock, mods/advanced_machines/hooks/src/lib.rs
No file outside mods/advanced_machines was edited: the repo has no root Cargo.toml, so there is no workspace member line. The inrustrialcraft_2 dependency is only a comment in content/horizon-mod.toml, as in additional_pipes: its manifest says pack_mod.py rejects [dependencies], so nothing enforces it at run time. cargo test was not run (no tests, by the lead's order); no native build or game. rekkit_core is a dependency of both crates but not used yet.

### 2026-12-29T22:24:47Z · @conductor

New tickets

## Resolution

### 2026-12-29T22:24:23Z · @conductor

Skeleton of mods/advanced_machines in the 26.4.1 single-package shape (as additional_pipes): domain crate with Machine::from_id (the advanced_machines: namespace guard), hooks crate with logging only,

## Reopen Notes — 2026-12-29

_Add rationale for reopening here._
