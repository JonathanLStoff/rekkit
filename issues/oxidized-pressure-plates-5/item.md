---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: obsidian-pressure-plates-12
---

# oxidized_pressure_plates: 6 textures are marked origin 'original', so release_plan holds the release

release_plan.py says: hold 0.1.5, 6 original copied asset(s) remaining. asset-map.json marks the 6 shrouded textures 'original' from vanilla block textures; the README says they are vanilla pixels made transparent and that no file of the original mod is included. Replace them (make assets-inf) or have a person decide on the marking.
