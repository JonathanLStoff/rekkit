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

# thaumrust_3: work out a research table's bonuses again after every press

Owner: hook-engineer. Severity: low. Port: mods/thaumrust_3/hooks/src/glue/blocks/research_table.rs:102-112 reuses the last offer while the seven stacks are equal. Java: TileResearchTable#startResearch:116-134 always ends in d(), which sets recalc (110-114), so aspects and bonuses are worked out again on the next tick. A press that changes no stack (no success, no failed count, no loss) therefore keeps old weather, light and creature bonuses in the port. Fix: remove the table's entry from WORKED after a press that did something, as use_item_on:287-290 does on opening.

## Resolution

### 2026-12-28T21:24:00Z · @conductor

In tc3-notes-tint / tc3-jar-weather.
