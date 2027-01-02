# tconstruct: block entities (part `block_entities`)

Source read: the decompiled 1.7.10 build 991 logic and GUI classes listed in the part file, plus the smeltery controller, drains, faucet, casting, tool station, part builder, stencil, pattern chest and drying rack logic the brief names. Not read in this pass: the library recipe tables (smeltery melt temperatures, fuel values and duration, casting recipes, drying recipes, pattern values), the smeltery container and slot positions, the tool station and stencil slot grids, the config flags, and the part builder's recipe lookups. Anything below marked "not read" is open.

## Smeltery controller (multiblock master)
Class: SmelteryLogic (InventoryLogic, active, facing, fluid tank, multi-servant master).
- Structure: a rectangle of smeltery bricks (smeltery or nether variant) on the bottom layer, each bottom brick at metadata 2 or higher; the rectangle's size constant is 7 a side (enforcement not read). Layers stack up from the bottom, and servant tanks (lava tanks) count as structure. A placement check runs every 20 ticks while invalid; the controller is inactive until the whole shape checks out.
- Capacity: 1440 mB per block of the cross-section, times the number of layers. One inventory slot per block of the cross-section and layer (maxBlockCapacity = blocks per layer * layers).
- Tick: every 4 ticks, fuel burns down by 4, then items heat. Every 60 ticks it scans the interior for entities.
- Fuel: when the burn timer runs out and the smeltery is in use, it drains 15 mB of a smelting fuel from the active lava tank (the bottom-first tank that holds fuel, else the first tank). Each refill adds that fuel's duration to the timer and sets the heat to the fuel's power. No fuel left: the timer stays at 0 and nothing heats (items freeze, nothing is lost). With no valid structure the temperature reads 20.
- Melting: each slot has a melting temperature (the item's liquify temperature, times 10). Heat per step adds (heat / 100) to the slot's stored temperature, capped at the fuel heat. At melting temperature the item is removed, its metal is added to the molten list (no room: it stays), and the molten list is re-mixed into alloys. A melted slot resets to 20.
- Items that cannot melt (melting temperature 200 or less) are ignored; the controller is in use only while a meltable item sits in a slot.
- Molten storage: one list of fluids, total limited by capacity. Fill adds or merges into an existing fluid; drain takes from the first fluid in the list.
- Dropped items: with no molten metal, item entities inside the interior are pushed into empty slots, one item per slot, the rest stays on the ground.
- Mob damage (every 60 ticks, only when molten metal is present and there is room): entities inside take 5 damage with the smeltery damage source and are melted into fluid:
  - villager: 40 mB adult, 5 mB baby, emerald fluid (config flag);
  - enderman: 125 mB, ender fluid;
  - iron golem: 40 mB, iron fluid;
  - horse: 108 mB, glue fluid (config flag);
  - other living, not a player: 40 mB adult, 5 mB baby or player, blood fluid.
  The config flags decide villagers and horses; decision: both on (the original default is not read).
- Reads: the controller's gauges are drawn by the smeltery GUI at the lines read (a 52x52 tile at texture (176, 76), a scrolling molten list, and the fuel and temperature bars); their meaning is not confirmed in this pass.

## Smeltery drain (multi-servant output)
Class: SmelteryDrainLogic. Facing block on the smeltery wall. Only works while its master is valid; it reports a fluid only when that fluid is in the master's molten list. Fill, drain and comparator strength read in the outline only.

## Lava tank (multi-servant fuel store)
Class: LavaTankLogic. Holds 4000 mB of one fuel. Fill, drain and the comparator strength (0 to 15 from the fill level) are routed through the master. Counts as structure and as the fuel source.

## Faucet
Class: FaucetLogic. Facing block with a redstone-powered active flag. Pulls up to 144 mB from the fluid handler in front of it at the same height and pushes it into the handler below. Each tick it lowers its buffer by 6 mB; when empty, it tries to pull again, and stops (active false) when nothing can move.

## Casting table and casting basin (single-slot casting, shared logic)
Class: CastingBlockLogic, subclasses CastingTableLogic and CastingBasinLogic (each just selects its own casting events). Slot 0 is the cast (pattern or mold), slot 1 is the result.
- Capacity: the recipe's casting amount, else 144 mB; a pattern cast scales that by its cost * 0.5.
- Pouring: when the liquid fills the cast to capacity, a casting delay starts (the recipe's cool time). Fill is refused when a result already sits in slot 1, or when no recipe matches.
- Cast: at zero delay, the recipe result goes to slot 1 and the cast is consumed unless the event keeps it. A pattern result swaps into slot 0 and the old cast moves to slot 1.
- Render offset drops 6 per tick for the pour animation.
- Interaction: right click with an empty held hand and no liquid inserts the held stack into slot 0 (stack limit applies); with a result or cast present it removes slot 1 (or slot 0) to the player.

## Casting channel (fluid splitter)
Class: CastingChannelLogic. Internal tank 432 mB, 144 mB moved per tick. Splits its fluid evenly among connected outputs (down is excluded, and the side it was fed from is excluded). Per-side sub-tanks hold what each output takes. Clicking changes which sides are outputs (changeOutputs, not read in detail).

## Drying rack
Class: DryingRackLogic (one slot). Each tick while a drying time is set, the counter rises by 1; at the time, the slot item becomes its drying result. Setting or taking the item resets the time to that item's drying time (0 if empty). Recipe values are not read.

## Tool station (base) and tool forge
Classes: ToolStationLogic (output slot 0, base tool slot 1, part slots 2 and 3), ToolForgeLogic (same, with a 4th part slot 4).
- Base is a modifiable tool: any listed part is applied as a modifier (output = modified copy). With no parts, the output is a plain copy.
- Base is not modifiable (a part set): build a new tool from base and parts with the given name. The station only replaces an existing output when that output lacks the "built" tag. The forge always replaces the output.
- A non-empty name renames the output.
- Slot layouts beyond the logic indexes (slot coordinates, slot classes) are not read.

## Part builder (part crafter)
Class: PartBuilderLogic. Two halves: top and bottom.
- Inputs: slot 0 top pattern at (40, 27), slot 1 bottom pattern at (40, 45); slot 2 top material at (58, 27), slot 3 bottom material at (58, 45).
- Outputs: slots 4 and 5 (top) at (102, 27) and (120, 27); slots 6 and 7 (bottom) at (102, 45) and (120, 45). Output slots are take-only.
- Build: the top parts come from the top pattern, the bottom pattern and the top material (PatternBuilder lookup); the bottom likewise.
- Cost: taking a part (click on an output) removes ceil(pattern cost / material value) of the matching material from slot 2 or 3. Once both outputs are empty, the half is ready to craft again.
- Chest side variant: the same slots at (156, 27), (156, 45), (174, 27), (174, 45) and outputs (218 and 236, 27 and 45).

## Stencil table
Class: StencilTableLogic. One selected pattern (selectedStack) chosen by a button grid; the table's slot takes a stack from slot's side. A drawn 18x18 tile at (47, 34) in its GUI (whether it is a slot is not confirmed); buttons 18x18 on a grid. Slot logic beyond selection is not read.

## Pattern chest
Class: PatternChestLogic. Accepts pattern items only. Slot grid at x = 8 + 18*row, y = 18 + 18*column (10 rows per column in the container); the column count is not read.

## Furnace (tool side)
Class: FurnaceLogic. Slot 0 input at (56, 17), slot 1 fuel at (56, 53), slot 2 output at (116, 35) (take only). Smelts with the furnace recipes. Flame gauge is 14 wide at (56, 36 + 12 - h) and grows with the burn time; progress arrow at (79, 34) grows with cook progress across 16 pixels. Gauge scale constant is 200. Sides: top input 0, bottom outputs 2 then fuel 1, side fuel 1.

## Frypan
Class: FrypanLogic. Fuel slot 1 at (26, 45). Cook grid of 8 slots (2 to 9) at (70 + 18x, 27 + 18y), x 0 to 3, y 0 to 1. Cooks each cook-grid item into its result, stacks it into a matching slot up to the stack limit, else into an empty grid slot; consumes one input per cook. Fuel gauge at (+27, 40 - fuel). Progress arrow at (+140, +8).

## Crafting station (tinker table)
Class: CraftingStationLogic. Links a chest on each side, a double chest, a pattern chest and a furnace nearby (fields). Can mark itself a tinker table or a stencil table. Container slot grid at (8 + 18x, 19 + 18y) for linked chests; not read beyond that.

## Battlesign
Class: BattlesignLogic, five lines of text, set and read by the sign GUI. Not read beyond the outline.

## Equip logic (base)
Class: EquipLogic. One equipped item held by a tool block; the base of the tool station variants.

## Liquid texture helper
Class: LiquidTextureLogic. Stores which liquid texture a block shows (one index), saved with the tile and sent to clients.

## Gauge and slot notes for the GUIs
- Smeltery: texture regions read at lines 137 to 245 of its GUI (the side panel, the 52x52 tile, the scrollable molten list and item grid, the scroll bar). The container slot placements are in the smeltery inventory package, not read.
- Tool station: background 176 x field height, a 112 x 22 bar, and icon slots at slotX/slotY (arrays not read).
- Part builder, furnace, frypan, pattern chest, stencil table, crafting station: positions above.
