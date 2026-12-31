---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# rustpower_2: rubber_log is missing from the minecraft:logs item tag

rustpower_2:rubber_log is in data/minecraft/tags/block/logs.json, but no item tag of the mod has it, so recipes and other mods that ask for the item tag do not take it.
