---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:luggage-item
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-luggage-item', '@openblocks-luggage-item-2', '@openblocks-luggage-item-3', '@openblocks-luggage-mob']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: luggage item: use in the air, and the item form both ways

Right click in the air on the server only: spawn the mob at the player's feet plus the look times 2, x and z +0.5, yaw and pitch 0; owner set to the player's UUID; restoreFromStack(stack); the stack count goes down by one. convert.rs: convertToItem (a new luggage with the inventory, the ItemTag copy, the name; always a tag) and restoreFromStack (the inventory from the tag, special above 27, the rest of the tag as ItemTag, the name). Done: make contract-check clean for luggage and luggage_item_form; their L3 and L4 scenarios pass.

Size: ~90k tokens.
Covers: luggage, luggage_item_form
Read first: spec luggage, luggage_mob: item form (both ways)
Java: ItemLuggage#func_77659_a, EntityLuggage#convertToItem, EntityLuggage#restoreFromStack
Files: mods/openblocks/src/luggage/item.rs, mods/openblocks/src/luggage/convert.rs

## Comments

### 2026-12-30T16:57:28Z · @domain-builder

[domain-builder] done: Placing the luggage and turning it into an item and back.
Files: mods/openblocks/hooks/src/luggage/item.rs
Unit tests: cargo test luggage 22 passed (domain), hooks 4 passed; clippy has nothing for these files; check-mods OK. Runs lug9-lug13 are on one build (no failures except the middle click, fixed after it); lug14 is on the last build. Passed: place and use-up (lug10), tag and name (lug10), whole round trip (lug12). Found and fixed: the game shows a picture item for a tick after each give; the drop protection kept it alive and the luggage ate it, so each round doubled the item. The scenario below fails if that returns; it passed in lug5 and lug13.

## Resolution

### 2026-12-30T16:57:29Z · @conductor

Placing the luggage and turning it into an item and back.
