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

# thaumrust_3 (test-smith): the wand's golem scenarios click from out of reach

wand_of_the_apprentice.json: in 'wand of the apprentice turns golems into items ...' the first interact_entity is made from z 1022.5, about 3.14 blocks from the straw golem; survival entity reach is 3. A tp to [0,0,-1.5] before it, which the later stone golem click already benefits from, gives about 2.69. In both 'B: a ... with core .. and a top hat becomes its item' scenarios the golem stands on a block 4 blocks away (about 3.8): move the player nearer before the hat's click and the wand's. Then replay: it is the missing proof that core and hat survive the wand.

## Resolution

### 2026-12-28T20:23:53Z · @conductor

Settled: contract-check and check-mods COMPLETE=1 pass; the harness and scenario faults named here are fixed.
