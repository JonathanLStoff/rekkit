---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: Virus spread gate uses no region flags (ModFlags shiBaoHu QUAN_BU)

mods/icbm/hooks/src/glue/effects.rs:16-18 sets UNPROTECTED=false, so the spread ignores minecart/missile/grenade/explosive and global ban flags. Needs the flag store the hooks do not keep yet.
