# Thaumcraft 4 outline, part K2: HUD, research table, container screens

Continues planning/mods/thaumcraft_4.partK1.md (its sections 3 and 4 were short stubs). Sources: `ClientTickEventsFML` (renderTick 276-315, renderSanityHud 318-385, renderCastingWandHud 388-517, renderRunicArmorBar 520-559, renderHoverHUD 562-625, renderWandTradeHud 628-675, renderAspectsInGui 677-754), `RenderEventHandler` (blockHighlight 159-241, startScan 383-439, showScannedBlocks 441-487), `REHNotifyHandler` (15-194), `UtilsFX` (drawTexturedQuad 540-550), `GuiResearchTable` (67-84, 96-262, 264-409, 411-564, 566-617, 738-764, 856-896), `ContainerResearchTable` (18-37), `GuiArcaneWorkbench` (36-111).

## 1. HUD (client/lib)

### Sheets and shared drawing
- Main HUD sheet: `textures/gui/hud.png`, 256 x 256. Every "hud" quad below uses it unless marked "particle sheet".
- Particle sheet (`ParticleEngine.particleTexture`, vanilla particles sheet, size not checked, unverified): runic shield icons, hover harness bar and icon, notice sparkle, vis orbs.
- Aspect tag back: `textures/aspects/_back.png`, 64 x 64. Unknown aspect: `textures/aspects/_unknown.png`.
- `UtilsFX.drawTexturedQuad(x, y, u, v, w, h, z)`: a quad at screen pixel (x, y), size w x h, source rectangle (u, v, w, h) in texels, UV scale 1/256 (assumes a 256 sheet).
- Each HUD pass saves and restores GL state, sets an ortho projection of the scaled screen (near 1000, far 3000), translates z by -2000 (above the world), disables depth write and enables blend (770, 771).
- renderTick order: the hover harness, the runic shield bar, then the held-item HUD. The block runs only when the player is not null, the game has focus and the GUI is not hidden. Container-screen aspect tags are drawn in the same tick (see below).
- Held-item HUD, chosen from the main-hand stack each frame: `ItemWandCasting` draws the vis dial; `ItemSanityChecker` draws the warp panel.

### Wand vis dial (ItemWandCasting in main hand)
- Config `general` / `wand_dial_bottom` (default false). When true the dial origin is y = screen height - 32 (bottom-left); when false the origin is the top-left corner.
- Dial face: sheet u0 v0, 64 x 64 at scale 0.5, so 32 x 32 px at the origin. Dial centre = origin + (16, 16).
- Per aspect in `getAllVis` order, index i = 0, 1, 2 ...:
  - Rotation about the centre: -15 + 24 * i degrees, plus 90 degrees when not dialBottom.
  - Move to local (0, -32), scale 0.5. One local unit = 0.5 screen px; the slot sits 16 px from the centre.
  - `max` = `getMaxVis`. Bar length `loc = int(30 * amount / max)` local units (max 15 px). Divide by zero when max is 0 (unverified whether a wand reports 0).
  - Socket: sheet u72 v0, 16 x 42 at local (-8, -3).
  - Vis bar: aspect colour, alpha 0.8, sheet u104 v0, 8 x loc at local (-4, 35 - loc) (bottom edge at local 35).
  - Focus cost marker: when the focus's vis cost for this aspect is > 0, sheet u136 v0, 8 x 8 at local (-4, -8). It sets sh = 8, moving the change arrow down by 8 local.
  - Change arrow, compared with the cached value (`oldvals`, refreshed every 1000 ms from `getAllVis`): cached > current gives sheet u128 v0, 8 x 8 at local (-4, -8 - sh) (drain); cached < current gives u120 v0 at the same place (gain). Nothing when equal.
  - Sneaking (shift held) adds text: `amount / 100` (integer division), white 0xFFFFFF, at local (-32, -4) rotated -90 degrees. When the focus costs this aspect, `cost * consumptionModifier / 100` (format `#######.##`, two decimals) at local (8, -4), rotated -90 degrees.
- Focus item: 16 x 16 via RenderItem at translate (16 - 24, 16 - 24) = (-8, -8) from the origin, so its centre sits on the origin (screen top-left corner unless dialBottom), not on the dial centre (see oddities).
- Cooldown: when `WandManager.getCooldown(player)` > 0, the value with one decimal (`#######.#`) plus "s", white, scale 0.5, centred horizontally on the origin, after the focus item.
- Trade focus (`ItemFocusTrade`) with a picked block: the picked block replaces the focus icon, 16 x 16 at (-8, -8) from the centre, plus the count of matching inventory stacks at scale 0.5 at (16 - width/2, 24) with a 1 px black outline, then white text.

### Thaumometer (scan of ore blocks)
- `startScan(player, x, y, z, time, range)` fills a 17 x 17 x 17 array (offset 8) for the cube of half-width `range` around (x, y, z). Values: -1 nothing, -10 lava (drawn colour 0xFF5A01), -5 water (drawn colour 0x3CD4FC), 0 or more = an ore (ore dictionary name contains "ORE" upper case) with its vis size from `ScanManager` (0 when no tags; both lookups failing leaves 0).
- `showScannedBlocks` draws the array: ores as the node sprite `TileNodeRenderer.nodetex` with frame `time / 50 % 32` and size `value / 7.0`; water and lava as block outlines (`drawSpecialBlockoverlay`).
- Fade: `dif = scanCount - now` ms. Alpha 1.0; alpha = dif / 1500 while dif < 1500 (fade in); alpha = 1 - (dif - 4750) / 5 when dif > 4750 (fade out, see oddities). Distance factor 1 - (x*x + y*y + z*z) / 64 is multiplied in.
- Caller of `startScan` (the thaumometer item) not read; unverified.

### Aspect tags over the looked-at block (blockHighlight)
- `blockTags` holds (x, y, z, AspectList, facing ordinal), set elsewhere (unverified). Drawn only when the crosshair block is that block. Anchor = block centre pushed half a block along the facing. Brightness 220. `tagscale` grows toward 0.5 at 0.031 - tagscale / 10 per frame.
- With goggles in the helmet slot (armour index 3) whose `showIngamePopups` is true, an `IAspectContainer` tile with aspects gets its tag group 0.4 above the block when the space above is air, otherwise on the block face; `TileWandPedestal` adds 0.6. Growth cap 0.3. Shares `tagscale` with the blockTags pass.
- A note block or sensor shows "Note: n" 1 block above the block, and sends a note packet every 5 ticks.
- Architect tools (`IArchitect`, not a focus) draw their overlay; the event is cancelled when handled.

### Aspect tags over items in container screens (renderAspectsInGui, hold Shift)
- Active when the open screen is a `GuiContainer` and `Config.showTags` XOR "Shift held" is true (`Config.showTags` default false; config key name unverified). Shift held with showTags false shows tags; Shift not held with showTags true shows tags. Not while the mouse is grabbed.
- For the slot under the mouse with an item: the item must be in the player's scanned set ("@" + hash or "#" + hash, `ScanManager.generateItemHash`). Tags = object tags plus bonus tags.
- Row origin: x = mouseX + 17 + index * 18, y = mouseY - 26 (mouseY + 7 - 33), index over the tags sorted by amount. Offset -8 on each axis, and -16 on each axis when `Thaumcraft.instance.aspectShift` is set.
- Back plate `_back.png` at (x - 2, y - 2), scaled 1.25, full-quad helper. Known aspect: `UtilsFX.drawTag` with its amount. Undiscovered aspect: `_unknown.png` in the same place.

### Warp panel (renderSanityHud, sanity checker in main hand)
- Frame: sheet u152 v0, 20 x 76 at (1, 1), then the overlay frame u176 v0, 20 x 76 at (1, 1). Total warp >= 100 adds u216 v0, 20 x 16 at (1, 1).
- Total `tw`, permanent `p`, sticky `s`, temporary `t`. If tw > 100: `mod = 100 / tw` and tw clamps to 100.
- Empty gap: `gap = int((100 - tw) / 100 * 48)`. Fill sizes: `wt = int(t / 100 * 48 * mod)`, `ws = int(s / 100 * 48 * mod)`.
- Temporary fill (only t > 0): pink (1, 0.5, 1), sheet u200 v gap, 8 px wide, at (7, 21 + gap), height `wt + gap`.
- Sticky fill (only s > 0): (0.75, 0, 0.75), sheet u200 v (wt + gap), 8 px wide, at (7, 21 + wt + gap), height `wt + ws + gap`.
- Permanent fill (only p > 0): (0.5, 0, 0.5), sheet u200 v (wt + ws + gap), 8 px wide, at (7, 21 + wt + ws + gap), height 48 fixed.
- The bar spans screen y 21 to 69.

### Runic shield bar (renderRunicArmorBar)
- Drawn when not creative, the runic charge > 0 and the runic info entry exists.
- Anchor: x = screen width / 2 - 91, y = screen height - 39.
- `fill = current / total` (total = runic info [0], current = charge). Icons drawn for every a with a < fill * 10.
- Per icon a: particle sheet u160 v16, 9 x 9 at (a * 8, 0). Glow: particle sheet u (a * 16), v 96, 16 x 16 at scale 0.5 (8 x 8 px at (a * 8, 0)), colour (1, 0.75, 0.24) with alpha `sin(age / 4 + a) * 0.4 + 0.6`.

### Hover harness HUD (armour slot index 2 holds `ItemHoverHarness`)
- Energy bar: fuel = (short) energy of the jar in NBT key `jar` (`ItemJarFilled`, aspect energy). `level = round(fuel / 64 * 48)` px. Fill: particle sheet u224 v (48 - level), 8 px wide, at (6, height / 2 + 24 - level), colour (0, 1, 0.75).
- Frame: particle sheet u240 v0, 10 x 56, at (5, height / 2 - 28), white.
- Hover icon (NBT byte `hover` == 1): particle sheet u = 16 * ((ms % 700) / 50) (14 frames), v 32, 16 x 16 at (2, height / 2 - 43), alpha 0.66.
- Item icon: the armour stack's icon, 16 x 16 at (2, height / 2 - 43), tinted by colour pass 0.

### Notices (REHNotifyHandler, text toasts top-right)
- Config `general` / `notification_delay` (default 5000 ms) and `notification_max` (default 15). Entries come from `PlayerNotifications.addNotification`: warp messages, research complete (green "§a"), aspect discovery ("§6"), aspect pool gain, golem bell, unknown-object scan. Only the first `notification_max` entries draw.
- Line i: text at scale 0.5, right edge at width - 10 px (x = width - textWidth/2 - 10), y = height - i * 8 + shift, shift -8 easing to -8 * alpha while expiring. Colour: alpha / 2 in the top byte over 0x00FFFF.
- Newest line fade in: alpha = 255 - (created - now) / (delay / 4) * 240 while created > now. Fade out when expire < now + delay: alpha = 255 - (now + delay - expire) / delay * 240.
- Optional image (256 px) drawn at scale 1/32 (8 x 8 px) at (width - 9, y - 6), tinted with alpha / 511.
- Sparkle on the newest line while it appears: particle sheet u = 16 * ((age + i * 3) % 16), v 80, 16 x 16, scaled by the grow factor.

### Aspect gain flight (REHNotifyHandler.renderAspectHUD)
- Each flight is a quadratic Bezier from (startX * width, startY * height) to (width, -8) with control point (width * (0.25 + startX), height * startY). `t = (now - created) / (expire - created)`.
- Aspect image 256 px at scale 0.075 * alpha (about 19 px at full), colour tint, alpha `alpha * 0.66`. Alpha ramps up for t < 0.3, down after t > 0.66.
- While any flight is visible, `textures/items/thaumonomicon.png` (256 px at scale 1/16 = 16 px) is drawn at (width - 16, 0) at the peak alpha.

## 2. GuiResearchTable (ContainerResearchTable, window 255 x 255)

- Constructor: window 255 x 255. Ink slot is container slot 0 (`IScribeTools`) at (14, 10); research note slot is 1 (`ItemResearchNotes`) at (70, 10). Player inventory: 3 rows of 9 at x = 48 + col * 18, y = 175 + row * 18; hotbar at x = 48 + col * 18, y = 233 (from `bindPlayerInventory`, the window bottom extends below 255 for the hotbar; unverified against the 255 window, see oddities).
- The aspect list uses flags RESEARCHER1, RESEARCHER2, RESEARCHDUPE from completed research.

### Frame and buttons (sheet `textures/gui/guiresearchtable2.png`)
- Main frame: u0 v0, 255 x 167 at (0, 0).
- Bottom strip: u0 v166, 184 x 88 at (40, 167). Covers the lower part to y 255.
- Page forward (page < lastPage): u208 v208, 24 x 8 at (51, 121). Page back (page > 0): u184 v208, 24 x 8 at (27, 121).
- Combine button: drawn when select1 and select2 are both set. Normal: u184 v184, 32 x 16 at (35, 139), with an orb at (43, 139). While the combine cooldown runs (butcount2 >= now) the same button gets an extra overlay at u184 v168.
- Duplicate icon (RESEARCHDUPE and a complete note): u232 v200, 24 x 24 at (37, 5). Hovering (37..61, 5..29) shows the copy plate u184 v224, 48 x 16 at (100, 21), title "tc.research.copy" at (100, 12), and the note's tags with `copies` added, drawn at x = 148 + n * 16, y = 21.

### Aspect list (paged, drawAspects at (10, 40))
- Source: the player's discovered aspects, sorted by amount. Page size 5; page p skips 5p entries. Shows at most 25 aspects.
- Cell n (0..24): column = n / 5 (x += 16 each), row = n % 5 (y += 16 each). So the list is 5 columns by 5 rows of 16 px cells, a 80 x 80 box at window (10, 40).
- Faded (alpha 0.33) when neither the player's amount nor the note's bonus amount is > 0. Tag blend 771.
- `lastPage = (count - 20) / 5`. Forward arrow shown when page < lastPage, back arrow when page > 0 (paging buttons are clicks at these arrows; the click code is not read).
- Tooltip on hover of a cell: name and localized description, at (mouseX, mouseY - 8), colour index 11. With RESEARCHER1 and a non-primal aspect, two `_back.png` plates are drawn at (mouse + 6) and (mouse + 24) (scale 1.25) with the two component tags at (mouse + 26, +8) and (mouse + 8, +8).

### Select slots (aspect pickers)
- Slot 1 tag drawn at window (13, 139), 16 x 16, when chosen (no number). Slot 2 at (71, 139).
- Drop target for a dragged aspect: 32 x 32 centred on (20, 146) for slot 1 and on (79, 146) for slot 2 (the test is -16 <= dx < 16 and -16 <= dy < 16 around that point, so the target is larger than the drawn 16 px tag). Dropping onto a cell that already shows the same aspect fills the first empty select slot.
- A chosen slot is cleared when the player has no pool for that aspect and no bonus amount.
- Dragging: a press inside the list (80 x 80) picks the aspect at that cell (16 x 16 hit area); a 16 x 16 orb (`drawOrb`, colour of the aspect) follows at mouse - 8 while the button is down.

### Combining area (the note's hex grid)
- Parchment: `textures/misc/parchment3.png`, 150 x 150 at window (94, 8). Hex centre origin = window (169, 83) (the parchment centre).
- Hex pixel conversion: `HexUtils.Pixel` <-> `Hex` with size 9 px (exact axial formula in HexUtils, not read; unverified). A mouse position relative to (169, 83) gives the hex under the cursor via `toHex(9)`.
- Per hex in `note.hexes`:
  - Type 1 (placed or fixed): an orb of 16 x 16 centred on the hex (drawn at hex + (161, 75), i.e. top-left (-8, -8) from the centre).
  - Other types, while the note is not complete: `textures/gui/hex1.png` 16 x 16 centred, alpha 0.25, brightness 240. The hex under the cursor also gets `hex2.png` 16 x 16 additive (blend 770, 1), alpha 1.0.
  - Aspect not yet discovered: `_unknown.png` 16 x 16 at (hex + (161, 75)), black, alpha 0.5.
  - Otherwise type 1 or highlighted: the aspect tag, blend 771, alpha 1.0.
  - Type 2: the aspect tag greyed (black and white flag), alpha 0.66.
- Lines: between two hexes of type >= 1 whose aspects are both discovered and where one aspect is a component of the other (6 neighbours, depth-first). Drawn centre to centre, width 3, colour (0, 0.6, 0.8), alpha 0.3 + 0.3 * sin(...) + 0.3 (pulsing), additive blend.
- Drop onto a hex with type 0 (empty): sends the place packet (hex q, r, aspect), plays the combine and write sounds, and ends the drag.
- Runes (random decoration): one candidate every 250 ms at a random point within +-60 px of the centre; if the hex is free, a rune with lifetime 15000 + random 0..9999 ms, sprite `textures/misc/script.png`, cell rune 0..15 (rotated 90 degrees for rune < 16), 10 x 10 at the hex centre, black, alpha 0.66 * ramp (fade in to 0.25 progress, hold, fade out after 0.5).

### Read-outs
- No ink: when the note exists and slot 0 is empty or its damage is at max, the tooltip "tile.researchtable.noink.0" / "tile.researchtable.noink.1" is drawn at (window 157 - half the wider line, 84), colour index 11.
- Parchment and hexes are drawn only when slot 1 holds a note with a key; otherwise the rune list is cleared.

## 3. Container screens table

Window sizes and slot positions are given where read; "unread" means not checked in this part.

| Screen | Window | Slots (x, y) in order | Gauges | Buttons | Sheet |
|---|---|---|---|---|---|
| Research table (GuiResearchTable) | 255 x 255 (Section 2) | ink 0 (14, 10); note 1 (70, 10); player inv 9-35 at (48 + c*18, 175 + r*18); hotbar at (48 + c*18, 233) | none | page arrows, combine, copy | guiresearchtable2.png |
| Arcane workbench (GuiArcaneWorkbench) | full-size texture (field_146999_f / field_147000_g, values in constructor unread) | container slots unread | six aspect cost tags at aspectLocs (72, 21), (24, 43), (24, 102), (72, 124), (120, 102), (120, 43), each drawn at (x - 8, y - 8), amount = cost (scaled by wand consumption modifier); alpha 1.0 when wand vis covers it, else pulses about 0.5 (0.5 + 0.2 sin - 0.2); "Insufficient vis" text (colour 15625838) at (168, 46), scale 0.5, when the wand lacks vis; recipe output icon drawn at (160, 64) grey (0.33) when the wand cannot cover the cost | none | gui_arcaneworkbench.png, full texture at (window origin) |

The other screens (arcane worktable container, alchemical furnace, thaumatorium, focal manipulator, deconstruction table, arcane bore, focus pouch, hand mirror, hover harness, magic box, pech, spa, travelling trunk, golem) are NOT read in this part. Next step: for each, run `make java-outline` to find `Container<X>` and `Gui<X>`, then read its constructor (slots) and its background draw method (gauges, buttons, sheet name).

### Read in this pass (container constructor slots, background draw)

- Arcane bore (GuiArcaneBore, window 176 x 141, sheet gui_arcanebore.png, background full-size at window origin). Slots: focus excavation (ItemFocusExcavation only) at (26, 18); pickaxe (ItemPickaxe only) at (74, 18); player inventory via bindPlayerInventory (standard 48-based layout, unverified here). Overlay: when slot 1's durability is spent (damage + 1 >= max), sheet u184 v0, 16 x 16 at (74, 18). Read-out text at (112, 8), scale 0.5: "Width: 1 + (area + maxRadius) * 2", "Speed: +speed" at +10 px, "Other properties:" at +24 px, then lines from y 34 step 9 px in this order when true: "Native Clusters" (colour 12632256; elemental pickaxe in slot 1 or dowsing upgrade on focus), "Fortune n" (15648330; fortune > 0), "Silk Touch" (8421631; silk touch enchant on slot 1 or silktouch upgrade on focus).
- Hand mirror (GuiHandMirror, sheet guihandmirror.png, background only drawn; window size set in the constructor, unread). One input slot at (80, 24) on the mirror's inventory. Player inventory via bindPlayerInventory.
- Magic box (GuiMagicBox, sheet field_147017_u): window height = box rows * 18 + 54 (field_147000_g = i + 54, i = rows-based value, unread). Background: top 71 px at u0 v0 full width, then 96 px at window y 71 from u0 v126 (the player-inventory block). Box slots via bindBoxInventory (unread).
- Thaumatorium (GuiThaumatorium, sheet gui_thaumatorium.png, window size unread). Slots: input 0 at (48, 16); player inventory 3 rows at (8 + c * 18, 84 + r * 18); hotbar at (8 + c * 18, 142). Controls: recipe-page up at (128, 16) and down at (128, 24), 16 x 8 each (sheet u176/u192, v16/v24; enabled or greyed); aspect scroll left at (32, 40) and right at (136, 40), 8 x 16 (sheet u176/u192 v32, u184/u200 v32), shown only when the recipe has more than 6 aspects. Recipe icon 24 x 24 at (88, 16) sheet u176 v56, pulsing alpha 0.6 + 0.4 sin(age / 5) + 0.4. Recipe match highlight 48 x 48 at (104, 8) sheet u176 v96 (hover over (112, 16) 16 x 16, or when the recipe hash is in the done list). Count "n/max" at (136, 33) scale 0.5 when max recipes > 1.
- Alchemy furnace (GuiAlchemyFurnace, sheet gui_alchemyfurnace.png, window size unread). Slots: aspect-holding input 0 at (80, 8) (SlotLimitedHasAspects); output 1 at (80, 48); player inventory 3 rows at (8 + c * 18, 84 + r * 18); hotbar at (8 + c * 18, 142). Gauges: fuel flame sheet u176 v(20 - h), 16 x h at (80, 46 - h) with h = burn remaining scaled to 20 px (drawn only while burning); progress arrow sheet u216 v(46 - h), 9 x h at (106, 59 - h), h scaled to 46 px; contents bar sheet u200 v(48 - h), 8 x h at (61, 60 - h), h scaled to 48 px (fills bottom-up); tube frame sheet u232 v0, 10 x 55 at (60, 8).
- Focal manipulator (GuiFocalManipulator, window 192 x 233, sheet gui_wandtable.png). Slots: focus (ItemFocusBasic only) at (88, 60); player inventory 3 rows at (16 + c * 18, 151 + r * 18); hotbar at (16 + c * 18, 209). Gauges and parts: rank marker sheet u200 v16, 16 x 16 at (108, 59); upgrade choice cells sheet u200 v0, 16 x 16 at (48 + a * 16, 104) (highlight for the selected one); cost bar sheet u8 v240, 96 x 8 at (48, 88) when the table is empty and the player has the xp; aspect stack bar sheet u112 + offset v240, 8 px tall, at (48, 88), each aspect's segment = amount / size * 96 px, colour = aspect colour, alpha 0.9, with sparkles; xp cost text at (125, 64) (colour 16151160 when short, else 10092429); aspect name and amount list, scale 0.5, at (49, 68 - n * 2.5) with 10 px rows, amount at x 48 (value / 100, two decimals). Sparkles every 10 to 210 ticks (500 + random when no aspects).

### Still unread (for the next part)
- Arcane worktable container (ContainerArcaneWorkbench) slots, alchemy furnace window size, thaumatorium and hand mirror window sizes, magic box slots, deconstruction table, focus pouch, hover harness container, pech, spa, travelling trunk, golem (ContainerGolem extends ContainerGhostSlots). Window sizes for these were not in the constructor grep.

## Oddities and bugs (for the port)

- The focus icon is centred on the screen origin (corner), not the dial centre (renderCastingWandHud 498-500). Port: centre it on (16, 16) unless the original's intent is the corner. Unverified in game.
- Thaumometer fade-out divides by 5 (`(dif - 4750) / 5`), not by the span the fade intends, so the scan vanishes within 5 ms after 4750 ms. Port: fade over 250 ms.
- Distance factor goes negative beyond radius 8 (x*x + y*y + z*z > 64), so the far corners of the scan cube are never drawn.
- `tagscale` is a static shared by the block-tag pass (cap 0.5) and the goggle pass (cap 0.3). Port: one value per source.
- Temporary and sticky warp fills use `wt + gap` and `wt + ws + gap` as heights, so each overlaps the next by `gap`; the permanent fill is hard-coded to 48. Port: height = segment length, keep the same pixel geometry.
- The back plate in renderAspectsInGui uses `drawTexturedQuadFull`; its quad size was not confirmed (unverified).
- Runic bar: u = a * 16 on the particle sheet passes 256 for large a (a is at most about 10, so u stays below 256; harmless).
- Research table: the window is 255 x 255 but the hotbar row sits at y 233 + 18 = 251, inside the window; the note slot is at y 10 with the 24 px copy icon at y 5 (overlap by design).
- Thaumometer caller, the `blockTags` setter, `drawTagsOnContainer`, HexUtils axial formula, and the `showTags` config key are unverified.
