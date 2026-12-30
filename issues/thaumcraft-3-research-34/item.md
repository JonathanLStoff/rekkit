---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: research button must look unusable during the 150 ms after a press

GuiResearchTable:145 draws (241, 15) while butcount is in the future. PAUSED is private in hooks/src/glue/blocks/research_table.rs and button_usable leaves it out. Add there a `pub fn paused() -> bool` and use `button_usable(..) && !paused()` in the draw function of research_table_screen.rs. Do not put it into button_usable: screen_click calls that while it holds the PAUSED lock.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-wire-5.
