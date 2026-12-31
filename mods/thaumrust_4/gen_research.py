"""Thaumcraft 4 research book data and lang: one JSON per category plus lang/research.part.json.
Rerun after any change: python mods/thaumrust_4/gen_research.py"""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from research_text import alchemy, artifice, basics, eldritch, golemancy, thaumaturgy

MOD = "thaumrust_4"
ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "mods" / MOD / "content"
RESEARCH = CONTENT / "data" / MOD / "thaumcraft" / "research"
LANG = CONTENT.parent / "lang"
PROSE = {"basics": basics.PROSE, "thaumaturgy": thaumaturgy.PROSE, "alchemy": alchemy.PROSE, "artifice": artifice.PROSE, "golemancy": golemancy.PROSE, "eldritch": eldritch.PROSE}

ASP = {
    "AIR": "aer", "EARTH": "terra", "FIRE": "ignis", "WATER": "aqua", "ORDER": "ordo", "ENTROPY": "perditio",
    "VOID": "vacuos", "LIGHT": "lux", "TRAVEL": "iter", "MOTION": "motus", "COLD": "gelum", "CRYSTAL": "vitreus",
    "LIFE": "victus", "POISON": "venenum", "ENERGY": "potentia", "EXCHANGE": "permutatio", "METAL": "metallum",
    "DEATH": "mortuus", "FLIGHT": "volatus", "DARKNESS": "tenebrae", "UNDEAD": "exanimis", "HEAL": "sano",
    "ELDRITCH": "alienis", "MAGIC": "praecantatio", "AURA": "auram", "TAINT": "vitium", "SLIME": "limus",
    "PLANT": "herba", "TREE": "arbor", "BEAST": "bestia", "FLESH": "corpus", "MIND": "cognitio", "SENSES": "sensus",
    "MAN": "humanus", "CROP": "messis", "MINE": "perfodio", "TOOL": "instrumentum", "HARVEST": "meto",
    "WEAPON": "telum", "ARMOR": "tutamen", "HUNGER": "fames", "GREED": "lucrum", "CRAFT": "fabrico",
    "CLOTH": "pannus", "MECHANISM": "machina", "TRAP": "vinculum", "SOUL": "spiritus",
}
KIND = {"C": "crafting", "A": "arcane", "I": "infusion", "X": "crucible"}
FLAGS = ("special", "secondary", "round", "stub", "virtual", "concealed", "hidden", "lost", "auto_unlock")
FLAG_NAME = {"virtual": "virtual", "auto": "auto_unlock"}

TABLE = """
[basics]
aspects|0,0|0|phial_of_essentia|-|-|-|stub,round,auto|0|-|T T T
pech|-4,-4|0|thaumonomicon|-|-|-|stub,round,auto|0|-|T T
nodes|-2,0|0|aura_node|-|-|-|stub,round,auto|0|-|T T T
warp|0,2|0|bottled_taint|-|-|-|stub,round,auto|0|-|T T T
research|2,0|0|scribing_tools|-|-|-|stub,round,auto|0|-|T T T T T T T T T T T T
knowfrag|3,-2|0|knowledge_fragment|-|research|-|stub,round,auto|0|-|T
thaumonomicon|1,-2|0|thaumonomicon|-|research|-|stub,round,auto|0|-|T T
ore|-2,-2|0|cinnabar_ore|-|-|-|stub,round,auto|0|-|T T T T
plants|-2,-4|0|shimmerleaf|-|-|-|stub,round,auto|0|-|T C:greatwood_planks T C:silverwood_planks T T T T
enchant|-4,-2|0|runic_matrix|-|-|-|stub,round,auto|0|-|T T
nodetapper1|-4,1|2|node_transducer|AURA 3,MAGIC 3,MOTION 3,EXCHANGE 3|nodes|-|round|0|-|T
nodepreserve|-6,2|2|node_stabilizer|AURA 3,GREED 3,SENSES 3|nodetapper1|-|round|0|-|T
nodejar|-7,4|3|node_in_a_jar|AURA 6,GREED 3,EXCHANGE 3,MOTION 3|nodepreserve|-|concealed|0|-|T T
nodetapper2|-3,3|2|node_transducer|AURA 6,MAGIC 3,MOTION 3,EXCHANGE 3|nodetapper1|-|special,round|0|-|T
researcher1|4,1|1|research_table|MIND 3,SENSES 3,ORDER 3|research|-|round|0|-|T
deconstructor|6,2|1|deconstruction_table|MIND 3,CRAFT 3,ENTROPY 3|researcher1|-|round|0|-|T A:deconstruction_table T
researcher2|3,3|2|research_table|MIND 6,ORDER 3,SENSES 3,MAGIC 3|researcher1|-|round,special|1|-|T
researchdupe|4,5|3|research_table|MIND 6,EXCHANGE 3,SENSES 3,GREED 3,CRAFT 3|researcher2|-|round|0|-|T
crimson|0,4|0|crimson_rites|-|-|-|stub,hidden,round,special|3|-|T
[thaumaturgy]
basicthaumaturgy|0,0|0|wand|-|-|-|round,stub,auto|0|-|T T C:iron_wand_cap
focusfire|2,-2|1|focus_fire|FIRE 3,MAGIC 3|basicthaumaturgy|-|-|0|-|T A:focus_fire
focusfrost|1,-5|1|focus_frost|WATER 3,MAGIC 3,COLD 6|focusfire|-|concealed,secondary|0|-|T A:focus_frost
focushellbat|3,-7|2|focus_hellbat|TRAVEL 3,BEAST 6,FIRE 3,MAGIC 3|-|focusfire,infusion|hidden|2|e:Thaumcraft.Firebat,a:FIRE|T I:focus_hellbat
focusexcavation|0,-3|2|focus_excavation|EARTH 3,ENTROPY 3,MAGIC 3|focusfire|-|concealed|0|-|T A:focus_excavation
focuswarding|-2,-4|3|focus_warding|EARTH 6,ARMOR 3,ORDER 3,MIND 3|focusexcavation,infusion|-|concealed|0|-|T I:focus_warding
focusshock|3,-5|1|focus_shock|AIR 3,ENERGY 6,MAGIC 3|focusfire|-|concealed,secondary|0|-|T A:focus_shock
focustrade|4,-3|2|focus_trade|EARTH 3,EXCHANGE 6,MAGIC 3|focusfire|-|concealed|0|-|T A:focus_trade
focusportablehole|7,-2|2|focus_portable_hole|TRAVEL 3,ENTROPY 3,ELDRITCH 6,AIR 3|focustrade,infusion|-|concealed|0|-|T I:focus_portable_hole
focuspouch|4,-1|1|focus_pouch|VOID 6,MAGIC 3,TOOL 3|focusfire|-|secondary|0|-|T
cap_iron|0,0|0|iron_wand_cap|-|-|-|auto|0|-|T
cap_gold|3,2|1|gold_wand_cap|METAL 3,GREED 3,TOOL 3|basicthaumaturgy|-|-|0|-|T A:gold_wand_cap
cap_thaumium|5,4|2|thaumium_wand_cap|METAL 6,MAGIC 6,TOOL 3,AURA 3|cap_gold,thaumium,infusion|-|-|0|-|T A:inert_thaumium_wand_cap I:thaumium_wand_cap
cap_copper|2,0|1|copper_wand_cap|METAL 3,EXCHANGE 3,TOOL 3|basicthaumaturgy|-|-|0|-|T A:copper_wand_cap
cap_silver|5,1|1|silver_wand_cap|METAL 3,GREED 3,TOOL 3,AURA 3|cap_gold,infusion|-|concealed|0|-|T A:inert_silver_wand_cap I:silver_wand_cap
rod_wood|0,0|0|wand|-|-|-|auto|0|-|T
rod_greatwood|-5,2|1|greatwood_wand_rod|TOOL 3,TREE 6,MAGIC 3|basicthaumaturgy|-|-|0|-|T A:greatwood_wand_rod
rod_reed|-5,-1|2|reed_wand_rod|TOOL 3,AIR 6,PLANT 3,MAGIC 3|rod_greatwood,infusion|-|secondary,concealed|0|-|T I:reed_wand_rod
rod_blaze|-7,0|2|blaze_wand_rod|TOOL 3,FIRE 6,ENERGY 3,MAGIC 3|rod_greatwood,infusion|-|secondary,concealed|0|-|T I:blaze_wand_rod
rod_obsidian|-8,2|2|obsidian_wand_rod|TOOL 3,EARTH 6,FIRE 3,MAGIC 3|rod_greatwood,infusion|-|secondary,concealed|0|-|T I:obsidian_wand_rod
rod_ice|-7,4|2|icy_wand_rod|TOOL 3,COLD 6,WATER 3,MAGIC 3|rod_greatwood,infusion|-|secondary,concealed|0|-|T I:ice_wand_rod
rod_quartz|-5,5|2|quartz_wand_rod|TOOL 3,ORDER 6,CRYSTAL 3,MAGIC 3|rod_greatwood,infusion|-|secondary,concealed|0|-|T I:quartz_wand_rod
rod_bone|-3,0|2|bone_wand_rod|TOOL 3,ENTROPY 6,UNDEAD 3,MAGIC 3|rod_greatwood,infusion|-|secondary,concealed|1|-|T
rod_silverwood|-2,5|3|silverwood_wand_rod|TOOL 6,TREE 6,MAGIC 9|rod_greatwood,infusion|-|-|0|-|T I:silverwood_wand_rod
sceptre|0,4|3|wand|TOOL 6,CRAFT 6,TREE 6,MAGIC 9|rod_silverwood|-|concealed|0|-|T
rod_greatwood_staff|-1,7|1|greatwood_staff_core|TOOL 3,TREE 6,MAGIC 3|rod_silverwood|-|-|0|-|T T A:greatwood_staff_core
rod_reed_staff|-5,-2|2|reed_staff_core|TOOL 3,AIR 6,PLANT 3,MAGIC 3|rod_reed|rod_greatwood_staff|secondary,concealed|0|-|T A:reed_staff_core
rod_blaze_staff|-8,-1|2|blaze_staff_core|TOOL 3,FIRE 6,ENERGY 3,MAGIC 3|rod_blaze|rod_greatwood_staff|secondary,concealed|0|-|T A:blaze_staff_core
rod_obsidian_staff|-9,2|2|obsidian_staff_core|TOOL 3,EARTH 6,FIRE 3,MAGIC 3|rod_obsidian|rod_greatwood_staff|secondary,concealed|0|-|T A:obsidian_staff_core
rod_ice_staff|-8,5|2|icy_staff_core|TOOL 3,COLD 6,WATER 3,MAGIC 3|rod_ice|rod_greatwood_staff|secondary,concealed|0|-|T A:icy_staff_core
rod_quartz_staff|-4,6|2|quartz_staff_core|TOOL 3,ORDER 6,CRYSTAL 3,MAGIC 3|rod_quartz|rod_greatwood_staff|secondary,concealed|0|-|T A:quartz_staff_core
rod_bone_staff|-2,-1|2|bone_staff_core|TOOL 3,ENTROPY 6,UNDEAD 3,MAGIC 3|rod_bone|rod_greatwood_staff|secondary,concealed|1|-|T A:bone_staff_core
rod_silverwood_staff|-1,5|3|silverwood_staff_core|TOOL 6,TREE 6,MAGIC 9|rod_silverwood|rod_greatwood_staff|secondary,concealed|0|-|T A:silverwood_staff_core
wandped|-9,-6|2|wand_recharge_pedestal|AURA 6,MAGIC 3,EXCHANGE 3,ENERGY 3|infusion,nodepreserve,nodestabilizer|-|concealed|0|-|T I:wand_recharge_pedestal
visamulet|-9,-8|2|mundane_amulet|AURA 3,MAGIC 6,ENERGY 3,VOID 3|wandped|-|concealed|0|-|T T
wandpedfoc|-10,-7|3|compound_recharge_focus|AURA 6,MAGIC 6,EXCHANGE 6,ENERGY 3,TOOL 3|wandped|-|secondary,concealed|0|-|T I:compound_recharge_focus
nodestabilizer|-7,-4|1|node_stabilizer|AURA 4,ORDER 4,ENERGY 4|nodepreserve|-|-|0|-|T A:node_stabilizer T
nodestabilizeradv|-8,-3|2|advanced_node_stabilizer|AURA 9,MAGIC 6,ORDER 6,ENERGY 6|nodestabilizer|-|secondary,concealed|0|-|T I:advanced_node_stabilizer
vispower|-5,-6|2|node_transducer|AURA 3,MECHANISM 3,ENERGY 6|nodestabilizer|-|special|0|-|T A:node_transducer T T A:vis_relay T T
vischargerelay|-7,-6|2|vis_charge_relay|MAGIC 3,AURA 3,MECHANISM 3,ENERGY 6|vispower,wandped|rod_greatwood|secondary,concealed|0|-|T A:vis_charge_relay
focalmanipulation|-3,-8|2|focal_manipulator|MAGIC 8,TOOL 8,CRAFT 5,CRYSTAL 5,ENERGY 5|vispower|infusion,focusfire|-|0|-|T A:focal_manipulator T
vampbat|4,-8|1|focus_hellbat|HUNGER 5,LIFE 5,MAGIC 5|focushellbat|focalmanipulation|secondary|0|-|T
[alchemy]
phial|0,-2|1|glass_phial|-|-|-|stub,round,auto|0|-|T
crucible|0,0|1|crucible|-|-|-|stub,auto|0|-|T T T T
nitor|2,-1|1|nitor|LIGHT 3,FIRE 1|crucible|-|-|0|-|T X:nitor
alumentum|2,1|1|alumentum|ENERGY 3,FIRE 1|crucible|-|-|0|-|T X:alumentum
alchemicalduplication|-4,0|1|alchemical_furnace|MAGIC 3,GREED 3,CRAFT 3|tallow|-|concealed,secondary|0|-|T X:gunpowder X:slime_ball X:clay_ball X:glowstone_dust X:ink_sac
alchemicalmanufacture|-5,-2|1|arcane_alembic|MAGIC 3,EXCHANGE 3,CRAFT 3|alchemicalduplication|-|concealed,secondary|0|-|T X:cobweb X:mossy_cobblestone X:ice
entropicprocessing|-6,1|1|entropy_crystal_cluster|MAGIC 1,ENTROPY 3,CRAFT 1|alchemicalduplication|-|concealed,secondary|0|-|T X:cracked_stone_bricks X:bone_meal
liquiddeath|-7,3|2|liquid_death_bucket|DEATH 3,POISON 3,ENTROPY 1,WATER 1|entropicprocessing|-|hidden|3|a:DEATH,a:POISON|T X:liquid_death_bucket
bottledtaint|-8,1|2|bottled_taint|TAINT 5,MAGIC 3,ENTROPY 1,WATER 1|entropicprocessing|-|hidden|2|a:TAINT|T X:bottled_taint
thaumium|-1,3|1|thaumium_ingot|METAL 3,MAGIC 3|crucible|-|hidden|0|a:METAL|T X:thaumium_ingot C:thaumium_axe C:thaumium_sword C:thaumium_pickaxe C:thaumium_shovel C:thaumium_hoe C:thaumium_helmet C:thaumium_chestplate C:thaumium_leggings C:thaumium_boots
pureiron|-2,5|1|iron_nugget|METAL 3,ORDER 3|thaumium|-|concealed|0|-|T X:iron_nugget
puregold|-4,3|1|gold_nugget|METAL 3,ORDER 2,GREED 1|pureiron|-|concealed,secondary|0|-|T X:gold_nugget
purecopper|-4,5|1|copper_nugget|METAL 3,ORDER 2,EXCHANGE 1|pureiron|-|concealed,secondary|0|-|T X:copper_nugget
puretin|-4,7|1|tin_nugget|METAL 3,ORDER 2,CRYSTAL 1|pureiron|-|concealed,secondary|0|-|T X:tin_nugget
puresilver|-3,8|1|silver_nugget|METAL 3,ORDER 2,GREED 1|pureiron|-|concealed,secondary|0|-|T X:silver_nugget
purelead|-2,9|1|lead_nugget|METAL 3,ORDER 3|pureiron|-|concealed,secondary|0|-|T X:lead_nugget
transiron|0,5|1|iron_nugget|METAL 3,EXCHANGE 3|thaumium|-|concealed|0|-|T X:iron_nugget
transgold|2,3|1|gold_nugget|METAL 3,EXCHANGE 3|transiron|-|concealed,secondary|0|-|T X:gold_nugget
transcopper|2,5|1|copper_nugget|METAL 3,EXCHANGE 3|transiron|-|concealed,secondary|0|-|T X:copper_nugget
transtin|2,7|1|tin_nugget|METAL 3,EXCHANGE 2,CRYSTAL 1|transiron|-|concealed,secondary|0|-|T X:tin_nugget
transsilver|1,8|1|silver_nugget|METAL 3,EXCHANGE 2,GREED 1|transiron|-|concealed,secondary|0|-|T X:silver_nugget
translead|0,9|1|lead_nugget|METAL 3,EXCHANGE 2,ORDER 1|transiron|-|concealed,secondary|0|-|T X:lead_nugget
tallow|-2,0|1|magic_tallow|FLESH 3,MAGIC 1|crucible|-|-|0|-|T X:magic_tallow C:white_tallow_candle
etherealbloom|-2,-3|2|ethereal_bloom|MAGIC 1,PLANT 6,HEAL 3,TAINT 6|crucible|-|hidden,concealed|0|a:TAINT|T X:ethereal_bloom T
bathsalts|-4,-4|2|purifying_bath_salts|MIND 3,AURA 3,ORDER 3,HEAL 3|-|-|hidden|0|-|T X:purifying_bath_salts
sanesoap|-3,-6|1|sanitizing_soap|MIND 5,ORDER 5,HEAL 5,ELDRITCH 5|bathsalts|-|-|0|-|T X:sanitizing_soap
arcanespa|-6,-5|1|arcane_spa|WATER 3,MECHANISM 3,ORDER 3|bathsalts|-|secondary|0|-|T A:arcane_spa
distilessentia|5,-1|1|alchemical_furnace|MAGIC 3,WATER 3,SLIME 3|nitor,alumentum|-|-|0|-|T A:alchemical_furnace T A:vis_filter A:arcane_alembic A:alchemical_construct
jarlabel|4,-3|1|jar_label|-|distilessentia|-|stub,round|0|-|T A:warded_jar T T
jarvoid|5,-5|1|void_jar|WATER 3,ENTROPY 3,VOID 6|jarlabel|-|secondary,concealed|0|-|T A:void_jar
tubes|7,0|1|essentia_tube|WATER 3,MAGIC 3,EXCHANGE 3|distilessentia|-|secondary,concealed|0|-|T A:essentia_tube T A:essentia_valve A:essentia_resonator T
tubefilter|9,1|2|filtered_essentia_tube|WATER 3,MAGIC 3,EXCHANGE 3,ORDER 3|tubes|-|secondary,concealed|0|-|T A:filtered_essentia_tube T A:restricted_essentia_tube A:directional_essentia_tube
essentiacrystal|8,-2|1|essentia_crystallizer|WATER 5,CRYSTAL 5,EXCHANGE 3,MAGIC 5|tubes|-|concealed|0|-|T A:essentia_crystallizer
centrifuge|10,0|2|alchemical_centrifuge|ENTROPY 3,MAGIC 3,EXCHANGE 3,CRAFT 3|tubefilter|-|concealed|0|-|T A:alchemical_centrifuge T T A:essentia_buffer
thaumatorium|10,-2|3|thaumatorium|WATER 3,MAGIC 6,EXCHANGE 3,CRAFT 3|centrifuge|-|concealed|0|-|T T T A:mnemonic_matrix
[artifice]
basicartiface|0,1|0|primal_charm|-|-|-|stub,round,auto|0|-|T A:primal_charm A:mirrored_glass
arcanestone|5,-2|0|arcane_stone_block|-|-|-|stub,auto,round|0|-|T A:arcane_stone_slab A:arcane_stone_block A:arcane_stone_bricks A:arcane_stone_stairs
grate|2,-1|0|item_grate|-|-|-|stub,auto,round|0|-|T
table|0,-1|0|table|-|-|-|stub,auto,round|0|-|T
arctable|-1,-3|0|arcane_worktable|-|table|-|stub,auto,round|0|-|T
restable|1,-3|0|research_table|-|table|-|stub,auto,round|0|-|T
thaumometer|2,1|0|thaumometer|-|-|-|stub,auto,round|0|-|T
pavetravel|4,-4|1|paving_stone_of_travel|TRAVEL 3,EARTH 3,FLIGHT 3|arcanestone|-|secondary|0|-|T A:paving_stone_of_travel
paveward|6,-4|1|paving_stone_of_warding|MOTION 3,TRAP 3,BEAST 3|arcanestone|-|secondary|0|-|T A:paving_stone_of_warding T
goggles|4,1|1|goggles_of_revealing|SENSES 3,AURA 3,MAGIC 3|thaumometer|-|concealed|0|-|T A:goggles_of_revealing
arcaneear|6,0|1|arcane_ear|SENSES 3,ENERGY 3,AIR 3|goggles|-|concealed|0|-|T
sinstone|6,2|1|sinister_lodestone|SENSES 3,DARKNESS 3,ELDRITCH 3,AURA 3|goggles|-|concealed|2|-|T
levitator|-3,-3|1|arcane_levitator|MOTION 3,FLIGHT 3,AIR 3|nitor|-|concealed|0|-|T A:arcane_levitator
infernalfurnace|-4,-1|2|infernal_furnace|FIRE 6,METAL 3,CRAFT 3,AURA 3|nitor,alumentum|-|concealed|2|-|T T
bellows|-6,-2|1|arcane_bellows|AIR 6,MECHANISM 3,MOTION 3|infernalfurnace|-|secondary,concealed|0|-|T A:arcane_bellows T
enchfabric|0,3|1|enchanted_fabric|CLOTH 3,MAGIC 3|-|-|secondary|0|-|T A:enchanted_fabric T A:robe_chestplate A:robe_leggings A:robe_boots
infusion|-4,5|2|runic_matrix|MAGIC 6,MECHANISM 3,CRAFT 6|distilessentia|-|concealed|0|-|T A:arcane_pedestal T T T T
fluxscrub|-8,-3|1|flux_scrubber|MAGIC 3,TRAP 3,AIR 3,WATER 3|vispower,bellows,tubes|infusion|secondary|0|-|T A:flux_scrubber
runicarmor|3,4|3|runic_matrix|ARMOR 6,AIR 3,MAGIC 3,ENERGY 3,MIND 3|enchfabric|infusion|concealed|0|-|T T
runiccharged|2,3|2|runic_matrix|MAGIC 3,ARMOR 3,ENERGY 6|runicarmor|-|secondary,concealed|0|-|T
runichealing|4,3|2|runic_matrix|MAGIC 3,ARMOR 3,HEAL 4,WATER 4|runicarmor|-|secondary,concealed|0|-|T
runickinetic|2,5|2|runic_matrix|MAGIC 3,ARMOR 3,AIR 6|runicarmor|-|secondary,concealed|0|-|T
runicemergency|4,5|2|runic_matrix|MAGIC 3,ARMOR 3,EARTH 4,VOID 4|runicarmor|-|secondary,concealed|0|-|T
banners|4,8|1|white_thaumic_banner|SENSES 3,CLOTH 3,MAGIC 1|-|-|hidden,secondary|0|i:white_thaumic_banner|T
runicaugmentation|6,4|1|runic_matrix|MAGIC 3,ARMOR 3,EXCHANGE 4,GREED 4|runicarmor|-|concealed|0|-|T T
bootstraveller|-1,5|2|boots_of_the_traveler|TRAVEL 3,EARTH 3,FLIGHT 3,WATER 3|enchfabric,infusion|-|concealed|0|-|T I:boots_of_the_traveler
hoverharness|1,7|3|boots_of_the_traveler|FLIGHT 6,TRAVEL 6,AIR 6,MECHANISM 3|bootstraveller|-|concealed|0|-|T T
hovergirdle|2,7|3|boots_of_the_traveler|FLIGHT 6,TRAVEL 3,AIR 3,MOTION 6|hoverharness|-|hidden,secondary|0|a:FLIGHT|T
mirror|-1,8|2|magic_mirror|TRAVEL 6,ELDRITCH 3,DARKNESS 3,CRYSTAL 3|infusion|-|hidden|2|e:Enderman|T I:magic_mirror T
mirrorhand|1,9|2|magic_hand_mirror|TOOL 6,ELDRITCH 3,CRYSTAL 3,TRAVEL 3|mirror|-|concealed,secondary|0|-|T I:magic_hand_mirror
mirroressentia|-1,10|2|essentia_mirror|TRAVEL 6,ELDRITCH 3,WATER 3,MAGIC 3|mirror|-|secondary,concealed|0|-|T I:essentia_mirror T
arcanebore|-3,8|2|arcane_bore|MINE 6,MOTION 3,MECHANISM 3,TOOL 3|focusexcavation,infusion|-|concealed|0|-|T I:arcane_bore T A:arcane_bore_base T
arcanelamp|-3,1|1|arcane_lamp|LIGHT 3,SENSES 3,DARKNESS 3|nitor|-|secondary|0|-|T A:arcane_lamp T
lampgrowth|-4,3|2|lamp_of_growth|LIGHT 3,PLANT 6,LIFE 3,CROP 3|arcanelamp,infusion|-|hidden|0|a:LIGHT,a:CROP|T I:lamp_of_growth
lampfertility|-2,3|2|lamp_of_fertility|BEAST 6,LIFE 6,LIGHT 3|arcanelamp,infusion|-|hidden|0|a:LIGHT,a:LIFE|T I:lamp_of_fertility
bonebow|-7,1|1|bone_bow|WEAPON 3,AIR 3,MOTION 3|-|-|hidden|0|i:air_arrow,i:fire_arrow,i:earth_arrow,i:water_arrow,i:entropy_arrow,i:order_arrow|T A:bone_bow
primalarrow|-9,0|2|air_arrow|WEAPON 3,AIR 3,FIRE 3,WATER 3,EARTH 3,ORDER 3,ENTROPY 3|bonebow|-|concealed|0|-|T T T
elementalaxe|-7,4|2|axe_of_the_stream|TOOL 3,WATER 3,MOTION 3|thaumium,infusion|-|concealed|0|-|T T
elementalpick|-7,3|2|pickaxe_of_the_core|TOOL 3,FIRE 3,SENSES 3|thaumium,infusion|-|concealed|0|-|T T
elementalsword|-7,5|2|sword_of_the_zephyr|WEAPON 3,AIR 3,ENERGY 3|thaumium,infusion|-|concealed|0|-|T
elementalshovel|-7,6|2|shovel_of_the_earthmover|TOOL 3,EARTH 3,CRAFT 3|thaumium,infusion|-|concealed|0|-|T T
elementalhoe|-7,7|2|hoe_of_growth|TOOL 3,LIFE 3,CROP 3|thaumium,infusion|-|concealed|0|-|T
wardedarcana|-5,-4|2|arcane_door|TOOL 6,MIND 3,MECHANISM 3,ARMOR 3|thaumium|-|-|0|-|T A:arcane_door T A:iron_arcane_key A:gold_arcane_key T A:arcane_pressure_plate T A:warded_glass
jarbrain|-5,9|2|brain_in_a_jar|HUNGER 3,MIND 3,UNDEAD 3,GREED 3|infusion|-|hidden|3|e:Thaumcraft.BrainyZombie,e:Thaumcraft.GiantBrainyZombie,i:zombie_brain|T I:brain_in_a_jar
infusionenchantment|-6,11|3|haste|MAGIC 6,MIND 3,WEAPON 3,ARMOR 3,TOOL 3|jarbrain|-|concealed|0|-|T T T
armorfortress|-8,9|2|fortress_helmet|METAL 3,ARMOR 5,CRAFT 5|thaumium,infusionenchantment|-|hidden|0|a:ARMOR|T T
helmgoggles|-9,7|2|fortress_helmet|SENSES 5,AURA 3,ARMOR 3|armorfortress|goggles|concealed,secondary|0|-|T I:fortress_helmet_goggles
maskgrinningdevil|-10,8|2|fortress_helmet|HEAL 5,MIND 5,ARMOR 3|armorfortress|-|concealed,secondary|0|-|T I:fortress_helmet_grinning_devil
maskangryghost|-10,9|2|fortress_helmet|ENTROPY 5,DEATH 5,ARMOR 3|armorfortress|-|concealed,secondary|1|-|T I:fortress_helmet_angry_ghost
masksippingfiend|-10,10|2|fortress_helmet|UNDEAD 5,LIFE 5,ARMOR 3|armorfortress|-|concealed,secondary|1|-|T I:fortress_helmet_sipping_fiend
[golemancy]
hungrychest|-1,0|1|hungry_chest|HUNGER 3,VOID 3|-|-|secondary|0|-|T A:hungry_chest
golemfetter|4,8|1|golem_fetter|TRAP 3,MECHANISM 3|golemstone|-|secondary|0|-|T A:golem_fetter
traveltrunk|0,4|2|traveling_trunk|SOUL 3,TRAVEL 3,TREE 3,VOID 3|infusion,golemwood|-|concealed|0|-|T I:traveling_trunk T
golemstraw|0,2|2|straw_golem|SOUL 3,MOTION 3,CROP 3,EXCHANGE 3|hungrychest|-|-|0|-|T T X:straw_golem T
golemwood|2,4|2|wood_golem|SOUL 4,MOTION 4,TREE 3,EXCHANGE 3|golemstraw|-|secondary|0|-|T X:wood_golem
golemtallow|4,6|2|tallow_golem|SOUL 3,MOTION 3,FLESH 3,MAGIC 3,EXCHANGE 3|golemclay,tallow|-|concealed|0|-|T C:tallow_block X:tallow_golem
golemclay|2,6|2|clay_golem|SOUL 6,MOTION 6,EARTH 3,EXCHANGE 3|golemwood|-|secondary,concealed|0|-|T X:clay_golem
golemflesh|4,4|2|flesh_golem|SOUL 7,MOTION 7,FLESH 6,EXCHANGE 3|golemwood|-|concealed|3|-|T C:block_of_flesh X:flesh_golem
golemstone|2,8|2|stone_golem|SOUL 6,MOTION 6,EARTH 3,EXCHANGE 3|golemclay|-|secondary,concealed|0|-|T X:stone_golem
golemiron|0,10|2|iron_golem|SOUL 9,MOTION 9,METAL 3,EXCHANGE 3|golemstone|-|secondary,concealed|0|-|T X:iron_golem
golemthaumium|2,10|2|thaumium_golem|SOUL 10,MOTION 10,METAL 3,MAGIC 3,EXCHANGE 3|golemiron,thaumium|-|concealed|0|-|T C:thaumium_block X:thaumium_golem
golembell|3,0|1|golemancers_bell|-|golemstraw|-|stub|0|-|T T A:golemancers_bell
coregather|-3,3|1|golem_core_gather|-|golemstraw|-|concealed,stub|0|-|T A:golem_core_blank T X:golem_core_gather
corefill|-5,3|2|golem_core_fill|HUNGER 3,EXCHANGE 3,VOID 3|coregather|-|concealed,secondary|0|-|T X:golem_core_fill
coreempty|-5,1|2|golem_core_empty|VOID 3,EXCHANGE 3,GREED 3|coregather|-|concealed,secondary|0|-|T X:golem_core_empty
coresorting|-7,2|2|golem_core_sorting|VOID 3,EXCHANGE 3,GREED 3,HUNGER 3|coreempty,corefill,infusion|-|concealed,secondary|0|-|T I:golem_core_sorting
coreuse|-7,0|3|golem_core_use|TOOL 3,EXCHANGE 3,MECHANISM 3,MAN 3|coreempty,infusion|-|concealed|0|-|T T I:golem_core_use
coreharvest|-2,5|2|golem_core_harvest|HARVEST 6,CROP 3,TRAVEL 3|coregather|-|concealed|0|-|T X:golem_core_harvest
corefishing|-2,7|2|golem_core_fishing|WATER 3,HARVEST 3,BEAST 3,HUNGER 3|coreharvest,infusion|-|concealed,secondary|0|-|T I:golem_core_fishing
corelumber|-1,7|2|golem_core_chop|TREE 6,HARVEST 3,TOOL 3,ENERGY 3|coreharvest,elementalaxe|-|concealed,secondary|0|-|T I:golem_core_chop
coreguard|-4,5|2|golem_core_guard|WEAPON 3,TRAP 3,SENSES 3|coregather|-|concealed|0|-|T X:golem_core_guard
corebutcher|-3,7|2|golem_core_butcher|WEAPON 3,BEAST 3,SENSES 3,HARVEST 3|coreguard,coreharvest|-|concealed,secondary|1|-|T X:golem_core_butcher
coreliquid|-7,4|2|golem_core_decanting|WATER 3,EXCHANGE 3,TRAVEL 3|corefill|-|concealed|0|-|T X:golem_core_decanting
corealchemy|-9,3|2|golem_core_alchemy|WATER 3,TRAVEL 3,MAGIC 3,ENERGY 3|coreliquid,infusion|-|concealed,secondary|0|-|T I:golem_core_alchemy T
upgradeair|7,-3|1|golem_upgrade_air|AIR 6,MOTION 3|golembell|-|concealed,secondary|0|-|T A:golem_upgrade_air
upgradeearth|6,-2|1|golem_upgrade_earth|EARTH 6,LIFE 3|golembell|-|concealed,secondary|0|-|T A:golem_upgrade_earth
upgradefire|5,-1|1|golem_upgrade_fire|FIRE 6,ENERGY 3|golembell|-|concealed,secondary|0|-|T A:golem_upgrade_fire
upgradewater|5,1|1|golem_upgrade_water|WATER 6,SENSES 3|golembell|-|concealed,secondary|0|-|T A:golem_upgrade_water
upgradeorder|6,2|1|golem_upgrade_order|ORDER 6,MIND 3|golembell|-|concealed,secondary|0|-|T A:golem_upgrade_order
upgradeentropy|7,3|1|golem_upgrade_entropy|ENTROPY 6,MIND 3|golembell|-|concealed,secondary|0|-|T A:golem_upgrade_entropy
advancedgolem|8,0|2|thaumium_golem|LIFE 3,ENERGY 3,MIND 6,SENSES 3|infusion,upgradeair,upgradeearth,upgradefire,upgradewater,upgradeorder,upgradeentropy|-|concealed|5|-|T
tinyhat|5,10|1|golem_top_hat|CLOTH 2,LIFE 1,GREED 1|-|-|hidden,secondary|0|a:CLOTH,i:wool|T A:golem_top_hat
tinyglasses|6,10|1|golem_spectacles|CLOTH 2,SENSES 1,GREED 1|-|-|hidden,secondary|0|a:CLOTH,i:wool|T A:golem_spectacles
tinybowtie|7,10|1|golem_bowtie|CLOTH 2,TRAVEL 1,GREED 1|-|-|hidden,secondary|0|a:CLOTH,i:wool|T A:golem_bowtie
tinyfez|8,10|1|golem_fez|CLOTH 2,ENERGY 1,GREED 1|-|-|hidden,secondary|0|a:CLOTH,i:wool|T A:golem_fez
tinydart|5,11|1|golem_dart_launcher|FLIGHT 1,WEAPON 2,GREED 1|-|-|hidden,secondary|0|a:WEAPON|T A:golem_dart_launcher
tinyvisor|6,11|1|golem_visor|SENSES 1,ARMOR 2,GREED 1|-|-|hidden,secondary|0|a:ARMOR|T A:golem_visor
tinyarmor|7,11|1|golem_iron_plating|METAL 1,ARMOR 2,GREED 1|-|-|hidden,secondary|0|a:ARMOR|T A:golem_iron_plating
tinyhammer|8,11|1|golem_mace_arm|METAL 1,WEAPON 2,GREED 1|-|-|hidden,secondary|0|a:WEAPON|T A:golem_mace_arm
[eldritch]
eldritchminor|1,0|0|eldritch_altar|-|-|-|hidden,round,special|0|-|T X:void_seed
eldritchmajor|-1,0|0|eldritch_obelisk|-|-|-|stub,hidden,round,special|0|-|T T
oculus|-2,2|1|eldritch_eye|MIND 3,DARKNESS 3,EXCHANGE 3,TRAVEL 6,ELDRITCH 6|crimson,eldritchmajor|-|round,concealed,special|6|-|T I:eldritch_eye T
enterouter|-3,4|1|eldritch_portal|-|oculus|-|stub,hidden,round|0|-|T
outerrev|-5,3|1|eldritch_portal|ELDRITCH 4,MIND 4|enterouter|-|lost,secondary,special|0|i:runed_stone,i:glowing_crusted_stone|T
primpearl|0,4|1|primordial_pearl|AIR 8,EARTH 8,FIRE 8,WATER 8,ORDER 8,ENTROPY 8|eldritchminor|-|lost,secondary,special|0|i:primordial_pearl|T T
primnode|0,6|1|energized_aura_node|AURA 1,MAGIC 1,ORDER 1,ENTROPY 1|primpearl|-|secondary|1|-|T
advalchemyfurnace|-2,6|1|advanced_alchemical_furnace|AURA 1,MAGIC 1,ORDER 1,ENTROPY 1|primpearl,distilessentia,vispower|-|secondary|0|-|T A:advanced_alchemical_construct T
primalcrusher|2,5|2|primal_crusher|MINE 6,TOOL 6,ENTROPY 6,VOID 6,WEAPON 6,ELDRITCH 6,GREED 6|primpearl|voidmetal,elementalpick,elementalshovel|concealed|0|-|T I:primal_crusher T
sanitycheck|2,2|1|sanity_checker|MIND 5,ELDRITCH 3,SENSES 5|eldritchminor|-|-|0|-|T I:sanity_checker
voidmetal|2,-2|2|void_metal_ingot|METAL 3,ELDRITCH 3,DARKNESS 3,VOID 5|thaumium,eldritchminor|-|-|0|-|T X:void_metal_ingot T C:void_metal_axe C:void_metal_sword C:void_metal_pickaxe C:void_metal_shovel C:void_metal_hoe C:void_metal_helmet C:void_metal_chestplate C:void_metal_leggings C:void_metal_boots
essentiareservoir|4,-3|2|essentia_reservoir|WATER 5,VOID 3,EXCHANGE 3,MAGIC 5,VOID 5|voidmetal,centrifuge,infusion|-|-|0|-|T I:essentia_reservoir T
capvoid|5,-1|3|void_wand_cap|VOID 5,ELDRITCH 5,TOOL 3,MAGIC 3,AURA 3|cap_thaumium,voidmetal|-|concealed|1|-|T A:inert_void_wand_cap I:void_wand_cap
armorvoidfortress|0,-3|3|void_robe_hood|ARMOR 5,ELDRITCH 3,CLOTH 3,DARKNESS 3,VOID 5|voidmetal,enchfabric,eldritchmajor|-|concealed,secondary|0|-|T I:void_robe_hood I:void_robe_robe I:void_robe_leggings
focusprimal|4,1|2|focus_primal|AIR 6,WATER 6,FIRE 6,EARTH 6,ORDER 6,ENTROPY 6,MAGIC 6|eldritchminor|-|concealed|2|-|T A:focus_primal
rodprimalstaff|6,2|3|primal_staff_core|AIR 9,EARTH 9,FIRE 9,WATER 9,ORDER 9,ENTROPY 9,TOOL 9,MAGIC 12|focusprimal|rod_silverwood_staff,rod_bone_staff,rod_greatwood_staff,rod_blaze_staff,rod_reed_staff,rod_obsidian_staff,rod_quartz_staff,rod_ice_staff|hidden|3|e:Thaumcraft.PrimalOrb|T I:primal_staff_core
"""


def split(cell):
    return [] if cell.strip() in ("", "-") else [x.strip() for x in cell.split(",")]


def aspects(cell):
    out = {}
    for item in split(cell):
        name, amount = item.rsplit(" ", 1)
        tag = ASP[name]
        out[tag] = out.get(tag, 0) + int(amount)
    return out


def triggers(cell):
    out = {"items": [], "entities": [], "aspects": []}
    for item in split(cell):
        kind, value = item.split(":", 1)
        if kind == "e":
            out["entities"].append(value)
        elif kind == "i":
            out["items"].append(value)
        elif kind == "a":
            out["aspects"].extend(ASP[v] for v in value.split(","))
    return out


def rows():
    cat = None
    for line in TABLE.strip().splitlines():
        if line.startswith("["):
            cat = line.strip("[]")
            continue
        yield cat, line.split("|")


def page_tokens(cell, keep_text):
    tokens = [] if cell.strip() == "-" else cell.split()
    out, texts = [], 0
    for tok in tokens:
        if tok == "T":
            texts += 1
            if texts > keep_text:
                continue
            out.append(("T", None))
        else:
            kind, name = tok.split(":", 1)
            out.append((kind, name.lower()))
    return out, texts


def entry(cat, cells):
    key, col_row, cplx, icon, asp, parents, hidden, flags, warp, trig, pages = cells
    key = key.lower()
    col, row = (int(x) for x in col_row.split(","))
    prose = PROSE.get(cat, {}).get(key)
    keep = len(prose["pages"]) if prose else min(3, pages.split().count("T"))
    tokens, texts = page_tokens(pages, keep)
    flag_set = set(split(flags))
    flag_out = {f: False for f in FLAGS}
    for f in flag_set:
        flag_out[FLAG_NAME.get(f, f)] = True
    page_list = []
    n = 0
    for kind, name in tokens:
        if kind == "T":
            n += 1
            page_list.append({"text": f"research.{MOD}.{key}.p{n}"})
        else:
            page_list.append({"recipe": f"{KIND[kind]}:{name}"})
    return {
        "key": key,
        "category": cat,
        "column": col,
        "row": row,
        "complexity": max(1, int(cplx)),
        "icon": icon,
        "tags": aspects(asp),
        "parents": [p.lower() for p in split(parents)],
        "hidden_parents": [p.lower() for p in split(hidden)],
        "siblings": [],
        "flags": flag_out,
        "warp": int(warp),
        "triggers": triggers(trig),
        "pages": page_list,
    }, prose, keep, texts


def main():
    RESEARCH.mkdir(parents=True, exist_ok=True)
    LANG.mkdir(parents=True, exist_ok=True)
    per_cat, lang, keys = {}, {}, set()
    for cat, cells in rows():
        data, prose, keep, texts = entry(cat, cells)
        if prose:
            assert len(prose["pages"]) == keep and keep <= 3
            for i, text in enumerate(prose["pages"], 1):
                words = len(text.split())
                assert 40 <= words <= 90, (data["key"], i, words)
                lang[f"research.{MOD}.{data['key']}.p{i}"] = text
            lang[f"research.{MOD}.{data['key']}.title"] = prose["title"]
            lang[f"research.{MOD}.{data['key']}.subtitle"] = prose["subtitle"]
        assert data["key"] not in keys, data["key"]
        keys.add(data["key"])
        per_cat.setdefault(cat, []).append(data)
    for cat, entries in per_cat.items():
        for e in entries:
            for ref in e["parents"] + e["hidden_parents"] + e["siblings"]:
                assert ref in keys, (e["key"], ref)
    names = {
        "basics": "Basic Information", "thaumaturgy": "Thaumaturgy", "alchemy": "Alchemy",
        "artifice": "Artifice", "golemancy": "Golemancy", "eldritch": "Eldritch",
    }
    for cat, name in names.items():
        lang[f"research.{MOD}.category.{cat}"] = name
    for cat, entries in per_cat.items():
        (RESEARCH / f"{cat}.json").write_text(json.dumps(entries, indent=2) + "\n", encoding="utf-8")
    (LANG / "research.part.json").write_text(json.dumps(dict(sorted(lang.items())), indent=2) + "\n", encoding="utf-8")
    for cat, entries in per_cat.items():
        print(cat, len(entries))


if __name__ == "__main__":
    main()
