---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: draw the essentia inside the arcane alembic

BlockCrucibleRenderer:46-59 draws a coloured, lit box that rises with the amount (0.275..0.725 wide, from 0.25 up by amount/16*0.5625). Our render_essentia.rs:29-42 has no look for the alembic, so a full one looks empty. The contents already reach the client. Add a scenario that compares an empty and a filled alembic's picture.

## Resolution

### 2026-12-29T08:53:45Z · @conductor

Taken up in tc3-fix-draw, tc3-fix-loot or tc3-recheck-b6.
