---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: hilltop chest loot test fails, tool pool rolls 2 instead of 1

cargo test: glue::worldgen::hilltop::tests::the_chest_has_dungeon_loot_twice_and_one_time_in_ten_a_tool (hilltop.rs:438) expects pools[1].rolls 1, but loot_table/chests/hilltop_stones.json has three pools with rolls 2, 2, 1. Decide from the original's Java which is right. It blocks this ticket's cargo test condition.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-crystal-sound.
