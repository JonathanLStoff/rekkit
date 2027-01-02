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

# thaumrust_3: review world generation, the wizard tower, projectiles and the wisp's look

# thaumrust_3: review world generation, the wizard tower, projectiles and the wisp's look against the Java

Check mode of the parity-critic, for this part of the mod only (all new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`). Behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so. Keep your context under 150k tokens: read a method or a range of lines at a time and write each finding to the progress file when you make it.

Files (under mods/thaumrust_3): src/worldgen, src/magical_trees.rs, src/magical_flowers.rs, src/magical_saplings.rs, hooks/src/glue/worldgen (also the wizard tower and the villagers' house), hooks/src/glue/entities/{projectiles,special_items,falling_goo}.rs, the look in hooks/src/glue/entities/mobs/wisp.rs. target/fleet/progress/tc3-review-golemlook.md has the notes of the reviewer before you.

Also settle: RedPower's rubber log is registered as woodRubber; the biome's c() in WorldGenHilltopStones#a means snowy; the heights WorldGenMound passes to LocationIsValidSpawn; the tower's stack count and five vanilla loot items; the tower in desert villages; where extreme hills edge and jungle hills live in current biomes; cinderpearl planted on sand.

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T21:47:34Z · @parity-critic

[parity-critic] partial: World generation, the burial mound, hilltop stones, wizard tower, the wizard's trades and the trees' shapes were compared with the Java: 4 findings (1 medium, 3 low). Projectiles, special items, falling goo and the wisp's look were not compared; the context limit stopped the review. contract-check and agent-gate were not run.
COMPARED, same but for the findings: src/worldgen/*, src/magical_{trees,flowers,saplings}.rs, hooks/src/glue/worldgen/{nodes,flat,queue,waiting,regen,infused,hilltop,mound,tower,villager,villager_look,silverwood}.rs, the feature part of greatwood.rs, glue/blocks/magical_flowers.rs, the worldgen JSON, three chest tables, the leaf and flower loot tables. burial_mound.nbt was compared by script: all 2446 placements are at the same positions with matching blocks. SETTLED from the Java: mound site heights are the surface at all five points (WorldGenMound:47-51), as the port; cinderpearl is planted on sand (BlockCustomPlantItem:74, BlockCustomPlant:52-54), as the port. SETTLED from the reviewer's knowledge of 1.4.7 and Forge, whose code is not in the archive: biome c() is getEnableSnow; the tower's five vanilla items are glowstone dust, glass bottle, gold nugget, fire charge, skeleton skull; the tower's stack count (see follow-up); the sandstone swap of vanilla village pieces in deserts (ComponentWizardTower:102-108 itself shows the chiseled corners); extreme hills edge and jungle hills are merged by the game into windswept hills and jungle. NOT SETTLED: whether RedPower registers its rubber log as woodRubber; the port assumes it does (src/aspects/objects_mods.rs:45, Config:2950). LEFT for a fresh agent: hooks/src/glue/entities/projectiles.rs against EntityAlumentum, EntityFrostShard:12-397, RenderFrostShard (Java read, port not); special_items.rs; falling_goo.rs; entities/mobs/wisp.rs look; glue/blocks/magical_saplings.rs and magical_trees.rs; the first part of glue/worldgen/greatwood.rs (chunk rolls, spider chest and spawner data); make contract-check and make agent-gate. VERDICT: fail

## Resolution

### 2026-12-28T21:49:13Z · @conductor

Part reviewed; the rest in tc3-review-throws.
