---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
---

# rustyrails: the dungeon loot hook ignores the count key

## Description

Found by blood-magic-p10 (2026-12-30) while fixing the same fault in blood_rust's dungeon loot hook: mods/rustyrails/hooks/src/glue/loot.rs reads its added loot entries without their count key, so every added dungeon item comes out as a single item whatever count the entry asks for. Not claimed by this lane and not edited. Wanted: the count key honoured as in blood_rust's fixed hook (see target/fleet/slices/blood-magic-p10.md), then a loot scenario replayed. Unverified: the fault was read from code, not played.
