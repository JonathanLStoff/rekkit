# MRFS (Modular Rust Forcefield), outline

Stages: stage 1 is the newer rules (1.4.7 and Voltz, identical). Stage 2 is the Tekkit reactor set, ported only where marked. Every feature in `planning/mods/mrfs.features.json` carries its stage.

## 1. Overview and version target

Authors and licence: `mcmod.info` only, no licence file in any archive. Authors: Thunderdark, Lightone, mistaqur (NEI plugin) for the baseline; Calclavia, samrg472, TheMike, Thunderdark, Lightone, mistaqur for Voltz; immibis (updated from Thunderdark) for Tekkit. No licence stated, so the port is MIT with `LICENSE.txt` written fresh (copyright Rekkit Contributors), as `mods/mrfs` is.

## Versions

| Feature | 1.4.7 | Voltz 2.3.0.3 | Tekkit rev7 | Used |
|---|---|---|---|---|
| Machines, items, field rules, projector numbers | yes | same | partial | 1.4.7 and Voltz (same) |
| Monazite ore name | "Monazit" (typo) | "Monazite" | n/a | "Monazite" |
| Infinite power card | yes (same class, tier 21, creative only) | yes | no | yes, creative only (section 2.11) |
| Densified / depleted forcicium | no | names only | no | Voltz names; behaviour open (section 11) |
| Computer peripheral on capacitor and extractor | no | yes, 7 and 7 methods | no | Voltz list, extractor index 4 returns work mode (decision 8) |
| Version check (remote URL) | yes | config URL | no | dropped (no network) |
| Chunk loading | ticket | explicit loading callback | ticket | ticket (simpler) |
| Generator core, EU injector, passive upgrade, MFD scanner and reactor link | no | no | yes | not ported (decision 10) |
| Reactor cooler, monitor, monitor client, field, connector | no | no | yes | stage 2, ported (section 12) |
| MFD wrench, ID writer, debugger | no | no | yes | replaced by the multitool tools (decision 10) |
| Directional projector, tube and deflector projectors | no | no | yes | not a loss: modules in the projector |
| Camouflaged field, camouflage upgrade | camouflage option | camouflage option | yes | camouflage option |

Voltz and 1.4.7 share every projector number, cost, range and rule; the diff read four substantive files only.

## 2. Systems

### 2.1 Force energy (FE)
- One unit, FE. A machine with a power link card reads and moves FE through the link. A machine with no card, or a card that is not a power item, reads 0 and does nothing.
- Storages (capacitor, power card, power crystal, infinite power card, extractor buffer, multitool) share one interface: available, maximum, consume, insert, free space.
- A world link grid gives each FE machine a random device id; a capacitor counts linked devices in its range. Linked counts are display-only and recalculated every 10 ticks.
- Per-world registry: unknown tile types get id 0.

### 2.2 Projector and field
- Slots 0 to 12 (13 slots, verified in the container). Shape module (slot 1) sets the geometry; distance (slot 5), strength (slot 6) and four focus matrix slots (7 to 10) set size. Options in slots 2 to 4, a camouflage block in slot 11, the security link card in slot 12. Slot 0 is the power link card.
- Start (tick, verified): switch on, a counter of at least 40, a type module present, a power source present, link power above `Forcepowerneed(5)` (the build-cost estimate; exact formula unverified), field not active. The counter increments every tick and resets to 0 on start and on stop. Then the field is calculated and generated. Stop: switch off with the counter at least 40, or no type module, no source, burnout, or link power at or below `Forcepowerneed(1)` (the upkeep). Stop calls destroy-field. Every 20 ticks while active: a field refresh pass, then the mob and defence options.
- Field build: `FieldGenerate` places at most 5000 field blocks per pass. Pass 1 on start, then one pass every 20 ticks. Upkeep is charged on the planned set, not on blocks actually written (decision 3).
- Upkeep: 1 FE per field block per second (blockcost 1). Creation: 10 FE per block (blockcost 1 times 10). Zapper fields use the zapper modifier (2 times) on creation and upkeep, applied to the zapper type (decision 3).
- Start gate estimate when the field is not yet computed: wall (distance+focus counts) times max(1, strength); deflector; tube; cube and sphere use distance squared times 6; containment and advanced cube have no estimate (link above 0 is enough). Tube's estimate uses distance once plus its own term (decision 3). Port: the field is always computed before the start check, so the real planned block count is used and no estimate is needed.
- Field types: camouflage (0), default (1), zapper (2), area (3), containment (4). The slot check sets the type: shape item gives the type; a fitted Camouflage option sets camouflage; a fitted Zapper option overrides both to zapper. No shape gives type 0.

Shape geometry (`D` distance, `S` strength, `FU/FD/FL/FR` focus up/down/left/right, count 0 when the focus slot is empty, `r = D+4` for cube and sphere):
- Cube: outer shell of a box of half-size r. Dome keeps only y at or above 0.
- Sphere: shell of thickness S+1 at radius r, Euclidean distance rounded.
- Wall (plus shape, as in the original): S+1 layers, layer k at distance D+k along the facing. Each layer keeps only cells with one lateral coordinate zero (the plus arms) plus the centre. Focus counts bound each arm (FU up, FD down, FR right, FL left); a zero count drops that arm. Surface only.
- Diagonal wall (decision 11): same layers as the wall. Each layer is the filled diagonal band: cells with |a| = |b| and the cells one step either side of the diagonal, within the quadrant arms bounded by their focus counts. A zero focus count builds nothing for that quadrant. The unbounded arm in the original is bounded by the nearest non-zero focus count instead.
- Deflector: one filled plate at distance D+1 along the facing, focus-set rectangle.
- Tube: hollow tube centred on the projector, no offset. Layers run from S behind the projector to S ahead of it along the facing (2S+1 layers). Each layer is a square of half-width D+2 on the two lateral axes; only its border is surface, the bore and both open ends are interior. Dome keeps only the layers on the facing side (the projector's own layer to S ahead). Surface cells at world height below 0 become interior, not wall (the caller applies this; the shape has no world height).
- Containment: hollow box; layers start D+1 out from the projector along the facing and run S+2 layers outward. Lateral reach is exactly the focus count on each side (FL, FR, FD, FU), no extra. Both end layers and the lateral border are surface, the rest interior. No dome.
- Advanced cube: hollow box along the facing, S+3 layers from one block behind the projector (offset -1) to S+1 ahead. Lateral reach is exactly the focus count on each side. No distance input. Both end layers and the lateral border are surface, the rest interior. Dome drops the surface cells behind the projector (offset below 0); interior is kept.
- Positions with y at or above 255 are dropped.

Facing and focus directions: the projector's facing and the focus arrows map to world directions as in the original (facing 0 and 1 map Up to north, Down to south, Left to west, Right to east; facings 2 to 5 map Up to world up and Left and Right to the two horizontal axes of the facing). Stage 1 uses the same table.

### 2.3 Projector options
| Option | Accepted by | Effect |
|---|---|---|
| Zapper | wall, deflector, tube | zapper field (shocks mobs) |
| Subwater | tube, cube, sphere, containment, advanced cube | clears replaceable blocks inside |
| Dome | tube, cube, sphere, advanced cube | halves the shape |
| Cutter | wall, tube, cube, sphere, containment, advanced cube | breaks ordinary blocks under the field |
| MoobEx | cube, sphere, containment, advanced cube | mob defence pass every 20 ticks |
| Defence Station | cube, sphere, containment, advanced cube | area defence pass every 20 ticks |
| Field Jammer | tube, cube, sphere, containment, advanced cube | burns out an other-source projector's field |
| Camouflage | all shapes | field takes the look of the slot 11 block |
| Field Fusion | tube, cube, sphere, containment, advanced cube | lets same-source projectors share interior |

Zapper and camouflage cannot both be fitted. Defence Station, Fusion and Jammer are refused when the power source is an item card. Options are refused while the projector runs. An option or module in a slot the shape does not accept is ejected as an item at the projector. Camouflage in slot 11 is accepted only for a block id below 4095 (decision 12); a higher id is ejected.

Burnout (Jammer hit): the projector burns out and every installed item is ejected at the projector, the power link card and security link card included (decision 13). Repair with the wrench (10,000 FE) clears it.

### 2.4 Field block rules (ours)
- Replaces air, replaceable blocks and liquids only. Never replaces a solid block, bedrock, a block with a container or block entity, or a block inside another owner's protected area.
- With the Cutter, only ordinary blocks are broken; their drops go into a neighbouring inventory when the shape is a blockdropper shape (wall, deflector, diagonal wall) and that inventory has a slot, else are dropped at the projector. No drop is lost.
- Plain fields: no block entity. Only camouflaged fields have one (holds the camouflage block id and meta).
- A field is removed fully when its projector stops (verified: destroy-field on stop) or is unpowered (verified: unpowered is a stop). Breaking the projector: unverified; the machine block's break handler only drops the module slots and removes the block. Chunk unload: unverified. The field block's own tick only refreshes its texture; it has no orphan check, so a field with no living projector does not vanish by itself. Field is not saved; it returns on load when the projector is active. Field blocks left in the world with no owner are not cleaned up by the port until broken (decision 14).
- Blast-proof: explosion resistance 999; cannot be broken by hand while its projector runs (put back at once).
- Ownership: each spot keeps one owner. A projector that claims an owned spot keeps its own entry in the shared stack and does not take the block; when the owner stops, the next entry takes it (decision 15).
- Fusion spots are queued like any other spot and cleared on stop (decision 3).

### 2.5 Field entry and contact
- Zapper field: 10 damage per touch to a living mob; players are never shocked by it. One shock per touch (decision 3).
- Other fields, players: access type 0 = admin only; 1 = everyone; 2 = a player with Ignore Field Bypass on the capacitor's station; 3 = a player with it on the projector's station. Blocked player: 20 damage, chat warning, cannot pass. Passing player: 1 damage, chat warning.
- Right-click on a field: 10 damage and a warning when the player lacks the right.
- Field blocks refill an empty spot next to them while the projector is active.

### 2.6 Security
- Eight rights: Ignore Field Bypass (FFB), Edit MFFS Block (EB), Config Security Rights (CSR), Stay in Area (SR), Open Secure Storage (OSS), Change Protected Block (RPB), Allow have all Items (AAI), Use Control System (UCS).
- Access check: a machine linked to a station asks that station; an unlinked storage, control system or defence station denies only on the client; converter, capacitor, extractor allowed when unlinked.
- Station: inactive grants; admin name list (case-insensitive, `;` separated) grants; owner grants; else an ID card with the right in the station's card slots, or a valid access card in the player's inventory whose link is this station, grants.
- Denial message: "[Field Security] Fail: access denied", silent for the suppressed case.
- Access card: validity in minutes, loses one every 1200 ticks; expired cards in a player's inventory become blank with a warning.
- Security link card: stores station id and target; checks the edit-MFFS right on use; wrong dimension clears the link; unloaded target resets the card. Targets: control system slot 0, capacitor slot 4, defence station slot 1, secure storage slot 0, projector slot 12.

### 2.7 Multitool, tools and card rules
- Multitool base: holds 1,000,000 FE, charges at 50,000 FE per tick; tooltip "available / maximum"; Shift plus right-click cycles the mode and keeps charge.
- Wrench: 1000 FE to rotate, 1000 FE to pick up (the clicked side equals the block's facing; any other side rotates it), 10,000 FE to repair a burnt projector. Active projector, security station and defence station refuse rotate and pick up; capacitors do not.
- Switch: 1000 FE on switchable blocks when the player has EB; refused otherwise.
- Field Transporter: 10,000 FE per use, charged once. Counts field blocks along the look direction (max 5), moves the player to the far side onto solid ground with air above; refuses a target at y 0 or below.
- Personal ID Writer: 1000 FE per write, charged once; writes a personal ID from a blank card (self or a player) or a data link card from a machine (needs UCS).
- Debugger: chat output only, no stdout.
- Manual: opens the manual screen, no energy.

### 2.8 Blocks and screens
- Capacitor GUI: "Force Energy Capacitor", linked projector, transmit range, power uplink, "FE: <stored>", storage bar, mode buttons. Slots: 0 capacity upgrade (154,47), 1 range upgrade (154,67), 2 power link (87,76), 4 security link (154,88); player inventory at y 125, hotbar at y 183. Window 176 x 207.
- Capacitor front display: header "MFFS Capacitor", then rows "capacity: <percent> %", "range: <range>", "linked device: <id>". Shown on every capacitor, no state condition. Fit all lines to the face (the original fits one line; decision 16).
- Extractor GUI: work progress bar (49,89, 79 wide, 6 high, grows right), fuel-cycle icon bar (73,50, 32 wide, grows right), buffer bar (137,60, 24 high, grows up). Slots: 0 fuel (82,26), 1 link card (145,40), 2 capacity upgrade (20,66), 3 booster (39,66), 4 cell (112,26). Window 176 x 186; player inventory y 104, hotbar y 162.
- Extractor block display: one face shows "WE:", "WC left:" and "FE Cap:" rows.
- Converter GUI: window 256 x 216; one slot (44,28); capacity bar (14,65, 76 wide, 23 high); IC and UE groups of +/- buttons only when the mod is present; "IC2 not found" and "UE not found" grey labels otherwise. Player inventory x 50, y 133.
- Projector GUI: window 176 x 186. Energy bar (8,91, 79 wide, grows right). Slots 0 (11,61), 1 (11,38), 2 to 4 options (120,82), (138,82), (156,82), 5 distance (119,64), 6 strength (155,64), 7 to 10 focus (137,28), (137,62), (154,45), (120,45), 11 camouflage (137,45), 12 security link target (92,38). Player inventory y 104, hotbar y 162.
- Security station GUI (Advanced Security Station): window 256 x 216; slot 0 personal ID (177,33), slot 1 operation card (15,30), slot 39 copy source (88,102), slot 38 blank input (146,102); rights grid of slots 2 to 33, 4 columns by 8 rows at (176+18c, 62+18r). Player inventory y 134, hotbar y 192. Verified against the container.
- Area defence GUI: window 256 x 216; slots 0 (13,27), 1 (97,27), 2 (14,51), 3 (14,88); grid 5 to 12 at (176+col*18, 26+row*18); storage 15 to 34 at (176+col*18, 98+row*18). Action modes 0 to 5 and scan modes (section 2.12).
- Control system GUI: window 256 x 216; slot 0 (236,4), slot 1 (203,30), grid 4 by 7 from slot 4 at (176,80); status texts for linked, power percent, OK or out of range. Player inventory y 134.
- Secure storage GUI: window 185 x 238; slot 0 card (12,24), grid 9 by 6 at (12,43), 54 slots; player inventory x 12, y 155.
- Name box: click to edit; Enter confirms; Backspace removes.
- Field block: transparent; opacity 1 only for camouflage textures; no drops.
- Manual GUI: window 256 x 216, six pages (Table of Content, Changelog, Version Check, Monazit/Forcicium/-Cell, Card Overview 1 and 2). Buttons 22 x 16: next at (218,188), previous at (18,188); next wraps to page 0, previous wraps to the last page. Page bodies are a gap (section 11).

### 2.9 Ore and world
- Monazite ore: hardness 3.0, resistance 5.0. Drops forcicium 1 (decision 4).
- Worldgen: per chunk, 5 vein attempts (4 config plus 1) of 5 blocks each; x and z uniform in chunk; y uniform 0 to 79.

### 2.10 Energy converters (extractor, converter)
- Extractor: buffer max 1,000,000 FE plus 100,000 per capacity upgrade. Each completed pass adds 12,000 FE (config). Work cycle 20 ticks minus booster level. Mode 0 burns fuel (250 cycles per forcicium, 230 per cell use). Mode 1 (cell in slot 4) fills the cell with forcicium (max 1000 per cell) with a 200,000 work buffer.
- Extractor input: MJ requests (max minus work) divided by 2.5 (fixed units, decision 3); UE when the mod is present.
- Converter: EU packets sizes 1, 32, 128, 512, 2048; 1 to 9 packets per tick; cost 3 FE per EU (12,000 / 4000 rounded down, multiplied first). UE voltage 60, 120, 240 V; 1 to 50 A; 3 FE per 50 W. Outputs only while active.

### 2.11 Items and energy stores
- Forcicium: stack 64, extractor fuel.
- Forcicium cell: 1000 charges, stored per stack; right-click toggles fill (per stack, decision 3).
- Force power crystal: max 5,000,000 FE, tiers by damage; empty crystal is damage 100. Refuses overfill and over-drain.
- Power card: max 10,000,000 FE, transfer 1,000,000 per pass.
- Infinite power card (decision 1): stack 1, damage tier 21. Always reports 10,000,000 FE available and maximum, consume always succeeds without draining, insert is refused. Creative only: no recipe in either version, listed in the creative tab and the NEI list only.
- Blank card: copies never lose the blank card (fixed).
- Personal ID card: owner name and rights on the card.
- Access card: validity; Power link card: links to one storage by right-click.
- Security link card: links to a station and target. Data link card: machine name, device id and position.
- Upgrades: capacity (+2,000,000 FE, max 9), range (8 times level plus 1 blocks; max 80 at 9), booster (stack 19).

### 2.12 Machines and devices
- Capacitor: stores FE and pushes it to a linked power item (modes 0 to 2), charges or drains a force item in slot 2 (modes 3 and 4).
- Extractor: turns forcicium or MJ into FE; cell mode fills forcicium cells.
- Converter: outputs EU from FE when active (the original has no MJ output; its UE output is not ported, see classic-bug-policy.md).
- Projector: builds the field.
- Advanced security station: owner, rights, access cards, card copy.
- Secure storage: 9 by 6 chest behind security.
- Area defence station: warns, expels, confiscates contraband and kills targets in its range, per action mode. Action modes: 0 inform (warn in action range, no damage), 1 expel (20 damage), 2 search (confiscate listed goods), 3 kill any living entity, 4 kill hostile mobs only, 5 kill friendly mobs only. Scan modes cycle the contraband list (allowed or banned). Kills cost 10,000 FE; a confiscated stack costs 1,000 FE. Settings change only while inactive.
- Control system: reads and shows a linked remote machine; opens with UCS.
- Field block: the field itself.

### 2.13 Peripheral (computer) methods
Voltz only. Capacitor: seven methods; extractor: seven methods, index 4 returns the work mode, not work done (decision 8). Routed through `crates/rekkit_hooks/src/peripheral.rs`.

## 3. Hazards
- Mobs touching a zapper field take 10 damage per touch.
- A player entering an unauthorized field takes 20 damage.
- Area defence kills and expulsions (mode 1 is 20 damage).
- A projector can burn out and needs a 10,000 FE repair.
- Field blocks cannot be removed by explosions.

## 4. Complete registry

Blocks (id, name, original):

| Id | Name | Original | Stage |
|---|---|---|---|
| capacitor | Force Energy Capacitor | MFFSCapacitor | 1 |
| extractor | Extractor | MFFSExtractor | 1 |
| converter | Force Energy Converter | MFFSForceEnergyConverter | 1 |
| projector | Projector | Projektor | 1 |
| security_station | Advanced Security Station | AdvSecurityStation | 1 |
| security_storage | Secure Storage | SecStorage | 1 |
| defence_station | Area Defence Station | AreaDefenseStation | 1 |
| control_system | Control System | ControlSystem | 1 |
| force_field | Force Field | BlockForceField | 1 |
| monazite_ore | Monazite Ore | BlockMonazitOre | 1 |
| reactor_cooler | Reactor Cooler | TileEntityReaktorCooler | 2 |
| reactor_monitor | Reactor Monitor | TileEntityReaktorMonitor | 2 |
| reactor_monitor_client | Reactor Monitor Client | TileEntityReaktorMonitorClient | 2 |
| reactor_field | Reactor Field | TileEntityReaktorField | 2 |
| reactor_connector | Reactor Connector | TileEntityReaktorConnector | 2 |

Items (id, name, original, stage):

| Id | Name | Original | Stage |
|---|---|---|---|
| forcicium | Forcicium | ItemForcicium | 1 |
| forcicium_cell | Forcicium Cell | ItemForcicumCell | 1 |
| force_power_crystal | Force Power Crystal | ItemForcePowerCrystal | 1 |
| densified_forcicium | Densified Forcicium | Voltz only | 1, behaviour open |
| depleted_forcicium | Depleted Forcicium | Voltz only | 1, behaviour open |
| blank_card | Blank Card | ItemCardEmpty | 1 |
| power_link_card | Power Link Card | ItemCardPowerLink | 1 |
| power_card | Power Card | ItemCardPower | 1 |
| infinite_power_card | Infinite Power Card | ItemCardPower tier 21 | 1, creative only |
| personal_id_card | Personal ID Card | ItemCardPersonalID | 1 |
| access_card | Access Card | ItemAccessCard | 1 |
| security_link_card | Security Link Card | ItemCardSecurityLink | 1 |
| data_link_card | Data Link Card | ItemCardDataLink | 1 |
| module_wall | Wall Module | ItemProjectorModulewall | 1 |
| module_diagonal_wall | Diagonal Wall Module | ItemProjectorModulediagonallyWall | 1 |
| module_deflector | Deflector Module | ItemProjectorModuledeflector | 1 |
| module_tube | Tube Module | ItemProjectorModuletube | 1 |
| module_cube | Cube Module | ItemProjectorModulecube | 1 |
| module_sphere | Sphere Module | ItemProjectorModulesphere | 1 |
| module_containment | Containment Module | ItemProjectorModulecontainment | 1 |
| module_advanced_cube | Advanced Cube Module | ItemProjectorModuleadvcube | 1 |
| distance_modulator | Distance Modulator | ItemProjectorModulatorDistance | 1 |
| strength_modulator | Strength Modulator | ItemProjectorModulatorStrength | 1 |
| focus_matrix | Focus Matrix | ItemFocusMatrix | 1 |
| option_zapper | Zapper Option | TouchDamage option item | 1 |
| option_subwater | Subwater Option | Sponge option item | 1 |
| option_dome | Dome Option | FieldManipulator option item | 1 |
| option_cutter | Cutter Option | BlockBreaker option item | 1 |
| option_moob_ex | MoobEx Option | MobDefence option item | 1 |
| option_defence_station | Defence Station Option | DefenceStation option item | 1 |
| option_field_jammer | Field Jammer Option | ForceFieldJammer option item | 1 |
| option_camouflage | Camouflage Option | Camouflage option item | 1 |
| option_field_fusion | Field Fusion Option | FieldFusion option item | 1 |
| capacitor_capacity_upgrade | Capacitor Capacity Upgrade | ItemCapacitorUpgradeCapacity | 1 |
| capacitor_range_upgrade | Capacitor Range Upgrade | ItemCapacitorUpgradeRange | 1 |
| extractor_booster_upgrade | Extractor Booster Upgrade | ItemExtractorUpgradeBooster | 1 |
| multitool | Multitool Base | ItemMultitool | 1 |
| wrench | Wrench | ItemWrench | 1 |
| switch | Switch | ItemSwitch | 1 |
| field_transporter | Field Transporter | ItemFieldtransporter | 1 |
| debugger | Debugger | ItemDebugger | 1 |
| personal_id_writer | Personal ID Writer | ItemPersonalIDWriter | 1 |
| manual | Manual | ItemManuelBook | 1 |

Field types (not items): camouflage, default, zapper, area, containment. Security rights: ffb, eb, csr, sr, oss, rpb, aai, ucs.

Not ported (stage 2 dead or replaced, decision 10): generator core, generator EU injector, plain generator injector (not placeable), passive upgrade base, MFD scanner, MFD reactor link, MFD wrench, MFD ID writer, MFD debugger, directional extender, directional projector, deflector and tube projectors as blocks.

## 5. Recipes

Three variants (`RecipesFactory`): vanilla always; IC2 only when IC2 is present; Thermal Expansion for the pulverizer. The Universal Electricity set is dropped (decision 6). Where IC2 is absent, the vanilla set is used.

Source: verified against the Direwolf20 decompile (`RecipesFactory.addRecipe`, `MFFSRecipes.init`, `MFFSMaschines`, `ProjectorTyp`, `ProjectorOptions`). Grids below are written in plain words (3x3, rows top to bottom, "empty" = no item). Vanilla letters that the Java leaves unnamed are kept as the port's vanilla items.

Vanilla (always):
- Force power crystal: a ring of 8 forcicium around a diamond in the centre gives 1.
- Strength modulator: nine focus matrices give 1.
- Distance modulator: top row and bottom row of focus matrices, middle row empty, gives 1.
- Blank card reset: shapeless, one of each of the five cards (the item the code calls fc, which is unverified as the power card; personal ID, security link, access, data link) gives 1 blank card. The power link card is not in this list (verified in the recipe init; was wrongly listed before).
- Personal ID, security link and data link cards are not crafted: they come from a blank card by writing (verified: the reset is the only recipe for them).
- Items with no addRecipe call in the recipe init or the recipe helper (power link card, power card, switch, field transporter, manual, debugger): unverified, not confirmed creative-only (the item constructors were not read). The content folder has no recipe file for them.
- Monazite ore: smelting 4 forcicium; pulverizer (TE) 8 forcicium; macerator (IC2) 8 forcicium; matter amplifier (IC2): 1 forcicium = 5000 matter. Uu-matter option (IC2): 8 forcicium from matter.
- Smelting: monazite ore gives 4 forcicium.

IC2 (only with IC2):
- Forcicium from matter (config default on): matter at top-middle, top-right, middle-left and bottom-middle (top-left, middle, middle-right and bottom-left/right empty), gives 8 forcicium.
- Forcicium cell: refined iron around an force power crystal (centre), advanced circuit at bottom middle, gives 1.
- Extractor booster: carbon plates at top middle, bottom middle, middle-left and middle-right, overclocker upgrade in the centre, gives 4.
- Capacitor capacity upgrade: carbon plates in the four edge-middle slots, force power crystal in the centre, gives 1.
- Capacitor range upgrade: three copper cables top row, insulated cable middle, carbon plate on the sides and bottom, advanced circuit bottom middle, gives 1.
- Focus matrix: refined iron at the four corners, glass at the edge middles, diamond in the centre, gives 64.
- Blank card: paper ring with an electronic circuit in the centre, gives 1.
- Wrench: redstone top-left, wrench top-middle, lever top-right, carbon plates at middle-left, middle-right and bottom corners, force power crystal in the centre, advanced circuit bottom middle, gives 1.
- Projector module (all eight, IC2 and vanilla): the cube module in the centre of the advanced cube, focus matrices around; the others use obsidian and focus matrices in the shapes of their names (wall: two rows of focus matrix over obsidian; deflector, tube, sphere, containment, diagonal wall as in the port files). Advanced cube: focus matrix ring around a cube module.
- Projector option upgrades (IC2 variant, nine): advanced alloy frame with a centre item (zapper: tesla coil; subwater: sponge; dome: electronic circuit; cutter: iron pickaxe; camouflage: matter; field fusion: advanced circuit); field jammer: frequency transmitter frame around a focus matrix; NPC defence: bone, gunpowder, spider eye, blaze powder with a tesla coil in the centre; defence station: personal ID cards at the corners, electronic circuit and tesla coil in the middle row.
- Machines (IC2 variant, eight): projector, extractor, capacitor, converter, defence station, security station, security storage, control system: as in the port files (advanced machine block, frequency transmitter, advanced alloy, refined iron, carbon plate, electronic circuit, force power crystal, extractor, transformers, matter as named there).

Thermal Expansion: pulverizer, monazite ore gives 8 forcicium at 100 energy (processing, not a crafting grid; no JSON file, gap for the machine-recipe format).
IC2 macerator (monazite ore gives 8 forcicium) and matter amplifier (forcicium gives 5000 matter) are processing recipes with the same gap.

Stage 2 machines: the reactor_* grids in the port have no gameplay logic in the Direwolf20 recipe set; they are unverified and the lead must confirm they are not Tekkit-tree items (section 12).

## 6. Hooks needed

| Horizon API | Entrypoint | Feature |
|---|---|---|
| set_block, set_block_with | block tick | placing and removing field blocks |
| is_loaded | block tick | a write only into loaded chunks |
| block_state_replaceable, block_state_destroy_speed, has_block_entity, chunk | block tick | field replacement rules and protection check |
| level_destroy_block (drop) | block tick | cutter drops to a neighbour inventory |
| entity_inside | block part (both) | field contact damage and passage |
| entity_set_collision_exclusions (server), set_collision_exclusions (client) | player | per-player passage through a field (see gap) |
| entity_hurt | entity | damage from fields and defence |
| level_entities_in | level | mobs and players in a box |
| explosion_resistance, break_block, can_entity_destroy, on_destroyed_by_player | block part | field cannot be broken or blasted; player break rule |
| use_item_on, use_without_item | block part | GUI opening, wrench, switch, cards |
| block entity NBT, block_entity_set_shapes | block entity | camouflage state |
| client_set_block | client | camouflage picture on the field |
| attachment (AttachmentType) | holder | projector and capacitor world state |
| set_mod_forced, register_ticket_controller | chunk | keep a machine's chunk loaded |
| eu, power (MJ), peripheral | machine | EU, MJ, and computer methods |
| probe (`rekkit_hooks::probe`) | machine | stage 2: reads the reactor's heat and active state |
| world_data_files | level | per-world link grid |

Peripheral: `crates/rekkit_hooks/src/peripheral.rs`. Computer methods go through it with the correct work mode.

## 7. Uses from rekkit_core
- FE storage and link interface (energy), stacks, tanks where used, grids for the link registry, side config for facing (six facings), multiblock shape for the projector and field layout, frequency keys for the link registry.
- Missing from core: per-entity block collision (see Gaps).

## 8. Bugs fixed (from the scouts' reports; each is a port rule)
- Zapper cost factor goes to the zapper field type (the original applied it to the default type).
- Energy is taken once per real placed block.
- No blank card is lost on copying.
- The converter gives no free power (multiply first, then divide).
- No shared state between two cells (the forcicium cell's active flag is per stack and saved).
- The extractor asks for the right MJ amount: (max minus work) divided by 2.5.
- Monazite ore drops forcicium (the original returns the ore block's own id; see decision 4).
- Tube power estimate uses distance once plus its own term (the original uses it twice).
- Fusion spots are queued and cleared on stop (the original skipped queueing them).
- Field ownership: a claim keeps the other projector's entry, and the next entry takes the block when the owner stops.
- The field transporter counts from 1 and never reads index -1.
- Debugger prints to chat, not stdout.
- Monitor button handler prints nothing to stdout (the original prints a debug line per press).
- Stage 2 containers get the full player inventory (decision 17).

## 9. Decisions

1. Infinite power card: the 1.4.7 build has the same card (tier 21, "Admin Card to Power Machines" and "infinite charge" tooltip); the Voltz report's claim that 1.4.7 has none is wrong. It is in the creative tab and the NEI list and has no recipe in either build, so it is creative only in the port too. Behaviour in section 2.11.
2. The two newer versions are the same in rules: use them, with "Monazite" spelled right. Tekkit-only machines are a separate section, stage 2.
3. Bug fixes listed in section 8 apply in full, with these details: a field never replaces or breaks an unbreakable block, a block with a container or block entity, or a block inside another owner's protected area. With the Cutter option, it breaks only ordinary blocks, and their drops are never lost. Field building is spread over ticks with the original's cap (5000 per pass, pass on start and every 20 ticks). A field is taken down fully when its projector is broken, unpowered, or unloaded, and comes back on load.
4. Monazite ore: the 1.4.7 class returns the ore block's own id as its drop (verified in the drop method, one item). The recipes (smelting 4, macerating 8) and the Thermal Expansion recipe all make forcicium the intended product. Port drops forcicium 1; the contract records this as the port's rule, not the original's.
5. The transporter spends energy exactly once per move and never moves a player into a solid block.
6. EU goes through `rekkit_hooks::eu`, MJ through `rekkit_hooks::power`, computer methods through `rekkit_hooks::peripheral` with the correct work mode. No version check over the network. No Universal Electricity recipe set. The IC2 set is used when IC2 is present, and the vanilla set otherwise.
7. A force field's block entity count matters: plain fields have none; only camouflaged fields may.
8. Voltz's computer peripheral is ported through `rekkit_hooks::peripheral`; the extractor's index 4 returns the work mode, not the work-done value.
9. The projector uses the modules, not separate directional, tube or deflector projectors.
10. Tekkit items with a newer counterpart, or dead: the generator core and the EU injector are the ancestors of the capacitor and the extractor, and are not ported (their table is in section 12). Dead items are not ported: the MFD scanner, the MFD reactor link (its GUI open call is commented out), and the plain generator injector (no placement case). The MFD wrench, ID writer and debugger are replaced by the multitool wrench, Personal ID Writer and Debugger; the newer ones are used.
11. Diagonal wall: the filled-diagonal shape (section 2.2). The original's unbounded arm is bounded by the nearest non-zero focus count, so no arm grows without a focus count.
12. Camouflage id: the slot accepts ids below 4095 (the original's code bound; the spec said 4096). Recorded here; the contract uses 4095.
13. Burnout ejects every installed item at the projector, as the original does, including the power link card and security link card. Flagged for the human; the port keeps the original rule.
14. Field blocks left with no owner (after a crash) are removed when a projector next loads with that spot in its queue, otherwise they stay until broken. The original keeps them; the port keeps the field blocks (the cleanup is a follow-up, not a rule).
15. Ownership: the first projector to claim a spot owns it while it runs; the other projector's entry stays queued and takes the block when the owner stops. The port's world map keeps one stack per spot.
16. Capacitor front display fits all rows on the face (the original fits one row's height).
17. Stage 2 containers get the full 27-slot player inventory plus the hotbar (the Tekkit containers omit the 27 slots; the port adds them). Their window is 176 x 223.
18. Hand-breaking an active machine is allowed (the original has no active check in its break path); its installed contents drop at the machine. The wrench still refuses to pick up an active machine.

## 10. Gaps and follow-ups (for horizon)
- `horizon: per-entity block collision`: a player-only passage through a field needs `entity_set_collision_exclusions` (server) and a client mirror; no client sync exists. Until then, a player who may pass gets exclusions for the field's boxes.
- `horizon: neighbour face cull for translucent blocks`: field faces between equal blocks are not culled by any hook.
- `horizon: mob hostility by tag`: hostility is a hand-kept kind list.

## 11. Open
- Densified and depleted forcicium: names only in Voltz; behaviour not read. Not ported until read (follow-up).
- Manual page bodies: not read (a gap; the port writes its own text).
- Projector module recipe grid and option recipe grids: read in gameplay (`ProjectorTyp.generateRecipesFor`, `ProjectorOptions`) and matched to the port files; the Java has no vanilla option set, so the port's `_without_ic2` option and machine grids are a port fallback, not a Java recipe.
- Hardness and drops of the stage 1 blocks other than monazite ore: not read.
- The converter and control system button server cycles: not read (the port cycles by one and wraps).
- Field block stage 1 texture: tile 180 (camouflage default) is empty in the sheet; the port draws a plain tile when no camouflage is set.

## 12. Stage 2: reactor set (Tekkit rev7 only)

Ported: reactor cooler, reactor monitor, reactor monitor client, reactor field, reactor connector. Every one of them works only with IC2 (`industrialcraft_2`) present; without IC2 they cannot be placed. They read the reactor through `rekkit_hooks::probe` (heat, active state, position). Not ported: generator core, EU injector, plain generator injector, passive upgrade base, MFD tools (section 9, decision 10).

Reactor cooler (machine block, 9-slot coolant row, mode buttons):
- Container: 9 coolant slots at (8+18i, 113), i = 0 to 8. Player inventory 27 slots at y 143 and hotbar at y 201; window 176 x 223 (decision 17).
- Modes: 0 off, 1 cool, 2 heat, 3 balance. Buttons 3 to 6 set the mode; buttons 1 and 2 raise and lower the target heat by 100, clamped to 0 and the reactor max heat.
- Coolant: a water cell removes 50 heat and is consumed; an ice item removes 100 heat and is consumed. A lava cell adds 100 heat and is consumed. The cooler takes at most one coolant item per second (20 ticks), not one per tick as the original does (decision in this section).
- Thresholds: cool when heat is above target + 50; heat when heat is below target - 50; balance cools above target + 100 and heats below target - 100.
- No coolant: nothing happens. No energy in or out.
- Facing: as a machine (the wrench rotates it).

Reactor monitor (machine block, 1 card slot, 9 hotbar slots):
- Reads the linked reactor each tick: channel 0 is on while the reactor is active; channels 1 to 5 are on while heat is above threshold 0 to 4.
- Thresholds: five targets, changed by buttons 0 to 9 in steps of 100 (raise and lower pairs), clamped to 0 and the reactor max heat.
- Default name "Monitor@<n>" and a monitor id in the link grid.
- Redstone outputs follow the channels (on or off, no hysteresis band, as the original).

Reactor monitor client (upgrade block, meta 0): reads another monitor by id through the link GUI, shows its name and six channel states. Its link GUI opens from the block, not from an item.

Reactor field (projector-type block):
- Scans for a reactor core within 2 blocks of the field block (the core is the IC2 nuclear reactor block) and builds a hollow cube of field around the core: centre on the core, radius 1 if the field block is within 1 of the core on every axis, else radius 2. Only the shell is laid; the core, the chambers and the field block itself are never replaced (they are not replaceable blocks). Uses the projector's FE and upkeep rules (section 2.2) with that cube as the shape.
- Water cooling: when the field has a water tank next to it (water cool flag), the field cools the reactor by 50 heat per second, from the tank's water.
- Slots and GUI: the projector's layout (section 2.8).

Reactor connector (conductor block):
- Passes IC2 energy in and out on every side; no insulation, no capacity limit (as the original).
- Every 10 ticks it checks redstone power on its block and marks neighbours when the state changes.
- No slots, no GUI, no facing.

## 13. Tekkit items with a newer counterpart (for the record)

| Tekkit item or block | Tekkit behaviour | Port |
|---|---|---|
| Generator core | force buffer, upgrades, injector | not ported; capacitor |
| Generator EU injector | EU to force, 1 EU = 10 units | not ported; extractor and converter |
| Reactor cooler, monitor, connector, field, monitor client | IC2 reactor heat control | stage 2, ported |
| MFD wrench | rotate and break machines | multitool wrench |
| MFD ID writer | personal ID from blank card | Personal ID Writer |
| MFD debugger | status readout in chat | Debugger |
| MFD scanner, MFD reactor link | dead in Tekkit | not ported |
| Passive upgrades (subwater, dome, block cutter, zapper) | upgrade blocks | projector options |
| Camouflage upgrade | camouflage | camouflage option |
| Directional extender and projector, deflector, tube projector | separate blocks | projector modules |

Tekkit item ids: MFD link 11110, MFD debugger 11111, MFD ID writer 11112, MFD wrench 11114 (11113 unused), blank card 11115, frequency card 11116, ID card 11117, link card 11118. Stage 2 config (Tekkit): max force 10,000,000; storage upgrade +2,000,000; range 8 doubled per range upgrade; coolant 50 / 100 heat; lava 100 heat.

## 14. Merge status
- p1 (energy, projector, security): merged in sections 2 and 9.
- p2 gaps (verified re-checks, diagonal wall, slot check, ownership, render-free rules, recipes): merged; its corrections win over p1 (zapper meta, tube estimate, containment estimate).
- p2 looks and p3 looks (window sizes, gauges, buttons, manual screen): merged in section 2.8.
- p4 Tekkit (reactor set, passive upgrade, MFD tools, placement map, config): merged in sections 12 and 13.
- mrfs-p5-recipes.md: TO MERGE: mrfs-p5-recipes.md (not present at merge time).
