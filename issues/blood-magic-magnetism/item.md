---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:sigils-growth
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-air-2', '@blood-magic-shared', '@blood-magic-aw024', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
---

# blood_magic: Magnetism, green grove, harvest goddess and compression sigils

Magnetism LP 50 pulls items inside its box, green grove LP 150 grows plants in its area, harvest goddess LP 500 harvests the four crops (wheat, carrot, potato, nether wart: ripe meta 7 or 3, one seed removed and the plant replanted, the block broken without its drop) and compression LP 200 compresses the inventory through CompressionRegistry (4 glowstone dust to a block, 4 snowballs to snow block, cobblestone threshold 64). Area scans are budgeted per tick; every block change calls may_change first. Done: make contract-check clean for the four; their level 1, 3 and 4 scenarios pass.

Size: ~160k tokens.
Covers: sigil_of_magnetism, sigil_of_the_green_grove, harvest_goddess_sigil, sigil_of_compression
Read first: spec Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298), Block compression (CompressionRegistry, initCompressionHandlers), blood_magic: item registry (slice: items)
Java: SigilOfMagnetism, SigilOfGrowth, SigilHarvest, SigilPackRat
Files: mods/blood_magic/src/sigil/growth.rs, mods/blood_magic/hooks/src/glue/sigil.rs
