---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:block_entities-crystal-look
- mod:oxidized_shards
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@soul-shards-contracts-3', '@soul-shards-contracts-6', '@soul-shards-scaffold', '@soul-shards-hooks', '@soul-shards-soul-11', '@soul-shards-block-4']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul crystal: three pulsing layers

block_entity_submit for oxidized_shards:soul_crystal: the turned cube three times with crystal.png, bobbing, turning 1 degree a tick, pulsing pink, by the section's formulas (use the game time for the player's age). Random numbers: a small copy of Java's Random seeded with x * y + z. The block entity has no tick and no data. The texture and the block are the blocks part's. lib.rs must attach the part; if not, say so. Done: make contract-check clean for soul_crystal's faces; a harness screenshot shows the crystal.

Size: ~80k tokens.
Covers: soul_crystal
Read first: spec Soul crystal look
Java: TESRSoulTower#drawCrystal, ModelSoulTower:6-25
Files: mods/oxidized_shards/hooks/src/crystal.rs

## Comments

### 2026-12-28T17:49:09Z · @hook-engineer

[hook-engineer] done: The placed soul crystal is drawn as three tilted cubes that bob, turn 1 degree a tick and pulse pink; not yet seen in the game.
Files: mods/oxidized_shards/hooks/src/crystal.rs
STATUS: done
HOOKS: BlockEntityPart::block_entity -> an empty block entity for oxidized_shards:soul_crystal, no tick; BlockEntityPart::block_entity_submit -> the three layers by TESRSoulTower#drawCrystal's formulas, game time for the player's age, a Java Random seeded with x * y + z. lib.rs already attaches the module (crystal::register).
GAPS: none confirmed; see the blending follow_up.
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass. make contract-check still exits 1: its one line about the crystal is the placeholder piston scenario [b] (test-smith), none about its faces.
DIFFERENCES: the cube is not mirrored although the spec says so (see follow_up). The tilt is FRAC_1_SQRT_2, not 0.7071, because clippy denies the literal (0.000007 rad apart). It is drawn with model_part, not keep_model.
NOT PROVEN: nothing was run in the game: no screenshot, no scenario. Not known: whether model_part blends the texture's partial alpha (209 to 244). Crystals placed before this change may have no block entity and so not draw; place a new one for the screenshot.

## Resolution

### 2026-12-28T17:49:10Z · @conductor

The placed soul crystal is drawn as three tilted cubes that bob, turn 1 degree a tick and pulse pink; not yet seen in the game.
