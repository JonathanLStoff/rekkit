"""Writes planning/mods/blood_magic.contract/<ritual>.json for the first six fx-two rituals (from the Java registration and layouts)."""
import json, pathlib

OUT = pathlib.Path(__file__).resolve().parents[2] / "planning/mods/blood_magic.contract"
RUNE = {0: "blank", 1: "water", 2: "fire", 3: "earth", 4: "air", 5: "dusk", 6: "dawn"}
CRYSTAL = {"1": "blood_magic:weak_activation_crystal", "2": "blood_magic:awakened_activation_crystal"}

RITUALS = [
    dict(id="ritual_falling_tower", name="Mark of the Falling Tower", key="AW019FallingTower", crystal="2",
         act=1000000, refresh=0, draft="meteor entity and potion ids not confirmed; Java: EntityMeteor, field_76431_k",
         start="L2: starts from its 108-stone layout for 1000000 LP with a level 2 activation crystal",
         effect="L3: Each refresh: essence < refresh cost gives the owner an 80-tick potion (field_76431_k; name not confirmed) and stops. Otherwise takes the first EntityItem in the column above the stone (x..x+1, y+1..y+2) that is a valid paradigm item, spawns an EntityMeteor at (x+0.5, 257, z+0.5) with that paradigm id falling at vy=-1, consumes the item, sets the stone inactive. Terrae, orbis terrae, crystallos, incendium and tenebrae each drain 1000 if present and set the matching meteor flag. Refresh cost syphoned on the non-nausea branch.",
         layout=[[2,0,0,2],[-2,0,0,2],[0,0,2,2],[0,0,-2,2],[3,0,1,4],[3,0,-1,4],[-3,0,1,4],[-3,0,-1,4],[1,0,3,4],[-1,0,3,4],[1,0,-3,4],[-1,0,-3,4],[4,0,2,4],[4,0,-2,4],[-4,0,2,4],[-4,0,-2,4],[2,0,4,4],[-2,0,4,4],[2,0,-4,4],[-2,0,-4,4],[5,0,3,5],[5,0,-3,5],[-5,0,3,5],[-5,0,-3,5],[3,0,5,5],[-3,0,5,5],[3,0,-5,5],[-3,0,-5,5],[-4,0,-4,5],[-4,0,4,5],[4,0,4,5],[4,0,-4,5],[4,0,0,3],[-4,0,0,3],[0,0,4,3],[0,0,-4,3],[5,0,0,3],[-5,0,0,3],[0,0,5,3],[0,0,-5,3],[6,0,0,3],[-6,0,0,3],[0,0,6,3],[0,0,-6,3],[8,0,0,3],[-8,0,0,3],[0,0,8,3],[0,0,-8,3],[8,1,0,3],[-8,1,0,3],[0,1,8,3],[0,1,-8,3],[7,1,0,3],[-7,1,0,3],[0,1,7,3],[0,1,-7,3],[7,2,0,2],[-7,2,0,2],[0,2,7,2],[0,2,-7,2],[6,2,0,2],[-6,2,0,2],[0,2,6,2],[0,2,-6,2],[6,3,0,1],[-6,3,0,1],[0,3,6,1],[0,3,-6,1],[5,3,0,1],[-5,3,0,1],[0,3,5,1],[0,3,-5,1],[5,4,0,4],[-5,4,0,4],[0,4,5,4],[0,4,-5,4],[-1,4,4,4],[-1,4,-4,4],[4,4,-1,4],[-4,4,-1,4],[0,4,4,4],[0,4,-4,4],[4,4,0,4],[-4,4,0,4],[1,4,4,4],[1,4,-4,4],[4,4,1,4],[-4,4,1,4],[2,4,4,1],[4,4,2,1],[2,4,-4,1],[-4,4,2,1],[-2,4,4,1],[4,4,-2,1],[-2,4,-4,1],[-4,4,-2,1],[2,4,3,2],[3,4,2,2],[3,4,3,2],[-2,4,3,2],[3,4,-2,2],[3,4,-3,2],[2,4,-3,2],[-3,4,2,2],[-3,4,3,2],[-2,4,-3,2],[-3,4,-2,2],[-3,4,-3,2]]),
    dict(id="ritual_ballad_of_alchemy", name="Ballad of Alchemy", key="AW020BalladOfAlchemy", crystal="1",
         act=20000, refresh=10, gate=60,
         start="L2: starts from its 16-stone layout for 20000 LP with a level 1 activation crystal",
         effect="L3: Essence < 6x refresh: nausea. Else reads the altar at (x,y+1,z) slot 0, finds AlchemyRecipeRegistry recipe, finds a TEWritingTable on N/S/E/W with inventories on the other sides. Potentia 2 (if present) sets table acceleration 5 and drains 2 while working. Moves table output slot 6 into the output inventory and refills table slots 1..5 from the input inventories. Every 10 ticks with nothing moved, refills recipe items from input inventory 1 (branch past line 215 not read).",
         layout=[[1,0,1,5],[1,0,-1,5],[-1,0,-1,5],[-1,0,1,5],[2,0,2,1],[2,0,-2,1],[-2,0,-2,1],[-2,0,2,1],[-3,0,-2,2],[-2,0,-3,2],[-3,0,2,2],[-2,0,3,2],[3,0,-2,2],[2,0,-3,2],[3,0,2,2],[2,0,3,2]]),
    dict(id="ritual_expulsion", name="Aura of Expulsion", key="AW021Expulsion", crystal="1",
         act=1000000, refresh=1000, gate=1000,
         start="L2: starts from its 48-stone layout for 1000000 LP with a level 1 activation crystal",
         effect="L3: Essence < refresh cost: nausea. Else range 25 (50 with potentia), teleport distance 100 (300 with virtus). Owner and creative players are never moved. Other players are teleported randomly unless the block above (IInventory) holds a bindable item owned by them. If any moved: virtus 10 and potentia 10 drained if present, refresh cost syphoned. Tenebrae 5 with network >= 1000: non-player living entities in range are teleported the same way; if any moved, virtus 10, potentia 10, tenebrae 5 drained and 1000 syphoned.",
         layout=[[2,0,2,3],[2,0,1,3],[1,0,2,3],[2,0,-2,3],[2,0,-1,3],[-1,0,2,3],[-2,0,2,3],[-2,0,1,3],[1,0,-2,3],[-2,0,-2,3],[-2,0,-1,3],[-1,0,-2,3],[4,0,2,4],[5,0,2,4],[4,0,-2,4],[5,0,-2,4],[-4,0,2,4],[-5,0,2,4],[-4,0,-2,4],[-5,0,-2,4],[2,0,4,4],[2,0,5,4],[-2,0,4,4],[-2,0,5,4],[2,0,-4,4],[2,0,-5,4],[-2,0,-4,4],[-2,0,-5,4],[0,0,6,3],[0,0,-6,3],[6,0,0,3],[-6,0,0,3],[-5,0,0,5],[-6,0,1,5],[-6,0,-1,5],[5,0,0,5],[6,0,1,5],[6,0,-1,5],[0,0,5,5],[1,0,6,5],[-1,0,6,5],[0,0,-5,5],[1,0,-6,5],[-1,0,-6,5],[4,0,4,2],[4,0,-4,2],[-4,0,4,2],[-4,0,-4,2]]),
    dict(id="ritual_supression", name="Dome of Supression", key="AW022Supression", crystal="1",
         act=10000, refresh=2, gate=2,
         start="L2: starts from its 12-stone layout for 10000 LP with a level 1 activation crystal",
         effect="L3: Block below sets cost modifier and radius (getCostModifier, getRadiusForReagents not read). Aquasalus 15 and aether 15 reagents change radius; they drain every 100 world ticks. Each run replaces fluid blocks and spectral containers inside a sphere with TESpectralContainer (duration 3 x master radius); radius grows one step per run up to full. Essence < refresh x cost modifier: nausea. Syphons refresh x cost modifier per run.",
         layout=[[2,0,2,1],[2,0,-2,1],[-2,0,2,1],[-2,0,-2,1],[-2,0,-1,4],[-1,0,-2,4],[-2,0,1,4],[1,0,-2,4],[2,0,1,4],[1,0,2,4],[2,0,-1,4],[-1,0,2,4]]),
    dict(id="ritual_zephyr", name="Call of the Zephyr", key="AW023Zephyr", crystal="1",
         act=25000, refresh=5, gate=500,
         start="L2: starts from its 12-stone layout for 25000 LP with a level 1 activation crystal",
         effect="L3: Needs an IInventory above (x,y+1,z) with slots. Essence < refresh x 100: nausea. Else pulls EntityItems within 10 blocks into that inventory (insert DOWN). Reductus 1 (if present) gates pickup: item only taken once its age >= 60 ticks, drains 1 per item. Syphons refresh x min(count, 100) when count > 0.",
         layout=[[2,0,0,4],[-2,0,0,4],[0,0,2,4],[0,0,-2,4],[1,1,1,4],[1,1,-1,4],[-1,1,1,4],[-1,1,-1,4],[1,-1,0,4],[-1,-1,0,4],[0,-1,1,4],[0,-1,-1,4]]),
    dict(id="ritual_harvest", name="Reap of the Harvest Moon", key="AW024Harvest", crystal="1",
         act=20000, refresh=20, draft="potion id not confirmed (Java field_76431_k)",
         start="L2: starts from its 24-stone layout for 20000 LP with a level 1 activation crystal",
         effect="L3: Essence < refresh x 100: owner gets an 80-tick potion. Else every 5 world ticks: range from the modifier block below (getRadiusForModifierBlock not read), vertical +-4; calls HarvestRegistry.harvestBlock on each position, max 100 per run. Syphons refresh x min(100, harvested).",
         layout=[[1,0,1,5],[1,0,-1,5],[-1,0,-1,5],[-1,0,1,5],[2,0,0,3],[-2,0,0,3],[0,0,2,3],[0,0,-2,3],[3,0,1,3],[3,0,-1,3],[-3,0,1,3],[-3,0,-1,3],[1,0,3,3],[-1,0,3,3],[1,0,-3,3],[-1,0,-3,3],[2,0,3,1],[3,0,2,1],[2,0,-3,1],[-3,0,2,1],[-2,0,3,1],[3,0,-2,1],[-2,0,-3,1],[-3,0,-2,1]]),
]

RUNES_OF = {"1": 1}

def stone(x, y, z, t):
    return {"setblock": [x, y, z, f"blood_magic:ritual_stone[rune={RUNE[t]}]"]}

def base(r, scen_start, scen_effect):
    return {"id": r["id"], "name": r["name"], "java": f"{r['key']} (Rituals registration)",
            "for": ["master_ritual_stone"], "crystal": r["crystal"],
            "activation_lp": r["act"], "refresh_lp": r["refresh"],
            "scenarios": [scen_start, scen_effect]}

def setup(r, lp, pre=()):
    steps = [{"command": "gamemode survival"}, {"setblock": [0, 0, 0, "blood_magic:master_ritual_stone"]}]
    steps += [stone(*c) for c in r["layout"]]
    steps += list(pre)
    steps += [{"give": CRYSTAL[r["crystal"]]}, {"hold": CRYSTAL[r["crystal"]]},
              {"command": "bloodmagic bind"}, {"command": f"bloodmagic network set @s {lp}"},
              {"command": "bloodmagic network get @s", "save": {"name": "before", "regex": r"(\d+)LP"}},
              {"use": CRYSTAL[r["crystal"]], "on": [0, 0, 0]}, {"wait": 40},
              {"expect_data": [0, 0, 0, "\"Active\":true"]},
              {"command": "bloodmagic network get @s", "save": {"name": "after", "regex": r"(\d+)LP"}}]
    return steps

# Effects the port can be checked for with steps already in the scenario schema.
# lp: essence added on top of the activation cost; pre: blocks placed before activation.
EFFECT = {
    "ritual_harvest": dict(pre=[{"setblock": [2, 0, 2, "minecraft:wheat[age=7]"]}], lp=2000,
                           tail=[{"wait": 40}, {"expect_block": [2, 0, 2, "minecraft:air"]}]),
    "ritual_conduit": dict(pre=[{"setblock": [0, -1, 0, "blood_magic:blood_altar"]}], lp=4000000,
                           tail=[{"wait": 40},
                                 {"command": "bloodmagic network get @s", "save": {"name": "later", "regex": r"(\d+)LP"}},
                                 {"expect_value": "$after - $later > 0"}]),
    "ritual_evaporation": dict(pre=[{"setblock": [0, 1, 0, "blood_magic:spectral_container"]}], lp=1000,
                               tail=[{"wait": 40}, {"expect_block": [0, 1, 0, "minecraft:air"]},
                                     {"expect_data": [0, 0, 0, "\"Active\":false"]}]),
}

def start_scen(r):
    steps = setup(r, r["act"] + 1000) + [{"expect_value": f"$before - $after >= {r['act']}"}]
    return {"name": f"{r['id']} starts and pays its {r['act']} LP", "level": 2,
            "covers": [r["start"]], "steps": steps}

def effect_scen(r):
    if "gate" in r:
        # essence equal to the activation cost leaves 0 after activation, below the gate
        steps = setup(r, r["act"]) + [{"wait": 80}, {"expect_effect": "minecraft:nausea"},
                                      {"expect_value": "$after == 0"}]
    elif r["id"] in EFFECT:
        e = EFFECT[r["id"]]
        steps = setup(r, r["act"] + e["lp"], e["pre"]) + e["tail"]
    else:
        return None  # no step can read this effect yet: attribute stays uncovered
    return {"name": f"{r['id']} effect", "level": 3, "covers": [r["effect"]], "steps": steps}

def build(r):
    scen = [start_scen(r)]
    eff = effect_scen(r)
    if eff:
        scen.append(eff)
    return {"id": r["id"], "name": r["name"], "java": f"{r['key']} (Rituals registration)",
            "for": ["master_ritual_stone"], "crystal": r["crystal"],
            "activation_lp": r["act"], "refresh_lp": r["refresh"], "scenarios": scen}

EXTRA = [
    dict(id="ritual_conduit", name="Cry of the Eternal Soul", key="AW025Conduit", crystal="2",
         act=2000000, refresh=0, draft="owner-in-range and altar fill need an altar and player; Java scans x+-5, z+-5, y-10..+10",
         start="L2: starts from its 76-stone layout for 2000000 LP with a level 2 activation crystal",
         effect="L3: Scans x+-5, z+-5, y-10..+10 for an IBloodAltar that is an IFluidHandler (last found wins). Owner player within 15 blocks horizontally and 20 vertically: fills the altar with life essence fill = min(essence/2, accepted), sets owner health to 2 if below 2 and fill > 0, syphons 2 x fill.",
         layout=[[-1,0,-1,2],[-1,0,1,2],[1,0,1,2],[1,0,-1,2],[-2,0,-2,4],[-2,0,2,4],[2,0,2,4],[2,0,-2,4],[-2,1,-2,4],[-2,1,2,4],[2,1,2,4],[2,1,-2,4],[-2,2,-2,4],[-2,2,2,4],[2,2,2,4],[2,2,-2,4],[-2,3,-2,4],[-2,3,2,4],[2,3,2,4],[2,3,-2,4],[4,1,4,3],[4,1,-4,3],[-4,1,-4,3],[-4,1,4,3],[3,1,4,3],[4,1,3,3],[-3,1,4,3],[-4,1,3,3],[3,1,-4,3],[4,1,-3,3],[-3,1,-4,3],[-4,1,-3,3],[4,2,4,1],[4,2,-4,1],[-4,2,-4,1],[-4,2,4,1],[4,3,4,1],[4,3,-4,1],[-4,3,-4,1],[-4,3,4,1],[4,4,4,5],[4,4,-4,5],[-4,4,-4,5],[-4,4,4,5],[6,0,5,2],[5,0,6,2],[-6,0,5,2],[-5,0,6,2],[6,0,-5,2],[5,0,-6,2],[-6,0,-5,2],[-5,0,-6,2],[6,0,6,2],[6,0,-6,2],[-6,0,6,2],[-6,0,-6,2],[6,1,6,2],[6,1,-6,2],[-6,1,6,2],[-6,1,-6,2],[6,2,6,0],[6,2,-6,0],[-6,2,6,0],[-6,2,-6,0],[6,3,6,0],[6,3,-6,0],[-6,3,6,0],[-6,3,-6,0],[6,4,6,0],[6,4,-6,0],[-6,4,6,0],[-6,4,-6,0],[6,5,6,5],[6,5,-6,5],[-6,5,6,5],[-6,5,-6,5]]),
    dict(id="ritual_ellipsoid", name="Focus of the Ellipsoid", key="AW026Ellipsoid", crystal="1",
         act=25000, refresh=0, draft="owner potion id not confirmed; needs an ItemBlock inventory below and a 3-slot inventory above",
         start="L2: starts from its 36-stone layout for 25000 LP with a level 1 activation crystal",
         effect="L3: Needs an IInventory above with >= 3 slots: stack sizes in slots 0,1,2 give xSize, ySize, zSize. Essence < 5: owner potion 80 ticks. Else takes ItemBlocks from the inventory below (y-1) and places them into air cells of an ellipsoid shell (between inner and outer boundaries), up to 10 cells per run, 5 essence each, resuming from a stored last position.",
         layout=[[-1,0,-1,5],[-1,0,1,5],[1,0,-1,5],[1,0,1,5],[4,0,0,2],[5,0,0,2],[5,0,-1,2],[5,0,-2,2],[-4,0,0,2],[-5,0,0,2],[-5,0,1,2],[-5,0,2,2],[0,0,4,4],[0,0,5,4],[1,0,5,4],[2,0,5,4],[0,0,-4,4],[0,0,-5,4],[-1,0,-5,4],[-2,0,-5,4],[3,0,1,3],[3,0,2,3],[3,0,3,3],[2,0,3,3],[-3,0,-1,3],[-3,0,-2,3],[-3,0,-3,3],[-2,0,-3,3],[1,0,-3,1],[2,0,-3,1],[3,0,-3,1],[3,0,-2,1],[-1,0,3,1],[-2,0,3,1],[-3,0,3,1],[-3,0,2,1]]),
    dict(id="ritual_evaporation", name="Song of Evaporation", key="AW027Evaporation", crystal="1",
         act=20000, refresh=0, draft="effect needs spectral containers placed in the cube; one-shot",
         start="L2: starts from its 36-stone layout for 20000 LP with a level 1 activation crystal",
         effect="L3: Essence < 0 never true, so always active. Reads range from the modifier block below. Flood-fills from the centre through air and spectral-container cells inside a (2r+1) cube; removes every spectral container reached; syphons refresh cost once and sets the stone inactive (one shot).",
         layout=[[-1,0,-1,5],[-1,0,1,5],[1,0,-1,5],[1,0,1,5],[4,0,0,5],[5,0,0,5],[5,0,-1,5],[5,0,-2,5],[-4,0,0,5],[-5,0,0,5],[-5,0,1,5],[-5,0,2,5],[0,0,4,5],[0,0,5,5],[1,0,5,5],[2,0,5,5],[0,0,-4,5],[0,0,-5,5],[-1,0,-5,5],[-2,0,-5,5],[3,0,1,5],[3,0,2,5],[3,0,3,5],[2,0,3,5],[-3,0,-1,5],[-3,0,-2,5],[-3,0,-3,5],[-2,0,-3,5],[1,0,-3,5],[2,0,-3,5],[3,0,-3,5],[3,0,-2,5],[-1,0,3,5],[-2,0,3,5],[-3,0,3,5],[-3,0,2,5]]),
    dict(id="ritual_spawn_ward", name="Ward of Sacrosanctity", key="AW028SpawnWard", crystal="1",
         act=150000, refresh=15, gate=15,
         start="L2: starts from its 32-stone layout for 150000 LP with a level 1 activation crystal",
         effect="L3: Essence < refresh: nausea. Else registers this stone in AlchemicalWizardryEventHooks.respawnMap for its dimension with range 32 horizontal / 32 vertical (replacing an old entry at the same coords); syphons refresh cost each run. Effect of the map consumer not read.",
         layout=[[0,0,2,4],[0,0,-2,4],[2,0,0,4],[-2,0,0,4],[2,0,2,2],[2,0,-2,2],[-2,0,-2,2],[-2,0,2,2],[0,0,3,4],[0,0,-3,4],[3,0,0,4],[-3,0,0,4],[3,0,3,2],[3,0,-3,2],[-3,0,-3,2],[-3,0,3,2],[4,0,4,2],[4,0,-4,2],[-4,0,-4,2],[-4,0,4,2],[0,0,5,5],[0,0,-5,5],[5,0,0,5],[-5,0,0,5],[6,0,5,1],[5,0,6,1],[6,0,-5,1],[-5,0,6,1],[-6,0,5,1],[5,0,-6,1],[-6,0,-5,1],[-5,0,-6,1]]),
    dict(id="ritual_veil_of_evil", name="Veil of Evil", key="AW029VeilOfEvil", crystal="1",
         act=150000, refresh=20, gate=20,
         start="L2: starts from its 56-stone layout for 150000 LP with a level 1 activation crystal",
         effect="L3: Essence < refresh: nausea. Else registers this stone in AlchemicalWizardryEventHooks.forceSpawnMap for its dimension with range 32 / 32 (same pattern as the ward); syphons refresh cost each run. Consumer of the map not read.",
         layout=[[1,0,2,5],[2,0,1,5],[1,0,-2,5],[-2,0,1,5],[-1,0,2,5],[2,0,-1,5],[-1,0,-2,5],[-2,0,-1,5],[3,0,3,2],[-3,0,3,2],[3,0,-3,2],[-3,0,-3,2],[4,0,0,5],[4,0,-1,0],[4,0,1,0],[-4,0,0,5],[-4,0,-1,0],[-4,0,1,0],[0,0,4,5],[1,0,4,0],[-1,0,4,0],[0,0,-4,5],[1,0,-4,0],[-1,0,-4,0],[4,0,5,3],[5,0,4,3],[4,0,-5,3],[-5,0,4,3],[-4,0,5,3],[5,0,-4,3],[-4,0,-5,3],[-5,0,-4,3],[5,1,0,5],[5,1,-1,0],[5,1,1,0],[-5,1,0,5],[-5,1,-1,0],[-5,1,1,0],[0,1,5,5],[1,1,5,0],[-1,1,5,0],[0,1,-5,5],[1,1,-5,0],[-1,1,-5,0],[4,1,5,3],[5,1,4,3],[4,1,-5,3],[-5,1,4,3],[-4,1,5,3],[5,1,-4,3],[-4,1,-5,3],[-5,1,-4,3],[5,1,5,0],[-5,1,5,0],[5,1,-5,0],[-5,1,-5,0]]),
    dict(id="ritual_full_stomach", name="Requiem of the Satiated Stomach", key="AW030FullStomach", crystal="1",
         act=100000, refresh=100, gate=100,
         start="L2: starts from its 28-stone layout for 100000 LP with a level 1 activation crystal",
         effect="L3: Every 20 world ticks: players within 16 blocks. Essence < refresh x player count: nausea. Else inventory above (or below) is scanned for ItemFood; each player with saturation + heal <= 20 eats one food (one item per player per run); syphons refresh x items eaten.",
         layout=[[0,0,3,2],[0,0,-3,2],[3,0,0,2],[-3,0,0,2],[1,0,1,4],[1,0,-1,4],[-1,0,-1,4],[-1,0,1,4],[2,0,1,4],[2,0,-1,4],[-2,0,-1,4],[-2,0,1,4],[1,0,2,4],[1,0,-2,4],[-1,0,-2,4],[-1,0,2,4],[4,0,4,1],[4,0,-4,1],[-4,0,-4,1],[-4,0,4,1],[4,0,3,3],[3,0,4,3],[-4,0,3,3],[3,0,-4,3],[-4,0,-3,3],[-3,0,-4,3],[4,0,-3,3],[-3,0,4,3]]),
    dict(id="ritual_convocation", name="Convocation of the Damned", key="AW031Convocation", crystal="2",
         act=15000000, refresh=0, draft="reagent list, jars and demon portal not read; level 10 if creative-only demon flag",
         start="L2: starts from its 128-stone layout for 15000000 LP with a level 10 if isDemonRitualCreativeOnly else 2 activation crystal",
         effect="L3: Essence < refresh: nausea. Else for each reagent in the reagents list (list not read) with stored amount < 16000 in the ritual tag, drains up to 50 per run (one reagent per run, lightning 1 in 10). When all reagents are full and checkCreatePortal (not read) passes: places blockDemonPortal at y+1, calls TEDemonPortal.start, sets stone inactive. Syphons refresh cost per run. Jars (checkJars, jarLocations) not read.",
         layout=[[3,0,0,2],[-3,0,0,2],[0,0,-3,2],[0,0,3,2],[5,0,0,2],[-5,0,0,2],[0,0,-5,2],[0,0,5,2],[2,0,2,4],[2,0,-2,4],[-2,0,-2,4],[-2,0,2,4],[3,0,3,5],[3,0,-3,5],[-3,0,-3,5],[-3,0,3,5],[3,0,4,4],[4,0,3,4],[3,0,-4,4],[-4,0,3,4],[-3,0,4,4],[4,0,-3,4],[-3,0,-4,4],[-4,0,-3,4],[4,1,4,0],[4,1,-4,0],[-4,1,-4,0],[-4,1,4,0],[4,2,4,3],[4,2,-4,3],[-4,2,-4,3],[-4,2,4,3],[4,3,4,3],[4,3,-4,3],[-4,3,-4,3],[-4,3,4,3],[4,4,4,5],[4,4,-4,5],[-4,4,-4,5],[-4,4,4,5],[6,1,0,0],[-6,1,0,0],[0,1,-6,0],[0,1,6,0],[6,2,0,1],[-6,2,0,1],[0,2,-6,1],[0,2,6,1],[6,3,0,1],[-6,3,0,1],[0,3,-6,1],[0,3,6,1],[6,4,0,5],[-6,4,0,5],[0,4,-6,5],[0,4,6,5],[2,1,6,2],[6,1,2,2],[2,1,-6,2],[-6,1,2,2],[-2,1,6,2],[6,1,-2,2],[-2,1,-6,2],[-6,1,-2,2],[2,1,7,0],[7,1,2,0],[2,1,-7,0],[-7,1,2,0],[-2,1,7,0],[7,1,-2,0],[-2,1,-7,0],[-7,1,-2,0],[2,1,8,2],[8,1,2,2],[2,1,-8,2],[-8,1,2,2],[-2,1,8,2],[8,1,-2,2],[-2,1,-8,2],[-8,1,-2,2],[2,1,9,0],[9,1,2,0],[2,1,-9,0],[-9,1,2,0],[-2,1,9,0],[9,1,-2,0],[-2,1,-9,0],[-9,1,-2,0],[1,1,9,4],[9,1,1,4],[1,1,-9,4],[-9,1,1,4],[-1,1,9,4],[9,1,-1,4],[-1,1,-9,4],[-9,1,-1,4],[9,2,0,5],[-9,2,0,5],[0,2,-9,5],[0,2,9,5],[6,3,6,0],[6,3,-6,0],[-6,3,-6,0],[-6,3,6,0],[6,3,7,0],[7,3,6,0],[6,3,-7,0],[-7,3,6,0],[-6,3,7,0],[7,3,-6,0],[-6,3,-7,0],[-7,3,-6,0],[5,3,7,4],[7,3,5,4],[5,3,-7,4],[-7,3,5,4],[-5,3,7,4],[7,3,-5,4],[-5,3,-7,4],[-7,3,-5,4],[4,3,7,4],[7,3,4,4],[4,3,-7,4],[-7,3,4,4],[-4,3,7,4],[7,3,-4,4],[-4,3,-7,4],[-7,3,-4,4]]),
    dict(id="ritual_symmetry", name="Symmetry of the Omega", key="AW032Symmetry", crystal="2",
         act=15000000, refresh=0, draft="stability and jar reagent checks not read; needs 4 reagent jars",
         start="L2: starts from its 116-stone layout for 15000000 LP with a level 2 activation crystal",
         effect="L3: Every 200 world ticks: OmegaStructureHandler.getStructureStabilityFactor(5 radius, up) gives stability, enchantability, enchantmentLevel (structure rules not read). If stability > 0 and one reagent totals >= 32000 across the 4 jars (getJarLocation not read): tickDuration = 18000 + 18000 x sqrt(stab/700). For a player on the stone (0.5 box at y+1.5) whose omega paradigm converts their armour: sets reagent amount, max, type and additional max HP, sends the reagent bar packet, drains 32000 from the jars with lightning, sets stone inactive.",
         layout=[[1,0,1,5],[1,0,-1,5],[-1,0,-1,5],[-1,0,1,5],[2,0,2,5],[2,0,-2,5],[-2,0,-2,5],[-2,0,2,5],[3,0,3,0],[3,0,-3,0],[-3,0,-3,0],[-3,0,3,0],[4,0,4,5],[4,0,-4,5],[-4,0,-4,5],[-4,0,4,5],[5,0,5,0],[5,0,-5,0],[-5,0,-5,0],[-5,0,5,0],[1,0,0,6],[-1,0,0,6],[0,0,-1,6],[0,0,1,6],[2,0,0,0],[-2,0,0,0],[0,0,-2,0],[0,0,2,0],[4,0,0,0],[-4,0,0,0],[0,0,-4,0],[0,0,4,0],[5,0,0,6],[-5,0,0,6],[0,0,-5,6],[0,0,5,6],[1,0,3,5],[3,0,1,5],[1,0,-3,5],[-3,0,1,5],[-1,0,3,5],[3,0,-1,5],[-1,0,-3,5],[-3,0,-1,5],[1,0,5,5],[5,0,1,5],[1,0,-5,5],[-5,0,1,5],[-1,0,5,5],[5,0,-1,5],[-1,0,-5,5],[-5,0,-1,5],[-5,0,2,1],[-5,0,-2,1],[5,0,2,2],[5,0,-2,2],[2,0,-5,3],[-2,0,-5,3],[2,0,5,4],[-2,0,5,4],[-5,0,3,1],[-5,0,-3,1],[5,0,3,2],[5,0,-3,2],[3,0,-5,3],[-3,0,-5,3],[3,0,5,4],[-3,0,5,4],[-5,0,4,1],[-5,0,-4,1],[5,0,4,2],[5,0,-4,2],[4,0,-5,3],[-4,0,-5,3],[4,0,5,4],[-4,0,5,4],[4,0,2,1],[4,0,-2,1],[-4,0,2,2],[-4,0,-2,2],[2,0,4,3],[-2,0,4,3],[2,0,-4,4],[-2,0,-4,4],[4,0,3,1],[4,0,-3,1],[-4,0,3,2],[-4,0,-3,2],[3,0,4,3],[-3,0,4,3],[3,0,-4,4],[-3,0,-4,4],[-2,0,1,4],[-2,0,-1,4],[-4,0,1,4],[-4,0,-1,4],[2,0,1,3],[2,0,-1,3],[4,0,1,3],[4,0,-1,3],[1,0,2,2],[-1,0,2,2],[1,0,4,2],[-1,0,4,2],[1,0,-2,1],[-1,0,-2,1],[1,0,-4,1],[-1,0,-4,1],[-3,0,2,2],[-3,0,-2,2],[3,0,2,1],[3,0,-2,1],[-2,0,-3,4],[2,0,-3,4],[-2,0,3,3],[2,0,3,3]]),
    dict(id="ritual_stalling", name="Duet of the Fused Souls", key="AW033Stalling", crystal="2",
         act=15000000, refresh=5000, draft="beacon check and omega stalling flag not confirmed; needs a level 4 beacon at y+5",
         start="L2: starts from its 124-stone layout for 15000000 LP with a level 2 activation crystal",
         effect="L3: Every 20 world ticks: beacon at (x,y+5,z) must be TileEntityBeacon with levels >= 4. For each player within 100 blocks horizontally and vertically, if the network can syphon refresh: gets their reagent's omega paradigm and sets omega stalling 100; syphons refresh x min(paradigm cost per tick, 1).",
         layout=[[1,0,1,2],[1,0,-1,2],[-1,0,-1,2],[-1,0,1,2],[2,0,1,5],[1,0,2,5],[2,0,-1,5],[-1,0,2,5],[-2,0,1,5],[1,0,-2,5],[-2,0,-1,5],[-1,0,-2,5],[4,0,0,1],[-4,0,0,1],[0,0,-4,1],[0,0,4,1],[5,0,0,3],[-5,0,0,3],[0,0,-5,3],[0,0,5,3],[4,0,4,4],[4,0,-4,4],[-4,0,-4,4],[-4,0,4,4],[3,0,4,4],[4,0,3,4],[3,0,-4,4],[-4,0,3,4],[-3,0,4,4],[4,0,-3,4],[-3,0,-4,4],[-4,0,-3,4],[5,1,0,1],[-5,1,0,1],[0,1,-5,1],[0,1,5,1],[5,2,0,3],[-5,2,0,3],[0,2,-5,3],[0,2,5,3],[4,3,0,1],[-4,3,0,1],[0,3,-4,1],[0,3,4,1],[4,4,0,1],[-4,4,0,1],[0,4,-4,1],[0,4,4,1],[3,5,0,0],[-3,5,0,0],[0,5,-3,0],[0,5,3,0],[2,5,0,2],[-2,5,0,2],[0,5,-2,2],[0,5,2,2],[1,5,0,6],[-1,5,0,6],[0,5,-1,6],[0,5,1,6],[5,1,3,1],[3,1,5,1],[5,1,-3,1],[-3,1,5,1],[-5,1,3,1],[3,1,-5,1],[-5,1,-3,1],[-3,1,-5,1],[6,1,3,5],[3,1,6,5],[6,1,-3,5],[-3,1,6,5],[-6,1,3,5],[3,1,-6,5],[-6,1,-3,5],[-3,1,-6,5],[6,1,4,2],[4,1,6,2],[6,1,-4,2],[-4,1,6,2],[-6,1,4,2],[4,1,-6,2],[-6,1,-4,2],[-4,1,-6,2],[6,1,5,0],[5,1,6,0],[6,1,-5,0],[-5,1,6,0],[-6,1,5,0],[5,1,-6,0],[-6,1,-5,0],[-5,1,-6,0],[4,2,4,2],[4,2,-4,2],[-4,2,-4,2],[-4,2,4,2],[4,3,4,4],[4,3,-4,4],[-4,3,-4,4],[-4,3,4,4],[4,4,4,4],[4,4,-4,4],[-4,4,-4,4],[-4,4,4,4],[4,2,3,0],[3,2,4,0],[4,2,-3,0],[-3,2,4,0],[-4,2,3,0],[3,2,-4,0],[-4,2,-3,0],[-3,2,-4,0],[3,5,3,3],[3,5,-3,3],[-3,5,-3,3],[-3,5,3,3],[2,5,3,4],[3,5,2,4],[2,5,-3,4],[-3,5,2,4],[-2,5,3,4],[3,5,-2,4],[-2,5,-3,4],[-3,5,-2,4]]),
    dict(id="ritual_crafting", name="Rhythm of the Beating Anvil", key="AW034Crafting", crystal="1",
         act=15000, refresh=10, gate=10,
         start="L2: starts from its 26-stone layout for 15000 LP with a level 1 activation crystal",
         effect="L3: Runs every tick if potentia present, else every 4 ticks. Essence < refresh: nausea. Reads 3x3 grid items from inventories around the stone at slot slotDesignation (ritual tag) via getSlotPositionForDirection (not read); a failed craft sets didLastCraftFail and the next run advances the slot. Output side is chosen by stone direction 1 south, 2 west, 3 north, 4 east at 2 blocks off; other sides are inputs; virtus adds output to inputs. Requires the output to accept the whole stack. Syphon loop past line 204 not read.",
         layout=[[1,1,1,3],[1,1,-1,3],[-1,1,-1,3],[-1,1,1,3],[1,1,0,3],[-1,1,0,3],[0,1,-1,3],[0,1,1,3],[0,1,0,4],[1,-1,2,2],[2,-1,1,2],[1,-1,-2,2],[-2,-1,1,2],[-1,-1,2,2],[2,-1,-1,2],[-1,-1,-2,2],[-2,-1,-1,2],[1,-1,1,2],[1,-1,-1,2],[-1,-1,-1,2],[-1,-1,1,2],[-1,-1,0,3],[1,-1,0,3],[0,-1,-1,3],[0,-1,0,2],[0,-1,1,1]]),
    dict(id="ritual_phantom_hands", name="Orchestra of the Phantom Hands", key="AW035PhantomHands", crystal="1",
         act=10000, refresh=0, draft="buffer chest scan and routing not read (Java performEffect past line 168)",
         start="L2: starts from its 24-stone layout for 10000 LP with a level 1 activation crystal",
         effect="L3: Every 20 world ticks: up to 4 output-focus buffer chests (getOutputBufferChestLocation, not read) are scanned for OutputRoutingFocus items; each focus group defines a RoutingFocusParadigm. Input buffer chests (getInputBufferChestLocation, not read) feed InputRoutingFocus items; items matching the paradigm are moved to the output chest with maximumAmount limits. Rest of performEffect (line 168 on) not read.",
         layout=[[1,0,1,0],[1,0,-1,0],[-1,0,-1,0],[-1,0,1,0],[2,0,1,2],[1,0,2,2],[2,0,-1,2],[-1,0,2,2],[-2,0,1,2],[1,0,-2,2],[-2,0,-1,2],[-1,0,-2,2],[4,0,0,1],[-4,0,0,1],[0,0,-4,1],[0,0,4,1],[5,0,0,3],[-5,0,0,3],[0,0,-5,3],[0,0,5,3],[4,0,4,1],[4,0,-4,1],[-4,0,-4,1],[-4,0,4,1]]),
    dict(id="ritual_sphere_island", name="Blood of the New Moon", key="AW036SphereIsland", crystal="2",
         act=10000, refresh=0, draft="swap sweep needs an inventory above with radius slot; cursor reset not read",
         start="L2: starts from its 16-stone layout for 10000 LP with a level 2 activation crystal",
         effect="L3: Every tick at essence >= refresh (else nausea). Needs an IInventory above: slot 0 stack size is the radius (capped at MAX_RADIUS), slot 1 stack size an extra vertical offset (min radius+3). Walks a sphere; a solid block at y-offset with air or fluid at y+offset is swapped (BlockTeleposer.swapBlocks), syphons refresh per swap; terrae 1 converts the emptied spot to dirt. Stone set inactive when the sweep ends.",
         layout=[[1,0,1,3],[1,0,-1,3],[-1,0,1,3],[-1,0,-1,3],[2,1,0,3],[0,1,2,3],[-2,1,0,3],[0,1,-2,3],[2,1,2,4],[2,1,-2,4],[-2,1,2,4],[-2,1,-2,4],[2,2,0,2],[0,2,2,2],[-2,2,0,2],[0,2,-2,5]]),
]

RITUALS += EXTRA

for r in RITUALS:
    data = build(r)
    (OUT / f"{r['id']}.json").write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    print("wrote", r["id"])
