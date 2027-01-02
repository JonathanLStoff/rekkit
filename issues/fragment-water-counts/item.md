---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# fragment: in_water counts lava as water

fluid_state non-empty is used for water; the fluid kind is not read. Fragments in lava get bubble trails and the water drag.
