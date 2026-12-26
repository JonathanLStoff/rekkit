"""InrustrialCraft 2's armour: merges each worn item's components into horizon/item/<id>.json, writes the
equipment asset of each armour set and copies the worn textures out of IC2.jar. Run after gen_items.py,
from mods/inrustrialcraft_2: `python gen_armour.py`."""

import zipfile

from gen_lib import ASSETS, CONTENT, MOD, ROOT, merge, write

JAR = ROOT / "assets" / "direwolf20" / "mods" / "IC2.jar"
EQUIP_SOUND = "minecraft:item.armor.equip_generic"

# item: (slot, armour set, fixed armour points or None). The points are charge-based for the suits.
ARMOUR = {
    "bronze_helmet": ("head", "bronze", 3),
    "bronze_chestplate": ("chest", "bronze", 8),
    "bronze_leggings": ("legs", "bronze", 6),
    "bronze_boots": ("feet", "bronze", 3),
    "composite_vest": ("chest", "alloy", 9),
    "nanosuit_helmet": ("head", "nano", None),
    "nanosuit_bodyarmor": ("chest", "nano", None),
    "nanosuit_leggings": ("legs", "nano", None),
    "nanosuit_boots": ("feet", "nano", None),
    "quantumsuit_helmet": ("head", "quantum", None),
    "quantumsuit_bodyarmor": ("chest", "quantum", None),
    "quantumsuit_leggings": ("legs", "quantum", None),
    "quantumsuit_boots": ("feet", "quantum", None),
    "electric_jetpack": ("chest", "jetpack", None),
    "jetpack": ("chest", "jetpack", None),
    "batpack": ("chest", "batpack", None),
    "lappack": ("chest", "lappack", None),
    "nightvision_goggles": ("head", "nightvision", None),
    "solar_helmet": ("head", "solar", None),
    "static_boots": ("feet", "rubber", None),
    "scuba_helmet": ("head", "hazmat", None),
    "hazmat_suit": ("chest", "hazmat", None),
    "hazmat_suit_leggings": ("legs", "hazmat", None),
    "rubber_boots": ("feet", "hazmat", None),
    "cf_backpack": ("chest", "batpack", None),
}

# Each set's textures: IC2.jar's armor/ic2/<set>_1.png (humanoid) and _2.png (humanoid_leggings).
SETS = ("alloy", "batpack", "bronze", "hazmat", "jetpack", "lappack", "nano", "nightvision",
        "quantum", "rubber", "solar")


def components(name, slot, armour_set, points):
    out = {"minecraft:equippable": {"slot": slot, "asset_id": f"{MOD}:{armour_set}",
                                    "equip_sound": EQUIP_SOUND}}
    if points is not None:
        out["minecraft:attribute_modifiers"] = [{
            "type": "minecraft:armor", "id": f"{MOD}:{name}", "amount": points,
            "operation": "add_value", "slot": slot}]
        # IC2.java:450: IC2_BRONZE and IC2_ALLOY.
        alloy = armour_set == "alloy"
        out["minecraft:enchantable"] = {"value": 12 if alloy else 9}
        out["minecraft:repairable"] = {"items": f"{MOD}:{'advanced_alloy' if alloy else 'bronze_ingot'}"}
    return out


def apply(name, slot, armour_set, points):
    path = CONTENT / "data" / MOD / "horizon" / "item" / f"{name}.json"
    if not path.exists():
        raise SystemExit(f"{name}: no {path.name}; run gen_items.py first")

    def change(data):
        data.setdefault("components", {}).update(components(name, slot, armour_set, points))

    merge(path, change)


def textures():
    """Copies each set's worn textures; a set gets a humanoid_leggings layer only if its _2 exists."""
    with zipfile.ZipFile(JAR) as jar:
        for armour_set in SETS:
            layers = {}
            for part, layer in (("1", "humanoid"), ("2", "humanoid_leggings")):
                member = f"armor/ic2/{armour_set}_{part}.png"
                try:
                    data = jar.read(member)
                except KeyError:
                    print(f"missing {member}")
                    continue
                target = ASSETS / "textures" / "entity" / "equipment" / layer / f"{armour_set}.png"
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(data)
                layers[layer] = [{"texture": f"{MOD}:{armour_set}"}]
            if "humanoid" in layers:
                write(ASSETS / "equipment" / f"{armour_set}.json", {"layers": layers})


def main():
    for name, (slot, armour_set, points) in ARMOUR.items():
        apply(name, slot, armour_set, points)
    textures()
    print(f"{len(ARMOUR)} armour items; {len(SETS)} armour sets")


if __name__ == "__main__":
    main()
