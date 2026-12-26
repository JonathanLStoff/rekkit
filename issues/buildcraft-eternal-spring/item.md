---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part03-spring-logic
- mod:buildrust
- role:domain-builder
- step:3
- ticket
closed: 2026-12-24
---

# buildrust: Eternal spring: fluid above when air, world placement

Spring rule: on random tick and on neighbour change, if the block above is air, place the fluid block there; blast resistance 6000000. SpringPopulate bores springs during world generation (chance and depth from the Java, read by this agent). Identify the fluid block amq.E before coding; if unknown, use a placeholder constant and say so in the report. Done: scenarios for eternal_spring pass at L3 and L4.

Size: ~60k tokens.
Covers: eternal_spring
Read first: spec 4. World Generation & Fluids, 1.1 Systems
Java: BlockSpring:1-29, SpringPopulate:21-47, SpringPopulate:49-61
Files: mods/buildrust/src/world/spring.rs

## Comments

### 2026-12-24T23:33:45Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
