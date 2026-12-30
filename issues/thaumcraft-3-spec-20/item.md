---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3 spec: decide the smart tallow golem's second slot

The spec wants a second slot at (144, 48) included in shift-click, but EntityGolemTallow:32,77,81 gives the inventory one slot while ContainerGolemTallow:12-14 adds a slot for index 1, past the end of the array. ItemGolemPlacer:155 also leaves the tallow golem with the intelligence core out of the creative list. The port needs a two-slot inventory or no second slot; no scenario tests it until that is decided.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
