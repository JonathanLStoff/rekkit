---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-info_book-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-info-book', '@openblocks-info-book-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: info_book: content (item file, recipe, model)

Item file (texture info_book, creative tab), recipe shapeless clay_ball + book. Done: make contract-check clean for info_book at the content level.

Size: ~40k tokens.
Covers: info_book
Read first: spec info_book
Files: mods/openblocks/content/items/info_book.json, mods/openblocks/content/recipes/info_book.json, mods/openblocks/content/models/item/info_book.json

## Comments

### 2026-12-30T10:39:18Z · @content-author

[content-author] done: Info book: item, item model, recipe, creative tab, page-turn sound and the video button's text.
Files: mods/openblocks/content/data/openblocks/horizon/item/info_book.json, mods/openblocks/content/data/openblocks/recipe/info_book.json, mods/openblocks/content/assets/openblocks/items/info_book.json, mods/openblocks/content/assets/openblocks/models/item/info_book.json, mods/openblocks/content/assets/openblocks/sounds/pageturn.ogg, mods/openblocks/content/assets/openblocks/sounds.json, mods/openblocks/content/assets/openblocks/lang/en_us.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/asset-map.json
PLAYED as written (run wb2, without a window, 6 scenarios with one of mine, 0 failed): registered and given; right click keeps the book in hand; the three crafter recipes. make check-mods: OK, run after the last content change.
NOT PROVEN: the item in a slot was not looked at in a picture. The sound was never heard: a person has to judge openblocks:pageturn.
SHARED FILES, only own lines: sounds.json `pageturn`, asset-map.json pageturn.ogg (from OpenModsLib), en_us.json `openblocks.gui.watch_video` (OpenModsLib's `openmodslib.gui.watch_video`), creative tab after sonicglasses.

## Resolution

### 2026-12-30T10:39:18Z · @conductor

Info book: item, item model, recipe, creative tab, page-turn sound and the video button's text.
