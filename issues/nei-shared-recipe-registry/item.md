---
created: 2026-12-25
updated: 2026-12-25
type: feature
status: open
priority: high
epic: not-enough-items
labels:
- for:not_enough_items
- core
---

# NEI + rekkit_core: shared custom-machine recipe & EMC registry for Not Enough Rust

## Description

Expose a shared machine-recipe & EMC viewer registry in crates/rekkit_core / crates/rekkit_hooks so every Rekkit mod (RP2, BC, IC2, EE2, and all future mods) automatically registers its custom machine recipes into Not Enough Rust (NER) without per-mod NEI plugin boilerplate.
