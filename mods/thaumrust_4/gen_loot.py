from gen_lib import DATA, MOD, write

TIERS = {
    0: [("minecraft:empty", 40), ("minecraft:iron_nugget", 20), ("minecraft:coal", 15),
        ("minecraft:bone", 10), ("minecraft:string", 10), ("minecraft:paper", 5)],
    1: [("minecraft:empty", 30), ("minecraft:gold_nugget", 15), ("minecraft:redstone", 15),
        ("minecraft:iron_ingot", 15), ("minecraft:glowstone_dust", 10), ("minecraft:quartz", 10),
        ("minecraft:emerald", 5)],
    2: [("minecraft:empty", 20), ("minecraft:diamond", 10), ("minecraft:gold_ingot", 15),
        ("minecraft:emerald", 15), ("minecraft:lapis_lazuli", 15), ("minecraft:ender_pearl", 10),
        ("minecraft:glowstone_dust", 15)],
}


def entries(tier):
    out = []
    for name, weight in TIERS[tier]:
        if name == "minecraft:empty":
            out.append({"type": "minecraft:empty", "weight": weight})
        else:
            out.append({"type": "minecraft:item", "name": name, "weight": weight})
    return out


def pool(tier, rolls, condition=None):
    data = {"rolls": {"min": rolls[0], "max": rolls[1]}, "entries": entries(tier)}
    if condition:
        data["conditions"] = [condition]
    return data


def table(name, pools):
    write(DATA / f"loot_table/blocks/{name}.json",
          {"type": "minecraft:block", "pools": pools, "random_sequence": f"{MOD}:blocks/{name}"})


def rarity_is(rarity):
    return {"condition": "minecraft:block_state_property", "block": f"{MOD}:abandoned_crate",
            "properties": {"rarity": str(rarity)}}


def main():
    table("abandoned_crate", [pool(r, (1 + r, 3 + r), rarity_is(r)) for r in (0, 1, 2)])
    table("old_urn", [pool(0, (1, 3))])


if __name__ == "__main__":
    main()
