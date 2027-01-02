---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# features.json: wrench display name is 'Wrench', the original's lang name is 'Big Metal Bar'

Decision 8 of the outline: display names are the original's own (item.openblocks.wrench.name=Big Metal Bar in the jar's en_US.lang). The contracts now set name 'Big Metal Bar', but the outline still says 'Wrench'.

## Resolution

### 2026-12-30T01:25:32Z · @conductor

Corrected: Big Metal Bar, from the jar's language file.
