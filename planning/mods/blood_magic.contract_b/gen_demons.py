#!/usr/bin/env python3
"""Writer b (test-smith) of blood_magic's demon contracts (blocks, mobs, projectiles), from the Java.

The specs are the SPECS tables of demons_blocks.py, demons_mobs.py and demons_projectiles.py:
  SPECS = {id: {"kind": "blocks|items|entities", "fields": {...}, "scen": [(prefix, name, steps[, extra]), ...]}}
The prefix ("L3: ") picks the outline attribute in blood_magic.features.json; its level and text
become the scenario's level and covers. Several scenarios may share a prefix.
extra is a dict of further scenario keys, such as {"area": [12, 12]}.
Run: python planning/mods/blood_magic.contract_b/gen_demons.py [blocks] [mobs] [projectiles]
It writes <id>.json next to itself and prints the outline attributes no scenario covers.
"""
import importlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
FEATURES = os.path.join(HERE, "..", "blood_magic.features.json")


def main(parts):
    with open(FEATURES, encoding="utf-8") as f:
        features = json.load(f)
    for part in parts:
        specs = importlib.import_module("demons_" + part).SPECS
        for name, spec in specs.items():
            attributes = next(e for e in features[spec["kind"]] if e["id"] == name)["attributes"]
            scenarios, names = [], set()
            for prefix, title, steps, *extra in spec["scen"]:
                hits = [a for a in attributes if a.startswith(prefix)]
                if len(hits) != 1:
                    raise SystemExit("%s: %r matches %d attributes" % (name, prefix, len(hits)))
                if title in names:
                    raise SystemExit("%s: two scenarios named %r" % (name, title))
                names.add(title)
                scenarios.append({"name": name + ": " + title, "level": int(hits[0][1]),
                                  "covers": hits, **(extra[0] if extra else {}), "steps": steps})
            out = {"id": name, **spec["fields"], "scenarios": scenarios}
            with open(os.path.join(HERE, name + ".json"), "w", encoding="utf-8") as f:
                json.dump(out, f, indent=2, ensure_ascii=False)
                f.write("\n")
            print("wrote", name, len(scenarios), "scenarios")
            covered = {a for s in scenarios for a in s["covers"]}
            for a in attributes:
                if a not in covered:
                    print("UNCOVERED", name, "|", a)


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    main(sys.argv[1:] or ["blocks", "mobs", "projectiles"])
