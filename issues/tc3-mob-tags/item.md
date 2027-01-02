---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:content-author
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the angry zombies' tags and drops

# thaumrust_3: the angry zombies' tags and drops

1. **Tags.** `EntityBrainyZombie` and `EntityGiantBrainyZombie` extend 1.4.7's zombie: they burn by day, Smite hurts them more, healing harms them and harming heals them. The engine takes all of that from entity type tags, and the mod ships none. Add `content/data/minecraft/tags/entity_type/<tag>.json` for each vanilla tag that lists `minecraft:zombie` and carries a rule 1.4.7's zombie had (burn_in_daylight, undead or the tags it is made of, sensitive_to_smite, inverted_healing_and_harm, ignores_poison_and_regen, ...); no tag for a rule newer than 1.4.7 unless the port already relies on it. Look up the vanilla tag files the engine loads, not from memory. Check the mod's other mobs the same way against their Java class: firebat, wisp, the tallow and straw golems and the iron guardian (fire, falling, water breathing, frozen, arthropod or undead); a rule already done in code needs no tag.
2. **Rare drop.** `loot_table/entities/angry_zombie.json` lacks the zombie's own rare drop, which the angry zombie inherits: when a player killed it, 2.5% plus 0.5% per Looting level, one of iron ingot, carrot or potato. The giant overrides the method (`EntityGiantBrainyZombie#l(int)`): keep what it has.
3. **Babies.** In 1.4.7 a child drops nothing. If the engine does not already skip a baby's loot, put the condition on both tables.

Acceptance: `make check-mods MOD=thaumrust_3 COMPLETE=1` and `make agent-gate MOD=thaumrust_3` pass; the report lists each tag with the Java or vanilla rule behind it. For each of burning by day, Smite and the healing potion, put a follow_up for the contract `angry_zombie` with a scenario written out.

owns: mods/thaumrust_3/content/data/minecraft/tags/entity_type, mods/thaumrust_3/content/data/thaumrust_3/loot_table/entities

## Comments

### 2026-12-28T21:36:29Z · @content-author

[content-author] done: Angry and giant angry zombies are in minecraft:zombies (so undead) and burn_in_daylight; the angry zombie has the zombie's rare drop; babies of both roll no loot; the eight golems are in fall_damage_immune, which Horizon does not read for mobs yet.
Files: mods/thaumrust_3/content/data/minecraft/tags/entity_type/zombies.json, mods/thaumrust_3/content/data/minecraft/tags/entity_type/burn_in_daylight.json, mods/thaumrust_3/content/data/minecraft/tags/entity_type/fall_damage_immune.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/entities/angry_zombie.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/entities/giant_angry_zombie.json
COUNTS: 0 blocks, 0 items, 0 recipes, 2 loot tables, 0 lang keys, 3 tags.
CHECK: make check-mods MOD=thaumrust_3 COMPLETE=1 pass; make agent-gate MOD=thaumrust_3 pass; contract-check OWNER=content-author pass; content-gen wrote nothing. No in-game run was made.
Vanilla tags were read from target/e2e/minecraft/26.4.1/server.jar. 1.4.7's own classes (EntityZombie, EntityGolem, EntityFlying) are not in the decompiled folder: what the mobs inherit from them is from knowledge of 1.4.7, not read.
TAG zombies (both zombies): vanilla #undead lists #zombies, and through #undead come sensitive_to_smite, inverted_healing_and_harm, immune_to_poison, immune_to_regeneration (26.4.1's names for ignores_poison_and_regen), can_breathe_under_water and wither_friends: EntityBrainyZombie extends qr and overrides none of it. immune_to_freezing also lists #undead, so that newer rule comes along.
TAG burn_in_daylight (both zombies): lists minecraft:zombie directly; 1.4.7's zombie burns by day.
TAG fall_damage_immune (all eight golems, one base class): EntityGolemBase extends pa (EntityGolem), whose fall is empty; vanilla lists its golems there. No effect in Horizon today, see the follow_up.
NOT TAGGED no_anger_from_wind_charge: newer than 1.4.7.
NO TAG firebat: fire, explosions and falls are in firebat.rs `harmless`; it drowns, as in Java; not undead or arthropod. wisp: falls and air come from the phantom template (Java: extends ma, g(int) returns the air it is given), a fire wisp's fire immunity is in wisp.rs; not undead. golems: air in living_drown, cactus in body.rs `hurt`; not undead, not fire immune.
BABIES: drops.rs death_loot_table skips only babies that are not monsters, so every pool of both tables has the not-a-baby condition.
RARE DROP: 1.4.7 rolls nextInt(200) - looting < 5, so 2.5% + 0.5% a level, player kills only. The giant's own four-item pool is unchanged apart from the baby condition.
MISSING: none.

## Resolution

### 2026-12-28T21:36:29Z · @conductor

Angry and giant angry zombies are in minecraft:zombies (so undead) and burn_in_daylight; the angry zombie has the zombie's rare drop; babies of both roll no loot; the eight golems are in fall_damage_i
