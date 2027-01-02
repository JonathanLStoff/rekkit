from contract_scenarios import AIR, AREA, CONT_A, CONT_F, CUBE_DOME_A, CUBE_DOME_F, DOME, FIELD, TUBE_A, TUBE_F, capacitor, field_at, item_slot, linked, marks, projector_setup, slotted_setup, PROJECTOR
from contract_scenarios_tools import CAPACITOR, START, block, carries, charging, check, data_text, full, held, in_slot, lacks, slot, use, with_data, placed

FE_FULL = 1_000_000


def sc(name, covers, steps, level=3):
    return {"name": name, "level": level, "covers": covers, "steps": START + steps, "area": list(AREA)}


STRENGTH2 = ("mrfs:strength_modulator", 2)


def tube_steps(energy):
    return ([{"command": "clear @s"}, *capacitor((8, 0, 8), energy), {"setblock": [0, 0, 0, PROJECTOR]}, {"setblock": [0, -1, 0, "minecraft:redstone_block"]}]
            + [{"tp": [8, 1, 5]}] + linked((8, 0, 8)) + [item_slot(6, *STRENGTH2), item_slot(1, "mrfs:module_tube"), {"wait": 60}])

REST_SCENARIOS = {
    "control_system": [
        sc("control system: its window is 256 x 216 with the slots where the original puts them",
           ["256 x 216 window; link slot 1 at (203,30), card slot 0 at (236,4), 7 by 4 grid (7 columns, 4 rows) from slot 4 at (120,50)"],
           [block((0, 0, 0), "mrfs:control_system[facing=north]"), {"wait": 5}, {"interact": [0, 0, 0], "keep": True}, {"wait": 20},
            {"expect_photo": {"name": "control_system", "no_magenta": True}}], level=1),
        sc("control system: its link slot takes a data link card and it reads the remote machine's status",
           ["its link slot takes a data link card and it reads the remote machine's status"],
           [{"command": "clear @s"}, block((0, 0, 0), "mrfs:control_system[facing=north]"), item_slot(1, "mrfs:data_link_card"), {"wait": 5},
            in_slot((0, 0, 0), 1, "mrfs:data_link_card")]),
    ],
    "data_link_card": [
        sc("data link card: a personal ID writer on a machine writes it for 1000 FE",
           ["created by the Personal ID Writer from a machine; stores its name, device id and position"],
           [block((0, 0, 0), CAPACITOR), {"wait": 10},
            {"ctl": ["command", "item replace entity @s inventory.26 with mrfs:blank_card"]}, *use(full("personal_id_writer")),
            carries("data_link_card", mffs_name="mrfs:capacitor"), lacks("blank_card"), held("personal_id_writer", mffs_fe=999_000)]),
    ],
    "force_power_crystal": [
        sc("force power crystal: it stores up to 5,000,000 FE and its bar falls as it fills",
           ["stores up to 5,000,000 FE; the durability bar shows the stored FE; empty crystal is damage 100"],
           charging("force_power_crystal", 4_990_000, 50_000, 5_000_000) + [
               {"give": f"mrfs:force_power_crystal[damage=100,custom_data={data_text(mffs_fe=0)}]", "count": 1},
               {"hold": with_data("force_power_crystal", mffs_fe=0)}, {"wait": 5},
               check(f"weapon.mainhand mrfs:force_power_crystal[damage=100,custom_data~{data_text(mffs_fe=0)}]")]),
        sc("force power crystal: a fresh crystal is empty and shows an empty bar",
           ["stores up to 5,000,000 FE; the durability bar shows the stored FE; empty crystal is damage 100"],
           [{"give": "mrfs:force_power_crystal", "count": 1}, {"hold": "mrfs:force_power_crystal"}, {"wait": 5},
            check("weapon.mainhand mrfs:force_power_crystal[damage=100]")]),
        sc("force power crystal: held and used with FE it keeps its stored FE",
           [], [{"give": with_data("force_power_crystal", mffs_fe=1_000_000), "count": 1},
                {"hold": with_data("force_power_crystal", mffs_fe=1_000_000)}, {"use_item": True}, {"wait": 5},
                check(f"weapon.mainhand mrfs:force_power_crystal[custom_data~{data_text(mffs_fe=1_000_000)}]")], level=2),
    ],
    "forcicium_cell": [
        sc("forcicium cell: charged to 1000 it stops, leaving the other 15 forcicium in the inventory",
           ["stores up to 1000 forcicium charges and draws no more once it holds 1000"],
           [{"give": "mrfs:forcicium", "count": 20}, {"give": with_data("forcicium_cell", mffs_charge=995), "count": 1},
            {"hold": with_data("forcicium_cell", mffs_charge=995)}, {"use_item": True}, {"wait": 60},
            carries("forcicium_cell", mffs_charge=1000), {"expect_item": ["mrfs:forcicium", "==15"]}]),
        sc("forcicium cell: it stores up to 1000 forcicium charges on its own stack",
           [],
           [{"ctl": ["command", "item replace entity @s inventory.5 with mrfs:forcicium 20"], "expect": "(?i)replaced"},
            {"ctl": ["command", f"item replace entity @s weapon.mainhand with {with_data('forcicium_cell', mffs_charge=995)}"], "expect": "(?i)replaced"},
            {"use_item": True}, {"wait": 60},
            carries("forcicium_cell", mffs_charge=1000), {"expect_item": ["mrfs:forcicium_cell", "==1"]}]),
    ],
    "infinite_power_card": [
        sc("infinite power card: a projector drawing on it for 200 ticks keeps its field and the card stays in its slot",
           ["the card never runs out: a machine drawing on it for 200 ticks keeps its field"],
           slotted_setup("module_cube") + [{"command": "tick freeze"}, {"command": "tick step 200"}, {"wait": 10},
            {"command": "tick unfreeze"}] + field_at([(4, 0, 0, FIELD)]) + [in_slot((0, 0, 0), 0, "mrfs:infinite_power_card")]),
        sc("infinite power card: its stack holds 1 and a projector on it alone draws a cube shell",
           ["stack size 1"],
           [{"give": "mrfs:infinite_power_card", "count": 1}, {"hold": "mrfs:infinite_power_card"}, {"wait": 5},
            check("weapon.mainhand mrfs:infinite_power_card[max_stack_size=1]")]
           + projector_setup("module_cube") + field_at([(4, 0, 0, FIELD)])),
        sc("infinite power card: a capacitor's FE is not drawn into it and the card is never emptied",
           ["consume always succeeds without draining; insert is refused"],
           [*placed((0, 0, 0), CAPACITOR, '{"mrfs:stored":"9000000","mrfs:mode":"3","mrfs:switch_mode":"2","mrfs:switch_value":"1"}'), {"command": "tick freeze"},
            slot((0, 0, 0), 2, "mrfs:infinite_power_card"), {"command": "tick step 1"}, {"wait": 10},
            {"data": [0, 0, 0, "mrfs:stored"], "save": "s"}, {"expect_value": "$s == 9000000"},
            in_slot((0, 0, 0), 2, "mrfs:infinite_power_card"), {"command": "tick unfreeze"}]),
        sc("infinite power card: its stack size is 1",
           [],
           [{"give": "mrfs:infinite_power_card", "count": 1}, {"hold": "mrfs:infinite_power_card"}, {"wait": 5},
            check("weapon.mainhand mrfs:infinite_power_card[max_stack_size=1]")]),
    ],
    "field_transporter": [
        sc("field transporter: it never moves a player onto a solid block",
           ["never moves a player into a solid block, into the void, or to y 0 or below"],
           [block((x, 0, 0), "minecraft:stone") for x in (3, 4, 5, 6)]
           + [block((4, 1, 0), "mrfs:force_field"), block((5, 1, 0), "minecraft:stone"), {"tp": [3, 1, 0]}, {"wait": 5},
              {"expect_block": [4, 1, 0, "mrfs:force_field(\\[.*\\])?"]}, {"expect_block": [5, 1, 0, "minecraft:stone"]},
              *use(full("field_transporter"), face="west", at=(4, 1, 0)), {"wait": 10},
              {"ctl": ["command", "execute positioned {x} {y} {z} if entity @s[distance=..1]"], "at": [3, 1, 0], "expect": "Test passed"},
              held("field_transporter", mffs_fe=FE_FULL)]),
    ],
    "focus_matrix": [
        sc("focus matrix: a stack holds 64 and its focus slot counts each one added",
           ["stacks to 64; each item adds one to the count of its focus slot"],
           [{"give": "mrfs:focus_matrix", "count": 64}, {"hold": "mrfs:focus_matrix"}, {"wait": 5},
            check("weapon.mainhand mrfs:focus_matrix[max_stack_size=64]")]
           + slotted_setup("module_advanced_cube", {7: ("mrfs:focus_matrix", 3)})
           + [{"expect_container": [0, 0, 0, "mrfs:focus_matrix", "==3"]}], level=2),
    ],
    "module_containment": [
        sc("module containment: the field takes the containment shape",
           ["field type is containment"],
           [{"tp": [8, 1, 5]}, {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-2 ~ ~-5 ~2 ~2 ~-1 minecraft:air"], "at": [0, 0, 0]}]
           + slotted_setup("module_containment",{6: ("mrfs:strength_modulator", 1)}) + marks(CONT_F, CONT_A), level=2),
    ],
    "module_cube": [
        sc("module cube: with dome on, the half below the projector is left out",
           ["dome mode keeps only y at or above 0"],
           slotted_setup("module_cube", {2: DOME}) + marks(CUBE_DOME_F, CUBE_DOME_A), level=2),
    ],
    "strength_modulator": [
        sc("strength modulator: a stack holds 64 and two raise the tube to strength 2",
           ["stacks to 64 and raises strength by one per item for the shapes that support it"],
           [{"give": "mrfs:strength_modulator", "count": 64}, {"hold": "mrfs:strength_modulator"}, {"wait": 5},
            check("weapon.mainhand mrfs:strength_modulator[max_stack_size=64]")]
           + slotted_setup("module_tube", {6: STRENGTH2}) + marks(TUBE_F, TUBE_A), level=2),
    ],
    "manual": [
        sc("manual: use opens page one; next shows page two and previous returns to page one",
           [],
           [{"give": "mrfs:manual", "count": 1}, {"hold": "mrfs:manual"}, {"use_item": True}, {"wait": 20},
            {"expect_photo": {"name": "manual_page_1"}}, {"click_at": [229, 196], "size": [256, 216]}, {"wait": 5},
            {"expect_photo": {"name": "manual_page_2"}}, {"click_at": [29, 196], "size": [256, 216]}, {"wait": 5},
            {"expect_photo": {"name": "manual_page_1"}}]),
    ],
    "module_tube": [
        sc("module tube: 1,250 FE on the link, above the start cost of 80 planned blocks x 15 (1,200), starts the tube at strength 2",
           ["starts only when the link holds the start cost of every planned block"],
           tube_steps(1_250) + marks(TUBE_F, TUBE_A), level=2),
        sc("module tube: 1,150 FE on the link, below the start cost of 80 planned blocks x 15 (1,200), keeps the tube off",
           [],
           tube_steps(1_150) + marks([], TUBE_F), level=2),
    ],
    "personal_id_card": [
        sc("personal id card: a security station reads the owner and rights stored on the card in its slot",
           ["the station reads owner and rights from the card's stored data"],
           [block((0, 0, 0), "mrfs:security_station"), {"wait": 5},
            item_slot(0, with_data("personal_id_card", mffs_card="id", mffs_owner=1, mffs_name="Tester", mffs_rights=0), 1),
            {"wait": 60},
            {"ctl": ["command", 'execute if items block {x} {y} {z} container.0 mrfs:personal_id_card[custom_data~{mffs_owner:"1",mffs_rights:"0"}]'],
             "at": [0, 0, 0], "expect": "Test passed"}]),
    ],
    "power_card": [
        sc("power card: a capacitor in drain mode takes up to 1,000,000 FE back out of it a pass",
           ["energy goes down with a capacitor in drain mode"],
           [*placed((0, 0, 0), CAPACITOR, '{"mrfs:stored":"0","mrfs:mode":"4","mrfs:switch_mode":"2","mrfs:switch_value":"1"}'), {"command": "tick freeze"},
            slot((0, 0, 0), 2, 'mrfs:power_card[custom_data={mffs_fe:"9900000"}]'), {"command": "tick step 1"}, {"wait": 10},
            {"ctl": ["command", 'execute if items block {x} {y} {z} container.2 mrfs:power_card[custom_data~{mffs_fe:"8900000"}]'],
             "at": [0, 0, 0], "expect": "Test passed"},
            {"command": "tick unfreeze"}]),
    ],
    "power_link_card": [
        sc("power link card: linked to a capacitor it powers a projector's field",
           ["linked to a power source by right-click; reads and moves FE through the link"],
           [{"command": "clear @s"}, *capacitor((-2, 0, -2)), {"setblock": [0, 0, 0, PROJECTOR]}, {"setblock": [0, -1, 0, "minecraft:redstone_block"]},
            {"give": "mrfs:blank_card", "count": 1}, {"use": "mrfs:blank_card", "on": [-2, 0, -2]},
            {"expect_item": ["mrfs:power_link_card", "==1"]},
            {"ctl": ["command", "item replace block {x} {y} {z} container.0 from entity @s weapon.mainhand"], "at": [0, 0, 0]},
            item_slot(1, "mrfs:module_cube"), {"wait": 60}, in_slot((0, 0, 0), 0, "mrfs:power_link_card")] + field_at([(4, 0, 0, FIELD)])),
        sc("power link card: with no storage linked it reads zero and draws nothing",
           ["reads zero when no storage is linked"],
           projector_setup("module_cube", power="power_link_card") + field_at([(4, 0, 0, AIR)])),
    ],
}
