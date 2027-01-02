---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: soul-shards-8
---

# Tooltip lines with colour 0xAA_AAAA (opacity 0) in six other mods and the template

Same value as the invisible soul shard lines. Found by search, not seen in the game: applied_energistics hooks/src/glue/looks.rs:11 and pages.rs:143, buildrust hooks/src/lib.rs:48, computercraft hooks/src/lib.rs:36, inrustrialcraft_2 hooks/src/glue/consumables.rs:156, crops.rs:355 and items.rs:91, railcraft hooks/src/glue/tools.rs:13, rustpower_2 hooks/src/lib.rs:1084, and example_mod hooks/src/lib.rs:18, which new mods copy. Each should be 0xFFAA_AAAA; a shared opaque tooltip grey in crates/rekkit_hooks would stop it coming back.
