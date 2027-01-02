---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: unit tests for chunk regeneration with a switch on

No scenario can show it: every saved chunk is marked with the current key (EventHandler:97-100), so an old chunk needs a changed config between two sessions. The scenario that covers the attribute passes on a port that never regenerates. The list is in chunk_regeneration.json's notes.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-unit-tests.
