# Thaumcraft 4 (4.2.3.5) behaviour spec, part G2: golem AI, upgrades, GUI, bell, decorations, look

Source: `assets/decompiled/Thaumcraft-1.7.10-4.2.3.5`. Behaviour is written in our own words. Completes `thaumrust_4.partG.md`.

## 1. AI tasks by core

Terms: "delay" is `Config.golemDelay` (ticks between a golem's item checks, used as `ticks % delay <= 0`). "home" is the chest tile one block behind the golem's home (home minus its facing vector). "Carried" is the one stack the golem holds. Every task below has a priority number; lower runs first.

### Core 0 Fill (and the shared "take" and "goto" tasks)
- Fill take (priority 3): runs when the golem carries nothing, has a watched item, is not moving, and has a sorting target. It scans marked containers adjacent to the golem (not the home chest). For each marked side that matches the watched item colour, it extracts up to the carry space (all of it if the first toggle is set, otherwise the min of the stack and carry space). Ore-dictionary, damage and NBT matching follow the golem's toggles. A double chest is tried if the single one yields nothing. On success it holds the stack, sets a 200-tick count and a 5-tick chest count, and clears the watched item. It keeps running while the golem is moving or the chest count is above 0, and closes the inventory on stop.
- Fill goto (priority 4): runs on a delay tick when the golem carries nothing and something is missing from its inventory. It builds the missing list (with ore-dictionary expansion when upgrade 5 is present), then takes the first missing item that has a source container. Only containers within the range (golem range, squared) and not the home chest are candidates; the nearest wins. It walks there and runs for 200 ticks. If it stops moving before the timer ends, it re-paths to a random spot within 2 blocks every 20 ticks.
- Home replace (priority 0) for cores 0, 2, 5 and other inventory cores (default branch): runs when carrying an item, on a delay tick, standing within 5 blocks of home and not moving. It returns true (give up / drop the stack back into the home chest) when the carried item has timed out, or when no needed item in the golem's list matches it. Core 1 (empty) uses the empty-search, core 8 (use) the use-search and core 10 (sorting) the sort-search instead. On start it places the carried stack into the home chest (sides: the home facing), keeping any remainder on the golem. A double chest is tried if the first chest is full. It keeps the chest-open state for 5 ticks.
- Home drop (priority 2): runs when carrying an item, within 5 blocks of home, not moving, and the home tile is missing or is not an inventory. It spawns the carried stack as a world item thrown toward the home tile (horizontal speed divided by 3, upward kick 0.1), pickup delay 10 ticks, then clears the carried item and starts the action timer. Runs for 200 ticks.

### Core 1 Empty
- Empty goto (priority 3): runs on a delay tick while carrying an item. It looks for containers with room for the item's colours within golem range (squared, nearest wins, home chest excluded). If none, it falls back to a marker of matching colour (or any colour) whose block is not an inventory. It walks there for 200 ticks, with the same 20-tick random nudge when stuck as fill goto.
- Empty place (priority 1): runs while carrying an item and not moving. It finds a marked container next to the golem (not home) on a marked side that accepts some of the stack (double chest too). On start it walks in and inserts the stack into the chest (up to the whole stack), keeping remainder on the golem, opening the chest for 5 ticks, 200-tick count.
- Empty drop (priority 2): runs while carrying an item, not moving, and a marked block adjacent to the golem (not home) matches. It throws the carried stack onto that block (same throw as home drop, pickup delay 10), clears carried, starts action timer, count 200.
- Home take (priority 4, core 1 and core 8): see the home take note under core 0.

### Core 2 Gather
- Item pickup (priority 2): runs on a delay tick (`ticks % delay` is 0, otherwise idle). It searches a box around home, grown by golem range on every side, for dropped items at least 5 ticks old (delay below 5 ticks means still pending). An item qualifies if the golem's inventory has room for it (or is empty) and, when carried, it matches the carried stack and fits the carry space. Nearest to the golem wins. It sets a move order at golem speed for 200 ticks, looks at the item, and picks it up when within 2 blocks (distance squared 4), taking up to carry space; plays "random.pop" at volume 0.2 on pickup. It stops when the item is gone or the path ends.

### Core 3 Harvest and core 7 Lumber
- Harvest crops (priority 2) and harvest logs (priority 2): not read in this pass (Unverified).

### Core 4 Guard, core 9 Butcher
- Guard: optional dart attack (2) if decoration `R`; attack on collide (3); target: hurt-by (1), nearest attackable (2). Numbers in section 7 of partG.
- Butcher: optional dart attack (2) if decoration `R`; attack on collide (3); target: nearest butcher (1). The nearest-butcher target chooses a living entity of a butcher-able kind, nearest first (not fully read).

### Core 5 Liquid, core 6 Essentia
- Liquid empty (1), liquid gather (2), liquid goto (3); essentia empty (1), essentia gather (2), essentia goto (3). Not read in this pass (Unverified).

### Core 8 Use
- Use item (priority 0): not read in this pass (Unverified).

### Core 10 Sorting
- Sorting place (1), sorting goto (3), home take sorting (4): not read in this pass (Unverified).

### Core 11 Fish
- Fish (2): not read in this pass (Unverified).

### Shared (all cored golems)
- Return home (6), open door (5), watch closest player within 6 blocks (7), look idle (8), avoid creeper swell (0): see partG section 7 for the creeper avoidance numbers.

### Core 10 Sorting
- Sorting goto (priority 3): runs on a delay tick while carrying an item. Target is any container (colour -1) with room, within golem range, nearest first, that already holds the carried item on a marked side (home excluded). Walks there for 200 ticks with the same 20-tick nudge when stuck.
- Sorting place (1) and home take sorting (4): same mechanics as the core 0 place/take tasks, using the sorting-target search. Numbers not read in this pass.

### Core 5 Liquid
- Liquid empty (priority 1): runs when the golem's move path is idle, it carries a non-zero fluid amount, and it is within 5 blocks of home. If the fluid matches a missing liquid, it fills the tank next to home (the home chest's facing side) with the whole carried amount, keeping the remainder. Plays "game.neutral.swim" when more than 200 mB moved, volume min(0.2, 0.2 x moved / fluid carry limit). Clears the tank when empty, marks the block updated, clears the watched item. Does not continue (single shot).
- Liquid goto (priority 3): runs on a delay tick while the tank is not full (fluid carry limit minus 1000 mB or less). For each missing liquid it finds a source block (`findPossibleLiquid`); it then picks the neighbour of that block with the nearest distance that is air-side open (no solid block at the source's side). It sets the watched item to a bucket-equivalent of the fluid, walks there for 200 ticks, nudging every 20 ticks when stuck.
- Liquid gather (priority 2): runs when a watched item is set, the golem is idle and some missing fluid can be drained from a marked fluid handler or a marked fluid block (or a marked water/lava source with metadata 0). Each action fires every 10 ticks: it drains from marked handlers up to (carry limit minus carried) into the carried fluid (swim sound when over 200 mB, volume 0.2 x moved / carry limit, pitch 1.0 with up to 0.3 random). Fluid blocks are removed when drained. With upgrade 5 it floods the connected fluid of that block (a queue of source blocks rebuilt per marked block; only valid blocks are taken). It stops when the carry limit is reached (clears the watched item), or after 20 ticks without a pickup.
- Essentia gather (2) and essentia goto (3): not read in this pass (Unverified).

### Core 6 Essentia
- Essentia empty (priority 1): runs while holding essentia and idle. It finds the nearest jar with room (`findJarWithRoom`) and only fires when the golem is within 4 blocks of it. On start it pours into a fillable jar (addToContainer), or into an essentia reservoir when its suction is above 0 and the type matches (or is unset), or into any essentia transport block on a marked side that accepts input and has suction. Each insert plays "game.neutral.swim" at volume 0.2 and updates the block. Single shot (continue is false).
- Essentia gather (priority 2) and essentia goto (priority 3): not fully read in this pass (see Unverified).

### Core 8 Use (AIUseItem)
- Use item (priority 0): runs every few ticks (a random start offset of 0-5 ticks; after each try it waits 3 x (5 - age, at least 1) ticks). It needs a carried item or no home inventory, and the golem's range is cut to a third (`range / 3`, rounded up, used as the search distance). It searches the markers for a block of matching colour whose far side is empty air; toggle 0 (inverse: block must be air or solid). It walks to the block (200-tick count, stops when within 4 blocks), then clicks it: a fake player holds the carried stack, toggle 1 means left-click (break) instead of right-click, toggle 2 sneaks. The golem's arm timer starts on click. Leftover held stack and any other inventory slots of the fake player are returned to the golem (extra items dropped at the fake player if the golem already holds one). The golem keeps the result; the task ends after one click.

## 2. Upgrades (what each changes)

Count = number of that upgrade fitted (the upgrade slot list, padded to type slots).
- Air (0): speed x (1 + 0.15 x count), see partG section 3.
- Earth (1): attack damage +1 per upgrade; carry limit + min(16, max(4, base carry)) per upgrade; items for fluid carry similarly.
- Fire (2): extra inventory slots: 6 per upgrade on inventory cores (plus the fire part on the liquid core: 1 slot per upgrade). Fire-resistant materials are not changed by it.
- Water (3): range + 4 per upgrade (partG section 3).
- Order (4): unlocks colour settings on each inventory slot (the GUI shows the colour filter button and the colour bar only when count > 0). Required for coloured markers.
- Entropy (5): ore-dictionary matching in fill/empty/home tasks, and flood (queue) mode for liquid gather. Any count above 0 turns it on.
- Options: advanced golems get one extra upgrade slot and +20% range and speed; the threat roll (advanced only, 1 in 4) picks one of 9 threat texts.

## 3. Golem GUI (`GuiGolem`, `ContainerGolem`)

- Texture `textures/gui/guigolem.png`. Container size from the GUI texture (exact width and height not read).
- Model shown on the left, looking at the mouse (not an inventory slot).
- Golem slots (only for cores with an inventory): six slots, two rows of three columns, the first column x 100, next columns +28 each; row y 16 for the top row and 47 for the second row (slot index a: x = 100 + (a / 2) x 28, y = 16 + (a % 2) x 31). Scroll is by rows of six slots; more rows than six means a scroll bar (`maxScroll` = slot count / 6 - 1).
- Core 5 (liquid): its six slots are fluid-slots (fluid container filter); the other cores use ghost slots that take one item of a copy (stack limit 1).
- Player inventory: 3 rows of 9 at x 8 + 18 x col, y 84 + 18 x row; hotbar at y 142.
- Per-slot overlay: slot background drawn at 24 x 24 from the texture (x 184, y per material, 24 pixels per material); with upgrade 4, a filter/colour button 24 x 12 (texture 72,168) sits above each slot at y - 8 offset, and a 6 x 6 colour chip at the same column +9 px.
- Button ids: 66 = scroll up (one row back), 67 = scroll down (one row forward). 50 to 57 toggle golem toggle 0 to 7 (toggle 0 is the "all of the stack" flag, others as in the AI). Ids 0 to slots-1: colour step down (wraps from -1 to 15); ids slots to 2 x slots-1: colour step up (wraps from 15 to -1 "Any color"). Each button plays "random.click" at 0.2 volume, pitch 0.8.
- Text: colour name above each slot (x = slot x + 33 centre, y = top - 6), colour `Utils.colorNames` or "Any color", drawn only with upgrade 4. Right side blurb or threat text (scale 0.5, x 80, y 22, width 110) and page indicator "current/max" at x 323, y 140 (only when a scroll exists).
- Trunk GUI: `GuiTravelingTrunk` (inventoryRows; 27 items in 3 rows of 9 per `InventoryTrunk`); its container and exact layout not read in this pass.

## 4. Bell and markers (additions to partG section 4)

- Markers are a plain list on the golem and on the bell stack; no cap is applied in the code read (unverified whether another class limits it).
- Marker data: x, y, z, dimension, clicked side, colour (-1 any, 0 to 15). Colour changes are one step per click; sneaking keeps the colour.
- Drawing: markers are not drawn in the world by the golem code read; the bell only stores them (unverified whether a renderer draws them).

## 5. Decorations

Decorations are stored as one letter per golem. The table in partG section 4 is complete for the entity effects found:
- Top hat, glasses, bow tie, fez, dart gun, armour plate, mace: effects as in partG.
- Visor: no entity effect found (looks only; unverified whether a client renderer uses it).
- Decoration models: `ModelGolemAccessories` (client, 7 methods, 214 lines, not read in this pass) draws the accessory parts on the golem; part boxes not read.

## 6. Look (golem model, `ModelGolem`)

- Texture size 128 x 128. Parts (ModelRenderer boxes, size in pixels, offset in texture):
  - Head: box x -4, y -11, z -5.5, size 8 x 9 x 8, texture 0,0, pivot (0, 0 + f2, -2).
  - Body: box x -8, y -2, z -6, size 16 x 12 x 11, texture 0,40; skirt box x -4.5, y 10, z -3, size 9 x 5 x 6, texture 0,70, inflated by 0.5.
  - Right arm: box x -12, y -2.5, z -3, size 4 x 25 x 6, texture 60,21, pivot at the body centre.
  - Left arm: same box mirrored, at x 8, texture 60,21.
  - Right leg: pivot (-4, 18 + f2, 0), box x -3.5, y -3, z -3, size 6 x 16 x 5, texture 37,0 (leg base texture 0,22).
  - Left leg: mirrored pivot (5, 18 + f2, 0), same box.
- Scale and offset: f2 is -5 for the inventory (GUI) model and 30 for the world model, so the GUI model sits higher. Inflate f1 is 0 for all parts except the skirt (0.5). Per-material scale is not in this model (renderer `RenderGolemBase` not read; unverified).
- Arm swing: while the action timer (`actionTimer`) runs, both arms swing to -2.0 + 1.5 x swing(timer, 5). With no action: arms swing on the walk cycle with amplitude 1.5 and a -0.2 base; when carrying a stack or a bucket they point forward at -1.0 radians. Left and right arms are used for leftArm/rightArm timers (amplitude 1.5, period 20).
- Walk cycle: legs swing +/-1.5 x periodic(13) x limb speed; head follows yaw and pitch, unless the golem is inactive (head pitched 0.576 rad) or booting up (head pitched to the bootup value).
- Essentia core (6): both arms angle outward by an amount that grows with carry limit (capped at 64): s = (1 - (0.5 + min(64, carry) / 128)) x 25 degrees.
- Carried item: drawn by the renderer from `getCarriedForDisplay` (not read in this pass; position unverified).
- Trunk model: not located in this pass (unverified).

## Unverified (this pass)
- Not read: home place (core 0), home take (cores 1, 8), harvest crops and logs (cores 3, 7; AIHarvestCrops 36-279, AIHarvestLogs 20-182), fish (core 11; AIFish 25-258), essentia gather and goto (core 6; `fluid/AIEssentiaGather`, `AIEssentiaGoto`), liquid gather tail (lines 200-341), `AINearestButcherTarget` numbers, `AIReturnHome`, `AIOpenDoor`, `AIWander`.
- GuiGolem texture size, slot-hover colour text placement and the exact draw of the golem model (lines 130-275); trunk GUI and container (`GuiTravelingTrunk`, `ContainerTravelingTrunk`) layout.
- Renderer `RenderGolemBase` (scale per material, carried item position); `ModelGolemAccessories` box list (decoration parts); marker cap and marker drawing; visor effect.
- Risky: the golem AI numbers for untouched tasks are missing, so a port of those cores would guess timers.
