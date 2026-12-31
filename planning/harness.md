<<<<<<< HEAD
# End-to-End Horizon Mod Integration & Compatibility Harness Plan

## 1. Objective

Provide an automated integration test harness invoked via `make` (`make e2e-mod MOD=<id>` and `make e2e-all-mods` / `make integration-test`) that:
1. **Phase 1 (Isolated Mod Verification)**: Boots the real **Horizon** application (`horizon-client` driven by `horizon-ctl` in offscreen/headless mode) with a single mod loaded, spawns all of its blocks and items into a test world, and executes **every possible action** (placement, item-on-block interactions, GUI screen opening, custom button clicks, slot transfers, hopper/neighbor ticking, crafting recipes, and survival block breaking/loot drops).
2. **Phase 2 (All-Mods Compatibility Matrix)**: Boots `horizon-client` with **every Rekkit mod loaded simultaneously**, places all blocks from all mods into a shared world across dedicated test plots, and re-runs the exhaustive action suite plus cross-mod interaction tests to guarantee zero namespace clashes, hook shadowing bugs, recipe collisions, or tick regressions.

---

## 2. Architecture & Horizon Engine Integration

Horizon ships a built-in automation controller (`horizon-ctl`, used by [`horizon/tools/agent_control_e2e.py`](file:///Users/jonathanstoff/Desktop/scripts/rekkit/horizon/tools/agent_control_e2e.py)) that connects to a running `horizon-client` instance over a Unix domain socket (`--socket <work>/c.sock`) using CLI commands or JSON-RPC (`horizon-ctl mcp`).

```mermaid
flowchart TD
    Make["make integration-test<br/>(scripts/e2e_harness.py)"] --> Pack["Step 1: Package & Validate All Mods<br/>(scripts/pack_mod.py -> .hmod + .hnmod)"]
    Pack --> Compat["Step 2: Static Cross-Mod Clash Audit<br/>(Namespace, Recipe, Tag & Mixin Hook Chaining)"]
    Compat --> Phase1["Phase 1: Isolated Single-Mod E2E Runs<br/>(One scratch HORIZON_HOME per mod)"]
    Phase1 --> Phase2["Phase 2: All-Mods Loaded E2E Run<br/>(All .hmod + .hnmod bundles active together)"]
    Phase1 --> Driver["horizon-ctl MCP / Socket Driver<br/>(horizon-client --offscreen + HORIZON_NO_AUDIO=1)"]
    Phase2 --> Driver
    Driver --> Actions["7-Stage Exhaustive Action Matrix<br/>(Give -> Place -> Interact -> GUI -> Tick -> Craft -> Break)"]
    Actions --> Report["JSON Report & Offscreen Screenshots<br/>(target/e2e-report/summary.json)"]
```

### Runtime Environment

A live run (`make e2e-mod`, `make e2e-all-mods`, `make integration-test`) does every setup step itself; `make e2e-setup` stops after the build.

1. **Submodule.** Initialises `./horizon` if it is empty and runs `git fetch origin` in it so pinned commits exist. Your own checkout of `horizon/` is never moved or modified.
2. **Source.** `git archive` of the build revision into `target/e2e/source/<rev>/` (links dropped, as the launcher does). The revision is `--horizon-rev` / `REV=`: `pinned` (default: the newest `horizon` the selected mods pin in `native/horizon-native.json`), `submodule` (the checked-out commit), `latest` (`origin/main`) or a SHA.
3. **Native mixins.** `horizon-mixins` is built once at the mods' pinned `mixins` revision (`target/e2e/tools/<rev>/`). Every selected mod's `native/mixins/<id>/` bundle is copied, repinned to the build revision, and applied with `horizon-mixins apply`; the result is synced into `target/e2e/stage/<rev>/` copying only changed files.
4. **Build.** `cargo build --locked --profile fast [--features horizon-client/mods] -p horizon-client --bin horizon-client --bin horizon-ctl` with `CARGO_TARGET_DIR=target/e2e/cargo-target/<rev>`. Binaries are cached in `target/e2e/bin/<rev>-<bundle hash>/`; `--rebuild` ignores the cache. Log: `target/e2e/build.log`.
   **This build is Horizon alone: it holds no mod's `hooks/` code.** It runs the baseline and sessions whose mods have no `hooks/` crate. A session with such mods runs the newest build that has exactly their code: `bash scripts/qa/native_build.sh a+b` makes it (2 to 5 minutes) and notes its path in `tmp/qa/bins_a+b.txt`. `make e2e-mod` needs one build per mod, `make e2e-all-mods` one with all the selected mods. The run stops before it starts, with the command to build, when there is no such build or when the mod's code, textures or recipes (or `crates/rekkit_core`, `crates/rekkit_hooks`) differ from the build's copy. `--bin-dir DIR` skips the search and the check. `make play` searches the same way but does not check for differences. `REV=` and `--rebuild` do not change a build with code: its Horizon is the nightly `native_build.sh` was given, and the report names it. `make e2e-setup` still builds Horizon alone.
5. **Resources.** Prepared game resources from your own Minecraft: Java Edition 26.4.1 (`horizon/.local/horizon-client/26.4.1/horizon-resources.json`). Horizon never downloads Minecraft. `--prepare --server-jar PATH` runs `horizon-prepare` when they are missing.
6. **Isolated game home.** Each session gets a fresh temporary `HORIZON_HOME` (plus scratch `HORIZON_LAUNCHER_HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME`) containing:
   * `.local/horizon-client/26.4.1` → the prepared resources
   * `horizon-mods/<id>.hmod` and `horizon-mods.txt` with `mod.<id>:true` for each selected mod
   * `horizon-extras.txt` with `agentControl:true`, `options.txt` with `onboardAccessibility:false`
7. **Launch.** `horizon-ctl --socket <home>/c.sock launch --game <built client> --world E2E_<session> --creative --offscreen --wait --resources <res>` with `HORIZON_NO_AUDIO=1`.
8. **Errors.** A session fails on any `horizon-ctl` reply with `error` (except kinds a step allows), a placed block that reads back wrong, a block whose loot table should drop its item but doesn't, any crash report in `<home>/crash-reports/`, and any `ERROR`/`FATAL`/panic line in `<home>/logs/latest.log` or `c.log` (`--allow-log REGEX` to accept known lines). Logs, crash reports and screenshots are copied to `target/e2e-report/<session>/`; the exit status is non-zero on any failure.

---

## 3. Seven-Stage Exhaustive Action Matrix (Per Mod)

For every mod under `./mods/<id>/`, the harness inspects `content/data/<id>/horizon/{block,item}/*.json`, `content/data/<id>/recipe/*.json`, `content/data/<id>/loot_table/blocks/*.json`, and optional mod-specific action descriptors in `tests/e2e_actions.json` (what the data files cannot tell: `"drops": {"<block>": [items, any of which it may drop; none for nothing]}` for drops a hook decides, `"features": {"<id>": {"ground": block, "places": [blocks]}}` for a feature type of the mod's own), then executes all 7 stages via `horizon-ctl`:

| Stage | Action Performed in Live World | `horizon-ctl` Commands | Native Hooks / Engine Systems Verified |
| :--- | :--- | :--- | :--- |
| **1. Registry & Item Spawn** | Spawn every declared block-item and standalone item into player hotbar; verify stack size, rarity, `crafting_remainder`, custom tooltip lines, and apply/clear any declared `mob_effect`. | `give <id>:<item> 1`, `effect give @s <id>:<effect>` | Content loader (`mod_content.rs`), `native_tooltip` (API 12), `native_inventory_tick` (API 39). |
| **2. World Grid Placement** | Teleport to the mod's assigned test plot `(plot_x, y, plot_z)` and place every mod block onto a stone test platform; verify block state & properties. | `command "tp @s ..."`, `place x y z`, `block x y z` | `native_place_block` (API 14), `native_block_entity` & `native_block_entity_ticks` (API 15), `native_update_shape` (API 32). |
| **3. Item-on-Block & Right-Click** | Right-click each placed block with empty hand and with mod-specific trigger items (e.g. dyes, diamonds, wrenches, treetaps); verify state/NBT updates. | `look_at_block x y z`, `mouse right click` | `native_right_click_block` (API 21), `native_use_item_on` & `native_use_item` (API 13), `native_left_click_block` (API 30). |
| **4. Container & Custom GUI** | Open every container block's menu (a block on a menu template such as furnace, chest or dispenser fails if right-clicking opens no screen: Horizon would show "... is not available yet"), verify custom screen layout, click every custom menu button, insert/shift-click items across all slots, and capture a screenshot. | `click_slot <slot>`, `click <button>`, `screenshot` | `native_block_entity_container` (API 16/17), `native_screen` & `native_screen_draw` (API 19), `native_screen_click`, `native_screen_tooltip`, `native_menu_button` (API 20), `horizon:mod_net` (API 40). |
| **5. Server Ticks, Redstone & Neighbor I/O** | Place adjacent hoppers/chests and neighboring mod blocks (cables/pipes/generators), advance server ticks, and verify item transfers, redstone signals, energy flow, and `ContainerSetData` sync. | `wait <ticks>`, `block x y z` | `native_block_entity_tick` (API 17), `native_with_mod_block_entity` & `native_set_block_property` (API 18), `native_insert_item` (API 20), `native_block_signal` (API 38). |
| **6. Recipe & Custom Machine Crafting** | Load every recipe in `content/data/<id>/recipe/*.json` (both vanilla crafting/smelting and custom machine recipe types), supply ingredients, and verify output. | `give <ingredient>`, `click_slot`, `native_recipes_of_type` | Recipe book & crafting registry parity, `native_recipes_of_type` (API 36), `crafting_remainder`. |
| **Creative menu** | Open the creative inventory, go through every page of the mods' tabs, then vanilla's tabs if an item is still missing, and check that every item and block item of the mod is in one of them (an item in no tab is only in the search). | `key e`, `ui`, `click <tab>`, `scroll-at` | Content creative tabs (`creative_tab/`, Horizon 74ff545e6+), item registration, lang titles. |
| **7. Survival Break & Loot Drops** | Switch to survival mode, equip the required tool from `data/minecraft/tags/block/mineable/*.json`, break each block, and verify dropped item entities match the loot table. | `command "gamemode survival"`, `break x y z`, `entities` | `native_destroy_block` (API 14), block hardness/tool tags, loot table evaluation. |

With a contract (`planning/mods/<id>.features.json`, see the mod-spec skill) the harness also checks, per block: **2_shape** (the crosshair meets a full block near its top, and passes over a thin one just above the original's outline); **2_render** (a screenshot of it in the world, `<id>_<block>_world.png`, for the parity-critic's look); **4_gui_layout** (its screen has the original's slots where the original's Container puts them, relative to a screen of the original's size; a stock grid fails) or **4_gui_none** (a block the original gives no GUI opens none); and per mod **10_scenario** (each behaviour scenario on a patch behind the plot: a generator charging, a tool's reading). `make fleet-contract MOD=<id>` files these failures as bugs.

Beyond blocks (scripts/e2e_probes.py), every live run also tests:

| Stage | What | Fails when |
| :--- | :--- | :--- |
| **1_item** | every item given one past its stack size; armor equipped (`item replace`) and `/attribute` read; contract `worn`/`held` attributes read while worn or held | the fullest stack is not the original's `max_stack`; worn armor gives no armor (or not the contract's `armor`, `toughness`, `worn`); held values differ |
| **6_craft** | every `crafting_shaped`, `crafting_shapeless`, `smelting`, `blasting`, `smoking` and `smithing_transform` recipe whose `neoforge:conditions` hold for the mods in the session, made in its station (ingredients clicked into the grid, tags resolved through the mods' and vanilla's tags), the result slot read | no menu opens, the result is missing or wrong; other recipe types are listed as skipped until a scenario makes them in their machine |
| **11_entity** | every `horizon/entity_type`: summoned (mobs without AI), found, screenshot against the empty spot, each attribute of its file or contract (`attributes_values`: a number, `[lowest, highest]` for one each mob rolls, null for one `/attribute` does not list) read, killed | it does not exist, is invisible or magenta, an attribute differs, a drop its loot table always gives is missing |
| **12_worldgen** | every feature (placed features through their configured feature; ores buried in a stone patch), structure (`/place structure`) and template (`/place template`, its NBT palette read) | `/place` fails; a mod block it names (or its templates hold) is not found nearby; a feature naming none changes nothing |

The summary lists `items`, `entities`, `worldgen` and `recipes` beside `blocks`, each ok, failed or skipped.

### Scenario steps

A contract scenario (`"steps"`) runs on its own patch of the mod's scenario row (`"area": [w, d]` for a bigger one; a `walk_speed` gets a 48-block runway), starting in creative with an empty inventory and no effects. Positions are `[dx, dy, dz]` from the patch's origin; the player stands at `[0, 0, -1.5]` facing it. One that needs another mod says so (`"with": ["buildrust"]`): it is skipped, and named, in a session without it. One that another mod changes the outcome of says `"without": ["buildrust"]`, and is skipped where that mod is loaded. Play it in a build made without that mod: hooks compiled into the game still count as installed when `--with` leaves the mod out.

| Step | Does |
| :--- | :--- |
| `{"setblock": [dx,dy,dz,block]}`, `{"command": text}`, `{"wait": ticks}`, `{"reload_chunk": true}` | the world; the chunk saved, dropped and read back (level 5) |
| `{"relog": true}` | the player leaves by the pause menu's Save and Quit to Title (the logout hooks run, the world saves), then opens the same world again; the `/tick` rate and freeze, which a world does not save, are set again. Blocks, a container's items, the game mode and the player came back in every run; a summoned pig (`NoAI`, `PersistenceRequired`) came back in one run and was gone ("No entity was found") in two, one headless and one offscreen. Why is not known (lost on saving, or loaded late), so read an entity before the step too, and do not take its absence after it for the mod's fault |
| `{"settings": {"group.key": value, ...}}`, `{"settings": null}` | saves the tested mod's config file (TOML, from `register_configs`; `key` in the table `[group]`) while the game runs and waits until the game has read it; null, and the scenario's end, put it back. A key that is not in the file fails |
| `{"block_tag": ["ns:tag", "ns:block", ...]}` | adds blocks to a block tag by a data pack in the test world and `/reload`; each step names the tag's whole list, no blocks takes them out, as the scenario's end does |
| `{"resource_pack": {"minecraft:block/obsidian": "#00ff00", ...}}`, `{"resource_pack": null}` | switches on a resource pack in which each named texture is one plain colour, as the Resource Packs screen does, and waits for the reload; null, and the scenario's end, put the player's own packs back. `scripts/qa/run_part.py ... --start-pack '{...}'` starts the game with such a pack. Drawn runs only |
| `{"place": "feature"\|"structure"\|"template", "id": id, "at": [..]}` | worldgen, as `/place` |
| `{"give": item, "count": n}`, `{"hold": item}`, `{"equip": item, "slot": "head\|chest\|legs\|feet\|offhand\|mainhand"}` | the inventory (an item may carry components: `"ic2:quantum_boots[custom_data={charge:1000000}]"`) |
| `{"use": item, "on": [..]}`, `{"interact": [..]}`, `{"use_item": seconds}` | right-click a block holding item, empty-handed, or in the air (eat, throw, fire). `use` takes the item the test gave or held before, if any. Else the first two clear the inventory before the click, unless the step has `"keep": true` (an item that burns fuel from the inventory) |
| `{"key": k, "seconds": s}`, `{"tp": [..]}`, `{"look": [yaw, pitch]}` | hold a key (space to fly a jetpack), move, turn |
| `{"summon": type, "at": [..], "nbt": "{NoAI:1b}"}`, `{"attack": type}`, `{"interact_entity": type}` | entities (attack replies `value`: the health it took) |
| `{"insert": [dx,dy,dz,item,n]}`, `{"click_slot": id, "right": true, "shift": true}` | a container's items, the open menu (slot ids are the game's: 0-8 hotbar, 9-35 inventory, a container's own slots from 300) |
| `{"click_at": [x, y], "size": [w, h], "right": true}` | a click at a spot of the open screen, which is `size` big, from its top left (a button, a cell that is no slot) |
| measurements, each with `"save": "name"`: `{"damage": amount, "type": damage_type}` (health lost, in survival), `{"fall": height}` (fall damage), `{"jump_height": true}` (blocks risen), `{"walk_speed": seconds, "sprint": true}` (blocks a second), `{"attack": type}`, `{"attribute": id, "target": "@s"}`, `{"state": "path.in.reply"}` (`health`, `position.1`, `on_ground`), `{"blocks": [x1,y1,z1,x2,y2,z2, block?]}` (count), and `"save"` on `ctl` / `command` (the number in its reply, or `"save": {"name", "regex"\|"path"}`) | keep a number for `expect_value` |
| `{"build": {"layers": [...], "key": {...}, "at": [..], "player": "last"\|"all", "rotate": 90}}` (or `{"build": [[dx,dy,dz,block], ...]}`) | a structure of many blocks: layers bottom to top, rows north to south, characters west to east (`" "` air, `"."` untouched); a key value `"mod:x[facing=north]"`, or `{"item": "mod:chalk", "by_player": true}` for a block a player must place (chalk, a ritual's last block, the wither's last skull: `/setblock` never runs placement logic). Cells by `/setblock` first, then by hand with horizon-ctl `place` from a spot in reach |
| `{"break": [..]}` (a player mines it), `{"remove": [..]}` (air, set directly: nothing drops), `{"data": [dx,dy,dz,"Path"], "save": "e"}` / `{"data": {"entity": "@e[type=x,limit=1]", "path": "Health"}, "save": "h"}` | take a structure apart; read a block's or entity's NBT number (energy stored, progress, a mob's health) |
| `{"expect_value": "$boots >= $bare * 2"}` | arithmetic and comparisons over saved names (`abs`, `min`, `max`, `sqrt`) |
| `{"expect_item": [item, ">=1"]}`, `{"expect_entity": [type, "==0"], "radius": r}`, `{"expect_container": [dx,dy,dz,item,">=1"]}`, `{"expect_slot": [slot, item_regex, "==1"]}`, `{"expect_blocks": [x1,y1,z1,x2,y2,z2,block,">=3"]}`, `{"expect_effect": regex}` | counts (`5`, `">=3"`, `"<$before"`, `"~2.5"` within 5%) |
| `{"expect_message": regex}`, `{"expect_block": [dx,dy,dz,regex]}`, `{"expect_data": [dx,dy,dz,regex]}`, `{"ctl": [words], "at": [..], "expect": regex}` | chat, a block's state, its data, any horizon-ctl reply |
| `{"photo": name}`, `{"expect_photo": {"name": n, "diff_from": photo, "region": [x0,y0,x1,y1], "min_changed": px, "mean": {"g": [90, 256], "from": photo}}}` | a screenshot kept as `photo_<name>.png`; one that is checked: no magenta, not blank (`min_colors`), changed from an earlier photo by at least `min_changed` or at most `max_changed` pixels, a `gauge`'s fill, or the region's `mean` red, green and blue (`from`: their change since that photo; `[lowest, highest]` each). `region` is in fractions of the picture |

### Steps that do not play as they read

A scenario with one of these fails, or passes by chance, though the mod is right. `make contract-check` refuses the first and notes the others.

- `expect_blocks` never counts `minecraft:air` (Horizon's block census leaves it out). Use `expect_block`.
- `tp` and `summon` add 0.5 to x and z themselves: `[2, 1, 2]` is the middle of the block, `[2.5, 1, 2.5]` its edge.
- `area` ([width, depth], default [6, 6]) decides the floor: x from -2 to width-3, z from -2 to max(3, depth-3). A block or mob beyond it stands over a hole, and its drops fall out of the plot.
- `execute if items entity @e[...]` answers "No entity was found" when no entity matches, and "Test failed" only when one matches without the item. Expect `"Test failed|No entity was found"`.
- Many vanilla sound events carry their own volume and pitch in sounds.json; playing one with the original's raw numbers applies them twice. The harness runs without audio, so a person checks sounds.

### What makes a scenario fail by itself

Rusty Nether Ores' scenarios failed for these reasons while the port was right. Rule them out before touching the port, and never loosen a check the Java supports.

- **Leftovers from the scenario before.** A patch is cleared, not what lies around it: an effect that reaches 10 blocks finds the neighbour's blocks. Clear the effect's whole reach at the start (`fill ... replace <block>`, with a block nothing can hide in or react to), wait, then kill what that freed. Such a failure shows only when the scenarios play in order, so replay the pair (`--only "first name|second name"`), not the failing one alone. An explosion or fuse still running counts too: wait for it to end.
- **Speed.** `make e2e-mod` runs at 20 ticks a second, `scripts/qa/suite.sh` at 60. A scenario that counts ticks sets `tick rate 20` itself.
- **Games side by side.** Each game takes one of the machine's places (`REKKIT_GAMES`, by default two for every three processor threads) and waits only when all are taken; games of several mods, suites and one build run together. So a scenario never counts on real time: wait for ticks or for a state. Only a performance test needs an idle machine: `python3 scripts/checkout.py quiet -- CMD...` runs it with no other game or build.
- **`wait` overruns.** The game runs on while the next command is sent. To look at one exact moment: `tick freeze`, act, `tick step <n>`, a `wait` long enough for the steps to play, measure, `tick unfreeze`.
- **Commands with side effects.** `/setblock` and `/fill` over a block count as removing it, so its removal behaviour runs (an ore arms, an infested block frees its mob, but what a block holds is cleared, not dropped, as in vanilla). The steps `{"setblock"}` and `{"remove"}` are not the command: they take the block and its data away with no removal behaviour at all. To test what a removed block drops, use `{"break"}` or `{"command": "setblock x y z minecraft:air destroy"}`.
- **The world stands still.** The time is day and does not advance, and no mob spawns by itself. A scenario may change that (`time set midnight`, `gamerule spawn_mobs true`); it is put back after it. A command the game cannot read fails the run in every stage.
- **A frozen game.** `{"command": "tick step N"}` ends when the server has run its N ticks; a check of what the player's screen shows still needs a short wait. `/give` while the game is frozen leaves an item entity on the ground.
- **Commands without effect.** `/kill` and `/tp` do nothing to a mod's own entity that is not living (ticket `horizon-kill-general`): wait for it to finish instead.
- **Mobs move and hide.** Summon them with slowness or between walls, on a floor they cannot enter (obsidian, not stone or netherrack), and measure before they wander off.
- **The player dies or is pushed.** Resistance level 4 where the scenario hurts them; creative where it does not matter.
- **Other mods.** Say `with` or `without`, and build the game with exactly those mods.
- **Too small a patch.** Declare `area` (`[w, d]`, or `[w, d, height]`) for everything the scenario places.
- **Experience.** At a low level a few points roll over into the next one and the count of points drops: start at `experience set @s 46 levels` and `0 points`, where a level takes 256.
- **A random world.** A new Nether chunk may have no netherrack at y 32 to 63: count what is there first, or look at several chunks.

### Multiblocks, rituals and networks

A contract's `"multiblocks"` (in the outline or a block's contract file) is a structure and what it does; contract-check and the harness turn each into scenarios (level 4 unless it says, its `covers` counting for each):

- **built**, in every one of its `rotations` (`[0, 90, 180, 270]`: positions, `facing`, wire sides and `axis` all turned): `before` steps, the `build`, its `trigger` (a right-click with the ritual's dagger, a `use`, a `key`; `"player": "last"` makes the last block's placement the trigger), `wait` ticks, then the `formed` checks; then, with `broken`, one block (`"break": [x,y,z]`, default the first) mined by a player and the `broken` checks;
- **one block missing** (`incomplete`): the same build without one block (`"omit"`, default the first), the same trigger, and the `incomplete` checks: nothing forms, nothing is summoned, no power flows.

```json
"multiblocks": [{
  "name": "wither altar", "covers": ["summons the wither"], "rotations": [0, 90],
  "build": {"layers": [[".S."], ["SSS"], ["KKK"]], "player": "last", "at": [0, 0, 1],
            "key": {"S": "minecraft:soul_sand", "K": "minecraft:wither_skeleton_skull"}},
  "before": [{"command": "difficulty normal"}],
  "formed": [{"expect_entity": ["minecraft:wither", ">=1"]}],
  "incomplete": [{"expect_entity": ["minecraft:wither", "==0"]}]
}, {
  "name": "solar panel powers a machine through wire", "covers": ["powers machines through wire"], "rotations": [0, 90, 180, 270],
  "build": {"layers": [["CWWM"]], "key": {"C": "rustpower_2:solar_panel", "W": "rustpower_2:blue_alloy_wire",
                                          "M": "rustpower_2:alloy_furnace[facing=north]"}},
  "before": [{"command": "time set noon"}], "wait": 200,
  "formed": [{"data": [3, 0, 0, "Energy"], "save": "e1"}, {"wait": 40}, {"data": [3, 0, 0, "Energy"], "save": "e2"},
             {"expect_value": "$e2 > $e1"}],
  "break": [1, 0, 0],
  "broken": [{"data": [3, 0, 0, "Energy"], "save": "e3"}, {"wait": 40}, {"data": [3, 0, 0, "Energy"], "save": "e4"},
             {"expect_value": "$e4 <= $e3"}],
  "incomplete": [{"data": [3, 0, 0, "Energy"], "save": "e"}, {"expect_value": "$e == 0"}]
}]
```

A ritual is the same shape: chalk cells `{"item": "mod:white_chalk", "by_player": true}` around a centre, the trigger a `use` of the activating item on the centre (or `"player": "last"`), `formed` an `expect_entity` for the mob it summons (or `expect_effect`, `expect_message`), `incomplete` that nothing came. Each scenario starts on peaceful; set `difficulty` in `before` when the original refuses to summon on peaceful. Whatever it summons is killed before the next scenario.

Measure against the same thing without the item, so the test holds whatever the base values are. Quantum armor, for example:

```json
{"name": "quantum armor", "for": ["quantum_boots", "quantum_bodyarmor"], "level": 2,
 "covers": ["jumps higher", "absorbs nearly all damage"], "steps": [
  {"jump_height": true, "save": "bare"}, {"damage": 10, "save": "hit_bare"},
  {"equip": "inrustrialcraft_2:quantum_boots[custom_data={charge:1000000}]", "slot": "feet"},
  {"jump_height": true, "save": "boots"}, {"expect_value": "$boots >= $bare * 2"},
  {"equip": "inrustrialcraft_2:quantum_bodyarmor[custom_data={charge:1000000}]", "slot": "chest"},
  {"damage": 10, "save": "hit_armored"}, {"expect_value": "$hit_armored <= $hit_bare * 0.2"}]}
```

### What a player must see: tanks, sides, structures, art

`scripts/look_checks.py` (part of `make contract-check`) holds these in a block's contract file:

- **Tanks.** A block that holds a fluid and has a screen says where each is drawn: `"gui": {"tanks": [[x, y, w, h]], "sheet": "farm"}` (`sheet` only when it is not `textures/gui/<block>.png`). The sheet must show an empty well there, never item slots. No tank on the original's screen: `"tanks": [], "no_tanks": "why"`.
- **Sides.** A block whose sides differ says which take in and which give out, by model face (`north` is the front; `side`, `all`): `"ports": {"north": "out", "side": "in", "up": "in", "down": "in"}`, and `"active_ports"` for its `_active` model. `python scripts/port_marks.py --mod <id>` draws the marks, the same in every mod: teal ring in, orange diamond out. `"ports": {"none": "why"}` when it shows its sides itself.
- **Structures.** A block that is part of one is built by a scenario or a `"multiblocks"` entry, or says `"not_multiblock": "why"`.
- **Clicks.** A mod with a `use_item` calls `rekkit_hooks::clicks` so a block's screen opens before the held item acts; `on_item_use_first` needs its reason in `scripts/qa/use_first.json`.
- **Lit explosives.** A mod that summons `minecraft:tnt` as its own block draws it with `rekkit_hooks::lit`.

Art: draw a mod's textures with a script in `mods/<id>/art/` (`mods/forustry/art/render.py`, `mods/compact_solrust/art/gen_textures.py` and `mods/inrustrialcraft_2/art/gen_textures.py` are the examples to follow). The local model (`scripts/qa/rd_flow_retexture.py`) never paints over those, over screens, or over entity and armour skins. What it does draw, it draws from `mods/<id>/art/subjects.json`: `{"style": "factory", "drawn": ["block/"], "items": {"wrench": "what it looks like, in one or two plain sentences"}}`. A texture nothing describes is not painted, and it never paints a block: blocks are drawn 16x16 by the mod's script, plain material with one clear feature a machine. `make contract-check` (`[art]`), `make play-completed LIST=1` and `make greenlight` all refuse a 64x64 block or undescribed item that no script draws.

No folder under a mod's `content/` or `art/` is named after the original's creator (`[creator name]` in `make contract-check`; the list is `CREATORS` in `scripts/look_checks.py`): name it for what it holds.

---

### Combinations and dimensions

- `"rows": {"columns": ["head", "left"], "values": [["iron", 250], ...], "steps": [...]}` plays its steps once for each row, after the scenario's own `steps`, with each `<head>` filled in; `"then"` holds the steps after the last row. A row short of a value, or a `<name>` without a column, is a broken contract.
- `{"expect_dimension": "minecraft:overworld"}` says where the player is. `{"expect_dimension": "mystcraft:age_*", "save": "second", "other": ["first"]}` keeps the age's number and wants it different from a saved one; `"same": "first"` wants it equal.

## 4. Phase 1 vs. Phase 2 Execution Flow

### Phase 1: Single-Mod Isolated Run (`make e2e-mod MOD=<id>`)
1. Packs `<id>.hmod` and `<id>.hnmod`.
2. Creates a clean `HORIZON_HOME` with **only** `mod.<id>:true`.
3. Launches `horizon-client` (`--offscreen`), creates a superflat test world (`open "E2E_<id>" 1 creative`), and runs Stages 1–7 at origin plot `(0, 64, 0)`.
4. Asserts zero errors in the game log (`c.log`) and saves verification screenshots to `target/e2e-report/isolated/<id>/`.

### Phase 2: All-Mods Compatibility Run (`make e2e-all-mods`)
1. **Static Compatibility Gate**:
   * **Namespace Clash Check**: Verifies no two mods claim the same namespace in `horizon-mod.toml` (`horizon_mods::content::clash`).
   * **Tag & Recipe Audit**: Verifies no mod uses `"replace": true` on shared `data/minecraft/tags/` or `data/c/tags/` tags, and checks for unintended recipe pattern collisions.
   * **Native Hook Chaining Audit**: Verifies every native mixin in `mods/*/native/mixins/<id>/` guards its `native_hooks.rs` entrypoints with its own block/item namespace check (`if block == "mymod:..."` and `if entity.is_none()`) so one mod never swallows another mod's hook call.
   * **Horizon Revision Alignment**: Verifies all `native/horizon-native.json` manifests pin compatible `horizon` and `mixins` revisions and `hooks` API version.
2. **Live Multi-Mod World Execution**:
   * Creates a shared `HORIZON_HOME` with **all** `.hmod` and `.hnmod` bundles enabled (`mod.<id>:true` for every mod in `./mods/`).
   * Launches `horizon-client` (`--offscreen`) and opens a shared world (`open "E2E_All_Mods" 1 creative`).
   * Assigns each mod `i` a dedicated 32×32 world plot at `(i * 32, 64, 0)`.
   * Places **all blocks from all mods** into the world simultaneously and runs the full 7-stage action matrix across every plot while all mods tick concurrently.
   * Executes **Cross-Mod Interaction Scenarios** (e.g., placing chests/containers from Mod A adjacent to pipes/machines from Mod B and verifying `native_insert_item` and `native_with_mod_block_entity` interoperability).

---

## 5. Makefile Commands & CLI Usage

| Command | Description |
| :--- | :--- |
| `make e2e-setup [MOD=a,b] [REV=...]` | Steps 1–4 only: submodule, source, mixins, build. No game. |
| `make e2e-mod [MOD=a,b] [REV=...]` | Phase 1: one game per selected mod (default: every mod). |
| `make e2e-all-mods [MOD=a,b] [REV=...]` | Phase 2: one game with the selected mods (default: all) loaded together. |
| `make integration-test [MOD=a,b] [REV=...]` | Phase 1 + Phase 2. |
| `... DRY_RUN=1` | Package, audit and print the action plans; no submodule, build or game. |
| `ARGS="--keep-home --allow-log 'pattern' --prepare --server-jar PATH --bin-dir DIR --no-fetch --rebuild"` | Extra harness flags. |

Stage 6 skips the recipes of a mod's own machines (a contract scenario must make them) and lists them as skipped in the report; it leaves out recipes whose conditions do not hold, and names them in the log.

## Test levels

The harness reports each session by level (`levels` in summary.json, a line each in its output); every level must pass.

| Level | What | Where |
|---|---|---|
| 1 | Placement & hitbox: `/setblock`, by a player, every variant, outline = the original's shape | stage 2, every block |
| 2 | Item use: tools break and wear, items carry their NBT/components, right-click effects | contract scenarios, level 2 |
| 3 | Block function: energy, fuel, storage, GUI slots doing their job | stage 4 (slot layout) and scenarios, level 3 |
| 4 | Interaction with other blocks: wires, tubes, gates, neighbours | scenarios, level 4 |
| 5 | Persistence: the chunk saved, dropped and reloaded from disk | scenarios, level 5 (`reload_chunk`) |
| 6 | Automation & sides: hoppers and tubes through the original's sided access | scenarios, level 6 |
| 7 | All mods together | phase 2, `make e2e-all-mods` |

`make contract-check` fails while an attribute lacks a scenario of its level; `make fleet-contract` files each failure on the block's or item's bead. It also fails (`[screen]`) when several screens under `textures/gui/` are the same picture: replaced art must still fit each screen's slots and bars (`mods/<id>/art/gui.json`).
=======
# End-to-End Horizon Mod Integration & Compatibility Harness Plan

## 1. Objective

Provide an automated integration test harness invoked via `make` (`make e2e-mod MOD=<id>` and `make e2e-all-mods` / `make integration-test`) that:
1. **Phase 1 (Isolated Mod Verification)**: Boots the real **Horizon** application (`horizon-client` driven by `horizon-ctl` in offscreen/headless mode) with a single mod loaded, spawns all of its blocks and items into a test world, and executes **every possible action** (placement, item-on-block interactions, GUI screen opening, custom button clicks, slot transfers, hopper/neighbor ticking, crafting recipes, and survival block breaking/loot drops).
2. **Phase 2 (All-Mods Compatibility Matrix)**: Boots `horizon-client` with **every Rekkit mod loaded simultaneously**, places all blocks from all mods into a shared world across dedicated test plots, and re-runs the exhaustive action suite plus cross-mod interaction tests to guarantee zero namespace clashes, hook shadowing bugs, recipe collisions, or tick regressions.

---

## 2. Architecture & Horizon Engine Integration

Horizon ships a built-in automation controller (`horizon-ctl`, used by [`horizon/tools/agent_control_e2e.py`](file:///Users/jonathanstoff/Desktop/scripts/rekkit/horizon/tools/agent_control_e2e.py)) that connects to a running `horizon-client` instance over a Unix domain socket (`--socket <work>/c.sock`) using CLI commands or JSON-RPC (`horizon-ctl mcp`).

```mermaid
flowchart TD
    Make["make integration-test<br/>(scripts/e2e_harness.py)"] --> Pack["Step 1: Package & Validate All Mods<br/>(scripts/pack_mod.py -> .hmod + .hnmod)"]
    Pack --> Compat["Step 2: Static Cross-Mod Clash Audit<br/>(Namespace, Recipe, Tag & Mixin Hook Chaining)"]
    Compat --> Phase1["Phase 1: Isolated Single-Mod E2E Runs<br/>(One scratch HORIZON_HOME per mod)"]
    Phase1 --> Phase2["Phase 2: All-Mods Loaded E2E Run<br/>(All .hmod + .hnmod bundles active together)"]
    Phase1 --> Driver["horizon-ctl MCP / Socket Driver<br/>(horizon-client --offscreen + HORIZON_NO_AUDIO=1)"]
    Phase2 --> Driver
    Driver --> Actions["7-Stage Exhaustive Action Matrix<br/>(Give -> Place -> Interact -> GUI -> Tick -> Craft -> Break)"]
    Actions --> Report["JSON Report & Offscreen Screenshots<br/>(target/e2e-report/summary.json)"]
```

### Runtime Environment

A live run (`make e2e-mod`, `make e2e-all-mods`, `make integration-test`) does every setup step itself; `make e2e-setup` stops after the build.

1. **Submodule.** Initialises `./horizon` if it is empty and runs `git fetch origin` in it so pinned commits exist. Your own checkout of `horizon/` is never moved or modified.
2. **Source.** `git archive` of the build revision into `target/e2e/source/<rev>/` (links dropped, as the launcher does). The revision is `--horizon-rev` / `REV=`: `pinned` (default: the newest `horizon` the selected mods pin in `native/horizon-native.json`), `submodule` (the checked-out commit), `latest` (`origin/main`) or a SHA.
3. **Native mixins.** `horizon-mixins` is built once at the mods' pinned `mixins` revision (`target/e2e/tools/<rev>/`). Every selected mod's `native/mixins/<id>/` bundle is copied, repinned to the build revision, and applied with `horizon-mixins apply`; the result is synced into `target/e2e/stage/<rev>/` copying only changed files.
4. **Build.** `cargo build --locked --profile fast [--features horizon-client/mods] -p horizon-client --bin horizon-client --bin horizon-ctl` with `CARGO_TARGET_DIR=target/e2e/cargo-target/<rev>`. Binaries are cached in `target/e2e/bin/<rev>-<bundle hash>/`; `--rebuild` ignores the cache. Log: `target/e2e/build.log`.
   **This build is Horizon alone: it holds no mod's `hooks/` code.** It runs the baseline and sessions whose mods have no `hooks/` crate. A session with such mods runs the newest build that has exactly their code: `bash scripts/qa/native_build.sh a+b` makes it (2 to 5 minutes) and notes its path in `tmp/qa/bins_a+b.txt`. `make e2e-mod` needs one build per mod, `make e2e-all-mods` one with all the selected mods. The run stops before it starts, with the command to build, when there is no such build or when the mod's code, textures or recipes (or `crates/rekkit_core`, `crates/rekkit_hooks`) differ from the build's copy. `--bin-dir DIR` skips the search and the check. `make play` searches the same way but does not check for differences. `REV=` and `--rebuild` do not change a build with code: its Horizon is the nightly `native_build.sh` was given, and the report names it. `make e2e-setup` still builds Horizon alone.
5. **Resources.** Prepared game resources from your own Minecraft: Java Edition 26.4.1 (`horizon/.local/horizon-client/26.4.1/horizon-resources.json`). Horizon never downloads Minecraft. `--prepare --server-jar PATH` runs `horizon-prepare` when they are missing.
6. **Isolated game home.** Each session gets a fresh temporary `HORIZON_HOME` (plus scratch `HORIZON_LAUNCHER_HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME`) containing:
   * `.local/horizon-client/26.4.1` → the prepared resources
   * `horizon-mods/<id>.hmod` and `horizon-mods.txt` with `mod.<id>:true` for each selected mod
   * `horizon-extras.txt` with `agentControl:true`, `options.txt` with `onboardAccessibility:false`
7. **Launch.** `horizon-ctl --socket <home>/c.sock launch --game <built client> --world E2E_<session> --creative --offscreen --wait --resources <res>` with `HORIZON_NO_AUDIO=1`.
8. **Errors.** A session fails on any `horizon-ctl` reply with `error` (except kinds a step allows), a placed block that reads back wrong, a block whose loot table should drop its item but doesn't, any crash report in `<home>/crash-reports/`, and any `ERROR`/`FATAL`/panic line in `<home>/logs/latest.log` or `c.log` (`--allow-log REGEX` to accept known lines). Logs, crash reports and screenshots are copied to `target/e2e-report/<session>/`; the exit status is non-zero on any failure.

---

## 3. Seven-Stage Exhaustive Action Matrix (Per Mod)

For every mod under `./mods/<id>/`, the harness inspects `content/data/<id>/horizon/{block,item}/*.json`, `content/data/<id>/recipe/*.json`, `content/data/<id>/loot_table/blocks/*.json`, and optional mod-specific action descriptors in `tests/e2e_actions.json` (what the data files cannot tell: `"drops": {"<block>": [items, any of which it may drop; none for nothing]}` for drops a hook decides, `"features": {"<id>": {"ground": block, "places": [blocks]}}` for a feature type of the mod's own), then executes all 7 stages via `horizon-ctl`:

| Stage | Action Performed in Live World | `horizon-ctl` Commands | Native Hooks / Engine Systems Verified |
| :--- | :--- | :--- | :--- |
| **1. Registry & Item Spawn** | Spawn every declared block-item and standalone item into player hotbar; verify stack size, rarity, `crafting_remainder`, custom tooltip lines, and apply/clear any declared `mob_effect`. | `give <id>:<item> 1`, `effect give @s <id>:<effect>` | Content loader (`mod_content.rs`), `native_tooltip` (API 12), `native_inventory_tick` (API 39). |
| **2. World Grid Placement** | Teleport to the mod's assigned test plot `(plot_x, y, plot_z)` and place every mod block onto a stone test platform; verify block state & properties. | `command "tp @s ..."`, `place x y z`, `block x y z` | `native_place_block` (API 14), `native_block_entity` & `native_block_entity_ticks` (API 15), `native_update_shape` (API 32). |
| **3. Item-on-Block & Right-Click** | Right-click each placed block with empty hand and with mod-specific trigger items (e.g. dyes, diamonds, wrenches, treetaps); verify state/NBT updates. | `look_at_block x y z`, `mouse right click` | `native_right_click_block` (API 21), `native_use_item_on` & `native_use_item` (API 13), `native_left_click_block` (API 30). |
| **4. Container & Custom GUI** | Open every container block's menu (a block on a menu template such as furnace, chest or dispenser fails if right-clicking opens no screen: Horizon would show "... is not available yet"), verify custom screen layout, click every custom menu button, insert/shift-click items across all slots, and capture a screenshot. | `click_slot <slot>`, `click <button>`, `screenshot` | `native_block_entity_container` (API 16/17), `native_screen` & `native_screen_draw` (API 19), `native_screen_click`, `native_screen_tooltip`, `native_menu_button` (API 20), `horizon:mod_net` (API 40). |
| **5. Server Ticks, Redstone & Neighbor I/O** | Place adjacent hoppers/chests and neighboring mod blocks (cables/pipes/generators), advance server ticks, and verify item transfers, redstone signals, energy flow, and `ContainerSetData` sync. | `wait <ticks>`, `block x y z` | `native_block_entity_tick` (API 17), `native_with_mod_block_entity` & `native_set_block_property` (API 18), `native_insert_item` (API 20), `native_block_signal` (API 38). |
| **6. Recipe & Custom Machine Crafting** | Load every recipe in `content/data/<id>/recipe/*.json` (both vanilla crafting/smelting and custom machine recipe types), supply ingredients, and verify output. | `give <ingredient>`, `click_slot`, `native_recipes_of_type` | Recipe book & crafting registry parity, `native_recipes_of_type` (API 36), `crafting_remainder`. |
| **Creative menu** | Open the creative inventory, go through every page of the mods' tabs, then vanilla's tabs if an item is still missing, and check that every item and block item of the mod is in one of them (an item in no tab is only in the search). | `key e`, `ui`, `click <tab>`, `scroll-at` | Content creative tabs (`creative_tab/`, Horizon 74ff545e6+), item registration, lang titles. |
| **7. Survival Break & Loot Drops** | Switch to survival mode, equip the required tool from `data/minecraft/tags/block/mineable/*.json`, break each block, and verify dropped item entities match the loot table. | `command "gamemode survival"`, `break x y z`, `entities` | `native_destroy_block` (API 14), block hardness/tool tags, loot table evaluation. |

With a contract (`planning/mods/<id>.features.json`, see the mod-spec skill) the harness also checks, per block: **2_shape** (the crosshair meets a full block near its top, and passes over a thin one just above the original's outline); **2_render** (a screenshot of it in the world, `<id>_<block>_world.png`, for the parity-critic's look); **4_gui_layout** (its screen has the original's slots where the original's Container puts them, relative to a screen of the original's size; a stock grid fails) or **4_gui_none** (a block the original gives no GUI opens none); and per mod **10_scenario** (each behaviour scenario on a patch behind the plot: a generator charging, a tool's reading). `make fleet-contract MOD=<id>` files these failures as bugs.

Beyond blocks (scripts/e2e_probes.py), every live run also tests:

| Stage | What | Fails when |
| :--- | :--- | :--- |
| **1_item** | every item given one past its stack size; armor equipped (`item replace`) and `/attribute` read; contract `worn`/`held` attributes read while worn or held | the fullest stack is not the original's `max_stack`; worn armor gives no armor (or not the contract's `armor`, `toughness`, `worn`); held values differ |
| **6_craft** | every `crafting_shaped`, `crafting_shapeless`, `smelting`, `blasting`, `smoking` and `smithing_transform` recipe whose `neoforge:conditions` hold for the mods in the session, made in its station (ingredients clicked into the grid, tags resolved through the mods' and vanilla's tags), the result slot read | no menu opens, the result is missing or wrong; other recipe types are listed as skipped until a scenario makes them in their machine |
| **11_entity** | every `horizon/entity_type`: summoned (mobs without AI), found, screenshot against the empty spot, each attribute of its file or contract (`attributes_values`: a number, `[lowest, highest]` for one each mob rolls, null for one `/attribute` does not list) read, killed | it does not exist, is invisible or magenta, an attribute differs, a drop its loot table always gives is missing |
| **12_worldgen** | every feature (placed features through their configured feature; ores buried in a stone patch), structure (`/place structure`) and template (`/place template`, its NBT palette read) | `/place` fails; a mod block it names (or its templates hold) is not found nearby; a feature naming none changes nothing |

The summary lists `items`, `entities`, `worldgen` and `recipes` beside `blocks`, each ok, failed or skipped.

### Scenario steps

A contract scenario (`"steps"`) runs on its own patch of the mod's scenario row (`"area": [w, d]` for a bigger one; a `walk_speed` gets a 48-block runway), starting in creative with an empty inventory and no effects. Positions are `[dx, dy, dz]` from the patch's origin; the player stands at `[0, 0, -1.5]` facing it. One that needs another mod says so (`"with": ["buildrust"]`): it is skipped, and named, in a session without it. One that another mod changes the outcome of says `"without": ["buildrust"]`, and is skipped where that mod is loaded. Play it in a build made without that mod: hooks compiled into the game still count as installed when `--with` leaves the mod out.

The test world has hills. A scenario that needs a superflat one says `"world": "flat"`: the harness leaves it out, and `py -3 scripts/qa/flat_world.py <mod> <bins>` plays those (only `command`, `wait`, `ctl` and `expect_value` steps).

| Step | Does |
| :--- | :--- |
| `{"setblock": [dx,dy,dz,block]}`, `{"command": text}`, `{"wait": ticks}`, `{"reload_chunk": true}` | the world (a `wait` is in game ticks at any `tick rate`; one of 60 or more runs at 200 a second by itself, 60 in a scenario that makes new chunks, unless the scenario sets a `tick rate` or has `"real_time": true`; every scenario starts at `tick rate 20`, so one that changes it puts 20 back); the chunk saved, dropped and read back (level 5) |
| `{"relog": true}` | the player leaves by the pause menu's Save and Quit to Title (the logout hooks run, the world saves), then opens the same world again; the `/tick` rate and freeze, which a world does not save, are set again. Blocks, a container's items, the game mode and the player came back in every run; a summoned pig (`NoAI`, `PersistenceRequired`) came back in one run and was gone ("No entity was found") in two, one headless and one offscreen. Why is not known (lost on saving, or loaded late), so read an entity before the step too, and do not take its absence after it for the mod's fault |
| `{"settings": {"group.key": value, ...}}`, `{"settings": null}` | saves the tested mod's config file (TOML, from `register_configs`; `key` in the table `[group]`) while the game runs and waits until the game has read it; null, and the scenario's end, put it back. A key that is not in the file fails |
| `{"block_tag": ["ns:tag", "ns:block", ...]}` | adds blocks to a block tag by a data pack in the test world and `/reload`; each step names the tag's whole list, no blocks takes them out, as the scenario's end does |
| `{"resource_pack": {"minecraft:block/obsidian": "#00ff00", ...}}`, `{"resource_pack": null}` | switches on a resource pack in which each named texture is one plain colour, as the Resource Packs screen does, and waits for the reload; null, and the scenario's end, put the player's own packs back. `scripts/qa/run_part.py ... --start-pack '{...}'` starts the game with such a pack. Drawn runs only |
| `{"place": "feature"\|"structure"\|"template", "id": id, "at": [..]}` | worldgen, as `/place` |
| `{"give": item, "count": n}`, `{"hold": item}`, `{"equip": item, "slot": "head\|chest\|legs\|feet\|offhand\|mainhand"}` | the inventory (an item may carry components: `"ic2:quantum_boots[custom_data={charge:1000000}]"`) |
| `{"use": item, "on": [..]}`, `{"interact": [..]}`, `{"use_item": seconds}` | right-click a block holding item, empty-handed, or in the air (eat, throw, fire). `use` takes the item the test gave or held before, if any. Else the first two clear the inventory before the click, unless the step has `"keep": true` (an item that burns fuel from the inventory). `"face": "east"` clicks that side; when the player cannot see it (or, without `face`, any side) they walk round to it, click, and go back unless a screen opened |
| `{"key": k, "seconds": s}`, `{"tp": [..]}`, `{"look": [yaw, pitch]}` | hold a key (space to fly a jetpack), move, turn |
| `{"summon": type, "at": [..], "nbt": "{NoAI:1b}"}`, `{"attack": type}`, `{"interact_entity": type}` | entities (attack replies `value`: the health it took) |
| `{"insert": [dx,dy,dz,item,n]}`, `{"click_slot": id, "right": true, "shift": true}` | a container's items, the open menu (slot ids are the game's: 0-8 hotbar, 9-35 inventory, a container's own slots from 300). A new furnace given its first item this way finishes that one at once (no cooking time was set), so count one more |
| `{"click_at": [x, y], "size": [w, h], "right": true}` | a click at a spot of the open screen, which is `size` big, from its top left (a button, a cell that is no slot) |
| measurements, each with `"save": "name"`: `{"damage": amount, "type": damage_type}` (health lost, in survival), `{"fall": height}` (fall damage), `{"jump_height": true}` (blocks risen), `{"walk_speed": seconds, "sprint": true}` (blocks a second), `{"attack": type}`, `{"attribute": id, "target": "@s"}`, `{"state": "path.in.reply"}` (`health`, `position.1`, `on_ground`), `{"blocks": [x1,y1,z1,x2,y2,z2, block?]}` (count), and `"save"` on `ctl` / `command` (the number in its reply, or `"save": {"name", "regex"\|"path"}`) | keep a number for `expect_value` |
| `{"build": {"layers": [...], "key": {...}, "at": [..], "player": "last"\|"all", "rotate": 90}}` (or `{"build": [[dx,dy,dz,block], ...]}`) | a structure of many blocks: layers bottom to top, rows north to south, characters west to east (`" "` air, `"."` untouched); a key value `"mod:x[facing=north]"`, or `{"item": "mod:chalk", "by_player": true}` for a block a player must place (chalk, a ritual's last block, the wither's last skull: `/setblock` never runs placement logic). Cells by `/setblock` first, then by hand with horizon-ctl `place` from a spot in reach |
| `{"break": [..]}` (a player mines it), `{"remove": [..]}` (air, set directly: nothing drops), `{"data": [dx,dy,dz,"Path"], "save": "e"}` / `{"data": {"entity": "@e[type=x,limit=1]", "path": "Health"}, "save": "h"}` | take a structure apart; read a block's or entity's NBT number (energy stored, progress, a mob's health) |
| `{"photo": "a"}`, `{"expect_photo": {"name": "b", "diff_from": "a", "region": [x1,y1,x2,y2], "min_changed": n, "max_changed": n, "tries": n}}` | a photo kept, and one compared with it in a part of the screen (0 to 1), by how many pixels differ; `tries` takes it again until it is right, for sparks and bolts that come and go. Wait 220 ticks before the first one (the dark edges settle) and put a plain floor or wall behind what is measured: fish and trees count too |
| `{"expect_value": "$boots >= $bare * 2"}` | arithmetic and comparisons over saved names (`abs`, `min`, `max`, `sqrt`) |
| `{"expect_item": [item, ">=1"]}`, `{"expect_entity": [type, "==0"], "radius": r}`, `{"expect_container": [dx,dy,dz,item,">=1"]}`, `{"expect_slot": [slot, item_regex, "==1"]}`, `{"expect_blocks": [x1,y1,z1,x2,y2,z2,block,">=3"]}`, `{"expect_effect": regex}` | counts (`5`, `">=3"`, `"<$before"`, `"~2.5"` within 5%) |
| `{"expect_message": regex}`, `{"expect_block": [dx,dy,dz,regex]}`, `{"expect_data": [dx,dy,dz,regex]}`, `{"ctl": [words], "at": [..], "expect": regex}` | chat, a block's state, its data, any horizon-ctl reply |
| `{"photo": name}`, `{"expect_photo": {"name": n, "diff_from": photo, "region": [x0,y0,x1,y1], "min_changed": px, "mean": {"g": [90, 256], "from": photo}}}` | a screenshot kept as `photo_<name>.png`; one that is checked: no magenta, not blank (`min_colors`), changed from an earlier photo by at least `min_changed` or at most `max_changed` pixels, a `gauge`'s fill, or the region's `mean` red, green and blue (`from`: their change since that photo; `[lowest, highest]` each). `region` is in fractions of the picture |

### Steps that do not play as they read

A scenario with one of these fails, or passes by chance, though the mod is right. `make contract-check` refuses the first and notes the others.

- Horizon's block census leaves `minecraft:air` out; `expect_blocks` counts it as the box less every other block.
- `tp` and `summon` add 0.5 to x and z themselves: `[2, 1, 2]` is the middle of the block, `[2.5, 1, 2.5]` its edge.
- `area` ([width, depth], default [6, 6]) decides the floor: x from -2 to width-3, z from -2 to max(3, depth-3). A block or mob beyond it stands over a hole, and its drops fall out of the plot.
- `execute if items entity @e[...]` answers "No entity was found" when no entity matches, and "Test failed" only when one matches without the item. Expect `"Test failed|No entity was found"`.
- Many vanilla sound events carry their own volume and pitch in sounds.json; playing one with the original's raw numbers applies them twice. The harness runs without audio, so a person checks sounds.

### What makes a scenario fail by itself

Rusty Nether Ores' scenarios failed for these reasons while the port was right. Rule them out before touching the port, and never loosen a check the Java supports.

- **Leftovers from the scenario before.** A patch is cleared, not what lies around it: an effect that reaches 10 blocks finds the neighbour's blocks. Clear the effect's whole reach at the start (`fill ... replace <block>`, with a block nothing can hide in or react to), wait, then kill what that freed. Such a failure shows only when the scenarios play in order, so replay the pair (`--only "first name|second name"`), not the failing one alone. An explosion or fuse still running counts too: wait for it to end.
- **Speed.** `make e2e-mod` runs at 20 ticks a second, `scripts/qa/suite.sh` at 60. A scenario that counts ticks sets `tick rate 20` itself.
- **Games side by side.** Each game takes one of the machine's places (`REKKIT_GAMES`, by default two for every three processor threads) and waits only when all are taken; games of several mods, suites and one build run together. So a scenario never counts on real time: wait for ticks or for a state. Only a performance test needs an idle machine: `python3 scripts/checkout.py quiet -- CMD...` runs it with no other game or build.
- **`wait` overruns.** The game runs on while the next command is sent. To look at one exact moment: `tick freeze`, act, `tick step <n>`, a `wait` long enough for the steps to play, measure, `tick unfreeze`.
- **Commands with side effects.** `/setblock` and `/fill` over a block count as removing it, so its removal behaviour runs (an ore arms, an infested block frees its mob, but what a block holds is cleared, not dropped, as in vanilla). The steps `{"setblock"}` and `{"remove"}` are not the command: they take the block and its data away with no removal behaviour at all. To test what a removed block drops, use `{"break"}` or `{"command": "setblock x y z minecraft:air destroy"}`.
- **The world stands still.** The time is day and does not advance, and no mob spawns by itself. A scenario may change that (`time set midnight`, `gamerule spawn_mobs true`); it is put back after it. A command the game cannot read fails the run in every stage.
- **A frozen game.** `{"command": "tick step N"}` ends when the server has run its N ticks; a check of what the player's screen shows still needs a short wait. `/give` while the game is frozen leaves an item entity on the ground.
- **Commands without effect.** `/kill` and `/tp` do nothing to a mod's own entity that is not living (ticket `horizon-kill-general`): wait for it to finish instead.
- **Mobs move and hide.** Summon them with slowness or between walls, on a floor they cannot enter (obsidian, not stone or netherrack), and measure before they wander off.
- **The player dies or is pushed.** Resistance level 4 where the scenario hurts them; creative where it does not matter.
- **Other mods.** Say `with` or `without`, and build the game with exactly those mods.
- **Too small a patch.** Declare `area` (`[w, d]`, or `[w, d, height]`) for everything the scenario places.
- **Experience.** At a low level a few points roll over into the next one and the count of points drops: start at `experience set @s 46 levels` and `0 points`, where a level takes 256.
- **A random world.** A new Nether chunk may have no netherrack at y 32 to 63: count what is there first, or look at several chunks.

### Multiblocks, rituals and networks

A contract's `"multiblocks"` (in the outline or a block's contract file) is a structure and what it does; contract-check and the harness turn each into scenarios (level 4 unless it says, its `covers` counting for each):

- **built**, in every one of its `rotations` (`[0, 90, 180, 270]`: positions, `facing`, wire sides and `axis` all turned): `before` steps, the `build`, its `trigger` (a right-click with the ritual's dagger, a `use`, a `key`; `"player": "last"` makes the last block's placement the trigger), `wait` ticks, then the `formed` checks; then, with `broken`, one block (`"break": [x,y,z]`, default the first) mined by a player and the `broken` checks;
- **one block missing** (`incomplete`): the same build without one block (`"omit"`, default the first), the same trigger, and the `incomplete` checks: nothing forms, nothing is summoned, no power flows.

```json
"multiblocks": [{
  "name": "wither altar", "covers": ["summons the wither"], "rotations": [0, 90],
  "build": {"layers": [[".S."], ["SSS"], ["KKK"]], "player": "last", "at": [0, 0, 1],
            "key": {"S": "minecraft:soul_sand", "K": "minecraft:wither_skeleton_skull"}},
  "before": [{"command": "difficulty normal"}],
  "formed": [{"expect_entity": ["minecraft:wither", ">=1"]}],
  "incomplete": [{"expect_entity": ["minecraft:wither", "==0"]}]
}, {
  "name": "solar panel powers a machine through wire", "covers": ["powers machines through wire"], "rotations": [0, 90, 180, 270],
  "build": {"layers": [["CWWM"]], "key": {"C": "rustpower_2:solar_panel", "W": "rustpower_2:blue_alloy_wire",
                                          "M": "rustpower_2:alloy_furnace[facing=north]"}},
  "before": [{"command": "time set noon"}], "wait": 200,
  "formed": [{"data": [3, 0, 0, "Energy"], "save": "e1"}, {"wait": 40}, {"data": [3, 0, 0, "Energy"], "save": "e2"},
             {"expect_value": "$e2 > $e1"}],
  "break": [1, 0, 0],
  "broken": [{"data": [3, 0, 0, "Energy"], "save": "e3"}, {"wait": 40}, {"data": [3, 0, 0, "Energy"], "save": "e4"},
             {"expect_value": "$e4 <= $e3"}],
  "incomplete": [{"data": [3, 0, 0, "Energy"], "save": "e"}, {"expect_value": "$e == 0"}]
}]
```

A ritual is the same shape: chalk cells `{"item": "mod:white_chalk", "by_player": true}` around a centre, the trigger a `use` of the activating item on the centre (or `"player": "last"`), `formed` an `expect_entity` for the mob it summons (or `expect_effect`, `expect_message`), `incomplete` that nothing came. Each scenario starts on peaceful; set `difficulty` in `before` when the original refuses to summon on peaceful. Whatever it summons is killed before the next scenario.

Measure against the same thing without the item, so the test holds whatever the base values are. Quantum armor, for example:

```json
{"name": "quantum armor", "for": ["quantum_boots", "quantum_bodyarmor"], "level": 2,
 "covers": ["jumps higher", "absorbs nearly all damage"], "steps": [
  {"jump_height": true, "save": "bare"}, {"damage": 10, "save": "hit_bare"},
  {"equip": "inrustrialcraft_2:quantum_boots[custom_data={charge:1000000}]", "slot": "feet"},
  {"jump_height": true, "save": "boots"}, {"expect_value": "$boots >= $bare * 2"},
  {"equip": "inrustrialcraft_2:quantum_bodyarmor[custom_data={charge:1000000}]", "slot": "chest"},
  {"damage": 10, "save": "hit_armored"}, {"expect_value": "$hit_armored <= $hit_bare * 0.2"}]}
```

---

## 4. Phase 1 vs. Phase 2 Execution Flow

### Phase 1: Single-Mod Isolated Run (`make e2e-mod MOD=<id>`)
1. Packs `<id>.hmod` and `<id>.hnmod`.
2. Creates a clean `HORIZON_HOME` with **only** `mod.<id>:true`.
3. Launches `horizon-client` (`--offscreen`), creates a superflat test world (`open "E2E_<id>" 1 creative`), and runs Stages 1–7 at origin plot `(0, 64, 0)`.
4. Asserts zero errors in the game log (`c.log`) and saves verification screenshots to `target/e2e-report/isolated/<id>/`.

### Phase 2: All-Mods Compatibility Run (`make e2e-all-mods`)
1. **Static Compatibility Gate**:
   * **Namespace Clash Check**: Verifies no two mods claim the same namespace in `horizon-mod.toml` (`horizon_mods::content::clash`).
   * **Tag & Recipe Audit**: Verifies no mod uses `"replace": true` on shared `data/minecraft/tags/` or `data/c/tags/` tags, and checks for unintended recipe pattern collisions.
   * **Native Hook Chaining Audit**: Verifies every native mixin in `mods/*/native/mixins/<id>/` guards its `native_hooks.rs` entrypoints with its own block/item namespace check (`if block == "mymod:..."` and `if entity.is_none()`) so one mod never swallows another mod's hook call.
   * **Horizon Revision Alignment**: Verifies all `native/horizon-native.json` manifests pin compatible `horizon` and `mixins` revisions and `hooks` API version.
2. **Live Multi-Mod World Execution**:
   * Creates a shared `HORIZON_HOME` with **all** `.hmod` and `.hnmod` bundles enabled (`mod.<id>:true` for every mod in `./mods/`).
   * Launches `horizon-client` (`--offscreen`) and opens a shared world (`open "E2E_All_Mods" 1 creative`).
   * Assigns each mod `i` a dedicated 32×32 world plot at `(i * 32, 64, 0)`.
   * Places **all blocks from all mods** into the world simultaneously and runs the full 7-stage action matrix across every plot while all mods tick concurrently.
   * Executes **Cross-Mod Interaction Scenarios** (e.g., placing chests/containers from Mod A adjacent to pipes/machines from Mod B and verifying `native_insert_item` and `native_with_mod_block_entity` interoperability).

---

## 5. Makefile Commands & CLI Usage

| Command | Description |
| :--- | :--- |
| `make e2e-setup [MOD=a,b] [REV=...]` | Steps 1–4 only: submodule, source, mixins, build. No game. |
| `make e2e-mod [MOD=a,b] [REV=...]` | Phase 1: one game per selected mod (default: every mod). |
| `make e2e-all-mods [MOD=a,b] [REV=...]` | Phase 2: one game with the selected mods (default: all) loaded together. |
| `make integration-test [MOD=a,b] [REV=...]` | Phase 1 + Phase 2. |
| `... DRY_RUN=1` | Package, audit and print the action plans; no submodule, build or game. |
| `ARGS="--keep-home --allow-log 'pattern' --prepare --server-jar PATH --bin-dir DIR --no-fetch --rebuild"` | Extra harness flags. |

Stage 6 skips the recipes of a mod's own machines (a contract scenario must make them) and lists them as skipped in the report; it leaves out recipes whose conditions do not hold, and names them in the log.

## Test levels

The harness reports each session by level (`levels` in summary.json, a line each in its output); every level must pass.

| Level | What | Where |
|---|---|---|
| 1 | Placement & hitbox: `/setblock`, by a player, every variant, outline = the original's shape | stage 2, every block |
| 2 | Item use: tools break and wear, items carry their NBT/components, right-click effects | contract scenarios, level 2 |
| 3 | Block function: energy, fuel, storage, GUI slots doing their job | stage 4 (slot layout) and scenarios, level 3 |
| 4 | Interaction with other blocks: wires, tubes, gates, neighbours | scenarios, level 4 |
| 5 | Persistence: the chunk saved, dropped and reloaded from disk | scenarios, level 5 (`reload_chunk`) |
| 6 | Automation & sides: hoppers and tubes through the original's sided access | scenarios, level 6 |
| 7 | All mods together | phase 2, `make e2e-all-mods` |

`make contract-check` fails while an attribute lacks a scenario of its level; `make fleet-contract` files each failure on the block's or item's bead. It also fails (`[screen]`) when several screens under `textures/gui/` are the same picture: replaced art must still fit each screen's slots and bars (`mods/<id>/art/gui.json`).

## Stock checks that cannot fit a block

Every block, item, entity and feature gets the harness's stock checks (placed by a player on stone, broken with a netherite pickaxe, summoned, placed in the air). Where one cannot fit (an ore vein in the air, a warded block mined by a stranger, a projectile summoned with no speed), name it in `planning/mods/<id>.setup.json`, with the scenario that proves the same thing in the right place:

`"covered": [{"check": "7_break_block", "of": ["arcane_door"], "by": "a survival player cannot break an arcane door, a creative one can"}]`

The harness leaves out exactly those checks and stops if the scenario does not exist. A `9_creative_menu` row counts only while the mod runs alone.
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
