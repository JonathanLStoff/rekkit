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

# openblocks outline: the special luggage's creeper overlay needs an owner, not a name

EntityLuggageRenderer 24 tests isSpecial() and a non-empty func_152113_b(), which the outline itself lists as the owner read; the luggage_mob attribute in features.json says 'when named with an owner'.

## Resolution

### 2026-12-30T02:34:56Z · @conductor

Corrected: the overlay asks for an owner (EntityLuggageRenderer.java 24).
