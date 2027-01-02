---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# content_gen: skip contract items that another mod supplies

make content-gen MOD=thaumrust_3 creates models, item files and lang keys for tin_nugget, silver_nugget and lead_nugget (tin_nugget's contract has shared_with), which the port leaves to other mods. Every full run brings them back.
