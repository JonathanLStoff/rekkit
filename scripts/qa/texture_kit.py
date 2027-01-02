"""Asset version 3: draws 16x16 item icons and Nether ore blocks from names alone. CPU only; no AI model and no original picture is read."""
import re
import zlib

import numpy as np
from PIL import Image, ImageDraw

TO_LMS = np.array([[.4122214708, .2119034982, .0883024619], [.5363325363, .6806995451, .2817188376], [.0514459929, .1073969566, .6299787005]])
TO_LAB = np.array([[.2104542553, 1.9779984951, .0259040371], [.7936177850, -2.4285922050, .7827717662], [-.0040720468, .4505937099, -.8086757660]])


def lab(rgb):
    c = np.asarray(rgb, float) / 255
    return np.cbrt(np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4) @ TO_LMS) @ TO_LAB


def unlab(x):
    c = np.clip((np.asarray(x, float) @ np.linalg.inv(TO_LAB)) ** 3 @ np.linalg.inv(TO_LMS), 0, 1)
    return (np.where(c <= .0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - .055) * 255).round().astype(np.uint8)


def ramp(colour, low=.55, high=1.25):
    c = lab([int(colour[i:i + 2], 16) for i in (0, 2, 4)])
    if c[0] < .4:
        high = max(high, 1.9)
    k = np.linspace(low, high, 5)[:, None]
    return unlab(np.hstack([(c[0] * k).clip(0, .98), c[1:] * (1.1 - .35 * abs(k - .95))]))


def rng(*key):
    return np.random.default_rng(zlib.crc32(repr(key).encode()))


COLOURS = dict(
    wooden="9a6a3a", wood="9a6a3a", stone="8a8a8e", flint="4c4c54", iron="d4d4d8", gold="f2c63c", golden="f2c63c", diamond="4cdcd8", copper="d8743c", tin="c8d4dc", silver="dce6f0",
    lead="5c6490", nickel="d0c890", platinum="98d4f0", mithril="6cb0e4", bronze="c88a3c", brass="d8b04c", steel="7c828c", electrum="f0dc78", invar="a8b4b0", signalum="e8602c", lumium="f4ec9c", enderium="1c7c7c",
    uranium="6cc83c", iridium="e4ecf0", obsidian="3a2c54", thaumium="6a4ca0", void="3c2050", manasteel="4c8ce0", ruby="e02850", sapphire="3858e0", emerald="2cc458", peridot="8ccc3c", amber="e89a24", quartz="ece4dc",
    nikolite="1cb4c8", redstone="e02418", glowstone="f4c850", coal="2c2c32", charcoal="3a342e", lapis="2c50c8", sulfur="f0e43c", saltpeter="ece4c8", cinnabar="c83430", flour="f0e8d4", sawdust="d8b47c", pyrotheum="f08020",
    cryotheum="74d4f0", aerotheum="e8ecc0", petrotheum="8c6c4c", blaze="f0a020", basalz="7c6058", blitz="d8dcf4", blizz="8cd8f4", ender="1c8c78", clay="a4a8b8", hardened="a8b4b0", reinforced="e8d880", resonant="1c7c7c",
    creative="c850c0", basic="a0a4ac", potato="c89c58", leather="a0623a", bone="ece8d4", ice="a8dcf4", icy="a8dcf4", frost="8cd4f8", fire="f05c1c", water="3c88e8", earth="58a83c", air="f4ec80", order="e8e8f8",
    entropy="5c5468", vis="a040d8", dull="84848c", balanced="c8a0e8", primal="d868c0", taint="7c2c94", tainted="7c2c94", crimson="a81c2c", eldritch="58206c", flesh="c0604c", straw="dcc05c", tallow="e8cc80",
    greatwood="6c4828", silverwood="dcd8c8", reed="90bc54", ironwood="8c8460", fiery="e8701c", steeleaf="5c9c48", knightmetal="8c9c84", naga="6c8c3c", nagastone="6c7c64", yeti="dce8f0", arctic="bcdcec", phantom="9ca4b4",
    glass_fibre="a8ecf4", hv="a4acb8", treetap="9a6a3a", nanosuit_x="38404c",
    hydra="b05c44", meef="b84838", venison="a04430", carminite="b81c34", dark="2e2840", red="d03030", aeternalis="f4e8b0", mobius="a84cc8", alchemical="d0503c", klein="f0c040", infernal="e05020", gravity="5868c8",
    nano="38404c", nanosuit="38404c", quantum="5c7cc8", quantumsuit="5c7cc8", hazmat="f09020", composite="788090", rubber="4a4a4e", resin="e0a030", bio="6cb03c", coalfuel="3a3a40", lava="f06418", coolant="40b8d8",
    carbon="34383e", forcicium="5cc8dc", power="e84848", security="e8c040", industrial="d8b83c", lapotron="3858e0", energy="f04838", isotope="7c8c5c", glass="bce0ec", mirrored="c0d8e8", paper="ece4cc", enchanted="8c50c8",
    knowledge="e0cc94", zombie="7ca458", wisp="e8ecf8", creosote="6c5418", terra="74542c", coffee="5c3820", hops="88b040", booze="e0a838", fertilizer="c8b890", rich="8c6c3c", slag="6c6460", silicon="5c6474",
    white="eceef0", orange="f08c28", magenta="cc4cc4", light_blue="68b4ec", yellow="f0d03c", lime="80cc28", pink="f098b4", gray="585c60", light_gray="a4a8a8", cyan="20a0a8", purple="8834c0", blue="3c4cc0", brown="80502c", green="5c8820", black="26262c",
    magic="8050d0", forestry="5ca03c", buildcraft="d8a830", industrialcraft="c8cccc", thaumcraft="8848b8", redpower="d82020", equivalent="d8483c", inventory="b88040", proximity="48b0e0", world="4cb058", aps="4060c0",
    mushroom="c84038", cultivation="5cb03c", irrigation="3c78d8", chilling="a0dcf4", desertification="e0c878", flatification="a08058", excavation="48a040", shock="d8e4f8", trade="88a0c8", warding="e0e0a0", hellbat="a83820", pech="509048",
    health="e03c48", graphite="44484e", soul="8c50c8", corrupted="503070", indigo="4838a8", flax="9cac54", canvas="e4d8b8", wool="eceef0", twilight="6c58c8", torchberries="f0c030", peacock="208c98", ravens="2c2c40", moonworm="a0d048", lumar="d8d8d8", ardite="c8501c", arcane="c0902c", taenite="a09c8c", hafnium="788c88")
COLOURS.update({"cactus": "58a040", "scarecrow": "d8a840", "log": "9a6a3a", "wrench": "b87c44", "drill": "a8b0b8", "multitool": "8c98a4", "alloy": "b0a078", "stroganoff": "b88454", "steak": "8a4c2c", "chop": "9c5034", "venison_raw": "d86870", "meef_raw": "e08080", "philosophers_stone": "c82838", "body_stone": "40a8d8", "life_stone": "48c068", "mind_stone": "e0c040", "milk": "dcc4a8", "sticky": "d8a040", "electrolyzed": "a0dcf4", "near": "587c38", "re_enriched": "a8e050", "flux_filter": "c080e0", "vis_filter": "70c0e0", "refined": "c0c8d0", "depleted": "647050", "sonic": "b08c50", "tinplate": "c8d4dc", "certus": "b8d8f0", "fluix": "7c50c0", "conductive": "c87840", "ferrous": "d4d4d8", "shiny": "98d4f0", "mana": "6cb0e4", "primordial": "c868d8", "ethereal": "c8a0ec", "crystallized": "70d0c8", "mercurial": "b8c8d8", "blank": "c8ccd0"})
SKIP = {"raw", "item"}
HAND = "7c5230"


def words(name):
    parts = name.split("_")
    return ["_".join(parts[i:i + 2]) for i in range(len(parts) - 1)] + parts


def main_colour(name, default=None):
    for w in words(name):
        if w in COLOURS and w not in SKIP:
            return COLOURS[w]
    if default:
        return default
    h = rng("hue", name).random() * 2 * np.pi
    return "".join(f"{v:02x}" for v in unlab([.68, .12 * np.cos(h), .12 * np.sin(h)]))


def L(*p, w=1): return "line", p, w
def E(*p): return "ellipse", p, 0
def R(*p): return "rectangle", p, 0
def P(*p): return "polygon", p, 0
def A(a, b, *p, w=2): return "arc", p, (a, b, w)
def D(*p): return "point", p, 0


TOOL = L(2, 13, 10, 5, w=2)
ARMOUR = {
    "helmet": [(P(2, 7, 4, 4, 6, 2, 9, 2, 11, 4, 13, 7, 13, 12, 10, 12, 10, 10, 5, 10, 5, 12, 2, 12), "m"), (R(3, 8, 12, 8), "s")],
    "chest": [(P(1, 4, 5, 2, 10, 2, 14, 4, 14, 8, 11, 7, 11, 13, 4, 13, 4, 7, 1, 8), "m"), (P(6, 2, 9, 2, 8, 4, 7, 4), "k"), (R(7, 6, 8, 10), "s")],
    "legs": [(P(4, 2, 11, 2, 12, 13, 9, 13, 8, 6, 7, 6, 6, 13, 3, 13), "m"), (R(4, 2, 11, 3), "s")],
    "boots": [(P(2, 4, 5, 4, 6, 11, 6, 13, 1, 13, 1, 11, 2, 10), "m"), (P(10, 4, 13, 4, 13, 10, 14, 11, 14, 13, 9, 13, 9, 11), "m"), (R(2, 5, 5, 5), "s"), (R(10, 5, 13, 5), "s")]}
SHAPES = {
    "sword": [(P(5, 9, 12, 2, 14, 1, 13, 3, 6, 10), "m"), (L(3, 8, 7, 12, w=1), "s"), (L(2, 13, 5, 10, w=2), "h")],
    "axe": [(TOOL, "h"), (P(7, 3, 11, 1, 14, 4, 13, 8, 10, 7), "m")], "pickaxe": [(TOOL, "h"), (L(4, 3, 9, 2, w=2), "m"), (L(9, 2, 13, 6, w=2), "m"), (L(13, 6, 12, 11, w=2), "m")],
    "shovel": [(L(2, 13, 9, 6, w=2), "h"), (E(8, 1, 14, 7), "m")], "hoe": [(L(3, 13, 11, 4, w=2), "h"), (L(5, 3, 12, 3, w=2), "m")],
    "sickle": [(L(2, 14, 5, 11, w=2), "h"), (A(170, 400, 4, 1, 14, 12), "m")], "shears": [(L(4, 11, 12, 2, w=2), "m"), (L(5, 4, 12, 11, w=2), "m"), (E(1, 9, 5, 13), "s"), (E(10, 10, 14, 14), "s")],
    "bow": [(A(210, 420, 1, 1, 13, 13), "m"), (L(3, 3, 12, 12), "w")], "arrow": [(L(3, 12, 11, 4), "h"), (P(10, 2, 14, 1, 13, 5), "m"), (P(1, 12, 4, 10, 5, 11, 3, 14), "s")], "handsaw": [(P(5, 8, 12, 1, 14, 3, 8, 11), "m"), (L(7, 11, 14, 4), "d"), (E(1, 9, 6, 14), "h")],
    "battleaxe": [(L(2, 13, 11, 4, w=2), "h"), (P(5, 2, 9, 3, 12, 6, 13, 10, 9, 8, 7, 6), "m"), (P(9, 1, 14, 1, 14, 6, 11, 4), "m")], "flail": [(L(2, 13, 7, 8, w=2), "h"), (L(8, 7, 9, 4), "d"), (E(8, 1, 14, 7), "m"), (D(11, 0, 15, 4, 11, 8), "m")],
    "halberd": [(L(1, 14, 12, 3), "h"), (P(8, 2, 12, 4, 13, 9, 9, 7), "m"), (P(11, 3, 15, 0, 13, 5), "s")], "spear": [(L(1, 14, 11, 4), "h"), (P(9, 4, 14, 1, 11, 6), "m")], "warhammer": [(L(2, 13, 10, 5, w=2), "h"), (P(6, 4, 10, 0, 15, 5, 11, 9), "m"), (L(8, 2, 13, 7), "s")],
    "knife": [(P(6, 8, 11, 2, 13, 3, 8, 10), "m"), (L(3, 12, 6, 9, w=2), "h")], "scythe": [(TOOL, "h"), (A(180, 330, 4, 1, 15, 10), "m")], "rod": [(L(4, 12, 11, 4, w=2), "m")],
    "dust": [(P(1, 12, 5, 7, 8, 5, 11, 8, 14, 12, 12, 13, 3, 13), "m"), (D(6, 9, 9, 7, 11, 11, 4, 11, 8, 12), "l"), (D(3, 6, 12, 5), "m")], "nugget": [(P(5, 7, 8, 5, 11, 7, 10, 11, 6, 11), "m"), (D(7, 7), "l")],
    "ingot": [(P(1, 9, 10, 4, 14, 6, 14, 9, 5, 13, 1, 12), "m"), (P(2, 9, 10, 5, 13, 6, 5, 10), "l")], "gear": [(E(3, 3, 12, 12), "m"), (R(7, 1, 8, 3), "m"), (R(7, 12, 8, 14), "m"), (R(1, 7, 3, 8), "m"), (R(12, 7, 14, 8), "m"), (D(3, 3, 12, 3, 3, 12, 12, 12), "m"), (E(6, 6, 9, 9), "d")],
    "plate": [(P(2, 4, 11, 2, 13, 11, 4, 13), "m"), (D(4, 5, 10, 4, 11, 10, 5, 11), "d")], "gem": [(P(4, 3, 11, 3, 14, 7, 8, 14, 7, 14, 1, 7), "m"), (P(5, 4, 10, 4, 8, 8, 7, 8), "l")], "shard": [(P(6, 12, 4, 7, 8, 1, 11, 5, 10, 14), "m"), (L(7, 4, 7, 11), "l"), (P(2, 13, 2, 10, 4, 9, 5, 13), "m")],
    "cluster": [(E(1, 7, 6, 12), "m"), (E(6, 2, 12, 8), "m"), (E(8, 8, 14, 13), "m"), (D(3, 5, 7, 11, 13, 6), "k")], "chunk": [(P(3, 6, 7, 3, 12, 4, 14, 9, 10, 13, 4, 12, 1, 9), "m"), (D(6, 6, 10, 7, 7, 10), "l")],
    "bucket": [(P(2, 5, 13, 5, 11, 14, 4, 14), "b"), (E(2, 3, 13, 7), "m"), (A(180, 360, 3, 0, 12, 8, w=1), "b")], "can": [(R(4, 3, 11, 13), "b"), (R(4, 6, 11, 11), "m"), (R(5, 2, 10, 2), "b")], "cell": [(R(5, 2, 10, 13), "b"), (R(6, 4, 9, 11), "m"), (R(6, 1, 9, 1), "b")],
    "battery": [(R(4, 4, 11, 14), "m"), (R(6, 2, 9, 3), "b"), (R(4, 7, 11, 8), "s"), (L(7, 10, 8, 12), "y")], "crystal": [(P(7, 0, 12, 5, 12, 10, 8, 15, 3, 10, 3, 5), "m"), (P(7, 3, 9, 6, 8, 11, 6, 8), "l")], "star": [(P(7, 0, 9, 5, 15, 6, 10, 9, 12, 15, 7, 11, 3, 15, 5, 9, 0, 6, 6, 5), "m"), (E(6, 6, 9, 9), "l")],
    "orb": [(E(2, 2, 13, 13), "m"), (E(5, 4, 8, 7), "l")], "ball": [(E(4, 4, 11, 11), "m"), (D(6, 6, 7, 6), "l")], "chip": [(R(3, 4, 12, 11), "m"), (R(6, 6, 9, 9), "s"), (D(4, 2, 7, 2, 10, 2, 4, 13, 7, 13, 10, 13), "y"), (D(4, 3, 7, 3, 10, 3, 4, 12, 7, 12, 10, 12), "y")],
    "circuit": [(R(1, 3, 14, 12), "g"), (R(3, 5, 7, 8), "m"), (L(8, 6, 13, 6), "y"), (L(5, 10, 12, 10), "y"), (D(11, 8, 13, 8), "s")], "card": [(P(2, 1, 11, 1, 13, 3, 13, 14, 2, 14), "b"), (R(4, 4, 11, 10), "m"), (R(4, 12, 9, 13), "y"), "rune"], "upgrade": [(R(2, 2, 13, 13), "b"), (R(4, 4, 11, 11), "m"), (D(1, 4, 1, 8, 1, 11, 14, 4, 14, 8, 14, 11), "y"), "rune"],
    "disk": [(R(2, 2, 13, 13), "m"), (R(5, 2, 10, 5), "b"), (R(4, 8, 11, 12), "w")], "coreplate": [(E(1, 1, 14, 14), "s"), (E(3, 3, 12, 12), "m"), "rune"], "focus": [(P(7, 0, 15, 7, 8, 15, 0, 8), "y"), (P(7, 3, 12, 7, 8, 12, 3, 8), "m"), "rune"],
    "staffcore": [(L(3, 13, 12, 2, w=3), "m"), (D(5, 9, 8, 7, 10, 4), "d")], "cap": [(R(4, 5, 11, 11), "m"), (R(4, 4, 11, 4), "l"), (E(6, 7, 9, 10), "s")], "wand": [(L(3, 12, 10, 5, w=2), "h"), (E(9, 1, 14, 6), "m"), (L(2, 13, 3, 12, w=2), "y")], "scepter": [(L(2, 13, 10, 5, w=2), "h"), (A(0, 360, 8, 0, 15, 7), "y"), (E(10, 2, 13, 5), "m")],
    "ring": [(A(0, 360, 2, 4, 12, 14), "y"), (E(5, 1, 10, 5), "m")], "band": [(A(0, 360, 2, 2, 13, 13, w=3), "m")], "amulet": [(A(150, 390, 2, 0, 13, 9, w=1), "y"), (E(5, 7, 10, 13), "m")], "belt": [(P(1, 5, 14, 5, 14, 10, 1, 10), "h"), (R(5, 4, 10, 11), "y"), (R(7, 6, 8, 9), "m")],
    "robe": [(P(2, 3, 6, 1, 9, 1, 13, 3, 14, 8, 11, 7, 13, 14, 2, 14, 4, 7, 1, 8), "m"), (R(7, 2, 8, 13), "s")], "hood": [(P(3, 13, 2, 6, 5, 2, 10, 2, 13, 6, 12, 13), "m"), (E(5, 5, 10, 12), "k")], "bag": [(E(2, 5, 13, 14), "m"), (P(4, 1, 11, 1, 9, 5, 6, 5), "m"), (L(5, 5, 10, 5), "y"), (L(10, 6, 11, 8), "y"), "low"], "satchel": [(R(2, 5, 13, 13), "h"), (P(2, 5, 13, 5, 12, 9, 3, 9), "m"), (R(7, 8, 8, 10), "y"), (A(180, 360, 4, 1, 11, 9, w=1), "h")],
    "phial": [(R(6, 1, 9, 2), "h"), (R(6, 3, 9, 5), "q"), (E(3, 5, 12, 14), "q"), (P(4, 9, 11, 9, 10, 13, 5, 13), "m")], "drop": [(P(7, 2, 11, 8, 11, 11, 8, 14, 7, 14, 4, 11, 4, 8), "m"), (D(6, 9, 6, 10), "l")], "key": [(E(1, 1, 7, 7), "m"), (E(3, 3, 5, 5), "s"), (L(7, 7, 13, 13, w=2), "m"), (L(11, 13, 13, 11), "m")],
    "book": [(P(2, 2, 11, 1, 13, 3, 13, 13, 4, 14, 2, 12), "m"), (R(4, 12, 12, 13), "w"), (E(5, 4, 9, 8), "y")], "page": [(P(3, 1, 12, 2, 12, 14, 3, 13), "p"), (L(5, 4, 10, 4), "m"), (L(5, 7, 10, 7), "m"), (L(5, 10, 8, 10), "m")], "pages": [(R(5, 1, 13, 12), "p"), (R(2, 3, 10, 14), "p"), (L(4, 6, 8, 6), "m"), (L(4, 9, 8, 9), "m")],
    "map": [(P(1, 3, 5, 2, 10, 4, 14, 2, 14, 12, 10, 14, 5, 12, 1, 13), "p"), (L(3, 6, 6, 5), "m"), (E(7, 7, 11, 11), "m"), (D(4, 10, 12, 5), "s")], "rail": [(L(3, 1, 3, 14, w=2), "m"), (L(11, 1, 11, 14, w=2), "m"), (L(1, 3, 14, 3), "h"), (L(1, 8, 14, 8), "h"), (L(1, 12, 14, 12), "h")], "bed": [(R(1, 2, 14, 4), "m"), (R(1, 7, 14, 9), "m"), (R(1, 12, 14, 14), "m")], "tie": [(P(1, 10, 11, 3, 14, 5, 4, 13), "m")],
    "cart": [(P(1, 6, 14, 6, 13, 11, 2, 11), "b"), (R(3, 2, 12, 6), "m"), (E(3, 10, 6, 13), "d"), (E(9, 10, 12, 13), "d")], "loco": [(R(1, 5, 10, 10), "m"), (R(9, 1, 14, 10), "r"), (R(3, 1, 4, 4), "d"), (E(1, 9, 5, 13), "b"), (E(6, 9, 10, 13), "b"), (E(11, 9, 14, 13), "b"), (R(11, 3, 12, 5), "q")],
    "painter": [(L(3, 13, 8, 8, w=2), "h"), (P(7, 6, 10, 3, 14, 6, 11, 10), "m"), (L(8, 5, 12, 9), "b")], "drill": [(R(1, 8, 7, 13), "b"), (P(6, 6, 13, 1, 14, 2, 9, 10), "m"), (L(8, 6, 12, 5), "d"), (D(3, 10, 4, 10), "r")], "chainsaw": [(R(1, 8, 6, 13), "r"), (P(6, 7, 13, 1, 15, 3, 8, 10), "m"), (L(8, 9, 14, 4), "d")], "gun": [(P(1, 6, 12, 4, 14, 6, 14, 8, 6, 9, 5, 13, 2, 13, 3, 9), "b"), (L(6, 6, 14, 5, w=2), "m"), (D(4, 7, 5, 7), "s")],
    "musket": [(L(5, 9, 14, 1, w=2), "b"), (P(1, 11, 5, 8, 7, 10, 3, 14), "h"), (D(6, 10, 7, 9), "y")], "barrel": [(L(2, 13, 13, 2, w=3), "b"), (D(13, 2, 12, 2), "k")], "crossbow": [(L(2, 13, 11, 4, w=2), "h"), (A(190, 440, 3, 2, 13, 12), "m"), (L(4, 4, 11, 11), "w")], "shot": [(E(2, 3, 6, 7), "b"), (E(8, 2, 12, 6), "b"), (E(5, 8, 9, 12), "b"), (E(11, 9, 14, 12), "b")],
    "dynamite": [(R(5, 5, 10, 14), "r"), (R(5, 8, 10, 10), "w"), (L(8, 4, 10, 1), "b"), (D(11, 1, 11, 0), "y")], "pack": [(R(3, 2, 12, 13), "m"), (R(5, 4, 10, 8), "b"), (D(6, 5, 9, 7), "y"), (L(2, 4, 2, 12), "h"), (L(13, 4, 13, 12), "h")], "jet": [(R(2, 2, 6, 10), "m"), (R(9, 2, 13, 10), "m"), (R(6, 4, 9, 7), "b"), (P(3, 11, 5, 11, 4, 14), "f"), (P(10, 11, 12, 11, 11, 14), "f")],
    "scanner": [(R(3, 1, 12, 14), "b"), (R(5, 3, 10, 7), "m"), (D(5, 10, 7, 10, 9, 10, 5, 12, 7, 12, 9, 12), "y")], "wrench": [(L(3, 12, 10, 5, w=3), "m"), (P(8, 4, 9, 1, 12, 3, 14, 6, 12, 8), "m"), (L(11, 1, 13, 3, w=2), "0")], "vent": [(R(1, 1, 14, 14), "b"), (E(3, 3, 12, 12), "k"), (L(4, 4, 11, 11, w=2), "m"), (L(11, 4, 4, 11, w=2), "m"), (E(6, 6, 9, 9), "s")], "exchanger": [(R(1, 1, 14, 14), "b"), (L(3, 4, 12, 4, w=2), "r"), (L(3, 7, 12, 7, w=2), "m"), (L(3, 11, 12, 11, w=2), "c")],
    "fuelrod": [(R(6, 1, 9, 14), "b"), (R(7, 3, 8, 12), "m")], "dual": [(R(3, 1, 6, 14), "b"), (R(4, 3, 5, 12), "m"), (R(9, 1, 12, 14), "b"), (R(10, 3, 11, 12), "m")], "quad": [(R(1, 1, 3, 14), "b"), (R(5, 1, 7, 14), "b"), (R(9, 1, 11, 14), "b"), (R(13, 1, 15, 14), "b"), (L(2, 3, 2, 12), "m"), (L(6, 3, 6, 12), "m"), (L(10, 3, 10, 12), "m"), (L(14, 3, 14, 12), "m")],
    "mug": [(R(3, 4, 10, 13), "b"), (R(4, 4, 9, 5), "m"), (A(270, 450, 8, 5, 14, 11), "b")], "beans": [(E(2, 3, 8, 8), "m"), (E(7, 7, 13, 12), "m"), (L(4, 4, 6, 7), "d"), (L(9, 8, 11, 11), "d")], "plant": [(L(7, 7, 8, 14), "e"), (E(3, 2, 8, 8), "m"), (E(8, 4, 13, 9), "m"), (P(3, 11, 7, 10, 7, 12), "e")], "seeds": [(E(3, 3, 6, 6), "m"), (E(8, 5, 11, 8), "m"), (E(4, 9, 7, 12), "m"), (E(10, 10, 13, 13), "m")],
    "goggles": [(R(1, 5, 14, 7), "h"), (E(1, 4, 7, 11), "y"), (E(8, 4, 14, 11), "y"), (E(2, 5, 6, 10), "m"), (E(9, 5, 13, 10), "m")], "box": [(R(2, 4, 13, 13), "m"), (R(2, 4, 13, 6), "s"), (R(7, 6, 8, 8), "y")], "coil": [(R(4, 1, 11, 2), "b"), (R(4, 13, 11, 14), "b"), (R(5, 3, 10, 12), "m"), (L(5, 5, 10, 4), "d"), (L(5, 8, 10, 7), "d"), (L(5, 11, 10, 10), "d")], "cube": [(P(7, 1, 14, 4, 14, 11, 8, 15, 1, 11, 1, 4), "m"), (P(7, 1, 14, 4, 8, 8, 1, 4), "l"), "rune"],
    "golem": [(R(5, 1, 10, 5), "m"), (R(3, 6, 12, 11), "m"), (R(1, 6, 2, 12), "m"), (R(13, 6, 14, 12), "m"), (R(4, 12, 6, 14), "m"), (R(9, 12, 11, 14), "m"), (D(6, 3, 9, 3), "y")], "steak": [(P(2, 7, 6, 3, 12, 3, 14, 7, 11, 12, 4, 13), "m"), (A(0, 360, 3, 4, 12, 12, w=1), "w"), (E(7, 6, 10, 9), "w")], "leaf": [(P(2, 13, 3, 6, 9, 2, 14, 1, 13, 7, 8, 12), "m"), (L(3, 12, 11, 4), "d")], "feather": [(P(3, 11, 5, 5, 12, 1, 13, 3, 10, 9, 5, 12), "m"), (L(1, 14, 11, 3), "w")],
    "cloth": [(P(1, 5, 7, 2, 14, 6, 9, 12, 3, 13), "m"), (L(4, 6, 10, 9), "s"), (L(3, 10, 7, 11), "s")], "brain": [(E(2, 3, 13, 12), "m"), (L(7, 3, 8, 12), "d"), (L(4, 6, 6, 8), "d"), (L(10, 6, 12, 8), "d")], "lamp": [(R(4, 2, 11, 13), "k"), (E(5, 3, 10, 8), "m"), (E(6, 10, 9, 12), "r")], "disc3": [(E(1, 1, 14, 14), "b"), (L(7, 1, 8, 14, w=2), "m"), (L(1, 7, 14, 8, w=2), "m"), (E(5, 5, 10, 10), "d")], "blade": [(P(5, 1, 10, 3, 11, 12, 7, 14, 4, 8), "m"), (L(7, 3, 8, 12), "l")],
    "cable": [(L(2, 12, 13, 3, w=4), "k"), (L(1, 13, 3, 11, w=2), "m"), (L(12, 4, 14, 2, w=2), "m"), (L(6, 8, 9, 6), "d")], "barecable": [(L(1, 13, 14, 2, w=3), "m"), (D(4, 11, 7, 8, 10, 6), "d")],
    "tap": [(R(1, 5, 9, 7), "m"), (R(4, 2, 6, 5), "m"), (R(3, 1, 7, 2), "m"), (R(8, 5, 11, 10), "m"), (D(9, 12, 10, 12, 9, 13, 10, 13), "y")],
    "flame": [(P(7, 1, 10, 5, 12, 9, 10, 13, 5, 13, 3, 9, 6, 6), "f"), (P(7, 6, 9, 9, 9, 12, 6, 12, 5, 9), "y"), (D(7, 11, 8, 11), "w")], "door": [(R(3, 0, 12, 15), "m"), (R(5, 2, 7, 6), "s"), (R(8, 2, 10, 6), "s"), (D(10, 9), "y"), (L(3, 8, 12, 8), "d")], "pump": [(R(3, 7, 12, 14), "b"), (R(6, 2, 9, 7), "m"), (L(4, 2, 11, 2), "h"), (L(12, 9, 14, 9, w=2), "m"), (D(14, 11, 14, 13), "c")], "bowl": [(P(1, 7, 14, 7, 11, 13, 4, 13), "h"), (E(2, 5, 13, 9), "m"), (D(5, 6, 8, 7, 10, 6), "w")], "syringe": [(L(4, 11, 10, 5, w=4), "q"), (L(5, 10, 8, 7, w=2), "r"), (L(10, 5, 13, 2), "b"), (L(1, 14, 4, 11), "b")],
    "wire": [(A(0, 360, 2, 2, 13, 13), "m"), (A(0, 360, 5, 5, 10, 10, w=1), "m"), (L(11, 11, 14, 14), "m")], "fan": [(L(7, 14, 7, 7, w=2), "h"), (P(7, 9, 1, 5, 4, 1, 11, 1, 14, 5, 8, 9), "m"), (D(4, 4, 7, 3, 11, 4), "y")], "horn": [(P(1, 9, 8, 7, 13, 2, 14, 10, 8, 11, 2, 11), "m"), (L(13, 2, 14, 10), "y")], "hat": [(R(4, 2, 11, 10), "m"), (R(1, 11, 14, 12), "m"), (R(4, 8, 11, 9), "r")], "fez": [(P(5, 3, 10, 3, 12, 12, 3, 12), "r"), (L(8, 3, 13, 6), "y")], "bowtie": [(P(1, 4, 7, 7, 1, 11), "r"), (P(14, 4, 8, 7, 14, 11), "r"), (R(6, 6, 9, 9), "r")],
    "visor": [(P(2, 4, 13, 4, 14, 9, 8, 12, 1, 9), "b"), (L(3, 7, 12, 7), "k")], "eye": [(P(0, 8, 4, 4, 11, 4, 15, 8, 11, 12, 4, 12), "w"), (E(4, 4, 11, 12), "m"), (E(6, 6, 9, 10), "k")], "mirror": [(L(2, 13, 5, 10, w=2), "y"), (E(4, 1, 14, 11), "y"), (E(6, 3, 12, 9), "q")], "hole": [(E(1, 2, 14, 13), "m"), (E(3, 4, 12, 11), "d"), (E(5, 6, 10, 10), "k")], "magnet": [(A(0, 180, 2, 1, 13, 14, w=4), "r"), (R(2, 3, 5, 7), "r"), (R(10, 3, 13, 7), "r"), (R(2, 1, 5, 3), "b"), (R(10, 1, 13, 3), "b")],
    "glass": [(R(2, 2, 13, 13), "b"), (R(3, 3, 12, 12), "q"), (L(4, 8, 8, 4), "w")], "gauge": [(E(1, 1, 14, 14), "y"), (E(3, 3, 12, 12), "w"), (L(7, 8, 10, 4), "r"), (R(7, 7, 8, 8), "k")], "tool": [(R(4, 2, 11, 9), "m"), (R(6, 4, 9, 7), "s"), (L(7, 10, 7, 14, w=3), "h"), (D(5, 1, 10, 1), "y")], "sail": [(L(2, 1, 2, 14, w=2), "h"), (P(4, 2, 13, 4, 12, 12, 4, 13), "m"), (L(4, 7, 12, 8), "h")], "windmill": [(L(2, 2, 13, 13, w=3), "m"), (L(13, 2, 2, 13, w=3), "m"), (E(5, 5, 10, 10), "h")], "pill": [(E(3, 5, 12, 10), "m"), (L(5, 6, 9, 6), "l")],
    "chest3": [(R(1, 4, 14, 13), "h"), (L(1, 7, 14, 7), "y"), (R(7, 6, 8, 9), "m"), (R(1, 4, 1, 13), "y"), (R(14, 4, 14, 13), "y")], "bell": [(P(5, 3, 10, 3, 12, 11, 14, 12, 1, 12, 3, 11), "m"), (E(6, 12, 9, 14), "d"), (R(7, 1, 8, 2), "h")], "harness": [(R(4, 3, 11, 12), "y"), (E(5, 5, 10, 10), "m"), (L(2, 1, 4, 13), "h"), (L(13, 1, 11, 13), "h")], "tendril": [(A(90, 300, 3, 1, 12, 9), "m"), (A(270, 440, 2, 7, 12, 14), "m")], "dummy": [(R(7, 8, 8, 14), "h"), (R(3, 6, 12, 7), "h"), (E(5, 1, 10, 6), "m"), (R(5, 7, 10, 11), "m")],
    "crank": [(R(2, 10, 5, 13), "b"), (L(4, 11, 4, 4, w=2), "m"), (L(4, 4, 12, 4, w=2), "m"), (R(11, 2, 13, 6), "h")], "terminal": [(R(2, 2, 13, 13), "b"), (R(4, 4, 11, 9), "m"), (L(5, 6, 9, 6), "w"), (D(5, 11, 7, 11, 9, 11), "y"), (L(12, 0, 12, 2), "d")], "antenna": [(R(6, 9, 9, 14), "b"), (L(7, 3, 7, 9), "b"), (A(180, 360, 2, 1, 12, 11, w=1), "m"), (E(6, 2, 9, 5), "m")], "lock": [(R(3, 7, 12, 14), "y"), (A(180, 360, 4, 1, 11, 11), "b"), (R(7, 9, 8, 12), "k")], "sprayer": [(R(3, 5, 9, 14), "m"), (R(5, 2, 8, 4), "b"), (L(9, 3, 13, 3), "b"), (D(14, 2, 14, 4), "w")], "label": [(P(2, 5, 11, 2, 14, 10, 5, 13), "p"), (L(5, 7, 10, 5), "m"), (L(6, 10, 11, 8), "m")],
}
RULES = [
    (r"paste$", "bowl"), (r"log_turner", "wrench"), (r"scarecrow", "dummy"),
    (r"^nitor$", "flame"), (r"door$", "door"), (r"^pump$|accelerator", "pump"), (r"stroganoff", "bowl"), (r"transfuser", "syringe"), (r"catalyst", "crystal"), (r"^refined_uranium", "ingot"),
    (r"insulated.*cable", "cable"), (r"cable$", "barecable"), (r"treetap", "tap"),
    (r"(body_armor|_armor$|chestplate|cuirass|tunic|bodyarmor|vest$|overalls|hazmat_suit)", "ARM:chest"), (r"(helmet|_helm$|_cap$(?<!wand_cap))", "ARM:helmet"), (r"(leggings|_legs$|greaves|thigh_guards|legging)", "ARM:legs"), (r"boots|swiftwolf|girdle_x", "ARM:boots"), (r"robe_hood", "hood"), (r"robe", "robe"),
    (r"wand_cap", "cap"), (r"^golem_core|golem_animation_core", "coreplate"), (r"staff_core", "staffcore"), (r"^focus_(?!matrix|pouch)", "focus"), (r"golem_upgrade|_upgrade$|^augment|booster$|^option_|tfbp", "upgrade"), (r"golem_fez", "fez"), (r"top_hat", "hat"), (r"bowtie", "bowtie"), (r"visor", "visor"), (r"spectacles|goggles", "goggles"), (r"dart_launcher", "gun"), (r"mace_arm", "flail"), (r"golem_iron_plating", "plate"), (r"bell$", "bell"), (r"_golem$", "golem"),
    (r"^module_|cube", "cube"), (r"card$", "card"), (r"painter$|brush$", "painter"), (r"(nugget)$", "nugget"), (r"ingot$|refined_iron$|advanced_alloy|^dark_matter$|^red_matter$", "ingot"), (r"gear$|servo|turbine_rotor", "gear"), (r"dust$|flour|powder|sawdust|saltpeter|sulfur|lumar|dye$|fertilizer|salts$|mundus|nikolite|coal_dust", "dust"), (r"cluster$", "cluster"), (r"plan$|pattern|redprint|schematic|notes$|rites|label_x|blank_plan", "page"), (r"label", "label"), (r"plates?$|plating|shielding|reflector|tinplate|drawplate|scale$", "plate"),
    (r"battleaxe", "battleaxe"), (r"pickaxe|_pick$|battle_pick", "pickaxe"), (r"axe", "axe"), (r"hoe(_|$)", "hoe"), (r"shovel", "shovel"), (r"sickle|scythe", "sickle"), (r"shears|cutter", "shears"), (r"handsaw", "handsaw"), (r"chainsaw", "chainsaw"), (r"drill$|^miner", "drill"), (r"crossbow_bolt|arrow|dart$|bolt$", "arrow"), (r"crossbow", "crossbow"), (r"bow$", "bow"), (r"flail|morning_star", "flail"), (r"halberd", "halberd"), (r"spear|javelin", "spear"), (r"hammer|crusher", "warhammer"), (r"knife|athame|bayonet|katar", "knife"), (r"sword|blade$(?<!turbine_blade)|saber", "sword"), (r"turbine_blade", "blade"),
    (r"musket_barrel|blunderbuss_barrel", "barrel"), (r"shot$|round$", "shot"), (r"musket|blunderbuss|gun_stock|blowgun", "musket"), (r"gun$|mining_laser|cannon$", "gun"), (r"dynamite|grin", "dynamite"), (r"wrench|crowbar|multitool|screwdriver", "wrench"), (r"wand_of|rod_mk", "wand"), (r"scepter|sonic", "scepter"), (r"rod$", "rod"), (r"bucket", "bucket"), (r"dual_uranium", "dual"), (r"quad_uranium", "quad"), (r"uranium_cell|isotope", "fuelrod"), (r"_can$", "can"), (r"^storage_(cell|segment|block)", "disk"), (r"cell$", "cell"), (r"battery|capacitor|condensator", "battery"), (r"disk$(?<!turbine_disk)", "disk"), (r"turbine_disk", "disc3"),
    (r"heat_vent|^chiller", "vent"), (r"exchanger", "exchanger"), (r"processor|circuit|wafer|chip|silicon$|^igniter", "circuit"), (r"coil|wire$|wire_part|motor", "coil"), (r"fiber|fibre|mesh", "wire"), (r"^klein", "star"), (r"alchemical_bag|treasure_bag|seed_bag|canvas_bag|pouch", "bag"), (r"satchel", "satchel"), (r"ring(_|$)", "ring"), (r"band$|torc", "band"), (r"amulet|talisman|charm|pendant", "amulet"), (r"belt|girdle", "belt"), (r"harness", "harness"),
    (r"page$", "page"), (r"pages$", "pages"), (r"book$|tome|lexicon|manual|nomicon|tablet|discovery", "book"), (r"map_focus", "orb"), (r"map$", "map"), (r"railbed", "bed"), (r"tie$|rebar|band_x", "tie"), (r"rail$", "rail"), (r"cart$", "cart"), (r"locomotive|tunnel_bore", "loco"), (r"bore_head", "drill"), (r"lamp$", "lamp"), (r"phial|bottle|blood|bath|taint$", "phial"), (r"drop$|quicksilver$|resin|goo$", "drop"), (r"key$", "key"), (r"shard|fragment|essence|spike|stone_x", "shard"),
    (r"mug|^coffee$|dark_coffee|with_milk", "mug"), (r"beans|^hops|bean$", "beans"), (r"seeds|seed$|torchberries", "seeds"), (r"wart|liveroot|plantball|plants", "plant"), (r"steak|raw$|chop|stroganoff|treat", "steak"), (r"steeleaf$", "leaf"), (r"feather_fan", "fan"), (r"feather", "feather"), (r"fabric|canvas$|archangels", "cloth"), (r"brain", "brain"), (r"jetpack", "jet"), (r"backpack|batpack|lappack", "pack"), (r"sprayer|weed_ex", "sprayer"), (r"scanner|reader|cropnalyzer|meter$|checker|debugger|writer|tuner|surveyor|dowsing|thaumometer", "scanner"), (r"watch", "gauge"),
    (r"box$|toolbox", "box"), (r"trunk", "chest3"), (r"magnet|lodestone", "magnet"), (r"mirror$", "mirror"), (r"mirrored_glass|flux_filter|vis_filter|magnifying|lens$", "glass"), (r"hole$", "hole"), (r"eye$", "eye"), (r"horn$", "horn"), (r"tendril|worm", "tendril"), (r"dummy", "dummy"), (r"crank", "crank"), (r"terminal|switch|workstation", "terminal"), (r"receiver|transmitter|transporter|resonator|modulator", "antenna"), (r"^lock$", "lock"), (r"sail$", "sail"), (r"windmill|turbine$", "windmill"), (r"pellet|soap|booster_x", "pill"),
    (r"crystal|matrix|cathode|anode|focus", "crystal"), (r"ruby|sapphire|emerald|amber|^gem|cinnabar|diamond|iridium_ore", "gem"), (r"coal|coke|slag|matter|scrap|rubber$|boule|tallow|alumentum|carminite|fuel|nagastone|stone$", "chunk"), (r"ball|pearl|nitor|florb|zero|wisp|order|orb$|forcicium", "orb"), (r"scribing|pointer", "feather"), (r"coin|credit", "ball"),
]
FIXED = dict(b="8c929c", h=HAND, d="3a3a44", k="16161c", w="f0f0f4", y="e8b83c", r="d03030", g="2c7044", q="bcdcec", p="e8dcb8", e="5c9838", c="40b8d8", f="f08828")
GLYPHS = {"fire": "..#.. .##.. .###. ##.## .###.", "water": "..#.. .###. ##### ##### .###.", "air": ".###. #...# ..##. #.... .###.", "earth": "..#.. .###. ##### .###. ..#..", "excavation": "###.. ..##. .#.#. #..#. #....", "frost": "#.#.# .###. ##### .###. #.#.#", "shock": "..##. .##.. ##### ..##. .##..",
          "speed": "#.#.. .#.#. ..#.# .#.#. #.#..", "efficiency": "..#.# .#.#. ####. .#.#. ..#.#", "output": "..#.. ...#. ##### ...#. ..#..", "input": "..#.. .#... ##### .#... ..#..", "power": "..##. .##.. ##### ..##. .##..", "guard": "##### #...# #.#.# .#.#. ..#..", "harvest": ".###. #...# ....# ...#. ..#..", "blank": "..... ..... ..#.. ..... ....."}


def glyph(name):
    for w in name.split("_"):
        if w in GLYPHS:
            return np.array([[c == "#" for c in row] for row in GLYPHS[w].split()])
    half = rng("glyph", re.sub(r"_\d$", "", name)).random((5, 3)) < .55
    half[2, 2] = True
    return np.hstack([half, half[:, 1::-1]])


def mask(kind, p, extra):
    im = Image.new("1", (16, 16))
    d = ImageDraw.Draw(im)
    if kind == "line":
        d.line(p, 1, extra)
    elif kind == "arc":
        d.arc(p, extra[0], extra[1], 1, extra[2])
    elif kind == "point":
        d.point(p, 1)
    else:
        getattr(d, kind)(p, 1)
    return np.array(im)


def edges(m):
    pad = np.pad(m, 1)
    return m & ~(pad[:-2, 1:-1] & pad[1:-1, :-2]), m & ~(pad[2:, 1:-1] & pad[1:-1, 2:])


def shape_of(name):
    for pattern, shape in RULES:
        if re.search(pattern, name):
            return shape
    return None


def item(name, variant=0):
    """RGBA icon for an item name, or None when no rule knows what it looks like. Variants differ in shade and carry marks."""
    shape = shape_of(name)
    if shape is None:
        return None
    layers = ARMOUR[shape[4:]] if shape.startswith("ARM:") else SHAPES[shape]
    main = main_colour(name)
    if variant:
        c = lab([int(main[i:i + 2], 16) for i in (0, 2, 4)])
        c[0] = np.clip(c[0] + (.1 if c[0] < .6 else -.1) * ((variant + 1) // 2), .2, .95)
        main = "".join(f"{v:02x}" for v in unlab(c))
    hue = rng("accent", name).random() * 2 * np.pi
    accent = "".join(f"{v:02x}" for v in unlab([.72 if lab([int(main[i:i + 2], 16) for i in (0, 2, 4)])[0] < .6 else .5, .13 * np.cos(hue), .13 * np.sin(hue)]))
    colours = {**FIXED, "m": main, "s": accent}
    art, solid = np.zeros((16, 16, 3), np.uint8), np.zeros((16, 16), bool)
    for layer in layers:
        if layer in ("rune", "low"):
            m, top = np.zeros((16, 16), bool), 8 if layer == "low" else 4 if shape == "card" else 5
            m[top:top + 5, 5:10] = glyph(name)
            art[m] = ramp(accent)[4 if lab(ramp(main)[2])[0] < .62 else 0]
            continue
        (kind, p, extra), key = layer
        m = mask(kind, p, extra)
        if key == "0":
            solid &= ~m
            continue
        r = ramp(main)[1:] if key == "l" else ramp(colours[key])
        up, down = edges(m)
        art[m] = r[3] if key == "l" else r[2]
        if key != "l" and m.sum() > 6:
            art[up] = r[3]
            art[down & ~up] = r[1]
        solid |= m
    up, down = edges(solid)
    tone = lab(art)
    tone[down, 0] *= .66
    tone[up & ~down, 0] *= .86
    art = unlab(tone)
    tier = re.search(r"_(?:mk)?([1-4])$", name)
    for i in range(variant % 5 if variant else int(tier[1]) if tier else 0):
        art[14:16, 1 + i * 3:3 + i * 3] = ramp("f0d040")[3]
        solid[14:16, 1 + i * 3:3 + i * 3] = True
    return np.dstack([art, solid * np.uint8(255)])


def icons(names):
    """{key: item name} -> {key: RGBA}, no two different names alike; names without a rule are left out."""
    seen, out = {}, {}
    for key, name in names.items():
        for variant in range(12):
            art = item(name, variant)
            if art is None or seen.setdefault(art.tobytes(), name) == name:
                break
        if art is not None:
            out[key] = art
    return out


NETHERRACK = [[int(c[i:i + 2], 16) for i in (0, 2, 4)] for c in ("3c1519", "5a2226", "77343a", "934b4f", "b4716f")]
ORES = dict(adamantium="1e8a44", amber="e08a1c", coal="26262c", copper="d8743c", diamond="4cdcd8", emerald="2cc458", gold="f0c42c", iridium="d8e4ec", iron="d8b098", lapis="2c50c8", lead="5c6490",
            magnesium="b8b0a8", mithril="6cb0e4", nickel="ccc48c", nikolite="1cb4c8", osmium="8cacc4", peridot="8ccc3c", platinum="98d4f0", redstone="f02418", ruby="e02850", rutile="b4682c", salt="f4ece8",
            saltpeter="ece4c8", sapphire="3858e0", silver="ccd8e4", steel="80868e", sulfur="f0e43c", tennantite="6c8c7c", tin="dce0e0", titanium="a8b0c4", tungsten="343c48", uranium="7cd83c")
SPOTS = {"gem": (44, "..#.,.###,.##.,##.. .#.,###,###,.#. #..,##.,###,.## ..##,.###,##.. .#,##,##"), "pocket": (44, "##.,###,.#. ##,## #.#,.#.,##. .#,## # #.,.#"), "dust": (50, "#.#,.## ##.,.## #,# .#.,##. ## #"),
         "vein": (46, "..##.,.####,####.,.##.. ##..,####,.### .##.,####,##.. ###..,.####,..##. .##,###,##.")}
SPOT_OF = {**dict.fromkeys("lapis nikolite redstone salt saltpeter sulfur".split(), "dust"), **dict.fromkeys("coal".split(), "pocket"), **dict.fromkeys("amber diamond emerald peridot ruby rutile sapphire".split(), "gem")}


def bands(value, colours, share):
    order, ends = np.argsort(value.ravel(), kind="stable"), (np.cumsum(share) / np.sum(share) * 256).round().astype(int)
    out = np.zeros((256, 3), np.uint8)
    for colour, start, end in zip(colours, [0, *ends], ends):
        out[order[start:end]] = colour
    return out.reshape(16, 16, 3)


def netherrack():
    r = rng("rock", 4)
    a = r.random((16, 16))
    smooth = sum(np.roll(a, (y, x), (0, 1)) * w for y, x, w in ((0, 0, 4), (0, 1, 2), (0, -1, 2), (1, 0, 1), (-1, 0, 1))) / 10
    return bands(smooth * .45 * 2.4 + r.random((16, 16)) * .55, NETHERRACK, (12, 26, 32, 20, 10))


def nether_ore(name):
    """Opaque RGBA block that tiles, or None for an ore without a colour."""
    if name not in ORES:
        return None
    want, spots = SPOTS[SPOT_OF.get(name, "vein")]
    spots = [np.array([[c == "#" for c in row] for row in s.split(",")]) for s in spots.split()]
    colours, best = ramp(ORES[name], *((.45, 2.1) if name in ("coal", "tungsten") else (.58, 1.25))), None
    for attempt in range(24):
        r, m, art = rng("ore", name, attempt), np.zeros((16, 16), bool), np.zeros((16, 16, 3), np.uint8)
        for _ in range(200):
            if m.sum() >= want - 3:
                break
            spot = np.rot90(spots[r.integers(len(spots))], r.integers(4))
            spot = spot[:, ::-1] if r.random() < .5 else spot
            ys, xs = np.nonzero(spot)
            y, x = r.integers(16, size=2)
            rows, cols, halo = (ys + y) % 16, (xs + x) % 16, m.copy()
            for step in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                halo |= np.roll(m, step, (0, 1))
            if halo[rows, cols].any():
                continue
            light = (ys + xs - (ys + xs).min()) / max(1, np.ptp(ys + xs))
            m[rows, cols], art[rows, cols] = True, colours[np.clip((4 - light * 3.4).round().astype(int), 1, 4)]
        score = np.ptp(m.reshape(2, 8, 2, 8).sum((1, 3))) + abs(m.sum() - want)
        if best is None or score < best[0]:
            best = score, m, art
    _, m, art = best
    tone = lab(netherrack())
    tone[(np.roll(m, 1, 0) | np.roll(m, 1, 1)) & ~m, 0] *= .62
    out = unlab(tone)
    out[m] = art[m]
    return np.dstack([out, np.full((16, 16), 255, np.uint8)])
