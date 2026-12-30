---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic contract: ritual_stone scenarios use meta=N, the block uses rune=<kind>

planning/mods/blood_magic.contract/ritual_stone.json expects expect_block ritual_stone[meta=2] (fire) and [meta=1] (water). Java RitualStone#func_149727_a sets the stone's meta to the tool type (world.func_72921_c, RitualStone.java:76), so meta 2 is fire; the existing reader reads the rune state name, so the scenarios should expect rune=fire and rune=water.
