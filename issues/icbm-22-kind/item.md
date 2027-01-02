---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-5-extract
labels:
- key:missiles-items-kinds
- mod:icbm
- role:content-author
- step:5
- ticket
blocked_by: ['@icbm-explosive-registry', '@icbm-contracts-missiles', '@icbm-contracts-missiles-2']
---

# rustbm: 22 kind missile items and their textures (gen_missiles.py)

Write the content for the 22 kind items (meta, name from ZhaPin kind, stack 1, icon 32, models and texture per kind, item scale by tier) into mods/icbm/content/. Done: make contract-check clean for the 22 kinds; their level 1 and 2 scenarios pass.

Size: ~140k tokens.
Covers: condensed_missile, shrapnel_missile, incendiary_missile, chemical_missile, anvil_missile, repulsive_missile, attractive_missile, fragmentation_missile, contagious_missile, sonic_missile, breaching_missile, rejuvenation_missile, thermobaric_missile, nuclear_missile, emp_missile, exothermic_missile, endothermic_missile, anti_gravitational_missile, ender_missile, hypersonic_missile, antimatter_missile, red_matter_missile
Read first: spec Missiles: kind missile items, Missiles: rendering
Java: ItDaoDan#a, ItDaoDan#d, RDaoDan#a, RItDaoDan#renderItem
Files: mods/icbm/gen_missiles.py
