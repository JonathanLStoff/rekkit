---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-dispensers
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-throwing', '@balkons-weaponmod-reloading', '@balkons-weaponmod-crossbow', '@balkons-weaponmod-dynamite-2', '@balkons-weaponmod-placing', '@balkons-weaponmod-contracts-25', '@balkons-weaponmod-contracts-26', '@balkons-weaponmod-contracts-23', '@balkons-weaponmod-contracts-24', '@balkons-weaponmod-contracts-3', '@balkons-weaponmod-contracts-4', '@balkons-weaponmod-contracts-19', '@balkons-weaponmod-contracts-20', '@balkons-weaponmod-contracts', '@balkons-weaponmod-contracts-2', '@balkons-weaponmod-contracts-21', '@balkons-weaponmod-contracts-22', '@balkons-weaponmod-contracts-5', '@balkons-weaponmod-contracts-6']
---

# balkons_weaponmod: Dispensers fire the ammunition

dispense_item for the seven kinds on dispense.rs of the domain crate, through the entities' shoot functions with a place and heading; none can be picked up. Gunpowder is vanilla's: answer only when that dispenser holds a cannon ball, otherwise leave it alone; the ball without gunpowder drops as usual. A family that is off drops as usual. Droppers untouched. Up and down did not exist in 1.2.5: aim straight along the facing, without the upward part. Done: the scenarios of dispensers and the L4 dispenser ones of each kind pass.

Size: ~110k tokens.
Covers: dispensers, javelin, musket_round, crossbow_bolt, poisonous_dart, dynamite, blunderbuss_shot, cannon_ball
Read first: spec 2.20 Dispensers fire ammunition, Dispenser details, Entities on Horizon
Files: mods/balkons_weaponmod/hooks/src/items/dispenser.rs
