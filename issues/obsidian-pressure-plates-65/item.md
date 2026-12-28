---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: obsidian-pressure-plates-8
---

# obsidian_pressure_plates: a person decides whether textures with Mojang's exact pixels may be in a full release

The six shrouded textures are Minecraft's own colours with a changed alpha. asset-map.json marks them origin "derived", as the ticket asks, and scripts/release_plan.py does not count "derived" as original art, so they will not hold the mod on pre-releases. Decide this with Q1 (licence) before release; if they may not ship, set their origin to "original" or redraw them.
