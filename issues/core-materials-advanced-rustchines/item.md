---
created: 2027-01-02
updated: 2027-01-02
type: bug
status: open
priority: high
epic: advanced-machines
labels:
- mod:advanced_rustchines
- ticket
- role:content-author
- step:4
- fix-first
---

# advanced_rustchines: use the shared ores and ingots of Rekkit Core

## Description

Ores, ingots, dusts, gears and the like that another mod could want belong in `mods/rekkit_materials` (Rekkit Core), once. This mod still has its own. It was released, so the old items stay, hidden, with a recipe that turns each into the core's: Horizon cannot rename an item in a player's world.

Do:
1. `python scripts/qa/use_core.py advanced_rustchines --keep-old`
2. Change each line it prints as "by hand" so the code names the core's item. Code that read the mod's own item in a player's inventory or a machine takes both while the old one exists.
3. `python scripts/crack_checks.py advanced_rustchines` and `make contract-check MOD=advanced_rustchines`.

Acceptance: no "belongs in the core" left for this mod, contract-check finds nothing new, and a game with it and rekkit_materials (`scripts/qa/native_build.sh advanced_rustchines` adds it) plays this mod's scenarios with no new failure and no recipe warning in its log.
