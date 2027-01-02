# part06: pipes, gates, wires, facades (with part07's six files)

Source: Direwolf20 client build (`assets/decompiled/buildrust`), `buildrust/transport/**`. Tekkit Classic has no gates, wires, facades, emerald, void or sandstone pipes. Numbers are from the Java; `not read` marks what this part did not open.

Shape shared by every pipe (block `pipe`): centre box 4/16..12/16 on all axes; each connected side extends the arm to the face (0 or 16). A facade adds a 1/16 plate on its face, full face extents, the other axes forced to 0..1 (BlockGenericPipe:52-180). Pipe durability 0.25 (pipes.durability, DefaultProps:91).

## Systems

### Item transport (PipeTransportItems, all `pipe_items_*`)
- Normal speed 0.01 blocks per tick (Utils.pipeNormalSpeed, Utils:31). Default readjust (PipeTransportItems:43-54): speed above normal drops 0.01 per block, floor 0.01.
- Stack limit 100 items per pipe (pipes.maxItems, BuildRustTransport:163-164). Items on one pipe group at 32 (groupItemsTrigger, :166). Over the limit after grouping: explodes, power 1.0 (PipeTransportItems:87-91).
- Routing (PipeTransportItems:130-150): never back; side must be open; target must accept (same-kind pipe, IPipeEntry, or inventory with room, :152-164). Random choice among legal sides (:120-128).
- No exit: output unknown at centre, item drops at the input side (moveSolids, :184-254). Reaches a non-pipe non-inventory block: drops at output side (handleTileReached, :256-281). Inventory with leftover: reverseItem (:96-118).
- Void item pipe: the drop sets stack size 0, the item is destroyed (PipeItemsVoid:27-29).

### Item pipe kinds (`pipe_items_*`)
- wood: default speed; routing default; extraction (see Item extraction). Texture base 16, plain 31 (plain on the input side).
- cobblestone: default speed, refuses stone logic (see Connections).
- stone: speed drops 0.005 per block, floor 0.01 (PipeItemsStone:29-37); no routing filter (filterPossibleMovements returns as is). Texture 29 (sides vary).
- iron: routes only out of one side (PipeLogicIron:80-82, the side stored in metadata). Wrench cycles the side (blockActivated:60-71 -> switchPosition:21-44; skips wood logic and structure cobblestone; next side with IPipeEntry, inventory, tank or pipe). Redstone toggles the side (switchPower:13-19). Texture base 18, plain 19.
- gold: speed doubles per block, capped at 0.3 (30x normal), floor 0.01 (PipeItemsGold:34-41). Texture 30.
- diamond: 6 sides x 9 filter slots (54 slots, GUI 6 rows x 9). Item id match, subtype match if damageable; a side with no filter is default (PipeItemsDiamond:33-62). Speed via defaultReajustSpeed (:69-71). Texture 21 on the centre (`BuildRustTransport.diamondTextures` per side: values not read).
- obsidian: item extraction with suction (see Item extraction). Texture 28.
- emerald: wood extraction from ISelectiveInventory, 9 round-robin filter slots (PipeItemsEmerald:50-68). Costs stack count MJ per extract.
- void: destroys items (above).
- sandstone: connects to pipes only (PipeLogicSandstone:7-9). Texture 143.

### Item extraction (`pipe_extraction`)
- Wood item pipe: configure(latency 50, min 1, max 64, minActivation 1, maxStored 64), configurePowerPerdition(64,1) (PipeItemsWood:27-28). doWork:65-97 pulls from the inventory in front; 1 MJ per item moved (checkExtractGeneric:169-182 useEnergy(1,count)); an empty pull costs 1 MJ per tick (doWork:91).
- Emerald: as wood, with the filter (above).
- Obsidian: configure(25, 1, 64, 1, 256), perdition(1,1) (PipeItemsObsidian:31-32). Tries distances 1..4 (doWork:119-127); idle 1 MJ; canSuck:231-252 costs distance MJ per item (useEnergy(1,distance)). Sucks items and minecarts (minecarts at distance 1). Box: getSuckingBox:55-116. trySucc:129-162.
- Wood liquid pipe: see Liquids (buffers from tanks).

### Liquid transport (PipeTransportLiquids, all `pipe_liquids_*`)
- Capacity 250 mB per section (LIQUID_IN_PIPE, getCapacity:48-50). Default flowRate 10 per tick (:28), travelDelay 12 (:27). TTLs: INPUT 60, OUTPUT 80, OUTPUT_COOLDOWN 30 (:21-23).
- Connects to tanks, pipes, and IMachine.manageLiquids; allowsConnect only liquid transports (PipeTransportLiquids:327-345).
- Gold liquid pipe: flowRate 40, travelDelay 4 (PipeLiquidsGold:9-13). Stone and cobblestone liquid pipes: base defaults (PipeLiquidsStone:9-11, PipeLiquidsCobblestone:9-11).
- Wood liquid: configure(50, 1, 100, 1, 250), perdition(1,1) (PipeLiquidsWood:33-34). doWork:38-57 buffers up to 1000 mB from the tank in front, 1 MJ per 1000 mB (:52). updateEntity:70-90 moves up to flowRate per tick.
- Iron liquid: output side only (PipeLogicIron); texture base 115, plain 19.
- Sandstone liquid: accepts fill only from pipes (PipeLiquidsSandstone:27-35).
- Void liquid: fill returns the amount, i.e. destroyed (PipeLiquidsVoid:26-28).
- Emerald liquid: not read (assumed wood-like; confirm).

### Power transport (PipeTransportPower, `pipe_power_*`)
- Internal store per side (6 sides). MAX_POWER_INTERNAL 10000; OVERLOAD_LIMIT 7500 (display). Reaching 10000 on a side explodes the pipe (power 3.0, receiveEnergy:198-201).
- receiveEnergy(from, val) (:187-203): stores val * (1 - powerResistance) when BuildRustTransport.usePipeLoss is on (default not read), else val.
- powerResistance 0.05 default; gold 0.005 (PipePowerGold:10-11).
- Decay: each world tick a side with no request this tick loses 1 stored MJ (step:170-185).
- requestEnergy adds to nextPowerQuery (:205-213); the update (lines 140-160 of the transport) passes energy to neighbours that asked. Full formula not read.
- Connects to pipes, IMachine and IPowerReceptor; allowsConnect power transports only (:41-43, :249-251).
- Wood power pipe: configure(50, 2, 1000, 1, 1000), perdition(1, 100) (PipePowerWood:23-24). Overheat counter MAX 100 ticks (PipePowerWood:14, 57-86); above 40 MJ it leaks to neighbour pipes at 1/40 of stored.
- Stone power pipe: texture 120. Gold power pipe: texture 122. Wood power pipe: base 118, plain 31.

### Structure transport (`pipe_structure_cobblestone`)
- allowsConnect structure transports only (PipeTransportStructure:5-7). Cobblestone logic: refuses stone-logic pipes. Skipped by the iron wrench.

### Waterproof (`pipe_waterproof`)
- Not read. Id from the outline only. Behaviour to confirm before tickets go past content.

### Gates (`pipe_gate*`, feature `pipe_gate_logic`)
- Java: one ItemGate with 7 metas (Gate.GateKind: Single, AND_2, OR_2, AND_3, OR_3, AND_4, OR_4; BuildRustTransport:234-237, ItemGate:52-60). The port splits them: meta 0 `pipe_gate` (Single), 1 `pipe_gate_iron_and` (AND_2), 2 `pipe_gate_iron_or` (OR_2), 3 `pipe_gate_gold_and` (AND_3), 4 `pipe_gate_gold_or` (OR_3), 5 `pipe_gate_diamond_and` (AND_4), 6 `pipe_gate_diamond_or` (OR_4). Series 1 is the autarchic set: `pipe_gate_autarchic` and `pipe_gate_autarchic_{iron,gold,diamond}_{and,or}`.
- Tier names are the language file's ("Iron AND Gate" etc.); not in the Java code.
- Autarchic: adds EnergyPulser (GateVanilla:22-27, 100-108). Not on the wood power pipe.
- Triggers and actions (GateVanilla:149-209): red/blue/green/yellow signal wires; energy pulser action. Wire colours by kind: >= AND_2 red; >= AND_3 blue; >= AND_4 green and yellow.
- Pipe holds 8 trigger and 8 action slots (Pipe:41-43). Pipe triggers: empty, items, energy, liquids, plus gate triggers (PipeTriggerProvider:11-34).
- EnergyPulser (update:18-33): when the gate is active, a pulse runs progress 0 to 1; past 0.5 it sends 1.0 MJ to the pipe's power provider from the WEST side, then resets.
- Gate GUI 175 wide; file gate_interface_1 (Single), _2 (AND_2/OR_2), _3 (AND_3/OR_3), _4 (AND_4/OR_4) under /gfx/buildrust/gui (Gate:289-299). Title centred y 15; inventory label y 110 (GuiGateInterface:81-86). Single: trigger (65,54), action (99,54). AND_2/OR_2: triggers (65,46),(65,64), actions (99,46),(99,64). AND_3/OR_3: triggers x 60 y 36+18k, actions x 112, parameters x 78. AND_4/OR_4: triggers x 8 and 100, actions x 60 and 152, parameters x 26 and 118. Signal icons at 176,0/18 in the gate texture. Height 207 for _1 to _4 (per GateVanilla GUI size; the _3/_4 height not read).
- Gate icon: ItemGate.b:20-45 row 2 (series 0) or 3 (series 1), 16*row+6..12.
- Gate recipes (assembly table, energy in MJ): plain gate 20000 from chipset 0; autarchic 10000; AND/OR iron 40000, gold 80000, diamond 160000. Ingredient lists not read (BuildRustSilicon).
- Gate on the block: BlockGenericPipe:315-402 sets pipe.gate = GateVanilla; not on the interface. Sneak with empty hand strips gate and wires (stripEquipment:404-427). Gate stubs: an unconnected side with no facade draws a stub: 0.15..0.25 or 0.75..0.85 along the axis, 0.3..0.7 across (PipeWorldRenderer:327-366).

### Wires (`pipe_wire_{red,blue,green,yellow}`)
- One wire per colour per pipe (BlockGenericPipe:315-402). A wire connects only to same-colour neighbours that accept the connection (Pipe:519-534).
- Signal: source 255, decays 1 per pipe (Pipe:203-258). Trigger TriggerPipeSignal, action ActionSignalOutput.
- Render texture index: red off 5 / on 6; blue 7/8; green 9/10; yellow 11/12 (TileGenericPipe:160-182). Wire box geometry: not read (PipeWorldRenderer 200-326 not opened).

### Facades (`pipe_facade`)
- ItemFacade.onItemUseFirst:55-82: sneak removes the facade; otherwise adds it to the clicked face, costs 1 item unless creative.
- Allowed blocks (ItemFacade.initialize:84-111): opaque full cubes with no tile entity, excluding block ids 7, 18, 19, 95. Encoded as meta 0..14 by unique name.
- Render (PipeWorldRenderer:129-203): a facade on an unconnected face is one plate, full face, thickness 1/16. On a connected face it is four plates of 1/16 at the edges (0..0.25 and 0.75..1 on both axes), leaving the arm's 0.25..0.75 hole. A second pass after the plates binds TEXTURE_BLOCKS index 125 (PipeWorldRenderer:191-192); its geometry is not read.
- Facade drop: dropFacade gives the facade item back (TileGenericPipe:481-496).

### Pipe connections (table)
Rule: a pipe joins a neighbour only if the transports are the same class or the transport allows the other (TileGenericPipe:369-387), and both logics accept (Pipe:100-102). Non-pipe neighbours: items join inventories (routing decides); liquids join tanks and IMachine; power joins IMachine and IPowerReceptor. Cobblestone and stone refuse each other unless BuildRustTransport.alwaysConnectPipes (default false, DefaultProps:90).

| Pipe | Transport | Joins pipes of | Joins non-pipes | Refuses |
|---|---|---|---|---|
| pipe_items_wood | items | items | inventories | wood logic (wood items, wood liquid, wood power) |
| pipe_items_cobblestone | items | items | inventories | stone logic |
| pipe_items_stone | items | items | inventories | cobblestone logic |
| pipe_items_iron | items | items | inventories, tanks, machines | none |
| pipe_items_gold | items | items | inventories | none |
| pipe_items_diamond | items | items | inventories | none |
| pipe_items_obsidian | items | items | inventories, minecarts (sucked) | Stripes (not ported) |
| pipe_items_emerald | items | items | selective inventories | wood logic (assumed, emerald extends wood) |
| pipe_items_void | items | items | inventories | none |
| pipe_items_sandstone | items | pipes only | none | non-pipes |
| pipe_liquids_wood | liquids | liquids | tanks | wood logic |
| pipe_liquids_cobblestone | liquids | liquids | tanks, machines | stone logic |
| pipe_liquids_stone | liquids | liquids | tanks, machines | cobblestone logic |
| pipe_liquids_iron | liquids | liquids | tanks, machines | none |
| pipe_liquids_gold | liquids | liquids | tanks, machines | none |
| pipe_liquids_emerald | liquids | liquids | tanks (assumed) | wood logic (assumed) |
| pipe_liquids_void | liquids | liquids | tanks | none |
| pipe_liquids_sandstone | liquids | pipes only | none | non-pipes |
| pipe_power_wood | power | power | machines, IPowerReceptor | wood logic |
| pipe_power_stone | power | power | machines, IPowerReceptor | cobblestone logic (assumed) |
| pipe_power_gold | power | power | machines, IPowerReceptor | none |
| pipe_structure_cobblestone | structure | structure | none (not read) | stone logic |
| pipe_gate* | any carrying gate | same as the carrier pipe | as the carrier | none beyond carrier |
| pipe_wire_* | wire (overlay) | same-colour wire neighbours | none | other colours |
| pipe_facade | overlay | none (blocks the face) | n/a | n/a |

Items joining items: a same-transport item pipe always joins; a liquid or power pipe next to an item pipe does not (transport class differs and allowsConnect is false for items), so the table's "items" column means item pipes only.

## Open in this part
- Liquid emerald, stone power, stripes, structure cobblestone: logic and transport not read; table marks the assumptions.
- usePipeLoss default (BuildRustTransport:142-144) and BuildRustTransport.diamondTextures values: not read.
- Power transfer formula (PipeTransportPower update, lines 100-160): not read beyond the request step.
- Wire box and facade strips beyond 203: not read.
- Waterproof item behaviour: not read.
- Gate and facade item recipes (BuildRustTransport 177-237): not read except the assembly gate energies above.
