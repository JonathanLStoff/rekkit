---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# Outline and features.json: the bane does go on filled buckets, saddles and potions

BaneFlimFlam.java:12 asks only for stack size 1, not enchantable, not enchanted; nothing excludes them. The code follows the Java and the scenario shows a water bucket taking it, while the covered statement says otherwise.

## Resolution

### 2026-12-31T01:17:45Z · @conductor

Corrected in the outline, features.json and the contract with the commit of the luck group; the scenario shows a water bucket taking the bane.
