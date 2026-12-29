---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:sigils-sight
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-magnetism', '@blood-magic-shared', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
---

# blood_magic: Suppression, ender severance, elemental affinity, assassin and sight sigils

Suppression LP 400, ender severance LP 200, elemental affinity LP 200 (passive and active item states); the assassin and sight sigils have no LP in the config table, so their cost is read from their Java. Sight is an IHolding view item. Behaviour per class via java-show. The config id of suppression is sigil_of_supression (the original's spelling is kept as the id). Done: make contract-check clean for the five; their level 1 and 3 scenarios pass.

Size: ~160k tokens.
Covers: sigil_of_supression, sigil_of_ender_severance, sigil_of_elemental_affinity, sigil_of_the_assassin, sigil_of_sight
Read first: spec Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298), Event hooks (AlchemicalWizardryEventHooks, custom-potion logic left out), blood_magic: item registry (slice: items)
Java: SigilOfSupression, SigilOfEnderSeverance, SigilOfElementalAffinity, SigilOfTheAssassin, SigilSeer
Files: mods/blood_magic/src/sigil/sight.rs, mods/blood_magic/hooks/src/glue/sigil.rs
