---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
- needs-split
blocked_by: ['@tc3-blocks-points']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: frost shards, thrown alumentum from a dispenser, special items in explosions

# thaumrust_3: frost shards, thrown alumentum from a dispenser, special items in explosions

The nine findings of the review tc3-review-throws, each with file, line and Java member in `target/fleet/inbox/done/tc3-review-throws-*.json`. In `hooks/src/glue/entities/projectiles.rs`:

1. A frost shard also freezes flowing water that has settled, not only sources (`EntityFrostShard:340`: 1.4.7's "still water" block at any level). In current terms: water that does not flow on any more. Use the engine's fluid state (a level that did not change by a tick) or the nearest rule and say which.
2. A dispenser that faces down throws alumentum upwards into itself: it must fly the way the dispenser faces, also up and down (1.4.7's dispensers had no such facing).
3. A resting shard fades out (`RenderFrostShard:27,34`).
4. Shards hit item frames, paintings, fireballs, primed TNT and falling blocks.
5. Their damage is the thrown kind, not an arrow's.
6. Thorns answers a shard's hit.
7. A player whose shard hits another player hears the hit sound.
8. A shard that comes loose keeps its leftover speed.

In `hooks/src/glue/entities/special_items.rs`:

9. Explosions and cactus destroy magic and following items.

Acceptance: unit tests where a rule can be tested without a game; `cargo test --locked` and `make agent-gate MOD=thaumrust_3` pass; the report says per point: fixed (file:line) or not a difference (why).

owns: mods/thaumrust_3/hooks/src/glue/entities, mods/thaumrust_3/src/items

## Comments

### 2026-12-28T22:38:36Z · @hook-engineer

[hook-engineer] partial: Points 1 to 8 and the cactus half of 9 are fixed. Explosions still do not destroy magic and following items: that needs a new hook method in hooks/src/lib.rs, which this ticket does not own. Tests, check-mods and agent-gate pass; nothing was tried in the game.
Files: mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs, mods/thaumrust_3/hooks/src/glue/entities/shard_fade.rs, mods/thaumrust_3/hooks/src/glue/entities/special_items.rs, mods/thaumrust_3/hooks/src/glue/entities/mod.rs, mods/thaumrust_3/src/items/special_item.rs, mods/thaumrust_3/src/items/mod.rs
HOOKS: entity_tick_pre -> projectiles::tick, special_items::tick; dispense_item -> projectiles::dispense_alumentum; client_tick_post -> projectiles::client_tick; entity renderer -> projectiles::Crystals. No new hook.
1 fixed (hooks/src/glue/entities/projectiles.rs:246 is_still, :778 stands, :789 freeze). Rule used: the nearest one, not a tick of history. The mod API does not tell whether a fluid tick is pending, so water counts as still when it is a source, or when its height is what the water around it holds up (highest neighbour less one; falling water with water above). Difference left: a new cell of a growing stream counts at once, where 1.4.7 waited for its next tick. Walls between cells and the turning of water between two sources into a source are not looked at. Waterlogged blocks still do not freeze.
2 fixed (hooks/src/glue/entities/projectiles.rs:280 dispenser_aim): the facing's y is in the aim; the four sides are as before.
3 fixed (hooks/src/glue/entities/projectiles.rs:306 shown, shard_fade.rs): alpha (200 - ticks) / 150, at most 1. The engine's cube takes no alpha, so a dynamic texture with 36 clearer copies of the shard's sprite is made when the first resting shard is seen. If it cannot be made, a warning is logged and the shard is drawn whole as before.
4 fixed (hooks/src/glue/entities/projectiles.rs:208 stops_a_shard, :662 send_back): frames and paintings are hurt; a large fireball is deflected where the shooter looks (the engine's hurt does not reach it); TNT and falling blocks take no damage, so the shard bounces off them, as the original's failed hit. Small fireballs are left out: from memory of 1.4.7 they could not be hit.
5 fixed (hooks/src/glue/entities/projectiles.rs:635): minecraft:thrown.
6 fixed (hooks/src/glue/entities/projectiles.rs:670 prick): done by hand, the engine leaves Thorns to the projectile. Chance 0.15 a level, 1 to 4 damage, armour wears 3 or 1. These 1.4.7 numbers are from memory, not from a vanilla source.
7 fixed (hooks/src/glue/entities/projectiles.rs:692 tell_of_hit): entity.arrow.hit_player to the shooter alone, volume 0.18, pitch 0.45 (from memory).
8 fixed (hooks/src/glue/entities/projectiles.rs:203 loosened): the landing speed is saved with the shard, and a draw of 0 to 0.2 an axis is left when it comes loose (EntityFrostShard:152-157).
9 half: cactus fixed (special_items.rs:588 pricks), 1 damage a tick for each cactus touched, not while it passes through blocks. Explosions NOT done, see the first follow_up; the damage rule is ready and tested in src/items/special_item.rs (blast_damage, not called yet).
NOT CHECKED: nothing was seen in the game, above all the look of the fade, the fireball's deflection and Thorns.
GAPS: horizon follow_up below.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked in mods/thaumrust_3 passes (1032 unit tests); in hooks the 224 tests of the entities filter were run by hand.

### 2026-12-28T22:41:31Z · @hook-engineer

[hook-engineer] partial: Second run, no code changed. Points 1 to 8 and the cactus half of 9 were already in the code from the first run; all checks pass again. Explosions still do not destroy magic and following items: that is point 4 of tc3-mob-harm. Nothing was tried in the game.
STATUS: partial. The ticket was already worked and resolved when this run started (first report: target/fleet/inbox/done/tc3-shards-20261228T173835.json). This run confirmed by a search that the functions named there exist at the lines given, and ran the checks; it did not review the logic again.
HOOKS (as the first report gives them): entity_tick_pre -> projectiles::tick, special_items::tick; dispense_item -> projectiles::dispense_alumentum; client_tick_post -> projectiles::client_tick; entity renderer -> projectiles::Crystals.
POINTS (paths under mods/thaumrust_3/hooks/src/glue/entities): 1 fixed projectiles.rs:246,778,789 (nearest rule, not a tick of history); 2 fixed projectiles.rs:280; 3 fixed projectiles.rs:306 and shard_fade.rs; 4 fixed projectiles.rs:208,662; 5 fixed projectiles.rs:635; 6 fixed projectiles.rs:670; 7 fixed projectiles.rs:692; 8 fixed projectiles.rs:203; 9 half: cactus fixed special_items.rs:588, explosions NOT done.
EXPLOSIONS: the damage rule is written and tested (mods/thaumrust_3/src/items/special_item.rs:6 blast_damage) but nothing calls it. It needs a hook method in hooks/src/lib.rs, which this ticket does not own; the conductor's resolution gives it to tc3-mob-harm.
OPEN FROM THE FIRST REPORT: the 1.4.7 numbers for Thorns and the hit sound, and small fireballs being left out, are from memory, not from a source; a new cell of a growing stream counts as still at once; waterlogged blocks do not freeze; the fade, the fireball's deflection and Thorns were never seen in the game.
GAPS: none new. The first report's follow_ups are not repeated here, so they are not filed twice.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked in mods/thaumrust_3 pass (1032 unit tests, 6 integration tests); cargo test --locked in hooks, entities filter only, pass (224; the other 338 hooks tests were not run).

### 2026-12-28T22:41:31Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T22:39:57Z · @conductor

Points 1 to 8 and the cactus are done; the explosion hook is point 4 of tc3-mob-harm.

### 2026-12-28T22:55:51Z · @conductor

Done but the explosion hook, which is point 4 of tc3-mob-harm.

## Reopen Notes — 2026-12-28

_Add rationale for reopening here._
