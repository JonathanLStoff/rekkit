---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:alchemy-writing-table
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-alchemy', '@blood-magic-alchemy-2', '@blood-magic-potion', '@blood-magic-binding', '@blood-magic-soul-2', '@blood-magic-acts', '@blood-magic-soul-3', '@blood-magic-scaffold', '@blood-magic-contracts-9', '@blood-magic-contracts-10']
---

# blood_magic: Alchemic chemistry set: writing table block and screen

Writing table (BlockWritingTable, TEWritingTable). 7 slots: 0 = blood orb, 1-5 recipe inputs, 6 output; side DOWN exposes slot 6 for extraction, the other sides expose 0-5 (the contract gives the side table). Runs the recipe match from alchemy-recipes-match each tick it crafts and the potion branches from the flask and agents tickets. Screen (alchemy_screen.rs): slots as the contract's photo shows, progress gauge over 100 ticks. Syphons LP through core-network each tick; with an empty network the craft stalls. Done: the table's L3 scenarios (slots, sides, craft, stall without LP) and the screen photo pass. Done: make contract-check MOD=blood_magic clean for the covered ids; their L3 scenarios pass. Hooks check the blood_magic: namespace first.

Size: ~150k tokens.
Covers: alchemic_chemistry_set, writing_table
Read first: spec Alchemic chemistry set (TEWritingTable, block writing table), Hazards and hooks
Java: TEWritingTable, BlockWritingTable
Files: mods/blood_magic/src/alchemy/table.rs, mods/blood_magic/hooks/src/glue/alchemy.rs, mods/blood_magic/hooks/src/glue/alchemy_screen.rs, mods/blood_magic/content/assets/blood_magic/models/block/writing_table.json
