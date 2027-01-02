import json
import os
import sys
import zipfile
from pathlib import Path

REPO = "C:/Users/legoc/Desktop/Code_Projects/rekkit"
OUT = os.path.join(REPO, "mods/thaumrust_4/content/data/thaumrust_4/thaumcraft/aspects")
JAR = "C:/Users/legoc/AppData/Roaming/.minecraft/versions/26.4.1/26.4.1.jar"
OWN = "thaumrust_4:"

COLOURS = ["black", "red", "green", "brown", "blue", "purple", "cyan", "light_gray",
           "gray", "pink", "lime", "yellow", "light_blue", "magenta", "orange", "white"]

ENG = {"air": "aer", "earth": "terra", "fire": "ignis", "water": "aqua", "order": "ordo",
       "entropy": "perditio", "void": "vacuos", "light": "lux", "weather": "tempestas",
       "motion": "motus", "cold": "gelum", "crystal": "vitreus", "metal": "metallum",
       "poison": "venenum", "energy": "potentia", "magic": "praecantatio", "aura": "auram",
       "undead": "mortuus", "death": "mortuus", "man": "humanus", "beast": "bestia",
       "mind": "cognitio", "plant": "herba", "senses": "sensus", "flight": "volatus",
       "mechanism": "machina", "slime": "limus", "eldritch": "alienis", "travel": "iter",
       "taint": "vitium", "exchange": "permutatio", "greed": "lucrum", "life": "victus",
       "heal": "victus", "hunger": "fames", "crop": "messis", "harvest": "messis",
       "armor": "tutamen", "craft": "fabrico", "tool": "instrumentum", "weapon": "telum",
       "trap": "vinculum", "tree": "arbor", "cloth": "pannus", "flesh": "corpus",
       "soul": "spiritus", "darkness": "tenebrae"}

ASPECTS = """
aer FFFF7E -
terra 56C000 -
ignis FF5A01 -
aqua 3CD4FC -
ordo D5D4EC -
perditio 404040 -
vacuos 888888 aer perditio
lux FFF663 aer ignis
tempestas FFFFFF aer aqua
motus CDCCF4 aer ordo
gelum E1FFFF ignis perditio
vitreus 80FFFF terra ordo
victus DE0005 aqua terra
venenum 89F000 aqua perditio
potentia C0FFFF ordo ignis
permutatio 578357 perditio ordo
metallum B5B5CD terra vitreus
mortuus 887788 victus perditio
volatus E7E7D7 aer motus
tenebrae 222222 vacuos lux
spiritus EBEBFB victus mortuus
sano FF2F34 victus ordo
iter E0585B motus terra
alienis 805080 vacuos tenebrae
praecantatio 9700C0 vacuos potentia
auram FFC0FF praecantatio aer
vitium 800080 praecantatio perditio
limus 01F800 victus aqua
herba 01AC00 victus terra
arbor 876531 aer herba
bestia 9F6409 motus victus
corpus EE478D mortuus bestia
exanimis 3A4000 motus mortuus
cognitio FFC2B3 ignis spiritus
sensus 0FD9FF aer spiritus
humanus FFD7C0 bestia cognitio
messis E1B371 herba humanus
perfodio DCD2D8 humanus terra
instrumentum 4040EE humanus ordo
meto EEAD82 messis instrumentum
telum C05050 instrumentum ignis
tutamen 00C0C0 instrumentum terra
fames 9A0305 victus vacuos
lucrum E6BE44 humanus fames
fabrico 809D80 humanus instrumentum
pannus EAEAC2 instrumentum bestia
machina 8080A0 motus instrumentum
vinculum 9A8080 motus perditio
"""

ITEMS = """
stone|earth 2
cobblestone|earth 1, entropy 1
dirt|earth 2
podzol|earth 1, plant 1
grass_block|earth 1, plant 1
farmland|earth 1, harvest 2
sand|earth 1, entropy 1
clay_ball|water 1, earth 1
clay|earth 3, water 3
terracotta|earth 4, fire 1
@COL_terracotta|earth 3, fire 1, senses 1
brick|earth 1, fire 1
nether_brick|fire 1
soul_sand|earth 1, trap 1, soul 1
netherrack|earth 2, fire 1
nether_bricks|earth 2, fire 1
end_stone|earth 1, darkness 1
gravel|earth 2
mycelium|earth 1, plant 1
glass|crystal 1
@COL_stained_glass|crystal 1
mossy_cobblestone|earth 1, plant 1, magic 1
obsidian|earth 2, fire 2, darkness 1
infested_stone|earth 2, beast 1, trap 1
stone_bricks|earth 2
mossy_stone_bricks|earth 1, plant 1
cracked_stone_bricks|earth 1, entropy 1
chiseled_stone_bricks|earth 1, order 1
chiseled_sandstone|magic 1
cut_sandstone|order 1
short_grass|plant 1, air 1
tall_grass|plant 1, air 1
lily_pad|plant 2, water 1
dead_bush|plant 1, entropy 1
vine|plant 1
wheat_seeds|plant 1
melon_seeds|plant 1
pumpkin_seeds|plant 1
melon_slice|hunger 1
nether_wart|plant 1, magic 1
poppy,blue_orchid,allium,azure_bluet,red_tulip,orange_tulip,white_tulip,pink_tulip,oxeye_daisy|plant 1, life 1, senses 1
dandelion|plant 1, life 1, senses 1
cactus|plant 3, water 1, entropy 1
brown_mushroom|plant 1, darkness 1, earth 1
red_mushroom|plant 1, darkness 1, fire 1
brown_mushroom_block|plant 2, darkness 1, earth 1
red_mushroom_block|plant 2, darkness 1, fire 1
sugar_cane|plant 1, water 1, air 1
wheat|crop 2, hunger 1
apple|crop 2, hunger 1
carrot|crop 1, hunger 1, senses 1
potato|crop 1, hunger 1, earth 1
baked_potato|crop 1, hunger 2
poisonous_potato|crop 1, poison 2
pumpkin|crop 2
melon|crop 2
name_tag|mind 2, beast 2
iron_horse_armor|armor 2, beast 2
golden_horse_armor|armor 4, beast 2
diamond_horse_armor|armor 6, beast 2
ice|cold 4
packed_ice|cold 3, earth 1
snowball|cold 1
cookie|hunger 1
potion|water 1, crystal 1
torch|light 1
cobweb|trap 2, cloth 1
flint|earth 1, tool 1
string|beast 1, cloth 1
slime_ball|slime 2
leather|cloth 2, beast 1, armor 1
rotten_flesh|man 1, flesh 2
feather|flight 2, air 1
bone|death 2, flesh 1
egg|slime 1, life 1, beast 1
spider_eye|senses 2, beast 2, poison 2
gunpowder|fire 4, entropy 4
@COL_wool|cloth 4, craft 1
cod|flesh 3, life 1, water 1
cooked_cod|craft 1, flesh 4, hunger 3
chicken|flesh 3, life 2, beast 1
cooked_chicken|craft 1, flesh 4, hunger 3
porkchop|flesh 3, life 1, beast 1
cooked_porkchop|craft 1, flesh 3, hunger 3
beef|flesh 4, life 2, beast 1
cooked_beef|craft 1, flesh 4, hunger 4
blaze_rod|fire 4, magic 2
saddle|beast 2, cloth 3, travel 3
ender_pearl|eldritch 4, magic 2, travel 4
ghast_tear|water 1, undead 4, soul 4
skeleton_skull|death 4, soul 4, undead 4
wither_skeleton_skull|death 4, soul 4, undead 4, poison 4
zombie_head|death 4, soul 4, flesh 4
player_head|death 4, soul 4, man 4
creeper_head|death 4, soul 4, entropy 2, fire 2
music_disc_11|senses 4, air 4, greed 4
music_disc_13|senses 4, air 4, water 4, greed 4
music_disc_cat|senses 4, air 4, beast 4, greed 4
music_disc_chirp|senses 4, air 4, earth 4, greed 4
music_disc_far|senses 4, air 4, eldritch 4, greed 4
music_disc_mellohi|senses 4, air 4, craft 4, greed 4
music_disc_stal|senses 4, air 4, darkness 4, greed 4
music_disc_strad|senses 4, air 4, mechanism 4, greed 4
music_disc_ward|senses 4, air 4, magic 4, greed 4
music_disc_blocks|senses 4, air 4, tool 4, greed 4
music_disc_wait|senses 4, air 4, trap 4, greed 4
nether_star|eldritch 8, magic 8, order 8, light 8
chainmail_helmet|metal 8
chainmail_chestplate|metal 12
chainmail_leggings|metal 11
chainmail_boots|metal 7
paper|mind 1
book|mind 3
bookshelf|mind 8
dragon_egg|eldritch 8, beast 8, magic 8
ender_eye|senses 4
arrow|weapon 1
glass_bottle|void 1
chest|void 4
golden_apple|magic 2, heal 4
enchanted_golden_apple|magic 4, heal 8
bowl|void 1
mushroom_stew|hunger 4
minecart|mechanism 2, travel 4
iron_door|mechanism 2, motion 1
oak_door|mechanism 1, motion 1
oak_boat|water 4, travel 4
flint_and_steel|fire 4
fishing_rod|water 1, tool 1
bucket|metal 8, void 1
water_bucket|water 4
lava_bucket|fire 4, earth 1, hunger 2, heal 2, water 2
brewing_stand|craft 2, water 2
milk_bucket|hunger 2, heal 2, water 2
cake|water 4, hunger 4, life 4
stone_button|mechanism 1
rail|metal 1, travel 1
detector_rail|mechanism 1, senses 1
powered_rail|mechanism 1, energy 1
activator_rail|mechanism 2
oak_fence_gate|mechanism 1, travel 1
oak_pressure_plate|mechanism 1, senses 1
stone_pressure_plate|mechanism 1, senses 1
light_weighted_pressure_plate|mechanism 1, senses 1
heavy_weighted_pressure_plate|mechanism 1, senses 1
lever|mechanism 1
redstone_torch|mechanism 2
piston|mechanism 2, motion 4
sticky_piston|mechanism 2, motion 4
jukebox|senses 4, mechanism 2, air 4
note_block|senses 4, mechanism 1, air 4
oak_trapdoor|motion 1
furnace|fire 2
enchanting_table|magic 8, craft 4
crafting_table|craft 4
clock|mechanism 2
anvil|metal 64, craft 2, tool 2, aura 2, magic 2, exchange 2, mechanism 1
beacon|aura 2, magic 2, exchange 2
oak_button|mechanism 1
carrot_on_a_stick|travel 4
flower_pot|void 1, plant 1
golden_carrot|senses 2
ender_chest|exchange 2, travel 2, void 4
hopper|mechanism 1, exchange 1, void 1
dropper|mechanism 1, exchange 1, void 1
dispenser|mechanism 1, exchange 1, void 1
tripwire_hook|senses 1, mechanism 1, trap 1
daylight_detector|senses 2, light 3, mechanism 3
bedrock|void 16, entropy 16, earth 16, darkness 16
coal|energy 2, fire 2
charcoal|energy 2, fire 2
redstone|energy 2, mechanism 1
glowstone_dust|senses 1, light 2
glowstone|senses 3, light 10
quartz|crystal 1, energy 1
redstone_ore|earth 1, energy 2, mechanism 2
coal_ore|earth 1, energy 2, fire 1
iron_ingot|metal 4
gold_ingot|metal 3, greed 2
iron_nugget|metal 1
thaumrust_4:air_shard|magic 1, air 2, crystal 1
thaumrust_4:fire_shard|magic 1, fire 2, crystal 1
thaumrust_4:water_shard|magic 1, water 2, crystal 1
thaumrust_4:earth_shard|magic 1, earth 2, crystal 1
thaumrust_4:order_shard|magic 1, order 2, crystal 1
thaumrust_4:entropy_shard|magic 1, entropy 2, crystal 1
thaumrust_4:cinnabar_ore|earth 1, metal 2, exchange 2, poison 1
thaumrust_4:air_infused_stone|earth 1, air 3, crystal 2
thaumrust_4:fire_infused_stone|earth 1, fire 3, crystal 2
thaumrust_4:water_infused_stone|earth 1, water 3, crystal 2
thaumrust_4:earth_infused_stone|earth 1, earth 4, crystal 2
thaumrust_4:order_infused_stone|earth 1, order 3, crystal 2
thaumrust_4:entropy_infused_stone|earth 1, entropy 3, crystal 2
thaumrust_4:amber_bearing_stone|earth 1, trap 3, crystal 2
thaumrust_4:greatwood_log|tree 3, magic 1
thaumrust_4:silverwood_log|tree 3, magic 1, order 1
thaumrust_4:greatwood_leaves|plant 1
thaumrust_4:silverwood_leaves|plant 1
thaumrust_4:shimmerleaf|plant 2, tree 1, magic 1
thaumrust_4:cinderpearl|plant 2, tree 1, magic 1
thaumrust_4:vishroom|plant 2, exchange 2, magic 2
thaumrust_4:ethereal_bloom|plant 2, fire 2, magic 2
thaumrust_4:zombie_brain|flesh 2, mind 4, undead 2
thaumrust_4:chicken_nugget|hunger 1
thaumrust_4:beef_nugget|hunger 1
thaumrust_4:pork_nugget|hunger 1
thaumrust_4:fish_nugget|hunger 1
thaumrust_4:triple_meat_treat|heal 1
thaumrust_4:ethereal_essence|aura 2
thaumrust_4:goggles_of_revealing|senses 4
thaumrust_4:focus_pech|magic 5, poison 5, entropy 5, eldritch 5, weapon 5
thaumrust_4:table|tool 1
thaumrust_4:research_table|mind 4
thaumrust_4:alchemical_furnace|magic 8, water 8, craft 8
thaumrust_4:thaumium_nugget|order 1, metal 6, earth 1
thaumrust_4:void_metal_nugget|order 1, metal 4, earth 1, exchange 4, poison 2
thaumrust_4:tin_nugget|order 1, metal 5, earth 1, crystal 2
thaumrust_4:silver_nugget|order 1, metal 5, earth 1, greed 2
thaumrust_4:lead_nugget|order 1, metal 5, earth 1, order 2
thaumrust_4:copper_nugget|order 1, metal 5, earth 1, exchange 2
thaumrust_4:common_treasure_bag|greed 8
thaumrust_4:uncommon_treasure_bag|greed 16
thaumrust_4:rare_treasure_bag|greed 32
"""

TAGS = """
c:stones|earth 2
c:cobblestones|earth 1, entropy 1
minecraft:logs|tree 4
minecraft:planks|tree 1
minecraft:wooden_slabs|tree 1
minecraft:wooden_stairs|tree 1
c:rods/wooden|tree 1
minecraft:saplings|tree 1, plant 2
minecraft:leaves|plant 1
c:dyes/@COL|senses 1
c:ores/lapis|earth 1, senses 3
c:ores/diamond|earth 1, greed 3, crystal 3
c:gems/diamond|crystal 4, greed 4
c:ores/redstone|earth 1, energy 2, mechanism 2
c:ores/emerald|earth 1, greed 4, crystal 3
c:gems/emerald|crystal 4, greed 5
c:ores/quartz|earth 1, crystal 3
c:nuggets/iron|metal 1
c:ores/iron|earth 1, metal 3
c:dusts/iron|metal 3, entropy 1
c:ores/gold|earth 1, metal 2, greed 1
c:dusts/gold|metal 2, entropy 1, greed 1
c:dusts/redstone|energy 2, mechanism 1
c:dusts/glowstone|senses 1, light 2
c:glowstone|senses 3, light 10
c:nuggets/copper|metal 1
c:ingots/copper|metal 3, exchange 1
c:dusts/copper|metal 2, entropy 1, exchange 1
c:ores/copper|metal 2, earth 1, exchange 1
c:nuggets/tin|metal 1
c:ingots/tin|metal 3, crystal 1
c:dusts/tin|metal 2, entropy 1, crystal 1
c:ores/tin|metal 3, entropy 1, crystal 1
c:nuggets/silver|metal 1
c:ingots/silver|metal 3, greed 1
c:dusts/silver|metal 2, entropy 1, greed 1
c:ores/silver|metal 3, entropy 1, greed 1
c:nuggets/lead|metal 1
c:ingots/lead|metal 3, order 1
c:dusts/lead|metal 2, entropy 1, order 1
c:ores/lead|metal 3, entropy 1, order 1
"""

ENTITIES = """
minecraft:zombie|undead 2, man 1, earth 1
minecraft:giant|undead 4, man 3, earth 3
minecraft:skeleton|undead 3, man 1, earth 1
minecraft:skeleton#wither|undead 4, man 1, fire 2
minecraft:creeper|plant 2, fire 2
minecraft:creeper#powered|plant 3, fire 3, energy 3
minecraft:horse|beast 4, earth 1, air 1
minecraft:pig|beast 2, earth 2
minecraft:experience_orb|mind 5
minecraft:sheep|beast 2, earth 2
minecraft:cow|beast 3, earth 3
minecraft:mooshroom|beast 3, plant 1, earth 2
minecraft:snow_golem|cold 3, water 1
minecraft:ocelot|beast 3, entropy 3
minecraft:chicken|beast 2, flight 2, air 1
minecraft:squid|beast 2, water 2
minecraft:wolf|beast 3, earth 3
minecraft:bat|beast 1, flight 1, air 1
minecraft:boat|mechanism 2, water 2
minecraft:spider|beast 3, entropy 2
minecraft:slime|slime 2, water 2
minecraft:ghast|undead 3, fire 2
minecraft:zombified_piglin|undead 4, fire 2
minecraft:enderman|eldritch 4, travel 2, air 2
minecraft:cave_spider|beast 2, poison 2, earth 1
minecraft:silverfish|beast 1, earth 1
minecraft:blaze|eldritch 4, fire 1
minecraft:magma_cube|slime 3, fire 2
minecraft:ender_dragon|eldritch 20, beast 20, entropy 20
minecraft:wither|undead 20, entropy 20, fire 15
minecraft:witch|man 3, magic 2, fire 1
minecraft:villager|man 3, air 2
minecraft:iron_golem|metal 4, earth 3
minecraft:minecart|mechanism 3, air 2
minecraft:chest_minecart|mechanism 3, air 1, void 1
minecraft:furnace_minecart|mechanism 3, air 1, fire 1
minecraft:tnt_minecart|mechanism 3, air 1, fire 1
minecraft:hopper_minecart|mechanism 3, air 1, exchange 1
minecraft:spawner_minecart|mechanism 3, air 1, magic 1
minecraft:end_crystal|eldritch 3, magic 3, heal 3
minecraft:item_frame|senses 3, cloth 1
minecraft:painting|senses 5, cloth 3
thaumrust_4:primal_orb|air 5, entropy 10, magic 10, energy 10
thaumrust_4:firebat|beast 2, flight 1, fire 2
thaumrust_4:pech#0|man 2, magic 2, exchange 2, greed 2
thaumrust_4:pech#1|man 2, magic 2, exchange 2, weapon 2
thaumrust_4:pech#2|man 2, magic 4, exchange 2
thaumrust_4:thaum_slime|slime 2, magic 1, water 1
thaumrust_4:brainy_zombie|undead 3, man 1, mind 1, earth 1
thaumrust_4:giant_brainy_zombie|undead 4, man 2, mind 1, earth 2
thaumrust_4:taintacle|taint 3, water 2
thaumrust_4:taintacle_tiny|taint 1, water 1
thaumrust_4:taint_spider|taint 1, earth 1
thaumrust_4:taint_spore|taint 2, air 2
thaumrust_4:taint_swarmer|taint 2, air 2
thaumrust_4:taint_swarm|taint 3, air 3
thaumrust_4:tainted_pig|taint 2, earth 2
thaumrust_4:tainted_sheep|taint 2, earth 2
thaumrust_4:tainted_cow|taint 3, earth 3
thaumrust_4:tainted_chicken|taint 2, flight 2, air 1
thaumrust_4:tainted_villager|taint 3, air 2
thaumrust_4:tainted_creeper|taint 2, fire 2
thaumrust_4:mind_spider|taint 2, fire 2
thaumrust_4:eldritch_guardian|eldritch 4, death 2, undead 4
thaumrust_4:eldritch_orb|eldritch 2, death 2
thaumrust_4:cultist_knight|eldritch 1, man 2, entropy 1
thaumrust_4:cultist_cleric|eldritch 1, man 2, entropy 1
thaumrust_4:golem|air 2, earth 2, magic 2
"""


def load_aspects():
    out = {}
    for line in ASPECTS.strip().splitlines():
        name, colour, *parents = line.split()
        out[name] = {"name": name.capitalize(), "colour": colour,
                     "parents": [] if parents == ["-"] else parents}
    return out


def read_rows(text):
    for line in text.strip().splitlines():
        ids, amounts = line.split("|")
        yield ids.split(","), amounts


def expand(raw):
    return [raw.replace("@COL", c) for c in COLOURS] if "@COL" in raw else [raw]


def parse_aspects(text, aspects):
    out = {}
    for part in text.split(","):
        name, amount = part.split()
        key = ENG.get(name, name)
        if key not in aspects:
            raise SystemExit(f"unknown aspect word {name!r} in {text!r}")
        out[key] = out.get(key, 0) + int(amount)
    return out


def jar_members(z, names, tag):
    path = f"data/minecraft/tags/item/{tag}.json"
    if path not in names:
        return None
    out = []
    for value in json.loads(z.read(path))["values"]:
        value = value if isinstance(value, str) else value["id"]
        if value.startswith("#"):
            out += jar_members(z, names, value[1:].split(":", 1)[-1]) or []
        else:
            out.append(value)
    return out


def c_members(tid, vanilla):
    path = tid[len("c:"):]
    form, _, mat = path.rpartition("/")
    if form == "":
        names = [mat, mat[:-1]]
    elif form == "ores":
        names = [f"{mat}_ore", f"deepslate_{mat}_ore"]
    elif form == "ingots":
        names = [f"{mat}_ingot"]
    elif form == "nuggets":
        names = [f"{mat}_nugget"]
    elif form == "gems":
        names = [mat]
    elif form == "dyes":
        names = [f"{mat}_dye"]
    elif form == "dusts":
        names = [f"{mat}_dust", mat]
    elif form == "rods" and mat == "wooden":
        names = ["stick"]
    else:
        return None
    found = [f"minecraft:{n}" for n in names if f"minecraft:{n}" in vanilla]
    return found or None


def alternatives(ing):
    if isinstance(ing, list):
        return [alt for x in ing for alt in alternatives(x)]
    if isinstance(ing, dict):
        if "tag" in ing:
            return ["#" + ing["tag"]]
        return [ing.get("item", ing.get("id"))]
    return [ing]


def recipe_of(data):
    kind = data.get("type")
    if kind not in ("minecraft:crafting_shaped", "minecraft:crafting_shapeless", "minecraft:smelting"):
        return None
    res = data["result"]
    rid = res if isinstance(res, str) else res.get("id", res.get("item"))
    rid = rid if ":" in rid else "minecraft:" + rid
    count = res.get("count", data.get("count", 1)) if isinstance(res, dict) else data.get("count", 1)
    if kind == "minecraft:smelting":
        slots = [alternatives(data["ingredient"])]
    elif kind == "minecraft:crafting_shapeless":
        slots = [alternatives(x) for x in data["ingredients"][:9]]
    else:
        key = data["key"]
        slots = [alternatives(key[c]) for row in data["pattern"] for c in row if c in key][:9]
    slots = [[a if ":" in a or a.startswith("#") else "minecraft:" + a for a in alts] for alts in slots]
    return rid, int(count), slots


def derive(z, names, vanilla, items, data_dir):
    recipes = [json.loads(z.read(n)) for n in names
               if n.startswith("data/minecraft/recipe/") and n.endswith(".json")]
    recipes += [json.loads(p.read_text(encoding="utf-8")) for p in sorted((data_dir / "recipe").rglob("*.json"))]
    by_result = {}
    for rec in map(recipe_of, recipes):
        if rec:
            by_result.setdefault(rec[0], []).append((rec[1], rec[2]))
    memo = {}

    def tag_members(tid):
        ns, _, path = tid.partition(":") if ":" in tid else ("minecraft", "", tid)
        if ns == "c":
            return c_members("c:" + path, vanilla) or []
        if ns == "minecraft":
            return jar_members(z, names, path) or []
        file = data_dir / "tags" / "item" / f"{path}.json"
        if not file.exists():
            return []
        out = []
        for value in json.loads(file.read_text(encoding="utf-8"))["values"]:
            value = value if isinstance(value, str) else value["id"]
            if value.startswith("#"):
                out += tag_members(value[1:])
            else:
                out.append(value if ":" in value else "minecraft:" + value)
        return out

    def value(alt, path):
        if alt.startswith("#"):
            for member in tag_members(alt[1:]):
                got = aspects_of(member, path)
                if got:
                    return got
            return None
        return aspects_of(alt, path)

    def aspects_of(iid, path):
        if iid in items:
            return items[iid]
        if iid in memo:
            return memo[iid]
        if iid in path or len(path) >= 100:
            return None
        best = None
        for count, slots in by_result.get(iid, []):
            total = {}
            for alts in slots:
                got = None
                for alt in alts:
                    got = value(alt, path + (iid,))
                    if got:
                        break
                for key, amount in (got or {}).items():
                    total[key] = total.get(key, 0) + amount
            mid = {k: min(64, int(v * 0.75) // count) for k, v in total.items()}
            mid = {k: v for k, v in mid.items() if v > 0}
            if mid and (best is None or sum(mid.values()) < sum(best.values())):
                best = mid
        memo[iid] = best
        return best

    out = {}
    for iid in sorted(set(vanilla) | set(by_result)):
        if iid in items:
            continue
        got = aspects_of(iid, ())
        if got:
            out[iid] = dict(sorted(got.items()))
    return out


def main():
    aspects = load_aspects()
    conditions = {"wither": ("SkeletonType", 1), "powered": ("powered", 1),
                  "0": ("PechType", 0), "1": ("PechType", 1), "2": ("PechType", 2)}
    with zipfile.ZipFile(JAR) as z:
        names = set(z.namelist())
        vanilla = {"minecraft:" + n[len("assets/minecraft/items/"):-5] for n in names
                   if n.startswith("assets/minecraft/items/") and n.endswith(".json")}
        read = {"items": 0, "tags": 0, "entities": 0}
        written = {"items": 0, "tags": 0, "entities": 0}
        unplaced = []
        items, tags, entities, derived = {}, {}, [], {}

        for ids, amounts in read_rows(ITEMS):
            read["items"] += 1
            parsed = parse_aspects(amounts, aspects)
            hit = False
            for raw in ids:
                for iid in expand(raw):
                    full = iid if ":" in iid else "minecraft:" + iid
                    if full.startswith(OWN) or full in vanilla:
                        items[full] = parsed
                        hit = True
                    else:
                        unplaced.append(f"item {full}")
            written["items"] += hit

        for ids, amounts in read_rows(TAGS):
            read["tags"] += 1
            parsed = parse_aspects(amounts, aspects)
            hit = False
            for raw in ids:
                for tid in expand(raw):
                    if tid.startswith("c:"):
                        members = c_members(tid, vanilla)
                    else:
                        members = jar_members(z, names, tid.split(":", 1)[-1])
                    if members is None:
                        unplaced.append(f"tag {tid}")
                        continue
                    tags[tid] = parsed
                    hit = True
                    for member in members:
                        pool = derived.setdefault(member, {})
                        for key, amount in parsed.items():
                            pool[key] = pool.get(key, 0) + amount
            written["tags"] += hit

        for member, pool in derived.items():
            items.setdefault(member, pool)

        derived_items = derive(z, names, vanilla, items, Path(OUT).parents[1])

        for ids, amounts in read_rows(ENTITIES):
            read["entities"] += 1
            parsed = parse_aspects(amounts, aspects)
            hit = False
            for eid in ids:
                base, _, cond = eid.partition("#")
                if not (base.startswith(OWN) or base in vanilla or base.startswith("minecraft:")):
                    unplaced.append(f"entity {eid}")
                    continue
                entry = {"id": base, "aspects": parsed}
                if cond:
                    key, value = conditions[cond]
                    entry["when"] = {key: value}
                entities.append(entry)
                hit = True
            written["entities"] += hit

        for name in aspects:
            entities.append({"id": OWN + "wisp", "when": {"Type": name},
                             "aspects": parse_aspects(f"{name} 2, air 1, magic 1", aspects)})

    writes = {"items.json": items, "tags.json": tags, "entities.json": entities,
              "aspects.json": aspects, "derived.json": derived_items}
    os.makedirs(OUT, exist_ok=True)
    for fname, data in writes.items():
        with open(os.path.join(OUT, fname), "w", encoding="utf-8", newline="\n") as f:
            json.dump(data, f, indent=2, sort_keys=True)
            f.write("\n")
        print(fname, len(data))
    for kind in read:
        print(f"{kind}: rows read {read[kind]}, rows written {written[kind]}")
    print("rows not placed:")
    for line in unplaced:
        print("  " + line)


if __name__ == "__main__":
    sys.exit(main())
