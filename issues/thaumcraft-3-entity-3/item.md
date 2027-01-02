---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-types-workers
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-contract-3', '@thaumcraft-3-contract-4', '@thaumcraft-3-contract-5', '@thaumcraft-3-contract-6', '@thaumcraft-3-contract-7', '@thaumcraft-3-contract-8', '@thaumcraft-3-golem-10', '@thaumcraft-3-golem-9', '@thaumcraft-3-resources', '@thaumcraft-3-resources-2', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Entity types: other golems and projectiles

Golems on the zombie template (straw 8 health, tallow 10, iron 40 health and armour 8, otherwise as the carrying golems); the three projectiles on the snowball template. Done: contract-check has no attribute-value problem for these and each can be summoned. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Covers: straw_golem, tallow_golem, iron_golem_guardian, alumentum, frost_shard, golem_dart
Read first: spec Engine support, Straw golem entity, Tallow golem entity, Iron golem guardian entity, Alumentum projectile, Frost shard projectile, Golem dart entity
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/straw_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/tallow_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/iron_golem_guardian.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/alumentum.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/frost_shard.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/golem_dart.json

## Comments

### 2026-12-28T03:40:08Z · @content-author

[content-author] done: Six entity types written (straw, tallow, iron guardian golems on the zombie template; alumentum, frost_shard, golem_dart on the snowball template) with the items they need. check-mods passes and contract-check has no attribute-value problem; summoning was not tried in game.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/straw_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/tallow_golem.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/iron_golem_guardian.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/alumentum.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/frost_shard.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/golem_dart.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/alumentum.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/iron_golem_guardian.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/frost_shard.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/golem_dart.json, mods/thaumrust_3/content/assets/thaumrust_3/items/alumentum.json, mods/thaumrust_3/content/assets/thaumrust_3/items/iron_golem_guardian.json, mods/thaumrust_3/content/assets/thaumrust_3/items/frost_shard.json, mods/thaumrust_3/content/assets/thaumrust_3/items/golem_dart.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/alumentum.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/iron_golem_guardian.json, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
COUNTS: blocks 0, items 4 (2 of them carriers not in the contract), entity types 6, recipes 0, loot tables 0, lang keys 10. CHECK: make check-mods MOD=thaumrust_3 pass. contract-check OWNER=content-author still fails for the mod (191 problems); for this ticket's names only two remain, the alumentum and iron_golem_guardian icons (sheets missing from asset-map.json). MISSING: none of the six. NOT TESTED: no game was run, so 'each can be summoned' is unproven. Golem values: box 0.4 x 0.95 and step 1 (EntityGolemBase:33-34), speed 0.28 (:50-57), voice volume 0.1 base (:357), 0.3 straw, 0.2 iron, no footsteps (f_ false, :184, read as canTriggerWalking), no experience; same shape as wood_golem.json. EntityGolemTallow has no sound methods, so it uses the vanilla defaults: no ambient, generic hurt and death. Projectiles have no 'damage': the hooks must deal speed x damage. OUTSIDE THE TICKET'S FILE LIST: a snowball-template type must name an item of this mod, one item per type (content-mods.md:906-912), so item/alumentum.json (6400 tick cooking_fuel) and two carrier items, frost_shard and golem_dart, were added. The carriers are not in the original or the creative tab and have the empty item model. item/iron_golem_guardian.json (stack 16) was written because content-gen listed it.

## Resolution

### 2026-12-28T03:40:08Z · @conductor

Six entity types written (straw, tallow, iron guardian golems on the zombie template; alumentum, frost_shard, golem_dart on the snowball template) with the items they need. check-mods passes and contr
