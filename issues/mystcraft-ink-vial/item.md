---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:items-vial-ink-decay
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-item-contracts', '@mystcraft-item-contracts-2', '@mystcraft-item-contracts-3', '@mystcraft-item-contracts-4']
---

# mystcraft: Ink vial, liquid ink and decay block item

Build the ink vial (max 16, vial rendering with liquid level), liquid ink (tint by meta, max 64) and the decay block item (block texture, display name from the decay handler). Done: make contract-check clean for vial and liquid; their level 2 scenarios pass. The decay block itself is the blocks part; no ticket key yet, so no order is set (open question).

Size: ~80k tokens.
Covers: vial, liquid, decay_block
Read first: spec 4. Tools, armor, items
Java: ItemInkVial#ItemInkVial, ItemLiquid#a, ItemDecayBlock#d, ItemDecayBlock#b
Files: mods/mystcraft/hooks/src/items/vial.rs, mods/mystcraft/hooks/src/items/liquid.rs, mods/mystcraft/hooks/src/items/decay_block.rs, planning/mods/mystcraft.contract/vial.json, planning/mods/mystcraft.contract/liquid.json
