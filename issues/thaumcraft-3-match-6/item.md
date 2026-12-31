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

# thaumrust_3: match the original: warding (test-smith)

Differs from the original (scenario), for test-smith:
- scenario "warding B: with allow_warded_stone off nothing comes back and any player's wand takes it; on again it comes back [b]" (level 4) is a placeholder: nothing it reads (expect_message, expect_data, ctl expect or a block-state expect_block) can change when the block works. It passes for a block that does nothing, so it proves nothing about L4: warded blocks come back when something other than their owner removes them

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-28T21:13:34Z · @conductor

No difference from the original any more (make contract-check)
