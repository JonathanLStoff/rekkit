---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: block models without display transforms (alchemic_calcinator, alchemic_chemistry_set, demon_chest, schematic_saver, spectral_container, spell_*_base)

They have elements but neither parent nor display, so an item that uses one directly is drawn flat and full size in slots and hand. Only the files were read; check which items use them and look in the game. crystal_belljar.json now has a display block to copy.
