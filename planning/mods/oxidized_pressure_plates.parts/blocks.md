### One block, 8 plates
`BlockMultiPressurePlate`: one block in the original, 8 in the port, all alike but for three things: who presses them (kind), whether they click (silent), how they are drawn (shrouded, and the wool faces of silent ones). Stone material and sounds, random ticks on, no collision box, shape 14 x 14 pixels, 1 high, 0.5 pressed.

### Press and release
`#func_149670_a` looks only when unpressed, `#func_149674_a` only when pressed; both go through `#setStateIfMobInteractsWithPlate`, which looks in the box (`#getSensitiveAABB`), changes the pressed bit, tells the neighbours of the plate and of the block below, clicks unless silent, and asks for a tick in 20 while someone is there. So a plate releases at the first look after the last one left: up to 20 ticks later.

### Hardness and resistance
`#func_149712_f`, `#getExplosionResistance`: the base block's, hardness times 0.25 (obsidian: 12.5) or 1 (mossy cobblestone: 2.0); resistance 1200 and 6.

### Support and drops
`#func_149742_c`, `#func_149695_a`: solid top or fence below, else it drops itself and goes. `#func_149692_a` clears the pressed bit of the drop. Pistons break it (`#func_149656_h`, 1).

### Faces
`#func_149691_a`: silent plates have white wool on every face but the top; everything else is the base block's texture. All 8 are drawn in the translucent pass (`#func_149701_w`), only shrouded ones with an alpha.
