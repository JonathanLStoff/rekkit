from gen_lib import CONTENT, GLASS, LANG, MOD, block, blockstate, cube, held, loot, write


def main():
    block("tower_translucent_replaced", "glass", hardness=0.3, resistance=1200, sound=GLASS, tool="pickaxe")
    cube("tower_translucent_replaced", "tower_translucent_replaced", render="minecraft:translucent")
    blockstate("tower_translucent_replaced", {"": ("tower_translucent_replaced", {})})
    held("tower_translucent_replaced", "block/tower_translucent_replaced")
    loot("tower_translucent_replaced")
    names = sorted(k for k in LANG if k.startswith(f"block.{MOD}.tower_translucent_replaced"))
    write(CONTENT.parent / "lang" / "blocks_translucent.part.json", {k: LANG[k] for k in names})
    print(f"translucent: {len(names)}")


if __name__ == "__main__":
    main()
