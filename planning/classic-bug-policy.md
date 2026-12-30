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

### 14. IC2 Addons (`advanced_machines`, `compact_solars`, `ic2_nuclear_control`, `charge_pads`, `charging_bench`, `gravitation_suite`)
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
Applies to: `enderstorage`, `chickenchunks`, `dimensional_anchors`, `additional_pipes`, `tubestuff`, `wireless_redstone_cbe`, `iron_chests`, `balkons_weaponmod`, `misc_peripherals`, `ccsensors`, `omnitools`, `oxidized_pressure_plates`, `extrabiomes_xl`.
- **Bugs, dupes & leaks to FIX:** Tubestuff auto-crafting tool-preservation glitch, EnderStorage cross-dimension concurrent-access crashes, ChickenChunks memory leaks & region corruption, Iron Chests/OmniTools/MiscPeripherals/ccSensors dupes & crashes.
- **Authentic mechanics to LEAVE LIKE ORIGINAL:** Additional Pipes Teleport Pipe energy loss over distance, EnderStorage public-until-diamond-locked color frequencies, free ChickenChunks chunk loaders (and Dimensional Anchors default config), classic Wireless Redstone / Balkon's WeaponMod / Obsidian Pressure Plates / ExtraBiomesXL behavior.

### 24a. Balkon's WeaponMod (`balkons_weaponmod`) Decisions
- **Config table name:** `weaponmod`.
- **Dynamite in creative:** Does not consume a stick in creative; in survival, consumes from the held stack first (falling back to the first matching stack).
- **Second dynamite stack while one is lit:** Light the second stack (keep per-stack fuse state).
- **Blowgun tap under 3 ticks:** Keep the dart (no accidental dart loss on short tap).
- **Warhammer 30-second smash cooldown:** Count as `600` ticks and persist across disconnect/rejoin.
- **Musket slot change after loading:** Preserve loaded state on the musket item when switching hotbar slots.
- **Worn ingredients in recipes:** Allow worn/damaged musket, knife, and flint & steel in crafting recipes.
- **Dispenser facing up/down:** Support all 6 facing directions (including up and down), not sideways-only.

### 25. Not Enough Items (`not_enough_items` -> Not Enough Rust / NER)
- **Feature scope:** Full classic NEI — Recipe (`R`) & Usage (`U`) lookup, custom mod machine recipe tabs (Alloy Furnace, Blulectric Alloy Furnace, IC2 Macerator/Extractor/Compressor/Recycler, BuildRust Refinery/Assembly Table, EE2/EMC values, etc. via shared `rekkit_core` recipe registry), search bar, item list panel, `?` crafting-grid overlay/fill, plus **Recipe / Utility / Cheat mode toggle**.
- **Cheat Mode default (MANDATORY):** **Cheat Mode MUST be OFF by default** (start in **Recipe Mode** where left-click shows Recipe and right-click shows Uses) and easily toggled off/on in NEI options so players never accidentally click the panel and spawn items.
- **Classic bugs to FIX:** Server permission bypasses on Cheat/Utility buttons (strict OP/creative check), Shift+`?` crafting-grid item dupes, and item-subset/search crash bugs.
