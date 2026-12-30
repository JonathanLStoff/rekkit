---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:sigils-fluids
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-shared', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
---

# blood_magic: Water, lava, void and fluid sigils (bucket sigils)

Water sigil (LP 100) and lava sigil (LP 1000) place and take their fluid; void sigil (LP 50) removes fluid; fluid sigil (SigilFluid, IFluidContainerItem) holds fluid and has a blank name in the lang file, which stays blank. Each block change goes through may_change(owner, pos) first, and the fluid moves as Act::Fluid in one step so nothing is duplicated. Done: make contract-check clean for the four; their level 1 and 3 scenarios pass.

Size: ~150k tokens.
Covers: water_sigil, lava_sigil, void_sigil, fluid_sigil
Read first: spec Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298), blood_magic: item registry (slice: items)
Java: SigilWater, SigilLava, SigilVoid, SigilFluid
Files: mods/blood_magic/src/sigil/fluid.rs, mods/blood_magic/hooks/src/glue/sigil.rs
