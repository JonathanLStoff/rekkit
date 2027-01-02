---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: fix the flux_goo state property as `layers` 1-8 in the spec

The falling flux goo scenarios in contract_b place and read thaumrust_3:flux_goo[layers=1..8]. I found no property name in the outline or the spec sections I read, so the builder and the other contracts could pick another name or range, and the scenarios would then fail for the name alone.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
