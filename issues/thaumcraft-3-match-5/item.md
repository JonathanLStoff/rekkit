---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
labels:
- contract
- mod:thaumrust_3
- step:3
- test-smith
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: match the original: tallow_golem (test-smith)

Differs from the original (scenario), for test-smith:
- scenario 'tallow_golem with 3 phials moves 24 of 32 metal from both alembics of its crucible to the marked jar, then stops [b]' (level 4) is a placeholder: it right-clicks [0, 0, 1], where no step placed a block: it acts on air, which tests nothing (setblock what the item works on there first, or aim at the floor, dy -1). It passes for a block that does nothing, so it proves nothing about empties the alembic it was placed on into jars and phials
- scenario 'tallow_golem without a jar fetches phials from the marked chest and brings two back full, leaving under 8 [b]' (level 4) is a placeholder: it right-clicks [0, 0, 1], where no step placed a block: it acts on air, which tests nothing (setblock what the item works on there first, or aim at the floor, dy -1). It passes for a block that does nothing, so it proves nothing about empties the alembic it was placed on into jars and phials
- scenario 'tallow_golem keeps home, job, strength core (32 phials) and Top Hat over a chunk reload [b]' (level 5) is a placeholder: it right-clicks [0, 0, 1], where no step placed a block: it acts on air, which tests nothing (setblock what the item works on there first, or aim at the floor, dy -1). It passes for a block that does nothing, so it proves nothing about keeps its home, core and accessories when its chunk reloads
- scenario 'tallow_golem killed with 2 full and 3 empty phials drops each once, not its hat, and no experience [b]' (level 4) is a placeholder: it right-clicks [0, 0, 1], where no step placed a block: it acts on air, which tests nothing (setblock what the item works on there first, or aim at the floor, dy -1). It passes for a block that does nothing, so it proves nothing about drops what it carries once when killed

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-28T21:13:34Z · @conductor

No difference from the original any more (make contract-check)
