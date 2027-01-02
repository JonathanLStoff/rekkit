---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-trophy-kinds
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-trophy-data', '@openblocks-trophy-contract', '@openblocks-trophy-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: trophy: the 25 kinds as data (scale, offset, cooldown, behaviour)

Write src/decor/trophy_kinds.rs as pure Rust data, no hooks: one enum of the 25 kinds in the order of the table in the outline, each with its item name key entity.<Trophy>.name, its scale, vertical offset, the behaviour id (one of the groups: none, drop, creeper-skeleton, fire-potions, world-placement, enderman) and its cooldown ticks returned on a click. Give a lookup from the NBT name (the entity name) to the kind, and the default kind PigZombie. Unit tests: 25 kinds, every name round-trips, the scale and offset of Bat (1.0, -0.3), Ghast (0.1, 0.3), Squid (0.3, 0.5), Slime and LavaSlime (0.6), the cooldown of Chicken (10000) and Enderman (10), and the default. Done: cargo test passes for the crate's kinds module and the table matches the outline row for row.

Size: ~60k tokens.
Covers: trophy
Read first: spec trophy
Java: TrophyHandler.Trophy, ITrophyBehavior
Files: mods/openblocks/src/decor/trophy_kinds.rs

## Comments

### 2026-12-30T10:22:21Z · @domain-builder

[domain-builder] done: The 25 trophies as one table (name, mob, size, lift, voice, behaviour, cooldown) with the state saved in the block.
Files: mods/openblocks/src/decor/trophy_kinds.rs, mods/openblocks/src/decor/trophy.rs, mods/openblocks/src/decor/mod.rs
The 17 contract scenarios of the trophy as written: 8 pass, 9 fail (16 without a window in trophy-fix3 on the final code, the drawn one in trophy-1). All 9 failures come from the steps, except the mooshroom's, which the Java contradicts; corrected steps for all 9 passed and are in the follow_ups of the beads they belong to. cargo test 292 pass; domain clippy clean; contract-check clean for domain-builder. Hooks clippy (make hooks-cargo) fails on two lines outside this group: src/world/cannon.rs:241 and src/gadgets/info_book_screen.rs:184. Departure from the task's wording: an item's kind is kept only in custom_data.entity, as decision 19 says for what the original keeps in its tag, and the model is chosen from it in item_model_update; there is no copy in custom_model_data, because a stack with custom_data alone (all contract scenarios) would then be drawn without its mob.

## Resolution

### 2026-12-30T10:22:21Z · @conductor

The 25 trophies as one table (name, mob, size, lift, voice, behaviour, cooldown) with the state saved in the block.
