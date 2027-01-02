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

# thaumrust_3: the engine notes name glue functions that are gone

planning/mods/thaumrust_3.engine/items.md:53 names casting_wand::spend_quietly and world.md:77 names research::has_requirements and client_has_requirements. They had no caller and were removed for clippy. Use Known::has_requirements(&list, key) on known() or client_known() instead. thaumcraft-3-casting-8 (spend_quietly has no caller) is settled by this too.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-share-code.
