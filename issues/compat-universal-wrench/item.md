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
- for:buildcraft
- for:industrialcraft_2
- for:redpower_2
---

# Universal wrench and screwdriver interop across BuildCraft, IC2, and RedPower 2

## Description

Use rekkit_core::materials::is_wrench() in mods/buildcraft/hooks, mods/industrialcraft_2/hooks, and mods/redpower_2/hooks so buildcraft:wrench, industrialcraft_2:wrench, industrialcraft_2:electric_wrench, redpower_2:screwdriver, and redpower_2:sonic_screwdriver can rotate and dismantle machines across all three mods cleanly.
