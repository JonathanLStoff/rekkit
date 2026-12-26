"""Facts the other modules leave open: the upgrades, the Crop-Matron's sides and buffer, the cropnalyzer's screen, the toolbox, the
mining laser's power and what a dead fuel cell leaves."""

from gen_steps import POWER, became, check, items, put, read, saved, sees, test, wait
from scenario_text import attr, item
from scenarios.reactor_parts import REACTOR, part, parts
from scenarios.upgrades import MACERATOR, macerator


def slot_has(slot, name):
    """The block's data shows `name` in this slot, whichever is written first."""
    return rf'Slot: ?{slot}b[^{{}}]*{name}|{name}[^{{}}]*Slot: ?{slot}b'


def analyzer(name, level, covers, scan, cost, after):
    """The seed, a full battery and the cropnalyzer; the seed goes in last, by shift-click, as its place in the menu is the first."""
    seed = f"{item('unknown_seeds')}[custom_data={{growth:7,gain:6,resistance:5,scan:{scan}}}]"
    battery = item("energy_crystal", 100000)
    return test(name, level, covers, {"give": item("cropnalyzer"), "count": 1}, {"hold": item("cropnalyzer")},
                {"give": battery, "count": 1}, {"give": seed, "count": 1}, {"use_item": 0.2}, wait(5),
                {"click_slot": 1, "shift": True}, wait(2), {"click_slot": 2, "shift": True}, wait(5),
                {"expect_slot": [301, ".*unknown_seeds", "==1"]}, {"key": "escape", "seconds": 0.1}, wait(5),
                {"ctl": ["inventory"], "expect": rf"charge\D+{100000 - cost}\b"}, {"ctl": ["inventory"], "expect": rf"scan\D+{after}\b"})


def shot(mode, index, damage):
    """An iron golem two blocks ahead loses this much health to one shot."""
    laser = f"{item('mining_laser')}[custom_data={{charge:200000,laserSetting:{index}}}]"
    golem = {"entity": "@e[type=iron_golem,limit=1,sort=nearest]", "path": "Health"}
    return test(f"the mining laser's {mode} shot hits for {damage} (not shown: the other modes' power)", 3,
                attr("mining_laser", "beam power"), {"summon": "minecraft:iron_golem", "at": [0, 0, 2], "nbt": "{NoAI:1b}"},
                {"give": laser, "count": 1}, {"hold": laser}, {"look": [0, 10]}, {"data": golem, "save": "h0"}, {"use_item": 0.1}, wait(20),
                {"data": golem, "save": "h1"}, check(f"abs($h0 - $h1 - {damage}) <= 1"), area=[3, 6])


UP, DOWN, SIDE = item("hydration_cell"), item("weed_ex"), item("fertilizer")
SCENARIOS = {
    "overclocker_upgrade": [
        test("an overclocker raises the EU per tick and shortens the operation (not shown: exactly 0.7, max 32)", 2,
             attr("overclocker_upgrade", "in a machine's upgrade slot"),
             macerator(0, item("overclocker_upgrade")), macerator(2),
             read(0, 0, 0, "energy", "a0"), read(2, 0, 0, "energy", "b0"), wait(300), read(0, 0, 0, "energy", "a1"),
             read(2, 0, 0, "energy", "b1"), check("$a0 - $a1 >= ($b0 - $b1) * 1.05"),
             # The macerator's cobblestone entry gives sand (the port's table; TileEntityMacerator.java:26), not gravel.
             sees(0, 0, 0, "sand"), sees(2, 0, 0, "^(?!.*sand)"))],
    "transformer_upgrade": [
        test("a macerator with a transformer upgrade takes 128 EU packets, a bare one explodes (not shown: max 10)", 2,
             attr("transformer_upgrade", "in a machine's upgrade slot"),
             put(1, 0, 0, MACERATOR, Items=items(None, None, None, item("transformer_upgrade"))), put(0, 0, 0, "mfe[facing=east]", energy=6000),
             put(5, 0, 0, MACERATOR), put(4, 0, 0, "mfe[facing=east]", energy=6000), wait(40),
             became(1, 0, 0, item("macerator")), became(5, 0, 0, "minecraft:air"), area=[10, 4])],
    "crop_matron": [
        test("a Crop-Matron keeps at most 1000 EU and explodes on a 128 EU packet", 2, attr("crop_matron", "buffer 1000 EU"),
             put(0, 0, 0, "crop_matron", energy=5000), wait(5), read(0, 0, 0, "energy", "kept"), check("$kept <= 1000"),
             put(5, 0, 0, "crop_matron"), put(4, 0, 0, "mfe[facing=east]", energy=6000), wait(40), became(5, 0, 0, "minecraft:air"), area=[10, 4]),
        test("a Crop-Matron takes cells from above, weed-ex from below and fertilizer from the side", 4, attr("crop_matron", "UP inserts"),
             put(0, 1, 0, "crop_matron"), put(0, 2, 0, "minecraft:hopper[facing=down]", Items=items(UP)),
             put(1, 1, 0, "minecraft:hopper[facing=west]", Items=items(SIDE)),
             put(0, 0, 0, "minecraft:dropper[facing=up]", Items=items(DOWN)), put(1, 0, 0, POWER), wait(30),
             sees(0, 1, 0, slot_has(3, "hydration_cell")), sees(0, 1, 0, slot_has(6, "weed_ex")), sees(0, 1, 0, slot_has(0, "fertilizer")))],
    "cropnalyzer": [
        analyzer("the cropnalyzer scans a seed of level 1 for 90 EU (not shown: 900 at level 2)", 2,
                 attr("cropnalyzer", "scanning a seed costs"), 1, 90, 2),
        analyzer("the cropnalyzer moves a level 4 seed out for nothing", 2, attr("cropnalyzer", "a level 4 seed"), 4, 0, 4)],
    "unknown_seeds": [
        analyzer("the cropnalyzer scans seeds of level 3 to level 4 for 9000 EU", 4, attr("unknown_seeds", "the cropnalyzer scans it"), 3, 9000, 4)],
    "toolbox": [
        test("a toolbox packs a wrench but not another toolbox", 2, attr("toolbox", "it cannot go"),
             {"give": item("toolbox"), "count": 1}, {"give": item("wrench"), "count": 1}, {"hold": item("toolbox")}, {"use_item": 0.1}, wait(5),
             {"expect_item": [item("wrench"), "==0"]}, {"expect_item": [item("toolbox"), "==2"]})],
    "mining_laser": [shot("mining", 0, 5), shot("long-range", 2, 20)],
    "near_depleted_uranium_cell": [
        test("a dead quad cell leaves four near-depleted cells", 3, attr("near_depleted_uranium_cell", "stack size"),
             put(0, 0, 0, REACTOR, Items=parts(*[part(9 * (i // 3) + i % 3, "quad_uranium_cell", 9999) for i in range(12)])),
             put(0, 1, 0, POWER), wait(30), sees(0, 0, 0, r"near_depleted[^{}]*count: ?4|count: ?4[^{}]*near_depleted"))],
    "heat_capacity_reactor_plating": [
        test("a heat-capacity plating lowers the heat effects by 1 in 100 (not shown: the blast)", 2,
             attr("heat_capacity_reactor_plating", "multiplies heat effects"),
             put(0, 0, 0, REACTOR, Items=parts(part(0, "heat_capacity_reactor_plating"))), wait(25),
             sees(0, 0, 0, r"heat_effect_modifier\W+0\.99"))],
    "crop": [
        test("a crop samples its surroundings within 1024 ticks", 3, attr("crop", "humidity, nutrients and air refresh"),
             put(0, -1, 0, "minecraft:farmland[moisture=7]"),
             put(0, 0, 0, "crop", state=saved({"card": "wheat", "size": 1, "humidity": 99, "env_nutrients": 99, "air": 99})), wait(1300),
             [step for key in ("humidity", "env_nutrients", "air") for step in
              ({"ctl": ["command", "data get block {x} {y} {z} state"], "at": [0, 0, 0], "save": {"name": key, "regex": key + r'\D+(\d+)'}},
               check(f"${key} != 99"))])],
}
