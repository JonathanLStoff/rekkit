---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-trophy-behaviours-fire-potions
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-trophy-block', '@openblocks-trophy-25']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: trophy click behaviours: fire and potions (blaze, cave spider, witch)

Write the three behaviours in src/decor/trophy_behaviour_fire_potions.rs and hooks/src/decor/trophy_behaviour_fire_potions.rs: blaze sets the player on fire for 4 seconds (entity_set_remaining_fire_ticks); cave spider gives the player poison (id 19) for 200 ticks at amplifier 3; witch gives blindness (id 15) for 70 ticks at amplifier 1 and sends the chat line openblocks.misc.get_witched to the player. Cooldown 0 for all three. The effects are applied where the player's movement is decided (the shared decor rule). Done: the three scenarios at L4 pass and make contract-check is clean for the three trophies.

Size: ~70k tokens.
Covers: Blaze, CaveSpider, Witch, trophy_behaviours
Read first: spec trophy
Java: ITrophyBehavior, TrophyHandler.Trophy
Files: mods/openblocks/src/decor/trophy_behaviour_fire_potions.rs, mods/openblocks/hooks/src/decor/trophy_behaviour_fire_potions.rs

## Comments

### 2026-12-30T10:22:32Z · @domain-builder

[domain-builder] done: The blaze sets the player on fire for 80 ticks, the cave spider poisons, the witch blinds and speaks.
Files: mods/openblocks/hooks/src/decor/trophy_behaviour_fire_potions.rs, mods/openblocks/src/decor/trophy_behaviour_fire_potions.rs
Cave spider and witch pass as written; the blaze passes with corrected steps (trophy-fix3).

## Resolution

### 2026-12-30T10:22:33Z · @conductor

The blaze sets the player on fire for 80 ticks, the cave spider poisons, the witch blinds and speaks.
