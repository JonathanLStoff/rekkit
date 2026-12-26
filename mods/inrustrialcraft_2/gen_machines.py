"""IC2 machine blocks: BlockMachine, BlockMachine2, BlockGenerator, BlockElectric, BlockPersonal and the reactor chamber.

Sprites: the sheet index is meta + sideAndFacingToSpriteOffset[side][facing] * 16 (BlockMultiID#d), plus 96 while the
block works (isActive). Facing 2 (north) is the look a block has when placed facing north, as the contract records it.
The reactor chamber has its own three sprites (BlockReactorChamber#a)."""

from gen_lib import ASSETS, DATA, MOD, SIDES, TURN, block, blockstate, contract, cube, held, merge

TURNS = "minecraft:white_glazed_terracotta"  # the template that turns its north side to the player
ON_OFF = {"type": "boolean"}
FULL = (0, 0, 0, 16, 16, 16)
OFF = {"down": 0, "up": 1, "north": 3, "south": 2, "west": 4, "east": 5}  # column 2 of the offset table
ACTIVE = 96  # the working look is six rows further down the sheet
REACTOR = {"down": 16, "up": 17, "north": 67, "south": 67, "west": 67, "east": 67}  # BlockReactorChamber#a

GEN = [[65, 17], [65, 53]]
WATER = [[80, 17], [80, 53]]
SOLAR = [[80, 26]]
STORE = [[56, 17], [56, 53]]
IRON = [[56, 17], [56, 53], [116, 35]]
ELEC7 = [[56, 17], [56, 53], [116, 35], [152, 8], [152, 26], [152, 44], [152, 62]]
CANNER = [[69, 17], [30, 45], [119, 35], [69, 53]]
MINER = [[81, 59], [117, 22], [81, 22], [45, 22]]
PUMP = [[62, 17], [62, 53]]
ELECTROLYZER = [[53, 35], [112, 35]]
INDUCTION = [[47, 17], [63, 17], [56, 53], [113, 35], [131, 35]]
MATTER = [[114, 54], [114, 18]]
CROP = [[62, 20], [62, 38], [62, 56], [98, 20], [98, 38], [98, 56], [134, 20], [134, 38], [134, 56]]
SAFE = [[8 + 18 * c, 18 + 18 * r] for r in range(6) for c in range(9)]
TRADE = [[24, 17], [24, 53], [80, 17], [80, 53]]
ENERGY_OMAT = [[24, 17], [80, 17], [24, 53]]


def front(meta):
    """The idle sprite index of each side when the block faces north."""
    return {side: meta + OFF[side] * 16 for side in SIDES}


def lit(numbers):
    return {side: n + ACTIVE for side, n in numbers.items()}


def screen(title, slots, size=(176, 166)):
    return {"size": list(size), "title": title, "slots": slots}


def machine(name, title, sheet, numbers, hardness, *, drops=None, facing="horizontal", energy=None, gui=None,
            active=False, box=FULL, resistance=None):
    """A block of one sheet. `drops`: the item it gives with a pickaxe (None: itself). `facing`: horizontal,
    all (six sides, storage and transformers) or none. `active`: its texture changes while it works."""
    on = lit(numbers)
    for n in (numbers, on) if active else (numbers,):
        for side, index in n.items():
            if not (ASSETS / "textures" / "block" / f"{sheet}_{index:03d}.png").exists():
                raise SystemExit(f"{name}: no texture {sheet}_{index:03d}.png")
    states, default = {}, {}
    if facing == "all":  # The hooks turn it to the player.
        states["facing"], default["facing"] = {"type": "enum", "values": sorted(SIDES)}, "north"
    if active:
        states["active"], default["active"] = ON_OFF, False
    block(name, title, hardness, tool="pickaxe", resistance=resistance, drops=drops,
          template=TURNS if facing == "horizontal" else "minecraft:stone", states=states, default=default)
    cube(name, {s: f"{sheet}_{n:03d}" for s, n in numbers.items()}, box=box)
    if active:
        cube(f"{name}_active", {s: f"{sheet}_{n:03d}" for s, n in on.items()}, box=box)
    ways = {"horizontal": TURN, "all": {**TURN, "up": {"x": 270}, "down": {"x": 90}}}.get(facing, {"": {}})
    variants = {}
    for way, turn in ways.items():
        for is_lit in ([False, True] if active else [False]):
            parts = [f"facing={way}" if way else "", f"active={str(is_lit).lower()}" if active else ""]
            variants[",".join(p for p in parts if p)] = (f"{name}_active" if is_lit else name, turn)
    blockstate(name, variants)
    held(name, f"block/{name}")
    facts = {"shape": "full" if box == FULL else list(box), "facing": facing,
             "faces": {s: f"ic2/sprites/{sheet}.png#{n}" for s, n in numbers.items()}, "gui": gui}
    if active:
        facts["active_faces"] = {s: f"ic2/sprites/{sheet}.png#{n}" for s, n in on.items()}
    if energy:
        facts["energy"] = {"role": energy}
    contract(name, [], **facts)


def main():
    machines = [  # name, title, meta, drop, energy, slots, works
        ("machine_block", "Machine Block", 0, None, None, None, False),
        ("iron_furnace", "Iron Furnace", 1, None, None, IRON, True),
        ("electric_furnace", "Electric Furnace", 2, None, "consumer", ELEC7, True),
        ("macerator", "Macerator", 3, "machine_block", "consumer", ELEC7, True),
        ("extractor", "Extractor", 4, "machine_block", "consumer", ELEC7, True),
        ("compressor", "Compressor", 5, "machine_block", "consumer", ELEC7, True),
        ("canning_machine", "Canning Machine", 6, "machine_block", "consumer", CANNER, True),
        ("miner", "Miner", 7, "machine_block", "consumer", MINER, True),
        ("pump", "Pump", 8, "machine_block", "consumer", PUMP, True),
        ("magnetizer", "Magnetizer", 9, None, "consumer", None, False),
        ("electrolyzer", "Electrolyzer", 10, "machine_block", "consumer", ELECTROLYZER, True),
        ("recycler", "Recycler", 11, "machine_block", "consumer", ELEC7, True),
        ("advanced_machine_block", "Advanced Machine Block", 12, None, None, None, False),
        ("induction_furnace", "Induction Furnace", 13, "advanced_machine_block", "consumer", INDUCTION, True),
        ("mass_fabricator", "Mass Fabricator", 14, "advanced_machine_block", "consumer", MATTER, True),
        ("terraformer", "Terraformer", 15, "advanced_machine_block", "consumer", None, True),
    ]
    for name, title, meta, drops, energy, slots, works in machines:
        machine(name, title, "block_machine", front(meta), 2.0, drops=drops, energy=energy,
                gui=screen(title, slots) if slots else None, active=works)

    tiles = [
        ("teleporter", "Teleporter", 0, "advanced_machine_block", "consumer", None, True),
        ("tesla_coil", "Tesla Coil", 1, "machine_block", "consumer", None, False),
        ("crop_matron", "Crop-Matron", 2, "machine_block", "consumer", CROP, False),
    ]
    for name, title, meta, drops, energy, slots, works in tiles:
        machine(name, title, "block_machine2", front(meta), 2.0, drops=drops, energy=energy,
                gui=screen(title, slots) if slots else None, active=works)

    generators = [
        ("generator", "Generator", 0, None, GEN),
        ("geothermal_generator", "Geothermal Generator", 1, "generator", GEN),
        ("water_mill", "Water Mill", 2, None, WATER),
        ("solar_panel", "Solar Panel", 3, "generator", SOLAR),
        ("wind_mill", "Wind Mill", 4, "generator", SOLAR),
        ("nuclear_reactor", "Nuclear Reactor", 5, "generator", None),  # its grid depends on the size: no GUI yet
    ]
    for name, title, meta, drops, slots in generators:
        machine(name, title, "block_generator", front(meta), 3.0, drops=drops, energy="producer",
                gui=screen(title, slots) if slots else None, active=True)

    # What its geiger counter ticks, for the clients (`TileEntityNuclearReactor.output`).
    geiger = {"type": "enum", "values": ["off", "low", "med", "high"]}
    merge(DATA / "horizon/block/nuclear_reactor.json",
          lambda d: (d["state_properties"].update(geiger=geiger), d["default_state"].update(geiger="off")))

    storage = [
        ("batbox", "BatBox", 0, None, "consumer", STORE),
        ("mfe", "MFE", 1, "machine_block", "consumer", STORE),
        ("mfsu", "MFSU", 2, "machine_block", "consumer", STORE),
        ("lv_transformer", "LV-Transformer", 3, None, "conductor", None),
        ("mv_transformer", "MV-Transformer", 4, "machine_block", "conductor", None),
        ("hv_transformer", "HV-Transformer", 5, "machine_block", "conductor", None),
    ]
    for name, title, meta, drops, energy, slots in storage:
        machine(name, title, "block_electric", front(meta), 1.5, drops=drops, energy=energy, facing="all",
                gui=screen(title, slots) if slots else None, active=True)

    # BlockPersonal: unbreakable (its Java sets no hardness, only resistance 6000000), drops itself.
    personal = [
        ("personal_safe", "Personal Safe", 0, SAFE, (176, 222)),
        ("trade_o_mat", "Trade-O-Mat", 1, TRADE, (176, 166)),
        ("energy_o_mat", "Energy-O-Mat", 2, ENERGY_OMAT, (176, 166)),
    ]
    for name, title, meta, slots, size in personal:
        box = (1, 0, 1, 15, 16, 15) if name == "personal_safe" else FULL
        machine(name, title, "block_personal", front(meta), -1.0, resistance=6000000.0,
                gui=screen(title, slots, size), box=box,
                facing="all" if name == "energy_o_mat" else "horizontal")  # A wrench turns it to any side.
        if box != FULL:
            merge(DATA / f"horizon/block/{name}.json", lambda d, b=box: d.update(shapes={"default": [[v / 16 for v in b]]}))

    machine("reactor_chamber", "Reactor Chamber", "block_0", REACTOR, 2.0, facing="none", energy="conductor")


if __name__ == "__main__":
    main()
