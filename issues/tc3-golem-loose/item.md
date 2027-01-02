---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: golem animation, chest lid, magic items, fez test

Open ends the other tickets left; each one's detail is in issues/<name>/item.md. Some may be done already: check first, with one search each.
- a golem closing a chest shuts the lid for a player who has it open (thaumcraft-3-golem-29)
- golem fez range test fails now and then (thaumcraft-3-golem-30)
- golem action animation (startActionTimer) is not shown (thaumcraft-3-golem-31)
- the wood golem does not gather magic items (EntitySpecialItem) (thaumcraft-3-wood-2)
- compare tc::marker::nearest_water with AIGotoWater#findPossibleWater (thaumcraft-3-compare-2)
The original's Java decides what is right.
Done: every line is true or answered in your report; cargo test --locked passes in both crates; `make check-mods MOD=thaumrust_3` passes.

## Comments

### 2026-12-28T18:27:45Z · @hook-engineer

[hook-engineer] done: Chest lids count players and other golems, golems show their arm motions, the wood golem gathers magic items; the water search matches the Java and the fez test no longer exists. Unit tests and checks pass; not seen in play.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/lid.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/gather.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/provide.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/supply.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/essence.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/harvest.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/guard.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/darts.rs, mods/thaumrust_3/hooks/src/glue/entities/special_items.rs, mods/thaumrust_3/hooks/src/lib.rs
STATUS: done
HOOKS:
- golem-29 (chest lid): new golems/lid.rs replaces four copies of move_lid. The block event now carries the players from BlockEntityRef::viewers plus the golems holding the chest open. The open/close sound plays only when nobody else has it open. entity_leave_level -> lid::left forgets a golem that is gone.
- golem-30 (fez test): the_fez_widens_its_range_to_twelve_blocks no longer exists. gather.rs now has spectacles_widen_its_range_to_twelve_blocks, which uses only a local GolemState and no shared state, so it cannot fail by chance. The old failure was not reproduced; another ticket's edit in between is the likely cause, not a proven one. The Java widens the range for decoration 'G' (AIGotoItemEntity:30).
- golem-31 (animation): the renderer already had the motions but only Heal was ever started. Motion::Act now starts after a harvest (AIHarvestCrop:172) and on the iron guardian's blow (AIAttackOnCollide:62-66; this replaces the engine's main-hand swing, as the guardian is taken to hold nothing). Motion::LeftArm starts on a dart shot (EntityGolemWarrior:246, replaces the off-hand swing).
- wood-2 (magic items): special_items::stack and set_stack are new; gather.rs uses them to find and take magic and following items, in part or whole. There is no delay check for them because nothing in the Java ever sets delayBeforeCanPickup.
- compare-2 (water): tc::marker::nearest_water and walk_range match AIGotoWater#findPossibleWater:70-96: range 20, or 32 with perception, times 1.2 in whole blocks with spectacles (24/38); colour equal or golem colour -1; marker measured to its middle, water to its corner; the first of equals wins. No change.
TESTS: cargo test --locked: hooks 502 passed, mod crate 1011 passed. Only the golem count of lid.rs has new unit tests; the lid with a real player, the arm motions and the magic item pickup were not run in the game.
GAPS: none in horizon
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass

## Resolution

### 2026-12-28T18:27:45Z · @conductor

Chest lids count players and other golems, golems show their arm motions, the wood golem gathers magic items; the water search matches the Java and the fez test no longer exists. Unit tests and checks
