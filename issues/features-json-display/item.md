---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# features.json: display names of map_memory and assistant_base differ from the jar's lang

features.json names 'Map Memory' and 'Assistant Base'. assets/openblocks/lang/en_US.lang in OpenBlocks-1.7.10-1.6.jar gives item.openblocks.map_memory.name=Map Memory Module and item.openblocks.assistant_base.name=Assistant's base. The contracts now use the lang names.

## Resolution

### 2026-12-30T01:21:26Z · @conductor

Corrected from the jar's language file (also Map Controller Module).
