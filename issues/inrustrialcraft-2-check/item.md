---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: compact-solars-1
---

# inrustrialcraft_2: check the solar panel's daylight and dry biomes against its Java

The port counts day as 0 to 12541 whatever the weather and only minecraft:desert as dry. Compact SolRust, meant as the same rule, has 23460 to 12540 when clear, no daylight in any thunderstorm, and every biome without rain as dry (its outline, 2.1). IC2's own Java was not read for this.
