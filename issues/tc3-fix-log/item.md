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
- needs-split
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: resting frost shards never fade (no such sprite); an unloaded chunk's mark logs an error

# thaumrust_3: resting frost shards never fade (no such sprite); an unloaded chunk's mark logs an error

Seen in the game log of a three hour run of every scenario:
1. `WARN thaumrust_3_hooks::glue::entities::shard_fade: resting frost shards do not fade: no such sprite`, once a world, so the fade of a shard at rest has never worked. `prepare` asks `host.texture_sprites(&["thaumrust_3:entity/frostshard"])`;
   the cubes drawn with the same name work. Find which atlas the engine looks in for texture_sprites and sprite_pixels (it may be the block and item atlas only: then an atlas entry, or the picture under a name that is in it, or
   the pixels read from the resource another way) and make the shard fade from full at 50 ticks to nothing at 200 as RenderFrostShard:27, 34. Look at any other use of texture_sprites / sprite_pixels in the mod for the same mistake.
   `make e2e-mod MOD=thaumrust_3 ONLY=<a frost_shard scenario>` or scripts/qa/play.py shows whether the line is gone.
2. `ERROR ...glue::worldgen::regen: the regen_key of chunk [N, N] was not read: MissingHolder` and `ERROR ...glue::worldgen::queue: the mark of chunk [N, N] was not read: MissingHolder`, once each: the chunk was unloaded in between. That is no
   error: treat MissingHolder as a chunk that is gone (try again when it loads), without a line. Look for the same match in the other places that read chunk attachments.

Acceptance
- [ ] The line of 1 is gone in a game run, and a photo of a shard at 40 and at 150 ticks differs in strength (say how you checked).
- [ ] 2 without a line, with a test.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/hooks/src/glue, mods/thaumrust_3/content/assets, mods/thaumrust_3/hooks/tests

## Comments

### 2026-12-29T10:55:10Z · @hook-engineer

[hook-engineer] partial: Frost shard fade sheet now has a sprite to read and its warning is gone in a game run; a chunk that is gone (MissingHolder) logs nothing and is retried on its next load, with tests. Not done: the photos of a shard at 40 and 150 ticks, so the fade itself has not been seen.
Files: mods/thaumrust_3/hooks/src/glue/entities/shard_fade.rs, mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/render.rs, mods/thaumrust_3/hooks/src/glue/worldgen/marks.rs, mods/thaumrust_3/hooks/src/glue/worldgen/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/queue.rs, mods/thaumrust_3/hooks/src/glue/worldgen/regen.rs
STATUS: partial (acceptance 1 is half met: line gone, photos missing).

HOOKS:
- register_runtime_sprites -> golems::render::sprites -> shard_fade::sprites: registers entity/frostshard.png as the block sprite thaumrust_3:block/frost_shard_fade. texture_sprites and sprite_pixels only know the block sprite arrays, so an entity texture was never found. Called through the golems' function because lib.rs is not in this ticket's owned paths. The engine stretches the 64x32 picture to a square, which fits the 16-a-side UVs in use.
- client_tick_post -> shard_fade::prepare: reads that sprite. The fade curve (50 to 200 ticks) was not changed; its unit test passes.
- chunk_load / level_tick_post / server_stopped -> worldgen queue and regen, with the new marks.rs: MissingHolder on reading or writing a mark gives no line. A NEW chunk that leaves before it is marked is remembered (in memory, until server_stopped), because the engine calls it new only once: otherwise it would get no sites, or be regenerated as an old chunk.

OTHER USES LOOKED AT: golem cracks already use a runtime block sprite; particle_bore takes its sprites from block_sprites. Both are right. Only queue.rs and regen.rs use Holder::Chunk.

CHANGED BEHAVIOUR: the faded shard uses the mod's own picture, not a resource pack's (the whole shard still uses the pack's). The golem cracks do the same.

CHECKED IN GAME: make e2e-mod ONLY='frost_shard lies on the floor and is gone after 200 ticks [b]': the scenario passed (1/1) and latest.log has no line from thaumrust_3_hooks and none about shards. The command still exits FAILED on 7 WARN lines of the engine (wgpu @invariant, ambient_entity_effect, entity parts off a game thread). I did not run the old code for comparison. The MissingHolder case was not provoked in game, only in unit tests.

NOT CHECKED: photos. scripts/qa/play.py start thaumrust_3 target/e2e/bin/241c96ae1f61-1c949e6fdcb2 did start a game, but running horizon-ctl needs an approval this session does not have, so I stopped there and closed the game with play.py stop (it answered ok). No contract scenario takes a photo of a resting shard, and the contract is not mine to edit.

GAPS: none that need a horizon change.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; 672 glue unit tests pass.

### 2026-12-29T10:57:54Z · @hook-engineer

[hook-engineer] partial: No code changed in this session. The code for both parts was already written and both gates pass again; the photos of a shard at 40 and 150 ticks are still missing, because horizon-ctl needs a person's approval. The fade has not been seen in game.
Files: mods/thaumrust_3/hooks/src/glue/entities/shard_fade.rs, mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/render.rs, mods/thaumrust_3/hooks/src/glue/worldgen/marks.rs, mods/thaumrust_3/hooks/src/glue/worldgen/mod.rs, mods/thaumrust_3/hooks/src/glue/worldgen/queue.rs, mods/thaumrust_3/hooks/src/glue/worldgen/regen.rs
STATUS: blocked on the photos only; the rest is done (reported as partial).

The files listed were changed by the earlier agent on this bead; this session edited none of them.

HOOKS (from the earlier session; of these I re-read only shard_fade.rs):
- register_runtime_sprites -> shard_fade::sprites: registers the shard's picture as the block sprite thaumrust_3:block/frost_shard_fade, which texture_sprites and sprite_pixels can read.
- client_tick_post -> shard_fade::prepare: makes the fade sheet from it.
- chunk_load / level_tick_post / server_stopped -> worldgen queue and regen through marks.rs: MissingHolder gives no line and the chunk is tried again when it loads.

ACCEPTANCE:
1. Line gone: reported by the earlier session from its game run, not repeated here. Photos at 40 and 150 ticks: NOT done. The unit tests in shard_fade.rs cover the sheet, the choice of copy and the UVs, not what is on the screen.
2. Without a line, with a test: reported by the earlier session (unit tests, not provoked in game); I did not run those tests separately.
3. make agent-gate passes, run in this session.

WHY NO PHOTOS: running horizon-ctl.exe (even --help) was refused with 'This command requires approval', the same as in the session before. I did not look for a way round it. The frost_shard contract has no scenario that photographs a resting shard, and the contract is not mine to edit. No game was started in this session. Starting another agent under the same permissions will stop at the same point.

TO FINISH: a person approves horizon-ctl for this ticket, or takes the two photos: summon thaumrust_3:frost_shard over a floor, photograph it at 40 ticks (should be whole) and at 150 ticks (should be about a third as strong, fading from 50 to 200).

GAPS: none for horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.

### 2026-12-29T10:57:54Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-29T11:08:51Z · @conductor

Photographed: whole until 50 ticks, then fades to nothing at 200; no log line.
