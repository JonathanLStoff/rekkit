---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: balkons-weaponmod-3-2
---

# balkons_weaponmod: call thrown::register_javelin_item once the javelin item exists

Add the call to thrown::register in mods/balkons_weaponmod/hooks/src/entities/thrown.rs in the same change that adds content item balkons_weaponmod:javelin (stack 16); before that the game refuses the unknown item. Until then no javelin can be drawn.
