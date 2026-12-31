# Thaumcraft 4.2.3.5 behaviour spec, part C: wands, staves, sceptres, foci, vis

Source: assets/decompiled/Thaumcraft-1.7.10-4.2.3.5 (read via java-outline / java-show). Clean-room: behaviour only.
Vis is stored in centivis (1 vis = 100 units). Display divides by 100.

## 1. Wand parts: rods and caps

### 1.1 Registration (ConfigItems)
Items (all Thaumcraft tab, stack size 64 for rod and cap, not damageable):
- WandCasting (ItemWandCasting): the wand item itself, the body that holds one rod, one cap, one focus.
- WandCap (ItemWandCap): metas 0..8, the caps.
- WandRod (ItemWandRod): metas 0..7 wand rods, 50..57 staff rods, 100 primal staff rod.
- FocusPouch (ItemFocusPouchBauble), FocusFire, FocusShock, FocusHellbat, FocusFrost, FocusTrade, FocusExcavation, FocusPortableHole, FocusPech, FocusWarding, FocusPrimal.

### 1.2 Caps (WandCap: tag, cost discount, special aspects, special discount, item, craft cost)
Cap item metas are listed in ItemWandCap.

| tag | base discount | special aspects / discount | item (meta) | craft cost | condition |
|---|---|---|---|---|---|
| iron | 1.1 | none | cap 0 | 1 | always |
| copper | 1.1 | ORDER + ENTROPY, special 1.0 | cap 3 | 2 | only if Config.foundCopperIngot |
| gold | 1.0 | none | cap 1 | 3 | always |
| silver | 1.0 | AIR + EARTH + FIRE + WATER, special 0.95 | cap 4 | 4 | only if Config.foundSilverIngot |
| thaumium | 0.9 | none | cap 2 | 6 | always |
| void | 0.8 | none | cap 7 | 9 | always |

Cap item list (creative): meta 0, 1, 3 (if copper), 4 and 5 (if silver), 2, 6, 7, 8. Metas 5, 6, 8 are inert variants (silver, thaumium, void) with their own icons: inert = the cap as a crafting-only item.
Cap texture: textures/models/wand_cap_<tag>.png. Research key: CAP_<tag>.

Discount meaning: base discount multiplies the vis cost of every aspect (see section 3). Special discount applies only to the listed aspects.

### 1.3 Wand rods (WandRod: tag, capacity in centivis, item, craft cost, optional on-update, glow)
| tag | capacity (cv) | item (meta) | craft cost | on-update | glow |
|---|---|---|---|---|---|
| wood | 25 | vanilla stick | 1 | none | no |
| greatwood | 50 | rod 0 | 3 | none | no |
| silverwood | 100 | rod 2 | 9 | none | no |
| obsidian | 75 | rod 1 | 6 | primal EARTH refill | no |
| blaze | 75 | rod 6 | 6 | primal FIRE refill | yes |
| ice | 75 | rod 3 | 6 | primal WATER refill | no |
| quartz | 75 | rod 4 | 6 | primal ORDER refill | no |
| reed | 75 | rod 5 | 6 | primal AIR refill | no |
| bone | 75 | rod 7 | 6 | primal ENTROPY refill | no |

Wand rod texture default: textures/models/wand_rod_<tag>.png. Research key: ROD_<tag>.

### 1.4 Staff rods (StaffRod extends WandRod; tag becomes "<tag>_staff"; flagged as staff)
| tag | capacity (cv) | item (meta) | craft cost | on-update |
|---|---|---|---|---|
| greatwood | 125 | rod 50 | 8 | none |
| silverwood | 250 | rod 52 | 24 | none |
| obsidian | 175 | rod 51 | 14 | primal EARTH |
| blaze | 175 | rod 56 | 14 | primal FIRE (glowing) |
| ice | 175 | rod 53 | 14 | primal WATER |
| quartz | 175 | rod 54 | 14 | primal ORDER |
| reed | 175 | rod 55 | 14 | primal AIR |
| bone | 175 | rod 57 | 14 | primal ENTROPY |
| primal | 250 | rod 100 | 32 | all six primals (rune-marked: setRunes true) |

Staff rod texture: wand_rod_<tag>.png (the base tag, not the "_staff" tag). Staff research key: ROD_<tag>_staff.
Staff item icons are separate (staff_rod_<tag>, staff_rod_primal).

### 1.5 Primal refill rods (WandRodPrimalOnUpdate, run each player tick while the wand is held)
- Single-aspect rods (obsidian, blaze, ice, quartz, reed, bone and their staff versions): every 200 ticks (player age % 200 == 0), if the stored vis of that aspect is below one tenth of the wand's max, add 1 centivis of that aspect (doit = true).
- Primal staff (no aspect): every 50 ticks, collect all six primal aspects (AIR, EARTH, FIRE, WATER, ORDER, ENTROPY) whose stored vis is below one tenth of max, and add 1 centivis of one chosen at random.
- Rates: single-aspect rod gives 1 cv per 10 s (0.1 cv/s); primal staff gives 1 cv per 2.5 s (0.4 cv/s) spread over whichever primals are low. Both stop once the stored vis reaches a tenth of max.
Non-primal rods have no on-update.

### 1.6 Name, tooltip, glow, model
Name and tooltip logic is in ItemWandCasting (section 2). Rod glow: blaze rods and blaze staves glow (use the enchant-style glint on the item). Staff rods with runes (primal) draw rune marks in the wand model (ModelWand.drawRune). Rod and cap are drawn as separate model parts (ModelWand: Rod, Focus, Cap, CapBottom).

## 2. Wand (ItemWandCasting)
Items: stack size 1, max vis from rod capacity plus cap bonus (getMaxVis). Filled in full section after reading the remaining parts.

### 2.1 Wand item (ItemWandCasting, class-level)
- Stack size 1, not damageable, rarity uncommon, creative tab Thaumcraft. Uses the "bow" use-animation (EnumAction.bow). Hold-to-use: the use duration is set by the item's use-duration method (see 2.4).
- Stored state is NBT on the stack: "rod" (rod tag string), "cap" (cap tag), an optional focus item, "sceptre" (byte 1 marks a sceptre), per-primal vis keys (aspect tag -> centivis int), and the transient "IIUX/IIUY/IIUZ" object-in-use position.
- Staff: the rod is a StaffRod. Setting a staff rod also adds an attack-damage attribute modifier of +6 to the stack (weapon use). Wands with plain rods get no modifier.
- Sceptre: the wand with the sceptre flag (creative meta 128 on the wand item). Sceptres hold 150 per cent of rod capacity instead of 100, and take an extra -0.1 cost modifier (see 3).
- Max vis = rod capacity * 100 (wand) or rod capacity * 150 (sceptre), in centivis. Vis per aspect is capped at that max.
- Primal aspects only: adding or storing a non-primal aspect is refused (returns 0).

### 2.2 Creative items
- Wand, basic: rod wood, cap iron (meta 0), empty of focus, filled to full max for all six primals + the primal ones are stored as max.
- Wand, gold cap + greatwood rod (meta 9), full.
- Wand, thaumium cap + silverwood rod (meta 54), full.
- Sceptre: thaumium cap + silverwood rod, flagged sceptre, full.
- Creative list adds only those four stacks.

### 2.3 Name and tooltip
- Display name is a template "item.Wand.name" with three placeholders: %CAP (cap tag localised by "item.Wand.<cap>.cap"), %ROD (rod tag without "_staff" localised by "item.Wand.<rod>.rod"), %OBJ (staff / sceptre / wand object word).
- Tooltip, first line: capacity text (item.capacity.text, gold) = max vis / 100 (whole vis), plus a parenthesised average consumption percent when the stack has vis data (no shift). Without shift: one line listing each stored primal as "amount" joined by " | " in its aspect colour. With shift held: one line per stored primal aspect with "x amount, (consumption % vis cost)" and, if a focus is set, the focus cost per aspect.
- If a focus is fitted: a green bold italic line with the focus name. With shift, the focus's own tooltip info is appended.
- Consumption percent shown = that aspect's cost modifier * 100 (see section 3).

### 2.4 Use and triggers (right click, hold)
- Item right-click on a block (onItemUseFirst, runs before the block): this order:
  1. If the block implements IWandable, it gets the click first (returns -1 to pass on, 0 handled-fail, 1 handled-success).
  2. Else if its tile entity implements IWandable, same.
  3. Else a registered trigger for block+meta (WandTriggerRegistry) runs. Triggers are in WandManager (section 4).
  4. Wooden-device meta 2 / cosmetic meta 2 (warded-stone rules, owner check if the config says so) is picked up with its block as an item. Arcane door is removed and gives back the arcane door item (the upper or lower half is removed too). Both need the owner when warded stone is on.
- Air right-click (no IWandable block hit): if a focus is fitted and the wand is not on cooldown, the cooldown is set to the focus's activation cooldown, and focus right-click runs. A focus that returns a stack ends the action with that stack.
- Holding right-click: if the object in use is IWandable (position stored on the stack), its wand-tick runs and the animation becomes WAVE. Otherwise the focus's using-tick runs (again gated by cooldown, which is refreshed).
- Releasing: the object in use gets its stopped-using call and the animation clears; otherwise the focus's stopped-using call. Object-in-use is always cleared.

### 2.5 Vis cost model (ItemWandCasting.getConsumptionModifier)
Start from the cap:
- base = cap's base discount, unless the aspect is in the cap's special list, then the cap's special discount.
- Subtract the player's total vis discount for that aspect (WandManager.getTotalVisDiscount: see section 4.2).
- If a focus is fitted and not crafting: subtract focus frugal level / 10 (frugal is a focus upgrade, section 6).
- Sceptre: subtract 0.1.
- Result is clamped to at least 0.1 (10 per cent).
Use: amount cost = (int)(base cost * modifier). Consumption check: the stored vis of each aspect must cover the modified cost. Crafting use (consumeAllVisCrafting, consumeVisFromInventory) skips the focus frugal term and uses (raw cost * 100) per aspect.
Cost per use for a single aspect: consume(amount) stores vis - (int)(amount * modifier). Failing check returns false and nothing is taken.

### 2.6 Recipe
Assembling recipe lives in ConfigRecipes (section 5). Not yet read.

## 3. Vis drawn from aura nodes, recharge pedestal
Not read in this part (no node-drain or pedestal code was opened). Unverified: draw rate, range, permanent node damage, research that raises it, pedestal refill rate.

## 4. Wand triggers (WandManager, IWandTriggerManager)
Each trigger takes a wand with at least the listed vis and a block; it runs when the wand clicks that block (section 2.4 step 3). Mapping from block to trigger is in the trigger registry (registration site not located; unverified which exact block/meta each entry binds).
| trigger | structure needed | cost (raw centivis per aspect, before wand modifier) | effect |
|---|---|---|---|
| crucible | a metal device block (meta 0) under a cauldron-type block | none (no vis check) | replaces the block with the crucible device, plays "thaumcraft:wand" |
| thaumatorium | metal device meta 9 above and meta 0 below (or shifted one down, meta 9 below and meta 0 under) | FIRE 15, ORDER 30, WATER 30 | sets bottom to thaumatorium (meta 10) and top (meta 11), facing = clicked side, sparkles |
| infusion altar | 3x3x3 blueprint: stone device meta 2 on the middle-top, cosmetic solid meta 6 and 7 corners, pedestal at centre top, empty air elsewhere | FIRE, EARTH, ORDER, AIR, ENTROPY, WATER 25 each | replaces with infusion pillars (orientation codes 2..8) and the matrix (active) |
| node jar | 3x4 blueprint of slab-wood walls, glass and one node (INode, not a jar) | FIRE, EARTH, ORDER, AIR, ENTROPY, WATER 70 each | the node becomes a node jar keeping aspects, type, id; modifiers may change (75 per cent chance, pale / fading path, bright cleared) |
| arcane furnace | 3x3 blueprint: nether brick, cobble and fence/fire placement, iron block centre, fence found exactly once | FIRE 50, EARTH 50 | replaces the 3x3 with the arcane furnace device parts |
| thaumonomicon | wand has no focus | none | removes the clicked block, drops the thaumonomicon item |
| eldritch oculus | eldritch altar with 4 eyes, closed, a dark node above, maze check passes | all six primals 100 each | opens the altar, replaces the block above with an eldritch portal |

## 5. Assembling recipe
Not read (ConfigRecipes wand section not opened). Unverified.

## 6. Foci
Focus items (ItemFocusBasic base): one focus per wand, shown as the focus name in the tooltip. Focus has its own vis cost (AspectList: cost1 = per use, cost2 = per tick when channelled), cooldown (ticks, set on the wand via WandManager.setCooldown before the action), animation (CHARGE, WAVE, or none), a colour, and a possible-upgrade table by rank (getPossibleUpgradesByRank). Vis cost is applied through the wand's consumption modifier (section 2.5).

Focus upgrade types (FocusUpgradeType, id order by registration):
| upgrade | aspects that define it | effect |
|---|---|---|
| potency | WEAPON 1 | +1 focus potency (also +1 when the staff has runes) |
| frugal | HUNGER 1 | -0.1 cost modifier per level |
| treasure | GREED 1 | treasure level (extra drops) |
| enlarge | TRAVEL 1 | larger area (projectile area / radius +2 per level for shock orbs) |
| alchemists fire | ENERGY 1 + SLIME 1 | fire: fire on target / ember flames |
| alchemists frost | COLD 1 + TRAP 1 | frost: extra frost level |
| architect | CRAFT 1 | architect (block placement shape mode) |
| extend | EXCHANGE 1 | extends reach |
| silk touch | GREED 1 | silk touch on harvest |

Fire focus (ItemFocusFire): base cost FIRE 10 (per tick channel), beam cost FIRE 10 + ORDER 3 (firebeam upgrade), ball cost FIRE 66 + ENTROPY 33 (fireball upgrade). Cooldown 0 base, 1000 ticks with fireball. Fireball fires an explosive orb (on fire if alchemists fire). Beam channel uses a fire-loop sound (thaumcraft:fireloop, 0.33 volume, pitch 2.0), spawns embers; scatter spread value 15.0 base, 0.25 with firebeam (units of the ember entity, not verified as degrees). Rank-1 upgrade choices: frugal, potency. Colour 15028484.

Frost focus (ItemFocusFrost): base cost WATER 5 + FIRE 2 + ENTROPY 2; scatter (scattershot) WATER 20 + FIRE 2 + ENTROPY 2 + AIR 5; boulder (iceboulder) WATER 20 + FIRE 2 + ENTROPY 2 + EARTH 5. Cooldown 200 ticks, 500 with scattershot or iceboulder. Shard projectile: scatter spawns frost shards with size 8.0, boulder and base spawn size 1.0. Sound thaumcraft:ice (0.4 volume). Rank-1 choices: frugal, potency, alchemists frost. Colour 5204428.

Shock focus (ItemFocusShock): base cost AIR 25; chain (chainlightning) AIR 40 + WATER 10; ground (earthshock) AIR 75 + EARTH 25. Cooldown 250 base, 500 chain, 1000 earthshock. Earthshock spawns a shock orb (area + enlarge * 2), sound thaumcraft:zap (1.0 volume). Chain: melee-range lightning hit; damage 4 base, 6 with chainlightning, plus potency. Colour 10466239.

Hellbat focus (ItemFocusHellbat): base cost FIRE 200 + ENTROPY 100 + AIR 100; bombs (batbombs) FIRE 100 + ENTROPY 200 + AIR 100; devil bats (devilbats) FIRE 100 + ENTROPY 100 + AIR 100 + EARTH 100. Cooldown 1000 ticks. Spawns a fire bat at the targeted living entity (not player on a non-op server). Sound thaumcraft:ice (0.2) on spawn, thaumcraft:wandfail (0.1) on failure. Upgrades: batbombs, devilbats, vampirebats (HUNGER + LIFE). Rank-1 choices: frugal, potency. Colour 14431746.

Excavation, Trade, Primal, Warding, Portable Hole and Pech are in 6.2. Not read (unverified): the focus pouch (ItemFocusPouch), focus radial selection UI, projectile entity behaviour (common/entities/projectile), the focal manipulator (tile, container, GUI, costs, xp).

### 6.1 Changing foci (WandManager.changeFocus)
- Foci are gathered from baubles slots (the focus pouch in the four bauble slots), from the main inventory (36 slots), and from pouches in the inventory. Keyed by the focus's sorting helper string (each focus returns its own prefix + the base sort), so the list is sorted by name.
- Next focus: the given key, else the next higher key, else wrap to the first key. The chosen focus is moved from its slot (or fetched out of the pouch) to the wand; the wand's old focus goes back to a pouch (if there is room) or to inventory.
- Plays "thaumcraft:cameraticks" (0.3 volume) on change. Passing "REMOVE" detaches the focus only.

### 6.2 Remaining foci (key numbers)
- Equal Trade (ItemFocusTrade): cost ENTROPY 5 + EARTH 5 + ORDER 5 per trade. Architect upgrade changes how the trade targets blocks (block-shape mode). Cooldown and projectile: not read.
- Excavation (ItemFocusExcavation): base cost EARTH 15 per use. Dowsing upgrade (MINE 1) changes cost to FIRE 2 + ORDER 2 (secondary cost). Silk touch uses a separate cost2 list. Beam drawn with a "beamCont" effect, colour 409606. Breaks blocks using hardness vs vis (block hardness must be covered by consumed vis).
- Primal (ItemFocusPrimal): cooldown 500 ticks; fires a primal orb (EntityPrimalOrb, seeker when upgraded); sound thaumcraft:ice (0.3). Upgrades: frugal per rank, seeker (SENSES 1 + MIND 1) at rank 3. Colour 10854849. Vis cost set in getVisCost (list not fully read).
- Warding (ItemFocusWarding): cost EARTH 25 + ORDER 25 + WATER 10. Places ward blocks on right-click. Upgrades: rank 2 offers architect; enlarge requires architect applied first (canApplyUpgrade). Max area = 3 + enlarge level. Colour 16771535.
- Portable Hole (ItemFocusPortableHole): cost ENTROPY 10 + AIR 10. Creates a portable hole on side hits (cases 0..5 are the six facings). Upgrades offered at every rank 1-5: frugal, enlarge, extend (extend adds depth). Colour 594985.
- Pech (ItemFocusPech): cost EARTH 10 + ENTROPY 10 + WATER 10; nightshade upgrade (LIFE 1 + POISON 1 + MAGIC 1) switches to costAll (the all-six list, not read). Cooldown 250. Fires a blast using potency and extend levels. Sound thaumcraft:ice (0.4). Colour 2267460. Rank 1: frugal, potency; rank 2 adds extend; rank 5 adds nightshade.
- Architect (FocusUpgradeType.architect): when applied to Warding, Trade, Portable Hole or any focus using IArchitect, the wand supplies a block shape for placement (ItemWandCasting.getArchitectBlocks, showAxis). Exact shape table not read (unverified).

## 7. Unclear / unverified (for the port)
- Trigger-to-block registration (which block+meta binds to which WandManager create function) and the crucible's exact block target.
- Use duration of the wand (func_77626_a) and the wand's per-tick consumption for channelled foci.
- Rates and ranges for aura draw, pedestal refill, node damage (section 3).
- Assembling recipe (section 5).
- Focal manipulator, focus pouch, projectile entities, radial choice UI.
