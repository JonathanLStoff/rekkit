---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:sigils-blood-light
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-sigil', '@blood-magic-shared', '@blood-magic-contracts-11', '@blood-magic-contracts-12', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Sigil of the blood lamp and blood light block

Blood lamp sigil LP 10 places the blood light block (BlockBloodLightSource) in air and takes it back. The block is a light source with no tile entity. Place and remove both call may_change(owner, pos) first. The blood light projectile is not this ticket; it belongs to the spells lane. Done: make contract-check clean for both; the level 1 and 3 scenarios pass. Also covers blood_light_projectile.

Size: ~120k tokens.
Covers: sigil_of_the_blood_lamp, blood_light, blood_light_projectile
Read first: spec Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298), blood_magic: item registry (slice: items)
Java: SigilBloodLight, BlockBloodLightSource
Files: mods/blood_magic/src/sigil/blood_light.rs, mods/blood_magic/hooks/src/glue/sigil.rs
