---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-8
---

# harness: remove the mobs a trigger item made before the GUI and break stages

Stage 3 uses tallow_golem_worker on arcane_alembic and crucible and the golem stays in front of the block. 4_gui_none then opens the golem's screen, and 7_break_block hits the golem for 600 ticks. Kill entities other than players after 3_use_item_on, then run the alembic again: it should break in about 21 ticks as the crucible does. If it still does not, reopen point 3 of tc3-first-run.
