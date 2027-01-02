---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: decide whether flux goo spreads sideways

BlockFluxGoo#tryToSpread and EntityFallingFluxGoo ask BlockFluxGoo#b(world,x,y,z), overridden to return false, so as decompiled goo never spreads and a layer landing on bare ground is lost. bl-flux-goo keeps that behind one constant.

## Resolution

### 2026-12-27T22:49:08Z · @conductor

Decided: keep the original. Flux goo does not spread sideways and a layer landing on bare ground is lost, as in the 1.4.7 code; planning/classic-bug-policy.md lists no fix. bl-flux-goo keeps it behind its one constant.
