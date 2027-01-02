from contract_scenarios import AREA, CONT_A, CONT_F, marks, slotted_setup
from contract_scenarios_tools import START, block, check, full, held, in_slot, slot, use, with_data

EXTRACTOR = "mrfs:extractor[facing=north]"
CONTROL = "mrfs:control_system[facing=north]"

TRANSPORT_COVER = "moves the player across at most 5 field blocks for 10,000 FE, charged once per move"
BOOSTER_COVER = "shortens the extractor work cycle by one tick per upgrade, stacks to 19"
ACTIVE_EXTRACTOR = '{"mrfs:active":"true","energy":200000}'
MANUAL_COVER = "opens the manual screen with no energy cost; six pages with wrapping next and previous buttons"
CONTAINMENT_COVER = "draws a hollow box of S+2 layers along the facing from distance D+1, lateral extent from focus"
SEC = "mrfs:security_station"
STATION_LINK = with_data("security_link_card", mffs_card="link", mffs_link="5", mffs_rights="0")
ACCESS_UCS = with_data("access_card", mffs_card="access", mffs_link="5", mffs_validity="100000", mffs_rights="128")
ACCESS_ONE = with_data("access_card", mffs_card="access", mffs_link="5", mffs_validity="1", mffs_rights="128")
ACCESS_EB = with_data("access_card", mffs_card="access", mffs_link="5", mffs_validity="100000", mffs_rights="2")
LINK_COVER = "linked to a security station; right-click sets the target's slot: control system 0, capacitor 4, defence station 1, secure storage 0, projector 12"
BLANK_COVER = "copying a card onto a blank card never destroys the blank card"
OPEN_COVER = "opens for players with Use Control System; other clicks are ignored"
CONTROL_KEEP_COVER ="keeps its link and inventory through reload_chunk"


def sc(name, covers, steps, level=3):
    return {"name": name, "level": level, "covers": covers, "steps": START + steps, "area": list(AREA)}


def at_player(x):
    return {"ctl": ["command", "execute if entity @s[x={x}.5,dx=1,y={y},dy=2,z={z}.5,dz=2]"], "at": [int(x // 1), 1, 0], "expect": "Test passed"}


def transport_floor(field_xs):
    return ([
        {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~-1 ~ ~-1 ~9 ~ ~1 minecraft:stone"]},
        {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~ ~1 ~-1 ~9 ~3 ~1 minecraft:air"]},
        {"ctl": ["command", "tp @s {x}.5 {y} {z}.5"], "at": [0, 1, 0]},
        {"command": "clear @s"},
    ]
        + [{"setblock": [x, 1, 0, "mrfs:force_field"]} for x in field_xs]
        + [{"wait": 5}])


def station_at(at=(2, 0, 0)):
    return [block(at, SEC), {"ctl": ["command", 'data merge block {x} {y} {z} {"mrfs:id":"5","mffs_owner":"\\"1\\""}'], "at": list(at), "expect": "(?i)modified"}]


def screen_is(state_regex):
    return {"ctl": ["state"], "expect": '"screen"\\s*:\\s*"' + state_regex + '"'}


CONTROL_RIGHT = sc("control system: a stranger is refused and a holder of Use Control System opens it",
    [OPEN_COVER],
    station_at() + [block((0, 0, 0), CONTROL), slot((0, 0, 0), 0, STATION_LINK + " 1"), {"wait": 5},
     {"interact": [0, 0, 0], "keep": True}, {"wait": 10}, screen_is("playing"),
     {"command": f"item replace entity @s weapon.mainhand with {ACCESS_UCS} 1"}, {"wait": 5},
     {"interact": [0, 0, 0], "keep": True}, {"wait": 10}, screen_is('(?!playing")[^"]+')])

CONTROL_LINK_SLOT = sc("control system: its link slot takes a data link card",
    [],
    [block((0, 0, 0), CONTROL), slot((0, 0, 0), 1, "mrfs:data_link_card 1"), {"wait": 5},
     in_slot((0, 0, 0), 1, "mrfs:data_link_card")])

MACHINES = [("mrfs:control_system[facing=north]", 0), ("mrfs:capacitor[facing=north]", 4),
            ("mrfs:defence_station", 1), ("mrfs:security_storage", 0), ("mrfs:projector[facing=north]", 12)]


def empty_slot(at, index, item):
    return {"ctl": ["command", f"execute unless items block {{x}} {{y}} {{z}} container.{index} {item}"], "at": list(at), "expect": "Test passed"}


def link_steps(name, index, card=None):
    steps = [{"command": "clear @s"}, block((0, 0, 0), name), {"wait": 5}]
    if card:
        steps.append({"command": f"item replace entity @s hotbar.1 with {card} 1"})
    steps += [{"command": f"item replace entity @s weapon.mainhand with {STATION_LINK} 1"},
              {"use": "mrfs:security_link_card", "on": [0, 0, 0], "face": "up", "keep": True}, {"wait": 10}]
    return steps + [in_slot((0, 0, 0), index, "mrfs:security_link_card") if card
                    else empty_slot((0, 0, 0), index, "mrfs:security_link_card")]


SECURITY_LINK_ALL = sc("security link card: right-click on each machine sets its security slot",
    [LINK_COVER],
    station_at() + [step for name, index in MACHINES for step in link_steps(name, index, ACCESS_EB)])

SECURITY_LINK_DENIED = sc("security link card: without an access card for that station, right-click leaves each machine's slot empty",
    [LINK_COVER],
    station_at() + [step for name, index in MACHINES for step in link_steps(name, index)])

BLANK_COPY = sc("blank card: a copy onto a blank card keeps the blank slot filled, and with no source the blank stays",
    [BLANK_COVER],
    [block((0, 0, 0), SEC), slot((0, 0, 0), 38, "mrfs:blank_card 1"), slot((0, 0, 0), 39, STATION_LINK + " 1"),
     {"interact": [0, 0, 0]}, {"wait": 10}, {"click_at": [72, 35], "size": [256, 216]}, {"wait": 20}, in_slot((0, 0, 0), 38, "mrfs:security_link_card"), in_slot((0, 0, 0), 39, "mrfs:security_link_card"),
     block((2, 0, 0), SEC), slot((2, 0, 0), 38, "mrfs:blank_card 1"), {"wait": 20},
     in_slot((2, 0, 0), 38, "mrfs:blank_card")])


INFINITE_STACK = sc("infinite power card: two given cards lie in two slots",
    [],
    [{"command": "clear @s"}, {"command": "give @s mrfs:infinite_power_card 2"}, {"wait": 5},
     {"hold": "mrfs:infinite_power_card"}, check("weapon.mainhand mrfs:infinite_power_card[max_stack_size=1]"),
     check("hotbar.0 mrfs:infinite_power_card"), check("hotbar.1 mrfs:infinite_power_card")])

CAP_LINK = sc("control system: a data link card to a capacitor shows its name, range and power percent",
    [],
    [block((2, 0, 0), "mrfs:capacitor[facing=north]"),
     {"ctl": ["command", 'data merge block {x} {y} {z} {"mrfs:id":"7","mrfs:stored":"500000","mrfs:capacity":"1000000"}'], "at": [2, 0, 0], "expect": "(?i)modified"},
     block((0, 0, 0), CONTROL), slot((0, 0, 0), 1, 'mrfs:data_link_card[custom_data={"mrfs:target":"7"}] 1'),
     {"wait": 30}, {"interact": [0, 0, 0], "keep": True}, {"wait": 10}, screen_is('(?!playing")[^"]+'),
     {"expect_photo": {"name": "control_linked_capacitor"}}])

STATUS_COVER = "shows the linked remote name and type, the security link state, power percent and in or out of range"


def status_scenario(name, cap_at, status):
    return sc(name, [STATUS_COVER],
        station_at((4, 0, 0)) + [block(cap_at, "mrfs:capacitor[facing=north]"),
         {"ctl": ["command", 'data merge block {x} {y} {z} {"mrfs:id":"7","mrfs:stored":"500000","mrfs:capacity":"1000000"}'], "at": list(cap_at), "expect": "(?i)modified"},
         block((0, 0, 0), CONTROL), slot((0, 0, 0), 0, STATION_LINK + " 1"),
         slot((0, 0, 0), 1, 'mrfs:data_link_card[custom_data={"mrfs:target":"7"}] 1'),
         {"ctl": ["command", 'data merge block {x} {y} {z} {"mrfs:control_mode":"1"}'], "at": [0, 0, 0], "expect": "(?i)modified"},
         {"command": f"give @s {ACCESS_UCS} 1"}, {"wait": 30},
         {"interact": [0, 0, 0], "keep": True}, {"wait": 10}, screen_is('(?!playing")[^"]+'),
         {"ctl": ["ui"], "expect": "Name: capacitor"}, {"ctl": ["ui"], "expect": f"Status: {status}"},
         {"ctl": ["ui"], "expect": "Security: linked"}, {"ctl": ["ui"], "expect": "Power left: 50 %"}])


STATUS_LINES = status_scenario("control system: its status lines show the linked capacitor's name, in range, security link state and power percent", (2, 0, 0), "In range")
STATUS_OUT = status_scenario("control system: a linked capacitor beyond its 8 block range shows out of range with the same lines", (9, 0, 0), "Out of range")

INFINITE_FILL = sc("infinite power card: an empty capacitor takes it, fills and the card stays in its slot",
    [],
    [{"command": "clear @s"}, block((0, 0, 0), "mrfs:capacitor[facing=north]"), {"command": "give @s mrfs:infinite_power_card 1"},
     {"wait": 5}, {"ctl": ["command", 'data merge block {x} {y} {z} {"mrfs:mode":"4","mrfs:switch_mode":"2","mrfs:switch_value":"1"}'], "at": [0, 0, 0], "expect": "(?i)modified"},
     slot((0, 0, 0), 2, "mrfs:infinite_power_card 1"), {"wait": 60},
     {"data": [0, 0, 0, "mrfs:stored"], "save": "stored"}, {"expect_value": "$stored > 0"},
     in_slot((0, 0, 0), 2, "mrfs:infinite_power_card")])

ACCESS_EXPIRE = sc("access card: a card with one minute left becomes a blank card in its own slot and the other stacks stay",
    [],
    [{"command": "clear @s"}, {"command": f"give @s {ACCESS_ONE} 1"}, {"command": "give @s mrfs:forcicium 3"},
     {"wait": 5}, {"hold": "mrfs:access_card"}, {"wait": 1300},
     check("weapon.mainhand mrfs:blank_card"), check("hotbar.* mrfs:forcicium")])


CARD_SCENARIOS = {
    "field_transporter": [
        sc("field transporter: moves the player over five field blocks to solid ground for 10,000 FE",
           [TRANSPORT_COVER],
           transport_floor([1, 2, 3, 4, 5]) + use(full("field_transporter", 1_000_000), face="west", at=(1, 1, 0))
           + [{"wait": 5}, at_player(5.5), held("field_transporter", mffs_fe=990_000)]),
        sc("field transporter: six field blocks are too far and nothing is charged",
           [TRANSPORT_COVER],
           transport_floor([1, 2, 3, 4, 5, 6]) + use(full("field_transporter", 1_000_000), face="west", at=(1, 1, 0))
           + [{"wait": 5}, at_player(-0.5), held("field_transporter", mffs_fe=1_000_000)]),
    ],
    "extractor_booster_upgrade": [
        sc("extractor booster upgrade: a stack holds 19",
           ["stacks to 19", BOOSTER_COVER],
           [{"give": "mrfs:extractor_booster_upgrade", "count": 1}, {"hold": "mrfs:extractor_booster_upgrade"},
            check("weapon.mainhand mrfs:extractor_booster_upgrade[max_stack_size=19]")]),
    ],
    "manual": [
        sc("manual: opens with no energy and previous on page one wraps to page six",
           [MANUAL_COVER],
           [{"give": "mrfs:manual", "count": 1}, {"hold": "mrfs:manual"}, {"use_item": True}, {"wait": 20},
            {"expect_photo": {"name": "manual_page_1"}}, {"click_at": [29, 196], "size": [256, 216]}, {"wait": 5},
            {"expect_photo": {"name": "manual_page_6"}}, {"click_at": [229, 196], "size": [256, 216]}, {"wait": 5},
            {"expect_photo": {"name": "manual_page_1"}}]),
    ],
    "module_containment": [
        {"name": "containment module: a hollow box of S+2 layers from distance D+1 with lateral reach of the focus count",
         "level": 2, "for": ["module_containment"], "covers": [CONTAINMENT_COVER],
         "steps": [{"tp": [8, 1, 5]}] + slotted_setup("module_containment", {6: ("mrfs:strength_modulator", 1)}) + marks(CONT_F, CONT_A),
         "area": list(AREA)},
    ],
    "control_system": [
        CONTROL_RIGHT, CONTROL_LINK_SLOT, CAP_LINK, STATUS_LINES, STATUS_OUT,
        sc("control system: its link and inventory survive a chunk reload",
           [CONTROL_KEEP_COVER],
           [block((0, 0, 0), CONTROL), {"wait": 5}, slot((0, 0, 0), 1, "mrfs:data_link_card 1"),
            slot((0, 0, 0), 4, "mrfs:blank_card 1"), {"reload_chunk": True}, {"wait": 20},
            in_slot((0, 0, 0), 1, "mrfs:data_link_card"), in_slot((0, 0, 0), 4, "mrfs:blank_card")], level=5),
    ],
    "blank_card": [BLANK_COPY],
    "infinite_power_card": [INFINITE_STACK, INFINITE_FILL],
    "access_card": [ACCESS_EXPIRE],
    "security_link_card": [SECURITY_LINK_ALL, SECURITY_LINK_DENIED],
}
