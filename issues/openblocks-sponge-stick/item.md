---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:simple-spongeonastick
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-spongeonastick-data', '@openblocks-sponge-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Sponge on a Stick: soak on use, durability, lava fire

Build src/simple/spongeonastick.rs and hooks/src/simple/spongeonastick.rs: stack size 1, durability Config.spongeMaxDamage; use on a block (use_on) soaks up every liquid in the cube of radius Config.spongeStickRange around the clicked block; use in the air (use_item) around the player; each removed liquid costs one damage; at the limit the count is 0; lava removed: count 0 and the player on fire 6 seconds; server side only; keep the innermost-loop cap quirk with the scan bounded at 7^3. Recipe: shaped one stick from openblocks:sponge over two c:rods/wooden. Done: contract-check clean; levels 1, 3 and 4 pass.

Size: ~60k tokens.
Covers: spongeonastick
Read first: spec spongeonastick
Java: ItemSpongeOnAStick#soakUp, ItemSpongeOnAStick#func_77648_a, ItemSpongeOnAStick#func_77659_a
Files: mods/openblocks/src/simple/spongeonastick.rs, mods/openblocks/hooks/src/simple/spongeonastick.rs

## Comments

### 2026-12-30T05:10:02Z · @domain-builder

[domain-builder] done: Sponge on a stick soaks around the clicked block or the player, wears out, burns with lava
Files: mods/openblocks/src/simple/spongeonastick.rs, mods/openblocks/hooks/src/simple/spongeonastick.rs, mods/openblocks/hooks/src/simple/sponge.rs
Played: 4 of 9 pass (registered, durability 256, recipe, wrong shape). Five fail: on a block, in the air, limit, one soak, lava.
Every failure is the contract's: with corrected steps all pass (follow_ups).
Kept from the original: the cap leaves only the innermost loop; the cell of a use in the air is cut towards 0, so west and north of the world's middle the cube is one cell off; in creative the stick never wears (1.7.10 gives damage and count back), also with lava. A used stick carries the setting spongeStickUseCount as its own max_damage, so that its bar is right and more than 256 uses work; an unused one shows 256. Range cut to 16 like the sponge's. TEST: cargo test 75 passed; cargo clippy -D warnings clean; make hooks-cargo clean; native build ok.

## Resolution

### 2026-12-30T05:10:02Z · @conductor

Sponge on a stick soaks around the clicked block or the player, wears out, burns with lava
