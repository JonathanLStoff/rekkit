---
created: 2026-12-28
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: gravity-gun-2-2
closed: 2026-12-29
closed_by: conductor
---

# gravity_gun: check whether a missing sound is logged as ERROR or only as a warning

The harness fails only on ERROR/FATAL/panic lines. If Horizon logs an unknown sound event at a lower level, the fallback the ticket asks for catches nothing.

## Resolution

### 2026-12-29T06:45:21Z · @conductor

Settled without a game: all five sounds of sounds.json have their .ogg, the hooks name only those and minecraft:block.stone.place, and no game log of this session has a missing-sound line.
