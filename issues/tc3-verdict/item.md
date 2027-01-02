---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:test-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: the last review: the fixes made since the whole-mod review, and a verdict

# thaumrust_3: the last review: the fixes made since the whole-mod review, and a verdict

The whole mod was compared with the original in the reviews tc3-recheck-a to -c2. Since then these tickets changed code: tc3-fix-golem, -metals, -crystals, -wizard, -ward, -loot, -draw, -small, -log, -melt.
Read each one's report (`issuectl show <slug>` is the conductor's: use target/fleet/progress/<slug>.md and the code itself), then the code each changed, against the original's Java (make java-show, a method at a time):
1. Does each do what the original does, on both sides (server and client), also after a reload, with several players, in creative and in survival?
2. Did a fix break something beside it? In particular glue/lying_item.rs (pickup delay set, then discarded: what if the discard is refused, or the item belongs to someone with a pickup owner), the owner-only pressure plate
   (golems, a gold key's guest, a plate without an owner), the wizard's refill, the weights of the injected loot, entities/shard_fade.
3. Every native hook checks its own namespace before acting.
Change nothing. Report each finding as a follow_up (real difference or fault only, with the Java line), and say in the first line of the summary: VERDICT pass, or VERDICT fail with what must be done first.

Acceptance
- [ ] The verdict and the findings.

owns: nothing

## Comments

### 2026-12-29T12:55:41Z · @test-smith

[test-smith] done: VERDICT pass: by reading, no fault found in the code of the ten fixes that must be corrected first. Two dungeon loot scenarios are out of date and fail by chance; several fixes have still not been seen in a game. Nothing was changed.
STATUS: done
TESTS: 0 added (the ticket changes nothing). cargo test of the logic crate passes; e2e-gen adds nothing new.
E2E: dry-run pass. No game was run in this review, and the hooks crate's own unit tests were not run (not among the ticket's checks).

COMPARED WITH THE JAVA:
- ward: BlockArcaneDoor:250-296 (door's owner and guests against the plate's owner; a pressed plate wins), ItemPortableHole:43-109 (count passes warded blocks while wards are off, the tunnel stops at a tile entity), BlockWoodenDevice:437-504. The owner-only plate: golems and other mobs never press it, a guest with an iron or gold key does, a plate without an owner is pressed by nobody.
- golem: EntityGolemBase:126-139 and 371-383. The golem is emptied and saved before it is discarded, so nothing drops twice.
- crystals: TileCrystalRenderer:20-99: seed, order of the draws, turns, sizes, colours, places all agree.
- loot: Config:2782-2820 for the dungeon's items, counts and weights; WorldGenMound:2501-2519 and WorldGenHilltopStones:79-85 for how often the dungeon list is used.
- log: RenderFrostShard:18-41 for alpha and sinking. A chunk that leaves unmarked is kept until it returns; the memory is cleared at server_stopped.
- metals: Config:2894-2911 (tin). Nugget from the ingot only where no other mod has one is the port's choice.
- draw: bolt duration 6 (ItemWandLightning:44); the icons' steps and rest size (RenderEventHandler:37-73, 142).

lying_item.rs: a refused discard puts the old delay back. The pickup owner (target) is not touched. The delay is changed only on an item that is about to go. An item that is already marked removed is refused, so nothing is taken twice. All seven callers take the item out before they use its stack, except the mirror to a loaded place, which removes its copy again when the discard is refused.
Wizard refill: used by several players and after a reload it holds together; the timer waits while anyone trades. Other professions are dropped.
Namespaces: I read every method of hooks/src/lib.rs and the guards of the hooks in the files the fixes changed that I opened; those check their own kind or block. I did not open each older glue function that lib.rs calls.

NOT VERIFIED:
- The 1.4.7 villager rule and the game's own chest weights (951, 76, 67, 95, 44, 62, 88) are not in assets/: they rest on the tickets and the agents' memory.
- Read only in the reports, not compared by me: the alembic's essentia box and its gui icon, the plate's item model, the bore head's first angle, the golem screens' colour, the shadow radii, and the loot files other than the dungeon's.
- tc3-fix-melt says a hungry chest or bore whose tick the engine rejects could leave an item that cannot be picked up. I did not confirm that in the engine. By reading, the block takes the item on its next tick if it still can, so it matters only if the block is gone or full.

UNTESTED IN A GAME, by the reports: the golem taken with the wand, the nugget scenarios, the melt fix, the frost shard's fade, the alembic's icon, the lightning wand's longer bolts. These follow_ups are already in the fix reports and are not repeated here.

## Resolution

### 2026-12-29T12:55:41Z · @conductor

VERDICT pass: by reading, no fault found in the code of the ten fixes that must be corrected first. Two dungeon loot scenarios are out of date and fail by chance; several fixes have still not been see
