---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-warhammer
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-melee-2', '@balkons-weaponmod-dynamite', '@balkons-weaponmod-contracts-13', '@balkons-weaponmod-contracts-14']
closed: 2026-12-30
closed_by: conductor
---

# ferris_weaponry: Warhammer smash

Hold as a bow (72000 ticks), release_using at 25 ticks or more, not in water: swing, blast.rs with no block damage around the player who made it (never hurt by it), 4 durability, then 600 ticks in which that player cannot raise any warhammer, kept per player on the server. Done: the warhammers' scenarios pass.

Size: ~100k tokens.
Covers: warhammers, wooden_warhammer, stone_warhammer, iron_warhammer, diamond_warhammer, golden_warhammer
Read first: spec Warhammer smash, Mod explosion, Melee: mining
Java: WM_ItemWarhammer#superSmash
Files: mods/balkons_weaponmod/hooks/src/items/warhammer.rs

## Comments

### 2026-12-30T08:59:59Z · @hook-engineer

[hook-engineer] done: Warhammer smash written: held like a bow, let go after 25 ticks out of water it swings, blasts for half the hit damage without breaking blocks or hurting its player, wears 4, then rests that player for 600 ticks. Clippy, contract-check and check-mods pass; not yet played in the game.
Files: mods/balkons_weaponmod/hooks/src/items/warhammer.rs, mods/balkons_weaponmod/hooks/src/lib.rs
HOOKS: use_duration (72000) and use_animation_v2 (bow) on the five warhammers; release_using (server) smashes through the domain's SmashRest::release, entities/blast.rs (blocks never broken), LivingRef::swing and hurt_and_break; living_entity_use_item_start returns Cancel on both sides while the player rests. Ordinary hits, mining wear and mining speed stay with melee.rs and the item JSON, unchanged. DECISIONS: (1) the rest is saved on the player as the game time it ends at (attachment smash_rests_until, synced, kept on death), at most 600 ticks; on a server that keeps running it also passes while the player is away, like the original's real time. (2) The centre is 0.12 below the eyes (the original client's height, about 1.5 above the feet). (3) No wear in creative, the smash and the rest still apply there. (4) The release event names no hand: the main hand is taken when it holds the same item, else the off hand. (5) Too short, or in water: no wear, no rest. UNPROVEN until played, in this order: 'iron warhammer smashes after 25 ticks of hold, not after 20, and wears 4'; 'after a smash no warhammer smashes for 600 ticks'; 'a warhammer smash hurts all around, spares its player and breaks no glass'; 'a warhammer does not smash in water'; the five 'smashes with a power of N'; 'a warhammer smash throws a pig away'; 'with the warhammer setting off no warhammer smashes'. No scenario covers: the rest after leaving and coming back or after death, a second player being free, and a smash from the off hand. make agent-gate not run, as the lead asked.

## Resolution

### 2026-12-30T08:59:59Z · @conductor

Warhammer smash written: held like a bow, let go after 25 ticks out of water it swings, blasts for half the hit damage without breaking blocks or hurting its player, wears 4, then rests that player fo
