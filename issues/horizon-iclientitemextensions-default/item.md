---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: IClientItemExtensions default_dye_color and armor_layer_tint_color are never called

register_client_item_extensions registers them, but a search found no caller in the client, so a mod cannot tint worn armour by its own data. In the first try (img2) the dyed layer was missing altogether. Worked round with minecraft:dyed_color.
