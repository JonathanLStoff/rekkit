---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: which layer of the worn crayon glasses takes the colour

The contract says the overlay is dyed. In 1.7.10 a coloured armour draws its base with the colour and its overlay plain (from memory). I built the second: a red frame with grey lenses. Someone should confirm it against ItemCrayonGlasses and the armour drawing.

## Resolution

### 2026-12-30T12:20:42Z · @conductor

ItemCrayonGlasses gives its colour through func_82814_b, which tints the base layer; the overlay is drawn undyed. Code is right, contract and outline corrected.
