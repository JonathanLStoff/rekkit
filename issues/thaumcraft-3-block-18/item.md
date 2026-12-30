---
created: 2026-12-27
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- block
- mod:thaumrust_3
- step:3
closed: 2026-12-29
closed_by: conductor
---


# thaumrust_3: block silverwood_log

Differs from the original (scenario), for test-smith:
- scenario 'silverwood_log B: beside silverwood_log the fifth leaf goes when the sixth is taken, four stay; without the log they go too [b]' (level 4) is a placeholder: nothing it reads (expect_message, expect_data, ctl expect or a block-state expect_block) can change when the block works. It passes for a block that does nothing, so it proves nothing about keeps leaves within 4 blocks from decaying

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-30T02:41:08Z · @conductor

Matches the original: make contract-check and the last harness run find no difference
