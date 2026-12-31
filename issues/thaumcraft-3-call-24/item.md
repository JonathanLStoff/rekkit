---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: call the shared wear functions from the wands

attack_wands::wear (fire, lightning, frost, excavation) and wear_slot (equal trade, whose wand may be in an unselected slot) have no caller yet, so clippy on the hooks crate reports them and their helper after_frugal as never used. Tickets thaumcraft-3-wands, thaumcraft-3-wand, thaumcraft-3-wand-3 and the excavation ticket should call them, with pulls() for the held pulls.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-wire-5.
