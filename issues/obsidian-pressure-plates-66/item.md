---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: obsidian-pressure-plates-6
closed: 2026-12-28
closed_by: conductor
---

# obsidian_pressure_plates: contract-check rejects the alpha-baked textures of the 4 shrouded plates

The contracts of shrouded_* give faces minecraft:block/obsidian, mossy_cobblestone and white_wool; the ticket and spec 2.4/2.5 want obsidian_pressure_plates:block/shrouded_* (same pixels, alpha 28). 24 problems, and the contract format has no field for a derived texture. Needs a decision by the contract's or the checker's owner: name the derived sprites in the contracts, or let the checker accept asset-map.json copies with derived_from and alpha. Naming the opaque textures in the models would pass the check but lose the shroud.
