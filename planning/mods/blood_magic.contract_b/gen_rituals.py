#!/usr/bin/env python3
"""Writes blood_magic's ritual contracts (writer b) from the Java.

Run: python planning/mods/blood_magic.contract_b/gen_rituals.py
Each file is one block or item; its fields merge over the outline's entry.
Java sources: assets/decompiled/BloodMagic-1.7.10-1.3.3-17 (WayofTime/alchemicalWizardry/...).
"""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
MOD = "blood_magic"
PLAYER = "{player}"  # the test player's name: the LP network is keyed by name (SubCommandNetwork)
STONE = f"{MOD}:ritual_stone"
MASTER_ID = f"{MOD}:master_ritual_stone"
IMPERFECT = f"{MOD}:imperfect_ritual_stone"
STAND = [2, 1, 0]   # the player stands here
SPOT = [2, 0, 2]    # the master stone, or the stone under test
ABOVE = [2, 1, 2]   # the block on top of SPOT
BOX = [1, 0, 1, 3, 2, 3]  # the patch around SPOT: a block placed by the player lands in here


def it(name):
    return f"{MOD}:{name}"


def sc(name, level, covers, steps, for_=None):
    d = {"name": name, "level": level, "covers": [covers], "steps": steps}
    if for_:
        d["for"] = for_
    return d


def lp_set(n):
    return {"command": f"bloodmagic network set {PLAYER} {n}"}


def lp(name):
    return {"command": f"bloodmagic network get {PLAYER}", "save": {"name": name, "regex": r"(\d+)LP"}}


def layout(c=("S", "S", "S", "S")):
    """Water layout round SPOT: c = NW, NE, SW, SE corner. 'S' stone meta 1, 'W' stone meta 2, ' ' air."""
    return {"build": {"layers": [[c[0] + " " + c[1], " M ", c[2] + " " + c[3]]],
                      "key": {"S": STONE + "[meta=1]", "W": STONE + "[meta=2]", "M": MASTER_ID},
                      "at": [1, 0, 1]}}


def activated(crystal, c=("S", "S", "S", "S"), amount=1000, bind=True):
    steps = [{"give": it(crystal), "count": 1}, {"hold": it(crystal)}]
    if bind:
        steps.append({"command": "bloodmagic bind"})
    return steps + [lp_set(amount), lp("before"), layout(c), {"wait": 2}, {"tp": STAND},
                    {"use": it(crystal), "on": SPOT}, lp("after")]


def started():
    return [{"expect_data": SPOT + [r"Active:\s*1b"]},
            {"expect_value": "$before - $after >= 500"}, {"expect_value": "$before - $after < 600"}]


def refused():
    return [{"expect_data": SPOT + [r"Active:\s*0b"]}, {"expect_value": "$before == $after"}]


def scribe(item, creative=False):
    return [{"command": "gamemode creative" if creative else "gamemode survival"},
            {"give": it(item), "count": 1}, {"hold": it(item)},
            {"setblock": SPOT + [STONE]}, {"wait": 2}]


def scribe_use(item):
    return [{"use": it(item), "on": SPOT}, {"wait": 2}]


def drop_lp(n):
    return [{"expect_value": f"$before - $after == {n}"}]


def lp_drain_setup(n=10000):
    return [{"command": "gamemode survival"}, lp_set(n), lp("before")]


def lp_after_drain(n=5000):
    return [lp("after"), {"expect_value": f"$before - $after == {n}"}]


# ---------------------------------------------------------------- blocks

RS_L1 = ("L1: a Scribe Tool (ScribeTool) right-click sets its rune type (meta = tool type) "
         "and costs one tool use, unless creative")
RS_L4 = "L4: isRuneType is true when meta equals the rune type"
RS_FOR = [STONE, MASTER_ID, "weak_activation_crystal"]
WATER_TOOL = "elemental_inscription_tool_water"

ritual_stone_scen = [
    sc("scribe sets the rune type and costs one tool use", 1, RS_L1,
       scribe(WATER_TOOL) + scribe_use(WATER_TOOL) + [
           {"expect_block": SPOT + [STONE + r"\[meta=1\]"]},
           {"ctl": ["inventory"], "expect": r'"damage": 1'}], for_=[STONE, it(WATER_TOOL)]),
    sc("scribe in creative sets the rune type and costs no tool use", 1, RS_L1,
       scribe(WATER_TOOL, creative=True) + scribe_use(WATER_TOOL) + [
           {"expect_block": SPOT + [STONE + r"\[meta=1\]"]},
           {"ctl": ["inventory"], "expect": r'"damage": 0'}], for_=[STONE, it(WATER_TOOL)]),
    sc("a layout with one wrong-type stone does not start the ritual", 4, RS_L4,
       activated("weak_activation_crystal", c=("S", "S", "S", "W")) + refused(), for_=RS_FOR),
    sc("a layout of matching stones starts the ritual", 4, RS_L4,
       activated("weak_activation_crystal") + started(), for_=RS_FOR),
]

MS_L3 = "L3: right-click with an activation crystal (ActivationCrystal) starts the ritual in the TE; the crystal's level and owner are passed"
MS_BREAK = "L3: breaking or exploding it calls useOnRitualBroken / useOnRitualBrokenExplosion on the TE"
MS_FOR = [MASTER_ID, "weak_activation_crystal"]
master_scen = [
    sc("a bound weak crystal starts the water ritual and pays its 500 LP", 3, MS_L3,
       activated("weak_activation_crystal") + started(), for_=MS_FOR),
    sc("a crystal whose owner has 100 LP does not start it", 3, MS_L3,
       activated("weak_activation_crystal", amount=100) + refused(), for_=MS_FOR),
    sc("an unbound crystal does not start the ritual", 3, MS_L3,
       activated("weak_activation_crystal", bind=False) + refused(), for_=MS_FOR),
    sc("breaking an active master stone removes it", 3, MS_BREAK,
       activated("weak_activation_crystal") + started() + [
           {"break": SPOT}, {"wait": 2}, {"expect_block": SPOT + ["minecraft:air"]}], for_=MS_FOR),
]

A1 = ("L3: a player right-click reads the block above it: four cases (water: thunderstorm; one block: "
      "spawns a zombie and gives it potions; one: sets the time to night; one: gives the player a potion); "
      "the first three drain network LP unless creative or disabled")
A2 = "L3: returns false (no GUI) in every case"
A3 = "L4: right-click with water above rains and strikes lightning (network drain unless creative)"
A4 = "L4: right-click with block field_150368_y above sets time to the next 13800 mark (drain)"
A5 = "L4: right-click with block field_150357_h above gives the clicker resistance amp 1 for 1200 ticks"
COBBLE = "minecraft:cobblestone"
IMP_FOR = [IMPERFECT]


def imp(above, creative=False):
    return [{"command": "gamemode creative" if creative else "gamemode survival"},
            {"setblock": SPOT + [IMPERFECT]}, {"setblock": ABOVE + [above]}, {"tp": STAND}]


imperfect_scen = [
    sc("water above drains 5000 LP from the clicker", 3, A1,
       imp("minecraft:water") + lp_drain_setup()[1:] + [{"interact": SPOT}, {"wait": 2}] + lp_after_drain(), IMP_FOR),
    sc("coal block above spawns a zombie and drains 5000 LP", 3, A1,
       [{"command": "difficulty normal"}] + imp("minecraft:coal_block") + lp_drain_setup()[1:] +
       [{"interact": SPOT}, {"wait": 2}, {"expect_entity": ["minecraft:zombie", ">=1"], "radius": 6}]
       + lp_after_drain(), IMP_FOR),
    sc("creative clicker is not drained", 3, A1,
       imp("minecraft:water", creative=True) + [lp_set(10000), lp("before"), {"interact": SPOT}, {"wait": 2},
                                                lp("after"), {"expect_value": "$before == $after"}], IMP_FOR),
    sc("nothing above: returns false, the held block goes on top", 3, A2,
       [{"command": "gamemode creative"}, {"setblock": SPOT + [IMPERFECT]}, {"give": COBBLE, "count": 1},
        {"hold": COBBLE}, {"tp": STAND}, {"use": COBBLE, "on": SPOT}, {"wait": 2},
        {"expect_blocks": BOX + [COBBLE, ">=1"]}], IMP_FOR),
    sc("water above: returns true, the held block is not placed", 3, A2,
       [{"command": "gamemode creative"}, {"setblock": SPOT + [IMPERFECT]}, {"setblock": ABOVE + ["minecraft:water"]},
        {"give": COBBLE, "count": 1}, {"hold": COBBLE}, {"tp": STAND}, {"use": COBBLE, "on": SPOT},
        {"wait": 2}, {"expect_blocks": BOX + [COBBLE, "==0"]}], IMP_FOR),
    sc("water above rains and strikes lightning, drains 5000 LP", 4, A3,
       imp("minecraft:water") + lp_drain_setup()[1:] + [{"interact": SPOT}, {"wait": 2},
                                                        {"expect_entity": ["minecraft:lightning_bolt", ">=1"], "radius": 6}]
       + lp_after_drain(), IMP_FOR),
    sc("lapis above sets the time to the next 13800 mark", 4, A4,
       imp("minecraft:lapis_block") + lp_drain_setup()[1:] + [
           {"command": "time set 6000"}, {"interact": SPOT}, {"wait": 2},
           {"command": "time query daytime", "save": {"name": "t", "regex": r"(\d+)"}},
           {"expect_value": "$t >= 13800"}, {"expect_value": "$t < 14000"}] + lp_after_drain(), IMP_FOR),
    sc("bedrock above gives the clicker resistance for 1200 ticks", 4, A5,
       imp("minecraft:bedrock") + lp_drain_setup()[1:] + [{"interact": SPOT}, {"wait": 2},
                                                          {"expect_effect": "(?i)resistance"}]
       + lp_after_drain(), IMP_FOR),
]

# ---------------------------------------------------------------- items

TOOLS = [
    # name, meta (ink type), ink wording of the outline, java
    ("elemental_inscription_tool_water", 1, "L3: ink type water, uses 10 LP per scribe", "WaterScribeTool (ScribeTool(1))"),
    ("elemental_inscription_tool_fire", 2, "L3: ink type fire, 10 LP per scribe", "FireScribeTool (ScribeTool(2))"),
    ("elemental_inscription_tool_earth", 3, "L3: ink type earth, 10 LP per scribe", "EarthScribeTool (ScribeTool(3))"),
    ("elemental_inscription_tool_air", 4, "L3: air ink, 10 LP per scribe", "AirScribeTool (ScribeTool(4), AirScribeTool.java:9)"),
    ("elemental_inscription_tool_dusk", 5, "L3: ink type dusk, 10 LP per scribe", "DuskScribeTool (ScribeTool(5))"),
    ("elemental_inscription_tool_dawn", 6, "L3: ink type dawn, 10 LP per scribe", "DawnScribeTool (ScribeTool(6))"),
]
DUR = "L2: durability 10"


def tool_scenarios(name, meta, ink):
    f = [STONE, it(name)]
    return [
        sc(f"scribe sets the stone to ink type {meta}", 3, ink,
           scribe(name) + scribe_use(name) + [{"expect_block": SPOT + [STONE + rf"\[meta={meta}\]"]}], f),
        sc("scribe costs no LP", 3, ink,
           [{"command": "gamemode survival"}, lp_set(1000), lp("before"), {"give": it(name), "count": 1},
            {"hold": it(name)}, {"setblock": SPOT + [STONE]}, {"wait": 2}, {"use": it(name), "on": SPOT},
            {"wait": 2}, lp("after"), {"expect_value": "$before == $after"}], f),
        sc("ten scribes wear the tool to durability 10, the eleventh is refused", 2, DUR,
           scribe(name) + [{"use": it(name), "on": SPOT}] * 10 + [{"wait": 2},
                                                                  {"ctl": ["inventory"], "expect": r'"damage": 10'},
                                                                  {"use": it(name), "on": SPOT}, {"wait": 2},
                                                                  {"ctl": ["inventory"], "expect": r'"damage": 10'}],
           f),
        sc("right-click in the air repairs one use", 2, DUR,
           scribe(name) + scribe_use(name) + [{"use_item": 1}, {"wait": 2},
                                              {"ctl": ["inventory"], "expect": r'"damage": 0'}], f),
    ]


RD_L3 = "L3: LP use 100 per use"
ritual_diviner_scen = [
    sc("placing a rune from the diviner costs 100 LP", 3, RD_L3,
       [{"command": "gamemode survival"}, lp_set(1000), lp("before"),
        layout(("S", "S", " ", "S")), {"wait": 2},
        {"give": STONE, "count": 1}, {"give": it("ritual_diviner"), "count": 1}, {"hold": it("ritual_diviner")},
        {"tp": STAND}, {"use": it("ritual_diviner"), "on": SPOT}, {"wait": 2},
        {"expect_block": [1, 0, 3, STONE + r"\[meta=1\]"]}, lp("after"),
        {"expect_value": "$before - $after == 100"}], [it("ritual_diviner"), MASTER_ID, STONE]),
    sc("a diviner short of LP places nothing and the stone is lost (original quirk)", 3, RD_L3,
       [{"command": "gamemode survival"}, lp_set(50), lp("before"),
        layout(("S", "S", " ", "S")), {"wait": 2},
        {"give": STONE, "count": 1}, {"give": it("ritual_diviner"), "count": 1}, {"hold": it("ritual_diviner")},
        {"tp": STAND}, {"use": it("ritual_diviner"), "on": SPOT}, {"wait": 2},
        {"expect_block": [1, 0, 3, "minecraft:air"]}, lp("after"), {"expect_value": "$before == $after"},
        {"expect_item": [STONE, "==0"]}], [it("ritual_diviner"), MASTER_ID, STONE]),
]

RDM_L3 = "L3: dismantles a ritual (use not read)"
ritual_dismantler_scen = [
    sc("dismantling a valid ritual removes its four stones and drops them", 3, RDM_L3,
       [{"command": "gamemode survival"}, lp_set(1000), lp("before"), layout(), {"wait": 2},
        {"give": it("ritual_dismantler"), "count": 1}, {"hold": it("ritual_dismantler")}, {"tp": STAND},
        {"use": it("ritual_dismantler"), "on": SPOT}, {"wait": 40}, lp("after"),
        {"expect_blocks": [1, 0, 1, 3, 0, 3, STONE, "==0"]}, {"expect_item": [STONE, ">=4"]},
        {"expect_value": "$before - $after > 0"}], [it("ritual_dismantler"), MASTER_ID, STONE]),
]

CRYSTAL_L3 = "L3: LP use 100"
CRYSTALS = [
    ("weak_activation_crystal", "Weak Activation Crystal", "AlchemicalWizardry:activationCrystalWeak", "activationCrystal:0"),
    ("awakened_activation_crystal", "Awakened Activation Crystal", "AlchemicalWizardry:activationCrystalAwakened", "activationCrystal:1"),
    ("creative_activation_crystal", "Creative Activation Crystal", "AlchemicalWizardry:activationCrystalCreative", "activationCrystal:2"),
]

ROUTING = [
    ("input_routing_focus", "Input Routing Focus", "AlchemicalWizardry:InputRoutingFocus", "InputRoutingFocus (class not read)",
     ["L2: sprite InputRoutingFocus", "L3: routing limit default is 0 (RoutingFocusLogicLimitDefault)", "L3: not read"]),
    ("default_output_routing_focus", "Default Output Routing Focus", "AlchemicalWizardry:OutputRoutingFocus", "RoutingFocus, meta 0",
     ["L2: sprite OutputRoutingFocus", "L3: routing limit default is 0 (RoutingFocusLogicLimitDefault)", "L3: routing logic LimitDefault"]),
    ("output_routing_focus_moditem", "Output Routing Focus (ModItem)", "AlchemicalWizardry:OutputRoutingFocusModItems", "RoutingFocus, meta 1",
     ["L2: sprite OutputRoutingFocusModItems", "L3: routing logic LimitModItems"]),
    ("output_routing_focus_ignore_meta", "Output Routing Focus (Ignore Meta)", "AlchemicalWizardry:OutputRoutingFocusIgnMeta", "RoutingFocus, meta 2",
     ["L2: sprite OutputRoutingFocusIgnMeta", "L3: routing logic LimitIgnMeta"]),
    ("output_routing_focus_matchnbt", "Output Routing Focus (MatchNBT)", "AlchemicalWizardry:OutputRoutingFocusMatchNBT", "RoutingFocus, meta 3",
     ["L2: sprite OutputRoutingFocusMatchNBT", "L3: routing logic LimitMatchNBT"]),
    ("output_routing_focus_global", "Output Routing Focus (Global)", "AlchemicalWizardry:OutputRoutingFocusGlobal", "RoutingFocus, meta 4",
     ["L2: sprite OutputRoutingFocusGlobal", "L3: routing logic LimitGlobal"]),
]
ROUTING_NOTE = ("No scenario: the routing logic is seen only through ritual_phantom_hands (not this ticket). "
                "The logic classes are not read. Sprite: contract-check's pixel compare.")


def block(id_, name, java, shape, faces, scen, notes, tile_entity=None):
    d = {"id": id_, "name": name, "java": java, "shape": shape, "facing": "none", "faces": faces,
         "gui": None, "energy": None}
    if tile_entity:
        d["tile_entity"] = tile_entity
    d["notes"] = notes
    d["scenarios"] = scen
    return d


def item(id_, name, java, sprite, durability, use, scen, notes):
    return {"id": id_, "name": name, "java": java, "sprite": sprite, "max_stack": 1,
            "durability": durability, "use": use, "notes": notes, "scenarios": scen}


def contracts():
    out = {}
    out["ritual_stone"] = block(
        "ritual_stone", "Ritual Stone", "RitualStone meta 0-6 (registry ritualStone)", "full",
        {"all": "AlchemicalWizardry:RitualStone"}, ritual_stone_scen,
        "Java RitualStone.java:56-79. Scribe needs damage < max (10) or max 0; each non-creative use adds 1 damage "
        "and sets meta = tool type. No LP is charged (no syphon in this method). Per-meta sprites: WaterRitualStone, "
        "FireRitualStone, EarthRitualStone, AirRitualStone, DuskRitualStone, LightRitualStone (meta 0-6 in that order "
        "with RitualStone). Sprite faces are icon names: png paths not read.")
    out["master_ritual_stone"] = block(
        "master_ritual_stone", "Master Ritual Stone", "BlockMasterStone (registry masterStone)", "full",
        {"all": "AlchemicalWizardry:MasterStone"}, master_scen,
        "BlockMasterStone.java:19-74. Right-click with an ActivationCrystal (not sneaking) calls "
        "TEMasterStone#activateRitual (TEMasterStone.java:173-243): charges the ritual's activation cost "
        "(Rituals.getCostForActivation, 500 for AW001Water) once, from the owner's network, after startRitual is true. "
        "Breaking calls useOnRitualBroken (BREAK_MRS, func_149681_a, lines 32-39); explosion calls "
        "useOnRitualBrokenExplosion (EXPLOSION, lines 41-47, TEMasterStone 253-255). The block does not explode itself. "
        "Explosion scenario not written: the harness cannot force a blast over one block. Ritual_* attributes belong to the ritual tickets.",
        tile_entity="TEMasterStone")
    out["imperfect_ritual_stone"] = block(
        "imperfect_ritual_stone", "Imperfect ritual stone", "ImperfectRitualStone (registry imperfectRitualStone)", "full",
        {"all": "AlchemicalWizardry:ImperfectRitualStone"}, imperfect_scen,
        "ImperfectRitualStone.java:33-97. Block above: still water (Blocks water) -> rain + lightning, returns true; "
        "coal_block (field_150402_ci) -> zombie with potions, returns true; lapis_block (field_150368_y) -> lightning and "
        "time to the next 13800 mark, returns false; bedrock (field_150357_h) -> lightning and Resistance amp 1 for 1200 "
        "ticks to the clicker, returns false. Costs: BloodMagicConfiguration.java:285-288, 5000 each (default); blacklist "
        "flags default false (177-180). Drains the clicker's network, skipped in creative. Outline said 'returns false in "
        "every case': the Java returns true for water and zombie.")
    out["schematic_saver"] = block(
        "schematic_saver", "Schematic Saver", "BlockSchematicSaver (registry blockSchemSaver)", "full", {},
        [],
        "Shape: no bounds in class (full). Faces: none registered in class (not read). No renderer (ClientProxy). "
        "Spec says rightClickBlock writes a schematic JSON to config/BloodMagic/schematics/ and does not set the area "
        "from the side (outline wrong). UNTESTED: the file is not visible to the harness, no chat, no block change.",
        tile_entity="TESchematicSaver")
    for name, meta, ink, java in TOOLS:
        out[name] = item(
            name, "Elemental Inscription Tool: " + name.rsplit("_", 1)[1].capitalize(), java,
            "AlchemicalWizardry:" + java.split(" ")[0], 10,
            f"ink type {meta}: right-click a Ritual Stone sets its meta to {meta} and takes one durability "
            f"(not creative); right-click air repairs one use",
            tool_scenarios(name, meta, ink),
            "RitualStone.java:56-79 (scribe), ScribeTool.java:13-34 (ctor: max damage 10, energyUsed 10 unused on this "
            "path; air right-click: checkAndSetItemOwner then damage-1). The outline's '10 LP per scribe' is wrong: the "
            "scribe charges durability only. Sprite: contract-check.")
    out["ritual_diviner"] = item(
        "ritual_diviner", "Ritual Diviner", "ItemRitualDiviner", "AlchemicalWizardry:RitualDiviner", None,
        "on a master stone places the current ritual's rune stones, one per use, from the inventory; sneak + swing cycles the ritual",
        ritual_diviner_scen,
        "ItemRitualDiviner.java:35-41 (energyUsed 100), 127-150 (use). Placement (152-215) read in the spec only, "
        "not re-read here. Test assumes the key AW001Water (default not read). Stone counts on sneak: tooltip, not tested. "
        "Quirk: the stone leaves the inventory before the syphon, so a failed syphon consumes a stone (kept, tested).")
    out["ritual_dismantler"] = item(
        "ritual_dismantler", "Ritual Dismantler", "ItemRitualDismantler", "AlchemicalWizardry:ritual_dismantler", None,
        "right-click the master stone of a valid ritual: its ritual stones are removed and dropped at the player",
        ritual_dismantler_scen,
        "ItemRitualDismantler.java:38-40 (use: checkAndSetItemOwner and breakRitualStoneAtMasterStone), 42-73 (each "
        "RitualStone component removed when the syphon of getEnergyUsed succeeds or in creative; drops ritual stone "
        "items). The dismantler's own energyUsed (ctor) not read: the LP test only checks a decrease.")
    for name, disp, sprite, java in CRYSTALS:
        meta = {"weak_activation_crystal": 0, "awakened_activation_crystal": 1, "creative_activation_crystal": 2}[name]
        out[name] = item(
            name, disp, f"ActivationCrystal, meta {meta} (registry activationCrystal:{meta})", sprite, None,
            "activation crystal of level " + ("1" if meta == 0 else "2" if meta == 1 else "max") +
            ": right-click a master ritual stone starts its ritual; the test binds it before use",
            [sc("starts the water ritual and pays its 500 LP, no 100 LP extra", 3, CRYSTAL_L3,
                activated(name) + started(), for_=[name, MASTER_ID])],
            "ActivationCrystal.java:20-30 (ctor energyUsed 100), 87-89 (level: meta 0 -> 1, 1 -> 2, 2+ -> MAX). "
            "The 100 is not charged by TEMasterStone#activateRitual (500 charged instead). The outline's 'LP use 100 "
            "per use' is contradicted by the Java; the scenario asserts the Java: between 500 and 600.")
    for name, disp, sprite, java, attrs in ROUTING:
        out[name] = item(name, disp, java, sprite, None,
                         "routing focus item (RoutingFocus ctor); its routing logic runs in the phantom hands ritual",
                         [], ROUTING_NOTE + " Attributes: " + "; ".join(attrs) + ".")
    return out


def main():
    for id_, data in contracts().items():
        (HERE / f"{id_}.json").write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        print("wrote", id_)


if __name__ == "__main__":
    main()
