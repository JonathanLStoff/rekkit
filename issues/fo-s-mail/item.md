---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: downright-abject-wax
labels:
- mod:forestry
- step:1
closed: 2026-12-28
closed_by: conductor
---

# forustry spec slice: mail

## Description

Part mode on the slice mail: files in target/fleet/parts/forestry_slices/mail.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:41:22Z · @spec-writer

[spec-writer] done: Mail slice spec written: letters, post office, mailbox, mail alert, catalogue, stamp collector, trade station; 3 blocks, 9 items, 5 features, 17 tickets (8 test-smith contract tickets, 9 build tickets), about 1390k tokens; five duplicate or loss bugs fixed in tickets, four quirks left as follow-ups.
Files: planning/mods/forestry.parts/mail.md, planning/mods/forestry.parts/mail.features.json, planning/mods/forestry.tickets/mail.json
Counts: blocks 3 (mail_mailbox, mail_trade_station, mail_stamp_collector), items 9 (letters, catalogue, stamps_1n, 2n, 5n, 10n, 20n, 50n, 100n), features 5 (letters_delivery, trade_station, mailbox, mail_alert, stamp_postage), entities 0, multiblocks 0, tickets 17 (8 test-smith contract tickets, 9 build tickets, about 1390k tokens). Keys of other slices depended on: none by key; the recipes need sturdy casing, bronze and iron tubes, refined circuit board and woodPulp (core), propolis and honeyDrop (apiculture), seed oil fluid: named in mail-content, keys unknown. Unread: TileForustry drop on break (BlockBase.breakBlock not in outline), Config defaults (mailAlert*, craftingStampsEnabled, collectorStamps), EnumAddressee and EnumPostage in api, POBox toString for the save name, ItemOverlay and ItemWithGui defaults (stack size), GUI background sizes, the stamp collector's stow return value, the caller that passes doLodge false, CommandMailTrades, PacketRegistry and the trigger classes (BuildCraft, named only), LetterProperties.getSize detail beyond the outline. Bugs fixed in tickets: F1 owner notice mints a 1n stamp; F2 owner notice spent when undelivered; F3 doLodge false spends stock and stores player mail; F4 stamp collector loses a stamp when the buffer is full; F5 breaking a linked trade station may lose its stock. Quirks left: Q1 virtual station with empty slot 0 throws; Q2 virtual stations spend real stock; Q3 greedy postage under-pays uneven stamps; Q4 multi-recipient partial delivery; Q5 unknown player name gets a zero-UUID profile. make fleet-inbox was not run, per the slice brief.

## Resolution

### 2026-12-28T07:41:22Z · @conductor

Mail slice spec written: letters, post office, mailbox, mail alert, catalogue, stamp collector, trade station; 3 blocks, 9 items, 5 features, 17 tickets (8 test-smith contract tickets, 9 build tickets
