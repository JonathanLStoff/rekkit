"""Facts A: the Klein stars' own attributes that the blocks act on, the relay drain and the collector's point. The blocks' side
is in devices.py; these tests name the star's attribute, so each star's fact has its own scenario.

Not covered here, see the report: the star's points bar (a client picture), the level-1 star's crafting (no crafter gives
its points), and the tools, rings, helmets, fuels and divining rod, whose clauses need a left click, a mob's melee hit,
a chance per tick or a timing this module does not measure."""

from gen_lib import MOD
from gen_steps import check, put, saved, test, wait
from scenario_text import attr
from scenarios.devices import NOON, clock, contents, rate, state

STARS = ["klein_star_ein", "klein_star_zwei", "klein_star_drei", "klein_star_vier", "klein_star_sphere", "klein_star_omega"]


def star_slot(slot, points, star):
    """A klein star of `star` in `slot`, with this many points in its custom data."""
    return '{Slot:%db,id:"%s:%s",count:1,components:{"minecraft:custom_data":{points:"%d"}}}' % (slot, MOD, star, points)


def raw(*entries):
    return "[" + ",".join(entries) + "]"


def relay_drain(star):
    # Each tick the relay takes 64 points per star level (TileRelay.n_: productivity * klein level), 80 units a point.
    per_tick = 64 * (STARS.index(star) + 1)
    return test(f"{star} drains its points into an antimatter relay", 4,
                [attr(star, "a klein star in slot 0 of an antimatter relay")],
                put_relay(star),
                clock("t0"), contents("p0", r"points\W+(\d+)"), clock("t1"), wait(80),
                clock("t2"), contents("p1", r"points\W+(\d+)"), clock("t3"), rate("$p0 - $p1", per_tick, per_tick),
                state("s1", "scaled_energy"), check("$s1 >= 80 * (50000 - $p1)"))


def put_relay(star):
    return put(0, 0, 0, "antimatter_relay_mk1", state=saved({"scaled_energy": 0}), Items=raw(star_slot(0, 50000, star)))


def collector_point(star):
    # The energy collector (mk1) makes 16 units a tick at noon; 80 units make a point, so 0.2 points a tick.
    return test(f"{star} gains a point per 80 units in a collector", 6,
                [attr(star, "an energy collector in slot 0")],
                NOON, collector_put(star),
                clock("t0"), contents("p0", r"points\W+(\d+)"), clock("t1"), wait(200),
                clock("t2"), contents("p1", r"points\W+(\d+)"), clock("t3"), rate("$p1 - $p0", 0.15, 0.25))


def collector_put(star):
    return put(0, 0, 0, "energy_collector_mk1", state=saved({"sun_time": 0}), Items=raw(star_slot(0, 0, star)))


SCENARIOS = {}
for _star in STARS:
    SCENARIOS[_star] = [relay_drain(_star), collector_point(_star)]
