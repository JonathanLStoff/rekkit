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

# thaumrust_3: review golem screens, markers, projectiles and the looks of mobs

# thaumrust_3: review golem screens, markers, projectiles and the looks of mobs against the Java

Check mode of the parity-critic, for this part of the mod only (all new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`). Behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so. Keep your context under 150k tokens: read a method or a range of lines at a time and write each finding to the progress file when you make it.

Files (under mods/thaumrust_3): src/golem_screens.rs, src/golem_screens_advanced.rs and their glue, src/marker.rs with its glue, hooks/src/glue/entities/golems/render.rs and render_extras.rs, mobs/firebat.rs from line 760, mobs/wisp.rs (its look), entities/{projectiles,special_items,falling_goo}.rs, the wizard tower (worldgen). Also settle: does the guardian's players switch need server PvP; are the accessories named as in the original (all seven). target/fleet/progress/tc3-review-living.md has the first reviewer's notes.

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T21:37:08Z · @conductor

Begin with hooks/src/glue/entities/golems/darts.rs against AIDartAttack, EntityDart and the dart parts of EntityGolemWarrior (left over from tc3-review-golemjobs), then the files above.

### 2026-12-28T21:40:39Z · @parity-critic

[parity-critic] partial: Compared by reading: golems/darts.rs, golem_screens(.advanced) with glue, marker.rs with glue, golems/render.rs, render_extras.rs, and firebat.rs from line 755. Four differences found, 1 medium and 3 low. The wisp look, projectiles, special items, falling goo and wizard tower were not compared. Stopped at the context limit.
SETTLED: (1) The guardian's players switch does need server PvP: EntityGolemWarrior#setAttackPlayers:93-100 turns it on only then, and the spec's correction under 'Golem containers' says the same. The port does not check it (follow_up 1). (2) All seven accessories are named 'Accessory: ...' in en_us.json; the names were judged as in the original by the first reviewer, I only saw that the port's lang has all seven. SAME AS THE JAVA by reading: dart interval, range, spread, speed, damage, flight and model; screen slots, buttons, texts and colours; marker rules and glue; golem models, accessories, poses, cracks and carried items; fire bat model and pose. Marker blocks' content (models' faces, hardness, drops) was not checked. SMALL, no follow_up: ModelGolem:101 resets the colour after the marker, so on a golem with a marker colour the hit/heal tint shows only on the head and the cracks on body, arms and legs are at full strength; the port tints and fades all pieces evenly. SPEC: 'Golem screens' says the golem looks at the pointer; the Java ignores the pointer (follow_up 3). NOT COMPARED, for a fresh agent: the look in mobs/wisp.rs (RenderWisp:19-91, EntityWisp#j_:65-85), entities/projectiles.rs (EntityFrostShard, EntityAlumentum, RenderFrostShard, RenderAlumentum), entities/special_items.rs (EntitySpecialItem, EntityFollowingItem and their renderers), entities/falling_goo.rs, the wizard tower (ComponentWizardTower). NOT RUN: make contract-check and make agent-gate (budget reached). Nothing was tested in the game. VERDICT: fail (for the part compared; the rest has no verdict yet)

## Resolution

### 2026-12-28T21:41:36Z · @conductor

Part reviewed; the rest in tc3-review-world.
