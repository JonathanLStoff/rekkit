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

# Spec: say that the crystal capacitor reaches nodes within their full base level, not base / 4

Spec 'Crystal Capacitor block entity' says 'the first node in range' and 'Aura node engine' defines serving as base / 4. TileCrystalCapacitor#g uses AuraManager#getAurasWithin, whose influence is baseLevel blocks (AuraManager.java:235-242). A builder following the spec would use a quarter of the range.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
