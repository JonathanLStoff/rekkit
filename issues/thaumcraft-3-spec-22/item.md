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

# thaumrust_3 spec: chunk regeneration mark is written on save, not after the steps

The spec says chunks are worked off 'then marked', but WorldTicker:44-70 marks nothing; EventHandler:96-100 writes the current regen_key each time a chunk is saved. Decide whether the port keeps that: a chunk saved while still queued is marked without its step.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
