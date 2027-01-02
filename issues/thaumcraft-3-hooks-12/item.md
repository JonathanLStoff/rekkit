---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: hooks crate fails clippy with -D warnings

About 30 errors, none in the infusion altar's files. Seen: useless conversion in glue/blocks/crucible.rs:86, collapsible if in glue/entities/special_items.rs:791, and functions without a caller yet: casting_wand::spend_quietly, research::has_requirements, research::client_has_requirements, villager::spawn_wizard.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-share-code.
