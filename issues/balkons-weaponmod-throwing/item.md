---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-thrown
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-melee-2', '@balkons-weaponmod-guns', '@balkons-weaponmod-thrown', '@balkons-weaponmod-contracts-7', '@balkons-weaponmod-contracts-8', '@balkons-weaponmod-contracts-15', '@balkons-weaponmod-contracts-16', '@balkons-weaponmod-contracts-25', '@balkons-weaponmod-contracts-26', '@balkons-weaponmod-contracts-23', '@balkons-weaponmod-contracts-24', '@balkons-weaponmod-contracts-3', '@balkons-weaponmod-contracts-4']
closed: 2026-12-30
closed_by: conductor
---

# ferris_weaponry: Throwing the spear, knife and javelin

Right-click throws the spear or knife stack through throw_spear and throw_knife of the entities' thrown.rs; with the setting off it blocks (blocks_attacks put on the stack's use, or the halved damage by hand). Javelin: draw, release, critical rule, throw_javelin; uses one in creative too. Done: the scenarios of the covered ids pass.

Size: ~130k tokens.
Covers: spears, knives, javelins, javelin, wooden_spear, stone_spear, iron_spear, diamond_spear, golden_spear, wooden_knife, stone_knife, iron_knife, diamond_knife, golden_knife
Read first: spec Throwing spears, knives and javelins, Thrown javelin entity, Melee: hits, wear and blocking
Java: WM_ItemJavelin#a
Files: mods/balkons_weaponmod/hooks/src/items/thrown.rs

## Comments

### 2026-12-30T08:52:43Z · @hook-engineer

[hook-engineer] done: The throw code already existed in hooks/src/entities/thrown.rs (from entities-thrown) and was registered. This slice checked it against the engine and fixed what was wrong: can-throw-spear/can-throw-knife now switch between throwing and blocking live, with no world reload, and the javelin is taken from the hand that drew it instead of the first stack in the inventory. The draw and critical rule now comes from the domain crate. Clippy, contract-check and check-mods pass; nothing was played.
Files: mods/balkons_weaponmod/hooks/src/entities/thrown.rs, mods/balkons_weaponmod/hooks/src/items/melee.rs
HOOKS. Spear and knife (ItemPart Weapon): use_item throws the stack at once when the family and its can-throw setting are on; can_perform_action denies shield_block unless throwing is off and the family is on. melee::modify_default_components now always puts the half-damage blocks_attacks component on spears and knives, so the denial is the live switch; the old use_duration/use_animation overrides are gone because the component gives both. Javelin (ItemPart Drawn): use_duration, use_animation_v2 (bow), release_using -> domain draw::javelin. Flight, hits, wear, sticking, pick-up and the 5-tick no-hit-on-thrower rule: entities/projectile.rs, unchanged. DRAWN BY: Planes::spear() with entity/spear.png for spear and javelin (all materials, as the original), Planes::knife() with entity/knife.png, spinning -70 degrees a tick; no missing texture. DECISIONS: (1) code stays in entities/thrown.rs, where it was already registered, not moved to items/thrown.rs. (2) No inventory fallback for the javelin: the engine only releases an item still in the hand, so the hand always has one. (3) The thrown javelin keeps the hand stack's components (a custom name). (4) A player's stuck weapon vanishes after 200 ticks (10 seconds), as spec line 323 says: this is the original's item loss, left as is. UNPROVEN UNTIL PLAYED, play first: 'with can-throw-spear off a raised spear halves a blow', 'with can-throw-knife off a raised knife halves a blow', 'with can-throw-spear off no spear is thrown', 'iron knife is thrown by one click', 'a drawn javelin is thrown and one is used', 'a javelin thrown in creative is used up too', 'a javelin thrown while falling is critical', 'a stuck javelin is picked up after a chunk reload'. No scenario covers an enchanted or worn spear coming back with its data. LIMIT: a client on a dedicated server predicts throw or block from its own config file; the server decides. agent-gate was not run, as told.

## Resolution

### 2026-12-30T08:52:43Z · @conductor

The throw code already existed in hooks/src/entities/thrown.rs (from entities-thrown) and was registered. This slice checked it against the engine and fixed what was wrong: can-throw-spear/can-throw-k
