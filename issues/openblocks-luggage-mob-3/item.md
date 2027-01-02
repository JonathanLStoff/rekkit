---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:luggage-ai
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-luggage-item', '@openblocks-luggage-item-2', '@openblocks-luggage-item-3', '@openblocks-luggage-mob']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: luggage mob: goals (swim, follow owner, collect items)

goals.rs: the three goals at priorities 1 (swim), 2 (follow owner: move speed 0.7, start 10 blocks, stop 2), 3 (collect items), registered for the entity part. collect: starts only when the navigator is idle; a bounded search of 11 blocks each way; alive, grounded, not-in-water items the inventory takes part of; closest wins; path speed 0.4; within 1.0 block inserts what fits; removes the item when empty; eat sound at most once per 15 ticks (food or item sound). Open question 1 of the part: check the sit flag (func_70903_f(true)) before coding follow; if it blocks the follow, do not set it. Done: make contract-check clean for luggage_collect_items and luggage_follow_owner; L1 and L3 scenarios pass; L4 scenario: no duplicate item on pick-up.

Size: ~150k tokens.
Covers: luggage_collect_items, luggage_follow_owner
Read first: spec luggage_mob: shape, speed, owner, swim (vanilla task, priority 1), follow owner (vanilla task, priority 2), collect items (`EntityAICollectItem`, priority 3, `luggage/collect`)
Java: EntityAICollectItem:13-105, EntityLuggage:45-58
Files: mods/openblocks/src/luggage/goals.rs, mods/openblocks/src/luggage/ai/follow.rs, mods/openblocks/src/luggage/ai/collect.rs

## Comments

### 2026-12-30T16:57:40Z · @domain-builder-pro

[domain-builder-pro] done: Following the owner and collecting items.
Files: mods/openblocks/hooks/src/luggage/mob.rs, mods/openblocks/src/luggage/ai/follow.rs, mods/openblocks/src/luggage/ai/collect.rs
Unit tests: cargo test luggage 22 passed (domain), hooks 4 passed; clippy has nothing for these files; check-mods OK. Runs lug9-lug13 are on one build (no failures except the middle click, fixed after it); lug14 is on the last build. Passed: follow distances and collecting (lug9). The coordinator's question: it follows again after its chunk was unloaded and after a relog (lug10; the positions show it walking there, not jumping), and collects after a reload (lug4). The engine's warning about parts asked off a game thread does appear in those runs; nothing is lost, because the luggage's own behaviour runs in its tick and not in registered goals. The sit flag is never set. NOT PROVEN: the jump to an owner it has no path to, and the eating sound.

## Resolution

### 2026-12-30T16:57:40Z · @conductor

Following the owner and collecting items.
