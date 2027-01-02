---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks outline and spec say the squeegee stacks to 64; the Java sets 1

ItemSqueegee.java line 17 calls this.func_77625_d(1) (setMaxStackSize(1)). The features attribute 'registered, default stack size 64, no metadata' and the spec section squeegee ('default stack size (64)') are wrong. The contract sets max_stack 1 and the scenario asserts two separate stacks.

## Resolution

### 2026-12-30T02:02:32Z · @conductor

Corrected in the outline and the attribute: the squeegee stacks to 1 (ItemSqueegee.java line 17).
