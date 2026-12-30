---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: sheathed look of the passive bound tools

All four show one shared sheathed icon while passive. Art needed: textures/item/sheathed_item.png (one file; the existing bound_*.png are the active icons). Then models/item/sheathed_item.json, and items/bound_{pickaxe,axe,shovel,blade}.json as the condition model of items/sigil_of_haste.json with on_false = sheathed_item, on_true = the present model. The code already writes the custom_model_data flag.
