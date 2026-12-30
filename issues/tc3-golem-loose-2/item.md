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
blocked_by: ['@tc3-golem-wand']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: golem owner as UUID, raised arms, cracks, no pause after a walk

Golem leftovers, all in `mods/thaumrust_3/hooks/src/glue/entities/golems/`:

1. **Owner given as a UUID.** `body.rs` `take_over` reads `Owner` only as a string, so after `data modify entity .. Owner set value [I;0,0,0,1]` `look()` keeps the old owner and `show_keys` writes its name back. Turn a four-int `Owner` into the name of the online player with that UUID, else into the UUID's text. (Scenario: "an iron guardian takes nothing from a stranger and says why, and takes the hat from its owner".)
2. **Arms.** `render::start` exists but is not called when they act: add `render::start(host, entity, Motion::Act)` in `guard.rs` strike (beside `own.swing`; `AIAttackOnCollide` line 65 `startActionTimer`) and in `harvest.rs` after a successful harvest (`AIHarvestCrop` line 172), and `Motion::LeftArm` in `darts.rs` shoot (beside `own.swing`; `EntityGolemBase#startLeftArmTimer`).
3. **Cracks.** `render.rs` `make_cracks` asks `texture_sprites` for `entity/golem_damage`, which reads the block sprite arrays and probably has no entity sheet: then a hurt golem shows no cracks. Check, and give the sheet a place in the arrays or read its pixels another way.
4. **Clay and stone golems wait after a walk.** Their goals pass `at_once = false` to `errand::GoTo` (`supply.rs`, `provide.rs`): after arriving they wait up to 5 ticks for the next look and may turn home meanwhile. Compare with the original's AI tasks (`make java-outline DIR=assets/decompiled/Thaumcraft`, the `AI*` classes of `thaumcraft/common/entities/golems`), and do what it does.

Acceptance: tests where the logic can be tested without a game; `cargo test --locked` in `mods/thaumrust_3/hooks` passes.

## Comments

### 2026-12-28T20:16:33Z · @hook-engineer

[hook-engineer] done: A golem's Owner given as four ints becomes the online player's name, else the UUID's text; clay and stone golems look for work as soon as they arrive. Arms and cracks were already in the code. Unit-tested only, not played in the game.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/errand.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/supply.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/provide.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/essence.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/water.rs
STATUS: done
HOOKS: general_entity_tick -> body::look -> a changed four-int Owner is resolved with host.player(uuid) to the player's name, else to the hyphenated UUID; the string is then saved and shown. Goal GoTo::tick -> errand.rs -> arriving always makes the next tick look for work; the at_once parameter is gone, as all four users now want it.
ARMS (item 2): already there, not changed: render::start in guard.rs strike (Act), harvest.rs after a harvest (Act), darts.rs shoot (LeftArm).
CRACKS (item 3): already there, not changed: render::sprites registers golem_damage.png as the runtime block sprite thaumrust_3:block/golem_damage (called from lib.rs), and make_cracks asks for that name. Checked by reading only; nobody has looked at a hurt golem in a running client for this ticket.
JAVA (item 4): EntityGolemStone and EntityGolemClay put the tasks that place/take (priority 1-2) before the walk (2-3) and AIReturnHome (5). AIPlaceProvideInvAdv#a and AITakeSupplyInv#a only need noPath(), and AIGotoProvideInvAdv#b / AIGotoSupplyInv#b end at noPath(), so the golem works on arrival, before it turns home.
NOT RUN: the harness scenario 'an iron guardian takes nothing from a stranger ...' (owner_protection.json).
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked in hooks: 510 passed, 0 failed (new: an_owner_given_as_four_ints_is_a_uuid, it_looks_every_fifth_tick_and_at_once_when_it_has_arrived, it_looks_only_when_the_lid_is_shut_again).

## Resolution

### 2026-12-28T20:16:33Z · @conductor

A golem's Owner given as four ints becomes the online player's name, else the UUID's text; clay and stone golems look for work as soon as they arrive. Arms and cracks were already in the code. Unit-te
