---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-autoenchantmenttable-level
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-autoenchantmenttable-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: autoenchantmenttable: level, cost and max level as pure Rust

Pure Rust: clamp_target_level (1 to 30 on the server too, decided); xp_required(level) in mB from xp.md's points (LiquidXpUtils, the xp group); max_level from the power and the input's enchantability with calcEnchantability (the vanilla formula of today). Done: unit tests for the clamp at 0, 1, 30 and 31, the xp cost of levels 1 and 30, and the max level with power 0 and 15 pass.

Size: ~60k tokens.
Covers: autoenchantmenttable
Read first: spec autoenchantmenttable
Java: TileEntityAutoEnchantmentTable#onInventoryChanged
Files: mods/openblocks/src/machines/enchant_level.rs

## Comments

### 2026-12-30T23:52:31Z · @domain-builder

[domain-builder] done: Level cost, greatest level and shelf power rules, with unit tests, shown in game with 0, 14 and 15 shelves.
Files: mods/openblocks/src/machines/enchant_level.rs
Runs: aeu1, aeu2, aed1 on build 1 (native-050b304-e521a70ecb5d); aed2, aed3, aed4, aed5, aeu3 on build 2 (native-050b304-cbbfb998f36e). My last sources are those of build 2. machines unit tests 69 passed. aeu3: greatest level 8/29/30, block between and grass, level 30 for 16 500 mB, level 29 for 15 320 mB, level outside 1..30. Trial (aeu1) at level 30, 15 shelves: of 27 books explosive II once, never III (it needs cost 41, its greatest is 39).

## Resolution

### 2026-12-30T23:52:31Z · @conductor

Level cost, greatest level and shelf power rules, with unit tests, shown in game with 0, 14 and 15 shelves.
