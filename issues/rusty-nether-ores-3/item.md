---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: gravity-gun-2-2
---

# rusty_nether_ores: the armed ore's renderer is probably never called

It is a declared general entity with a registered renderer, the case the engine does not draw. Read from the code, not seen in the game.

## Comments

### 2026-12-29T08:15:57Z · @conductor

Correction: the armed ore is not affected. Its renderer draws nothing on purpose, as the original does (checked in the source by the tooling session).
