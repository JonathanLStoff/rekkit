---
created: 2026-12-27
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- item
- mod:thaumrust_3
- step:3
closed: 2026-12-29
closed_by: conductor
---


# thaumrust_3: item jar_of_essentia

Differs from the original (scenario), for test-smith:
- scenario 'jar of essentia: placed on stone it is a jar of 24 Fire, which a phial draws from and Rock cannot enter [b]' (level 4) is a placeholder: it right-clicks [0, 1, 0], where no step placed a block: it acts on air, which tests nothing (setblock what the item works on there first, or aim at the floor, dy -1). It passes for a block that does nothing, so it proves nothing about places a warded jar with its contents

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-30T02:41:12Z · @conductor

Matches the original: make contract-check and the last harness run find no difference
