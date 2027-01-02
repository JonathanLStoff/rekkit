---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: confirm the tower chest's stack count, 4-9 or 4-8

The Java passes 4 and 9 to Forge's ChestGenHooks. From memory, its getCount adds nextInt(max - min), which never reaches 9. Forge's source is not in the archive; the contract follows the spec's 4 to 9.

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-things.
