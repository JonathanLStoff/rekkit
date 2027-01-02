---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:egg-mini-me-ai
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-mini-me-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: mini_me: pick-up, ride, break a flower or torch, wander

The mini me's goals, in the order and priorities of the spec. mini_me_ai.rs: pick-up (cooldown 0 and navigator idle; owner's UUID within 10 blocks, not riding; walk at 1.0; ride under 1 block), the cooldown of 1200 ticks after a dismount, the break goal (every 4 ticks with the entity-id offset; 20 tries within 8 blocks; flower or torch; the break event for a fake player; the drop of the block's item; no pick-up of it), swimming, wander at 1.0, watch closest within 6, look idle; the ridden arms. hooks/src/egg/mini_me_ai.rs: mob_add_goal registrations with mutex 3 for pick-up and break, the break event (break_block, cancel), the fake player (fake_player). Done: the mini me walks to its owner, carries them, puts them off after 60 seconds, breaks a flower or torch near it and drops the item, and a cancelled break leaves the block.

Size: ~150k tokens.
Covers: mini_me
Read first: spec mini_me: AI, Engine features
Java: EntityAIPickupPlayer:11-72, EntityAIBreakBlock:21-122
Files: mods/openblocks/src/egg/mini_me_ai.rs, mods/openblocks/hooks/src/egg/mini_me_ai.rs

## Comments

### 2026-12-31T03:15:20Z · @domain-builder-pro

[domain-builder-pro] partial: pick-up and break written; not yet proven in the game
Files: mods/openblocks/src/egg/mini_me_ai.rs, mods/openblocks/hooks/src/egg/mini_me_ai.rs
Interim report: build 1 (native-050b304-33ff4df87b12) is made, run egg_u1 is still going, no result read yet. Nothing is claimed as passed.

## Resolution

### 2026-12-31T04:40:48Z · @conductor

In e6a6868c7. Compared with EntityAIPickupPlayer and EntityAIBreakBlock; passed in eg2, eg3, eg5, egg_u8.
