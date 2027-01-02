from contract_scenarios import AREA
from contract_scenarios_tools import START, with_data

REGION = [0.36, 0.78, 0.62, 0.86]


def sc(name, covers, steps, level=3):
    return {"name": name, "level": level, "covers": covers, "steps": START + steps, "area": list(AREA)}


def hover(item, photo=None, expect=None, min_changed=300):
    steps = [
        {"command": f"item replace entity @s hotbar.0 with {item}"}, {"wait": 5},
        {"ctl": ["open-inventory"]}, {"wait": 5},
        {"ctl": ["scroll-at", "141", "187", "1"]}, {"wait": 5},
    ]
    if photo:
        steps.append({"photo": photo})
    if expect:
        steps.append({"expect_photo": {"name": expect[0], "diff_from": expect[1], "region": REGION, "min_changed": min_changed}})
    return steps + [{"ctl": ["close"]}, {"wait": 5}]


def baseline(paper):
    return [{"command": f'item replace entity @s hotbar.0 with minecraft:paper[item_name="{paper}"]'}] + hover_paper(paper)


def hover_paper(paper):
    return [{"wait": 5}, {"ctl": ["open-inventory"]}, {"wait": 5}, {"ctl": ["scroll-at", "141", "187", "1"]}, {"wait": 5},
            {"photo": "name_only"}, {"ctl": ["close"]}, {"wait": 5}]


CELL_LOW = with_data("forcicium_cell", mffs_charge=500)
CELL_FULL = with_data("forcicium_cell", mffs_charge=1000)
POWER_LOW = with_data("power_card", mffs_fe=250000)
POWER_HIGH = with_data("power_card", mffs_fe=750000)
ID_TESTER = with_data("personal_id_card", mffs_card="id", mffs_owner=1, mffs_name="Tester", mffs_rights=0)
ID_EDIT = with_data("personal_id_card", mffs_card="id", mffs_owner=1, mffs_name="Tester", mffs_rights=2)

TOOLTIP_SCENARIOS = {
    "forcicium_cell": [
        sc("forcicium cell tooltip reads its stored amount out of 1000, paper of the same name does not",
           ["tooltip '<n> / 1000 Forcicum'"],
           baseline("Forcicium Cell") + hover(CELL_LOW, "cell_500", ("cell_500_lines", "name_only"))
           + hover(CELL_FULL, "cell_1000", ("cell_1000_lines", "cell_500"), min_changed=40)),
    ],
    "infinite_power_card": [
        sc("infinite power card tooltip reports 10,000,000 FE available and maximum, paper of the same name does not",
           ["tooltip reports 10,000,000 FE available and maximum"],
           baseline("Infinite Power Card") + hover("mrfs:infinite_power_card", "infinite",("infinite_lines", "name_only"))),
    ],
    "personal_id_card": [
        sc("personal id card tooltip shows the owner name and rights, a card with other rights reads differently",
           ["owner name and rights are shown in its tooltip"],
           baseline("Personal ID Card") + hover(ID_TESTER, "id_none", ("id_lines", "name_only"), min_changed=600)
           + hover(ID_EDIT, "id_edit", ("id_edit_lines", "id_none"), min_changed=300)),
    ],
    "power_card": [
        sc("power card tooltip shows stored FE / maximum, a higher stored amount reads differently",
           ["tooltip shows 'FE / maximum'"],
           baseline("Power Card") + hover(POWER_LOW, "power_low", ("power_low_lines", "name_only"))
           + hover(POWER_HIGH, "power_high", ("power_high_lines", "power_low"), min_changed=40)),
    ],
}
