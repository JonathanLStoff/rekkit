---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: no renderer call for a mod's declared entity in a connected window

## Description

## Comments

### 2026-12-30T23:30:42Z · @conductor

Checked in the source: native_entity_renderers.rs has general_renderer(slot) and any_general_renderer(), and nothing outside that file calls general_renderer. TNT, items, orbs, thrown things, frames and living mobs do ask their renderer. The gap is real; the port draws the cartographer in render_level_stage.

### 2026-12-31T03:16:18Z · @conductor

Place: native_entity_renderers.rs:420 general_entity_geometry, called in game.rs:6056, draws resident rows only; a connected client keeps these entities in remote.general_entities.
