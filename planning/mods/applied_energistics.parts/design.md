# Applied Energistics: ids, states and drawing of our port

One list for the content generators and the glue. Facts of the original: registry.md, devices.md, screens.md, network.md.
Namespace `applied_energistics:`. Sprite numbers are cells of `assets/extracted/applied_energistics/appeng/gfx/block.png`
(16 x 16 cells, 256 x 256 px, number = row * 16 + column). Colours, in the original's order 0..6:
`blue, black, white, brown, red, yellow, green`.

All blocks: template `minecraft:glass`, hardness 1.9, explosion_resistance 5.0, sounds stone, no tool needed, own drop
(`quartz_ore`, `quartz_grindstone`: hardness 3.5, sounds stone). Drawn sprites with holes need the cutout render type
the way the IC2 cables do it.

## Full cubes
`down` 0 and `up` 6 unless said; "sides" = the four walls.

| id | states (default first) | sprites |
|---|---|---|
| pattern_provider | complete false/true | sides 19 |
| controller | facing (north,east,south,west), level 0..5 | front 8+level, other walls 5 |
| drive | facing | front 7, wall on the right hand of the front (seen from outside) 24, others 5 |
| pattern_encoder | - | up 16, walls 5 |
| wireless_access_point | - | all 21 |
| access_terminal | facing (6), color (7), powered | front: blue 15, else colour number*16+14; back and others as below |
| crafting_terminal | facing (6), color, powered | front colour*16+23 |
| crafting_monitor | facing (6), color, powered | front colour*16+70 |
| storage_monitor | facing (6), color, powered, upgraded | front colour*16+126, upgraded colour*16+125 |
| chest | facing (4), cell false/true | up 3, with a cell 4; front 1; other walls 2 |
| interface | - | all 14 |
| preformatter | - | up 22, walls 5 |
| io_port | - | up 53, walls 52 |
| crafting_cpu | complete | all 18 |
| heat_vent | complete, axis (y,x,z) | all 35; complete: 51 |
| containment_wall | complete, axis (y,x,z) | all 37; complete: 36, its stripe along the axis |
| quartz_ore | - | all 32 |
| quartz_grindstone | facing (4) | down 65, up 49, front 64, other walls 48 |

For the four screens: the front sprite is on the side `facing` names; of the others down is 0, up is 6, walls are 5.
`powered: true` gives light 7 (look for how another mod's block JSON states light by state) and draws the front at full
brightness. Default facing of everything is `north`, colour `blue`, `powered` false.

## Cables (thin; `down,up,north,south,west,east` = true where joined; multipart block states)
Boxes are half-width T around the middle, in blocks: core = 0.5 +- T on every axis; arm to a joined side = from the core's
side (plus the gap P) out to the block's edge, same width.
- `<colour>_cable` for the 7 colours (one block each): core and arms T 0.11 with sprite 20, 31, 47, 63, 79, 95, 111; and
  arms T 0.18, gap 0.06, sprite 17.
- `dark_cable`: state `color` (7) and `lit` false/true: the same with sprite 127, 143, 159, 175, 191, 207, 223, when lit
  the seven above.
- `cable` (no colour): joined on exactly two opposite sides: one box T 0.18 right through with sprite 101 (its stripes along
  the run); else core T 0.14 sprite 17, arms T 0.14 sprite 17, arms T 0.18 gap 0.2 sprite 17.
- `import_bus`, `export_bus`, `storage_bus`, `level_emitter`: also `facing` (6: the side its tip points to, never joined) and
  `color` (7); the colour cable's boxes, and the tip: four boxes with sprite 14, centred 0.076, 0.152, 0.228, 0.304 from the
  face `facing` names, each 0.152 thick along that axis, half-width across: import 0.30, 0.25, 0.20, 0.15; export 0.10, 0.15,
  0.20, 0.25; storage 0.50, 0.45, 0.30, 0.15. Level emitter instead: core T 0.18 sprite 17 and a torch standing out of the
  middle toward `facing`, sprite 34 when state `lit` is true, 50 when false (sprite art: a torch of 2 x 10 px).
- Shapes (outline and collision): cables T 0.18 from the middle, to the edge where joined; the buses also to the edge at
  `facing`. State key per joined sides, as the IC2 cable JSON does.
- Items of cables and buses: a straight piece along x (screens.md, "AppEngBlockRenderer").

## crank (the original's phantom block)
Block `crank_top`, no item of its own (its drop is the item `wooden_crank`), shape 0.18..0.82 x 0..0.6 x 0.18..0.82, model: a
shaft box 0.46..0.54 x 0..0.5 and a handle box 0.46..0.54 x 0.5..0.58 x 0.1..0.54, sprite 80; state `turn` 0..7 (the handle
turned in steps of 45 degrees: 0,2,4,6 by `y`, the odd ones by a model rotated 45).

## Items (sprites: item.png or material.png, same grid)
storage_cell_1k 0, storage_cell_4k 7, storage_cell_16k 1, storage_cell_64k 2 (stack 1), blank_pattern (material 16, stack 64),
encoded_pattern (item 4, stack 1), wireless_access_terminal (item 5, stack 1).
Materials by number: conversion_matrix 0, storage_cell 1, storage_block 2, storage_cluster 3, wireless_receiver 4,
wireless_booster 5, quartz_crystal 6, quartz_dust 7, iron_dust 8, gold_dust 9, wooden_gear 10, wooden_crank 11, flour 12,
silicon 13, quartz_fiber 14, storage_cell_housing 15, storage_segment 17, basic_processor 18, advanced_processor 19,
basic_processor_assembly 20, advanced_processor_assembly 21.
Tools (item.png): quartz_wrench 246, quartz_sword 247, quartz_shovel 248, quartz_pickaxe 249, quartz_axe 250, quartz_hoe 251,
quartz_cutting_knife 253 (durability 200), entropy_accelerator 254, vibration_catalyst 255. The five quartz tools are iron
tools (`uq.c`: 250 uses, speed 6, damage 2, enchantability 14). The two electric tools: stack 1, their charge is custom data.

## Menus (`data/applied_energistics/horizon/menu/<name>.json`, our slots only)
terminal 45, crafting_terminal 37 (27 network, result, 9 grid), chest 64, drive 10, controller 2, patterns 54, interface 25,
crafting 1, monitor 55, encoder 11, preformatter 55, bus 8, storage_bus 54, io_port 12, emitter 1, wireless 1, grinder 7,
each `data_slots` 8. GUI pictures: copy `gui/*.png` to `textures/gui/`.
