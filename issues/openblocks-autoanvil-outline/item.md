---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks autoanvil outline: add the recipe attribute

The xpbottler outline has 'L3: recipe shaped iron, glass bottle' but the autoanvil outline has no recipe attribute, while the spec's autoanvil section gives the recipe (Config 508-511: 'iii'/'iai'/'rrr', i = c:ingots/iron, a = minecraft:anvil, r = c:dusts/redstone). Add 'L3: recipe shaped iron, anvil, redstone' so the crafted scenario is covered by an attribute.

## Resolution

### 2026-12-30T01:32:15Z · @conductor

Added: recipe shaped iii/iai/rrr (Config 508-511); openblocks-autoanvil-data already makes it.
