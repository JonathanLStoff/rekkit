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

# thaumrust_3: play the living sound when a golem is placed and when a flux event makes a wisp

ItemGolemPlacer.java:192 and AuraManager.java:874 call aO(); use_items.rs:134-175 and wisp.rs:224-233 play nothing. First confirm that aO is vanilla 1.4.7's playLivingSound.

## Resolution

### 2026-12-29T07:38:37Z · @conductor

Taken up in a tc3-late-* or tc3-recheck-* ticket.
