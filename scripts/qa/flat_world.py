#!/usr/bin/env python3
"""flat_world.py MOD BINS: plays the scenarios marked `"world": "flat"` of MOD's contract in a superflat world.
The harness's own world has hills, and horizon-ctl cannot make a flat one: this makes a world, closes the game, writes
the flat generator into its world_gen_settings.dat and opens it again. Only `command`, `wait`, `ctl` and `expect_value`
steps; far from the start, where no chunk is saved yet."""
import gzip
import io
import json
import os
import re
import struct
import subprocess
import sys
import time
from pathlib import Path

R = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(R / "scripts"))
import e2e_harness as h
import e2e_probes as probes


def ints(kind):
    return {7: 1, 11: 4, 12: 8}[kind]


class Nbt:
    """A gzipped NBT file as {name: (kind, value)}, kept as it is, so that it can be written back."""

    F = {1: ">b", 2: ">h", 3: ">i", 4: ">q", 5: ">f", 6: ">d"}

    def __init__(self, path: Path):
        self.path = path
        self.b = io.BytesIO(gzip.decompress(path.read_bytes()))
        self.b.read(1)
        self.name = self.text()
        self.root = self.read(10)

    def number(self, form):
        return struct.unpack(form, self.b.read(struct.calcsize(form)))[0]

    def text(self):
        return self.b.read(self.number(">H"))

    def read(self, kind):
        if kind in self.F:
            return self.number(self.F[kind])
        if kind == 8:
            return self.text()
        if kind in (7, 11, 12):
            return self.b.read(self.number(">i") * ints(kind))
        if kind == 9:
            of = self.b.read(1)[0]
            return of, [self.read(of) for _ in range(self.number(">i"))]
        out = {}
        while of := self.b.read(1)[0]:
            name = self.text()
            out[name] = (of, self.read(of))
        return out

    def bytes(self, kind, value) -> bytes:
        if kind in self.F:
            return struct.pack(self.F[kind], value)
        if kind == 8:
            return struct.pack(">H", len(value)) + value
        if kind in (7, 11, 12):
            return struct.pack(">i", len(value) // ints(kind)) + value
        if kind == 9:
            return bytes([value[0]]) + struct.pack(">i", len(value[1])) + b"".join(self.bytes(value[0], x) for x in value[1])
        return b"".join(bytes([k]) + self.bytes(8, n) + self.bytes(k, v) for n, (k, v) in value.items()) + b"\0"

    def write(self):
        self.path.write_bytes(gzip.compress(b"\x0a" + self.bytes(8, self.name) + self.bytes(10, self.root)))


def flatten(path: Path) -> None:
    nbt = Nbt(path)

    def overworld(node):
        for name, (kind, value) in node.items():
            if kind == 10:
                if name == b"minecraft:overworld" and b"generator" in value:
                    return value
                if found := overworld(value):
                    return found
        return None

    layers = [{b"block": (8, block), b"height": (3, high)}
              for block, high in ((b"minecraft:bedrock", 1), (b"minecraft:dirt", 2), (b"minecraft:grass_block", 1))]
    settings = {b"biome": (8, b"minecraft:plains"), b"features": (1, 0), b"lakes": (1, 0), b"layers": (9, (10, layers)),
                b"structure_overrides": (9, (0, []))}
    overworld(nbt.root)[b"generator"] = (10, {b"type": (8, b"minecraft:flat"), b"settings": (10, settings)})
    nbt.write()


def number(reply: dict, regex: str) -> float:
    return float(re.search(regex, " ".join(reply.get("chat") or [])).group(1))


def main() -> int:
    mod, bins = sys.argv[1], Path(sys.argv[2]).resolve()
    scenarios = [(p.stem, s) for p in sorted((R / "planning" / "mods" / f"{mod}.contract").glob("*.json"))
                 for s in json.loads(p.read_text(encoding="utf-8")).get("scenarios", []) if s.get("world") == "flat"]
    env = {**os.environ, "PLAY": "flat"}
    play = [sys.executable, str(R / "scripts" / "qa" / "play.py")]
    subprocess.run([*play, "start", mod, str(bins)], env=env, check=True, stdout=subprocess.DEVNULL)
    subprocess.run([*play, "stop"], env=env, check=True, stdout=subprocess.DEVNULL)
    st = json.loads((R / "tmp" / "qa" / "playflat.json").read_text(encoding="utf-8"))
    ctl = h.Ctl(bins / f"horizon-ctl{h.EXE}", Path(st["sock"]), Path(st["work"]), {**os.environ, **st["env"]})
    for _ in range(60):  # it answers until it has saved
        if ctl("state", timeout=10)[0]:
            break
        time.sleep(1)
    time.sleep(3)
    flatten(Path(st["work"]) / "saves" / "PLAY" / "data" / "minecraft" / "world_gen_settings.dat")
    code, reply = ctl("launch", "--game", bins / f"horizon-client{h.EXE}", "--world", "PLAY", "--creative", "--headless",
                      "--wait", "--resources", st["res"], timeout=300)
    if code:
        raise SystemExit(f"the flat world did not open: {reply}")
    failed = 0
    try:
        for file, scenario in scenarios:
            bad, saved = [], {}
            for n, step in enumerate(scenario["steps"]):
                if "expect_value" in step:
                    if not probes.evaluate(step["expect_value"], saved):
                        bad.append(f"step {n}: {step['expect_value']} is false ({saved})")
                    continue
                words = ["wait", str(step["wait"])] if "wait" in step else ["command", step["command"]] if "command" in step else step["ctl"]
                code, reply = ctl(*words, timeout=300)
                if "expect" in step and not re.search(step["expect"], json.dumps(reply)):
                    bad.append(f"step {n}: {words[-1][:120]} -> {str(reply)[:200]}")
                if save := step.get("save"):
                    name, regex = (save, r"(-?\d+(?:\.\d+)?)") if isinstance(save, str) else (save["name"], save["regex"])
                    saved[name] = number(reply, regex)
            failed += bool(bad)
            print("FAIL" if bad else "ok  ", file, "|", scenario["name"], *bad, sep="\n  " if bad else " ")
    finally:
        ctl("quit", timeout=60)
    print(f"{len(scenarios)} scenario(s) in a flat world, {failed} failed")
    return 1 if failed or not scenarios else 0


if __name__ == "__main__":
    sys.exit(main())
