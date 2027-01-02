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

# thaumrust_3: transmutation research and crucible recipes must use glue::smelting_bonus::metal_found

TRANSTIN, TRANSSILVER and TRANSLEAD and their crucible recipes exist only when the metal is there (Config:2894-3055). No caller exists yet: glue/research.rs has none, and there are no recipe/crucible files. The recipe files can use the condition neoforge:not of neoforge:tag_empty on c:ingots/<metal>.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-wire-2.
