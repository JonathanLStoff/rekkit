---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: low
epic: soul-shards
labels:
- mod:oxidized_shards
- step:8
- role:test-smith
---

# oxidized_shards: shift-click a full stack of 64 through the soul forge

The forge's shift-click scenarios (planning/mods/oxidized_shards.contract/soul_forge.json) move whole stacks of 1 to 9 items and count them; all pass live. None moves a full stack of 64.

Add a scenario: give 64 iron ore, open the forge, shift-click the stack in, and count forge and inventory together: 64 in all, none lost or doubled. Do the same with an output of 64 shift-clicked out.

Done when: both pass in the live game.
