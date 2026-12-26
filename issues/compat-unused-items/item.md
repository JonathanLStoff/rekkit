---
created: 2026-12-25
updated: 2026-12-25
type: chore
status: open
priority: normal
epic: rekkit-core-3
---

# Remove items nothing makes or uses, and merge duplicate items

## Description

## Comments

### 2026-12-25T19:34:23Z · @conductor

Decided by the user 2026-12-25: leftover and unfinished items that could not be obtained when the mod was played do not belong in the port.

Rule: an item goes when no recipe, drop, machine, world generation or code gives it AND nothing uses it. An item the original really gives stays.

- rustpower_2: 26 removed (rubber, empty_cell, filled_cell, energy_cell, ash, bag, brick_clay, emitter, receiver, ender_pouch, flax_fiber, flute, glass_box_cutter, jack_hammer, logic_processor, logic_tile, mixing_stick, paintbrush, printer, programmed_plan, reeder, rope_arrow, rubber_leaf_blacklist, ruby_lens, sapphire_lens, wrench). Their art sources are in tmp/qa/removed_art/rustpower_2.
- rustpower_2, open: items that look like the same thing twice: battery / battery_powered, indigo_dye / dye_indigo, and the colourless lumar, paint_brush, paint_can beside the 16 coloured ones. Check each against the Java, keep one, move the recipes over.
- inrustrialcraft_2, open: industrial_diamond (nothing makes it in the original either; its recipes duplicate the ones with a diamond, check the teleporter's) and coolant.
- buildrust and equivalent_rust_2: nothing to remove.

### 2026-12-25T19:43:05Z · @conductor

Merged in rustpower_2: battery -> battery_powered, dye_indigo -> indigo_dye, iron_handsaw -> handsaw, iron_sickle -> sickle, floppy_disk -> blank_disk, inverted_lamp -> lamp_inverted, block_basalt -> basalt. lumar, paint_brush and paint_can are the white ones of 16, not duplicates. inrustrialcraft_2: industrial_diamond (with its 11 recipes, each has a twin) and coolant removed. Left: a live start of both mods.
