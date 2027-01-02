---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-info-book-join
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-info-book-4', '@openblocks-info-book-3', '@openblocks-info-book', '@openblocks-info-book-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Info book given at first join

On a player's first join (spamInfoBook on, server side), give one info book (or drop it at the feet if full) and set givenManual in the OpenBlocks persistent tag. Done: L3 scenarios for info_book_join pass.

Size: ~40k tokens.
Covers: info_book_join
Read first: spec info_book_join
Java: EntityEventHandler#onEntityJoinWorld
Files: mods/openblocks/src/gadgets/info_book_join.rs, mods/openblocks/hooks/src/gadgets/info_book_join.rs

## Comments

### 2026-12-30T10:39:27Z · @domain-builder

[domain-builder] partial: Same piece of code as openblocks-info-book-4: written and mostly proven; the last looks at some pages and the relog scenario are left (token budget reached).
Files: mods/openblocks/src/gadgets/info_book.rs, mods/openblocks/src/gadgets/info_book_screen.rs, mods/openblocks/src/gadgets/info_book_join.rs, mods/openblocks/hooks/src/gadgets/info_book.rs, mods/openblocks/hooks/src/gadgets/info_book_screen.rs, mods/openblocks/hooks/src/gadgets/info_book_join.rs, mods/openblocks/hooks/src/lib.rs
See openblocks-info-book-4.json: its notes and follow_ups hold for this bead too.
GIFT: a new world's player holds one info book after a pickup (launch record of run wb2), and the first `clear` removes exactly 1 item. The flag is PlayerPersisted/OpenBlocks/givenManual in the player's file, the part that outlives a death; the setting is features.infoBook (the original's spamInfoBook).
LEFT: contract 'book is not given again after a relog' was NOT played, so the flag's effect is proven by a unit test only; the setting turned off and a full inventory were not played either. The item, misc and most block pages were not looked at again after all pages moved 15 pixels down.

### 2026-12-30T10:39:28Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T10:51:21Z · @conductor

Committed; one book at the first join, none after a relog (ib3). Setting off and a full inventory are only unit tested or read.
