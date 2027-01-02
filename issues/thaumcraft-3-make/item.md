---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: make sure a ticket covers the potion and filled jar aspects added at look-up

ThaumcraftCraftingManager#getObjectTags:407-474 merges a filled jar's aspect, 1 Water for any potion and aspects per potion effect after the table look-up, then culls again. The contract's Swiftness scenario needs it (2 Magic, 3 Motion). aspects/bonus.rs may be meant for it; I did not check its ticket.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket o3-bonus (its text names this issue).
