---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-bricks
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Dropped brick: bowel count, death drops, BOO action

Per-player brick count saved as Bricks, the death drop of min(count, 16), the BOO action (fart sound, one brick with pickup delay 20, achievement and stat). The tasty clay ticket adds to the count. Done: scenarios at L3 for bricks pass; make contract-check is not needed (no block or item).

Size: ~100k tokens.
Covers: brick_manager
Read first: spec brick_manager
Java: BrickManager#onEntityConstruct, BrickManager#onEntityDeath, BrickManager#canDropBrick, BrickManager#onPlayerScared, BrickManager#createBrick, BowelContents#saveNBTData, BowelContents#loadNBTData
Files: mods/openblocks/src/gadgets/bricks.rs, mods/openblocks/hooks/src/gadgets/bricks.rs

## Comments

### 2026-12-30T08:36:56Z · @domain-builder

[domain-builder] done: The key press plays the sound and drops one brick with a pickup delay of 20, the achievement and the statistic
Files: mods/openblocks/src/gadgets/bricks.rs, mods/openblocks/hooks/src/gadgets/bricks.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/content/data/openblocks/advancement/dropped_brick.json, mods/openblocks/content/assets/openblocks/lang/en_us.json
STATUS done. Game run g2i (proof build): a held key drops exactly one brick, gives achievement openblocks:dropped_brick and adds 1 to the statistic; a second press adds 1 more. Run g2h (proof build): in survival nothing drops without an eaten brick; after one tasty clay one press drops one and the next none. (In g2h the third scenario failed on its own search for the brick entity 35 ticks later; g2i looks 2 ticks after the press and passes.) PROOF BUILD: the setting tomfoolery.weAreSeriousPeople is true by default and read at the start only, so no scenario can switch the key on; for these runs a temporary line let doItWhileTyping do it. The line is out again, and the final build is not played with the key switched on. Statistic: openblocks:dropped, shown as "Bricks dropped" (new lang key stat.openblocks.dropped, the name the game builds from the id). NOT PROVEN: the sound (openblocks:best.feature.ever.fart, at the player, volume 1, pitch 1) needs a person; pickup delay and speed are set by code, not read in the game. cargo test (domain crate): 211 pass; clippy of the domain crate clean; clippy of the hooks crate names nothing in gadgets (one error stands in src/xp/xpdrain.rs:30, type_complexity, the xp agent's file).

## Resolution

### 2026-12-30T08:36:56Z · @conductor

The key press plays the sound and drops one brick with a pickup delay of 20, the achievement and the statistic
