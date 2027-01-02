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


# thaumrust_3: block obsidian_totem

Differs from the original (scenario), for test-smith:
- scenario 'obsidian_totem B: TNT between it and stone destroys only the stone [b]' (level 3) is a placeholder: nothing it reads (expect_message, expect_data, ctl expect or a block-state expect_block) can change when the block works. It passes for a block that does nothing, so it proves nothing about withstands a TNT explosion

Recheck: make contract-check MOD=thaumrust_3

## Resolution

### 2026-12-30T02:41:13Z · @conductor

Matches the original: make contract-check and the last harness run find no difference
