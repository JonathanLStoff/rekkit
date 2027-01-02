---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:structure_gen-archivist-house
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-small-library', '@mystcraft-contracts-caves', '@mystcraft-contracts-b-32']
---

# mystcraft: Archivist house village building and villager trades

Add the archivist house (9x12x7, piece weight 20, per-village count rolled between the village tier value and that value plus one) that levels to ground and skips water, with a writing desk and two lecterns. Add archivist trades in this order: one per age symbol with rarity above zero; buy 1 emerald for 1 blank page; two 80 percent paper and book trades; four enchanted-book trades (random enchantment, level uniform in its range, buy 1 book plus 2+n+3L emeralds with n uniform 0 to 4+10L). The villages symbol turns village generation on (instability 100 above three symbols). Done: level 4 scenario finds the house in a village; level 3 scenario reads the trade list and one enchanted-book price range.

Size: ~150k tokens.
Covers: archivist_house, archivist_trades, villages_symbol
Read first: spec World generation & resources
Java: ComponentVillageArchivistHouse#a, ComponentVillageArchivistHouse#placeDeskAt, VillageCreationHandlerArchivistHouse#getVillagePieceWeight, VillagerArchivist#manipulateTradesForVillager, symbol_Villages#registerLogic
Files: mods/mystcraft/hooks/src/worldgen/archivist_house.rs, mods/mystcraft/hooks/src/villager/archivist.rs
