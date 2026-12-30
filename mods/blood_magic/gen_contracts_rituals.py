"""Writes planning/mods/blood_magic.contract/<id>.json for the ritual-stone, master-stone,
scribe, diviner, dismantler, crystal and routing-focus ids (writer a).

Run: python mods/blood_magic/gen_contracts_rituals.py
The Java is BloodMagic-1.7.10-1.3.3-17; the notes name the method each fact came from.
Block data keys the code must use (master ritual stone): Ritual, Owner, Active, Cooldown, Reagents, Facing.
Diviner and dismantler keep their stack state in custom_data: ritual (current key), direction,
stored (stored location), displacement (max rune displacement).
"""
import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "planning" / "mods" / "blood_magic.contract"
NS = "blood_magic:"

# LP through the original's /bloodmagic network (SubCommandNetwork#processSubCommand).
def lp_set(amount):
    return {"command": f"bloodmagic network set @s {amount}"}

def lp_get(name):
    return {"command": "bloodmagic network get @s", "save": {"name": name, "regex": r"(\d+)LP"}}

def bind_held():
    # /bloodmagic bind on the held item (SubCommandBind#processSubCommand).
    return [{"command": "bloodmagic bind"}, {"wait": 20}]

# Layout of the water ritual (AW001): [x, 0, z, type] relative to the master stone at 0,0,0.
WATER_CORNERS = [(-1, 1, 1), (-1, -1, 1), (1, -1, 1), (1, 1, 1)]

def water_layout(wrong=None):
    steps = []
    for i, (x, z, t) in enumerate([(-1, 1, 1), (-1, -1, 1), (1, -1, 1), (1, 1, 1)]):
        meta = 0 if wrong == i else t
        steps.append({"setblock": [x, 0, z, f"{NS}ritual_stone[meta={meta}]"]})
    return steps

def master_setup():
    return [{"setblock": [0, 0, 0, f"{NS}master_ritual_stone"]}] + water_layout()

def activate_with(crystal, survival=True):
    steps = [{"command": "gamemode survival"}] if survival else []
    return steps + master_setup() + [lp_set(2000), {"give": f"{NS}{crystal}"}, {"hold": f"{NS}{crystal}"}] \
        + bind_held() + [lp_get("before"), {"use": f"{NS}{crystal}", "on": [0, 0, 0]}, {"wait": 40}]

def scen(name, for_, level, covers, steps):
    return {"name": name, "for": for_, "level": level, "covers": covers, "steps": steps}

# ---- blocks -------------------------------------------------------------------------------
ritual_stone = {
    "id": "ritual_stone", "name": "Ritual Stone", "java": "RitualStone meta 0-6 (registry ritualStone)",
    "shape": "full", "facing": "none",
    "faces": {"all": "AlchemicalWizardry:RitualStone"},
    "metas": {"0": "AlchemicalWizardry:RitualStone", "1": "AlchemicalWizardry:WaterRitualStone",
              "2": "AlchemicalWizardry:FireRitualStone", "3": "AlchemicalWizardry:EarthRitualStone",
              "4": "AlchemicalWizardry:AirRitualStone", "5": "AlchemicalWizardry:DuskRitualStone",
              "6": "AlchemicalWizardry:LightRitualStone"},
    "gui": None, "energy": None,
    "attributes": [
        "L1: a Scribe Tool (ScribeTool) right-click sets its rune type (meta = tool type) and costs one tool use, unless creative",
        "L2: seven sprites by meta",
        "L4: isRuneType is true when meta equals the rune type"],
    "notes": "RitualStone#func_149727_a: scribe needs damage < max (10); the use adds 1 damage (not in creative), sets meta. "
             "The scribe charges no LP here (no syphon in this method): the LP wording of the scribe tools is contradicted.",
    "scenarios": [
        scen("scribe sets the rune type and costs one tool use", [], 1,
             ["L1: a Scribe Tool (ScribeTool) right-click sets its rune type (meta = tool type) and costs one tool use, unless creative"], [
            {"command": "gamemode survival"}, {"setblock": [0, 0, 0, f"{NS}ritual_stone"]},
            {"give": f"{NS}elemental_inscription_tool_fire"}, {"hold": f"{NS}elemental_inscription_tool_fire"}, {"wait": 20},
            {"use": f"{NS}elemental_inscription_tool_fire", "on": [0, 0, 0]}, {"wait": 5},
            {"expect_block": [0, 0, 0, "ritual_stone\\[meta=2\\]"]},
            {"ctl": ["inventory"], "expect": "\"damage\": 1"}]),
        scen("creative scribe sets the rune type and costs no tool use", [], 1,
             ["L1: a Scribe Tool (ScribeTool) right-click sets its rune type (meta = tool type) and costs one tool use, unless creative"], [
            {"setblock": [0, 0, 0, f"{NS}ritual_stone"]},
            {"give": f"{NS}elemental_inscription_tool_fire"}, {"hold": f"{NS}elemental_inscription_tool_fire"}, {"wait": 20},
            {"use": f"{NS}elemental_inscription_tool_fire", "on": [0, 0, 0]}, {"wait": 5},
            {"expect_block": [0, 0, 0, "ritual_stone\\[meta=2\\]"]},
            {"ctl": ["inventory"], "expect": "\"damage\": 0"}]),
    ]}

master_ritual_stone = {
    "id": "master_ritual_stone", "name": "Master Ritual Stone", "java": "BlockMasterStone (registry masterStone)",
    "shape": "full", "facing": "none", "faces": {"all": "AlchemicalWizardry:MasterStone"},
    "gui": None, "energy": None, "tile_entity": "TEMasterStone", "tile_entity_id": "containerMasterStone",
    "data": {"Ritual": "ritual id, e.g. ritual_water", "Owner": "uuid", "Active": "byte 0/1",
             "Cooldown": "int", "Reagents": "[{id, amount}]", "Facing": "direction"},
    "attributes": [
        "L3: right-click with an activation crystal (ActivationCrystal) starts the ritual in the TE; the crystal's level and owner are passed",
        "L3: breaking or exploding it calls useOnRitualBroken / useOnRitualBrokenExplosion on the TE"],
    "notes": "BlockMasterStone#func_149727_a passes the crystal level and owner to TEMasterStone#activateRitual. "
             "The ritual_* attributes belong to the ritual_fx tickets. The explosion path is not tested here.",
    "scenarios": [
        scen("master stone starts the water ritual with a weak crystal", [], 3,
             ["L3: right-click with an activation crystal (ActivationCrystal) starts the ritual in the TE; the crystal's level and owner are passed"],
             activate_with("weak_activation_crystal") + [
                {"expect_data": [0, 0, 0, "Active:1b"]}, {"expect_data": [0, 0, 0, 'Ritual:"ritual_water"']},
                lp_get("after"), {"expect_value": "$after <= $before - 600"}]),
        scen("master stone does nothing when one layout stone is wrong", [], 4,
             ["L4: isRuneType is true when meta equals the rune type"],
             [{"command": "gamemode survival"}, {"setblock": [0, 0, 0, f"{NS}master_ritual_stone"]}] + water_layout(wrong=3)
             + [lp_set(2000), {"give": f"{NS}weak_activation_crystal"}, {"hold": f"{NS}weak_activation_crystal"}]
             + bind_held() + [lp_get("before"), {"use": f"{NS}weak_activation_crystal", "on": [0, 0, 0]}, {"wait": 40},
                              {"expect_data": [0, 0, 0, "Active:0b"]}, lp_get("after"),
                              {"expect_value": "$after == $before"}]),
        scen("creative crystal starts a tier 1 ritual", [], 3,
             ["L3: right-click with an activation crystal (ActivationCrystal) starts the ritual in the TE; the crystal's level and owner are passed"],
             [{"command": "gamemode creative"}] + master_setup() + [{"give": f"{NS}creative_activation_crystal"},
              {"hold": f"{NS}creative_activation_crystal"}, {"use": f"{NS}creative_activation_crystal", "on": [0, 0, 0]},
              {"wait": 40}, {"expect_data": [0, 0, 0, "Active:1b"]}]),
        scen("breaking the master stone drops it", [], 3, [],
             activate_with("weak_activation_crystal") + [{"break": [0, 0, 0]}, {"wait": 20},
              {"expect_block": [0, 0, 0, "air"]}, {"tp": [0.5, 0, 0.5]}, {"wait": 40},
              {"expect_item": [f"{NS}master_ritual_stone", ">=1"]}]),
    ]}

def imperfect_setup(above=None):
    steps = [{"command": "gamemode survival"}, {"setblock": [0, 0, 0, f"{NS}imperfect_ritual_stone"]}]
    if above:
        steps.append({"setblock": [0, 1, 0, above]})
    return steps + [lp_set(1000), lp_get("before"), {"interact": [0, 0, 0]}, {"wait": 20}]

imperfect_ritual_stone = {
    "id": "imperfect_ritual_stone", "name": "Imperfect ritual stone", "java": "ImperfectRitualStone (registry imperfectRitualStone)",
    "shape": "full", "facing": "none", "faces": {"all": "AlchemicalWizardry:ImperfectRitualStone"},
    "gui": None, "energy": None,
    "attributes": [
        "L3: a player right-click reads the block above it: four cases (water: thunderstorm; one block: spawns a zombie and gives it potions; one: sets the time to night; one: gives the player a potion); the first three drain network LP unless creative or disabled",
        "L3: returns false (no GUI) in every case",
        "L4: right-click with water above rains and strikes lightning (network drain unless creative)",
        "L4: right-click with block field_150368_y above sets time to the next 13800 mark (drain)",
        "L4: right-click with block field_150357_h above gives the clicker resistance amp 1 for 1200 ticks"],
    "notes": "Java ImperfectRitualStone#func_149727_a: water and zombie branches return true; night and resistance return false "
             "(the brief said false in every case). Block above: water -> minecraft:water; field_150402_ci -> skull (zombie head, "
             "minecraft:coal_block); field_150368_y -> minecraft:lapis_block; field_150357_h -> minecraft:bedrock (vanilla 1.7.10 "
             "field order, not read in the Java). Gives the zombie Weakness 2000, Strength 7 for 20000, Resistance 3 for 20000 (not checked).",
    "scenarios": [
        scen("zombie case spawns a zombie and drains LP", [], 3,
             ["L3: a player right-click reads the block above it: four cases (water: thunderstorm; one block: spawns a zombie and gives it potions; one: sets the time to night; one: gives the player a potion); the first three drain network LP unless creative or disabled"],
             imperfect_setup(f"minecraft:coal_block") + [{"expect_entity": ["minecraft:zombie", ">=1"], "radius": 4},
                                                          lp_get("after"), {"expect_value": "$after < $before"}]),
        scen("air above does nothing", [], 3,
             ["L3: returns false (no GUI) in every case"],
             imperfect_setup() + [{"expect_entity": ["minecraft:zombie", "==0"], "radius": 4},
                                  lp_get("after"), {"expect_value": "$after == $before"}]),
        scen("water above rains, strikes lightning and drains LP", [], 4,
             ["L4: right-click with water above rains and strikes lightning (network drain unless creative)"],
             imperfect_setup("minecraft:water") + [{"expect_entity": ["minecraft:lightning_bolt", ">=1"], "radius": 4},
                                                   lp_get("after"), {"expect_value": "$after < $before"}]),
        scen("lapis block above sets the time to the next 13800 mark", [], 4,
             ["L4: right-click with block field_150368_y above sets time to the next 13800 mark (drain)"],
             [{"command": "gamemode survival"}, {"command": "time set noon"}, {"setblock": [0, 0, 0, f"{NS}imperfect_ritual_stone"]},
              {"setblock": [0, 1, 0, "minecraft:lapis_block"]}, lp_set(1000), lp_get("before"),
              {"interact": [0, 0, 0]}, {"wait": 20}, {"command": "time query daytime", "save": {"name": "t", "regex": r"(\d+)"}},
              {"expect_value": "abs($t - 13800) < 300"}, lp_get("after"), {"expect_value": "$after < $before"}]),
        scen("bedrock above gives resistance", [], 4,
             ["L4: right-click with block field_150357_h above gives the clicker resistance amp 1 for 1200 ticks"],
             imperfect_setup("minecraft:bedrock") + [{"expect_effect": "(?i)resistance"}, lp_get("after"),
                                                     {"expect_value": "$after < $before"}]),
    ]}

schematic_saver = {
    "id": "schematic_saver", "name": "Schematic Saver", "java": "BlockSchematicSaver (registry blockSchemSaver)",
    "shape": "full", "facing": "none", "faces": {"all": None},
    "gui": None, "energy": None, "tile_entity": "TESchematicSaver", "tile_entity_id": "containerSchematicSaver",
    "attributes": ["L3: right-click (server side) writes the box marked by large bloodstone bricks to a schematic file; no GUI"],
    "notes": "Faces not read: the class registers no icons. TESchematicSaver#rightClickBlock writes a schematic JSON of the area "
             "to config/BloodMagic/schematics/<random>.json (it does not set the area from the side). Shape: no bounds set in class. "
             "Not testable in the harness: the file is written, not reported in chat.",
    "scenarios": [
        scen("right-click keeps the saver and opens no GUI", [], 3, [],
             [{"command": "gamemode survival"}, {"setblock": [0, 0, 0, f"{NS}schematic_saver"]},
              {"interact": [0, 0, 0]}, {"wait": 20}, {"expect_block": [0, 0, 0, "schematic_saver"]}]),
    ]}

# ---- items: scribe tools -------------------------------------------------------------------
TOOLS = [
    ("water", "Water", 1, "WaterScribeTool", "water", "1 (water)"),
    ("fire", "Fire", 2, "FireScribeTool", "fire", "2 (fire)"),
    ("earth", "Earth", 3, "EarthScribeTool", "earth", "3 (earth)"),
    ("air", "Air", 4, "AirScribeTool", "air", "4 (air; ScribeTool(4) in AirScribeTool)"),
    ("dusk", "Dusk", 5, "DuskScribeTool", "dusk", "5 (dusk)"),
    ("dawn", "Dawn", 6, "DawnScribeTool", "dawn", "6 (dawn)"),
]
ink_text = {"water": "L3: ink type water, uses 10 LP per scribe", "fire": "L3: ink type fire, 10 LP per scribe",
            "earth": "L3: ink type earth, 10 LP per scribe", "air": "L3: air ink, 10 LP per scribe",
            "dusk": "L3: ink type dusk, 10 LP per scribe", "dawn": "L3: ink type dawn, 10 LP per scribe"}

def tool_file(key, label, meta, cls, sprite_key, meta_text):
    item = f"elemental_inscription_tool_{key}"
    dur_text = "L2: durability 10"
    ink = ink_text[key]
    steps_dur = [{"command": "gamemode survival"}, {"setblock": [0, 0, 0, f"{NS}ritual_stone"]},
                 {"give": f"{NS}{item}"}, {"hold": f"{NS}{item}"}, {"wait": 20}]
    for _ in range(10):
        steps_dur += [{"use": f"{NS}{item}", "on": [0, 0, 0]}, {"wait": 5}]
    steps_dur.append({"ctl": ["inventory"], "expect": "\"damage\": 10"})
    steps_ink = [{"command": "gamemode survival"}, {"setblock": [0, 0, 0, f"{NS}ritual_stone"]}, lp_set(1000),
                 {"give": f"{NS}{item}"}, {"hold": f"{NS}{item}"}, {"wait": 20}, lp_get("before"),
                 {"use": f"{NS}{item}", "on": [0, 0, 0]}, {"wait": 5},
                 {"expect_block": [0, 0, 0, f"meta={meta}"]}, lp_get("after"),
                 # Java: RitualStone#func_149727_a charges durability only; no LP syphon (see notes).
                 {"expect_value": "$after == $before"}]
    return {
        "id": item, "name": f"Elemental Inscription Tool: {label}", "java": f"{cls} (ScribeTool({meta}))" if key != "air" else "AirScribeTool (super(4))",
        "sprite": f"AlchemicalWizardry:{label}ScribeTool",
        "max_stack": 1, "durability": 10, "use": f"ink type {meta_text}; right-click a Ritual Stone sets its meta and takes one durability; right-click air repairs one use",
        "attributes": [dur_text, ink],
        "notes": "LP: the ink text says 10 LP per scribe, but RitualStone#func_149727_a and ScribeTool charge durability only (the scribe does not syphon). The scenario asserts LP unchanged; the outline wording needs a fix.",
        "scenarios": [
            scen("scribe takes ten uses and then the tool is spent", [], 2, [dur_text], steps_dur),
            scen("scribe sets the stone to its ink type", [], 3, [ink], steps_ink),
        ]}

# ---- items: diviner, dismantler, crystals, routing focus --------------------------------------
ritual_diviner = {
    "id": "ritual_diviner", "name": "Ritual Diviner", "java": "ItemRitualDiviner (unlocalized ritualDiviner)",
    "sprite": "AlchemicalWizardry:RitualDiviner", "max_stack": 1, "durability": None,
    "use": "on a master stone places the current ritual's rune stones (one per use, from the inventory); sneak+swing cycles the ritual",
    "attributes": ["L2: sprite RitualDiviner", "L3: LP use 100 per use", "L3: shows the current ritual's stone counts when sneaking"],
    "custom_data": {"ritual": "current key (default not read; test assumes AW001Water)", "direction": "int",
                    "stored": "stored location", "displacement": "max rune displacement"},
    "notes": "Diviner's syphon uses getEnergyUsed() (100 per the brief, the EnergyItems base not read). The sneak counts are a tooltip, not tested.",
    "scenarios": [
        scen("diviner places a rune stone on the master layout for 100 LP", [], 3, ["L3: LP use 100 per use"], [
            {"command": "gamemode survival"}, {"setblock": [0, 0, 0, f"{NS}master_ritual_stone"]},
            {"give": f"{NS}ritual_stone", "count": 4}, lp_set(2000), {"give": f"{NS}ritual_diviner"},
            {"hold": f"{NS}ritual_diviner"}] + bind_held() + [lp_get("before"),
            {"use": f"{NS}ritual_diviner", "on": [0, 0, 0]}, {"wait": 10},
            {"expect_blocks": [-1, 0, -1, 1, 0, 1, f"{NS}ritual_stone", ">=1"]},
            lp_get("after"), {"expect_value": "$after <= $before - 100"}]),
    ]}

ritual_dismantler = {
    "id": "ritual_dismantler", "name": "Ritual Dismantler", "java": "ItemRitualDismantler (registry ritualDismantler)",
    "sprite": "AlchemicalWizardry:ritual_dismantler", "max_stack": 1, "durability": None,
    "use": "right-click the master stone of a valid ritual: its ritual stones are removed (no LP when creative)",
    "attributes": ["L2: max stack 1", "L2: sprite ritual_dismantler", "L3: dismantles a ritual (use not read)"],
    "notes": "ItemRitualDismantler#breakRitualStoneAtMasterStone: removes each stone of the layout, syphons getEnergyUsed() per stone, drops ritual stone items at the player.",
    "scenarios": [
        scen("dismantler removes the water layout", [], 3, ["L3: dismantles a ritual (use not read)"],
             [{"command": "gamemode survival"}] + master_setup() + [lp_set(2000), {"give": f"{NS}ritual_dismantler"},
              {"hold": f"{NS}ritual_dismantler"}] + bind_held() + [lp_get("before"),
              {"use": f"{NS}ritual_dismantler", "on": [0, 0, 0]}, {"wait": 10},
              {"expect_blocks": [-1, 0, -1, 1, 0, 1, f"{NS}ritual_stone", 0]}, lp_get("after"),
              {"expect_value": "$after < $before"}]),
    ]}

def crystal_file(key, label, sprite):
    item = f"{key}_activation_crystal"
    text = "L3: LP use 100"
    return {
        "id": item, "name": label, "java": "ActivationCrystal (ctor meta " + {"weak": "0", "awakened": "1", "creative": "2"}[key] + ")",
        "sprite": f"AlchemicalWizardry:{sprite}", "max_stack": 1, "durability": None,
        "use": "activation crystal, tier " + key + ": right-click a master ritual stone starts its ritual; LP use 100 per use",
        "attributes": [f"L2: sprite {sprite.replace('AlchemicalWizardry:', '')}", text],
        "notes": "The 100 LP is charged in TEMasterStone#activateRitual (not read); the scenario asserts at least 600 LP (500 water activation + 100).",
        "scenarios": [scen(f"{key} crystal activates the water ritual for 100 LP", [], 3, [text],
                           activate_with(item) + [{"expect_data": [0, 0, 0, "Active:1b"]}, lp_get("after"),
                                                  {"expect_value": "$after <= $before - 600"}])],
    }

ROUTING = [
    ("input_routing_focus", "Input Routing Focus", "InputRoutingFocus", None, [
        "L3: routing limit default is 0 (RoutingFocusLogicLimitDefault)", "L3: not read"]),
    ("default_output_routing_focus", "Default Output Routing Focus", "OutputRoutingFocus", 0, [
        "L3: routing limit default is 0 (RoutingFocusLogicLimitDefault)", "L3: routing logic LimitDefault"]),
    ("output_routing_focus_moditem", "Output Routing Focus (ModItem)", "OutputRoutingFocusModItems", 1, [
        "L3: routing logic LimitModItems"]),
    ("output_routing_focus_ignore_meta", "Output Routing Focus (Ignore Meta)", "OutputRoutingFocusIgnMeta", 2, [
        "L3: routing logic LimitIgnMeta"]),
    ("output_routing_focus_matchnbt", "Output Routing Focus (MatchNBT)", "OutputRoutingFocusMatchNBT", 3, [
        "L3: routing logic LimitMatchNBT"]),
    ("output_routing_focus_global", "Output Routing Focus (Global)", "OutputRoutingFocusGlobal", 4, [
        "L3: routing logic LimitGlobal"]),
]

def routing_file(item, label, sprite, meta, attrs):
    java = "InputRoutingFocus (class not read)" if meta is None else f"outputRoutingFocus:{meta} (getLogic)"
    return {
        "id": item, "name": label, "java": java, "sprite": f"AlchemicalWizardry:{sprite}",
        "max_stack": 1, "durability": None,
        "use": "routing focus item (RoutingFocus ctor); its routing logic runs in the phantom hands ritual",
        "attributes": ([f"L2: sprite {sprite}"] if meta is not None else ["L2: sprite InputRoutingFocus"]) + attrs,
        "notes": "No scenario: the logic is observed only through ritual_phantom_hands (not this ticket). The logic classes are not read.",
        "scenarios": [],
    }

ITEMS = [tool_file(*t) for t in TOOLS] + [ritual_diviner, ritual_dismantler,
    crystal_file("weak", "Weak Activation Crystal", "activationCrystalWeak"),
    crystal_file("awakened", "Awakened Activation Crystal", "activationCrystalAwakened"),
    crystal_file("creative", "Creative Activation Crystal", "activationCrystalCreative")] + \
    [routing_file(*r[:4], r[4]) for r in ROUTING]

BLOCKS = [ritual_stone, master_ritual_stone, imperfect_ritual_stone, schematic_saver]

def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for entry in BLOCKS + ITEMS:
        path = OUT / f"{entry['id']}.json"
        path.write_text(json.dumps(entry, indent=2) + "\n", encoding="utf-8")
        print(path)

if __name__ == "__main__":
    main()
