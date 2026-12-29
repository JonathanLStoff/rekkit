"""Every id of the mod and its English name, from the original's en_US.lang. All generators and the glue use these ids.

BLOCKS and ITEMS map id -> name; KEY maps the original's lang key -> id. A block's item has the block's id.
"""

_BLOCKS = {
    "cube": {"brick.infernal": "infernal_brick", "brick.sandy": "sandy_brick", "concrete.block": "concrete_block",
             "crushed.obsidian": "crushed_obsidian", "steel.block": "steel_block"},
    "ore": {"saltpeter": "saltpeter_ore", "sulfur": "sulfur_ore"},
    "post": {"wood": "wooden_post", "stone": "stone_post", "metal": "metal_post"},
    "wall": {}, "detector": {}, "machine": {}, "signal": {}, "track": {},
}
_COLOURS = ["black", "red", "green", "brown", "blue", "purple", "cyan", "light.gray", "gray", "pink", "lime", "yellow",
            "light.blue", "magenta", "orange", "white"]
_NAMES = """
cube.brick.infernal=Infernal Brick;cube.brick.sandy=Sandy Brick;cube.concrete.block=Block of Concrete
cube.crushed.obsidian=Crushed Obsidian;cube.steel.block=Block of Steel;ore.saltpeter=Saltpeter Ore;ore.sulfur=Sulfur Ore
post.wood=Wooden Post;post.stone=Stone Post;post.metal=Metal Post
wall.concrete=Concrete Wall;wall.ice=Ice Wall;wall.infernal=Infernal Brick Wall
wall.obsidian=Obsidian Wall;wall.sandstone.chiseled=Chiseled Sandstone Wall
wall.sandstone.smooth=Smooth Sandstone Wall;wall.sandy=Sandy Brick Wall;wall.snow=Snow Wall
wall.stone.brick.chiseled=Chiseled Stone Brick Wall;wall.stone.brick.cracked=Cracked Stone Brick Wall
wall.stone.brick.mossy=Mossy Stone Brick Wall
detector.advanced=Detector - Advanced;detector.age=Detector - Age;detector.animal=Detector - Animal
detector.any=Detector - Any;detector.empty=Detector - Empty;detector.energy=Detector - Energy
detector.explosive=Detector - Explosive;detector.item=Detector - Item;detector.locomotive=Detector - Locomotive
detector.mob=Detector - Mob;detector.player=Detector - Player;detector.powered=Detector - Powered
detector.sheep=Detector - Sheep;detector.tank=Detector - Tank;detector.train=Detector - Train
detector.villager=Detector - Villager
machine.alpha.blast.furnace=Blast Furnace Brick;machine.alpha.coke.oven=Coke Oven Brick
machine.alpha.feed.station=Feed Station;machine.alpha.personal.anchor=Personal Anchor
machine.alpha.rock.crusher=Rock Crusher;machine.alpha.rolling.machine=Rolling Machine
machine.alpha.steam.oven=Steam Oven;machine.alpha.tank.water=Water Tank Siding
machine.alpha.turbine=Steam Turbine Housing;machine.alpha.world.anchor=World Anchor
machine.beta.anchor.sentinel=Anchor Sentinel;machine.beta.boiler.firebox.liquid=Liquid Fueled Firebox
machine.beta.boiler.firebox.solid=Solid Fueled Firebox;machine.beta.boiler.tank.pressure.high=High Pressure Boiler
machine.beta.boiler.tank.pressure.low=Low Pressure Boiler;machine.beta.engine.steam.high=Industrial Steam Engine
machine.beta.engine.steam.hobby=Hobbyist's Steam Engine;machine.beta.engine.steam.low=Commercial Steam Engine
machine.beta.tank.iron.gauge=Iron Tank Gauge;machine.beta.tank.iron.valve=Iron Tank Valve
machine.beta.tank.iron.wall=Iron Tank Wall;machine.gamma.dispenser.cart=Cart Dispenser
machine.gamma.dispenser.train=Train Dispenser;machine.gamma.loader.energy=Energy Loader
machine.gamma.loader.item.advanced=Adv. Item Loader;machine.gamma.loader.item=Item Loader
machine.gamma.loader.liquid=Liquid Loader;machine.gamma.unloader.energy=Energy Unloader
machine.gamma.unloader.item.advanced=Adv. Item Unloader;machine.gamma.unloader.item=Item Unloader
machine.gamma.unloader.liquid=Liquid Unloader
signal.block.signal.dual=Dual-Head Block Signal;signal.block.signal=Block Signal
signal.box.block.relay=Signal Block Relay Box;signal.box.capacitor=Signal Capacitor Box
signal.box.controller=Signal Controller Box;signal.box.receiver=Signal Receiver Box;signal.distant=Distant Signal
signal.distant.dual=Dual-Head Distant Signal;signal.switch.lever=Switch Lever;signal.switch.motor=Switch Motor
track.boarding=Boarding Track;track.boarding.train=Train Boarding Track;track.buffer.stop=Buffer Stop Track
track.control=Control Track;track.coupler=Coupler Track;track.decoupler=Decoupler Track
track.detector.direction=Directional Detector Track;track.disembarking=Disembarking Track
track.disposal=Disposal Track;track.elevator=Elevator Track;track.embarking=Embarking Track;track.gated=Gated Track
track.gated.oneway=Gated One-Way Track;track.holding=Holding Track;track.holding.train=Train Holding Track
track.junction=Junction Track;track.launcher=Launcher Track;track.limiter=Limiter Track;track.lockdown=Lockdown Track
track.lockdown.train=Train Lockdown Track;track.locomotive=Locomotive Track;track.oneway=One-Way Track
track.priming=Priming Track;track.reinforced=Reinforced Track;track.reinforced.boost=Reinforced Booster Track
track.reinforced.junction=Reinforced Junction Track;track.reinforced.switch=Reinforced Switch Track
track.reinforced.wye=Reinforced Wye Track;track.slow=Wooden Track;track.slow.boost=Wooden Booster Track
track.slow.junction=Wooden Junction Track;track.slow.switch=Wooden Switch Track;track.slow.wye=Wooden Wye Track
track.speed=H.S. Track;track.speed.boost=H.S. Booster Track;track.speed.switch=H.S. Switch Track
track.speed.transition=H.S. Transition Track;track.speed.wye=H.S. Wye Track;track.suspended=Suspended Track
track.switch=Switch Track;track.whistle=Whistle Track;track.wye=Wye Track
"""
_ITEMS = """
armor.goggles=Trackman's Goggles=goggles;armor.overalls=Engineer's Overalls=overalls
armor.steel.helmet=Steel Helmet=steel_helmet;armor.steel.plate=Steel Chestplate=steel_chestplate
armor.steel.legs=Steel Leggings=steel_leggings;armor.steel.boots=Steel Boots=steel_boots
cart.anchor=Anchor Cart=anchor_cart;cart.anchor.personal=Personal Anchor Cart=personal_anchor_cart
cart.batbox=Batbox Cart=batbox_cart;cart.mfe=MFE Cart=mfe_cart;cart.mfsu=MFSU Cart=mfsu_cart
cart.bore=Tunnel Bore=tunnel_bore;cart.gift=Gift Cart=gift_cart;cart.loco.steam=Steam Locomotive=steam_locomotive
cart.pumpkin=Pumpkin Cart=pumpkin_cart;cart.tank=Tank Cart=tank_cart
cart.track.relayer=Track Relayer Cart=track_relayer_cart;cart.undercutter=Undercutter Cart=undercutter_cart
cart.work=Work Cart=work_cart
dust.charcoal=Charcoal Dust=charcoal_dust;dust.obsidian=Obsidian Dust=obsidian_dust;dust.saltpeter=Saltpeter=saltpeter
dust.sulfur=Sulfur=sulfur;fuel.coke=Coal Coke=coal_coke
liquid.creosote.bottle=Creosote Bottle=creosote_bottle;liquid.creosote.bucket=Creosote Bucket=creosote_bucket
nugget.steel=Steel Nugget=steel_nugget
part.circuit.controller=Controller Circuit=controller_circuit;part.circuit.receiver=Receiver Circuit=receiver_circuit
part.circuit.signal=Signal Circuit=signal_circuit;part.gear.gold.plate=Gold-Plate Gear=gold_plate_gear
part.gear.iron=Iron Gear=iron_gear;part.gear.steel=Steel Gear=steel_gear;part.ingot.steel=Steel Ingot=steel_ingot
part.plate.iron=Iron Plate=iron_plate;part.plate.steel=Steel Plate=steel_plate;part.plate.tin=Tin Plate=tin_plate
part.rail.advanced=Advanced Rail=advanced_rail;part.rail.reinforced=Reinforced Rail=reinforced_rail
part.rail.speed=H.S. Rail=speed_rail;part.rail.standard=Standard Rail=standard_rail;part.rail.wood=Wooden Rail=wooden_rail
part.railbed.stone=Stone Railbed=stone_railbed;part.railbed.wood=Wooden Railbed=wooden_railbed;part.rebar=Rebar=rebar
part.signal.lamp=Signal Lamp=signal_lamp;part.tie.stone=Stone Tie=stone_tie;part.tie.wood=Wooden Tie=wooden_tie
part.turbine.blade=Turbine Blade=turbine_blade;part.turbine.disk=Turbine Disk=turbine_disk
part.turbine.rotor=Turbine Rotor=turbine_rotor
tool.bore.head.diamond=Diamond Bore Head=diamond_bore_head;tool.bore.head.iron=Iron Bore Head=iron_bore_head
tool.bore.head.steel=Steel Bore Head=steel_bore_head;tool.crowbar=Crowbar=crowbar
tool.magnifying.glass=Magnifying Glass=magnifying_glass;tool.signal.tuner=Signal Tuner=signal_tuner
tool.steel.axe=Steel Axe=steel_axe;tool.steel.hoe=Steel Hoe=steel_hoe;tool.steel.pickaxe=Steel Pickaxe=steel_pickaxe
tool.steel.shovel=Steel Shovel=steel_shovel;tool.steel.sword=Steel Sword=steel_sword
tool.surveyor=Signal Block Surveyor=signal_surveyor;tool.whistle.tuner=Whistle Tuner=whistle_tuner
"""


def _id(key):
    kind, _, rest = key.partition(".")
    if rest in _BLOCKS[kind]:
        return _BLOCKS[kind][rest]
    if kind == "machine":
        return rest.split(".", 1)[1].replace(".", "_")
    if kind == "signal":
        return "signal_" + rest.replace(".", "_") if rest.startswith(("box", "distant")) else rest.replace(".", "_")
    return rest.replace(".", "_") + "_" + kind if kind in ("wall", "track") else kind + "_" + rest.replace(".", "_")


KEY, BLOCKS, ITEMS = {}, {}, {}
for _one in _NAMES.replace("\n", ";").strip(";").split(";"):
    _key, _name = _one.split("=")
    KEY[_key] = _id(_key)
    BLOCKS[KEY[_key]] = _name
for _colour in _COLOURS:
    _key = f"post.metal.{_colour}"
    KEY[_key] = _colour.replace(".", "_") + "_metal_post"
    BLOCKS[KEY[_key]] = _colour.replace(".", " ").title() + " Metal Post"
for _one in _ITEMS.replace("\n", ";").strip(";").split(";"):
    _key, _name, _item = _one.split("=")
    KEY[_key] = _item
    ITEMS[_item] = _name

if __name__ == "__main__":
    print(len(BLOCKS), "blocks:", *BLOCKS)
    print(len(ITEMS), "items:", *ITEMS)
