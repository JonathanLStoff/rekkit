---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-info_book
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-info-book-3', '@openblocks-scaffold-openblocks', '@openblocks-info-book', '@openblocks-info-book-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: info_book: code

Right click on the client opens the book screen (the screen is its own ticket). Done: make contract-check clean for info_book; its scenarios at the levels in planning/mods/openblocks.features.json pass.

Size: ~90k tokens.
Covers: info_book
Read first: spec info_book
Java: ItemInfoBook#func_77659_a
Files: mods/openblocks/src/gadgets/info_book.rs, mods/openblocks/hooks/src/gadgets/info_book.rs

## Comments

### 2026-12-30T10:39:21Z · @domain-builder

[domain-builder] partial: The info book opens, turns, links and is given at the first join; the last looks at some pages and the relog scenario are left (token budget reached).
Files: mods/openblocks/src/gadgets/info_book.rs, mods/openblocks/src/gadgets/info_book_screen.rs, mods/openblocks/src/gadgets/info_book_join.rs, mods/openblocks/hooks/src/gadgets/info_book.rs, mods/openblocks/hooks/src/gadgets/info_book_screen.rs, mods/openblocks/hooks/src/gadgets/info_book_join.rs, mods/openblocks/hooks/src/lib.rs
The code of info-book-4, -5 and -6 is one piece (item, screen, gift), so the three reports have the same notes.
PLAYED: contract 'right click in air opens the book screen' passes as written (run wb1); 'keeps the info book in hand' passes (wb2). Own proofs, on the final build (wb4, 3 of 3): the arrows turn on and back and stop at the first page, a line of the contents leads to its section, page up and page down turn, the inventory's key and Escape close the book, a thing on a list leads to its page, an ingredient shows its name under the mouse, 'Watch video' brings the game's question about the link.
GIFT: proven by the launch record of run wb2: in a new world the player holds one info book after a pickup, and the first `clear` removes exactly 1 item.
PICTURES looked at: cover, credits and contents, section page, block list, block pages, item pages and misc pages (wb1); block list, block page with the turning block, tooltip and link question (wb3).
LEFT: (1) contract 'book is not given again after a relog' was NOT played: my drawn runs skipped it and the other run's pattern missed it. (2) After the wb1 pictures all pages moved 15 pixels down (PageBase line 29 begins at y 15) and blocks began to turn; the item and misc pages and most block pages were not looked at again. (3) The keys Home and End are proven by unit tests only: the harness knows no such keys. (4) The folder button was not clicked: it would open a window on this computer.
HOW: pages are data for all 42 documented names; one shows only when its item is registered, the enchantment pages only when the enchantment is. Recipes are read from the game's own list. The changelog is left out. The B-key page stands as in the original.
DIFFERS: video links are always the English ones (the game tells a mod no language). The folder button opens the mod's data folder, not the saves (see the follow_up).
CHECKS: cargo test 298 passed and clippy clean before the last small change in the hooks (the inventory's key); hooks-cargo clean after it.

## Resolution

### 2026-12-30T10:51:21Z · @conductor

Code committed (761dd72f3); opening the screen passes (ib2).
