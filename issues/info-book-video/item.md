---
created: 2026-12-31
updated: 2026-12-31
type: feature
status: done
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# info book: video links are always the English ones

info_book.rs says the game tells a mod no language, but the client_language hook exists (make hook-find TEXT=language). Check what the original's link takes.

## Resolution

### 2026-12-31T16:33:42Z · @conductor

The link takes the game's language as en_US or de_DE like the original's (unit test, 2d07a8b23). No link was opened.
