---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3 spec: Falling flux goo section and Hazards disagree with the Java

'Falling flux goo' says a layer places new goo where it lands; the Java places it only in goo under 8 layers or above a cell goo can fall into. Hazards says goo comes from spilled crucibles and alembics; no class places BlockFluxGoo except itself and its falling entity.

## Resolution

### 2026-12-27T23:07:47Z · @conductor

Settled in the spec's linking pass, or decided in thaumcraft-3-1's notes.
