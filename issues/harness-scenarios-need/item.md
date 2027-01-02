---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-2-2
---

# harness: scenarios need settings files, also changed while the game runs

All of settings.json and grab_blacklist_tag.json (fuel, keys and gun model files use the key too): scenario key `settings` {"table.key": value} written to config/ before the game starts, {} for no files, and a step of the same name mid-game. No documented step does this.
