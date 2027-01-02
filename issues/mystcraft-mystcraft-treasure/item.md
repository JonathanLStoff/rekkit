---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:structure_gen-treasure-loot
- mod:mystcraft
- role:content-author
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-caves', '@mystcraft-contracts-b-32', '@mystcraft-contracts-creative', '@mystcraft-contracts-b-33']
---

# mystcraft: Mystcraft treasure loot table

The mystcraftTreasure table with roll count 4 to 8. Entries: plain book 1 to 8 [weight 50]; plain paper 1 to 32 [weight 50]; notebook with 3 to 8 random age-symbol pages [weight 100]; notebook with 6 to 16 random age-symbol pages [weight 40]; one page per age symbol with rarity above zero, weight max(1, int(rarity x 100)), rarity default 1.0. Done: its table lists only items the mod registers or the vanilla book and paper, and the weights match structure_gen.md.

Size: ~60k tokens.
Covers: small_library, archivist_house, treasure_loot
Read first: spec World generation & resources
Files: mods/mystcraft/content/loot/mystcraftTreasure.json
