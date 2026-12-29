---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: spell_table block registration not confirmed in mod content

spell_items registers block_part on blood_magic:spell_table; no src or hooks file names spell_table, so check the block exists in the content registry.
