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

# thaumrust_3: fix in the spec how notes, discoveries and the cheat sheet store their data

The spec gives no component form for the research key, aspects and progress, or for the cheat sheet (damage 42 in the original). Contract B had to choose custom_data={tcr:[...]} and custom_data={cheat_sheet:1b}; the two contracts and the port must agree on one.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
