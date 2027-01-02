from gen_lib import CONTENT, DATA, MOD, write

ASSETS = CONTENT / "assets" / MOD
ENCHANTMENTS = {
    "haste": {
        "max_level": 3, "weight": 2, "anvil_cost": 2, "slots": ["feet", "chest"],
        "min_cost": {"base": 15, "per_level_above_first": 9}, "max_cost": {"base": 65, "per_level_above_first": 9},
        "supported": ["#minecraft:foot_armor", f"{MOD}:thaumostatic_harness"],
        "effects": {"minecraft:attributes": [{
            "type": "minecraft:attributes", "attribute": "minecraft:mining_efficiency", "id": f"{MOD}:haste",
            "amount": {"type": "minecraft:linear", "base": 0.5, "per_level_above_first": 0.5}, "operation": "add_value"}]},
        "name": "Haste",
    },
    "repair": {
        "max_level": 2, "weight": 2, "anvil_cost": 2, "slots": ["any"],
        "min_cost": {"base": 20, "per_level_above_first": 10}, "max_cost": {"base": 70, "per_level_above_first": 10},
        "supported": ["#minecraft:enchantable/durability"], "exclusive": ["minecraft:mending"], "effects": {},
        "name": "Repair",
    },
}


def main():
    lang = {}
    for name, e in ENCHANTMENTS.items():
        key = f"enchantment.{MOD}.{name}"
        data = {
            "description": {"translate": key},
            "supported_items": f"#{MOD}:enchantable/{name}",
            "weight": e["weight"], "max_level": e["max_level"],
            "min_cost": e["min_cost"], "max_cost": e["max_cost"], "anvil_cost": e["anvil_cost"],
            "slots": e["slots"], "effects": e["effects"],
        }
        if "exclusive" in e:
            data["exclusive_set"] = e["exclusive"]
        write(DATA / f"enchantment/{name}.json", data)
        write(DATA / f"tags/item/enchantable/{name}.json", {"values": e["supported"]})
        lang[key] = e["name"]
    write(CONTENT.parent / "lang/enchantments.part.json", dict(sorted(lang.items())))
    print("enchantments written:", len(ENCHANTMENTS))


if __name__ == "__main__":
    main()
