---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: 'iron_golem_guardian item goes on stone, dirt and glass [b]' places only one golem of three

iron_golem_guardian.json:2417 got 1, expected 2 and then 3. All three clicks aim at the north face of the same block, where the first golem stands, so the second click may hit the golem instead of the block; not confirmed.

## Resolution

### 2026-12-29T05:12:28Z · @conductor

Test fault, corrected: the three golems now stand apart. Passes (probe R39).
