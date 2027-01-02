---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: nether-ores-8
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: config.json's 'free no hellfish' scenarios stand on stone

'40 ores mined and 40 removed' and '48 coal ores mined apart [b]' in planning/mods/rusty_nether_ores.contract/config.json assert no hellfish over a stone floor. One wrongly freed can now hide in the floor before the count and pass. Use obsidian, or count infested_stone. Outside this ticket's four files.

## Resolution

### 2026-12-28T01:53:53Z · @conductor

Both scenarios now stand on obsidian.
