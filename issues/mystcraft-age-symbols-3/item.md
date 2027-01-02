---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b3-land-structures-tendrils
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-age-symbols-2', '@mystcraft-contracts-lakes', '@mystcraft-contracts-b-28', '@mystcraft-contracts-mineshafts', '@mystcraft-contracts-b-29', '@mystcraft-contracts-mineshafts-2', '@mystcraft-contracts-b-30']
---

# mystcraft: Age symbols: lakes, lava lakes, obelisks, structures, skylands, tendrils

Register the six land and structure symbols with default rarity 1.0. Lake, lava lake and obelisk chances, heights and block layout are in other_b3.md (Land, lake and structure symbols); mineshaft, stronghold and nether fortress are vanilla structures placed through the 26.4.1 structure sets named there (verify values). Block identities still open: take them from the block table. Done: make contract-check clean for these ids; their level 3 and 4 scenarios pass.

Size: ~180k tokens.
Covers: lakes, lava_lakes, obelisks, mineshafts, strongholds, nether_fort, mineshafts_dungeons_strongholds
Read first: spec Age symbols
Java: symbol_Lakes#registerLogic, symbol_LavaLakes#registerLogic, symbol_Obelisks#registerLogic, symbol_Mineshafts#registerLogic, symbol_Strongholds#registerLogic, symbol_NetherFort#registerLogic
Files: mods/mystcraft/src/age_symbols/land.rs
