"""The personal blocks: who owns them, the Trade-O-Mat's trades, the Energy-O-Mat's price and paid energy, the safe and the wrench."""

from gen_steps import became, check, holds, items, keeps, put, read, saved, sees, test, wait
from scenario_text import attr, item

WRENCH, GOLD, DIRT = item("wrench"), "minecraft:gold_ingot", "minecraft:dirt"


def owned(owner, **state):
    """The state text of a personal block of `owner` (a number; the player's own is claimed by the first click)."""
    return saved({"owner": owner, **state})


def wrenched():
    return [{"give": WRENCH, "count": 1}, {"use": WRENCH, "on": [0, 0, 0]}, wait(5)]


def trade(*more):
    """Ten gold pay for ten times two dirt out of the chest beside it."""
    return [put(0, 0, 0, "trade_o_mat", Items=items(GOLD, (DIRT, 2), (GOLD, 10))), put(1, 0, 0, "minecraft:chest", Items=items((DIRT, 30))),
            wait(5), *more]


SCENARIOS = {
    "trade_o_mat": [
        test("a Trade-O-Mat trades the input for the offer out of the chest beside it", 3,
             [attr("trade_o_mat", "a trade takes"), attr("trade_o_mat", "trades with adjacent")],
             trade(holds(0, 0, 0, DIRT, "==22"), holds(1, 0, 0, GOLD, "==10"), holds(1, 0, 0, DIRT, "==10"))),
        keeps("its trade count", *trade(holds(0, 0, 0, DIRT, "==22")), seen=[r"trades\W+10"])],
    "energy_o_mat": [
        test("an Energy-O-Mat takes no energy unpaid, and as much as is paid for", 3, [],
             put(1, 0, 0, "energy_o_mat[facing=west]"), put(0, 0, 0, "batbox[facing=east]", energy=40000), wait(40),
             read(0, 0, 0, "energy", "unpaid"), check("$unpaid == 40000"),
             put(1, 0, 0, "energy_o_mat[facing=west]", Items=items(GOLD, (GOLD, 2))), wait(120), read(0, 0, 0, "energy", "paid"),
             check("$paid == 38000"), area=[4, 4]),
        test("the owner's button raises the price by 1000 EU", 3, [], put(0, 0, 0, "energy_o_mat"), {"interact": [0, 0, 0]}, wait(5),
             {"click_at": [126, 61], "size": [176, 166]}, wait(5), sees(0, 0, 0, r"price\W+2000")),
        test("the wrench leaves another player's Energy-O-Mat and takes one's own", 2, attr("energy_o_mat", "the wrench takes it"),
             put(0, 0, 0, "energy_o_mat[facing=north]", state=owned(7)), wrenched(), became(0, 0, 0, item("energy_o_mat")),
             put(0, 0, 0, "energy_o_mat[facing=north]"), wrenched(), became(0, 0, 0, "minecraft:air")),
        keeps("its price", put(0, 0, 0, "energy_o_mat", state=owned(7, price=3000)), seen=[r"price\W+3000"])],
    "personal_safe": [
        test("a Personal Safe holds items, and the wrench leaves it until it is empty (not shown: another player's click)", 3, [],
             put(0, 0, 0, "personal_safe", Items=items(GOLD)), wrenched(), holds(0, 0, 0, GOLD, "==1"),
             {"expect_message": "Can't wrench non-empty safe"}, put(0, 0, 0, "personal_safe"), wrenched(),
             became(0, 0, 0, "minecraft:air")),
        test("the wrench leaves a Personal Safe that is another's or holds items", 2, attr("personal_safe", "only its owner opens it"),
             put(0, 0, 0, "personal_safe", state=owned(7)), wrenched(), became(0, 0, 0, item("personal_safe")),
             put(0, 0, 0, "personal_safe", Items=items(GOLD)), wrenched(), became(0, 0, 0, item("personal_safe"))),
        test("a Trade-O-Mat trades with its owner's safe and not with another's", 4, attr("personal_safe", "a Trade-O-Mat beside it"),
             put(0, 0, 0, "trade_o_mat", Items=items(GOLD, DIRT, (GOLD, 5)), state=owned(7)),
             put(1, 0, 0, "personal_safe", Items=items((DIRT, 9)), state=owned(8)), wait(5), holds(1, 0, 0, DIRT, "==9"),
             put(1, 0, 0, "personal_safe", Items=items((DIRT, 9)), state=owned(7)), wait(5), holds(1, 0, 0, DIRT, "==4"))],
}
