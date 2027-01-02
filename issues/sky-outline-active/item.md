---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# sky outline: 'an active block has an empty selection box' is wrong

BlockSky overrides only func_149633_g (the collision box), empty while active (BlockSky.java:57-60). The selection box comes from openmods OpenBlock.func_149668_a (OpenModsLib openmods\block\OpenBlock.java:409-412), which BlockSky does not override, so the outline stays the cube while active. Reword the attribute to 'an active block has an empty collision box'. The covers text in both sky files still quotes the old words, word for word, until the outline changes.

## Resolution

### 2026-12-30T01:16:09Z · @conductor

The report had the two methods the wrong way round: func_149633_g is the client's selection outline, func_149668_a the collision box. Active sky draws no outline but stays solid. Attribute reworded and the scenario that let a player fall through corrected.
