---
created: 2026-12-25
updated: 2026-12-25
type: feature
status: open
priority: high
epic: rekkit-core-3
labels:
- core
- compat
- for:buildrust
- for:inrustrialcraft_2
- for:rustpower_2
---

# Universal wrench and screwdriver interop across BuildRust, IC2, and RustPower 2

## Description

Use rekkit_core::materials::is_wrench() in mods/buildrust/hooks, mods/inrustrialcraft_2/hooks, and mods/rustpower_2/hooks so buildrust:wrench, inrustrialcraft_2:wrench, inrustrialcraft_2:electric_wrench, rustpower_2:screwdriver, and rustpower_2:sonic_screwdriver can rotate and dismantle machines across all three mods cleanly.
