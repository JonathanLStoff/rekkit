# Rekkit Classic Bug & Quirk Policy (All 45 Mods)

User-approved decisions on whether classic Minecraft 1.2.5 / 1.4.7 mod bugs, exploits, and quirks should be **Fixed** or **Left like the original**. Every porting agent, spec writer, and parity check MUST follow this file.

## Universal Rules (All 45 Mods)
1. **Crashes, chunk/save corruption, desyncs, memory leaks & item duplication exploits:** ALWAYS **FIX**. Never preserve crashes, world corruption, NBT wipes, chunk-border stalls, or item dupes.
2. **Anti-crash safety caps on uncapped classic mechanics:** Keep classic high-speed/stacking quirks authentic, but ALWAYS enforce an internal recursion/tick/entity/velocity guard so they can never freeze or crash the game.
3. **EMC Max-Yield Divisor Rule (EE2 + Cross-Mod):** For every item obtainable by breaking down or processing a parent item (via crafting OR any mod machine — IC2 Macerator/Extractor/Compressor, RP2 Alloy Furnace, Factorization, Xeno's Reliquary Tome of Alkahestry, etc.), derive/cap the sub-item's EMC using the **highest yield** across all loaded recipes:
   `EMC(sub_item) <= floor(sum(EMC(inputs)) / max_yield)`
   *(Example: if Blaze Rod = 20 and Macerator yields 5 Blaze Powder, Blaze Powder = 4.)* Guarantees zero infinite EMC loops across all mods.

---

## Core Tech & Magic Mods

### 1. RustPower 2 (`rustpower_2` -> RustPower 2)
- **Crashes & dupes** (Frame chunk corruption/tile-entity crash, Project Table / Canvas Bag / Deployer / Tube / Alloy Furnace dupes): **FIX ALL**.
- **1-tick Timer / rapid redstone loops:** **LEAVE UNCAPPED** like original, **with crash/infinite-recursion protection** so rapid loops cannot crash the game.

### 2. BuildRust (`buildrust` -> BuildRust)
- **Pipe item spilling onto the ground when chests fill up:** **LEAVE LIKE ORIGINAL** (classic BC mechanic rewarding gates, void/obsidian/iron pipes).
- **Combustion Engine overheating explosions & Conductive Pipe power-loop explosions:** **LEAVE LIKE ORIGINAL** (classic BC hazard).
- **Quarry & Pipe chunk-boundary desyncs/stalls:** **FIX** (prevent chunk-border stalls, lost power, and dropped pipe items).

### 3. InrustrialCraft 2 (`inrustrialcraft_2` -> InrustrialCraft 2)
- **Macerating 26.4.1 ores (2026-12-30):** The shared macerator table (`crates/rekkit_core/src/eu/recipes.json`) also takes raw iron, raw gold, raw copper and the deepslate iron, gold and copper ores, each giving 2 dust like the ore block. The original knows only ore blocks, but in 26.4.1 an ore mined without Silk Touch drops its raw metal, so without these rows ore doubling could not be reached in normal play. Fortune drops multiply as they do for every vanilla use of raw metal.
- **Wrench & pickaxe machine removal:** **FIX standard Wrench to 100% lossless** (remove ~20% break RNG); **KEEP** pickaxe breaking machines into basic Machine Blocks.
- **Overvoltage machine explosions, cable melting & bare-wire electrocution:** **LEAVE LIKE ORIGINAL** (classic IC2 voltage/cable hazards).
- **E-Net / Nuclear Reactor chunk-unload desyncs & Trade-O-Mat / Wrench / Quantum Armor dupes:** **FIX ALL**.

### 4. Equivalent Rust 2 (`equivalent_rust_2` -> Equivalent Rust 2)
- **RM Furnace shift-click, Transmutation Table lag, Alchemy Bag + Black Hole Band dupes:** **FIX ALL**.
- **Cross-mod infinite EMC loops** (Blaze Rod -> IC2 Macerator 5x Blaze Powder, Bone -> 5x Bone Meal, ore doubling, etc.): **FIX VIA UNIVERSAL MAX-YIELD DIVISOR RULE** (`EMC(sub) = floor(parent_emc / max_yield)`).
- **Classic OP power quirks** (DM/RM Furnace 50%/100% ore doubling, Solar Flower Mk3 scaling, Watch of Flowing Time pedestal stacking): **LEAVE LIKE ORIGINAL**, **with a tick-rate safety cap** so stacked Watches cannot crash the game.

### 5. ComputerCraft (`computercraft` -> ComputerRust)
- **Turtle fuel requirement:** **FREE TURTLE MOVEMENT** like 1.2.5 Tekkit Classic (no coal/lava fuel required to move).
- **Infinite Lua loops (`while true do`):** **FIX** — enforce Lua yield timeout so bad scripts terminate cleanly without freezing the server/game.

### 6. Applied Energistics (`applied_energistics` -> Applied Rustistics)
- **Network channel style:** **LEAVE LIKE ORIGINAL AE1** (unlimited devices per cable, no AE2 channels).
- **Power-loss item eating & recursive Crafting CPU deadlocks:** **FIX ALL**.

### 7. RustyRails (`rustyrails` -> RustyRails)
- **Hot dry Steam Boiler explosions:** **LEAVE LIKE ORIGINAL** (classic RustyRails hazard when water runs dry/re-enters hot boiler).
- **Invisible residual-heat `hidden` air blocks breaking nearby farms/multiblocks/microblocks:** **FIX** (do not block placement or break neighboring builds).

### 8. Thermal Expansion (`thermal_expansion` -> Thermal Rustpansion)
- **Energy Conduit (5%) & Energy Tesseract (25%) power transmission losses:** **FIX / REMOVE** (0% transmission loss like modern Thermal Expansion).

### 9. Forestry, Extra Bees & Thaumic Bees (`forestry` -> Forustry, `extra_bees` -> Ferris Bees, `thaumic_bees` -> ThaumRust Bees)
- **Ignoble Princess mortality (dying out after ~100 generations):** **LEAVE LIKE ORIGINAL**.
- **Apiary / Alveary pipe-extraction bee voiding/duping:** **FIX ALL**.

### 10. Nether Ores (`nether_ores` -> Rusty Nether Ores)
- **Exploding ores & Pigman aggro (including Quarries):** **LEAVE LIKE ORIGINAL**.
- **Silk Touch triggering explosions:** **FIX** — Silk Touch mining safely avoids ore explosions.

### 11. Power Converters (`power_converters` -> Power Conrustors)
- **EU <-> MJ <-> RF <-> Steam conversion rounding loops & EU packet vaporization:** **FIX ALL** — enforce strict conservation and add a **small conversion tax (5-10% loss)** so power-conversion loops can never generate free energy and high-tier EU never vaporizes/bypasses limits.

### 12. Factorization (`factorization` -> Rustorization)
- **Wrath Lamp invisible `wrath_air` light blocks breaking nearby multiblocks, farms, pipes & RedPower covers:** **FIX** (Wrath Lamp lighting must never block placement or break neighboring blocks/covers/multiblocks).
- **Mirror/stamping dupes & Router TPS lag:** **FIX**.

### 13. XyCraft (`xycraft` -> XyRust)
- **XyCraft Soil vertical stacking (mega-speed crops) & XyCraft Water infinite adjacent machine water source:** **LEAVE BOTH LIKE ORIGINAL** (iconic XyCraft quirks).
- **Multiblock Tank restart liquid loss & client render bugs:** **FIX**.

### 14. IC2 Addons (`advanced_rustchines`, `compact_solars`, `ic2_nuclear_control`, `charge_pads`, `charging_rustbench`, `gravitation_suite`)
- **Advanced Machines rotary heat/speed reset on chunk unload & output slot dupe:** **FIX**.
- **Compact Solars generating EU at night under transparent blocks:** **FIX** (enforce true sky/daylight check).
- **IC2 Nuclear Control Industrial Alarm sound sticking after breaking:** **FIX** (stop audio immediately on block break/unload).
- **Charge Pads / Charging Bench / Gravitation Suite power/inventory dupes & desyncs:** **FIX**.

---

## Magic & Dimension Mods

### 15. Thaumcraft 3 (`thaumcraft_3` -> ThaumRust 3)
- **Aura Node Vis depletion:** **FIX (slow regen)** — depleted Aura Nodes regenerate back toward their base cap **very slowly** so areas are never permanently dead.
- **Flux storms, Wisps & failed-research item loss:** **LEAVE LIKE ORIGINAL** (authentic TC3 risk/reward).
- **Golem pathfinding / stuck-entity bugs & XP dupes:** **FIX**.
- **ThaumRust golem look (decided by the user, 2026-12-30):** our own model instead of the original's: Minecraft's copper golem without its stalk and nose, slimmed towards the iron golem, 64x64 sheets, empty eyes. The core shows as a coloured crystal on the chest (no other heads, arms or legs), the marker colour as a cloth tab, an advanced golem has a caged crystal (no brain in a jar), the wood golem is greatwood. The golem items draw this model, not a sprite.

### 16. Mystcraft (`mystcraft` -> Mystic Rust)
- **Age Instability (decay blocks, meteors, explosions, poison) & rich Dense-Ore worlds:** **LEAVE LIKE ORIGINAL**.
- **Malformed-book save corruption & infinite chunk-load loops:** **FIX**.

### 17. Soul Shards (`soul_shards` -> Oxidized Shards)
- **Classic 1.4.7 Tier 5 Soul Cages** (ignore light level & player distance, redstone toggle, 200 souls from breaking vanilla spawners, anvil-combining shards): **LEAVE LIKE ORIGINAL**, **with an entity-cap crash guard** so an unattended cage cannot crash the game.

### 18. Xeno's Reliquary (`xenos_reliquary` -> Oxidized Reliquary)
- **Lilypad of Fertility stacking & Tome of Alkahestry item multiplication:** **LEAVE BOTH LIKE ORIGINAL**, with:
  - a tick-rate safety cap on stacked Lilypads so they cannot lag-crash the game, and
  - the **Universal EMC Max-Yield Divisor Rule** applied to Tome recipes so they cannot create infinite EE2 EMC loops.

### 19. Twilight Forest (`twilight_forest` -> Twilight Forust) & Equivalent Exchange 3 (`equivalent_exchange_3` -> Equivalent Rust 3)
- **Twilight Forest boss-progression bypass via Portal Gun / teleporters:** **LEAVE LIKE ORIGINAL** (allow Portal Gun / teleporter bypasses).
- **EE3 Minium Stone transmutation recipe desync:** **FIX** (transmutations stay synced across sessions without client/server restarts).

---

## Gadgets, Carts, Forcefields & Utility Mods

### 20. Portal Gun (`portal_gun` -> Portal Rust) & Gravity Gun (`gravity_gun` -> GravRust Gun)
- **Carrying Mob Spawners & full chests/machines, shooting portals at the Moon, picking up mobs/entities:** **LEAVE LIKE ORIGINAL**.
- **Tile-entity NBT wiping & carried Mob Spawners resetting to Pig spawners:** **FIX ALL** (preserve full NBT & spawner entity type cleanly).

### 21. Modular Powersuits (`modular_powersuits` -> Modular RustSuits)
- **Lethal overheat damage & strong upgrades (Jetpack + Glider, Power Fist, Armor):** **LEAVE LIKE ORIGINAL**.
- **Dimension-change / death power desync & chunk-crashing max flight velocity:** **FIX** (sync power cleanly and cap extreme flight velocity to a safe chunk-load ceiling).

### 22. Steve's Carts 2 (`steves_carts_2` -> Ferris Carts 2)
- **Multi-hour real-time Cart Assembler build times & cart power:** **LEAVE LIKE ORIGINAL**.
- **Cart Assembler dupes & unchecked drill/tree-farm ground-item floods:** **FIX** (fix dupes and add safe ground-item backpressure/cap).

### 23. MFFS (`mffs` -> MRFS / Modular Rust Forcefield)
- **Force Manipulator tile-entity dupes:** **FIX**.
- **Force Fields overwriting/destroying blocks:** **FIX** — prevent Force Fields from destroying unbreakable or protected blocks (still blocks players/mobs/projectiles normally).

### 24. Chunk Loaders, Logistics & Remaining Utility Mods
Applies to: `enderstorage`, `chickenchunks`, `dimensional_anchors`, `extra_rustpipes`, `tubestuff`, `wireless_redstone_cbe`, `iron_chests`, `balkons_weaponmod`, `misc_peripherals`, `ccrustsensors`, `omnitools`, `oxidized_pressure_plates`, `extrabiomes_xl`.
- **Bugs, dupes & leaks to FIX:** Tubestuff auto-crafting tool-preservation glitch, EnderStorage cross-dimension concurrent-access crashes, ChickenChunks memory leaks & region corruption, Iron Chests/OmniTools/MiscPeripherals/ccSensors dupes & crashes.
- **Authentic mechanics to LEAVE LIKE ORIGINAL:** EnderStorage public-until-diamond-locked color frequencies, free ChickenChunks chunk loaders (and Dimensional Anchors default config), classic Wireless Redstone / Balkon's WeaponMod / Obsidian Pressure Plates / ExtraBiomesXL behavior.

### 24a. Balkon's WeaponMod (`balkons_weaponmod`) Decisions
- **Config table name:** `weaponmod`.
- **Dynamite in creative:** Does not consume a stick in creative; in survival, consumes from the held stack first (falling back to the first matching stack).
- **Second dynamite stack while one is lit:** Light the second stack (keep per-stack fuse state).
- **Blowgun tap under 3 ticks:** Keep the dart (no accidental dart loss on short tap).
- **Warhammer 30-second smash cooldown:** Count as `600` ticks and persist across disconnect/rejoin.
- **Musket slot change after loading:** Preserve loaded state on the musket item when switching hotbar slots.
- **Worn ingredients in recipes:** Allow worn/damaged musket, knife, and flint & steel in crafting recipes.
- **Dispenser facing up/down:** Support all 6 facing directions (including up and down), not sideways-only.
- **Spear recipes vs vanilla 26.4.1 spears:** Keep the original spear grid. The mod's five spears take the same grid as vanilla's spears and win (recipes sort by path, then namespace), so with the mod on vanilla's wooden, iron, golden and diamond spears cannot be crafted, and its stone spear only from blackstone or cobbled deepslate.
- **Cannon yaw:** The cannon keeps its rider's yaw + 180, as the original does; the seat is mirrored so the rider sits where he did. A cannon put down starts with its barrel raised (pitch -20).
- **Thrown weapons:** `can-throw-spear` and `can-throw-knife` switch between throwing and blocking at once, without a reload. A weapon stuck in a block is gone after 200 ticks, as the original.
- **Warhammer rest:** The 600-tick rest after a smash is kept on the player as the game time it ends; it survives leaving, rejoining and death. Creative: no wear, but the smash and the rest apply.
- **Flail:** One ball per player, never saved: after a rejoin the flail shows whole. A ball's hit never adds the push of the weapon in the main hand. Creative throws cost no wear. A flail on its last point of durability breaks on the throw without sending a ball (one use fewer than the original: 26.4.1 refuses an item at full damage, so the last use cannot be kept).
- **Worn-out weapons:** The highest wear the game stores is max damage minus one; a weapon at that wear breaks on its next use, and scenarios test worn-out weapons there.
- **Guns:** The loaded state lives on the stack only. The shot is made first, then one round is taken (a refused shot costs nothing). Guns fire under water (the original has no rule against it).
- **Dynamite:** The first click lights the stack, the second throws one. A fuse is out after more than 2 ticks off the player's inventory and after a relog, restart or death; a lit stack split in two shares one fuse. A refused throw costs nothing.
- **Cannon drops:** A cannon broken while loading or loaded always gives back its ball and gunpowder (the original rolls each).
- **Cannon ball:** Never hits its shooter; its blast spares the shooter and the cannon they ride.

### 25. Not Enough Items (`not_enough_items` -> Not Enough Rust / NER)
- **Feature scope:** Full classic NEI — Recipe (`R`) & Usage (`U`) lookup, custom mod machine recipe tabs (Alloy Furnace, Blulectric Alloy Furnace, IC2 Macerator/Extractor/Compressor/Recycler, BuildRust Refinery/Assembly Table, EE2/EMC values, etc. via shared `rekkit_core` recipe registry), search bar, item list panel, `?` crafting-grid overlay/fill, plus **Recipe / Utility / Cheat mode toggle**.
- **Cheat Mode default (MANDATORY):** **Cheat Mode MUST be OFF by default** (start in **Recipe Mode** where left-click shows Recipe and right-click shows Uses) and easily toggled off/on in NEI options so players never accidentally click the panel and spawn items.
- **Classic bugs to FIX:** Server permission bypasses on Cheat/Utility buttons (strict OP/creative check), Shift+`?` crafting-grid item dupes, and item-subset/search crash bugs.

### 26. Blood Magic (`blood_rust`) Decisions
- **Bound armour, uncovered damage (2026-12-30):** Fall, magic, fire and void hits wear no bound armour and cost no LP in the port. The original very likely charges them, but the amounts are decided by the old loader's armour code, which is not in the decompiled tree; they are added only when a source shows them. A set missing a piece absorbs nothing, takes no wear and costs no LP.
- **Lightning (2026-12-30):** The mod's lightning (spells, rituals, summoning, forge, imperfect stone) is real lightning: it hurts, sets fire and destroys loose items, as in the original.
- **Dead spell casts (Teleport and Watery Grave in all four modes, Lightning Bolt ranged and melee):** The original's owner check is inverted, so a bound crystal pays LP and nothing happens. Fix: the casts fire. The LP charge before and after the cast stays as in the original.
- **Sigils on the Blood Altar:** The original puts a water, lava, fluid or idle void sigil into the altar's slot on a plain click. Keep: the altar takes them. A void sigil first drains LP from a filled output buffer, then goes in. A full altar ignores the click, as for every other held item; only an empty hand takes the item out. Off-hand clicks on the altar do nothing (no item loss or duplication).
- **Ritual Dismantler, protection:** The original breaks stones with no permission check. Fix: works only on a master stone and checks `may_change` before each stone; a refused stone stays. It costs no LP and the master stone stays, as in the original.
- **Ritual Dismantler, layouts:** If several rituals match, the largest layout wins. A turned ritual that was never activated also loses all its stones (the original leaves some behind).
- **Ritual Dismantler, returned stones:** One stone back per stone removed, into the inventory, dropped at the feet when full (no item loss).
- **Ritual Dismantler and dusk Ritual Diviner recipes:** Accept only the plain diviner; a dusk or dawn diviner is refused, so a higher tier is not lost by accident.
- **Creative Sacrificial Knife at 2 HP or less:** The original leaves a living player at 0 health. Fix: the player dies, as with the plain knife. In creative mode it costs no health.
- **Creative Sacrificial Knife with incense:** Keep: does nothing while the player holds incense.
- **Sacrificial knives and Dagger of Sacrifice, fake players:** Refused before any health is taken (the original takes 2 HP from a fake player first).
- **Boost effect:** The original gives players a flat step height of 1.0. The port adds 0.4 per level to the normal step height, for mobs too. Walking speed goes to every direction, and there is no flying push.
- **Caps:** The original's demon village grid has no cap. Fix: 4096 cells, on top of the configured limit. Meteor radius is capped at 32 whatever the config says (the largest default is 18), and at most 256 spell projectiles fly in one dimension; a cast over that does nothing.
- **Meteors and demon villages in protected areas:** Blocks the ritual owner may not change stay (`may_change` on every block).
- **Teleposer blacklist:** An `id:meta` entry covers every state of the named block, because old metas are separate block ids today. The original's `*` never matched; it now covers all states too.
- **Mimic block:** Keep: leaves air when it ends. It only ever replaces air, so giving a stored block back would duplicate it.
- **Spectral container:** Never holds a block that has a block entity, and has blast resistance 100 (the original sets none), so the held block is not lost.
- **Incense in creative:** The original spends the incense. The port does not.
- **Bound tools' area break:** The original gives no experience. The port gives it.
- **Wind omega height:** A height below 0 counts as 0 and above 255 as 255.
- **Wind push:** A target standing exactly on the caster is pushed as from 0.25 blocks away, and no push sets a motion above 10 on any axis (the original divides by zero there).
- **Demon chest:** The chest calls its demon every 10 ticks for up to 30 seconds, until it comes.

### 27. Additional Pipes (`extra_rustpipes`) Decisions
- **Frequency:** One whole number, 0 at first, never below 0, no upper cap. Keep. [from code]
- **Kinds and worlds:** Item, liquid and power teleport pipes never mix, and only reach pipes in their own dimension. Keep. [from code]
- **Owner:** Empty (public) until the first player right-clicks the pipe, then that player's name for good, ignoring case. Pipes link only to the same owner; single player ignores the owner. Keep. [from code]
- **Unloaded stations:** A teleport pipe in an unloaded chunk is no destination. Nothing is sent into unloaded chunks. [from code]
- **Item teleport with no receiver:** The item goes back the way it came; never deleted. Same if the drawn receiver has no transport pipe beside it that takes the item. [from code]
- **Liquid teleport with no receiver:** The pipe takes nothing (answers 0 mB) and stores nothing, so no liquid is lost. [from code]
- **Power teleport loss:** 0 over any distance. The original's loss setting is never read. This replaces the "Teleport Pipe energy loss over distance" words in section 24. [from code + spec 3.3; replacing section 24 is my decision]
- **Power teleport share:** MJ is split evenly over the receivers with a conductive pipe that asks, then over those pipes. Fix: the original hands every pipe the whole share, which makes MJ from nothing. [from code + spec 3.3]
- **Teleport loops:** A liquid or MJ request that comes back into the same teleport pipe during one pass stops there. [from code]
- **Distribution pipe:** 1 stack a side at first; a number never goes below 0, and six zeros go back to six ones. Wooden pipes and BuildRust engines are no destination. [from code]
- **Advanced wooden pipe filter:** 9 slots that hold pictures of items, not real items, so none is lost. Matches by item. [from code + spec 3.5]
- **Advanced wooden pipe power:** 1 MJ an item, holds 64 MJ, unused MJ is gone each tick. Keep. [from code]
- **Advanced insertion pipe:** What the inventories beside it have no room for travels on. [from code]
- **Redstone waterproof pipe:** Fix: the original flickers below a full middle; the signal follows the level only. [from spec 3.8 + code]
- **Broken pipe:** Items inside a transport pipe drop. [from code]
- **Teleport Tether:** 3x3 chunks for as long as it stands, free, no fuel, no cap per player. Keep. [from code; "no cap" is my decision]

The other lane's one report (additional-pipes-b4-fix.json) held no policy decisions, only scenario verdicts.

### 28. ICBM (`rustbm`) Decisions
- **Radar station screen (2026-12-30):** The screen shows only missiles, players, EMP towers and radar stations in range, as the original; the port showed every creature and block entity. The `ICBMRadar` computer peripheral reports missiles in flight inside the alarm radius and EMP towers and radar stations within 500 blocks.
- **Recipes on dusts no mod makes:** The antimatter bullet, antimatter explosives and red matter explosives recipes load only while a mod fills their dust tag (`c:dusts/antimatter`, `c:dusts/strange_matter`). Without such a mod they have no recipe, as in a pack without Atomic Science.
- **Sonic explosives:** Take `#c:ingots/bronze` in place of bronze plates, because no Rekkit mod makes bronze plates and sonic and hypersonic explosives could not be crafted in any pack.
- **Contagious mutants:** The contagious blast does turn mobs into mutants; the original lost them.
- **Red matter:** Skips empty shells instead of working through them.
- **Loaded chunks:** A missile in flight keeps 3x3 chunks loaded, not 5x5.
- **Ballistic missile flight cap:** A ballistic missile ends after 20000 ticks in flight (crash safety cap on an uncapped classic mechanic).
- **Cruise launcher battery:** Gives its energy at the battery's own IC2 rate.
- **Radar screen:** Draws at most 200 dots (crash safety cap).
- **Banned missiles:** A banned missile above kind 12 also gives the protected message.
- **Rail gun rider:** Gets a normal dismount, not the 3-block hop.

### 29. Charging Bench (`charging_rustbench`) Decisions
- **Wrench:** The wrench always yields the bench (10 durability; an electric wrench without charge does nothing). Its 17 slots' items drop with their charge untouched; the bench's own buffer is not kept, as the original.
- **Source slot:** A source battery fills the buffer at its own rate, not capped to the tier's input limit (100 EU in the first tick on a Mk1).
- **Stacks:** A stack of more than one electric item is never drained (its items share one charge value and energy would be lost).
- **New bench:** Until its first tick a bench asks for no energy and hands packets back, so it cannot blow up before its limits are set. With a redstone signal every packet is handed back.
- **Pistons:** Benches cannot be pushed.

### 30. Forestry (`forestry`) and CC Sensors (`ccrustsensors`) Decisions
- **Bronze tools in an anvil (forestry):** Iron does not repair the bronze pickaxe and shovel; the original names no repair item, so they are repaired only by combining two of them.
- **Loose multiblock parts (forestry):** A click on a farm block or alveary part that is not part of a formed structure places the held block; only a formed structure opens its screen. A sneaking click with an empty hand opens no screen.
- **Channels (ccrustsensors):** A sensor or controller removed without its block being broken by a player (`/fill`, an explosion) frees its channel at the next tick.
