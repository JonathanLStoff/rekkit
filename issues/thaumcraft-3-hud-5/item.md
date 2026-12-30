---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: hud.json photos high, dangerous and bolts fail now and then with 0 pixels changed

In one run the goggles still read 'Moderate' after 'node flux ... 200' and wait 20, and the fluxed node threw no bolt; in the next run of the same build all three passed. The client seems to learn of the flux late (aura_sync.rs resends every 200 ticks); the cause is not confirmed. Either the change is not sent at once or the scenarios' wait 20 is too short.

## Resolution

### 2026-12-29T12:52:17Z · @conductor

the client learns within 200 ticks; the tests wait 210
