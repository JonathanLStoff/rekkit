# Assembly Line 0.2.8 (Minecraft 1.4.7): part C, answers to parts A and B

Source: `assets/decompiled/AssemblyLine_v0.2.8.88`. Evidence used: the same obfuscated field in other 1.4.7 folders (AtomicScience, ICBM_*, wirelessredstonecore, wirelessredstoneaddons, appeng-rv9-i, buildcraft). Clean-room: names below are plain vanilla or ore-dictionary names only.

## 1. Recipe ingredients (plain names)

Recipes are in `assemblyline/common/AssemblyLine.java`: `createStandardRecipes` (always), `createVanillaRecipes` (only when neither IC2 nor UE is loaded; also sets REQUIRE_NO_POWER), `createUERecipes` (BasicComponents), `createIC2Recipes` (IC2).

Field identities (`up` = Item, `amq` = Block):

| Field | Plain name | Evidence | Status |
|---|---|---|---|
| `up.o` | Iron Ingot | Standard recipes use it as the plate/ingot slot where vanilla-mode uses the ore name `ingotIron` (armbot). ICBM wanyi uses it interchangeably with `ingotBronze` in one slot. | Probable (ingot class proven; metal inferred) |
| `up.aC` | Redstone Dust | Rejector and imprint slots; ICBM uses it as redstone in battery-style grids. UE/IC2 modes replace the slot with copper wire, so it is a conductor. | Probable |
| `up.aK` | Paper | BuildCraft template grid `ppp/pip/ppp` with a dye in the centre uses it as `p`. | Probable |
| `up.aW` | Dye (damage = colour) | AppEng grinder: bone (`up.aX`) gives `up.aW` damage 15 (bone meal). AppEng cable colours use damage 0-15. | Proven (dye); damage 0 = black dye / ink sac probable |
| `up.bn` | Ender Pearl | AppEng ore dictionary `EnderPearl` registers `up.bn`. | Proven |
| `up.aT` | Gold Nugget (candidate) | Wireless Redstone pearl grid uses it between redstone and pearl. | Unproven |
| `up.bA` | unknown | Detector `E` in every mode. ICBM uses it in a 3x3 ring. | Unproven |
| `up.bb` | unknown plain item; stands in for a circuit | Armbot, encoder, disk `C`. Vanilla mode uses it where UE uses `advancedCircuit`, so it is a circuit stand-in. | Unproven (role proven, identity not) |
| `amq.ac` | Piston (`Block.pistonBase`) | Rejector `P`, turntable `P`, imprinter `P`, armbot `M` in vanilla mode. The rejector model has a piston. ICBM platform recipe also uses it as a piston. | Probable |
| `amq.aT` | Redstone Torch (candidate) | Detector/rejector `C` in vanilla mode, replaced by basic circuit in UE/IC2; manipulator shapeless input. BuildCraft marker grid pairs it with a dye. | Unproven (candidate only) |
| `amq.A` | Wool (candidate) | Conveyor belt `W` in all modes. | Unproven |
| `amq.S` | unknown block | Manipulator shapeless input (vanilla) or `S` (UE/IC2). | Unproven |
| `amq.M` | unknown block | Crate corners `T` (all tiers). | Unproven |
| `amq.ax` | unknown block | Imprinter `C`. | Unproven |
| `amq.aB` | unknown block | Imprinter `W`. | Unproven |

Plain names of the UE/IC2 ore names used (not guessed): Motor (`motor`), Basic Circuit (`basicCircuit`), Advanced Circuit (`advancedCircuit`), Steel Plate (`plateSteel`), Steel Ingot (`ingotSteel`), Copper Wire (`copperWire`), Battery (`battery`), Refined Iron (`ingotRefinedIron`).

Recipe results (for each mode, the table in A/B stays valid; ingredients now named):
- Imprint x2: R Redstone Dust, P Paper, I black dye (`up.aW` damage 0).
- Imprinter: S Iron Ingot, I black dye, P Piston, C `amq.ax`, W `amq.aB`.
- Crate tiers 0/1/2: T `amq.M`, S Iron Ingot; tier 1 and 2 add the previous tier in the centre.
- Armbot (vanilla): I Iron Ingot, S Iron Ingot, C circuit stand-in `up.bb`, M Piston.
- Disk (vanilla): I Imprint, C circuit stand-in `up.bb`.
- Encoder (vanilla): I Imprint, S Iron Ingot, C `up.bb`.
- Detector (vanilla): S Iron Ingot, C `amq.aT`, E `up.bA`.
- Conveyor Belt x10 (vanilla): I Iron Ingot, W `amq.A`, M Piston.
- Rejector (vanilla): W Redstone Dust, `@` Iron Ingot, R Redstone Dust, P Piston, C `amq.aT`.
- Turntable (vanilla): two Pistons stacked.
- Manipulator x2 (vanilla): shapeless `amq.S` + `amq.aT`.

## 2. Model boxes (pixels, 1 block = 16 px; origin at block centre, y up)

Angled belt (`ModelAngledBelt`), all parts rotated 45 degrees about X:
- Belt top `tBELT`: 14 x 1 x 23 at (-7, 19, -8). Belt bottom `bBELT`: 14 x 1 x 23 at (-7, 23.5, -8); with slant adjust moves to (-7, 21.5, -7).
- Rollers 14 x 2 x 2: at (0, 14, 0), (0, 9, 5), (0, 19, -5).

Manipulator (`ModelManipulator`, partial read): top belt `bBELTLong` 14 x 1 x 16 at (-7, 22, -8); front belt `FBELT` 14 x 2 x 1 at (-7, 20, -8); back panel `BacPanel` 14 x 12 x 1 at (-7, 24, 7); lower belt `BBelt` 14 x 1 x 14 at (-7, 22, -7); upper belt `tBELT` 14 x 1 x 14 at (-7, 19, -7); rollers 14 x 2 x 2 at (0, 21, 0), (0, 21, 5), (0, 21, -5); rail posts 1 x 3 x 2 at x = -8 and x = 7 (y 21). Remaining boxes not read: unverified.

Rejector and piston (`ModelRejectorPiston`, texture 128 x 128):
- Body `BodyBottom` 10 x 5 x 15 at (0, 19, -6). Side plates `LeftSide` and `RightSide` 3 x 3 x 14 at (5, 21, -5) and (-8, 21, -5).
- Piston body `Piston` 6 x 6 x 10 at (0, 14, -5). Shaft `PistonShaft` 3 x 3 x 10 at (0, 16, -6). Face `PistonFace` 6 x 4 x 1 at (0, 16, -6); `PistonFace2` 4 x 6 x 1 at (0, 15, -6). Back `PistonBack` 5 x 5 x 2 at (0, 16, 6).
- Piston travel: `renderPiston` places face and shaft at z = -6 - p, where p is in pixels (the render passes the block's `pos` value times 1/16 as scale). Front is -z. Maximum p: unverified (`pos` source not read).
- Wires `WireCCRight` 6 x 11 x 1 at (0, 16, 7); `WireCCLeft` 1 x 8 x 6 at (7, 16, 0); `WireCCFront` 1 x 8 x 6 at (-8, 16, 0); `BodyP1` 2 x 7 x 4 at (2, 16, 0), `BodyP2` 2 x 7 x 4 at (-8, 16, 0); `H1` 3 x 1 x 8 at (0, 12, -4); `H2`, `H3` 1 x 3 x 8 at (-4, 16, -4) and (3, 16, -4).
- Render rotation: face 2 = 180 deg, face 3 = 0, face 4 = 90, face 5 = 270 about Y. Rejector ticks its logic every 5 ticks (`ticks % 5 == 0`).

Detector (`RenderDetector`, no model class; drawn with cuboids, block units): post 0.125 x 0.25 x 0.125 at (0.45, 0.75, 0.45) with texture offset (0, 64); body cube 0.5 x 0.5 x 0.5 at (0.25, 0.25, 0.25) texture offset (0, 0); light 0.25 x 0.0625 x 0.25 at (0.375, 0.1875, 0.375) texture offset (64, 64). Light texture: `detector_red` when inverted, `detector_green` otherwise.

Armbot (`ModelArmbot`, texture 128 x 128 shape with 64 x 32 bases):
- Base slab `base` 16 x 3 x 16 at y 21; `baseTop` 12 x 3 x 12 at y 18; `baseRotation` 9 x 1 x 9 at y 17 (yaw-rotated).
- Mounts (yaw): `armMountRight` 4 x 5 x 4 at y 17; `armMountLeft` 2 x 5 x 4 at y 17.
- Lower arm (pitch): `armLower` 2 x 16 x 4 at (0.3, 14, 0) with pivot at y = 0.9 block; `armLower2` 2 x 16 x 4 at (-2.3, 14, 0); `armLower3` 2 x 14 x 4 at (-1, 14, 0) (same pivot).
- Upper arm (pitch, pivot y 0.1 block, z -0.35): `armUpper` 2 x 12 x 3 at (0, 2, -7); `clampBody` 3 x 2 x 5 at (0, 2, -7); `clampBody2` 2 x 2 x 2 at (0, 2, -7).
- Claws: `clampClawLower` 2 x 5 x 1 at (0, 13, -15); `clampClawLower2` 1 x 6 x 1 at (0, 14, -16); `clampClawLower3` 1 x 6 x 1 at (0, 14, -16) (offset x 0.2).
- Angles: yaw rotates the base parts (`renderYaw`, Y axis). Pitch rotates the lower arm about its pivot and the upper arm again by the same angle (negated on screen).
- Pitch range 0 to 60 degrees (wrap rule, see Oddities). Yaw 0 to 360.

## 3. Base class, voltage, armbot rules

- Machine base `BlockMachine` (universalelectricity prefab): constructors call `c(0.6F)`, so hardness 0.6 for every machine block that does not override it. Multiblock base (`BlockMulti`) uses 0.8. Resistance: not set in this folder: unverified. Harvest tool: not set in this folder; the machine material is passed by each subclass (turntable uses material `agi.F`): unverified.
- Item `c(int)` on `ItemDisk` is `c(0)` and on `ItemImprinter` is `c(1)`. Item `c` is set in the decompiled code as the item's max damage (1.4.7 convention; unproven here). Imprint stack size 1 is proven by the `k() = 1` read in B.
- `getVoltage()`: the network machines request `ElectricityPack(1.0 watt, getVoltage())` (`TileEntityAssemblyNetwork`). The receiver base `TileEntityElectricityReceiver` returns 120.0 (volts). The assembly network machines inherit from that receiver chain: 120 V likely; the full chain was not read: unverified.
- Armbot running rule (`TileEntityArmbot.onUpdate`, observed): when `isRunning()` is true, and on the server with no disk and no attached computers, the command queue is cleared; if held items or entities exist it queues `CommandDrop`; else if the queue is empty and yaw or pitch is not 0 it queues `CommandReturn`. The queue then restarts at task 0, and `ticksSincePower` resets to 0. `isRunning()` body: inherited, not located in this folder: unverified.
- Hand position: `getHandPosition()` = block position + 0.5 on each axis + delta. Delta (distance = 1 block) uses the animated `renderYaw` and `renderPitch`, not the raw targets:
  - `y = sin(pitch) * 2`
  - `dH = cos(pitch)`
  - `x = sin(-yaw) * dH`, `z = cos(-yaw) * dH`.

## Oddities and bugs (new, for the port)

1. Pitch wrap (`TileEntityArmbot`, while-loops): negative pitch adds 60 and pitch above 60 subtracts 60, so the range is always 0..60 and -10 becomes 50. The port should clamp to 0..60 instead of wrapping.
2. Armbot hand uses the animated angles (`renderYaw`, `renderPitch`), so the hand lags the commanded angles while the arm moves. Port: keep the animated copy for rendering and use the commanded angle for logic, or record the choice.
3. Rejector piston travel range (`pos`) is unverified; do not ship a travel length until read.
4. Vanilla recipe fallback (`createVanillaRecipes`) uses placeholder items `up.bb` and `up.bA` for circuits; the port should use its own circuit items and record the mapping.
5. Angled belt model: slant adjust for the bottom belt is a second box (`bBELT` moves to y 21.5, z -7). Port: use the two-state box.
6. The item `c(int)` meaning (max damage vs stack) is inferred; confirm in the port before using it for durability.

## Still unverified

- Stack sizes and resistance and tool for machine blocks (base class only partly read).
- Identities of `up.aT`, `up.bA`, `up.bb`, `amq.A`, `amq.S`, `amq.M`, `amq.ax`, `amq.aB`; `amq.aT` is a candidate only.
- Max piston travel for the rejector; `isRunning()` body; armbot pitch step speed (the snap threshold is 1.4 degrees).
- Manipulator and detector model boxes beyond those listed; the full chain of the voltage receiver.
