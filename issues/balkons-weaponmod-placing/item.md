---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-place
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-settings', '@balkons-weaponmod-guns', '@balkons-weaponmod-cannon-2', '@balkons-weaponmod-training', '@balkons-weaponmod-cannon-3', '@balkons-weaponmod-contracts-23', '@balkons-weaponmod-contracts-24', '@balkons-weaponmod-contracts-5', '@balkons-weaponmod-contracts-6', '@balkons-weaponmod-contracts-25', '@balkons-weaponmod-contracts-26']
---

# balkons_weaponmod: Placing the cannon and dummy; the shot seen by all

use_item: a 5-block look (water counts), the entity above the block hit, in place of a snow layer, one item used unless creative; export `place_cannon` in cannon.rs if entities-cannon left none, `place_dummy` is there. Then go through what is synced (loading, pitch, rocking, flail material) and see that a second player gets a shot's smoke and sound; mend seat.rs where not. Done: the items' scenarios, those of packets, and the entities' cannon, cannon_ball and training_dummy pass.

Size: ~110k tokens.
Covers: cannon, cannon_ball, training_dummy, packets
Read first: spec Placing the cannon and the dummy, Packets in the port, Cannon: loading and firing
Java: WM_ItemCannon#a, WM_ItemDummy#a
Files: mods/balkons_weaponmod/hooks/src/items/place.rs, mods/balkons_weaponmod/hooks/src/entities/seat.rs, mods/balkons_weaponmod/hooks/src/entities/cannon.rs
