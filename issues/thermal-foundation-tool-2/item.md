---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: thermal-foundation-3
labels:
- key:equipment-domain-tools
- mod:thermal_foundation
- role:domain-builder
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# thermal_foundation: Tool and armour formulas: durability, damage, speed, armour

Pure domain formulas in src/tools.rs for durability, damage, mining speed, armour points and the config switches of every metal and vanilla set, with no hook calls. Done: make contract-check clean for the equipment ids once their tickets close; the unit formulas pass their level 1 scenarios.

Size: ~120k tokens.
Read first: spec Tools, bows, rods, shears, armour: behaviour and recipe shapes, Equipment (9 metals, `Equipment` enum), VanillaEquipment (vanilla material sets, `VanillaEquipment` enum), Config (`Equipment.<Name>...`, default true unless stated)
Java: Equipment, VanillaEquipment
Files: mods/thermal_foundation/src/tools.rs

## Comments

### 2026-12-31T20:55:07Z · @domain-builder

[domain-builder] done: Tool formulas corrected: bow_damage_multiplier takes attack damage, fishing_luck and fishing_speed take harvest and speed, added VANILLA_TOOLS for the five vanilla sets and power_bonus.
Files: mods/thermal_foundation/src/tools.rs
Hooks must call sickle_area, draw_power, arrow_damage, armour_durability, bow_damage_multiplier, fishing_luck, fishing_speed, power_bonus. Not in this file: Flame 100 ticks, multishot 1.5x speed and 3.0 inaccuracy, sickle break logic, config enable switches, vanilla item presence per set, arrow speed 2.0 for metals.

## Resolution

### 2026-12-31T20:55:07Z · @conductor

Tool formulas corrected: bow_damage_multiplier takes attack damage, fishing_luck and fishing_speed take harvest and speed, added VANILLA_TOOLS for the five vanilla sets and power_bonus.
