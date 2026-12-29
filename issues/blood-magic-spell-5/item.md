---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-spell-table
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-spell-4', '@blood-magic-contracts-5', '@blood-magic-contracts-6']
---

# blood_magic: Spell table block (BlockHomHeart, TEHomHeart)

Spell table (BlockHomHeart, a BlockContainer with TEHomHeart, 5 methods) holds the spells it is given; the spec has no section for it (its Java was not read by the spec writer): read BlockHomHeart and TEHomHeart, then write what the block holds, how it opens, what it drops and what it does with the simple spell items (the HomSpell items in spells-simple-a and -b). Register it in glue/spell.rs after the enhancement blocks. Done: make contract-check MOD=blood_magic clean for spell_table; its L1 and L3 scenarios pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/.

Size: ~110k tokens.
Covers: spell_table
Read first: spec Spell table (BlockHomHeart and TEHomHeart)
Java: BlockHomHeart, TEHomHeart
Files: mods/blood_magic/src/spell/table.rs, mods/blood_magic/hooks/src/glue/spell.rs, mods/blood_magic/content/assets/blood_magic/models/block/spell_table.json
