---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# horizon: a host call to set a stack's damage value (the golden eye's damage, a write as well as the read), or confirm the item's durability setter

hook-find for 'set damage', 'stack damage' and 'damage value' found wear, the default durability and item_default_component only; the eye's damage 0-100 needs a setter or it goes into a Damage tag shown with item_bar

## Resolution

### 2026-12-29T23:09:30Z · @issuectl

Not a gap: ItemStack::set_damage.
