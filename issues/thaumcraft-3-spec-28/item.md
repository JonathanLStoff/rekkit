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

# thaumrust_3 spec: the main aspect on a tie is not 'the first' in the original

ObjectTags:8 keeps aspects in a HashMap keyed by an enum, so which aspect wins a tie is not fixed. 'Research entries' should say the port chooses the first listed. The ties are the lists under main in contract B.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
