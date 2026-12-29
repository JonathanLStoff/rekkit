---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:spells-crystal
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-simple-2', '@blood-magic-paradigm-2', '@blood-magic-contracts-7', '@blood-magic-contracts-8', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
---

# blood_magic: Complex spell crystal and unbound crystal

ItemComplexSpellCrystal (extends EnergyItems) stores the chain's effect list, the paradigm and an LP store; BlankSpell is the unbound crystal (the blank the spell is written into). The spec does not cover the crystal NBT (paradigm list, LP store): read the crystal's methods in ranges and keep its tag layout as the Java has it. The LP store is rekkit_core's energy item, not EU. Done: make contract-check MOD=blood_magic clean for both ids; L3 scenarios (store LP, carry effects, unbound fill) and L4 (LP powers a cast) pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/.

Size: ~110k tokens.
Covers: complex_spell_crystal, unbound_crystal
Read first: spec Complex spells (common/spell/complex, api/spell), Spell table (BlockHomHeart and TEHomHeart)
Java: ItemComplexSpellCrystal, BlankSpell
Files: mods/blood_magic/src/spell/crystal.rs, mods/blood_magic/hooks/src/glue/spell_items.rs

## Comments

### 2026-12-28T20:28:05Z · @hook-engineer

[hook-engineer] partial: Crystal link (paradigm and spell table) and crystal air-use walk, owner bind, sneak/dimension/loaded checks and LP syphon with the hurt rule are in; no paradigm cast effect or per-effect cost is ported, so no cast runs and nothing is charged.
Files: mods/blood_magic/hooks/src/glue/spell_items.rs, mods/blood_magic/hooks/src/glue/spell.rs, mods/blood_magic/src/spell/crystal.rs
CHECK: bash scripts/qa/lint_hooks.sh blood_magic exits 101 only from hooks/src/glue/ritual.rs:107 (not owned); no error in my three files. HOOKS: complex_spell_crystal use_item (air) -> owner bind, sneak refusal, link/dimension/loaded checks, spec walk via spell::walk, total_cost, cast_ported gate, network syphon_or_hurt; a cast with any effect or any paradigm logs once and charges nothing. complex_spell_crystal and unbound_crystal share one Crystal ItemPart. spell_table block_part use_item_on (not sneaking) writes xCoord/yCoord/zCoord/dimensionId to the unbound crystal. paradigm blocks use_item_on (spell.rs) write the link to the complex crystal and return answer() before the turn click. Link keys are strings in custom data, dimension is the dimension id string (Java stores an int). Owner bind runs before the sneak check (order taken as owner first). Unproven: no game run; the link write and the held-item update are untested in game.
