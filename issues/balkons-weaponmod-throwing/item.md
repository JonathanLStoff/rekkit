---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-thrown
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-melee-2', '@balkons-weaponmod-guns', '@balkons-weaponmod-thrown', '@balkons-weaponmod-contracts-7', '@balkons-weaponmod-contracts-8', '@balkons-weaponmod-contracts-15', '@balkons-weaponmod-contracts-16', '@balkons-weaponmod-contracts-25', '@balkons-weaponmod-contracts-26', '@balkons-weaponmod-contracts-23', '@balkons-weaponmod-contracts-24', '@balkons-weaponmod-contracts-3', '@balkons-weaponmod-contracts-4']
---

# balkons_weaponmod: Throwing the spear, knife and javelin

Right-click throws the spear or knife stack through throw_spear and throw_knife of the entities' thrown.rs; with the setting off it blocks (blocks_attacks put on the stack's use, or the halved damage by hand). Javelin: draw, release, critical rule, throw_javelin; uses one in creative too. Done: the scenarios of the covered ids pass.

Size: ~130k tokens.
Covers: spears, knives, javelins, javelin, wooden_spear, stone_spear, iron_spear, diamond_spear, golden_spear, wooden_knife, stone_knife, iron_knife, diamond_knife, golden_knife
Read first: spec Throwing spears, knives and javelins, Thrown javelin entity, Melee: hits, wear and blocking
Java: WM_ItemJavelin#a
Files: mods/balkons_weaponmod/hooks/src/items/thrown.rs
