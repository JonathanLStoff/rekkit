---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
closed: 2026-12-31
closed_by: conductor
---

# openblocks: a warning in the game's log that a mob built off a game thread keeps no mod goals

## Description

## Resolution

### 2026-12-31T05:45:37Z · @conductor

Read: the warning is about goals an entity part registers when a mob is built (horizon-mod-vocab parts/entities.rs:48). Ours register none there; the luggage (only_floats) and the Mini Me set their goals in every tick. Harmless.
