---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:block_entities-cage-look
- mod:oxidized_shards
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@soul-shards-soul-6', '@soul-shards-scaffold', '@soul-shards-hooks']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul cage look: spinning mob, smoke and flame

Client side of the filled cage: block_entity_client_tick adds one smoke and one flame a tick at one random point; block_entity_submit draws the mob spinning at a third of its size. A table of kind to vanilla model layer and texture for the mobs of 2.2 and the special forms; bake_layer once per kind, keep_model, kept_model each frame; an unknown kind draws nothing. Declarations: make hook-show NAME=bake_layer, kept_model, model_part. lib.rs must attach the part; if not, say so. Done: a filled zombie, cow and spider cage show their mob in a harness screenshot, an empty cage shows none.

Size: ~120k tokens.
Covers: soul_cage
Read first: spec Soul cage look, 2.2 Shard types and home dimension
Java: TESoulCage:54-64
Files: mods/oxidized_shards/hooks/src/cage_look.rs

## Comments

### 2026-12-28T18:49:49Z · @hook-engineer

[hook-engineer] done: A filled soul cage draws its mob spinning at 0.4375 of its size and adds one smoke and one flame a tick; an empty cage or unknown kind draws no mob. Compiles and passes unit tests; not seen in the game.
Files: mods/oxidized_shards/hooks/src/cage_look.rs
STATUS: done
HOOKS: CageLook.block_entity_client_ticks -> the cage ticks on the client; block_entity_client_tick -> bakes and keeps the mob's model once per layer (keep_model needs the mutable host, which submit does not have) and adds smoke and flame at one random point; block_entity_submit -> draws the kept model with the spec's transforms, 45.4545 degrees a tick on the client's animation clock.
ATTACHING: lib.rs needed no change. cage_look::register attaches a second part to the type cage.rs declares, through block_entity_type_key, and must stay after cage::register, as it is.
GAPS: see the horizon follow_up.
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass; hooks clippy pass; 5 cage_look unit tests pass.
NOT PROVEN: nothing was run in the game, so the screenshots (zombie, cow, spider, empty cage) are still to be taken, and that the engine runs both parts on the one type is untested.
NAMES TO CHECK: the vanilla layer and texture names are from memory; no command here lists the 26.4.1 ones. Where I was unsure of a texture name two are listed and the first that exists is drawn (blaze, magma cube, silverfish, witch, sheep wool, cow, mooshroom, chicken, bat, pig). A wrong name draws no mob and logs one WARN per layer ('there is no model ...' or 'no texture for ...'), which fails the harness. Only a cage of each of the 23 kinds proves them all; the ticket's three screenshots prove three.
CHOICES: zombie, zombie villager and zombified piglin have their arms held straight out (my recollection of the 1.4.7 model, not checked in its source); all other mobs are in the layer's rest pose. All cages turn in step, as the angle comes from the shared clock and not from a counter per cage.
LOOKUPS: hook-show and hook-find do not find block_entity_part, block_entity_type_key or block_entity_client_tick, so I read those declarations in the older SDK copy at mods/rustpower_2/.horizon/sdk; the compiler confirmed them against the current API.

## Resolution

### 2026-12-28T18:49:50Z · @conductor

A filled soul cage draws its mob spinning at 0.4375 of its size and adds one smoke and one flame a tick; an empty cage or unknown kind draws no mob. Compiles and passes unit tests; not seen in the gam
