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

# thaumrust_3: match the original: frost_shard (test-smith)

Differs from the original (scenario), for test-smith:
- scenario 'frost_shard breaks glass and leaves, not dirt or stone [b]' (level 4) is a placeholder: nothing it reads (expect_message, expect_data, ctl expect or a block-state expect_block) can change when the block works. It passes for a block that does nothing, so it proves nothing about breaks glass and other weak blocks

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-28T21:13:34Z · @conductor

No difference from the original any more (make contract-check)
