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

# thaumrust_3: an arcane plate's guests open a door, which the original never lets them do

Severity low; a decision, then a one-line change or a spec note. Owner: spec-writer, then domain-builder. Port: src/warding.rs:205, Ward::shares_people, asks other.may_use(person), so people on the plate's guest list count. Java: BlockArcaneDoor.java:274 and 284 test to.accessList.contains(u) with a bare name, while the entries are stored as 0name or 1name (see 167-168 and 259), so the test never matches and only the plate's owner counts. It looks like a bug of the original. Recommended: keep the port's behaviour and record it in the spec as a deliberate fix.

## Resolution

### 2026-12-28T21:43:21Z · @conductor

In tc3-haste-air / tc3-axe-shovel; guests who open doors stay as a deliberate difference (spec).
