---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# content-gen writes assets for shared_with items: remove thaumrust_3's unused tin, silver and lead nugget files

items/<name>.json, models/item/<name>.json and the item.thaumrust_3.<name> lang keys for tin_nugget, silver_nugget and lead_nugget were already in mods/thaumrust_3/content/assets before this ticket, though thaumrust_3 has no such items. make content-gen treats them as its own files and also asks for a horizon/item JSON, which would create duplicate items. It should skip outline entries with shared_with; otherwise deleting the files only lasts until its next run.
