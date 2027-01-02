---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-info_book-screen
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-info-book-4', '@openblocks-info-book-3', '@openblocks-scaffold-openblocks', '@openblocks-info-book', '@openblocks-info-book-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: info_book: book screen

The book screen: the blank, intro, credits, contents and section pages in order; the misc pages with their enchantment conditions; the changelog section left out. The block and item pages come from PageBuilder, another group's content (name the dependency). Done: make contract-check clean for info_book; its L4 page scenarios pass.

Size: ~100k tokens.
Covers: info_book
Read first: spec info_book
Java: GuiInfoBook#createRoot, GuiInfoBook#addSectionPage, GuiInfoBook#func_146282_l, IntroPage#IntroPage, TocPage#addTocEntry
Files: mods/openblocks/src/gadgets/info_book_screen.rs, mods/openblocks/hooks/src/gadgets/info_book_screen.rs

## Comments

### 2026-12-30T10:39:24Z · @domain-builder

[domain-builder] partial: Same piece of code as openblocks-info-book-4: written and mostly proven; the last looks at some pages and the relog scenario are left (token budget reached).
Files: mods/openblocks/src/gadgets/info_book.rs, mods/openblocks/src/gadgets/info_book_screen.rs, mods/openblocks/src/gadgets/info_book_join.rs, mods/openblocks/hooks/src/gadgets/info_book.rs, mods/openblocks/hooks/src/gadgets/info_book_screen.rs, mods/openblocks/hooks/src/gadgets/info_book_join.rs, mods/openblocks/hooks/src/lib.rs
See openblocks-info-book-4.json: its notes and follow_ups hold for this bead too.
LEFT: contract 'book is not given again after a relog' was not played; the item, misc and most block pages were not looked at again after all pages moved 15 pixels down; Home and End are proven by unit tests only; the folder button was not clicked.

### 2026-12-30T10:39:25Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T10:51:21Z · @conductor

Committed; arrows, keys, links, tooltip, video question pass (ib2, ib4, ib5); block, item and misc pages looked at.
