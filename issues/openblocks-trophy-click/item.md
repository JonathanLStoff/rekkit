---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-trophy-behaviours-drop
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-trophy-block', '@openblocks-trophy-25']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: trophy click behaviours: item drops (chicken, cow, pig zombie, pig)

Write the four item drop behaviours in src/decor/trophy_behaviour_drop.rs and hooks/src/decor/trophy_behaviour_drop.rs: chicken drops one egg (sound mob.chicken.plop, cooldown 10000), cow one leather (cooldown 20000), pig zombie one gold nugget (cooldown 20000), pig one porkchop (cooldown 20000); the item is given through level_spawn_item at the block or into the player's hand, as the original does it. Done: the four scenarios at L4 pass, and make contract-check is clean for these four trophies.

Size: ~60k tokens.
Covers: Chicken, Cow, PigZombie, Pig, trophy_behaviours
Read first: spec trophy
Java: ITrophyBehavior, TrophyHandler.Trophy
Files: mods/openblocks/src/decor/trophy_behaviour_drop.rs, mods/openblocks/hooks/src/decor/trophy_behaviour_drop.rs

## Comments

### 2026-12-30T10:22:41Z · @domain-builder

[domain-builder] done: A click always answers with the mob's sound; chicken, cow, zombie pigman and pig give their item, then wait.
Files: mods/openblocks/hooks/src/decor/trophy.rs, mods/openblocks/hooks/src/decor/trophy_behaviour_drop.rs, mods/openblocks/src/decor/trophy_behaviour_drop.rs
Own proof trophy-own1: egg, leather, gold nugget and porkchop each reach the player; no second egg during the cooldown. Wolf scenario (no behaviour) passes. Sounds were not heard by anyone. The original plays the chicken's plop to everyone but the clicker; here the clicker hears it too.

## Resolution

### 2026-12-30T10:22:42Z · @conductor

A click always answers with the mob's sound; chicken, cow, zombie pigman and pig give their item, then wait.
