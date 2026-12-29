---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:armour-glyphs
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-wind', '@blood-magic-omega', '@blood-magic-contracts-13', '@blood-magic-contracts-14']
---

# blood_magic: Glyphs and the omega structure check

Structure stability is a flood fill over a (2*expLim+1)^3 box from the offset: air and spectral containers join; other blocks are walls. Each wall adds its neighbour count; glyphs add per-face stability, and enchantment glyphs add enchantability and level. Reaching the box edge returns the empty parameter (open structure). Glyph numbers per meta are read from the block classes. The structure check result feeds armour-omega through OmegaStructureParameters. Done: make contract-check clean for the four; the level 1 and 3 scenarios pass.

Size: ~150k tokens.
Covers: glyph_of_the_adept_enchanter, glyph_of_arcane_potential, stability_glyph, omega_glyphs
Read first: spec Gap fill: omega structure check and glyphs, Omega armour (OmegaArmour, OmegaParadigm, OmegaRegistry, OmegaStructureHandler)
Java: OmegaStructureHandler, BlockEnchantmentGlyph, BlockStabilityGlyph
Files: mods/blood_magic/src/omega/glyph.rs, mods/blood_magic/hooks/src/glue/omega.rs
