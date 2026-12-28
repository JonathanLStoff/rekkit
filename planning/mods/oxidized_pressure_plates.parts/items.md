### Plate block items
`ItemMultiPressurePlate`, the only item class: the block item of all 8 plates, no item of its own. Stack 64 (the default, never set), no durability, no use but placing. The damage value picks the variant (`getMetadata` clears the pressed bit, so a plate is always placed unpressed); in the port each variant is its own item.

### Item look
Drawn as a block 4 pixels high (2.4), not as a flat sprite. `func_77617_a` gives the top face's texture as the icon. Shrouded ones use the alpha 128 textures.

### Item names
`EnumPlates#registerNames`, `#getUnlocalizedNameFromDamage`: "Pressure Plate", "Pressure Plate (Silent)", "Pressure Plate (Shrouded)", "Pressure Plate (Shrouded, Silent)", the same for both kinds (Q2, settled).
