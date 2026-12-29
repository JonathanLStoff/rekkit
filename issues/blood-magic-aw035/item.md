---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_b-routing-phantom-hands
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-output', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-ritual', '@blood-magic-acts', '@blood-magic-contracts-19', '@blood-magic-contracts-20']
---

# blood_magic: AW035: Orchestra of the Phantom Hands

Every 20 world ticks: up to 4 output buffer chests at (2,0,2),(-2,0,2),(2,0,-2),(-2,0,-2) are scanned for focus stacks; input buffer chests at (1,0,0),(-1,0,0),(0,0,1),(0,0,-1) feed matching items into the output chest, limited by maximumAmount. No essence check and no syphon. Guard the null newStack at line 143 (original dereferences without a test).

Size: ~200k tokens.
Covers: ritual_phantom_hands
Read first: spec Framework, AW035PhantomHands
Java: RitualEffectItemRouting#performEffect, RitualEffectItemRouting#getRitualComponentList
Files: mods/blood_magic/src/ritual/routing.rs
