---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:spells-cost
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-spell', '@blood-magic-contracts-21', '@blood-magic-contracts-22']
closed: 2026-12-28
---

# blood_magic: Spell effect cost table and spell total

Cost of one effect as pure functions of power P, potency Q and cost C enhancements: all 64 rows of the four element tables in the spec (earth, fire, ice, wind; 16 paradigm and modifier rows each), times 0.85^C except where the row says otherwise, as ints truncated as the Java does. Spell total: sum of the effect costs times sqrt(number of buffered effects), truncated to int. An effect with no row for its paradigm, type and modifier costs 0. Default paradigm cost with no effects: projectile 50, self 100, melee 0, tool 100. Tool offensive wind's value is the table's 0; the open question about which return is charged stays open (say so in the report). Use the CSE class names from the spec for each row (CSE<Paradigm><Modifier><Element>). Done: make contract-check MOD=blood_magic clean for spell_effect_table and spell_cost_formula; L3 cost scenarios for one row per paradigm and the sqrt total pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/.

Size: ~130k tokens.
Covers: spell_effect_table, spell_cost_formula
Read first: spec Element x modifier x paradigm effects: cost formula (cse getCostOfEffect), Paradigms (api/spell; Particle Generator = projectile, Self Augmentator = self, Melee Aggregator = melee, Tool Forger = tool)
Java: CSEProjectileDefaultEarth#getCostOfEffect, ComplexSpellEffect#getCostOfEffect, SpellEffect#getCostOfEffect
Files: mods/blood_magic/src/spell/cost.rs
