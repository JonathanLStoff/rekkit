---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: rekkit-core-3
labels:
- mod:rekkit_core
- emc
- planned-later
---

# Shared dynamic EMC engine in rekkit_core (ProjectE-style)

## Description

Move EMC out of per-mod hardcoded tables into crates/rekkit_core as a dynamic recipe-graph EMC solver (like ProjectE): seed base raw material EMC values, propagate values through crafting/smelting/machine recipes to convergence, support custom overrides and exclusions, and share one canonical EMC registry across equivalent_rust_2 and future equivalent_rust_3.
