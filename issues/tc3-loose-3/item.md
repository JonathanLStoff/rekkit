---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: giant's attributes, chest lid, hungry chest discard, mirror and flux goo step sounds

# thaumrust_3: five loose ends in the hooks

Work on each in `mods/thaumrust_3/hooks`, with a unit test where the logic can be tested without a game.

1. **Giant Angry Zombie.** `hooks/src/glue/entities/mobs/zombies.rs` `rage()` writes the giant's health/size/damage only when `attribute_base` is Some; for a mod's own mob it reads None, so nothing is ever written. The golems had the same fault: see `must_set()` in `golems/body.rs` and reuse it (move it to a shared place if needed). Values: `make java-show DIR=assets/decompiled/Thaumcraft MEMBER=EntityGiantBrainyZombie#<method>`.
2. **Chest lid.** A chest a golem holds open keeps its lid up when the golem dies or unloads in the 5 ticks before it shuts it: `lid::left` forgets the chest but sends no block event. Send the closing event for the chests it forgets.
3. **Hungry chest.** `hooks/src/glue/blocks/hungry_chest.rs` `eat()` ignores the answer of `entity.discard()` and then fills the slots: a refused discard doubles the items. Check the answer first, as the furnace and the crucible do.
4. **Magic mirror sound.** BlockMirror:17 uses JarStepSound; ours sounds like vanilla glass. In `hooks/src/glue/blocks/magic_mirror.rs` `register()` add `r.block_part(block, super::step_sound::JAR)` as `brain_jar.rs` does.
5. **Flux goo's step sound.** The original asks for `thaumcraft.gore`, a file it never shipped, so walking on flux goo is silent. Make ours silent when stepped on (not slime), the way the other step sounds are done; report if the block JSON's sound type has to change for it (content is not yours).

Acceptance: `cargo test --locked` and `make agent-gate MOD=thaumrust_3` pass; each of the five named in the report with file and line.

owns: mods/thaumrust_3/hooks/src/glue/entities, mods/thaumrust_3/hooks/src/glue/blocks

## Comments

### 2026-12-28T20:27:48Z · @hook-engineer

[hook-engineer] done: Giant's attributes are now written, chests of golems that left are shut, flux goo is silent; the hungry chest and magic mirror fixes were already in the tree. Tests and gates pass; nothing was played in the game.
Files: mods/thaumrust_3/hooks/src/glue/entities/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/lid.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens.rs, mods/thaumrust_3/hooks/src/glue/blocks/step_sound.rs, mods/thaumrust_3/hooks/src/glue/blocks/flux_goo.rs
STATUS: done
HOOKS (paths under mods/thaumrust_3/hooks/src/glue):
1. Giant: entities/mobs/zombies.rs:162 (rage, from general_entity_tick) writes scale and attack damage also when attribute_base is None, with must_set moved from golems/body.rs to entities/mod.rs:13. giant_bases (zombies.rs:102) is unit tested. Health is a constant 60 in the original (EntityGiantBrainyZombie:51) and is already 60 in the entity type JSON, so no hook writes it. While the base reads None, both are written every tick; I did not check whether the engine skips a write of the same value.
2. Chest lid: entities/golems/lid.rs:33 (entity_leave_level) moves the leaver's chests to a queue, and lid.rs:40 tick shuts them through the usual path (block event, plus the close sound when nobody else looks in). Unloaded chests are skipped. It is deferred because the golem may leave during a chunk unload. lib.rs is not mine, so tick and stopped are called from blocks/golem_screens.rs:277 and :303, which lib.rs already calls. The bookkeeping (forget, note) is unit tested, the block event itself is not.
3. Hungry chest: ALREADY DONE before this ticket, not changed by me: blocks/hungry_chest.rs:99 returns before filling slots when discard is refused. It has no unit test (needs a game).
4. Magic mirror: ALREADY DONE before this ticket, not changed by me: blocks/magic_mirror.rs:21 attaches step_sound::MIRROR (jar sound, volume 0.5, pitch 2.0, as BlockMirror:17), not the JAR constant the ticket names, whose 1.0/1.0 would be wrong.
5. Flux goo: blocks/flux_goo.rs:40 attaches step_sound::GORE (step_sound.rs:16), id thaumrust_3:gore, which has no sound event; per the comment on playable() in horizon's native_block_sounds.rs an id the resources lack plays nothing. Break, place, hit and fall are silent too, as CustomStepSound gives the same missing file for them. The block JSON's slime_block sound type is overridden by the part and need not change. A test checks that sounds.json has no gore.
GAPS: horizon attribute reads, see follow_ups.
CHECK: cargo test --locked 513 passed; make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass. Not verified in a running game: the giant's size and damage, the lid closing, the goo's silence.

## Resolution

### 2026-12-28T20:27:48Z · @conductor

Giant's attributes are now written, chests of golems that left are shut, flux goo is silent; the hungry chest and magic mirror fixes were already in the tree. Tests and gates pass; nothing was played
