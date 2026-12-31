# Atomic Science 0.4.1.162a, part B (fusion, plasma, electromagnets, accelerator, antimatter, dark/strange matter, assembler, warheads, main class)

Source: `assets/decompiled/AtomicScience_v0.4.1.162a/atomicscience` (main class `ZhuYao.java`, `TabAS.java`, `yuyan/en_US.properties`). Part A (fission, uranium, centrifuge, boiler, turbine, radiation, suit) is written by another worker. Items and blocks that belong to part A are listed in the name table only.

## 1. Main class (ZhuYao)

- Mod id `AtomicScience`, name `Atomic Science`, version `0.4.1`, network channel `AtomicScience`. Entity id prefix 49, block id prefix 3768, item id prefix 13768 (prefix constants only; actual IDs are below).
- Config file: `UniversalElectricity/AtomicScience.cfg` under the Forge config dir.
- Config keys and defaults:
  - `general`: `Disable Radiation` = false (disables the radiation poison).
  - `general`: `Disable IC2 Uranium Generation` = true (only when IC2 is loaded; forces IC2 uranium ore off).
  - `general`: `Auto Disable Uranium If Exist` = false (skips this mod's uranium ore if another mod already registers `oreUranium`).
  - `general`: `Disable IC2 Uranium Compression (Recommended)` = true (only when IC2 loaded; removes IC2 compressor recipes whose input is a uranium ore or dropped uranium).
  - Uranium ore world generation is enabled through its own config entry (exact key unverified; `OreGenReplaceStone.enable(config)`).
- Block config keys (`getBlock(key, default)`):

| Key | Default | Block (registry name) | Part |
|---|---|---|---|
| `Radioactive Block` | 3768 | BlockRadioactive (`blockRadioactive`) | B |
| `BlockID1` | 3768 | Uranium ore (`bHeOre`) | A |
| `BlockID2` | 3769 | Centrifuge (`bLiXiFenLi`) | A |
| `BlockID3` | 3770 | Fission reactor (`bHeXin`) | A |
| `BlockID4` | 3771 | Turbine (`bWoLun`) | A |
| `BlockID5` | 3772 | Reactor expansion (`bKuoZhan`) | A |
| `BlockID7` | 3774 | Control rod (`bKongZhiGan`) | A |
| `BlockID8` | 3775 | Thermometer (`bWenDuQi`) | A |
| `BlockID9` | 3776 | Fusion reactor (`bHeCheng`) | B |
| `BlockID10` | 3777 | Plasma (`bDengLiZiTi`) | B |
| `BlockID11` | 3778 | Electromagnet (`bDianCiKe`) | B |
| `BlockID12` | 3779 | Chemical extractor (`bDaoChouQi`) | A |
| `BlockID13` | 3780 | Nuclear boiler (`bSheng`) | A |
| `BlockID14` | 3781 | Electromagnet glass (`bDianCiBuoLi`) | B |
| `BlockID15` | 3782 | Steam funnel (`bLouDou`) | A |
| `BlockID16` | 3783 | Particle accelerator (`bJiaSuQi`) | B |
| `BlockID17` | 3784 | Instant builder (`bTuRan`) | B |
| `BlockID18` | 3785 | Fulmination generator (`bZhaZhuanQi`) | B |
| `BlockID19` | 3786 | Atomic assembler (`bGouCheng`) | B |

- Block key `BlockID6` does not exist (gap). `Radioactive Block` and `BlockID1` both default to 3768: a default collision, the loader will fail or swap one unless the user edits the file. Port must use distinct defaults.

- Item config keys (`getItem`), used by the item classes through `ItAS`:

| Key | Default | Item | Part |
|---|---|---|---|
| `HazmatTop` | 13767 | hazmat mask (armor) | A (suit) |
| `HazmatBody` | 13766 | hazmat body (armor) | A (suit) |
| `HazmatBottom` | 13765 | hazmat leggings (armor) | A (suit) |
| `HazmatBoots` | 13764 | hazmat boots (armor) | A (suit) |
| (hard-coded) | 13768 | thermometer item (`itWenDuBiao`, not config) | A |
| `emptyCell` | 13769 | empty cell (`itCell`) | B |
| `fissileFuel` | 13771 | fissile fuel rod (`itCellFenLie`) | A |
| `deuteriumCell` | 13772 | deuterium cell (`itCellDao`) | B |
| `strangeMatter` | 13773 | strange matter cell (`itCellGuaiWuSu`) | B |
| `antimatter` | 13774 | antimatter cell (`itCellFanWuSu`) | B |
| `waterCell` | 13768 | water cell (`itCellShui`) | B |
| `yellowCake` | 13776 | yellowcake (`itHuangSu`) | A |
| `uranium` | 13777 | uranium-235/238 item (`itYou`) | A |
| `uraniumHexafluoride` | 13778 | uranium hexafluoride (fluid item, `heQi`) | A |
| `steam` | 13779 | steam (fluid item, `zhengQi`) | A |

- Collision: `waterCell` defaults to 13768, the same as the hard-coded thermometer ID. Port must use unique defaults.
- Creative tab: `TabAS`, label `atomicscience`, display name "Atomic Science"; icon = the fusion reactor block stack. The tab is set on every block and item of this mod through `setCreativeTab`; the three fluid-style items (`heQi`, `zhengQi`, `itCellShui` is tabbed, the two fluid items `ItShui` are not, they add nothing to the creative list).
- Liquid registration: the uranium hexafluoride fluid is registered as "UraniumHexafluoride" and steam as "Steam" in the liquid dictionary; water cell holds 1000 units of water (`amq.E`, water) and is a liquid container pair with the empty cell.
- Ore dictionary names: `ingotUranium` (uranium item), `blockRadioactive`, `cellEmpty` (empty cell; also IC2 cell when IC2 loaded), `cellUranium` (fissile fuel), `cellDeuterium` and `cellWater` (both registered to the deuterium cell; the water registration reuses the deuterium item, unverified intent), `strangeMatter` (strange matter cell), `antimatterMilligram` (antimatter meta 0), `antimatterGram` (antimatter meta 1).
- Forced chunk loading: the particle entity holds a chunk ticket (entity-bound ticket), loading the 2x2 chunks around it.
- Mod flag `ban_antimatter_power` is registered with the flag registry. Antimatter-cell expiry detonation is skipped where this flag is set to "true" (see section 5).
- Commands: a server command for flags (`CommandFlag`) is registered on server start. Flags are saved in the world NBT file named `ModFlags`, written on world save.
- Entity: `EWuSu` registered as `ASParticle`, mod entity id 49, tracking range 80, update interval 3, velocity sent = true.
- Tile entities registered: `ASLiXinFenLi` (centrifuge), `ASHeXin` (fission reactor), `ASJuBian` (fusion reactor, class `THeCheng`), `ASWoLun`, `ASKuoZhan`, `ASWenDuQi`, `ASDianCiKe` (electromagnet), `ASDaoChouQi`, `ASLouDou`, `ASJiaSuQi` (accelerator), `ASZhaZhuanQi` (fulmination), `ASGouCheng` (assembler).
- GUI ids (`GuiType` order): 0 centrifuge, 1 chemical extractor, 2 accelerator, 3 assembler, 4 reactor expansion (`CHeQi`, fluid). Fusion reactor, plasma, electromagnets, fulmination and steam funnel have no GUI.

## 2. Blocks and items of this part

### 2.1 Fusion reactor (`bHeCheng`, class `BHeCheng`, tile `THeCheng`, lang `tile.fusionReactor.name` = "Fusion Reactor")
- Stack size 64 (block). Machine base, material from `UniversalElectricity.machine`. Tab: atomicscience. Texture file `blocks.png`. Opaque = false, cube = false, render via the mod's block renderer (`RH`).
- Placement: the machine base places it facing the placer.
- Right-click (no wrench rule): if the held item is a deuterium-like item (`molecule_1d`, `molecule_1h2`, ore-dict `cellDeuterium`, or the deuterium cell item), the whole held stack's count is added to the internal deuterium count and the item is removed from the hand. Otherwise nothing happens (returns false, so the normal activation continues).
- Electricity: only one electricity connector face, DOWN (bottom). Receives power at voltage 120 (480 when voltage-sensitive mode is on). Internal buffer 10000 units (max). The tile requests power only while deuterium > 0: request = 10000 units / voltage per tick.
- Per tick (server): when disabled is false, buffer >= 10000 and deuterium > 0, and tick % 10 == 0: four plasma blocks are spawned at distance 2 on the four horizontal faces (N/S/E/W, sides 2..5), each with strength 7. Then buffer = max(buffer - 10000, 0). Every 300 ticks deuterium count -1 (min 0).
- Deuterium is the tile's count of deuterium cells. It is exposed as a stack of the deuterium cell item with count = deuterium (max 1000 per the tile's own limit constant). It can be set from NBT and from a packet (the tile syncs watts and deuterium every 80 ticks to clients within 25 blocks).
- Container name shown: "Fusion Reactor". One inventory slot (index 0), no GUI.
- NBT: `dian` (buffer, double), `dao` (deuterium, int).
- Recipe (always, no mod dependency): 3x3 shaped, `CPC / PFP / CPC`: P = plate steel, F = fission reactor block (`bHeXin`, part A), C = elite circuit. Result 1. Note: this needs part A's fission reactor.
- Redstone: none. Sides: only the bottom face is a power face; inventory sides not used.
- Oddities: the buffer limit constant (10000) and the per-tick draw both equal 10000, so one plasma batch consumes the whole buffer. Sync interval 80 ticks.

### 2.2 Plasma (`bDengLiZiTi`, class `BDengLiZiTi`, implements plasma API; item block `IBDengLiZiTi`)
- Unlocalized name set in code: `DengLiZiTi`. The English lang key is `tile.plasma.name` = "Plasma", so the key does not match: the in-game name is missing unless the port uses key `plasma`. Port: name the block `plasma` (see Oddities).
- Hardness 0.5 (`a(0.5F)`), material "fire-like, no drops" (`agi.i` = fire material, unverified exact Forge name), light 0 (inferred), tick rate 5 (`r_()` = 5), render pass 1 (translucent), not opaque, not a cube. No item drop (`getPickBlock` null; drop quantity 0). Not replaceable by a placed block whose id is air.
- Lifecycle, random-tick (every 5 ticks, server only): strength s = metadata. Next s' = max(s - 1, 0). If s' is 0 the block becomes air and stops. Otherwise, each of 6 faces, with probability 0.2 (roll not > 0.8): if the neighbour can take plasma (`canPlace`), it becomes plasma of strength s'; if the neighbour is an electromagnet tile (`TDianCiKe`), that tile's temperature rises by 50. Then the block's own strength is set to s' and it is re-scheduled.
- `canPlace(x,y,z)`: true when the target is air or a block that is none of: the special block id `amq.C` (unverified name), an electromagnet (`IElectromagnet`), and block id `amq.al` (unverified name). Plasma does not replace those.
- Spawn (`spawn(world, x, y, z, strength)`): places plasma with metadata = strength only if `canPlace`.
- Entity effect (entered-block callback, each tick the entity is in it): living entities get the "fire-immune" damage effect when they are fire-immune, otherwise the standard fire effect, with duration 1073741823 ticks (effectively permanent until the effect is removed). Non-living entities (items, arrows, etc.) are killed immediately.
- Ambient sound: `liquid.lava` at volume 0.2..0.4, pitch 0.9..1.05, chance 1/200 per random tick. Particles: 4 `portal` particles per tick-call, placed along the plasma's open axis (X or Z).
- No recipe. No creative-tab item of its own (created by the fusion reactor only).
- Redstone: none. Not a machine; no tile entity.
- Oddities: the plasma block has no recipe and no way to obtain it; the decay per random tick means a strength-7 plasma lasts about 7 random ticks per cell, and spreads 20% per face per roll.

### 2.3 Electromagnet (`bDianCiKe`, class `BDianCiKe`, tile `TDianCiKe`, lang `tile.electromagnet.name` = "Electromagnet")
- Machine base, tab atomicscience, texture `blocks.png`. Texture index 6 (base) on the sides, +1 on top and bottom (sides 0/1 use the next index).
- Electromagnet is an `IElectromagnet` (used by the accelerator loop and as a plasma-blocking block). No power. `isRunning` always true.
- Tile: stores temperature 0..5000 (`WEN_DU` 5000). Each tick: when temperature > 100, for each face: if the neighbour is water or lava (vanilla ids), every (40 - temp/5000*40, minimum 2) ticks it boils: spawns bubble and smoke particles and lava sounds, may remove the fluid block with 1/50 chance and sends steam to the steam-receiver tile above it (tile `ISteamReceptor`, up to 2 tiles, halving the steam rpm of 8 each time). If the neighbour is the vanilla block id `amq.x` (unverified name), it is replaced by radioactive material. Temperature drops 2 per tick, clamped 0..5000.
- Sync: none beyond NBT `wenDu` (float).
- Recipe (IC2 without BasicComponents only, not always): bronze or iron, `BBB / BMB / BBB` with carbon plate.
- Recipe (always): `BBB / BMB / BBB`, B = ingot bronze or ingot iron, M = motor. Result 2.
- Oddities: the temperature is a heat level used only to boil water/lava; the port must keep steam output to ISteamReceptor tiles.

### 2.4 Electromagnet glass (`bDianCiBuoLi`, class `BDianCiBuoLi`, lang `tile.electromagnetGlass.name` = "Electromagnet Glass")
- Glass material (`agi.r`, glass, unverified Forge name), texture 11, not opaque, not a cube, no ambient occlusion, does not render the face of same blocks. Tab atomicscience, `blocks.png`. Implements `IElectromagnet` and `isRunning` true. Drop quantity 0 (`n()` 0 = no item drop, unverified). Stack size 64.
- Recipe (always): shapeless, 1 electromagnet + 1 glass block (`amq.P`, inferred to be glass). Result 1.
- Used as the accelerator's track and by the instant builder (placed as the outer ring).

### 2.5 Particle accelerator (`bJiaSuQi`, class `BJiaSuQi`, tile `TJiaSuQi`, lang `tile.accelerator.name` = "Particle Accelerator")
- Base class `BZhuan` (fulmination / machine family), texture 10, machine material, tab atomicscience, `blocks.png`. Right-click opens the accelerator GUI (`GuiType` 2). `isRunning` always true.
- Container: 3 inventory slots.
  - Slot 0 (132, 24): particle fuel. Any item; one item is removed each time a particle is launched (`a(0,1)`). No item filter in code (unverified intent).
  - Slot 1 (132, 51): empty cell input (ore-dict `cellEmpty`, the empty cell item). Consumes one cell each time 200 antimatter-points are converted.
  - Slot 2 (152, 51): antimatter output. Extract only (player slot type). Receives one antimatter cell per conversion; if slot 2 already holds antimatter it adds one (max stack 64, but the cell's own max stack is 1 gram-or-milli, see 2.6).
  - Player inventory 3x9 at (8, 84) and hotbar at (8, 142), standard.
- Electricity: voltage 120 (480 when voltage-sensitive). Buffer 10000 (`DIAN` 10000). Request = 10000 / voltage per tick, only while slot 0 is non-empty and the block is powered by redstone (exact check: powered indirectly or directly; unverified which of the two). Sides: inventory side 2 for sides N/S/E/W, side number for up/down; size 1 per side.
- Per tick (server, not disabled):
  - Speed value is the particle's total velocity (or 0 if no particle).
  - If redstone-powered and buffer >= 10000: when no particle exists and tick % 20 == 0 and slot 0 has an item, a particle is spawned one block in front (opposite of facing), only if the square is free and both side neighbours are electromagnets. Slot 0 loses one item. Buffer is set to 0 (yongDianLiang reset) on spawn.
  - Otherwise, if a particle exists: if the particle has been removed it is cleared; if its speed > 1.0 the collision handler runs: sound `atomicscience.antimatter` (volume 2.0), `fanWuSu += 100 + random(0..99)`, particle removed. Sound `atomicscience.accelerator` every 10 ticks, pitch 0.6 + 0.4 * speed.
  - Buffer is reduced by 1000 per tick while running (10000 / 10).
  - If unpowered or redstone is off, the particle is removed.
- Antimatter-point conversion: when `fanWuSu >= 200`, slot 1 holds an empty cell, and slot 1 count > 0: one cell is taken from slot 1, 200 points are removed, and one antimatter cell (meta 0) is added to slot 2 (or slot 2 count +1 when it already holds an antimatter cell and has room). The conversion runs every tick, independent of the particle.
- Packet sync: every 5 ticks to viewers within 15 blocks (disabled ticks, speed float, buffer double, antimatter points int).
- NBT: `wattsReceived`, `yongDianLiang`, `fanWuSu`, `Items`.
- Container name: "Particle Accelerator" (lang).
- Recipe (always): `SCS / CMC / SCS`, C = elite circuit, S = plate steel, M = motor. Result 1.
- Oddities: a second, `IC2 / no BasicComponents` recipe version exists in the IC2 branch (not repeated here). The accelerator's antimatter points overflow is not capped (the antimatter-point counter has no max).

### 2.6 Antimatter cell (`itCellFanWuSu`, class `ItFanWuSu`, extends the cell base `ItCell`, lang `item.antimatter.name` = "Antimatter")
- Two subtypes: metadata 0 = Milligram (200 mg, "200 Milligrams" tooltip), metadata 1 = Gram ("1 Gram" tooltip). Creative tab lists both. Stack size 1 per the `e(0)`/max damage call (unverified: the cell is non-stackable in the vanilla sense).
- Lifespan on the ground: 160 ticks (`getEntityLifespan`).
- Behaviour on item expiry (server, `ItemExpireEvent`): plays `atomicscience.antimatter` (volume 3.0), then if the mod flag `ban_antimatter_power` is not set to "true" at that position, an ICBM-style explosion is triggered (via the ICBM explosion API, posts the pre-explosion event, then a world explosion):
  - Milligram cell: radius 4, energy 40000, tier 4.
  - Gram cell: radius 6, energy 200000, tier 4.
  - Then the entity item is exploded (world explosion of that radius, fire off). After that, every living entity in a 20-block cube receives the radiation poison (`PoisonRadiation`).
- Printed debug line on each detonation (`System.out`): "Antimatter cell detonated at: x, y, z". Port must not copy the debug print.
- Recipes (always): shapeless 5 milligram cells -> 1 gram cell; shapeless 1 gram cell -> 5 milligram cells.
- Obtained only from the accelerator (slot 2) and the antimatter converter; not from any recipe other than the two above.
- Also: the ItAS base registers the item with `setTextureFile` to `items.png`.

### 2.7 Strange matter cell (`itCellGuaiWuSu`, class `ItGuaiWuSu`, extends `ItCell`, lang `item.strangeMatter.name` = "Strange Matter")
- Stack size 1 (`d(1)`), max damage 10 (`e(10)`), tab atomicscience, `items.png`. Ore dict `strangeMatter`.
- Constant `YONG_LIANG` = 10: a cell is used up after 10 uses (damage 10 removes it in the assembler).
- Source: the particle accelerator's explosion (2.8) drops one with chance 10% (when the particle explodes at speed > 0.5). No recipe.
- Used as the 5 input slots of the atomic assembler (2.9).
- Dark matter: there is no dark matter item in this slice (see Oddities).

### 2.8 Particle entity `EWuSu` (ASParticle, not a block)
- Not an item. Spawned by the accelerator. Entity size 0.2 x 0.2, no gravity, fire-proof (fire immune flag true), no step-up. Carries a chunk ticket (2x2 chunks forced).
- Moves along a track of electromagnets: each tick it moves by its velocity (capped at 1.0 per axis), and each 20 ticks: if the electromagnet check fails, or it collides with a solid block on the left or right, it turns (`turn()` picks the left or right direction). Speed decays on a turn: speed - speed / max(45*speed, 4). Speed = |vx| + |vy| + |vz|.
- Each 20 ticks, radiation poison (`PoisonRadiation`) hits every living entity within 6 blocks; if two or more entities are within 0.5 blocks of the particle, it explodes.
- Explosion (`explode()`): world explosion at its position, power = speed * 3, with fire flag true; then with chance 10% (when speed > 0.5) drops a strange matter cell; plays `atomicscience.antimatter` (volume 1.5). The particle is removed.
- Hits any entity it touches (`f()`), which also explodes it.
- Validity: `canCunZai` needs the particle's own cell to be air and both horizontal neighbours on its axis to be electromagnets.
- NBT and spawn data: the accelerator position (int x/y/z) and the facing (ordinal). Tracking as in section 1.
- Entity render and model: not read (out of this slice's read budget), unverified.

### 2.9 Atomic assembler (`bGouCheng`, class `BGouCheng`, tile `TGouCheng`, lang `tile.atomicAssembler.name` = "Atomic Assembler")
- Machine base, `UniversalElectricity.machine` material, texture index 1, tab atomicscience. Rotates to the placer's facing (4 directions) and rotates with the wrench (`onUseWrench` cycles through the 4 horizontal facings). Opens GUI `GuiType` 3 on right-click. `isRunning` true, not opaque, not a cube.
- Container: 7 slots, container name "Atomic Assembler":
  - Slots 0..4 (inputs): (80,40), (53,56), (107,56), (53,88), (107,88). Each must hold a strange matter cell (`itCellGuaiWuSu`) to run.
  - Slot 5 (80,103): present in the GUI but not read by the logic (unverified intent; port should keep it as an inert slot or remove it deliberately).
  - Slot 6 (80,72): the template/output slot. Its item must be listed in the assembler recipe list.
  - Player inventory 3x9 at (8,148) and hotbar at (8,206).
  - Stack limit 64 per slot.
- Recipe list (`AtomicAssemblerRecipes`): built once at class load from every item with id > 256 whose stack is valid (`e()` check, unverified meaning). A template stack matches when it equals a listed item (`isItemEqual`-style, damage included). Recipes can be added with `addRecipe`; no caller of `addRecipe` in this slice (unverified outside).
- What it copies: the template in slot 6 grows by 1 each completed cycle (up to 63; it does not grow past 63 and stops at 64). It does not consume the template. Every cycle consumes one use from each of the 5 strange matter cells (damage +1; a cell breaks when its damage reaches 10). So one cell set supports 10 copies.
- Cost and time: each cycle needs 4800 ticks (240 s) at 10000 units per tick (request = 10000 / voltage per tick, voltage 120 or 480). Per tick the buffer must be at least 10000 or the progress resets to 0 (cycle restarts). Buffer resets to 0 each tick after use.
- Animation: three rotating spin values advance each tick while running. A held copy of the template is shown rotating above the block (no world entity spawned beyond the display item).
- Sound `atomicscience.assembler` (0.7) every 600 ticks while running.
- Packet sync every 10 ticks to viewers within 15 blocks (progress int, disabled ticks int).
- NBT: `smeltingTicks` (progress int, name is a leftover of a furnace copy), `Items`.
- Recipe (always): `CCC / SXS / SSS`, X = centrifuge (`bLiXiFenLi`, part A), C = elite circuit, S = plate steel. Result 1.
- Redstone: none. Electricity sides: the base machine's sides (not read).

### 2.10 Fulmination generator (`bZhaZhuanQi`, class `BZhaZhuanQi`, tile `TZhaZhuanQi`, lang `tile.fulmination.name` = "Fulmination Generator")
- Machine base, texture index 12, hardness 50 (`c(50.0F)`), tab atomicscience, `blocks.png`. No GUI.
- Tile: registers itself with the explosion listener on creation, unregisters on removal. Stores energy `dian` (double, unbounded input, capped by the per-tick output). Each tick (server, not disabled): output pack = min(dian, 5000) units at voltage 120 (480 voltage-sensitive); the power is pushed to adjacent electricity networks; any remainder when IC2 is loaded is posted as an IC2 source event (converted with the UE-to-IC2 ratio). Then `dian` -= 5000 (min 0).
- Input: from the explosion listener (2.11) only. No other source.
- Recipe (always): `OSO / SCS / OSO`, O = the vanilla block id `amq.as` (inferred obsidian, unverified), C = advanced circuit, S = plate steel. Result 1.
- NBT: none beyond the base.

### 2.11 Warhead / explosion handling
- `ZhaZhuan` (singleton listener) catches the ICBM pre-explosion event (`ExplosionEvent.PreExplosionEvent`) for every explosive with radius > 0 and energy > 0. For each registered fulmination tile not disabled: distance d from the explosion centre to the tile's centre +0.5. If d <= radius and d > 0: the tile receives energy min(E, E / (d / R)) reduced by the block hardness fraction `miDu` (explosion resistance of the block at the tile vs the explosion; if miDu >= 1 nothing is received), then clamped at 0. So a fulmination generator directly exposed to an explosion collects energy in proportion to proximity. (Energy is then released 5000 per tick by 2.10.)
- Antimatter detonation (2.6) and accelerator explosion (2.8) both post an ICBM explosive whose name is "Antimatter" (radius 4 or 6 or ...), with tier 4 and energy 40000 or 200000. The accelerator particle explosion uses the vanilla world explosion; only the antimatter cell goes through the ICBM event.
- `BaoZha`: a ray-cast explosion class (a 16-cube shell of rays, per-ray energy decay 0.3 * 0.75 steps). Its only caller was not located in this slice (unverified); it is part of the warhead family but no item in this slice creates it.

### 2.12 Radioactive material (`blockRadioactive`, class `BlockRadioactive`, lang `tile.radioactive.name` = "Radioactive Material")
- Not part of the requested slice's machines but it is an item-block of part B's electromagnet tile (the electromagnet turns vanilla id `amq.x` into this block). Part A covers the full class (it is the base of the uranium ore). Radius 5.0, amplifier 2 (radiation poison amplifier), spreads (`canSpread` true), can walk-poison true. Stack size 64. Tab atomicscience, `blocks.png`, texture index 16. No recipe. Ore dict `blockRadioactive`.

### 2.13 Instant builder (`bTuRan`, class `BTuRan`, lang `tile.instantBuilder.name` = "Instant Builder")
- Machine base, texture = the accelerator's texture index (10), tab atomicscience, `blocks.png`. No GUI. No recipe. No electricity.
- Right-click (any side, server only): builds an enclosed square of electromagnets at radius 30 (ring at x or z = -30 and 29 for y in -1..1), then a ring of electromagnets at radius 28, then a ring of electromagnet glass at radius 29 (top and bottom layers y = -1 and 1), and clears the centre layer (y = 0) to air on the same ring. Then the block removes itself (`world.e(x,y,z,0)`). So one use builds a 60x60 electromagnet track and removes the builder.
- Oddities: the three ring passes overlap; the radius-29 ring uses y = -1 and 1 for glass but the y = 0 layer is cleared, which is the intended tunnel. Area: about 3600 positions per ring. Port: this is a one-shot world edit; keep the same radius values.

### 2.14 Hazmat suit items and the thermometer are part A (suit, thermometer). Not repeated.

## 3. Name table (every block and item of the mod, from `yuyan/en_US.properties`)

Items:
- `item.hazmatMask.name` = Hazmat Mask (A)
- `item.hazmatBody.name` = Hazmat Body (A)
- `item.hazmatLeggings.name` = Hazmat Leggings (A)
- `item.hazmatBoots.name` = Hazmat Boots (A)
- `item.thermometer.name` = Thermal Meter (A)
- `item.emptyCell.name` = Empty Cell (B)
- `item.waterCell.name` = Water Cell (B)
- `item.deuteriumCell.name` = Deuterium Cell (B)
- `item.strangeMatter.name` = Strange Matter (B)
- `item.antimatter.name` = Antimatter (B)
- `item.yellowCake.name` = Yellowcake (A)
- `item.uranium.0.name` = Uranium-235 (A)
- `item.uranium.1.name` = Uranium-238 (A)
- `item.fissileFuel.name` = Fissile Fuel Rod (A)
- `item.uraniumHexafluoride.name` = Uranium Hexafluoride (A)
- `item.steam.name` = Steam (A)

Blocks:
- `tile.oreUranium.name` = Uraninite (A)
- `tile.nuclearBoiler.name` = Nuclear Boiler (A)
- `tile.centrifuge.name` = Centrifuge (A)
- `tile.fissionReactor.name` = Fission Reactor (A)
- `tile.fusionReactor.name` = Fusion Reactor (B)
- `tile.reactorExpansion.name` = Reactor Expansion (A)
- `tile.turbine.name` = Reactor Turbine (A)
- `tile.radioactive.name` = Radioactive Material (B)
- `tile.thermometer.name` = Thermometer (A)
- `tile.electromagnet.name` = Electromagnet (B)
- `tile.chemicalExtractor.name` = Chemical Extractor (A)
- `tile.siren.name` = Siren (no block registered in the main class: lang only)
- `tile.electromagnetGlass.name` = Electromagnet Glass (B)
- `tile.controlRod.name` = Control Rod (A)
- `tile.plasma.name` = Plasma (B; key mismatch, see 2.2)
- `tile.funnel.name` = Steam Funnel (A)
- `tile.accelerator.name` = Particle Accelerator (B)
- `tile.instantBuilder.name` = Instant Builder (B)
- `tile.fulmination.name` = Fulmination Generator (B)
- `tile.atomicAssembler.name` = Atomic Assembler (B)
- `tile.toxicWaste.name` = Toxic Waste (lang only; no block registered in the main class)

Names with no entry: `itemGroup.atomicscience` = Atomic Science (creative tab). `death.radiation` = "%1$s died from radiation." (radiation, A).

## 4. Classes never registered or without a recipe (this slice)

Never registered (no GameRegistry or Forge call in the main class):
- `BaoZha` (explosion engine, no caller in this slice).
- `ItAS`, `ItCell`, `ItFuShe`, `ItShui`, `ItFenLie`: base item classes; only subclasses are instantiated. `ItShui` (uranium hexafluoride and steam items) has an empty creative-tab hook, so these two fluid items are in no creative list.
- `PotionRadiation`: a static instance exists but no registration call was found in this slice (unverified; `PoisonRadiation.register()` is the only registration call and it is for the poison).
- Interfaces (`IElectromagnet`, `ITemperature`, `ISteamReceptor`, `IAntiPoisonBlock`, `IAntiPoisonArmor`, `IPlasma`) and the `AtomicAssemblerRecipes` helper are not game objects.

Items and blocks with no recipe (this slice; obtained only from world, assembler, or accelerator):
- Plasma block (`bDengLiZiTi`): no recipe, world-only.
- Instant builder (`bTuRan`): no recipe.
- Deuterium cell (`itCellDao`): no recipe in the main class (the only sources are IC2 or other mods via the ore dictionary; the fusion tile exposes deuterium as this item but never creates it).
- Strange matter cell (`itCellGuaiWuSu`): no recipe; only from the accelerator explosion (10%) and the assembler's inputs.
- Yellowcake (`itHuangSu`): no recipe (part A).
- Uranium hexafluoride and steam items: no recipe, fluid items.
- Radioactive material block: no recipe; only the electromagnet conversion.
- Uraninite ore: no recipe; generated by world gen.

Items with a recipe: empty cell (8 tin), water cell (empty cell + water bucket, shapeless), antimatter gram <-> milligram (shapeless 5:1), electromagnet (2 per craft), electromagnet glass (shapeless), accelerator, assembler, fulmination generator, fusion reactor, electromagnet (carbon plate variant, IC2 branch).

## 5. Oddities and bugs

1. Config default collision: `Radioactive Block` and `BlockID1` both default to 3768. Port: give distinct defaults or a single key.
2. Item ID collision: `waterCell` defaults to 13768, the same value the thermometer uses. Port: distinct IDs.
3. Plasma lang key mismatch: block unlocalized name `DengLiZiTi` vs lang key `tile.plasma.name`. Port: use key `plasma`.
4. Siren and toxic waste lang keys have no block in the main class (lang only). Port: do not add keys without blocks, or add the blocks as a follow_up.
5. Antimatter cell debug print on each detonation (`System.out`). Port: do not copy.
6. Antimatter point counter on the accelerator is uncapped (`fanWuSu` grows without limit). Port: cap or document.
7. Accelerator needs redstone power; the exact redstone check (direct or indirect) is unverified.
8. Assembler slot 5 is not read by the logic. Port: keep inert or remove on purpose (ticket).
9. Assembler `smeltingTicks` NBT key is a furnace-copy leftover; keep the key name for old saves, document it.
10. Instant builder: one-shot; removes itself after building; no undo. Port: keep the radii, document as a one-shot world edit.
11. Antimatter cell stack size: the ctor sets max damage 0 (`e(0)`) and `a(true)` (unverified: may mean hidden or has-subtypes). The tooltip and subtypes are confirmed; the port should use metadata 0 and 1 with stack size 1.
12. `BaoZha` ray-cast explosion has no caller in this slice. Port: check the whole mod before deleting.
13. Electromagnet heat boils adjacent water/lava and turns vanilla block `amq.x` (unverified identity) into radioactive material. Port: confirm which block before writing.
14. Assembler recipe list built from every item with id > 256 (any item, unverified `e()` filter). Port: restrict to an explicit list, which is safer; record in a ticket.
15. Deuterium count on the fusion reactor is not capped by the 1000 constant in code (it is only a limit on the stack size shown). Port: decide cap in a ticket.

## 6. Textures and models (not read, unverified)

Models and renderers (`render/RH`, `RHeCheng`, `RJiaSuQi`-style renderers, `muoxing/MHeCheng`, `MDaWoLun`, `MKuoZhan`, `MGouCheng`) and the textures in `atomicscience/textures/blocks.png`, `items.png`, `gui/` were not read for this slice. Known from the code only: blocks use `blocks.png` with texture indices 1 (assembler), 6 (electromagnet), 10 (accelerator), 11 (electromagnet glass), 12 (fulmination), 14 (plasma, the plasma block's texture index 14 in the constructor), 16 (radioactive); items use `items.png` with indices 0..22 across the cells (16 empty cell, 17 fissile fuel, 18 deuterium, 19 strange matter, 20 antimatter, 22 water cell). Shapes, UV, and GUI texture names are unverified.

## 7. Unverified list (summary)

- Shapes and model boxes of every block in this slice (not read).
- GUI texture names and positions beyond the slot coordinates in section 2.5 and 2.9.
- Exact redstone check for the accelerator.
- Meaning of `amq.C`, `amq.al`, `amq.x`, `amq.as`, `amq.P`, `amq.aE`, `up.ax` in the recipes and the plasma placement rule (these are internal block/item constants; their vanilla identity is unverified).
- Whether `BaoZha` is called anywhere.
- The ore generation config key name.
- The `e()` filter for assembler recipes.
- Whether plasma's ambient light is 0 (inferred).
- Mod flag command syntax (not read).
