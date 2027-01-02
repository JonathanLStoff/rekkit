---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# horizon: a hook for a block entity removed without its break (setblock, another mod)

The golden egg's lifted blocks must fall when its tile entity is removed in any way, not only on break, unload or server stop. Hook-find tried: block entity removed, unload; none found for the removal. Gap per the policy: the port covers unload and stop only.

## Resolution

### 2026-12-29T23:03:15Z · @issuectl

Not a gap: pre_remove_side_effects.
