---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: find out why the wearer of explosive armour died in run kkd2

kk13 ended with health 0 on the last build. Knocked off the platform, or harmed by the own blast? The second would break the rule that it never harms its wearer. See the notes.

## Resolution

### 2026-12-30T19:20:30Z · @conductor

A fall: log "doomed to fall by Pig", dead at y 63 after the plain hit pushed the player off. With knockback resistance the scenario passes (ks2).
