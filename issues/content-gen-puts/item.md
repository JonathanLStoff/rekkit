---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# content-gen puts the tin, silver and lead clusters back into thaumrust_3's static creative tab

make content-gen appended all six clusters to creative_tab/thaumrust_3.json once their item files existed. Another run naming these items, or the whole mod, will probably re-add the three conditional ones; it needs a way to mark an item as not in the static tab.
