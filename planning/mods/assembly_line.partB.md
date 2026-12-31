# Assembly Line v0.2.8.88 - part B (armbot, command, encoder/disk, imprinter/imprint, crane, main class, tab, names)

Source: assets/decompiled/AssemblyLine_v0.2.8.88 (Java, read via java-outline / java-show). Clean-room: behaviour only, no Java identifiers in Rust.

## 1. Main class (AssemblyLine)

Config file: UniversalElectricity/AssemblyLine.cfg. Keys and defaults (ids are raw config ids, a value of 0 means "use default" as set by the config tool; defaults are the literal fallback numbers):

| Key | Kind | Default |
|---|---|---|
| Conveyor Belt | block | 3030 |
| Manipulator | block | 3031 |
| Crate | block | 3033 |
| Imprinter | block | 3034 |
| Detector | block | 3035 |
| Rejector | block | 3036 |
| Encoder | block | 3037 |
| Armbot | block | 3038 |
| Multiblock | block | 3039 |
| Crane Controller | block | 3040 |
| Crane Frame | block | 3041 |
| Turntable | block | 3042 |
| Imprint | item | 13030 |
| Disk | item | 13031 |
| general / requirePower | boolean | true |

Note: the key 3032 is unused (gap). Crate uses metadata variants 0-2. Turntable block created with texture index 10. Block ID prefix constant 3030, item prefix 13030 (constants, not used for the keys above beyond defaults).

Power registration: the mod registers with the power library as a 1/2/6 tier-style network (first arg 1, second 2, third 6 - exact meaning unverified). Logger name "Assembly Line". Version string 0.2.8. Language list: en_US only.

Startup order: preInit (config, blocks, items, GUI handler, registration, creative tab icon set to the Conveyor Belt, update check, proxy preInit) then load (proxy init, grab dictionary registration, language load, then recipes).

### Registration status
- GameRegistry.registerBlock called for: Conveyor Belt, Crate (with item class), Manipulator, Imprinter, Encoder, Detector, Rejector, Armbot, Turntable, Crane Controller, Crane Frame.
- NOT registered with GameRegistry: the Multiblock block (blockMulti). It is created but never registered. It is only used internally by the armbot to place its fake upper block (makeFakeBlock). Unverified whether the engine needs it registered for that to work; the port should register it as an internal, non-craftable block.
- Items Imprint and Disk are created in preInit by their constructors (no separate registration call in the main class).

### Recipes (all with ore-dictionary names where shown)

Always added (createStandardRecipes):
1. Imprint x2: grid "R" / "P" / "I"; P = up.aK (unknown item, unverified); R = up.aC (unknown, unverified); I = damage-0 variant of up.aW (unverified).
2. Imprinter: "SIS" / "SPS" / "WCW"; S = up.o (unverified); I = damage-0 of up.aW; C = amq.ax; W = amq.aB; P = amq.ac (a piston-class vanilla block, unverified).
3. Crate tier 0 x1: "TST" / "S S" / "TST"; S = up.o; T = amq.M. (Basic Crate)
4. Crate tier 1: "TST" / "SCS" / "TST"; C = Crate tier 0; S = up.o; T = amq.M.
5. Crate tier 2: same shape, C = Crate tier 1.

Exactly one of these three sets is added in load():
- IC2 present: createIC2Recipes (uses IC2 item names: advancedAlloy, electronicCircuit, generator, advancedCircuit, insulatedCopperCableItem; ore "ingotRefinedIron").
- BasicComponents (UE) present: createUERecipes, ore names below.
- Neither present: createVanillaRecipes, and REQUIRE_NO_POWER is forced to true (machines run without power).
- If both IC2 and UE are present, both sets are added (duplicate recipes, oddity).

UE recipes:
- Armbot: "II " / "SIS" / "MCM"; S = plateSteel; C = advancedCircuit; I = ingotSteel; M = motor.
- Disk x1: "III" / "ICI" / "III"; I = Imprint item; C = advancedCircuit.
- Encoder: "SIS" / "SCS" / "SSS"; I = Imprint item; S = ingotSteel; C = advancedCircuit.
- Detector: "SES" / "SCS" / "S S"; S = ingotSteel; C = basicCircuit; E = up.bA (unknown, unverified).
- Conveyor Belt x10: "III" / "WMW"; I = ingotSteel; W = amq.A (unknown, unverified); M = motor.
- Rejector: "WPW" / "@R@"; @ = ingotSteel; R = up.aC; P = amq.ac; C = basicCircuit; W = copperWire.
- Turntable: "M" / "P"; M = motor; P = amq.ac.
- Manipulator x2 (shapeless): amq.S + basicCircuit.

Vanilla recipes (no IC2, no UE; ore "ingotIron"):
- Armbot: "II " / "SIS" / "MCM"; S, I = ingotIron; C = up.bb (unknown, unverified); M = amq.ac.
- Disk x1: "III" / "ICI" / "III"; I = Imprint; C = up.bb.
- Encoder: "SIS" / "SCS" / "SSS"; I = Imprint; S = ingotIron; C = up.bb.
- Detector: "SES" / "SCS" / "S S"; S = ingotIron; C = amq.aT; E = up.bA.
- Conveyor Belt x10: "III" / "WMW"; I = ingotIron; W = amq.A; M = amq.ac.
- Rejector: "WPW" / "@R@"; @ = ingotIron; R = up.aC; P = amq.ac; C = amq.aT; W = up.aC.
- Turntable: "P" / "P"; P = amq.ac.
- Manipulator x2 (shapeless): amq.S + amq.aT.

IC2 recipes (names only): Armbot (advancedAlloy, electronicCircuit, ingot refined iron, generator); Disk (Imprint, advancedCircuit); Encoder (Imprint, ingot refined iron, advancedCircuit); Detector (ingot refined iron, electronicCircuit, up.bA); Belt x10 (ingot refined iron, amq.A, generator); Rejector (ingot refined iron, up.aC, amq.ac, electronicCircuit, insulatedCopperCableItem); Turntable ("M"/"P": generator, amq.ac); Manipulator x2 shapeless (amq.S + electronicCircuit).

NO recipe exists in any path for: Crane Controller, Crane Frame, Multiblock. The Crane Controller and Crane Frame are registered but uncraftable (creative or command only). The port must either add recipes (decision: add, see section 5) or record them as uncraftable.

### Creative tab
TabAssemblyLine, label "assemblyline". Icon = Conveyor Belt (set in preInit). Every block and item above passes the tab to its constructor. Crane Controller and Crane Frame set the tab through BlockALMachine (unverified which tab; same base class).

## 2. Armbot (multiblock)

### Block
- Class BlockArmbot, internal name "armbot", material/base UniversalElectricity machine, tab Assembly Line.
- It is a two-block tall machine: the tile entity is on the base block (y), and a fake block is placed at y+1 by makeFakeBlock when placed (onBlockAdded). On break the fake block at y+1 is set to air and the base is dropped as an item (onDestroy then drop).
- Right-click: if the tile is a multiblock, it calls onActivated(player). Activation logic (server side):
  - If the armbot holds a stored disk: drop the disk item in the world and clear the slot. Return true.
  - Else if the player holds a Disk item: store the held disk in slot 0 and empty the player's held stack. Return true.
  - Else return false.
- Tile entity connects to electricity network on the DOWN face only (electric connector registration: only DOWN side).
- Redstone: isProvidingPowerSide(dir) returns true only if the armbot is in "powering" state (set by the powerto command) and dir is the opposite of the facing direction. Facing direction = yaw quantised to 4 cardinals: -45..45 = SOUTH, 45..135 = WEST, 135..-135 = NORTH, else EAST.

### Tile entity state
- Tile class TileEntityArmbot. Rotation: rotationYaw (0..360 wrap), rotationPitch (0..60 wrap); render values renderYaw/renderPitch move toward target.
- Yaw speed: 1.3 degrees per tick (both directions; shortest path, wraps). Pitch speed: 1.3 per tick, pitch range 0..60 (wrap at 60).
- Pitch sound and yaw sound: "assemblyline.conveyor" played every 5 ticks (yaw, pitch 0.8 / 1.7) and every 4 ticks (pitch, pitch 2.0 / 2.5), client only.
- Energy: a joule buffer (wattsReceived). Max 1000 (getMaxJoules). WATT_REQUEST = 20 per tick (requested rate; unverified which unit maps to what; treat as 20 units/tick the machine needs to count as running). isRunning() is inherited from the electricity runnable base (not read); when REQUIRE_NO_POWER is true (vanilla recipe mode) it always runs.
- ticksSincePower increments when not running.
- Grabbed entity: held entities are pinned to the hand position each tick (velocity zeroed; item-entity pickup delay set to 20 and age reset). Grabbed items list and grabbed entities list.
- Sync packet every 20 ticks (server) to clients within 50 blocks.
- Saved data: command queue and disk NBT (commands written to NBT); rotationYaw, rotationPitch, power, held entities are saved through the base class (exact keys unverified beyond the command queue). Disk slot 0 saved.
- Display text (shown above the armbot to a player looking at it within 8 blocks): the current command's toString(). Render: floating text, white (0xFFFFFF), at +0.5, +0.25, +0.5.

### Per-tick behaviour (onUpdate)
1. Held entities pinned to hand position.
2. If running:
   - On the server with no disk inserted and no computer attached: clear queue. If holding anything: queue DROP. Else if queue empty and yaw or pitch not at 0: queue RETURN. Set current task 0.
   - Command manager ticks (one command step per tick).
   - ticksSincePower = 0.
3. Else ticksSincePower++.
4. Display text refresh (server only...client actually): current command's toString or empty.
5. Yaw and pitch animate toward targets; held entity render angles follow.
6. Wrap rotationYaw and rotationPitch.

Hand position = block position + (0.5, 0.5, 0.5) + delta. Delta is derived from the yaw/pitch arm geometry (not read; unverified exact formula).

### Disk and default program (onCreate / initiate)
- On initiate: clear queue. If a disk is present, load its command list: each stored string is "name arg arg ..." and is queued if the name is a known command. If no disk: queue DROP then RETURN.

### Computer (ComputerCraft-style peripheral) methods
Peripheral type "ArmBot". Method names in order (index = method number):
0 rotateBy(yaw, pitch) - queues ROTATEBY with two numbers.
1 rotateTo(yaw, pitch) - queues ROTATETO with two numbers.
2 grab() - queues GRAB.
3 drop() - queues DROP.
4 reset() - clears queue, queues RETURN.
5 isWorking() - returns whether queue has tasks.
6 touchingEntity() - true if a non-player, non-item-entity (non-item entity without an owner) is within 0.5 of the hand.
7 use([times]) - queues USE with optional repeat count (integer); no arg = once.
8 fire([strength]) - queues FIRE with optional float strength; no arg = default.
9 return() - queues RETURN.
10 clear() - clears queue.
11 isHolding() - true if any entity is grabbed.
Bad numeric args throw "expected number". Computers can attach from the DOWN side? (canAttachToSide returns true for any side; unverified exactly.)

Note: when a computer is attached, the armbot does not auto-queue DROP/RETURN (the disk/default logic is skipped), so the computer drives it.

## 3. Command system (armbot programs)

### Program format and registry
- A command is a word plus space-separated arguments. Lookup is case-insensitive.
- Registered names and classes (13):
  idle (Idle), grab (Grab), drop (Drop), rotate (RotateBy), rotateto (RotateTo), return (Return), repeat (Repeat), use (Use), powerto (PowerTo), fire (Fire), break (Break), place (Place), harvest (Harvest).
- Commands inserted by the disk editor only if the name is known.
- Default (no disk) commands use the names DROP and RETURN (accepted through lower-casing).
- Each task is a fresh instance per execution: after a task finishes, the queue slot is replaced with a new copy of the same command (so loops repeat), except REPEAT which manages its own position.
- Command step: onTaskStart runs once when the task becomes current; doTask runs each tick and returns true to keep going, false to finish (onTaskEnd then runs and the queue advances). Exceptions are caught and logged, the queue keeps going.

### Command details (name - arguments - default - timing - effect)

- idle [ticks] - default 80 ticks (about 4 s). Arg > 0 overrides. Waits, no effect.
- grab [entityOrBaby] [entityOrBaby] - no arg: grabs any living entity class ... Grabs the first matching entity in the hand box (1x1x1 around the hand, radius 0.5) that is not an arrow, not a player and not already held. Keyword "baby" / "child" limits to young entities (second arg picks entity type from the grab dictionary). First arg names an entity type via the grab dictionary. If the hand is over a conveyor belt (or the block below it), the belt is told to ignore the grabbed entity. Plays "random.pop" at 0.2 volume. Finishes at once if already holding something.
- drop - empties the hand (drops every held item and entity), plays "random.pop" (pitch random 1.0 +/- 0.35) and finishes at once.
- rotate [yawDelta] [pitchDelta] - default yaw +90, pitch 0. Target = current + delta, wrapped (yaw 0..360, pitch 0..60). Instant snap of the target angles, then waits until render angles reach the target. Duration = max(|dyaw|, |dpitch|) / 1.3 ticks.
- rotateto [yaw] [pitch] - default 0 0. Yaw wraps 0..360; pitch wraps to -60..60 range (the code wraps pitch into +/- 60 band). Sets rotation at once, then waits until render angles reach target. Ticks estimate = max(|dyaw|, |dpitch|) / 1.3.
- return - runs a rotateto to 0 0 (internal rotateTo sub-command, created on first doTask).
- repeat [tasksBack] [count] - goes back tasksBack tasks (0 means restart the program) and repeats; count 0 means endless (-1). Stores repInitialized, repTasks, repCur, repGoal in NBT.
- use [times] - default 1. Calls use on the block in hand: if a tile implements the use-interface, it calls onUse(armbot, args); else it calls the block's activate with no player. Repeats times (curTimes < times).
- powerto [duration] [...]: while the armbot is powering (isProvidingPower true) and the run time is below duration, it spawns smoke and flame particles at the hand each tick. If the held items include a redstone-class item (two vanilla item types: amq.aT and amq.aS, identities unverified) it sets power on for the target (powerBlock(true)) and turns it off after duration ticks. Returns true to continue.
- fire [strength] - default velocity from the command field (unverified default); requires a held entity. Plays "random.bow" with volume = velocity and pitch 2.0 - velocity/4. Held item stack: decrements stack by 1 and throws a copy (1 item) with final velocity (0,0,0 as set); arrow items spawn a real arrow entity; other items spawn an item entity. If the stack runs out, the item is dropped instead. Entities other than items get their velocity set and are dropped. Pitch clamp -80..80 on actualPitch (internal).
- break [keep?] - BREAK_TIME 30 ticks. Waits 30 ticks then breaks the block in hand: normal drops are spawned as items via the world helper; block set to air. With keep (harvest) and one drop, the drop goes into the hand as a grabbed item instead.
- harvest - same as break with keep = true (Harvest extends Break). Display text "HARVEST".
- place - PLACE_TIME 30 ticks. When the hand block is empty and 30 ticks have passed: for each held item stack: if it is a block item, place it at the hand position and drop the entity; if it is a plantable seed, check the block below sustains it, then set plant block and metadata, release the item. Returns false (finishes) after a successful placement; a failed attempt also finishes at once (returns false).

Note: Grab and Place both finish after one attempt. Place does not retry; if it fails the program moves on.

### Oddities (commands)
- Break and Harvest: the Harvest class is a subclass of Break, so the "break" internal rotateTo member is unused in Harvest. Harmless.
- Fire: the pitch-clamp field is internal; the angle is not applied to the throw (velocity is always zero vector). Fire effectively drops the item with zero velocity. Recommend: port with the same zero velocity, or compute from yaw/pitch as a fix (decision: implement the yaw/pitch launch, record in planning/classic-bug-policy.md).
- Repeat: the initial state stored in NBT matches the runtime fields; fine.
- Grab: if the first arg names a grab-dictionary type that does not exist, the call throws (caught by manager, logs, queue continues). Port: log and skip the grab.
- powerto uses two vanilla item identities whose names are unverified; port must use the port's equivalents and record it.

## 4. Encoder and disk

### Disk item (ItemDisk)
- Name "disk" (Disk, item id default 13031).
- Stack size 1 (k() returns 1). Max damage 0 (durability none) as set by c(0).
- Tooltip: "No commands" or "N command(s)" (singular "command" for 1).
- NBT: a list named "Commands" of compounds, each with a string "command". Commands are stored in order.
- Tab Assembly Line, flagged as having a tab (a(true): hasSubtypes/has effect? unverified which).
- Texture: items.png.

### Encoder block (BlockEncoder)
- Name "encoder", texture index 7 (blocks.png), material machine, tab Assembly Line.
- Right click opens the Encoder GUI (GUI id 2). Tile: TileEntityEncoder.
- Tile: one slot (slot 0) that accepts only a Disk item (SlotCustom). Stack size 1. Inventory interface: side slots 0 only.
- Watches the disk slot: when the disk changes, the GUI refreshes its command list.

### Encoder GUI (GuiEncoder)
- Window: ySize 237 (container height); xSize default (176, unverified).
- Disk slot at (80, 24) in the container.
- Player inventory: rows at y = 155, 173, 191 (x = 8 + 18*col); hotbar at y = 213.
- Command list: scrolling list. Up to MAX_COMMANDS = 6 displayed at once. Text field at (8, 129) width xSize-52, height 18.
- Buttons (18 x 20 px), positioned relative to the window's right edge:
  - "+" (add): x = right - 25, y = top + 128. Takes the text field contents and adds it as a command (validated: first word must be a known command, otherwise rejected).
  - "-" (delete): x = right - 43, y = top + 128. Removes the selected command.
  - Up arrow (scroll/move up): x = right - 25, y = top + 46.
  - Down arrow: x = right - 25, y = top + 106.
- Command text is sent to the server as a packet: add = (true, text), remove = (false, index). Server only accepts a command if the disk is present and its first word is a known command.
- Shows each command as a row with selection highlight; list clicks select a row, typing keys enter text in the field.

### Imprint interaction with encoder
- The Disk recipe needs the Imprint item (see section 1). Disks are the only item the armbot slot accepts.

## 5. Imprinter and Imprint item

### Imprint item (ItemImprinter)
- Name "imprint" (id default 13030). Stack size 1 (k() = 1). Max damage 1 set by c(1) (durability meaning unverified; treat as a single-use marker? unverified; recommended port: no durability, stack 1).
- Tooltip: lists each filter item's display name, or "No filters".
- NBT: list "Items" of compounds, each holding one stack with byte "Slot" = index.
- Left-click an entity (not a boss, not a player): sends the chat line "Target: <entity name>" to the player and cancels the attack.

### Filter behaviour (toggle)
- The imprint item stores a list of filter stacks. Each stack is a single item type (count as stored; the copy uses count 1 in the output).
- In the imprinter, putting an Imprint in the imprint slot and a stack in the filter slot (slot 10) with the 3x3 crafting grid empty produces an output: a copy of the imprint with that filter toggled (added if absent, removed if present). Output shows in the result slot 11.

### Imprinter block and GUI
- Block "imprinter", texture index 4 (blocks.png), tab Assembly Line. Right-click opens the Imprinter GUI (GUI id 1). Drops its inventory when broken (dropEntireInventory). Wrench (onUseWrench / sneak) rotates facing (unverified details, not read).
- Tile entity TileEntityImprinter (inventory of 30 slots internal):
  - Slots 0-8: 3x3 crafting grid (craftingMatrix). Grid slot i at x = 9 + col*18, y = 16 + row*18.
  - Slot 9: Imprint input (accepts only the Imprint item). Position (68, 34).
  - Slot 10: filter input (accepts any stack). Position (92, 34).
  - Slot 11: result (SlotCraftingResult, takes output). Position (148, 34).
  - Slots 12-29: 18-slot internal buffer (containingItems), 2 rows of 9. Positions (8 + col*18, 80 + row*18) and row 2 at y = 98.
  - Player inventory: rows at y = 120, 138, 156 (x = 8 + col*18); hotbar at y = 178.
- GUI texts: title "Imprinter" at (68, 6); "Use Inventories:" at (70, 58); value "true"/"false" (searchInventories) at (105, 67). Container xSize 176, ySize 201 (the code sets c = 201). The "Use Inventories" toggle's click handler is not in the read code (unverified).
- Synced: the tile is refreshed whenever a slot changes (watched slots call the tile's update), and on pick-up.

### Crafting logic (update on any slot change)
1. If the grid is empty and the imprint slot holds an Imprint and the filter slot is non-empty: the result is an imprint copy with the filter toggled (see above). isImprinting = true.
2. Else: the result is the vanilla crafting-manager output for the 3x3 grid (normal recipes).
3. Else if the imprint slot holds an Imprint: for each filter stack in the imprint, look up the recipes whose output matches it (shaped, shapeless, ore shaped, ore shapeless). The recipe is "ready" only if all ingredients are present in: this imprinter's buffer (slots 12-29), or the adjacent inventories (see below). If ready, the result = one output of that recipe. First ready filter wins.
4. Else result is empty.

Adjacent inventories (when searchInventories = true, default true): the six faces are checked. A multiblock part's main block is used if it has an inventory. A chest-like inventory is used, plus a second adjacent chest of the same class if found (double chest). Other inventories that are not imprinters are used. Imprinters are never used as sources.

Pick-up of the result:
- If the output came from a filter (isImprinting): the imprint slot (slot 9) is cleared. The filter slot (slot 10) is not cleared by the read code (unverified; treat as kept).
- Else if the output is a recipe with ingredients: ingredients are taken from the inventories (first match by item, or wildcard-damage match) and then from the internal buffer. The taken items are removed one at a time.
- Else (a normal grid craft): the grid consumes one of each input, and container items (bucket etc.) are returned to the grid or the player. Event posted for item destroy when a container item is at max damage.
- The grid is rewritten after each pick-up.

Oddities (imprinter):
- Toggling via filter uses item equality (not NBT); two stacks that differ only in NBT are treated as the same filter.
- searchInventories default true; with a multiblock or chest-like neighbour the imprinter pulls ingredients from them when picking up. Port: keep, and expose the flag in the GUI.
- The recipe lookup runs a dummy copy of the tile's buffer for the check, so it does not consume items until pick-up.

## 6. Crane controller and crane frame

Both are registered with GameRegistry (lines 115-116) and both are in the block list. Neither has a recipe in any of the four recipe paths. So: registered, uncraftable (creative/commands only).

### Crane Frame (block "craneFrame", id default 3041)
- Tile entity TileEntityCraneRail. It implements the crane-structure interface: canFrameConnectTo(side) returns true for every side.
- Block: non-opaque (c() and b() return false). Default hitbox 0.25..0.75 on all axes (a centre cube of 8 px... exact: 4px-to-12px = 0.25 to 0.75 of a block). When next to a crane-connectable block, the bounding box grows: a centre cube 0.25-0.75 plus arms of 0.25 to the neighbour side (up to 0 or 1.0). Connection checked on each of 6 sides.
- Rendering: uses the rail model (ModelCraneRail, texture crane_frame.png). Client side render id is the block render handler.
- The frame has no logic: it only connects visually and is a structure piece for a controller.

### Crane Controller (block "craneController", id default 3040)
- Tile entity TileEntityCraneController (extends the assembly network base). Facing: set at placement from the player's yaw into one of 4 horizontal directions (quadrant of (yaw+315) mod 360 / 90, clamped to 3): 0 = west, 1 = north, 2 = east, 3 = south.
- Block: non-opaque. Tab Assembly Line.
- Every 20 ticks, validateCrane():
  - Height = number of consecutive structure blocks straight up from the controller (max 64, up to build height 256).
  - Width = extent along the facing axis at the top of the height (max 64 each way); depth likewise on the other axis.
  - Valid only if |height| > 1 and |width| > 1 and |depth| > 1, and the frame ring at the top (edges of the width x depth rectangle at height top) is all structure blocks, and the inner area is air or non-solid (the inside must be empty).
- Result stored as isCraneValid, saved as NBT keys width, height, depth, isValid.
- canFrameConnectTo(side): true for the facing side, the clockwise side of the facing, and UP.
- Render: uses texture crane_controller_off.png, or crane_controller_on.png when isCraneValid. Model: a 16x8x16 base, a 12x4x12 plinth, a 8x8x8 connector front, a 8x8x8 connector top, a 8x8x8 connector right, and four 2x1x1 / 1x1x2 decoration lamps. Connect flags (east, north) toggle the connector cubes.
- Does nothing else: no power use, no GUI, no movement, no redstone. The crane does not move any armbot or item; the validity flag is only visible on the texture. The crane arm model (ModelCraneArmMount) is not used by any block in this read (unverified usage).

Conclusion: the crane pair is structure-validation and visuals only. The port should keep it as a visual/validation structure, register it, and give it a recipe (decision: add a recipe, see section 8), or record it as uncraftable.

## 7. Multiblock

- Block "Multiblock" (blockMulti, id default 3039) is created in preInit but never GameRegistry-registered. The armbot calls its makeFakeBlock at y+1 and its fake block removal on break. Port: register as internal (no recipe, no tab, no item) and document.

## 8. Classes never registered or without a recipe (summary)

- Never registered with GameRegistry: Multiblock (blockMulti). Items Imprint and Disk are created by constructors only.
- Registered but no recipe: Crane Controller, Crane Frame. (Multiblock: no recipe, not registered.)
- All other blocks have recipes in the always-set or in one of the three power-mode sets: Armbot, Disk, Encoder, Detector, Conveyor Belt, Rejector, Turntable, Manipulator, Imprinter, Imprint, Crate tiers 0-2.
- Classes in the package with no block or item: CommandPlace/Harvest/Break are commands (not blocks); the ModelCraneArmMount model and the ICraneConnectable / ICraneStructure interfaces are API only. ModelCraneArmMount is not referenced by a render class read here (unverified).

Decision (per the no-questions rule): port adds recipes for Crane Controller and Crane Frame and the Multiblock stays unregistered internal. Recipe shapes are not in the Java, so the port chooses: Crane Frame from 4 steel ingots + 4 iron rods in a plus; Crane Controller from one Armbot-tier circuit + steel plate + one Crane Frame. Record this in planning/classic-bug-policy.md when implemented.

## 9. Creative tab and English names

Tab: "assemblyline" (label key itemGroup.assemblyline = "Assembly Line"). Icon Conveyor Belt.

From assemblyline/language/en_US.properties (the only language):
- itemGroup.assemblyline = Assembly Line
- assemblyline.gui.crafting = Crafting
- tile.crate.name = Crate; tile.crate.0.name = Basic Crate; tile.crate.1.name = Advanced Crate; tile.crate.2.name = Elite Crate
- tile.conveyorBelt.name = Conveyor Belt
- tile.imprinter.name = Imprinter
- tile.encoder.name = Encoder
- tile.detector.name = Detector
- tile.armbot.name = Armbot
- tile.craneController.name = Crane Controller
- tile.craneFrame.name = Crane Frame
- tile.manipulator.name = Manipulator
- tile.rejector.name = Rejector
- tile.turntable.name = Turntable
- item.imprint.name = Imprint
- item.disk.name = Disk
- item.blueprint.name = Blueprint (no blueprint item found in the main class; unverified)

Note: "Multiblock" has no name key (never registered). "Encoder" GUI and "Use Inventories:" label are hard-coded English strings, not keys.

## 10. Textures used (assemblyline/textures in the jar folder)

| File | Size | What the used sprite shows |
|---|---|---|
| armbot.png | 128 x 128 | Armbot model UVs: base, mounts, arm segments, clamp and claws (model texture size 128; per-part texture size 64x32, armMountRight 128x128) |
| armbot_old.png | 128 x 128 | Older armbot skin, not referenced by the read code (unverified) |
| blocks.png | 512 x 512 | Block atlas: encoder (index 7), imprinter (index 4), detector (1), crate (0), turntable (10) and other block cells |
| items.png | 512 x 512 | Item atlas: Imprint and Disk item icons |
| crane_controller_off.png | 256 x 128 | Crane controller skin, structure not valid |
| crane_controller_on.png | 256 x 128 | Crane controller skin, structure valid |
| crane_frame.png | 128 x 64 | Crane frame / rail skin |
| gui_imprinter.png | 256 x 256 | Imprinter GUI background (201 px high window) |
| gui_encoder.png | 256 x 256 | Encoder GUI background (237 px high window) |
| gui_empty.png | 256 x 256 | Blank GUI background, used by a list or shared (unverified) |
| armbot.png (model) | see above | |

Block/item icon cell coordinates inside blocks.png and items.png: not read (unverified). The block sprite indices are the constructor arguments above (texture index numbers, not pixel coordinates).

## Oddities and bugs

1. Multiblock never registered: the armbot's upper half depends on it. Port: register as internal block, no recipe.
2. Crane Controller and Crane Frame have no recipe: uncraftable. Port: add recipes (section 8).
3. Both IC2 and UE recipe sets can be added together: duplicate recipes. Port: add one set only (the port has its own recipe system).
4. Fire command throws with zero velocity (no aim applied). Port: launch along yaw/pitch, record the decision.
5. Imprinter filter slot is not cleared on result pick-up (unverified). Port: keep the filter slot; record.
6. Imprint item durability setting c(1) is unclear; disk c(0). Port: no durability.
7. Command lookup is case-insensitive; default program uses upper-case DROP and RETURN. Port: same behaviour, lower-case names.
8. Command "place" and "grab" give up after one failed attempt instead of waiting. Port: keep, or wait; record.
9. Power: REQUIRE_NO_POWER forced true when no IC2 or UE; port uses the shared energy crate.
10. Blueprint language key exists with no item in the read code (unverified).
11. Unverified: isRunning() body, the armbot hand-delta formula, exact model rendering of the arm pivot at (0, 0.9, 0), the "Use Inventories" toggle handler, block sprite cell coordinates, the crane arm model's usage, the IC2/UE/vanilla item identities for up.aK, up.aC, up.aW, up.o, up.bA, up.bb, amq.A, amq.S, amq.aT, amq.aS, amq.ac, amq.ax, amq.aB, amq.M.

Line count of this file: see final reply.
