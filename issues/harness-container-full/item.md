---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: low
epic: soul-shards
labels: [tooling]
---

# harness: container says 'container is full' for a mod's empty block

The control command `container X Y Z minecraft:iron_ore 24` on an oxidized_shards:soul_forge placed just before (3 empty slots) answers {"error": "container is full"}.

Seen in build runs s1 and s2 of oxidized_shards, for example part s1_4, scenario "24 iron ore stop at 63 fragments, and go on by themselves when the output is emptied": `container 2145 100 1024 minecraft:iron_ore 24`. `item replace block X Y Z container.0 with ...` works on the same block, and the scenarios use that now.

Cause unknown: the harness, Horizon's control command, or how a mod's block entity offers its slots.

Done when: the cause is known and planning/harness.md says which command to use for a mod's own block.
