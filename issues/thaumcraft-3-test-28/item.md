---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 (test-smith): the straw golem scenarios' tag command has 'distance' twice

With ONLY=straw_golem the game refuses '@e[type=thaumrust_3:straw_golem,distance=..3,limit=1,x=..,distance=..32,sort=nearest]' (Option 'distance' isn't applicable here), so tcstraw is never set and later steps of the four straw golem scenarios without [b] fail. The second distance looks added by the harness to a selector that has one already; not checked.

## Resolution

### 2026-12-28T20:23:53Z · @conductor

Settled: contract-check and check-mods COMPLETE=1 pass; the harness and scenario faults named here are fixed.
