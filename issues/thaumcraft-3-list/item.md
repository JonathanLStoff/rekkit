---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: list the crucible in HOLDERS of glue/commands.rs for `aspect get|set`

commands.rs is not in this ticket's files. Same need as thaumcraft-3-crucible-14. Add a CrucibleHolder: get = crucible::get(game, pos).map(|c| c.aspects().amount(aspect)), set = crucible::set_aspect(game, pos, aspect, amount), and the line (tc::crucible::BLOCK, &CrucibleHolder) with the array length 2. Until then the crucible scenarios that read aspects cannot run.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket be1-crucible-melt.
