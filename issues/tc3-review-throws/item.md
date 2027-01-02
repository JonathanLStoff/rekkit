---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:parity-critic
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: review projectiles, special items, falling goo, the wisp's look, saplings and the greatwood's extras

# thaumrust_3: review projectiles, special items, falling goo, the wisp's look, saplings and the greatwood's extras against the Java

Check mode of the parity-critic, for this part of the mod only (all new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`). Behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so. Keep your context under 150k tokens: read a method or a range of lines at a time and write each finding to the progress file when you make it.

Files (under mods/thaumrust_3/hooks/src/glue): entities/projectiles.rs (EntityAlumentum, EntityFrostShard, RenderFrostShard), entities/special_items.rs, entities/falling_goo.rs, the look in entities/mobs/wisp.rs, blocks/magical_saplings.rs, blocks/magical_trees.rs, the first part of worldgen/greatwood.rs (chunk rolls, spider chest, spawner data). target/fleet/progress/tc3-review-world.md has the notes of the reviewer before you.

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T21:54:07Z · @parity-critic

[parity-critic] partial: All the ticket's code files were read against the Java. Falling goo, the wisp, the saplings, the magical trees and the greatwood's extras match. The frost shard has seven differences, the dispensed alumentum one and the magic item one. None is high: two are medium, seven are low. Not done: agent-gate (cargo was forbidden), the entity type JSONs, and the falling goo's texture tile.
SAME AS THE JAVA: alumentum (hand speed 0.75, blast 1.5 by mobGriefing, bow sound, trail, dispenser speed 1.1 and spread 6); frost shard speed, spread, start point, gravity, drag, damage, bounce, landing, 200-tick rest, block breaking, crystal model; magic and following item (motion, drag, haste, pickup reach, lifespan, rays, trail) and their crucible and Thaumonomicon spawns; falling_goo.rs; wisp.rs (server part, read as well) and wisp_look.rs, where the wisp's look now lives; glue magical_saplings.rs and magical_trees.rs; worldgen/greatwood.rs with chunk rolls 1/100 then 1/20, spiders 1/8, spawner one below, chest two below, 50 web tries. SETTLED: amq.E = block id 9 (still water) and amq.aW = 79 (ice), from the id order and the mod's other uses. FROM MEMORY OF 1.4.7, not checked in a vanilla source: that settled flowing water becomes id 9 and keeps its level, that lh.a(entity, entity) is the thrown damage source, that dispensers had no up or down facing, and which entities answer canBeCollidedWith. NOT DONE: `make agent-gate` was not run, because the conductor forbade cargo while others edit. The entity type JSONs (content/data/thaumrust_3/horizon/entity_type) were not read: the hook stopped the review at 200k context. That falling_flux_goo.png is tile 14 of ss_world.png was not checked. Whether draw.cube takes an alpha was not checked (finding on the shard's fade). `make contract-check MOD=thaumrust_3`: matches its contract. VERDICT: fail (no high finding; two medium, seven low)

## Resolution

### 2026-12-28T21:54:27Z · @conductor

All findings in tc3-shards.
