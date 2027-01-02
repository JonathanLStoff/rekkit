---
created: 2027-01-02
updated: 2027-01-02
type: bug
status: open
priority: high
epic: industrialcraft-2
labels:
- mod:inrustrialcraft_2
- ticket
- role:content-author
- step:4
- fix-first
---

# inrustrialcraft_2: use the shared ores and ingots of Rekkit Core

## Description

Ores, ingots, dusts, gears and the like that another mod could want belong in `mods/rekkit_materials` (Rekkit Core), once. This mod still has its own. It was released, so the old items stay, hidden, with a recipe that turns each into the core's: Horizon cannot rename an item in a player's world.

Do:
1. `python scripts/qa/use_core.py inrustrialcraft_2 --keep-old`
2. Change each line it prints as "by hand" so the code names the core's item. Code that read the mod's own item in a player's inventory or a machine takes both while the old one exists.
3. `python scripts/crack_checks.py inrustrialcraft_2` and `make contract-check MOD=inrustrialcraft_2`.

Acceptance: no "belongs in the core" left for this mod, contract-check finds nothing new, and a game with it and rekkit_materials (`scripts/qa/native_build.sh inrustrialcraft_2` adds it) plays this mod's scenarios with no new failure and no recipe warning in its log.
