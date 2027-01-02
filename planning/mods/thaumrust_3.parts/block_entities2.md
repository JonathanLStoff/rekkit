None of these blocks takes or gives energy or fluids. The altar reports no slots to any side (`getSizeInventorySide` 0): hoppers and pipes do nothing. The research table is a plain 7 slot inventory open to every side. Vis and flux calls belong to the aura system, aspects are `ObjectTags`. Names of vanilla blocks and effects below are read from obfuscated 1.4.7 ids; the contract writers confirm them.

### Infusion Altar block entity

`TileInfusionWorkbench` on `TileMagicWorkbench`, `BlockInfusionWorkbench:145-242`. Eleven slots: grid 0-8, output 9, wand 10; only the north-west cell (part 1) has them.
- Structure: a flat 2x2 of Arcane Stone Blocks; a casting wand on any of them forms it for 25 vis, trying the square to the north-west first. Parts 1 north-west, 2 north-east, 3 south-west, 4 south-east. No rotations. Short of vis, nothing happens.
- One part gone: the others turn back to Arcane Stone Blocks with a fizz and smoke, part 1 throws out the grid and wand (never the output). Each part drops one Arcane Stone Block. Hardness 4, resistance 100, stone. Only the unformed block counts for a beacon.
- Right-click any part, not sneaking, opens the screen of part 1. Usable within 8 blocks.
- The wand recharges while it lies there, at its own interval (as on the Arcane Worktable).
- Aspect sources: while there is a wand and something in the grid, every 20 ticks it looks 12 blocks out sideways and 5 up and down for crucibles, alembics and warded jars. For each aspect only the one source holding most counts: amounts are never added together. It looks again whenever the grid changes.
- Result order: vanilla crafting; arcane, if the wand has the vis; infusion, if the wand has the vis and every aspect has a source with enough. Otherwise the output is empty.
- Taking the result: takes each aspect from its source, the vis (with the player's discount) from the wand, and one of each grid item, leaving container items. Vanilla crafting costs nothing.
- Runs out: no output, everything stays. The output is a preview, so it is never full. Number keys do not swap with the output or wand slot.
- Looks: coloured streams run from each source in use to the altar; the wand floats over it.
- Saved: all slots. Sources are found again after loading. Sent to clients: the wand and the aspects found with their source positions.
- Sprites (`ss_core.png`): unformed 54 on every side; formed tops and bottoms 48, 49, 50, 51 for parts 1-4, sides 52 and 53 as in `BlockInfusionWorkbench:31-84`.

**Corrected from the Java (2026-12-27):** Deliberate change, as on the arcane worktable: breaking it never drops an uncrafted result.

### Arcane Levitator block entity

`TileLifter`, `BlockLifter`. Lifts and cushions living things, boats and carts (whatever can be pushed; not dropped items) in the column above and below it.
- Range each way 10 blocks, plus 10 for each unpowered levitator stacked directly behind (below it for the upward range, above it for the downward). It stops at the first solid cube. Worked out every 200 ticks, and when the stack or its redstone changes.
- Above: upward speed below 0.35 gains 0.1 a tick. Below: falling speed is multiplied by 0.9 a tick. Both clear the fall distance.
- Redstone turns it off, and no longer lets it add to its neighbours' range.
- Costs 1 vis from the closest node per 101 entity-ticks; it works on without vis.
- Nothing saved: count and ranges start again on loading. No GUI.
- Looks: sprite 80 top and bottom, 81 on the sides, over an inner glow (`ss_world.png` 18), top tinted by shard colour 4, bottom 1, sides 5 (`BlockCustomOreItem.colors`), brighter while on. Sparkles above and below while it has range. Hardness 2.5, wood; the four sides are solid, top and bottom not.

### Marker block entity

`TileMarker`, `BlockMarker`: what golems look for, 16 colours. Every loaded marker is on a list by position and dimension, and leaves it when broken.
- Keeps three lists of neighbours, renewed every 100 ticks and on a neighbour change: containers on any side (one kind of container, class `anr`, only above and below: confirm which), jars on any side, and water: water blocks and tanks holding water.
- For a golem it answers which side of a container it touches, which is the side the golem uses.
- Nothing saved but the block. No GUI. Hardness 2.5, resistance 10, wood; drops itself.
- Looks: `ss_core.png` 64 on every side with 65 over it in the marker's colour (`BlockMarkerItem.colors`).
- Port: keep the list per dimension from loading and unloading, not a global map with a 20 tick delay.

### Magic Mirror block entity

`TileMirror`, `BlockMirror`, `BlockMirrorItem`. A pane 1/16 thick on any of the six faces of a solid block; it drops when that block goes. No collision, glass, hardness 2.5, no GUI.
- Linking: right-click a placed mirror that has no valid link with a mirror in hand: one of the stack becomes a linked mirror ("Linked to x,y,z in <dimension>"). Placing that one links both ways, across dimensions too, unless the other has been linked meanwhile. On an already linked mirror: "That mirror is already linked to a valid destination."
- Items: a dropped item that touches it with no pickup delay left goes to the other mirror and leaves it at 0.15 blocks a tick with a pickup delay of 20, whole stack at once, item data kept. Portal sound and dark motes at both ends.
- Cost: the closest node must have at least 1 vis or a sixteenth of the stack, whichever is more; then 1 vis is taken for each 16 items passed, counted over many stacks. Without vis, or with a broken link, the item stays where it is.
- The link is checked on every transport: the other must be there and point back, or this one unlinks. A dimension that is not loaded: nothing passes and the link stays.
- Breaking a linked mirror unlinks the other and drops a mirror that still knows its destination, so placing it again restores the pair.
- The dropped mirror names its own dimension, not the one it is linked to (original bug): the port names the destination's.
- Saved: linked, x, y, z, dimension, the item count towards the next vis. Item sprites 112 with 113, linked 112 with 115 (`ss_core.png`).

**Corrected from the Java (2026-12-27):** The vis is drawn from all serving nodes together, nearest first, all or nothing (AuraManager:302-318): use the shared draw.

### Hand mirror container

`ContainerHandMirror`, `ItemHandMirror#transport`. One slot. The item put in leaves at once through the linked mirror, as above, for the larger of 1 and an eighth of the stack in vis from the node closest to the player. Without that vis it stays in the slot and is given back on closing. If the mirror is gone the hand mirror loses its link: "Destination mirror is missing or misplaced. Link broken." Putting the hand mirror itself in closes the screen, and shift-click never moves a hand mirror.

### Nitor block entity

`TileNitor`, `BlockNitor`: a floating flame, light 15, outline 0.3 to 0.7, no collision, breaks at once, drops the Nitor item; middle-click gives the same. Drawn only by particles (two kinds of wisp, 1 in 3 and 1 in 5 ticks, and sparkles), so no block model. Nothing saved.

### Owned blocks

`TileOwned`: the owner and an access list, on warded stone, warded glass, the arcane door and the arcane pressure plate (which adds a setting). The player who places the block owns it.
- Access has two levels: 0 (iron key) may use it, 1 (gold key) may also link keys to give others access and, on a plate, change the setting.
- Keys (`ItemKey:43-138`): an unlinked key used by the owner (or by level 1 with an iron key) becomes a key for that block; used by someone without access it adds them at its level, on both halves of a door, and is spent. Messages for linking, access gained, "The key is not linked to this.", "You already have access."
- With `wardedStone` on, survival players cannot break these blocks, and whatever removes one another way is queued to be put back (`WorldTicker#addBlockToRestore`). A creative player can break them. The owner takes one back with a casting wand, which drops the item (`ItemWandCasting:150-189`); both halves of a door go.
- With it off: ordinary hardness (stone 10, door 15, glass 5), normal drops, any player's wand removes them.
- Saved: owner, access list. The original keys on names: the port saves the player's UUID with the name.

### Arcane Door block entity

`BlockArcaneDoor`, `ItemArcaneDoor`. A two-high iron-material door, owner and access on both halves. The owner and anyone with access open and close it by hand; others get "The door refuses to budge." and a fail sound. Redstone does nothing. Only an arcane pressure plate beside it moves it: pressed (3) opens, released (2) closes, and only if the plate's owner or access list shares a player with the door's. The original compares plain names with the plate's level-prefixed list, so a plate's guests never match: the port compares the player. Needs a solid block below; the hinge side depends on the blocks and doors beside it. Sprites 41 lower, 25 upper. Resistance 999.

### Table and Research Table block entities

`TileTable`, `TileResearchTable`, `BlockTable`, `ItemInkwell:26-59`.
- Table: turns two ways by where the player looks; holds nothing; its top is solid. Hardness 2.5, wood.
- Structure: Scribing Tools used on a Table with another Table beside it (sides tried north, south, west, east) make the pair a Research Table and use the tools up, no vis. The clicked half holds the contents and points at the other. Four rotations.
- One half gone: the other becomes a plain Table, the contents drop, the Scribing Tools are not given back. Each half drops a Table.
- Right-click either half, not sneaking, opens the screen of the half with the contents. Usable within 8 blocks.
- Seven slots: 0-4 any items, 5 unfinished research notes only, 6 paper only. Shift-click moves to the first that takes it. Any side accepts items, slot limit 64.
- The five offered aspects: the aspects of the five items added up (one of each stack), the five largest, each with the bonus of the next section.
- The button: with no notes, a research matching the offered aspects is picked and notes are made from one paper (no paper: nothing). Then the notes progress by the chance, with amounts plus rounded bonuses. Finished notes become a Discovery (damage + 64), which the notes slot refuses but keeps.
- After every press each of the five item stacks loses one by the loss chance, also on success. Safe ("Cursory") 15% success and 25% loss, unsafe ("Thorough") 55% and 75%, both config.
- Finished notes in the slot stop progress, yet items are still lost, as in the original.
- Saved: contents and the safe switch. Not saved: aspects and bonuses, worked out again on loading.

**Corrected from the Java (2026-12-27):** The aspects of the five items are merged, the larger amount of each kept, not added up (TileResearchTable:170, ObjectTags:96-106). Pressing the button on finished notes loses nothing (GuiResearchTable:350-361).

**Corrected from the Java (2026-12-27, second round):** A broken research table, either half, does give Scribing Tools back, with one use left (Utils#dropItems:852-862, BlockTable:64-84). Decided: the aspects and chances are worked out on loading too; the original leaves them empty until a slot changes (TileResearchTable:36-49).

**Corrected from the Java (2026-12-27, third round):** Decided: neither half of a finished research table can start a second one (ItemInkwell:29 checks only one of its states).

### Research table bonuses

`TileResearchTable:213-425`, worked out with the aspects each time the contents change. A bonus counts only for an offered aspect and stops at 5.0; a step that would pass 5.0 is not added.
- Place: Dark 1 at night with light under 4 and no sky; Light 1 by day with light over 11 and sky; Wind 1 each above half, 0.66 and 0.75 of the world height (128, 169 and 192 in the original, keep those); Weather 1 in rain; Weather, Power and Wind 1 in thunder.
- Living things within 15 blocks, each: airborne Flight 0.5; hurt Flesh 0.5; undead Death and Evil 0.3, Spirit 0.2; poisoned Poison 0.5, regenerating Heal 0.5, resistant Armor 0.5, night vision Vision 0.5, nauseous Flux 0.5; spider Insect 0.3; animal Beast 0.2; sheep Cloth 0.2; player Control 0.4; villager Control 0.3, Exchange 0.5; iron golem Armor and Weapon 0.5; blaze Fire 0.3; creeper Destruction and Flux 0.3.
- Blocks within 10, each, the first match in the Java's order: the list in `TileResearchTable:324-412` (jukebox Sound 0.5, beacon Control and Light 1, bookshelf Knowledge 0.5, diamond block Crystal and Valuable 1, and so on). Port it as a data table in that order.
- 9261 blocks are looked at per change: the port reads them once per change, never each tick.

### Arcane Ear block entity

`TileSensor`, `BlockWoodenDevice` meta 1. Hears vanilla note blocks.
- Right-click raises its note by one (0-24, then 0) and plays it. The instrument comes from the block below: stone bass drum, sand snare, glass hat, wood bass, else harp; set on a neighbour change. The port compares the instrument vanilla gives that block.
- When a note block within 64 blocks plays the same note and instrument, it gives redstone on every side, strong and weak, for 10 ticks; hearing it again starts the 10 anew. Other ears do not set it off.
- It sounds only with air above, but hears without.
- Saved: note and instrument, not the redstone count. No GUI. Drops itself.
- The original reads the world's private block event list every tick; the port listens for a note block playing.

### Golem containers

`ContainerGolem*`, slot places in "Golem screens". Opening one pauses the golem, closing lets it work again; the port must also resume it when the player leaves or disconnects. Every change clicks softly. The colour runs none (-1), 0-15 and round again, both ways.
- Slots: clay and stone 1, or 3 with the intelligence core; tallow 1 or 2; wood 0 or 2; both advanced 6; iron none.
- Shift-click moves between golem and player; stone, tallow and wood keep to the golem's own stack limit, clay does not. Tallow's second slot is left out of shift-click (original slip): the port includes it.
- Tallow works out what it carries again after every slot change and on closing.
- Iron: buttons 0-3 switch hostiles, animals, players, creepers.

**Corrected from the Java (2026-12-27):** Decided: the tallow golem has no second slot, and the advanced stone golem's limit of 1 also holds for shift-click (the original's merge forgets it, ContainerGolemStoneAdvanced:66). The iron guardian's players switch turns on only when the server allows PvP (EntityGolemWarrior:93-100).

### Shared containers

`ContainerArcaneBore` (wand of excavation slot, pickaxe slot, 8 blocks), `ContainerArcaneWorkbench` and `SlotCraftingArcaneWorkbench` are written up under their blocks in the first part. `SlotWorkbenchWand` takes only casting wands, `SlotLimited` only its item class, `ContainerDummy` is an empty stand-in for vanilla recipe matching. `TileMemory` is the base of the Empty Space.
