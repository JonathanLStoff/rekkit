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

# spec-writer: openblocks pointer duplicates rustpower_2's pointer in make contract-check

make contract-check MOD=openblocks says rustpower_2 already ports pointer. The OpenBlocks pointer is MetaPointer (cannon aimer, sneak right-click stores lastPoint for an IPointable cannon). Decide: mark it "shared_with" or give "not_shared" with the reason in the item's contract entry. Writer A did not decide this, because it needs RedPower's pointer, which is outside this mod.

## Resolution

### 2026-12-30T01:06:03Z · @conductor

Decided: not shared. RedPower's pointer is a crafting part without use; this one aims a cannon and stacks to one. In the contract's not_shared.
