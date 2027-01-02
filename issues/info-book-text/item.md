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

# info book: text without spaces (Chinese) runs off the page

wrap() in mods/openblocks/src/gadgets/info_book_screen.rs breaks only at spaces. The original (OpenModsLib GuiComponentLabel#getFormattedText) uses the font's listFormattedStringToWidth, which breaks inside a word too. Seen in run lgzh (photo_b2, photo_m1, photo_m3, photo_tip); 25 texts in zh_cn by computation.

## Resolution

### 2026-12-31T16:33:42Z · @conductor

Text breaks as the original's font does, inside a word too (unit tests, 2d07a8b23). Run bk6 played 3 scenarios in Chinese; the photo of the page fits.
