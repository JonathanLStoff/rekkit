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

# thaumrust_3: crystal clusters need a native sound_type part for the mod's crystal sound

BlockCrystal:24 uses the 'crystal' step sound. properties.sounds only takes a vanilla block (horizon-mod-package content.rs:2665), so the JSON stays on minecraft:glass. Horizon has the BlockPart method sound_type; the mod does not use it yet. The sound event thaumrust_3:crystal exists. The crystal core and capacitor also name minecraft:glass; check whether they share BlockCrystal's sound. Owner: glue/hooks.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-crystal-sound.
