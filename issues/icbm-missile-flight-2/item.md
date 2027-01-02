---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: missile flight solidity uses render solidity, not the collision shape

missile.rs Air::stuff uses is_solid_render as the proxy for a block the missile hits. The host exposes block_state_collision (horizon-mod-vocab block_states.rs:281), but rekkit_hooks does not wrap it. Upgrade when a collision query is wired into the Game helpers.
