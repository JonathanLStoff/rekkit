# Forustry slice: workbenches (worktable, analyzer, escritoire, circuit boards, soldering iron)

Source: assets/decompiled/forestry_1.7.10-4.2.16.64 (NEW). Read: TileWorktable, RecipeMemory, MemorizedRecipe,
ContainerWorktable, GuiWorktable, InventoryWorktable, InventoryGhostCrafting, InventoryCraftingForustry, MemorizedRecipeSlot,
ClearWorktable, TileAnalyzer, ContainerAnalyzer, GuiAnalyzer, TileEscritoire, ContainerEscritoire, GuiEscritoire,
EscritoireGame, EscritoireGameBoard, EscritoireGameToken, EscritoireTextSource, GameTokenWidget, ProbeButton, Circuit,
CircuitBoard, CircuitRegistry, CircuitLayout, CircuitRecipe, CircuitLibrary, CircuitId, ISocketable, ISpeedUpgradable,
ISolderingIron, ItemCircuitBoard, EnumCircuitBoardType, SolderManager, ContainerSolderingIron, GuiSolderingIron,
ItemInventorySolderingIron (lines 1-160), TileCentrifuge#setSocket.

Not read (outside this slice's files, named where it matters): InventoryEscritoire (slot filters and the caller of
EscritoireGame.initialize), InventoryAnalyzer (slot filters), TilePowered, ContainerItemInventory, ItemInventory base,
ItemSolderingIron, SlotCraftMatrix, SlotCrafter, FluidHelper.drainContainers, TankWidget, GuiForustryTitled, CircuitSocketType
(enum values), the engine circuit classes (engines slice), species.getResearchBounty / getResearchSuitability (genetics slice).

## Workbench blocks at a glance
| id | block | tile | Java |
|---|---|---|---|
| worktable | BlockFactoryPlainType meta 2 | TileWorktable | forustry.factory.tiles |
| analyzer | BlockCoreType meta 0 | TileAnalyzer (extends TilePowered) | forustry.core.tiles |
| escritoire | BlockCoreType meta 1 | TileEscritoire (extends TileBase) | forustry.core.tiles |

Block shape, facing and placement box: not found in the classes read (MachineDefinition not in this slice).

### Workbenches: Worktable
- TileWorktable extends TileBase implements ICrafterWorktable; name "worktable". Two inventories:
  - Internal storage: InventoryWorktable, 18 slots (0..17), canSlotAccept 0..17 only. This is the only storage the craft uses.
  - Ghost grid: InventoryGhostCrafting(this, 10): slots 0..8 are the 3x3 craft grid (not real items: the stacks are copies
    set from the recipe), slot 9 is the result.
- Crafting from its own storage (not the player's inventory):
  - Container tick: if the grid changed, tile.setCurrentRecipe(craftMatrix copy). Recipe = RecipeUtil.findMatchingRecipes(grid, world).
    No match: currentRecipe null. Match: keep the current recipe when its output list contains the same output and the grid
    stacks are identical (ItemStackUtil.equalSets); else a new MemorizedRecipe(grid, outputs).
  - canTakeStack(9) (result slot) only when canCraftCurrentRecipe: RecipeUtil.getCraftRecipe(recipe grid items, storage, world,
    output) != null. Other slots always takeable.
  - onCraftingStart(player): getCraftRecipe again against storage; null -> false. removeSets(storage, 1, recipe items, player,
    false, false, false); null -> false. Sets the ghost grid to the crafted matrix (the stacks that will be consumed).
  - onCraftingComplete(player): for each ghost grid stack: a container item (hasContainerItem) is replaced by its container
    item; a stack of more than 1 keeps 1 and the split off rest is the container. A container that is damaged past max fires
    PlayerDestroyItemEvent; otherwise tryAddStack into storage, else the player drops it. Server only: recipeMemory.memorizeRecipe(worldTime, currentRecipe).
- Result: getResult() = copy of currentRecipe output.
- Conflict: MemorizedRecipe.hasRecipeConflict = more than one output (ambiguous grid). Buttons appear in GUI while it is true.
  Prev (id 0, at x+76, y+56) sends request 100 -> decrementRecipe; next (id 1, at x+85, y+56) sends 101 -> incrementRecipe.
  Selection wraps: next past the last -> 0; prev below 0 -> size-1.
- Recipe memory widgets: see "Workbenches: Worktable recipe memory".
- Clear button (ClearWorktable, at x+66, y+19, 7x7, no draw) sends request primary -1: clearCraftMatrix (ghost grid to empty) then updateCraftMatrix.
- Tile sync: writeData/readData send ghost grid and memory. Save: see recipe memory section.

GUI (GuiWorktable, texture worktable2.png, field_147000_g = 218 high; width default):
- Internal storage slots: indices 0..17 at x 8+k*18, y 90+i*18 (rows at y 90 and y 108, k 0..8).
- Ghost grid: SlotCraftMatrix indices 0..8 at x 11+k*18, y 20+l*18 (3x3).
- Result: SlotCrafter index 9 at (77, 38).
- Memory: MemorizedRecipeSlot index 0..8 at x 110+x*18, y 20+y*18 (3x3 at x 110..146, y 20..56).
- Clear: ClearWorktable at (66, 19) 7x7.
- Conflict buttons (GuiBetterButton, LEFT_BUTTON_SMALL / RIGHT_BUTTON_SMALL): (76,56) and (85,56). Added only while
  hasRecipeConflict; removed when conflict clears.
- Player inventory: ContainerTile(tile, inv, 8, 136).
- No gauges, no energy, no fluid.

### Workbenches: Worktable recipe memory
- RecipeMemory: capacity 9 (LinkedList<MemorizedRecipe>), lastUpdate (world time of last change; not saved), blacklist of
  item classes (ItemMap only).
- MemorizedRecipe: its own 3x3 craft matrix (InventoryCraftingForustry), list of recipe outputs, selectedRecipe, lastUsed
  (world time), locked.
- memorizeRecipe(worldTime, recipe), server only, runs after each completed craft:
  1. Invalid (null, no output, ItemMap) -> nothing happens.
  2. lastUpdate = worldTime; recipe.lastUsed = worldTime.
  3. If the recipe has a conflict: removeRecipeConflicts (keep the selected output only).
  4. Existing memory with the same output (any output in its list matches, ItemStackUtil.containsItemStack): replace it in place
     with the new recipe; if the lock states differ, toggle the new one, so the lock stays.
  5. Else, if fewer than 9: append.
  6. Else replace the oldest unlocked (lowest lastUsed; ties go to the later entry); if all 9 are locked, nothing is stored.
- Recall: left click on memory slot i (request primary 0, secondary i): chooseRecipeMemory(i) sets currentRecipe to memory i and
  copies its matrix to the ghost grid; server then updateCraftMatrix and sends the update. Storage is not touched.
- Lock: right click on memory slot i (request primary 1, secondary i): toggleLock(worldTime, i). Sets the memory's tile lastUpdate
  so the container resends the memory list. Clicks on an empty memory slot send nothing (MemorizedRecipeSlot checks the output).
- Memory slot draws its output item (getRecipeDisplayOutput(i)); locked slots get the "slots/locked" icon at 16x16 over it.
- Save (tile NBT): the ghost grid (craftingDisplay.writeToNBT) and "RecipeMemory" list. Each entry: its matrix
  (InventoryUtil.writeToNBT), "LastUsed" long, "Locked" boolean, "SelectedRecipe" int. Outputs are NOT saved.
- Load and validate (TileWorktable.func_145829_t, the validate hook): every entry recalculates its outputs from its matrix
  (calculateRecipeOutput); selectedRecipe resets to 0 if out of range; an entry with a conflict collapses to the selected output;
  entries with no output or an ItemMap output are dropped.
- Sync: writeData/readData = the matrix, locked flag, output list and selectedRecipe for each entry.

### Workbenches: Analyzer
- TileAnalyzer extends TilePowered implements ISidedInventory, ILiquidTankTile, IFluidHandler, IItemStackDisplay. Name "analyzer".
  TilePowered constructor args: 800 and 5000 (which is the store is decided by TilePowered; see engines-powered-base).
- Slots (InventoryAnalyzer, filters not read; positions from ContainerAnalyzer):
  - 0 specimen working slot (SlotWorking at x 73, y 59).
  - 1 honey container slot (SlotFiltered at x 143, y 24). Every 20 ticks FluidHelper.drainContainers(tankManager, tile, 1) empties it into the tank.
  - 2..7 input, 3 rows of 2 (SlotFiltered at x 8 + k*18, y 28 + i*18; index 2 + i*2 + k).
  - 8..11 output, 2 rows of 2 (SlotOutput at x 134 + k*18, y 48 + i*18; index 8 + i*2 + k).
  - Player inventory at (8, 94).
- Tank: FilteredTank 10000 mB, accepts honey only (Fluids.HONEY). TankManager in NBT and in sync.
- Each tick, hasWork() first runs moveSpecimenToAnalyzeSlot: if slot 0 is empty, the first input slot holding an individual
  (AlleleManager.alleleRegistry.isIndividual) moves to slot 0 and the input slot is emptied. If Arboriculture is enabled and the
  stack is not a tree member, GeneticsUtil.convertSaplingToGeneticEquivalent is tried first. Then work time/energy are set:
  - Not analysed: 125 ticks per work cycle, 20320 energy per work cycle.
  - Already analysed: 1 tick, 0 energy (it only moves to output).
- Work cycle (workCycle, when the time completes):
  1. Slot 0 empty -> false.
  2. Not analysed: if the tank cannot drain 100 mB -> false. Else drain 100 mB, specimen.analyze(), write the individual's NBT onto
     the stack. The honey is spent here, before the output check.
  3. tryAddStack(output 8..11, stack). Full -> false (the analysis is kept on the stack; no honey is spent again on retry).
  4. Clear slot 0, send the display packet, true.
- hasWork error states (EnumErrorCode):
  - NO_SPECIMEN: slot 0 empty after the move.
  - NO_RESOURCE_LIQUID: not analysed and the tank cannot drain 100 mB.
  - NO_SPACE_INVENTORY: no room in output for the specimen (tryAddStack dry run).
  Work runs only when all three are clear.
- Display: getIndividualOnDisplay = slot 0 on the server, the client copy on the client; the tile re-renders when the stack changes.
- Gauges (GuiAnalyzer, texture alyzer.png, field_147000_g = 176 high):
  - Progress meter: drawAnalyzeMeter at (x+64, y+30). Width 4, height h = inventory.getProgressScaled(46), grows up from y+46
    (drawn at y+46-h). Source sprite: x = 176 + rated.getLevelScaled(16), y = 60+46-h, where rated = EnumTankLevel.rateTankLevel(getProgressScaled(100)).
    Kind: progress of the work cycle.
  - Honey tank: TankWidget at (95, 24), tank index 0. Kind: store (honey, 10000 mB).
- Save (NBT): tank manager (honey). The specimen is slot 0 (inventory); specimenToAnalyze is rebuilt from slot 0 on load.
- No sides are set in this slice (ISidedInventory methods not read).

### Workbenches: Escritoire
- TileEscritoire extends TileBase implements ISidedInventory, ISlotPickupWatcher, IStreamableGui. Name "escritoire".
  Owns one EscritoireGame. Block meta 1 (BlockCoreType).
- Slots (ContainerEscritoire; filters in InventoryEscritoire, not read):
  - 0 specimen: SlotFiltered at (97, 67), stack limit 1, pickup watcher = tile. Taking it out calls game.reset().
  - 1..6 bounty output, 3 rows of 2: SlotOutput at x 177 + j*18, y 85 + i*18 (index 1 + i*2 + j).
  - 7..11 probe samples: SlotFiltered at (17, 49 + i*18), blocked texture "slots/blocked_2" when not used.
  - Player inventory at (34, 153).
- Probe button (ProbeButton, at (14, 16), 22x25): request primary -1 -> tile.probe().
- Tokens: 22 GameTokenWidget, index 0..21 at these (x, y), each 22x22, icon at +3:
  0 (115,51) 1 (115,77) 2 (94,90) 3 (73,77) 4 (73,51) 5 (94,38) 6 (115,25) 7 (136,38) 8 (136,64) 9 (136,90) 10 (115,103)
  11 (94,116) 12 (73,103) 13 (52,90) 14 (52,64) 15 (52,38) 16 (73,25) 17 (94,12) 18 (52,12) 19 (136,12) 20 (52,116) 21 (136,116).
  Click sends request primary = index (secondary 0) -> tile.choose(player, index).
  Requests are accepted only while the status is PLAYING.
- Level icons: floor(bounty/4)+1 copies of Items.field_151121_aF at x+170+i*8, y+7 (bounty 16 gives 5; bounty 1..3 gives 1).
- Text: "attempt" line = 16 - bounty; hint text from EscritoireTextSource.getText, split across 90 px at x+170 (see the game section).
- GUI: escritoire.png, 228 wide, 235 high. No gauges.
- Reward: on SUCCESS, species.getResearchBounty(world, profile, individual, bountyLevel) stacks go into bounty output slots 1..6
  (InventoryUtil.addStack(inv, stack, 1, 6, true)); the return value is not checked.
- Save (tile NBT): game.writeToNBT (see the game section). Sync: game.writeData through IStreamableGui (sent each time game.lastUpdate changes).

### Workbenches: Escritoire research game
Entry: a specimen (individual) in slot 0. EscritoireGame.initialize(specimen) starts the game only if the specimen is an
individual; the caller (InventoryEscritoire) is not read. On start: status PLAYING, bounty 16, lastUpdate = now.
- Board size: EscritoireGameBoard.getTokenCount(genome) = complexity(primary) + complexity(secondary); odd values rounded
  up to even (Math.round(n/2.0)*2); clamp to 6..22.
- Tokens: tokenCount/2 random templates from the primary species root (root.getRandomTemplate); each template's member stack
  (getMemberStack(token, 0)) is added twice; the list is then shuffled. The list is not cleared before adding (reset clears it).
- Token states (EscritoireGameToken.State, NBT ordinal): UNREVEALED (0), PROBED (1), SELECTED (2), MATCHED (3), FAILED (4).
  Visible = any state but UNREVEALED. Colour: primary species icon colour (0), tinted x0.7 when matched; hidden tokens are white.
  Overlays: SELECTED "errors/unknown", FAILED "errors/errored". Tooltip: stack name, or "gui.unknown" when hidden.
- Probe (EscritoireGame.probe, status PLAYING only; TileEscritoire.probe server only, needs the specimen and the first
  getSampleSize(5) sample slots filled):
  1. If bounty > 1: bounty -= 1 (every probe costs one level, even one that finds nothing; the floor is 1).
  2. hideProbedTokens: PROBED -> UNREVEALED.
  3. Samples = getSampleSize(5): 0 when EMPTY; else tokenCount/4, at least 2, at most 5 (slot count).
  4. For each sample i in 0..samples-1: take 1 item from slot 7+i (the sample is consumed). If the stack existed and
     rand < species.getResearchSuitability(sample): reveal one random UNREVEALED token (state PROBED).
  5. lastUpdate = now.
- Choose (EscritoireGame.choose, status PLAYING only; EscritoireGameBoard.choose):
  - Token already MATCHED or SELECTED: no change, status stays PLAYING.
  - No SELECTED token: this token becomes SELECTED; probed tokens are hidden again.
  - Selected token exists and ItemStack.areItemStacksEqual(selected, token): both MATCHED; probed tokens hidden; if every token
    is MATCHED -> SUCCESS.
  - Selected token exists and they differ: both FAILED -> FAILURE (game over).
- Status: EMPTY (no game), PLAYING, FAILURE, SUCCESS (NBT ordinal). FAILURE and SUCCESS block choose and probe. Only taking the
  specimen out (reset: bounty 16, board cleared, EMPTY) starts again.
- Reward (TileEscritoire.processTurnResult, on SUCCESS): see the escritoire section.
- Bounty level: 16 at start, one less per probe (minimum 1). The GUI shows 16 - bounty attempts.
- Hints (EscritoireTextSource.getNoteLevel): PLAYING with bounty >= 16 -> level1; 9..15 -> level2; 5..8 -> level3; <= 4 -> level4.
  FAILURE -> failure; SUCCESS -> success; EMPTY -> empty. The text is a random note from that level's list, redrawn when the level changes.
- Save (tile NBT, game.writeToNBT): "bountyLevel" int, "lastUpdate" long (overwritten with now on read), board: "TokenCount" int
  and, when > 0, "GameTokens" list of {Slot byte, state int, tokenStack}; "Status" int (ordinal). Sync: bountyLevel, board, status.

### Workbenches: Circuit boards
Circuit boards (the item) carry a layout and up to four circuits, one per soldering row. Circuit classes are in the engines
slice (Circuit base here: uid, requiresDiscovery, limit default 1 via setLimit; registered in ChipsetManager at construction;
UID "forustry.<uid>", name "circuit.<uid>", tooltip lines "circuit.<uid>.description.<n>" until a key is missing).
- Board types (EnumCircuitBoardType, item meta 0..3): BASIC sockets 1, ENHANCED 2, REFINED 3, INTRICATE 4. Colours:
  primary 1644825 for all; secondary BASIC 7196662, ENHANCED 13335602, REFINED 13224393, INTRICATE 14863211.
  Item: ItemCircuitBoard (multi-pass, has subtypes); unlocalised "item.for.circuitboard.<type>"; creative list: four blank boards.
- CircuitBoard NBT (per board, read on every getCircuitboard): "T" short type ordinal; "LY" string layout UID (only when a layout
  is set); "CA.I0".."CA.I3" string circuit UID for each non-null circuit (index = soldering row).
- Layout (CircuitLayout): UID "forustry.<uid>", name "circuit.layout.<uid>.name", usage "circuit.layout.<uid>.usage", and a
  socket type (CircuitSocketType; NONE for the DUMMY layout "dummy"). Default layout: "forustry.engine.tin" if registered, else the
  first registered, else DUMMY. Layout UIDs and socket types come from the engines and farm slices.
- Registry (CircuitRegistry): layouts and circuits by UID; isChipset = the item is the circuit board item; getCircuitboard(stack)
  = a CircuitBoard from its NBT or null when the stack has none (blank boards are null).
- Soldering recipe (CircuitRecipe via SolderManager.addRecipe(layout, resource, circuit)): match = same layout UID and
  ItemStack.func_77969_a (same item and damage; NBT ignored). getMatchingRecipe returns the first registered match.
  The resource is the electron tube (its stack size is what one circuit consumes).
- Socket on a machine (TileCentrifuge.setSocket is the pattern; ISocketable: getSocketCount, getSocket, setSocket, getSocketType):
  - Only a chipset or null is accepted.
  - Removing: if the old slot holds a board, its circuits get onRemoval(i, tile) (in index order); then the slot is set.
  - Inserting: the slot is set, then the board's circuits get onInsertion(i, tile).
  - onLoad(i, tile) and onTick(i, tile) are per circuit index from the machine (engines and farm slices). getSocketType = board's layout socket type.
  - The board's NBT is not changed by the machine.
- ISpeedUpgradable: applySpeedUpgrade(double, double). Interface only, used by machines (engines and farm slices).
- CircuitLibrary: a WorldSavedData per player ("CircuitLibrary_<name>") with empty load and save. Holds nothing.
- CircuitId: constants 1 ELECTRIC_CHOKE_I, 2 FIRE_DAMPENER_I, 3 ELECTRIC_EFFICIENCY_I, 4 ELECTRIC_BOOST_I, 5 ELECTRIC_BOOST_II. Not used in this slice.
- Tooltip (CircuitBoard.addTooltip): gold layout usage line, then each circuit's tooltip; more than 4 lines and not shift -> an italic "<...>" line instead.

### Workbenches: Soldering iron
- Item: ItemSolderingIron (id soldering_iron; class not read). Its GUI: ContainerSolderingIron, GuiSolderingIron (texture solder.png,
  176 wide, 205 high). Item inventory ItemInventorySolderingIron: 6 slots, stack limit 1, RevolvingList of all registered layouts
  (current starts at the default layout).
- Slots: 0 blank board (SlotFiltered, x 152, y 12); 1 finished board (SlotOutput, x 152, y 92); 2..5 electron tubes (SlotFiltered at
  x 12, y 32 + i*20; row i). Player inventory at (8, 123).
- Layout selection: button id 1 at (12, 10) (12x18, "<") -> regressLayout; button id 2 at (130, 10) (">") -> advanceLayout. The
  current layout's name is drawn centred at x 8..146, y 16. Layout changes are sent to the client (PacketGuiLayoutSelect).
- Rows (GuiSolderingIron, i in 0..3, rows at y 36 + 20*i, text at x+32): the matched circuit's name and "(limit)", or "(no effect)"
  when no recipe matches the tube. When the tube slot is empty and the layout's socket type is FARM, the farm direction name
  (FarmDirection values[i], localised "gui.solder.<name>") is drawn at x+17.
- Solder action (ItemInventorySolderingIron.onSlotClick), only when the layout is not DUMMY:
  1. Slot 0 holds a board with stack size <= 1, slot 1 is empty, and the board is a chipset with a valid meta.
  2. The number of matched circuits (getCircuits(false)) equals the type's sockets.
  3. getCircuits(true): for each row i (0..3) with a tube that matches and whose circuit count so far is below the circuit's
     limit (getCount by UID), consume the recipe's resource stack size from the tube and set circuits[i].
  4. Output: createCircuitboard(type, layout, circuits) in slot 1; slot 0 emptied.
  Note: the match count uses all four tube slots, so a board of one socket with tubes in rows 0 and 1 cannot solder.
- Error states (getErrorStates):
  - NO_CIRCUIT_LAYOUT: layout is DUMMY; or the tubes in the first `sockets` rows match but the total matched count is not `sockets`.
  - NO_CIRCUIT_BOARD: slot 0 empty.
  - CIRCUIT_MISMATCH: non-empty tubes in rows 0..sockets-1 are not `sockets` in number.
- Save: the item's inventory and layout (save path of ItemInventory not read; layout is held in the RevolvingList).
- Blank board NBT: none (plain stack of the type's meta).

### Workbenches: Open reads
- Layout save: whether the soldering iron keeps its current layout in its NBT is not read (ItemInventory base).
- InventoryEscritoire: slot filters for 0 and 7..11, and the caller of EscritoireGame.initialize (open).
- InventoryAnalyzer: slot filters for 0..11 (only the positions from ContainerAnalyzer are used here).
- ItemSolderingIron: its own onItemUse or drop behaviour (not read).
- CircuitBoard.readFromNBT: a missing layout calls getDefaultLayout() but does not assign the result, so the layout stays null
  (getSocketType would then fail). Recorded as a bug candidate, not changed here.
