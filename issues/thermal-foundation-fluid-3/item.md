---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: thermal-foundation-3
labels:
- key:fluids-tables
- mod:thermal_foundation
- role:domain-builder
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# thermal_foundation: Fluid conversion and effect tables

Pure tables in src/fluids.rs for each fluid's conversion and effect values, with no hook calls and power and fluid use only through rekkit_core. Done: make contract-check clean once the fluid tickets close; the table level 1 scenarios pass.

Size: ~100k tokens.
Read first: spec Declarations (engine and the mods that use it), rekkit_core and the mods, Per fluid, Potion names (1.7.10 field ids)
Java: TFFluids.preInit
Files: mods/thermal_foundation/src/fluids.rs

## Comments

### 2026-12-31T20:54:48Z · @domain-builder

[domain-builder] done: Fluid tables corrected: Blizz gets Speed/Regeneration and no cryotheum damage, sand->glass, glass->sand, vine and tall_grass to air, aerotheum horizontal speed cap as magnitude.
Files: mods/thermal_foundation/src/fluids.rs
Hooks must call contact_potions, cryotheum_damage, convert, motion_in, redstone_power, drink, redstone_boost, teleport_offset, creeper_blast. Blizz kind assumed as thermal_foundation:blizz. Not verified: pyrotheum snow block (field_150435_aG) mapping, glowstone fluid block conversion, mana dirt meta and field_150450_ax/150369_x/150458_ak rules, mana redstone_power 15 (no spec rule).

## Resolution

### 2026-12-31T20:54:48Z · @conductor

Fluid tables corrected: Blizz gets Speed/Regeneration and no cryotheum damage, sand->glass, glass->sand, vine and tall_grass to air, aerotheum horizontal speed cap as magnitude.
