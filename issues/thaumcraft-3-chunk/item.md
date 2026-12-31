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

# thaumrust_3: chunk_regeneration contract B says no command sets the regeneration switches, but config set exists

planning/mods/thaumrust_3.contract_b/chunk_regeneration.json notes COMMAND NEEDED and covers only the 'once' half of its attribute. The unload, config set, load sequence in ore_veins.json can show the switched-on half.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

In the spec's Test commands section; built by lk-test-commands and o3-regen.
