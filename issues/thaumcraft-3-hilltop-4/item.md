---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: hilltop chest loot unit test fails

glue::worldgen::hilltop::tests::the_chest_has_dungeon_loot_twice_and_one_time_in_ten_a_tool panics at mods/thaumrust_3/hooks/src/glue/worldgen/hilltop.rs:438 (left Number(2), right 1). It fails in the hooks crate's cargo test; make agent-gate passes all the same. Cause not looked into.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-crystal-sound.
