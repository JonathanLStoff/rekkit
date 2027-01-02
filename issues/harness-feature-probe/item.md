---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-8
---

# harness: the feature probe must compare the blocks by kind, not their total

scripts/e2e_probes.py, stage 12_feature_changed: wg_before_N and wg_after_N are totals of blocks that are not air, so every ore that replaces stone fails though it was placed (ore_cinnabar, ore_amber, ore_infused_stone). The reply already has 'counts' by block: compare those, or count the feature's own blocks.
