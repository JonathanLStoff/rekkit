---
created: 2027-01-02
updated: 2027-01-02
type: bug
status: open
priority: high
epic: thaumcraft-4
labels:
- mod:thaumrust_4
- ticket
- role:content-author
- step:4
- fix-first
---

# thaumrust_4: use the shared ores and ingots of Rekkit Core

## Description

Ores, ingots, dusts, gears and the like that another mod could want belong in `mods/rekkit_materials` (Rekkit Core), once. This mod still has its own. It was never released to players, so its old items are deleted.

Do:
1. `python scripts/qa/use_core.py thaumrust_4`
2. Change each line it prints as "by hand" so the code names the core's item. Code that read the mod's own item in a player's inventory or a machine takes both while the old one exists.
3. `python scripts/crack_checks.py thaumrust_4` and `make contract-check MOD=thaumrust_4`.

Acceptance: no "belongs in the core" left for this mod, contract-check finds nothing new, and a game with it and rekkit_materials (`scripts/qa/native_build.sh thaumrust_4` adds it) plays this mod's scenarios with no new failure and no recipe warning in its log.
