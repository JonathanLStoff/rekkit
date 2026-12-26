"""The outline's attribute texts, copied for `covers` so they match exactly, and the item strings the steps use."""

import json
import re

from gen_lib import CONTRACT, MOD

FEATURES = {e["id"]: e["attributes"]
            for key in ("blocks", "items")
            for e in json.loads((CONTRACT.parent / f"{MOD}.features.json").read_text(encoding="utf-8"))[key]}


def attr(item, start):
    """The attribute of `item` that starts with `start`, without its level prefix."""
    for text in FEATURES[item]:
        body = re.sub(r"^L\d: ", "", text)
        if body.startswith(start):
            return body
    raise KeyError(f"{item}: no attribute starts with {start!r}")


def item(name, charge=None):
    """The item's id, or with its charge in custom data (the harness gives it that way)."""
    return f"{MOD}:{name}" if charge is None else f"{MOD}:{name}[custom_data={{charge:{charge}}}]"


def charge_of(name):
    """Saves the charge of the item the inventory reply shows."""
    return {"ctl": ["inventory"], "save": {"name": name, "regex": r"charge\D+(\d+)"}}


def spends(test, name, level, covers, cost, setup, act, charge=10000):
    """Holds the item with `charge` EU; after `act` its charge is `cost` less."""
    return test(f"{name} costs {cost} EU", level, covers, setup, {"give": item(name, charge), "count": 1},
                {"hold": item(name, charge)}, charge_of("before"), act, {"wait": 5}, charge_of("after"),
                {"expect_value": f"$after == $before - {cost}"})
