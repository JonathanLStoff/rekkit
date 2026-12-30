---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: angry zombies and giants get modern leader health and reinforcements on Hard

MUST-FIX. zombies.rs:283 lets the engine's zombie finish run for natural spawns: on Hard up to 5% get 2 to 5 times their health (Java: always 25 and 60) and each can call a copy of itself when hit; their follow range varies too. Remove those modifiers and the spawn_reinforcements base after the spawn, set health back to the maximum, and keep gear and door breaking. Needs a test of a natural spawn on Hard.

## Resolution

### 2026-12-29T19:58:09Z · @conductor

Same as tc3-fix-hard, which fixes it.
