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

# thaumrust_3: spec should say empty scribing tools stay at damage 50

ResearchManager#consumeInk uses tools only while damage < max, and 1.4.7 breaks an item only past its maximum, so after 50 uses the tools stay, empty, and an ink sac refills them. Modern durability would break them on the fiftieth use. The spec only says '50 uses'.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
