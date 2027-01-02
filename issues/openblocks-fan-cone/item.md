---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:transport-fan-cone
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-fan-data', '@openblocks-contract-fan', '@openblocks-contract-fan-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Fan cone and push (pure Rust)

Write the cone and the push as pure Rust with unit tests, no engine calls. Angle = radians(angle - 90); apex = block centre minus cos/sin(angle) * 1.1 horizontally; base centre = block centre plus cos/sin(angle) * fanRange. An entity is in the cone when the cosine between its direction from the apex and the axis is above cos(0.6). maxForce = fanForce * power/15, so the push is at most 0.05 a tick (fanForce); force = (1 - dist/fanRange) * maxForce, added on x and z only, never on y. No other velocity cap: the cap is fanForce, as in the original. Search box: block column y-2 to y+3, grown by fanRange on every side. Unit tests cover the cone edge, the range end, power 0 and 15, and the 0.05 maximum. Done: the unit tests pass; make contract-check clean for fan_push.

Size: ~90k tokens.
Covers: fan_push
Read first: spec fan, settings (Config, categories `dropblock` and `fan`)
Java: TileEntityFan#isLyingInSphericalCone, TileEntityFan#getEntitySearchBoundingBox, TileEntityFan#func_145845_h
Files: mods/openblocks/src/transport/fan_push.rs

## Comments

### 2026-12-30T06:11:09Z · @domain-builder

[domain-builder] done: The cone test and the push strength of the fan.
Files: mods/openblocks/src/transport/fan_push.rs
Unit tests pass. Played with steps of mine on a fan that really faces the target: an armour stand 3.5 blocks east is pushed, not without power and not 11 blocks away; a pig in front of a fan at angle 0 moves to -z. All passed.

## Resolution

### 2026-12-30T06:11:09Z · @conductor

The cone test and the push strength of the fan.
