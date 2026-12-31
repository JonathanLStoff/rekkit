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
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: summoned fire bats hit for their player, a flux wisp calls when it comes, golems replant other mods' crops

# thaumrust_3: summoned fire bats hit for their player, a flux wisp calls when it comes, golems replant other mods' crops

1. EntityFireBat:235-237 sets recentlyHit to 60 on the target at each attack of a summoned bat, so what they kill leaves experience and player-only drops. firebat.rs:578-633 does not;
   guard.rs:274 count_as_a_players does the same for the Visor: share it. Scenario: a mob killed only by summoned bats leaves experience.
2. AuraManager:874 calls wisp.aO(), which is playLivingSound (vanilla's spawn egg and ItemGolemPlacer:192 call it the same way): a wisp of a flux event makes its living sound as it appears
   (wisp.rs:224-233 plays nothing). Look whether placing a golem does too, if that golem has a living sound.
3. AIHarvestCrop:123-147 replants any seed that is an IPlantable; harvest.rs:82-94 knows a list of vanilla crops. If the engine tells which block an item places, replant any crop
   (a block with an age property) with the seed among its own drops that places it; else leave the list and say so.

Acceptance
- [ ] 1 and 2 as the original; 3 done or explained.
- [ ] Each change has a unit or hook test; the contract scenarios named or needed are written or corrected in planning/mods/thaumrust_3.contract/<name>.json.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/hooks/src/glue/entities, mods/thaumrust_3/hooks/src/glue/aura, mods/thaumrust_3/hooks/tests, planning/mods/thaumrust_3.contract/firebat.json, planning/mods/thaumrust_3.contract/wisp.json, planning/mods/thaumrust_3.contract/straw_golem.json

## Comments

### 2026-12-29T07:43:05Z · @hook-engineer

[hook-engineer] done: A summoned fire bat's attacks count as a player's (code shared with the Visor), a flux event's wisp and a newly placed golem make their living sound, and golems replant any crop with an age from the drop that places it. The gate passes; the new firebat scenario has not been played in the game yet.
Files: mods/thaumrust_3/hooks/src/glue/entities/credit.rs, mods/thaumrust_3/hooks/src/glue/entities/voice.rs, mods/thaumrust_3/hooks/src/glue/entities/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/guard.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/harvest.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/firebat.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/wisp.rs, planning/mods/thaumrust_3.contract/firebat.json
STATUS: done
HOOKS: general_entity_tick (firebat) -> attack -> a summoned bat marks its target as hit by a player for 60 ticks before every attack (EntityFireBat:235-237), through credit::count_as_a_players, which guard.rs now uses for the Visor too. The original names no player; today's player-only loot needs one, so the bat's is the nearest online player in its level (experience comes without one). | flux event -> wisp::spawn_wisp -> voice::call plays thaumrust_3:wisplive at 0.25. | placer item use -> body::spawn_golem -> voice::call (ItemGolemPlacer:192 calls aO for every golem): wood, clay, stone, both advanced, straw and the iron guardian have a living sound, tallow has none. | straw golem tick -> harvest -> the seed is the drop whose Host::item_block is the harvested block, if that block has an age property; the list of vanilla crops is gone.
TESTS: unit tests in credit.rs (what is written on the mob), voice.rs (sound and volume equal each entity_type file) and harvest.rs (which drop is a seed). They cover the rules, not the calls into the game: no test hears the sound or watches a bat's kill. New contract scenario in firebat.json: a cow killed only by summoned bats leaves experience, one killed by wild bats none. It was written but NOT played here. wisp.json and straw_golem.json are unchanged: planning/harness.md lists no step that hears a sound; vanilla replanting already has a scenario in straw_golem.json (not played after this change), and another mod's crop needs a second mod in the harness.
GAPS: none in horizon; it has no call for Mob.playAmbientSound, so voice.rs repeats the sound and volume of the entity_type files and a test keeps them equal.
CHECK: make check-mods MOD=thaumrust_3 pass (before a last Rust-only borrow fix); make agent-gate MOD=thaumrust_3 pass (after it)

## Resolution

### 2026-12-29T07:43:05Z · @conductor

A summoned fire bat's attacks count as a player's (code shared with the Visor), a flux event's wisp and a newly placed golem make their living sound, and golems replant any crop with an age from the d
