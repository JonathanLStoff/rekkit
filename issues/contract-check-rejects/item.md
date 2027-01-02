---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# contract-check rejects block models whose parent is minecraft:block/block (crucible, arcane_alembic, infernal_furnace)

They are reported as 'a vanilla or unknown model', though crucible.json has its own elements. Either the check should accept that parent or those models should drop it and carry their own display, as arcane_bore and these two now do.
