---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: angry zombies are in no entity_type tag, so they probably do not burn in daylight or count as undead (content-author)

Severity medium; confirm first. The original's extend EntityZombie, so they burn by day and Smite and healing potions treat them as undead. Seen: Horizon burns only types in #minecraft:burn_in_daylight (horizon/crates/horizon-client/src/mobs/ai.rs:3446), the world's lookup reads the tag map by type name (game/world/world_entry.rs:668), and the mod has no content/data/minecraft/tags/entity_type folder, though the head comment of mobs/zombies.rs says they burn. Not seen: whether that tag map gives a mod's entity the tags of its template; the check was cut off by the budget. Fix if it does not: tag angry_zombie and giant_angry_zombie as burn_in_daylight and as undead (check which tags cover Smite and inverted healing). Do not tag golems or wisps. The scenarios in angry_zombie.contract that look for #minecraft:undead (from line 1989) would then also match our zombies. Add a daylight scenario.

## Resolution

### 2026-12-28T21:27:42Z · @conductor

In tc3-mob-tags, the split reviews, or corrected in the contracts.
