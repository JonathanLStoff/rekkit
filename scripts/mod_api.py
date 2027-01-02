#!/usr/bin/env python3
"""The mod API sheet: what a Rekkit mod can do on Horizon, with proof.

  python scripts/mod_api.py find armour damage   the functions whose name or description has all these words
  python scripts/mod_api.py show living_damage_pre [more names]   signature and full description
  python scripts/mod_api.py write [--rev REV]    regenerate planning/mod-api.md and planning/mod-api-index.txt

The index is read from Horizon's own declarations (crates/horizon-mod-vocab), one line for each function. PROOF is a
line of one of our mods that uses it: "ours" when that mod is finished (played in the game), "code" when it only compiles.
"engine" means Horizon declares it and none of our mods uses it yet: it exists, so try it before you report a gap.
"""
import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VOCAB = "crates/horizon-mod-vocab/src"
INDEX = ROOT / "planning/mod-api-index.txt"
SHEET = ROOT / "planning/mod-api.md"
FINISHED = ("inrustrialcraft_2", "equivalent_rust_2", "applied_energistics", "buildrust", "computercraft", "rustpower_2",
            "rustyrails", "not_enough_items")
# A host function `living_set_equipment` is called as `living.set_equipment(...)`.
PREFIXES = ("living_", "entity_", "level_", "player_", "block_entity_", "item_", "menu_", "server_", "mob_")

# The questions workers keep asking, by section: (question, the API functions, (file of ours, text in it) or None, note).
# `write` refuses a row whose function or text is not there, so a row here is always true.
Row = tuple[str, tuple[str, ...], tuple[str, str] | None, str]
QUESTIONS: list[tuple[str, list[Row]]] = [
    ("Blocks", [
        ("act on a right click on its block", ("use_item_on", "use_without_item"),
         ("mods/applied_energistics/hooks/src/glue/blocks.rs", "fn use_item_on("), "both run for one click: act in one"),
        ("place with a facing or its own state, hear a placement",
         ("state_for_placement", "set_placed_by", "on_place", "entity_place"),
         ("mods/applied_energistics/hooks/src/glue/blocks.rs", "fn state_for_placement("),
         "answer `Some(Some(state))`; `set_placed_by` has the placer and the stack"),
        ("hear or cancel a player's break", ("break_block", "on_destroyed_by_player"),
         ("mods/equivalent_rust_2/hooks/src/lib.rs", "fn break_block("), "set `canceled` to keep the block"),
        ("change mining speed or what a tool harvests", ("player_break_speed", "player_harvest_check"),
         ("mods/equivalent_rust_2/hooks/src/lib.rs", "fn player_break_speed("), ""),
        ("break a block with a chosen tool (silk touch, fortune)", ("level_destroy_block", "level_block_drops"),
         ("mods/buildrust/hooks/src/glue/quarry.rs", ".destroy_block("),
         "the `tool`'s enchantments decide the drops; `level_block_drops` only lists them"),
        ("change what a creature or block drops", ("living_drops", "loot_drops", "block_drops"),
         ("mods/computercraft/hooks/src/lib.rs", "fn block_drops("), ""),
        ("set a block or one property", ("level_set_block", "set_block_property"),
         ("mods/rustpower_2/hooks/src/glue/frames.rs", "level.set_block(game.host"), ""),
        ("react to a neighbour's change", ("neighbor_changed", "neighbor_changed_v2"),
         ("mods/buildrust/hooks/src/glue/ground_gen.rs", "fn neighbor_changed_v2("), "only `_v2` writes blocks"),
        ("give or read redstone power", ("is_signal_source", "block_signal", "level_signal", "level_best_neighbor_signal"),
         ("mods/applied_energistics/hooks/src/glue/blocks.rs", "fn block_signal("), ""),
        ("answer a comparator", ("has_analog_output", "analog_output"),
         ("mods/blood_magic/hooks/src/glue/altar.rs", "fn analog_output("), ""),
        ("run a block later", ("schedule_block_tick", "tick_block", "random_tick", "schedule_task", "scheduled_task"),
         ("mods/rustpower_2/hooks/src/lib.rs", "fn tick_block("), "`schedule_task` for work not tied to a block"),
        ("give a block thin or changing boxes", ("block_entity_set_shapes",),
         ("mods/buildrust/hooks/src/glue/pipe_kit.rs", "entity.set_shapes(game.host"), "a fixed shape is content json"),
        ("check a multiblock", ("Pattern.new",),
         ("crates/rekkit_core/src/lib.rs", "pub mod multiblock"),
         "`mod_api::Pattern` for layers and rotations, `rekkit_core::multiblock` for boxes"),
        ("draw a moving or custom block (the original's TESR)", ("block_entity_submit",),
         ("mods/applied_energistics/hooks/src/glue/blocks.rs", "fn block_entity_submit("), ""),
    ]),
    ("Block entities, inventories, fluids, energy", [
        ("tick a block and keep its data", ("block_entity_ticks", "block_entity_tick"),
         ("mods/blood_magic/hooks/src/glue/altar.rs", "fn block_entity_tick("),
         "saved with the chunk"),
        ("read or write another block's saved data", ("block_entity_data", "block_entity_merge_data"),
         ("mods/computercraft/hooks/src/glue/turtle_acts.rs", ".merge_data(game.host"),
         "`rekkit_hooks::machine::load` and `store` keep a struct in it"),
        ("send its data to clients", ("block_entity_update_tag", "block_entity_sync"),
         ("mods/applied_energistics/hooks/src/glue/blocks.rs", "fn block_entity_update_tag("), "clients get only what `tag` is set to"),
        ("declare slots and the sides automation reaches", ("block_container", "block_container_facing", "can_place_item"),
         ("mods/buildrust/hooks/src/glue/hopper.rs", "r.block_container("),
         "`ModContainer { slots, menu, inputs, outputs, faces }`; hoppers and pipes obey it"),
        ("move items in or out of a neighbour by side", ("container_kind_space", "container_insert_kind", "container_extract"),
         ("mods/rustyrails/hooks/src/glue/structures.rs", "capability(host, &ITEMS"), "or its `ITEMS` handler, as here"),
        ("answer ahead of the game (a multiblock's master, a refused take)", ("block_entity_capability_before_game",),
         ("mods/rustyrails/hooks/src/glue/structures.rs", "r.block_entity_capability_before_game("), ""),
        ("hold fluids in tanks", ("block_fluids", "fluid_tank", "fluid_tank_insert", "fluid_tank_extract"),
         ("mods/rustyrails/hooks/src/glue/boilers.rs", "-> ModFluidTanks {"),
         "`ModFluidTanks { tanks, inputs, outputs, filters }`, in mB; `rekkit_hooks::machine::tank` reads one"),
        ("give or take EU, RF or MJ", ("block_entity_capability",),
         ("mods/inrustrialcraft_2/hooks/src/glue/eu.rs", "r.block_entity_capability(&EU"),
         "shared keys only: `rekkit_hooks::eu::EU`, `EU_ITEM`, `rf::RF`, `power::MJ`; a neighbour's: `eu::tile`, "
         "`rf::receiver`, `power::receiver`"),
        ("join other mods' pipes, tubes and cables", ("block_entity_capability",),
         ("mods/buildrust/hooks/src/glue/pipes.rs", "conduit::ITEM_CONDUIT"),
         "`rekkit_hooks::conduit`: `ITEM_CONDUIT`, `FLUID_CONDUIT`, `item_joins`, `neighbor_mask`"),
        ("open its block's screen", ("screen", "screen_draw_v2", "screen_click", "menu_button", "screen_pos"),
         ("mods/buildrust/hooks/src/glue/auto_workbench.rs", "fn screen("),
         "the server asks `screen` too: a slot it hides is not in the menu"),
        ("open a menu from an item, entity or command",
         ("player_open_mod_menu", "player_back_mod_menu_slots", "menu_screen"),
         ("mods/applied_energistics/hooks/src/glue/windows.rs", ".open_mod_menu(host"), "its slots show empty until `player_back_mod_menu_slots`"),
        ("limit a slot, route a shift-click", ("menu_slot_rules", "menu_quick_move"),
         ("mods/applied_energistics/hooks/src/glue/pages.rs", "fn menu_slot_rules("), ""),
    ]),
    ("Items and recipes", [
        ("act when an item is used", ("use_on", "use_item"),
         ("mods/applied_energistics/hooks/src/glue/clicks.rs", "fn use_on("), "`use_on` on a block, `use_item` in the air"),
        ("keep data on a stack", ("ItemStack.components", "ItemStack.set_components"),
         ("mods/rustyrails/hooks/src/glue/loaders.rs", "bridge::set_custom_data(item"),
         "`rekkit_hooks::bridge::custom_data` and `set_custom_data` (`minecraft:custom_data`)"),
        ("add tooltip lines", ("tooltip", "item_tooltip"),
         ("mods/inrustrialcraft_2/hooks/src/glue/consumables.rs", "fn tooltip("), "client side"),
        ("swap an item's model by its state", ("item_model_range_property", "item_model_select_property"),
         ("mods/computercraft/hooks/src/glue/turtle.rs", "minecraft:custom_model_data"),
         "or set `minecraft:custom_model_data` and select on it in the item's model json"),
        ("look a recipe up from code", ("level_recipe_for", "recipes_of_type"),
         ("mods/rustpower_2/hooks/src/glue/table.rs", ".recipe_for(&*game.host"),
         "matches without consuming; a machine's recipe type is content json"),
        ("use a shared material in a recipe", (),
         ("mods/blood_magic/content/data/blood_magic/recipe/gusty_core.json", "\"#c:gems/diamond\""),
         "a tag needs the `#`; without it the recipe is skipped with only a log line"),
    ]),
    ("Entities and players", [
        ("lower or cancel the damage a wearer takes", ("living_incoming_damage", "living_damage_pre"),
         ("mods/inrustrialcraft_2/hooks/src/lib.rs", "fn living_incoming_damage("), "`living_damage_pre` runs after armour and enchantments"),
        ("read and write worn armour", ("living_equipment", "living_set_equipment"),
         ("mods/inrustrialcraft_2/hooks/src/glue/armour.rs", "living.set_equipment(host, slot"),
         "write the new stack first; keep the old one on an error"),
        ("raise a player's max health", ("living_set_attribute_base", "living_add_attribute_modifier"),
         None, "attribute `minecraft:max_health`"),
        ("list players and creatures near a point", ("level_entities_in",),
         ("mods/blood_magic/hooks/src/glue/acts.rs", ".entities_in(host, min, max)"), "works from a block entity's tick"),
        ("keep its own data on a player", ("player_persistent_data", "player_set_persistent_data"),
         ("mods/equivalent_rust_2/hooks/src/glue/bags.rs", "persistent_data("), "saved with the player"),
        ("tell a player something", ("player_tell",),
         ("mods/inrustrialcraft_2/hooks/src/glue/armour.rs", ".tell(game.host"), "also from a hook, for the acting player"),
        ("hear login, respawn, death", ("player_logged_in", "player_respawned", "living_death"),
         ("mods/not_enough_items/hooks/src/lib.rs", "fn player_logged_in("), ""),
        ("tick every entity of a kind", ("entity_tick_listened", "entity_tick_pre", "player_tick_post"),
         ("mods/equivalent_rust_2/hooks/src/lib.rs", "fn entity_tick_pre("), ""),
        ("spawn an entity", ("level_spawn_entity",),
         ("mods/icbm/hooks/src/glue/movers.rs", ".spawn_entity("), ""),
        ("show a floating block, item or text", ("level_spawn_entity", "display"),
         ("mods/icbm/hooks/src/glue/movers.rs", "\"minecraft:block_display\""), "spawn the display entity, narrow it with `display`"),
        ("throw a projectile, hear its hit", ("spawn_projectile_from_rotation", "projectile_impact", "hears_projectile_impacts"),
         ("mods/equivalent_rust_2/hooks/src/glue/projectile.rs", ".spawn_projectile_from_rotation("), ""),
        ("allow, refuse or change a spawn", ("mob_spawn_placement_check", "finalize_spawn", "entity_join_level"),
         ("mods/rustyrails/hooks/src/lib.rs", "fn entity_join_level("), ""),
        ("teleport, also between dimensions", ("entity_teleport_to", "entity_teleport_to_level"),
         ("mods/equivalent_rust_2/hooks/src/glue/density.rs", ".teleport_to("), ""),
        ("hear or stop a dimension change", ("entity_travel_to_dimension", "player_changed_dimension"), None, ""),
        ("give a status effect", ("living_add_effect",),
         ("mods/inrustrialcraft_2/hooks/src/glue/armour.rs", ".add_effect("), ""),
        ("see what a player looks at", ("entity_pick_with_fluids", "level_ray_trace_entities"),
         ("mods/equivalent_rust_2/hooks/src/glue/stone.rs", "pick_with_fluids("), ""),
        ("declare a creature", (), None,
         "content json `entity_type`: horizon/docs/modding/src/how-to/content-mods.md, the living entity type section"),
        ("draw a creature with its own body and texture", ("register_entity_renderers",), None,
         "horizon/docs/modding/src/how-to/client/entity-renderers.md; the entity json only gives the behaviour template"),
        ("make a creature hit, or act on its hit", ("mob_do_hurt_target", "living_damage_post"), None,
         "the attacker is in the event's source"),
        ("tame a creature or read its owner", ("living_owner", "living_set_tamed"), None,
         "only for kinds that can be tamed"),
    ]),
    ("World", [
        ("play a sound or particles", ("level_play_sound", "level_send_particles", "play_local_sound"),
         ("mods/equivalent_rust_2/hooks/src/glue/harvest.rs", "game.level.send_particles("), ""),
        ("read or set weather and time", ("level_is_raining", "level_set_weather", "level_day_time", "level_set_clock_time"),
         ("mods/equivalent_rust_2/hooks/src/glue/arcana.rs", ".set_weather(game.host"), ""),
        ("read or change a biome, generate ores and trees",
         ("level_biome_at", "level_set_biome", "level_place_feature", "add_feature_type", "declare_biome_modifier"),
         ("mods/equivalent_rust_2/hooks/src/glue/harvest.rs", "game.level.place_feature("),
         "ores and trees are content json; `add_feature_type` for one made in code"),
        ("keep chunks loaded", ("chunk_set_mod_forced", "level_request_chunk"),
         ("mods/buildrust/hooks/src/glue/quarry.rs", "chunk.set_mod_forced(game.host"), ""),
        ("keep data for the whole world", ("world_dir", "world_data_files"),
         ("mods/buildrust/hooks/src/glue/blueprints.rs", "world_dir()"), ""),
        ("add a command", ("register_commands", "run_mod_command"),
         ("mods/icbm/hooks/src/lib.rs", "fn register_commands("), ""),
        ("strike lightning, set off an explosion", ("level_strike_lightning", "level_explode"),
         ("mods/equivalent_rust_2/hooks/src/glue/arcana.rs", ".strike_lightning("), ""),
        ("set a fuse", ("entity_set_fuse", "entity_detonate"),
         ("mods/rustyrails/hooks/src/glue/tracks.rs", ".set_fuse("), "`entity_set_fuse` is for primed TNT only"),
        ("tell the kind of a vanilla skull", (),
         ("mods/blood_magic/src/spell/table.rs", "skeleton_skull"), "each kind is its own block id"),
    ]),
    ("Client and network", [
        ("send its own packet either way", ("payload_handlers", "ToClient.send", "ToServer.send"),
         ("mods/computercraft/hooks/src/glue/net.rs", "play_to_client_typed::<Shown>"), "the senders are made in `register`"),
        ("bind a key", ("register_key_mapping", "key_mapping_pre"),
         ("mods/equivalent_rust_2/hooks/src/glue/charged.rs", "r.register_key_mapping("), "a key is the client's: send the press in a packet"),
    ]),
]

# Facts that cost a worker a wrong turn: (the fact, its proof: (file, text in it) or the API function whose text says it).
TRAPS: list[tuple[str, tuple[str, str] | str]] = [
    ("Every hook hears every mod's blocks and items: check for your `<id>:` first.",
     ("AGENTS.md", "checks its own namespace")),
    ("In `block_entity_tick` the block entity is out of the level: use `event.entity` (`nbt`, `items`, `data`), never "
     "its position.", "block_entity_tick"),
    ("`use_item_on` and `use_without_item` both run for one click when both are defined: act in one only.",
     ("mods/blood_magic/hooks/src/glue/forge.rs", "so only one of them acts")),
    ("`use_on`, `use_item` and `player_break_speed` run on the client and the server: change the world on the server "
     "only.", "use_on"),
    ("`neighbor_changed` reads and schedules a tick; to write blocks implement `neighbor_changed_v2`.", "neighbor_changed"),
    ("`living_fall` and `can_place_item` get no host: keep what they need from an earlier tick.", "living_fall"),
    ("`hurt_enemy` is not told of a hit on a player: use `attack_entity`.", "hurt_enemy"),
    ("A hook with a switch is silent without it: `block_entity_ticks`, `entity_tick_listened`, "
     "`hears_projectile_impacts`.", "entity_tick_listened"),
    ("A declared (general) entity keeps no tags, `add_tag` does nothing: know it by its type.",
     ("planning/horizon-gaps.md", "A mod-declared general entity keeps no tags")),
    ("`entity_on_ground` is the server's; a client asks `local_is_on_ground`.",
     ("mods/inrustrialcraft_2/hooks/src/glue/motion.rs", "host.local_is_on_ground()")),
    ("Never hold a lock over a host call.", ("mods/blood_magic/hooks/src/glue/network.rs", "the lock is not held over the host call")),
    ("`find` misses a few generic helpers (`play_to_client_typed`): open the nearest row's example before you call a gap.",
     ("mods/computercraft/hooks/src/glue/net.rs", "play_to_client_typed::<Shown>")),
    ("Tests: `{\"use_item\": true}` is one click; a number is seconds held, a use every 4 ticks (`1` is about 5 uses): "
     "only for eating, drinking and bows.", ("scripts/e2e_probes.py", "[\"--hold\", secs]")),
    ("Tests: set a mod block's slots, tanks and links with `data merge block` (the glue has the key names); "
     "`/item replace block` does not reach them.",
     ("planning/horizon-gaps.md", "`/item replace block` does not reach a mod's container")),
]

# What the engine cannot do yet: (the gap, the `find` wordings that give nothing). `write` refuses one that `find` answers.
GAPS: list[tuple[str, tuple[str, ...]]] = [
    ("a rail that sets a cart's top speed", ("rail speed", "rail max")),
    ("a minecart drawn with its own model", ("minecart renderer", "minecart model")),
    ("a screen without the player's inventory rows", ("hide inventory", "inventory hidden")),
    ("a full cube with a side that is not sturdy", ("not sturdy", "set sturdy")),
]

# Gaps reported before that the API now answers: (what was missing, the function).
ANSWERED: list[tuple[str, str]] = [
    ("tool wear in a crafting grid", "crafting_remainder"), ("lowering a fall", "entity_set_fall_distance"),
    ("writing an entity's data", "entity_merge_nbt"), ("hiding a drawn block's faces", "with_hidden_faces"),
    ("spawn protection", "player_may_interact"),
]


def sources(rev: str) -> dict[str, str]:
    """Every declaration file of the API at `rev`, by path."""
    import io
    import tarfile
    raw = subprocess.run(["git", "-C", str(ROOT / "horizon"), "archive", rev, VOCAB], capture_output=True, check=True).stdout
    out = {}
    with tarfile.open(fileobj=io.BytesIO(raw)) as tar:
        for member in tar:
            name = member.name
            if member.isfile() and name.endswith(".rs") and not re.search(r"tests?\.rs$|/__private|/testing", name):
                out[name] = tar.extractfile(member).read().decode("utf-8")
    return out


def functions(path: str, text: str) -> list[dict]:
    """The documented or public functions of one file."""
    lines = text.splitlines()
    hook = "/hooks/" in path
    found, doc, owner = [], [], ""
    i, raw = 0, None
    while i < len(lines):
        line = lines[i].strip()
        if raw:  # inside a raw string of an attribute
            raw = None if raw in line else raw
        elif line.startswith("///"):
            doc.append(line[3:].strip())
        elif line.startswith("#["):
            if (m := re.search(r'r(#+)"', line)) and f'"{m[1]}' not in line[m.end():]:
                raw = f'"{m[1]}'
            elif line.count("[") > line.count("]"):  # an attribute over several lines
                attribute = [line]
                while i + 1 < len(lines) and not lines[i].strip().endswith(")]"):
                    i += 1
                    attribute.append(lines[i].strip())
                if (m := re.search(r'side = "(\w+)"', " ".join(attribute))):
                    doc.append(f"Side: {m[1]}.")
        elif m := re.match(r"(?:pub )?(?:unsafe )?(?:trait|impl)(?:<[^>]*>)? (?:\w+(?:<[^>]*>)? for )?(\w+)", line):
            owner, doc = m[1], []
        elif m := re.match(r"(pub )?(?:const )?fn (\w+)", line):
            start, signature = i, line
            while not re.search(r"[;{]\s*$", signature) and i + 1 < len(lines):
                i += 1
                signature += " " + lines[i].strip()
            if doc or m[1]:
                text_ = " ".join(doc)
                side = re.search(r"Side: ([\w, ]+)\.", text_)
                found.append({
                    "name": m[2], "kind": "hook" if hook else "call", "owner": "" if hook else owner,
                    "sig": re.sub(r"\s+", " ", re.sub(r"\s*[;{]\s*$", "", signature)).replace("( ", "(").replace(", )", ")"),
                    "side": side[1].strip() if side else "", "at": f"{path}:{start + 1}",
                    "doc": re.sub(r"\s+", " ", re.sub(r"Side: [\w, ]+\.", "", text_)).strip(),
                })
            doc = []
        elif line and not line.startswith("//"):
            doc = []
        i += 1
    return found


def our_code() -> list[tuple[str, str, int, str]]:
    """(mod, file, line, text) of every line of our mods' hooks, the finished mods first."""
    rows = []
    for path in sorted(ROOT.glob("mods/*/hooks/src/**/*.rs")) + sorted(ROOT.glob("crates/rekkit_hooks/src/**/*.rs")):
        rel = path.relative_to(ROOT).as_posix()
        mod = rel.split("/")[1]
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if not line.lstrip().startswith("//"):
                rows.append((mod, rel, number, line))
    return sorted(rows, key=lambda r: r[0] not in FINISHED)


def uses(rows: list) -> dict[str, tuple[str, str]]:
    """The first certain use of each name: `fn x` implements a hook (it takes &self), `T::x` calls a type's function, `.x`
    calls the engine (the host is its receiver or an argument). Any other `.x(` could be anyone's, so it is no proof."""
    first: dict[str, tuple[str, str]] = {}
    for at, (mod, rel, number, line) in enumerate(rows):
        following = rows[at + 1][3] if at + 1 < len(rows) and rows[at + 1][1] == rel else ""
        proof = ("ours" if mod in FINISHED else "code", f"{rel}:{number}")
        if (m := re.search(r"\bfn (\w+)\((.*)", line)) and "&self" in (m[2] or following):
            first.setdefault("fn " + m[1], proof)
        for m in re.finditer(r"\b([A-Z]\w+)::(\w+)\(", line):
            first.setdefault(f"{m[1]}::{m[2]}", proof)
        for m in re.finditer(r"([\w.]*)\.(\w+)\(([^,)]*)", line):
            if re.search(r"\bhost\b", f"{m[1]} {m[3] or following}"):
                first.setdefault("." + m[2], proof)
    return first


def table(rev: str) -> list[dict]:
    first = uses(our_code())
    rows = []
    for path, text in sorted(sources(rev).items()):
        for f in functions(path, text):
            names = [f["name"]] + [f["name"][len(p):] for p in PREFIXES if f["name"].startswith(p)]
            keys = ["fn " + f["name"]] if f["kind"] == "hook" else (
                ["." + n for n in names] if re.search(r"(Backend|BackendMut|Host|HostMut)$", f["owner"])
                else [f"{f['owner']}::{f['name']}"])
            f["proof"], f["use"] = next((first[k] for k in keys if k in first), ("engine", ""))
            rows.append(f)
    return rows


def write(rev: str) -> int:
    rows = table(rev)
    # By name and by `Owner.name`; a hook wins a name it shares with a call.
    by_kind = sorted(rows, key=lambda r: r["kind"] == "hook")
    names = {f"{r['owner']}.{r['name']}": r for r in rows if r["owner"]} | {r["name"]: r for r in by_kind}
    commit = subprocess.run(["git", "-C", str(ROOT / "horizon"), "rev-parse", "--short=7", rev], capture_output=True,
                            text=True, check=True).stdout.strip()
    index = [(r["proof"], r["kind"], f"{r['owner'] + '.' if r['owner'] else ''}{r['name']}", r["side"], r["sig"][:220],
              r["doc"][:200], r["use"] or "-", r["at"].removeprefix(VOCAB + "/")) for r in rows]
    bad: list[str] = []

    def known(what: str, calls) -> None:
        bad.extend(f"{what}: no function {c} in the API at {commit}" for c in calls if c not in names)

    def where(what: str, proof) -> str:
        """The line that proves it: the first line of ours with this text, or where the API declares a function."""
        if isinstance(proof, str):
            known(what, [proof])
            return f"`{names[proof]['at'].replace(VOCAB, 'vocab')}`" if proof in names else ""
        path, text = proof
        lines = (ROOT / path).read_text(encoding="utf-8").splitlines() if (ROOT / path).exists() else []
        at = next((n for n, line in enumerate(lines, 1) if text in line), None)
        if at is None:
            bad.append(f"{what}: {path} has no line with {text!r}")
        return f"`{re.sub(r'^mods/(\w+)/hooks/src/', r'\1/', path)}:{at}`"

    sections = []
    for heading, questions in QUESTIONS:
        body = []
        for question, calls, example, note in questions:
            known(question, calls)
            ours = where(question, example) if example else "none yet"
            body.append(f"| {question} | {', '.join(f'`{c}`' for c in calls) or '(data only)'} | {ours} | {note} |")
        sections.append(f"## {heading}\n\n| Can a mod... | API | Example | Notes |\n|---|---|---|---|\n" + "\n".join(body))
    traps = [f"- {fact} {where(fact, proof)}" for fact, proof in TRAPS]
    for gap, wordings in GAPS:  # as `find` matches
        for wording in wordings:
            hits = [r[2] for r in index if all(w in f"{r[2]} {r[4]} {r[5]}".lower() for w in wording.split())]
            if hits:
                bad.append(f"{gap}: `find {wording}` gives {', '.join(hits[:3])}; is it still a gap?")
    known("answered", [name for _, name in ANSWERED])
    if bad:
        print("\n".join(bad), file=sys.stderr)
        return 1
    INDEX.write_text("".join("\t".join(r) + "\n" for r in index), encoding="utf-8", newline="\n")
    count = {p: sum(r["proof"] == p for r in rows) for p in ("ours", "code", "engine")}
    gaps = "\n".join(f"- {gap} ({', '.join(f'`find {w}`' for w in wordings)})" for gap, wordings in GAPS)
    SHEET.write_text(f"""# What a mod can do on Horizon

Generated by `python scripts/mod_api.py write` from Horizon {commit}; the content is kept in that script. Do not edit.

**Before you report an engine gap, run `python scripts/mod_api.py find <words>`** (all words must match a name or a
description), then `python scripts/mod_api.py show <name>` for the signature and the full text. A gap is real only when
no row here covers it and `find` gives nothing for two different wordings; put both in your report. Never read
`planning/mod-api-index.txt` whole.

- `ours`: a finished mod uses it, so it works in the game ({count['ours']}).
- `code`: an unfinished mod uses it; it compiles ({count['code']}).
- `engine`: Horizon declares it and we have not used it yet; it exists, try it ({count['engine']}).

A use counts only when the line names the type, implements the hook, or passes the host. Open the line before you copy it.
A path that starts with a mod's id is under `mods/<id>/hooks/src/`; `vocab/` is `horizon/{VOCAB}/`.
A host function is called on its handle: `level_set_block` is `level.set_block(host, ..)`; so for {", ".join(f"`{p}`" for p in PREFIXES)}.

{(chr(10) * 2).join(sections)}

## Traps

{chr(10).join(traps)}

## Known real gaps

`find` gives nothing for these: work around one and report a follow-up `horizon: ...`.

{gaps}

No gap any more, beside the rows above: {"; ".join(f"{what} `{name}`" for what, name in ANSWERED)}.
""", encoding="utf-8", newline="\n")
    print(f"{len(rows)} functions at {commit}: {count}; {sum(len(q) for _, q in QUESTIONS)} questions, {len(TRAPS)} traps, "
          f"{len(GAPS)} gaps checked; {SHEET.stat().st_size} bytes")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("what", choices=("find", "show", "write"))
    parser.add_argument("words", nargs="*")
    parser.add_argument("--rev", default="HEAD", help="the Horizon commit to read (write, show)")
    parser.add_argument("--limit", type=int, default=25)
    args = parser.parse_args()
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    if args.what == "write":
        return write(args.rev)
    if not args.words:
        parser.error(f"{args.what} needs a word")
    words = [w.lower() for w in args.words]
    if args.what == "show":
        hits = [r for r in table(args.rev) if r["name"].lower() in words]
        for r in hits:
            print(f"{r['kind']} {r['owner']} {r['sig']}\n  side {r['side'] or '?'}; proof {r['proof']} {r['use']}; {r['at']}\n  {r['doc'][:1800]}\n")
        return 0 if hits else 1
    rows = [line.split("\t") for line in INDEX.read_text(encoding="utf-8").splitlines()]
    hits = [r for r in rows if all(w in f"{r[2]} {r[4]} {r[5]}".lower() for w in words)]
    order = {"ours": 0, "code": 1, "engine": 2}
    hits.sort(key=lambda r: (not all(w in r[2].lower() for w in words), order[r[0]]))
    for r in hits[:args.limit]:
        print(f"[{r[0]}] {r[1]} {r[2]} ({r[3] or '?'}) {r[5][:150]}\n    use: {r[6]}")
    print(f"{len(hits)} found" + (f", {args.limit} shown (--limit)" if len(hits) > args.limit else ""))
    return 0 if hits else 1


if __name__ == "__main__":
    sys.exit(main())
