---
name: mod-spec
description: Template and rules for planning/mods/<id>.md (an outline of the original) and the per-block contract files the porting agents write. Use when writing a new mod's outline, gap-checking one, filling a block's or item's contract, or writing the rekkit_core outline.
---

# mod-spec

The spec is an **outline**: a map of the original that tells each porting agent what exists, what it must do and where in the Java to look. It is not a rewrite of the Java: the agents porting a block read its Java themselves (`make java-show`), after the outline. Existing specs (`planning/mods/redpower_2.md`, …) set the section order.

## Sections

1. **Overview & Version Target**: every version of the mod in our packs (version, pack, Minecraft version, archive under `assets/<pack>/`), the decompiled folder of each (`assets/decompiled/<archive>/`), and the original's **authors and licence**.
2. **Systems**: one short subsection per system (power network, microblocks, tubes, a VM…): what it does in a few sentences, its key numbers where they are easy to find, and the classes that hold it (`TileSolarPanel`, `BluePowerConductor`).
3. **Machines / devices**: per block: one or two lines on what it does, and its class.
4. **Tools, armor, items**: per item: one line, and its class.
5. **World generation & resources**: what generates, and the class.
6. **Complete registry**: tables of every block and item with the Rekkit id `<id>:<name>` and the original's id:meta.
7. **Recipes**: where they are registered (class and method); list the machine recipe types (`"<id>:<machine>"`).
8. **Hazards**: explosions, meltdowns, radiation, griefing, one line each.
9. **Hooks needed**: table of Horizon API level → entrypoint → feature (see horizon-hooks skill).
10. **Uses from rekkit_core**: the core types this mod relies on, and anything core lacks.
11. **Open questions**.

## Rules

- Decompile every version (`make decompile JAR=<archive>`, the client build when there is one) and read in pieces: `make java-outline DIR=assets/decompiled/<archive> ARGS=--classes` for the map, `GREP=<name>` for one class, `make java-show ... MEMBER=<Class#method>` for a method. Never a whole class, and each method once: the map pass reads only the class outline and the registry; each part's writer reads its part's methods once and writes everything from them.
- Name the class (and method, where it matters) for everything, so a porting agent can go straight to it.
- 1.2.5 and 1.4.7 mods use numeric block/item ids and damage values: record the original id:meta next to each registry row.
- **Several versions: merge, newer wins.** When a mod ships in more than one pack (RedPower 2.0pr5b2 in Tekkit 1.2.5 and 2.0pr6 in Direwolf20 1.4.7), the port is the union of every version: each block, item, recipe and system any version has. Where versions share a feature, the newest version's behaviour, numbers and art win (both have the alarm: the 1.4.7 alarm). A feature only an older version has stays, as that version made it (1.2.5's microblocks stay even if 1.4.7 dropped them). Tag each registry row and system with the version it comes from (`[2.0pr6]`), and add a **Versions** table: feature → versions that have it → version used. One merged mod, never one per version.
- **Uses from rekkit_core**: something belongs in the core when another ported or queued mod needs it too (name those mods); the conductor files each lack with `make core-need`.

## Outline file and contracts

End step 1 with `planning/mods/<id>.features.json`, the outline the conductor makes issues from (`make fleet-features MOD=<id>`): every block, item and subsystem, and for each block and item its **attributes**, the things a player must find it doing (`"generates power in daylight"`, `"stores energy"`, `"opens a 3x3 crafting GUI"`, `"reads voltage on right-click"`). Every attribute is a blocker until a scenario tests it.

The test-smith writes each block's, item's, entity's and multiblock's **contract file**, `planning/mods/<id>.contract/<name>.json`, from the Java before anyone builds it (step 2; the agent that builds it never writes or edits its tests): what the original is, so a port that only places, opens a stock grid and drops cannot pass. One file per block or item, so parallel agents never edit the same file; its fields are merged over the outline's entry. `make contract-check MOD=<id>` (and `check-mods COMPLETE=1`) compares the port's models and textures with it pixel for pixel and fails on any untested attribute; the live harness checks its GUI, shape and scenarios. Outline, then contract fields, shown merged:

```json
{
  "blocks": [{
    "id": "alloy_furnace", "name": "Alloy Furnace", "java": "BlockAppliance meta 0",
    "shape": "full",
    "facing": "horizontal",
    "faces": {"top": "eloraam/base/base1.png#19", "front": "eloraam/base/base1.png#17",
              "side": "eloraam/base/base1.png#16", "bottom": "eloraam/base/base1.png#16"},
    "gui": {"size": [176, 166], "title": "Alloy Furnace",
            "slots": [[48, 17], [66, 17], [84, 17], [48, 35], [66, 35], [84, 35], [48, 53], [66, 53], [84, 53], [17, 42], [141, 35]]},
    "energy": null,
    "attributes": ["L3: smelts alloys from a 3x3 input with solid fuel", "L5: keeps its items and progress when its chunk reloads",
                   "L6: takes inputs from the top and fuel from the front"]
  }, {
    "id": "and_gate", "name": "AND Gate", "java": "BlockLogic meta 1 (RenderLogic)",
    "shape": [0, 0, 0, 16, 2, 16], "facing": "horizontal",
    "faces": {"top": "eloraam/logic/logic1.png#2", "side": "eloraam/logic/logic1.png#0"}, "gui": null,
    "attributes": ["L4: outputs redstone only when both inputs are on"]
  }],
  "items": [{"id": "voltmeter", "name": "Voltmeter", "java": "ItemVoltmeter",
             "sprite": "eloraam/base/items1.png#24", "max_stack": 1, "durability": null,
             "use": "right-click a blutricity block: chat 'Reading %.2fV %.2fA (%.2fW)'"}],
  "features": [{"id": "blutricity_grid", "name": "Blutricity power network", "spec": "3.5"}],
  "scenarios": [{"name": "solar panel charges in daylight", "for": ["solar_panel", "voltmeter"], "level": 3,
                 "covers": ["generates power in daylight", "stores energy"], "steps": [
    {"command": "time set noon"}, {"setblock": [0, 0, 0, "redpower_2:solar_panel"]}, {"wait": 200},
    {"use": "redpower_2:voltmeter", "on": [0, 0, 0]},
    {"expect_message": "Reading (?!0\\.00V)\\d+\\.\\d\\dV"}]}]
}
```

In a contract file, `scenarios` is a list like the one above (its `for` defaults to the file's block or item). Every block needs `shape`, `facing`, `faces` and `gui`; every item `sprite` and `max_stack`; every attribute a scenario whose `covers` names it. Where to find each in the original:

- **shape**: `"full"`, or the outline of its default state as `/setblock` places it, `[x1, y1, z1, x2, y2, z2]` in pixels (0-16), from `setBlockBounds` (a gate or plate `[0,0,0,16,2,16]`, a wire, a panel). Plants: `"cross"`.
- **facing**: `"horizontal"` or `"all"` when it turns to the player as placed (`onBlockPlacedBy` storing a direction), `"none"` otherwise.
- **faces**: the sprite on each face as placed facing north: `top`, `bottom`, `front` (north), `back`, `left`, `right`, `side` (every side not named), `all`; from `getBlockTextureFromSideAndMetadata`/`getBlockTexture` and the block's texture file. A sprite is `"<sheet path in the archive>#<index>"` (index = row × 16 + column on a 16-wide sheet), as in `asset-map.json`'s slices; `"minecraft:block/<name>"` when the original reuses a vanilla texture. Name every face the original draws, also on a model drawn by code (`RenderLogic`, a TESR): its base, plate or top sprite. A vanilla texture is named `minecraft:block/<name>`; when the original's renderer draws it blended (`GL11.glColor4f`, a translucent pass), also give `face_alpha` (0-255) and make a copy of that texture at that alpha: the check wants vanilla's exact colours and that alpha.
- **gui**: `null` when right-clicking opens nothing; else its `Gui*` class's `xSize`/`ySize` as `size`, and the position of each of the block's own slots in its `Container*` (the `new Slot(inv, n, x, y)` calls, without the player's inventory), in slot order.
- **gui.gauges**: every bar, flame, bolt and arrow the `Gui*` class draws: `{"at": [79, 34], "from": [176, 14], "size": [24, 16], "grow": "right|up|down", "shows": "energy|fuel|progress|fluid", "full": 40000}`, from its drawTexturedModalRect calls. `[]` when it draws none.
- **energy**: `null`, or `{"role": "producer|consumer|storage|conductor", "in": [...], "out": [...]}`, the sides from `acceptsEnergyFrom`/`emitsEnergyTo`: `front`, `back`, `left`, `right`, `top`, `bottom`, `all`, `not_front`. A block that takes and gives (a BatBox) is `storage`, never `consumer`.
- **proves**: on a scenario, the proofs of planning/test-plan.md it gives (`["sides", "repeat", "stall", "gauge"]`); `make test-gaps MOD=<id>` lists what is missing.
- **items**: `sprite` from `setIconIndex`/`iconIndex` and the item's texture file (a list for subtypes: one sprite each); `max_stack` from `setMaxStackSize` (64 if never set); `durability` from `setMaxDamage` (null if none); `use` what right-clicking does, in your words.
- **armor, tools, worn and held items**: `armor` and `toughness` (the points the original gives), `armor_slot` (`head|chest|legs|feet`, when the name does not say), `worn` and `held` (`{"<attribute>": value}`, the player's total while it is worn or held: `"minecraft:attack_damage": 7`, `">0.1"`). The harness equips or holds it and reads `/attribute`. What an attribute cannot show (quantum boots jumping higher, a jetpack flying, a nano saber hitting harder when charged) is a scenario that measures it, below.
- **entities** (`"entities": [...]` in the outline, one contract file each): `attributes_values` (`{"minecraft:max_health": 20}`) beyond the entity_type file's. The harness summons each, checks it is drawn, its attributes and the drops its loot table always gives.
- **worldgen**: every feature, structure and template the mod ships is placed by the harness and its mod blocks found; the outline's `features` name how it generates (ores in stone, rubber trees in swamps) so a scenario can `place` it and `expect_blocks`.
- **multiblocks** (`"multiblocks": [...]`, in the outline or a block's contract file): every structure the original checks for — a multiblock machine, an altar, a ritual of chalk or placed items, a summoning (the wither's T), a powered network (a solar panel through wire into a machine) — as its `build` (layers and key), its `trigger`, and what it does when `formed`, when `broken` and when `incomplete` (one block missing), in each of its `rotations`. Take the pattern from the original's structure check (the class that scans the blocks), never from the port. Format: `planning/harness.md`, *Multiblocks, rituals and networks*.
- **Not a second copy.** An item or block Minecraft 26.4.1 already has (copper ingot, copper ore and block, raw copper, nuggets, amethyst, paper) is not ported: recipes, loot tables and tags use `minecraft:<id>` (or a `c:` tag). Nor an ore, ingot, dust, gear, plate, gem or the like another mod could want: it is in `mods/rekkit_materials`, or is added there, and only a material no other mod would use is outlined here, with `"only_here": {"<tag or item>": "why"}`. Nor another thing a ported mod owns: mark it `"shared_with": "<mod>"` and use that mod's id or a `c:` tag. `make contract-check` fails on both; when it really is a different thing with the same name (RedPower's basalt is not vanilla's), say why: `"not_vanilla": "why"` / `"not_shared": "why"`.
- **unsure**: a fact the writer could not read, `"unsure": {"faces": "why"}`. Never a guess without it: it holds the release until it is read.
- **Standard attributes**, tested by a script when written in exactly these words: "drops itself", "opens its screen", "keeps its items when its chunk reloads" (`"takes"`: an item the block accepts, when not cobblestone).
- **ports, tanks, structures:** a block whose sides differ declares `"ports"`; one that holds a fluid and has a screen, `"gui": {"tanks": [[x, y, w, h]]}`; one that belongs to a structure, a `"multiblocks"` entry or `"not_multiblock": "why"`. Format: `planning/harness.md`, *What a player must see*. `make contract-check` refuses a block without them.
- **scenarios**: one at least for every outlined attribute (`covers`), and for every machine, generator, tool, armor piece, entity and item that does something a player sees: what goes in, how long, and what the player can read or measure afterwards. Write the expectation from the original's numbers and messages, never from the port. Every step kind is in `planning/harness.md` (*Scenario steps*): world (`setblock`, `command`, `wait`, `place`, `reload_chunk`), player (`give`, `hold`, `equip`, `use`, `use_item`, `interact`, `key`, `tp`, `look`), entities (`summon`, `attack`, `interact_entity`), containers and menus (`insert`, `click_slot`), measurements kept with `"save": "<name>"` (`damage`, `fall`, `jump_height`, `walk_speed`, `attribute`, `state`, `blocks`, `ctl`, `command`), and checks (`expect_message`, `expect_block`, `expect_data`, `expect_value` (`"$boots >= $bare * 2"`), `expect_item`, `expect_entity`, `expect_container`, `expect_slot`, `expect_blocks`, `expect_effect`, `ctl` + `expect`). Compare against the same measurement without the item (bare, then equipped), so the test holds whatever the base values are. Before writing or correcting one, read *What makes a scenario fail by itself* in the same file.

## Test levels

Every attribute has a level, and a scenario of that level must pass (`"level"` on the scenario, the attribute's text in its `covers`). An untested or failing attribute is a blocker.

| Level | What it proves | Who checks it |
|---|---|---|
| 1 Placement & hitbox | placed by `/setblock` and by a player in every variant, outline = the original's shape, faces the player | the harness, for every block |
| 2 Item use | a tool breaks what it should and loses durability, an item carries its NBT/components (charge, colour), right-click effects | a scenario for every item with a `use` or durability |
| 3 Block function | energy (generates, stores, consumes), fuel, storage, the GUI's slots doing their job (fuel slot takes fuel, output slot refuses input), progress | a scenario for every block with a GUI or energy |
| 4 Interaction | with other blocks: wires carry power or signal to machines, tubes deliver, gates respond to inputs, machines push and pull | a scenario for each such attribute |
| 5 Persistence | the chunk reloaded from disk (`{"reload_chunk": true}`): state, inventory and energy kept | a scenario for every block with a GUI or energy |
| 6 Automation & sides | hoppers and tubes insert and extract through the original's sided access | a scenario for each sided block |
| 7 All mods together | the all-mods harness phase: no conflicts with other mods | `make e2e-all-mods` |

Scenario steps beyond the ones above: `{"ctl": ["inventory"], "expect": "\"damage\": 1"}` runs any horizon-ctl command (`{x}` `{y}` `{z}` in its words become the scenario's position, `"at"` offsets it) and matches its JSON reply; `{"reload_chunk": true}` saves, drops and reloads the patch's chunk. `{"expect_tooltip": {"slot": 0, "lines": 2, "text": ["EMC: 864"]}}` points at a slot of the open screen, reads the tooltip off the screenshot, and wants that many readable lines (the item's name included) and each text in one of them; every item whose tooltip the mod adds to needs one.

## Combinations, dimensions and numbers

- An expected number comes from the original's rules, never from running or reading our code: a copied number passes for as long as it is wrong.
- What a player can combine (materials, wand parts, pages) is played with `rows`, every value in every place at least once.
- What spans dimensions says which one it is in with `expect_dimension`, and checks that the others did not change.
- An item the original gives in creative only says `"creative_only": "why"` in its contract.
- A block, armour piece or mob that is meant to look like a vanilla one says `"vanilla_look": "why (Class.java:12)"`; an item only craftable with another mod, `"needs_mod": "why"` (for a whole add-on, `"needs_mods": ["<mod id>"]` in the outline). Without the why, the release is held.
- Every system in the features file has a level-4 scenario that uses it as a player does.

## Tickets

In part mode each spec-writer reads its part of the decompiled code (`make fleet-parts MOD=<id>`) once and writes, in its own files, the part's outline (`planning/mods/<id>.parts/<part>.md`, `###` headings), its blocks' and items' attributes (`planning/mods/<id>.parts/<part>.features.json`) and its tickets (`planning/mods/<id>.tickets/<part>.json`). `make fleet-tickets MOD=<id>` merges the parts into the spec (under "Part details") and the outline, validates every part together and files the tickets in the issue tracker with their order; `make fleet-dispatch` works them. `make fleet-tickets SCHEMA=1` prints the format.

```json
{"tickets": [{
  "key": "part12-solar-panel", "title": "Solar panel: model, generation, storage",
  "role": "domain-builder-pro", "step": 3, "effort_k": 120,
  "covers": ["solar_panel"],
  "files": ["mods/redpower_2/src/blutricity/solar.rs", "planning/mods/redpower_2.contract/solar_panel.json"],
  "spec": ["2.5 Blutricity Power Grid"], "java": ["TileSolarPanel#updateEntity", "BlockMachinePanel#getBlockTexture"],
  "after": ["part12-bluewire-grid"],
  "description": "What to build and how it behaves, in a few sentences. Done: make contract-check clean for solar_panel; its level 1, 3 and 5 scenarios pass."
}]}
```

- **Size**: `effort_k` aimed at 200 at most (thousand tokens: one agent's context, reading included), and at most 6 `files` and 8 `spec` headings plus `java` members. What costs is turns: each file written and each thing read is about one, and every turn re-sends all the context before it, so an agent wraps up at 60 turns or 500k tokens billed. Bigger work is several tickets in order.
- **Reads**: the ticket's agent gets the text of every spec heading and Java member it names in its brief (`make fleet-task`), so name exactly what it needs: the method, not the class.
- **Role**: content-author, domain-builder, domain-builder-pro, hook-engineer, test-smith, asset-smith, scaffolder or scribe. Two independent test-smith tickets of step 2 write the contract (`<id>.contract/` with the scenarios, `<id>.contract_b/` the facts alone; `make contract-compare` settles and merges them), and every ticket that builds the same thing is `after` both (`make fleet-tickets` refuses a plan where it is not). An outline entry with `"difficulty": "simple"`, or with only level 1 attributes, needs only the first.
- **Order**: `after` lists the keys that must be closed first. Whatever a ticket uses (the grid, a core type, a block's content before its GUI) comes before it; two tickets editing the same file are ordered (lang, creative tab and tag files excepted). No cycles.
- **Coverage**: every block, item and subsystem of the outline is in some ticket's `covers`.
- **Description**: enough for an agent that has read nothing else: what, where, which spec sections and Java methods, and what done means.
