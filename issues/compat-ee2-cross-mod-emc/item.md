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
- for:equivalent_rust_2
- for:rustpower_2
- for:inrustrialcraft_2
- for:buildrust
---

# Seed EE2 cross-mod EMC table for RustPower 2, IC2, and BuildRust items

## Description

Add Tekkit Classic canonical EMC values in mods/equivalent_rust_2 using rekkit_core::materials::classify so Transmutation Tablet and Energy Condenser work on RP2 (tin_ingot=256, silver_ingot=512, ruby/sapphire/green_sapphire=2048, nikolite=128, marble/basalt=4, rubber_log=32, tungsten_ore=4096), IC2 (tin_ingot=256, bronze_ingot=128, rubber=32, uranium=4096), and BuildRust (gears, pipes, oil/fuel) items.
