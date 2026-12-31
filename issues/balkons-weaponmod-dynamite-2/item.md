---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-dynamite
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-melee-2', '@balkons-weaponmod-guns', '@balkons-weaponmod-dynamite', '@balkons-weaponmod-contracts-23', '@balkons-weaponmod-contracts-24', '@balkons-weaponmod-contracts-5', '@balkons-weaponmod-contracts-6', '@balkons-weaponmod-contracts-25', '@balkons-weaponmod-contracts-26']
closed: 2026-12-30
closed_by: conductor
---

# ferris_weaponry: Dynamite in the hand, and the fire rod

Dynamite: lit and fuse on the player's stack, inventory_tick counts down with smoke, out at 5 ticks left with a fizz and nothing lost, throw_dynamite with the fuse left; out when it leaves the inventory; the countdown must not restart the hand's animation. Fire rod: 12 to 14 seconds of fire on a hit (players too), tip flame and smoke in the hand, not with the head in water. Done: the items' scenarios and the entity dynamite's pass.

Size: ~110k tokens.
Covers: dynamite, fire_rod
Read first: spec Dynamite in the hand, Fire rod, Dynamite entity, Item sounds
Java: WM_ItemDynamite#throwDynamite, WM_ItemFireRod#a
Files: mods/balkons_weaponmod/hooks/src/items/dynamite.rs, mods/balkons_weaponmod/hooks/src/items/fire_rod.rs

## Comments

### 2026-12-30T09:19:29Z · @hook-engineer

[hook-engineer] done: Dynamite in the hand and the fire rod are written; nothing was played. Already there: the thrown dynamite entity (entities/dynamite.rs: fuse, bounce, water, blast through blast::setting), the domain rules (click_dynamite, burn_in_hand, fire_rod_burn_ticks, the tip angle) and the fire rod's block and wear components. Added: the item halves, their forwarding in lib.rs, and one shared helper.
Files: mods/balkons_weaponmod/hooks/src/items/dynamite.rs, mods/balkons_weaponmod/hooks/src/items/fire_rod.rs, mods/balkons_weaponmod/hooks/src/items/melee.rs, mods/balkons_weaponmod/hooks/src/items/guns.rs, mods/balkons_weaponmod/hooks/src/lib.rs
HOOKS. Dynamite: use_item lights or throws; inventory_tick burns, smokes and fizzles out; should_cause_reequip_animation keeps the hand still when only the fuse mark changes; server_tick puts out fuses no longer in the inventory; server_stopped clears. Fire rod: hurt_enemy lights mobs; living_damage_post notes a struck player and server_tick lights them; inventory_tick makes the tip's flame and smoke (main hand, eyes out of water).
SHARED CODE TOUCHED. melee.rs: the 'was this a player's direct hit on a player' check is now player_struck, used by the melee push and the fire rod. guns.rs: slot_of and play are pub(super). No JSON changed.
DECISION: the stack carries only a random mark (custom_data 'fuse'), written once when lit; the ticks left are in server memory by player and mark. So the stack does not change each tick, another player cannot use the fuse, and a stack not seen in its owner's inventory for more than 2 server ticks is out. The mark is removed at the next inventory tick after it returns; until then such sticks do not merge with plain ones in a chest.
DECISION: a fuse is out after a relog, a restart or the owner's death. A lit stack on the cursor for more than 2 ticks is out too. A lit stack split in two shares one fuse, which counts once a tick.
DECISION: the entity is spawned before the stick is taken. If it cannot be spawned nothing is taken and the fuse burns on; if the stack cannot be written the entity is discarded. Always taken from the clicked stack, so the 'first matching stack' fallback is never needed. None in creative.
DECISION: no arm swing on either click, as the original's item code triggers none; the hand still dips when the count drops.
DECISION: smoke is 1 block ahead, 23 degrees right, at eye height, for a lit stack in any slot, also on the tick it goes out (from the Java, read by a leaf). Particles are sent by the server, so others see them.
DECISION: fire only ever lengthens an existing fire. Rain and water put the target out as vanilla does.
CAPS: at most 256 struck players a tick wait to be lit. There is no cap on the number of thrown dynamites: each lives at most 69 ticks lit or 800 as a dud, one is thrown per two clicks. Not measured with many at once.
CHECKS: clippy clean, contract-check and check-mods pass. No game run, no native build, no agent-gate, no tests written. rustfmt was run on fire_rod.rs after the last clippy (layout only).
UNPROVEN UNTIL PLAYED, play first: 'the first right-click lights dynamite and the second throws one', 'dynamite is thrown with the fuse that is left', 'dynamite lit and kept in the hand goes out', 'lit dynamite burns on in another hotbar slot', 'lit dynamite put into a chest is out', 'dynamite thrown in creative is not used up', 'with the dynamite setting off dynamite is not thrown', 'a fire rod hits for 1, sets the target alight for 12 to 14 seconds and breaks', 'a fire rod in the hand gives off flames and smokes', 'a fire rod gives off nothing under water'. No listed scenario has been seen for: a player struck by the fire rod, the hand's animation while lit, a second lit stack, the off hand.
LEFTOVER PROCESS: one of my shell commands had a bare 'python -' that hung; it was moved to the background and left alone, as processes may not be stopped. It holds no files or locks that I know of and can be closed.

## Resolution

### 2026-12-30T09:19:29Z · @conductor

Dynamite in the hand and the fire rod are written; nothing was played. Already there: the thrown dynamite entity (entities/dynamite.rs: fuse, bounce, water, blast through blast::setting), the domain r
