---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-muskets-b
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (B): muskets, their parts and reloading

Write balkons_weaponmod.contract_b/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. Write the item's fields (sprite, max_stack, durability, use, held) from the spec too. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Timings from 'Reloading' with a few ticks of room. The round is still there after the reload and gone after the shot. Spread: several shots at a wall, at once and after 20 ticks. The bullet entity is in musket_bullet.json. reloading.json holds what all five guns share. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~140k tokens.
Covers: musket, musket_bayonet, musket_barrel, musket_round, gun_stock, reloading
Read first: spec Reloading, Guns: musket, bayonet, blunderbuss, Melee: hits, wear and blocking
Files: planning/mods/balkons_weaponmod.contract_b/musket.json, planning/mods/balkons_weaponmod.contract_b/musket_bayonet.json, planning/mods/balkons_weaponmod.contract_b/musket_barrel.json, planning/mods/balkons_weaponmod.contract_b/musket_round.json, planning/mods/balkons_weaponmod.contract_b/gun_stock.json, planning/mods/balkons_weaponmod.contract_b/reloading.json

## Comments

### 2026-12-30T03:43:13Z · @test-smith

[test-smith] done: Writer B contracts for musket (15 scenarios), musket_bayonet (8), musket_barrel (2), musket_round (6), gun_stock (2) and reloading (10): 43 scenarios, every outline attribute covered at its level. Shape checked only; no scenario has been played.
Files: planning/mods/balkons_weaponmod.contract_b/musket.json, planning/mods/balkons_weaponmod.contract_b/musket_bayonet.json, planning/mods/balkons_weaponmod.contract_b/musket_barrel.json, planning/mods/balkons_weaponmod.contract_b/musket_round.json, planning/mods/balkons_weaponmod.contract_b/gun_stock.json, planning/mods/balkons_weaponmod.contract_b/reloading.json
INDEPENDENCE: writer A's folder, reports, progress and scratch were not opened, listed or searched.
FROM THE JAVA: musket row MUSKET: damage 1, push 0, speed 1, wear 0 a hit and 0 a block, durability uses x 1. Bayonet row KNIFE: damage 7, push 0.2 (and 0.4 up), speed 1.5 on every block including cobweb, wear 1 a hit and 2 a block, durability doubled after the knife's half. RELOAD: 2 steps of 20 ticks; every click while reloading checks for ammunition (none: click sound, back to the start), click 2 plays the hat, click 3 swings, clicks and marks it loaded; the button is still held as a block (half damage) until let go, and that release does not fire. Letting go inside a step starts over. Next click aims (bow pose, no block), its release fires at any aim time. The round is taken at the release; none left: load gone, no shot, sound, kick or wear; creative skips both checks. SHOT: 4 wear; damage + 4 <= 250 gives sounds, kick, smoke and an unloaded gun; past 250 the bullet flies but nothing else and the gun breaks. Bullet speed 5, deviation 0.0075 x 1 / f per axis, f = min((t^2 + 2t) / 3, 1) / 3 + 0.02. KICK: 0.1 back and 15 degrees up, sneaking 0.05 and 7.5. LOAD KEPT in a static map keyed by the stack object, the length of a use in one field per item: lost on a relog and on any copied stack. Icons 21, 22, 23, 24, 6; no other icon while loading or loaded. RECIPES: bayonet = musket, iron knife; musket = barrel over stock; barrel = iron, iron, flint and steel, iron under the last; 8 rounds = iron, gunpowder, paper down; stock = stick, stick, any planks. DISPENSER: only the round is named: speed 5, deviation 3, no upward part. SETTINGS: musket for musket, barrel, round; musket and knife for the bayonet; musket or blunderbuss for the stock.
FROM MEMORY (vanilla 1.2.5, not in the tree): iron's 250 uses; an item breaks when its wear PASSES the maximum; the bare hand's push 0.4; a block halves damage; floor friction 0.546 (0.1 of push goes 0.22 blocks); the table offers nothing for these classes (the Java gives them iron's enchantability); an unhandled dispenser item drops; planks of any kind; a held button clicks again as soon as a use has ended and 4 ticks have passed since the last click; slot changes end a use without the release call; picking up a worn stack copies it.
SIDES TAKEN: (1) load on the stack survives relog, chest, chunk reload and a throw-and-pick-up: policy rule 1 and the spec's fix; the original loses it. (2) 'to exactly 250' (musket only) follows 1.2.5's break rule as B's flails do; vanilla now breaks at 250. (3) items of a family that is off stay but do not work: 'Settings in the port'. (4) no enchantable component: the spec's proposal.
SPEC LINES OWED: line 545 'about 48 ticks ... crossbow about 24, blowgun about 14 (vanilla waits 4 ticks)': the 4 ticks run during the step, so about 41, 21 and 11 (from memory of vanilla; the scenarios accept 41 to 60). Line 546 'Letting go in the middle of a step starts the reload over' leaves out that a reload broken off without a release (between two steps, or by changing the slot) is kept and goes on, and that a gun just loaded whose slot is changed before the button is let go loses its load at the next click, which then does nothing. Section 2.10 'right-click fires when loaded': the release fires. Guns, Muzzle: smoke and flame use the view after the kick, not before.
FOR A LATER GUN TICKET: reloading.json is the group file and is tested on the musket only. Do not rewrite its rules; its generator is target/fleet/scratch/balkons-weaponmod-contracts-20/gen.py: its helpers hand(), rounds(), RELOAD, HALF, shoot() and ball() can be copied; the ammunition (RO), the bullet entity (BALL) and the hold times are constants there and must be changed. In the gun's own file repeat only: its steps and time (one step: HALF must end inside it), wear, kick, spread, icons, and one 'keeps its load after a relog'. HALF for the blowgun is at most 6 ticks.
NOT TESTED: sounds (no audio), smoke and flame, the empty click, the hat, the arm swing, Infinity, a reload kept across a slot change, wear in creative, a loaded musket made into a bayonet one.
CHECK: contract_check.py on a scratch copy; covers, levels, sprite, stack, durability, floor area, saved names and whole tp numbers by report.py. The brief's cargo and e2e commands were not run (the lead's order).

## Resolution

### 2026-12-30T03:43:13Z · @conductor

Writer B contracts for musket (15 scenarios), musket_bayonet (8), musket_barrel (2), musket_round (6), gun_stock (2) and reloading (10): 43 scenarios, every outline attribute covered at its level. Sha
