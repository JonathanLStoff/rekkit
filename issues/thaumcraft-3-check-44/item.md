---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: check the arcane ear's instrument list against the game's data

Severity low, NOT VERIFIED. Owner: domain-builder for the list, hook-engineer if the engine can tell. Port: mods/thaumrust_3/src/arcane_ear.rs, NOT_STONE and instrument_below(). Everything in the tag mineable/pickaxe that is not listed counts as basedrum. From memory of the current game, lodestone, ancient_debris, packed_mud and crafter are harp and heavy_core is snare, while the port gives basedrum for the first four and harp for heavy_core. Where the list is wrong the ear never hears a note block on the same kind of block. Java: TileSensor:49 compares the event's instrument with updateTone (89-107). Fix: compare the list with the instrument column of block-behaviours.json (horizon-world level/data.rs:1094) in the installed game data, and consider a follow-up 'horizon: tell mods a block state's instrument'.

## Resolution

### 2026-12-28T21:52:24Z · @conductor

In tc3-blocks-points.
