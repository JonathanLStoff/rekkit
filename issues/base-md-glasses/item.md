---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-30
closed_by: conductor
---

# base.md: glasses sound tick belongs to gadgets, not imaginary

planning/mods/openblocks.md (ClientTickHandler line in the glasses sound claim, group imaginary) is wrong: ClientTickHandler calls SoundEventsManager.isPlayerWearingGlasses(), which checks ItemSonicGlasses: group gadgets (sonicglasses).

## Resolution

### 2026-12-30T22:05:47Z · @conductor

The outline gives the sound tick of the glasses to gadgets (sonicglasses).
