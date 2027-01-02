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

# thaumrust_3: Haste gives no air speed

Severity medium. Owner: content-author. Port: content/data/thaumrust_3/enchantment/haste.json has only minecraft:movement_speed +0.015 a level. Java: EventHandler#livingTick, EventHandler.java:246-248, also sets air speed to 0.02 + level * 0.015 * 0.66, so Haste III is 0.0497 in the air, about 2.5 times normal; in the port it stays 0.02. The spec ('Enchantment definitions') left this out because there was no attribute, but hooks/src/glue/items/worn.rs now declares thaumrust_3:air_speed, a multiple of the game's air speed. Fix: add a second attribute effect on thaumrust_3:air_speed, add_value 0.495 a level (0.0099 / 0.02), and correct the spec line. With Traveller boots the original adds only 0.007 * 0.66 a level in the air (EventHandler:261-266), 0.231 on this attribute; decide whether the spec's 'one Haste for all boots' covers that too.

## Resolution

### 2026-12-28T21:43:21Z · @conductor

In tc3-haste-air / tc3-axe-shovel; guests who open doors stay as a deliberate difference (spec).
