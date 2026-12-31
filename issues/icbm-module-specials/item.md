---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-5-extract
labels:
- key:missiles-items-specials
- mod:icbm
- role:content-author
- step:5
- ticket
blocked_by: ['@icbm-22-kind', '@icbm-contracts-missiles', '@icbm-contracts-missiles-2']
---

# rustbm: Module, specials, rocket launcher and defuser content (gen_missiles.py)

Content for the module (meta 0), four specials (meta 1..4), rocket launcher (25.0 V, 100000.0 J) and defuser (20.0 V, 80000.0 J, icon 5). Done: make contract-check clean for these seven; their level 1 and 2 scenarios pass.

Size: ~120k tokens.
Covers: missile_module, anti_ballistic_missile, cluster_missile, nuclear_cluster_missile, homing_missile, rocket_launcher, defuser
Read first: spec Missiles: module, special items, Missiles: rocket launcher, Missiles: defuser
Java: ItTeBieDaoDan#d, ItTeBieDaoDan#a, ItFaSheQi#a, ItJieJa#onLeftClickEntity
Files: mods/icbm/gen_missiles.py
