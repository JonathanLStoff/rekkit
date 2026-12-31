---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: the agent's break command should report an entity in the way

step_break in horizon/crates/horizon-client/src/game/runtime/agent/mod.rs checks only the block pick, so with a mob between the player and the block it swings at the mob until it times out with 'timed out before the block broke'. Naming the entity in the error would have shown the cause at once.
