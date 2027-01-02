---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: soul-shards-8
---

# planning/harness.md: tick step and /setblock air are described wrongly

'What makes a scenario fail by itself' still asks for a wait long enough for the steps after 'tick step <n>' (the step now waits itself), and says /setblock over a block runs its removal behaviour, which the replay showed is only so with 'destroy' for a block entity's drops. It also does not mention the item /give leaves at the player while the game is frozen.
