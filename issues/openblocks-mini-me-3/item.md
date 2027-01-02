---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:egg-mini-me
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-mini-me', '@openblocks-mini-me-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: mini_me: entity, owner, save and spawn data

The mini me entity without its AI and skin. mini_me.rs: registered as mini_me, box 0.6 by 0.95, rider offset 1.1, child, max health 10, movement speed 0.3, never despawns, drops nothing; the owner profile saved as Owner (read also as owner name, OwnerUUID, Owner) and pickupCooldown as an int; spawn data sends the profile; the owner's change is a payload to the clients. The name lookups run off the tick (no freeze). hooks/src/egg/mini_me.rs: spawn, save and load, owner payloads, the goal registration points for the AI ticket. Done: the entity spawns from the egg with its owner, the owner survives save and load, and contract-check is clean for mini_me apart from the AI and skin scenarios.

Size: ~150k tokens.
Covers: mini_me
Read first: spec mini_me, Engine features
Java: EntityMiniMe:48-150, EntityMiniMe:151-266
Files: mods/openblocks/src/egg/mini_me.rs, mods/openblocks/hooks/src/egg/mini_me.rs

## Comments

### 2026-12-31T03:15:16Z · @domain-builder-pro

[domain-builder-pro] partial: the mob, its owner and rest written; not yet proven in the game
Files: mods/openblocks/src/egg/mini_me.rs, mods/openblocks/hooks/src/egg/mini_me.rs
Interim report: build 1 (native-050b304-33ff4df87b12) is made, run egg_u1 is still going, no result read yet. Nothing is claimed as passed. Template wolf, not cow: the engine takes only a fixed list of living templates.

## Resolution

### 2026-12-31T04:40:47Z · @conductor

In e6a6868c7. Compared with EntityMiniMe; health, box, owner, cooldown and reload passed in egg_u7 and egg_u8.
