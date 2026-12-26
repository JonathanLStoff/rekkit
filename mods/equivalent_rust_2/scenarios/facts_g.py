"""Facts G: the repair charm and the Black Hole Band in an alchemical bag, for each of the 16 bags.
The bag's contents are in the player's data, so each test fills the bag through its screen and reads it back.
Slots 300 and up are the bag's, 0 to 8 the hotbar's; `hold` gives a second bag, so what follows starts at slot 2."""

from gen_steps import check, wait
from scenarios.magic_more import A, COLOURS, give, hold

TALISMAN = "equivalent_rust_2:talisman_of_repair"
BAND = "equivalent_rust_2:black_hole_band"
PICKAXE = "minecraft:iron_pickaxe[damage=100]"
PICKAXE_ID = "minecraft:iron_pickaxe"
STONE_ID = "minecraft:stone"


def bag_facts(colour):
    """The repair pass and the pull of this colour's bag."""
    bag = f"{colour}_alchemical_bag"
    repair = A(bag, "a repair charm in the bag",
               f"{colour} bag repairs a damaged tool in it while the talisman is in it",
               give(bag), hold(bag), give(TALISMAN), give(PICKAXE), {"use_item": 0.1}, wait(5),
               {"click_slot": 2}, {"click_slot": 300}, {"click_slot": 3}, {"click_slot": 301},
               {"key": "escape"}, wait(100),
               {"use_item": 0.1}, wait(5), {"click_slot": 301}, {"click_slot": 3},
               # The bags stay with the player: the talisman comes out again for the next test.
               {"click_slot": 300}, {"click_slot": 2}, {"key": "escape"}, wait(5),
               {"ctl": ["select", PICKAXE_ID]}, wait(5),
               {"ctl": ["command", "data get entity @s SelectedItem"],
                "save": {"name": "dmg", "regex": r"damage\D+(\d+)"}},
               check("$dmg < 100"))
    pull = A(bag, "a Black Hole Band or Void Ring in the bag",
             f"{colour} bag with a black hole band pulls a stone 4 blocks away into it",
             give(bag), hold(bag), give(BAND), {"use_item": 0.1}, wait(5),
             {"click_slot": 2}, {"click_slot": 301}, {"key": "escape"}, wait(5),
             # The grab box is smaller than the player's own reach: only a full inventory leaves the item to the bag.
             # Survival: a full inventory in creative mode destroys what it picks up.
             {"command": "gamemode survival"}, {"command": "give @s minecraft:dirt 2176"}, wait(5),
             {"command": "summon minecraft:item ~4 ~ ~ {Item:{id:\"minecraft:stone\",count:1},PickupDelay:0s}"},
             wait(100),
             {"use_item": 0.1}, wait(5), {"expect_slot": [300, STONE_ID, "==1"]},
             area=[10, 10])
    return [repair, pull]


SCENARIOS = {f"{colour}_alchemical_bag": bag_facts(colour) for colour in COLOURS}
