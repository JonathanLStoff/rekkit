---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:egg-mini-me-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: mini_me: contract (writer B)

Write the contract file for mini_me from the spec and the Java: its box 0.6 by 0.95, rider offset 1.1, child, max health 10, speed 0.3, never despawns, drops nothing, the goal order and priorities, and a scenario per attribute of planning/mods/openblocks.features.json: owner saved and restored, pick-up within 10 blocks for the owner only, cooldown 1200 after a dismount, break every 4 ticks on a flower or torch, name tag changes the owner. Done: the file is valid JSON and make contract-check MOD=openblocks OWNER=test-smith is clean for mini_me.

Size: ~80k tokens.
Covers: mini_me
Read first: spec mini_me, mini_me: AI
Java: EntityMiniMe:48-150, EntityAIPickupPlayer:11-72, EntityAIBreakBlock:21-122
Files: planning/mods/openblocks.contract_b/mini_me.json

## Resolution

### 2026-12-30T02:34:56Z · @conductor

No second copy: the person decided on 2026-12-29 that one Opus writer makes the rest; the file is landed and merged.
