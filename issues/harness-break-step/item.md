---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: soul-shards
---

# harness: the `break` step leaves the player in pickup range of the drops

It teleports the player to 1.5 blocks from the block and moves them away only after a wait, so any scenario of any mod that counts drops on the ground after a `break` can lose them to the player on a slow machine. Standing farther off but in reach would fix them all; planning/harness.md should also say that the step moves the player.
