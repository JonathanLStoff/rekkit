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

# features.json: info_book name is 'Info Book' but the game's display name is 'World Domination with OpenBlocks'

planning/mods/openblocks.features.json (entry info_book, name 'Info Book') disagrees with the original's lang file, item.openblocks.info_book.name=World Domination with OpenBlocks (OpenBlocks-1.7.10-1.6.jar, assets/openblocks/lang/en_US.lang). Issues made from the outline would show the wrong name.

## Resolution

### 2026-12-30T01:23:02Z · @conductor

Corrected, and every other display name of the outline now comes from the jar's language file.
