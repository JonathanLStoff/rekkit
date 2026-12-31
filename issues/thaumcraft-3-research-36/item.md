---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the research_table contract has the inkwell at the wrong z

MINOR. Owner role: test-smith (contract file; no code change). planning/mods/thaumrust_3.contract/research_table.json, facts.b.model.boxes_from_the_clicked_half.inkwell is [2,16,11,5,18,14]; it should be [2,16,2,5,18,5]. ModelResearchTable:53-58 puts the 3x2x3 box at (-6,-2,3); TileResearchTableRenderer turns the model 180 degrees about x, which flips z: 8-(3..6) = 2..5. The other boxes are symmetric in z, so only this one shows it. The port's models/block/research_table_top.json already has [2,16,2] to [5,18,5] and is right: do not change it to fit the contract.

## Resolution

### 2026-12-28T21:32:56Z · @conductor

Contract corrected / in tc3-book-result.
