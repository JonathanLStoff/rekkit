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


# thaumrust_3: item wand_of_the_apprentice

Differs from the original (scenario), for test-smith:
- scenario "wand_of_the_apprentice B: the alembic's 9 Fire all go into the boiling crucible behind it, for no vis [b]" (level 4) is a placeholder: it right-clicks [0, 2, 1], where no step placed a block: it acts on air, which tests nothing (setblock what the item works on there first, or aim at the floor, dy -1). It passes for a block that does nothing, so it proves nothing about pours an alembic into the crucible behind it, or spills it when sneaking
- scenario 'wand_of_the_apprentice B: a crucible that does not boil takes nothing from its alembic [b]' (level 4) is a placeholder: it right-clicks [0, 2, 1], where no step placed a block: it acts on air, which tests nothing (setblock what the item works on there first, or aim at the floor, dy -1). It passes for a block that does nothing, so it proves nothing about pours an alembic into the crucible behind it, or spills it when sneaking
- scenario 'wand_of_the_apprentice B: sneaking spills the alembic as flux and leaves the crucible as it was [b]' (level 4) is a placeholder: it right-clicks [0, 2, 1], where no step placed a block: it acts on air, which tests nothing (setblock what the item works on there first, or aim at the floor, dy -1). It passes for a block that does nothing, so it proves nothing about pours an alembic into the crucible behind it, or spills it when sneaking

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-30T02:41:11Z · @conductor

Matches the original: make contract-check and the last harness run find no difference
