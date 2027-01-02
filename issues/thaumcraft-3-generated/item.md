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

# thaumrust_3: the generated cluster recipe in src/recipes/bonus.rs must give 2.0 experience

bonus.rs:176 builds the metal cluster smelting recipe with "experience": 1.0. The test coppers_file_is_the_same_recipe compares it with native_copper_cluster.json, now 2.0, so agent-gate fails until the line is 2.0. Then rerun agent-gate: its steps after this test have not run.

## Resolution

### 2026-12-28T21:24:00Z · @conductor

In tc3-notes-tint / tc3-jar-weather.
