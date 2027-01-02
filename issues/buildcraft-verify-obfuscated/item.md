---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: verify the obfuscated biome and block ids in yy and amq against their declarations

populate.rs and spring.rs map yy.d/j/k and amq.H/C/D/E/N/M/x/w/y/I by reading their use only; a wrong letter changes which blocks and biomes get oil or water. The list is in the notes.

## Comments

### 2026-12-24T23:37:01Z · @conductor

Read in the Java 2026-12-24: block letters follow the table's order (w stone 1, x grass, y dirt, C bedrock 7, D/E water, H sand, I gravel, M wood, N leaves), biomes d desert, j hell, k sky, as populate.rs has them.
