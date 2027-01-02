---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: thaumcraft-3-8
labels:
- step:8
---

# thaumrust_3: expectations of the harness to put right after the first run

For the test-smith at step 8, from target/mound/firstrun2-summary.json (57 of 84 blocks and 163 of 166 creative items passed, 143 log and step errors):
- infused stones, amber_bearing_stone and the leaves: the harness expects the block itself (the silk touch entry of the loot table) though it breaks with a plain pickaxe.
- general entities (the golems) have no vanilla attributes: armor and step_height cannot be read; check them another way or drop them from the contracts.
- alumentum, frost_shard, golem_dart: gone 10 ticks after /summon (they hit the ground at once?); hostile mobs vanished in Peaceful (put right: difficulty easy for stage 11).
- 4_gui_none on alembic and crucible opened the screen of the tallow golem the harness itself had placed there; the table had become an arcane worktable. Both are right.
- 3_select_trigger cannot select an item with custom_data components.
- gamerule names were old (advance_time, spawn_mobs: put right), so the late pictures were dark; the chat covers half of each picture.
