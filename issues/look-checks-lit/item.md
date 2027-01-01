---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
---

# look_checks: lit explosives reported for a mod that has none

answers() in scripts/look_checks.py only looks for the texts "block_state" and "minecraft:tnt" anywhere in the hooks. In openblocks they stand in crane/draw_carried.rs (a carried block) and base/blacklist.rs (a list of mobs and items); the mod lights no TNT

## Comments

### 2027-01-01T01:11:51Z · @lead

The check now needs both texts in one file, where a mod summons the TNT. Compared over all mods before and after: only openblocks' false alarm went (59ef2fac7).
