---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# machine tabs and titles: long translations run out

A tab has about 77 px for its label. Seen: German Auto-Extrahieren (88 px). Computed: labels in es, et, fr, it, pl, pt_br, ru up to 146 px; the title of the auto enchantment table is 174-176 px in es, it and pt_br on a 176 px screen. In the book, 4 Russian and 1 Italian title are wider than the 180 px page and the paint brush's text is a line too long in es and ru. Check first whether the original cuts or widens them.

## Resolution

### 2026-12-31T16:33:42Z · @conductor

Same in the original: its tab is a fixed 100 px whose label takes the text's own width, its title is centred without a limit (read by the agent in OpenModsLib). Nothing changed.
