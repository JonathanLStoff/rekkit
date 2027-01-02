---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-trophy-drop-rule
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-trophy-25', '@openblocks-trophy-data', '@openblocks-trophy-contract', '@openblocks-trophy-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: trophy: the drop on a mob's death (pure chance rule, living drops hook)

Write src/decor/trophy_drop.rs (pure: the chance formula of trophyDropChanceFormula written as Rust, with bias = rand / 4 and selection = rand, a drop when (looting + bias) * chance - selection > 0; the setting trophyDropChance default 0.001) and hooks/src/decor/trophy_drop.rs (living_drops, server): only a mob recently hit by a player, only when the doMobLoot game rule is on, only the 25 mob kinds, and the trophy item of the kind as an item entity with pickup delay 10 added to the drops. Unit tests: looting 0 chance 0.000125, looting 3 chance 0.003125 (the averages of the formula), and the formula is never above 1 for the default looting range. Done: cargo test passes for trophy_drop, and make contract-check is clean for trophy.

Size: ~70k tokens.
Covers: trophy, trophy_drop_rule, trophy_handler
Read first: spec trophy drop rule
Java: TrophyHandler#onLivingDrops
Files: mods/openblocks/src/decor/trophy_drop.rs, mods/openblocks/hooks/src/decor/trophy_drop.rs

## Comments

### 2026-12-30T10:22:47Z · @domain-builder

[domain-builder] done: A mob killed by a player now and then leaves its trophy, by the original's formula and config chance.
Files: mods/openblocks/hooks/src/decor/trophy_drop.rs, mods/openblocks/src/decor/trophy_drop.rs, mods/openblocks/hooks/src/lib.rs
Run trophy-own3: 24 pigs killed as the player with looting 255 left a pig trophy; 24 killed without a player left none. Not played: the plain chance without looting (0.001 a kill; its numbers are unit tests), another trophyDropChance in the config, the mob_drops rule, mobs other than the pig.

## Resolution

### 2026-12-30T10:22:47Z · @conductor

A mob killed by a player now and then leaves its trophy, by the original's formula and config chance.
