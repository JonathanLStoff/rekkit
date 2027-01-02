#!/usr/bin/env python3
"""final_run.py MOD[+DEPENDENCY...] [--only 16,31,u2] [--bins DIR]: play a mod's final tests and record the results.

The tests are in planning/final-tests.md, the results in planning/mods/<id>.final.json. Two kinds are played here:
  - the common tests: CHECKS below on every block of the mod, in one game (and a second player's), and PLACES, which
    plays all of the mod's contract scenarios somewhere else in the world;
  - every contract scenario with "final": "u1" (or a list), for that test.
Prints one line for each test that fails and the numbers still left, nothing else: no agent needs to watch the game.
Build first: bash scripts/qa/native_build.sh MOD[+DEPENDENCY...]. Exits 1 when a test fails."""
import json
import os
import random
import re
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import e2e_harness as h  # noqa: E402
import e2e_probes as probes  # noqa: E402
import final_tests  # noqa: E402

QA = ROOT / "tmp" / "qa"
ITEM = "minecraft:flint"
Y = 100
STEP = 5
HUGE = 2147483647
WRITING = threading.Lock()


NO_SLOTS = "no screen of the mod has slots: n/a"
FILLED = {"1", "2", "3", "6", "16", "18", "44"}  # they prove nothing for a block that refuses the test item


class Failed(Exception):
    pass


class Game:
    """One game with the mod, started by play.py, whose world can be closed, killed and opened again."""

    def __init__(self, mods: str, bins: str, who: str = ""):
        self.mods, self.mod, self.bins = mods, mods.split("+")[0], bins
        self.aside = 1.2 if who else 0
        self.env = {**os.environ, "PLAY": f"final_{self.mod}{who}"}
        state = QA / f"playfinal_{self.mod}{who}.json"
        if state.is_file():  # a run that was stopped leaves its game open
            self.sock = Path(json.loads(state.read_text(encoding="utf-8"))["sock"])
            self.kill(self.pids())
        out = subprocess.run([sys.executable, str(ROOT / "scripts/qa/play.py"), "start", mods, bins, "draw"],
                             env=self.env, cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace")
        if out.returncode or not state.is_file():
            raise SystemExit(f"The game did not start: {(out.stdout + out.stderr)[-500:]}")
        st = json.loads(state.read_text(encoding="utf-8"))
        self.work, self.sock, self.res = Path(st["work"]), Path(st["sock"]), st["res"]
        self.ctl = h.Ctl(Path(bins) / f"horizon-ctl{h.EXE}", self.sock, self.work, {**os.environ, **st["env"]})
        self.ready()

    def ready(self):
        if "error" in self.ctl("status", timeout=60)[1]:
            raise Failed("the game does not answer")
        self.say("gamemode creative")
        for rule in ("spawn_mobs false", "advance_time false", "tnt_explodes true"):
            self.ctl("command", f"gamerule {rule}")
        self.ctl("wait", 20)

    def say(self, text: str) -> str:
        reply = self.ctl("command", text, timeout=60)[1]
        if "error" in reply and "did not answer" in str(reply["error"]):
            raise Failed(f"the game stopped answering at /{text[:80]}")
        return " ".join(reply.get("chat") or []) or str(reply.get("error", ""))

    def wait(self, ticks: int):
        self.ctl("wait", ticks, timeout=max(60, ticks // 10))

    def clock(self) -> int:
        m = re.search(r"(\d+)\D*$", self.say("time query gametime"))
        if not m:
            raise Failed("the game's clock does not answer")
        return int(m[1])

    def alive(self):
        was = self.clock()
        self.wait(10)
        if self.clock() <= was:
            raise Failed("the world stopped ticking")
        crashes = self.work / "crash-reports"
        if crashes.is_dir() and any(crashes.iterdir()):
            raise Failed(f"crash report {next(crashes.iterdir()).name}")

    def launch(self, *where: str):
        reply = self.ctl("launch", "--game", Path(self.bins) / f"horizon-client{h.EXE}", *(where or ("--world", "PLAY", "--creative")),
                         "--offscreen", "--wait", "--resources", self.res, timeout=300)[1]
        if "error" in reply:
            raise Failed(f"the world does not open: {str(reply['error'])[:200]}")
        if not where:
            self.ready()

    def guest(self) -> "Game":
        """A second player in this world, from a game of its own that stays open for the other tests."""
        if not hasattr(self, "friend"):
            self.friend = Game(self.mods, self.bins, "_guest")
        other = self.friend
        if other.pids():
            other.quit()
        port = self.ctl("lan", "status")[1].get("port") or self.ctl("lan", "open", 0, "commands", "force")[1].get("port")
        if not port:
            raise Failed("the world does not open to a second player")
        other.launch("--server", f"localhost:{port}", "--name", "Guest")
        self.say("gamemode creative Guest")
        return other

    def open(self, pos):
        x, y, z = pos
        self.ctl("close")
        # The second player stands to the side: in the same place each would click the other.
        self.say(f"tp @s {x + 0.5 + self.aside} {y} {z - 1.5} facing {x + 0.5} {y} {z + 0.5}")
        self.wait(6)
        self.ctl("interact", x, y, z)
        for _ in range(8):
            self.wait(5)
            if any(s >= 300 for s in self.slots()):
                return

    def quit(self):
        self.ctl("quit", timeout=120)
        for _ in range(60):
            if not self.pids():
                return
            time.sleep(1)
        raise Failed("the game does not close")

    def pids(self) -> list[str]:
        if os.name != "nt":
            return subprocess.run(["pgrep", "-f", str(self.sock)], capture_output=True, text=True).stdout.split()
        find = (f"Get-CimInstance Win32_Process -Filter \"Name='horizon-client.exe'\" | ? {{ $_.CommandLine -like '*{self.sock.parent.name}*' }}"
                " | % ProcessId")
        return subprocess.run(["powershell", "-NoProfile", "-Command", find], capture_output=True, text=True).stdout.split()

    def kill(self, pids: list[str]):
        for pid in pids:
            subprocess.run(["taskkill", "/F", "/PID", pid] if os.name == "nt" else ["kill", "-9", pid], capture_output=True)
        for _ in range(30):
            if not self.pids():
                return
            time.sleep(1)

    def block(self, pos) -> dict:
        return self.ctl("block", *pos)[1]

    def name(self, pos) -> str:
        return re.sub(r"\[.*", "", str(self.block(pos).get("block") or self.block(pos).get("id")))

    def held(self, pos) -> int | None:
        """The test item in the block at `pos`; None when it holds no items."""
        reply = self.ctl("container", *pos)[1]
        return None if "error" in reply else count(reply)

    def slots(self) -> list[int]:
        """Every slot of the open screen, the empty ones too (`menu` lists only full ones)."""
        ids = (str(d.get("id", "")) for d in probes.walk(self.ctl("ui")[1]) if isinstance(d, dict))
        return sorted({int(i[5:]) for i in ids if re.fullmatch(r"slot-\d+", i)})

    def ground(self) -> int:
        """The test item lying near the player."""
        return sum(e.get("count") or (e.get("stack") or e.get("item") or {}).get("count", 1) if isinstance(e.get("stack") or e.get("item"), dict)
                        else e.get("count", 1) for e in self.ctl("entities", 64)[1].get("entities", []) if ITEM in json.dumps(e))

    def loose(self) -> int:
        """The test item on the ground, in the inventory and on the cursor."""
        menu = self.ctl("menu")[1]
        inv = self.ctl("inventory")[1]
        carried = menu.get("carried") or inv.get("carried") or {}
        slots = {k: v for k, v in inv.items() if k not in ("carried", "counts", "held")}
        return self.ground() + count(slots) + (carried.get("count", 0) if carried.get("item") == ITEM else 0)


def count(node) -> int:
    if isinstance(node, dict):
        if (node.get("item") or node.get("id")) == ITEM:
            return int(node.get("count", 1))
        return sum(count(v) for v in node.values())
    return sum(count(v) for v in node) if isinstance(node, list) else 0


class Base:
    """Every block of the mod on a floor in the sky, those with an inventory holding the test item."""

    def __init__(self, game: Game):
        self.g = game
        self.ids = [b["id"] for b in h.discover_mod_spec(ROOT / "mods" / game.mod)["blocks"]]
        self.spots = {b: (STEP * (i % 10), Y, STEP * (i // 10)) for i, b in enumerate(self.ids)}
        self.stores: list[str] = []
        self.shown: list[str] | None = None
        self.unfilled: list[str] = []

    def build(self):
        g, rows = self.g, len(self.ids) // 10 + 1
        g.say("tp @a 22 103 -5")
        g.say("tp @s 22 103 -4")
        g.wait(60)
        g.say("kill @e[type=item]")
        g.say("clear @s")
        for z in range(-6, STEP * rows + 6, 20):
            g.say(f"fill -6 {Y - 1} {z} 56 {Y - 1} {z + 19} minecraft:stone")
            g.say(f"fill -6 {Y} {z} 56 {Y + 6} {z + 19} minecraft:air")
        for b, pos in self.spots.items():
            g.say(f"setblock {' '.join(map(str, pos))} {b}")
        g.wait(20)
        self.stood = {b: g.name(pos) == b for b, pos in self.spots.items()}
        if not any(self.stood.values()):
            raise Failed("no block of the mod can be placed")
        # Filled by hand: a block may make its slots only when its screen first opens.
        self.stores, shown = [], []
        for b in self.ids if self.shown is None else self.shown:
            if not self.stood[b]:
                continue
            g.say(f"give @s {ITEM} 5")
            g.open(self.spots[b])
            if any(s >= 300 for s in g.slots()):
                shown.append(b)
                g.ctl("click-slot", 0, "shift")
                g.wait(5)
            g.ctl("close")
            if g.held(self.spots[b]):
                self.stores.append(b)
            g.say("clear @s")
        if self.shown is not None and len(shown) < len(self.shown):
            raise Failed(f"screens that opened before no longer do: {[b for b in self.shown if b not in shown][:5]}")
        self.shown = shown
        g.say("tp @s 22 103 -4")
        self.unfilled = [b for b in shown if b not in self.stores]
        g.say("kill @e[type=item]")

    def total(self) -> int:
        return sum(self.g.held(self.spots[b]) or 0 for b in self.stores)

    def lost(self) -> list[str]:
        return [b for b, pos in self.spots.items() if self.stood[b] and self.g.name(pos) != b]


def expect(ok, text: str):
    if not ok:
        raise Failed(text)


def killed_in_save(g: Game, base: Base):
    base.build()
    before = {b: g.held(base.spots[b]) for b in base.stores}
    expect("error" not in g.ctl("save", timeout=120)[1], "the world does not save")
    for b in base.stores:
        g.ctl("container", *base.spots[b], ITEM, 3)
    after = {b: g.held(base.spots[b]) for b in base.stores}
    pids = g.pids()
    expect(pids, "the game's process was not found")
    saving = threading.Thread(target=lambda: g.ctl.once("save", timeout=10))
    saving.start()
    time.sleep(0.15)
    g.kill(pids)
    saving.join()
    g.launch()
    g.wait(40)
    expect(not base.lost(), f"gone after the kill: {base.lost()[:5]}")
    wrong = {b: now for b in base.stores if (now := g.held(base.spots[b])) not in (before[b], after[b])}
    expect(not wrong, f"items differ from both saves: {wrong}")
    return f"killed during a save with {len(base.stores)} full blocks: each holds what one of the two saves had"


def removed_and_back(g: Game, base: Base):
    base.build()
    # The mods are compiled into the game: without them is the game they were compiled into.
    built = json.loads((Path(g.bins) / "native-mods.json").read_text(encoding="utf-8"))
    plain = Path(g.bins).parent / built["base"]
    mods = g.work / "horizon-mods.txt"
    text = mods.read_text(encoding="utf-8")
    probe = (22, Y + 4, 0)
    place = f"setblock {' '.join(map(str, probe))} {base.ids[0]}"
    g.quit()
    try:
        mods.write_text("", encoding="utf-8")
        opening = threading.Thread(target=lambda: g.ctl("launch", "--game", plain / f"horizon-client{h.EXE}", "--world", "PLAY", "--creative",
                                                        "--offscreen", "--wait", "--resources", g.res, timeout=300))
        opening.start()
        for _ in range(60):  # it asks first: this world has a mod that the game does not
            time.sleep(1)
            if "open-without-a-backup" in json.dumps(g.ctl.once("ui", timeout=5)[1]):
                g.ctl("click", "open-without-a-backup")
                break
        else:
            raise Failed("the game did not say that the world's mod is missing")
        opening.join()
        g.ready()
        g.say("tp @s 22 103 -4")
        g.wait(40)
        g.say(place)
        g.wait(10)
        expect(g.name(probe) != base.ids[0], "the mod is still there, so this proves nothing")
        g.ctl("save", timeout=120)
        g.alive()
        g.quit()
    finally:
        mods.write_text(text, encoding="utf-8")
    g.launch()
    g.say("tp @s 22 103 -4")
    g.wait(40)
    g.say(place)
    g.wait(10)
    expect(g.name(probe) == base.ids[0], "the mod's blocks are not back")
    g.alive()
    return "the game without the mod named what is missing, opened the world, saved it, and opened again with it"


def bad_values(g: Game, base: Base):
    touched = 0
    for what in ("-1", str(HUGE), "missing"):
        base.build()
        for b, pos in base.spots.items():
            at = " ".join(map(str, pos))
            data = g.say(f"data get block {at}")
            keys = [k for k in re.findall(r'[{,]\s*"?([A-Za-z_]\w*)"?: -?\d', data) if k not in ("x", "y", "z", "count", "Slot")]
            for key in dict.fromkeys(keys):
                touched += 1
                g.say(f"data remove block {at} {key}" if what == "missing" else f"data merge block {at} {{{key}:{what}}}")
        g.wait(40)
        g.quit()
        g.launch()
        g.wait(40)
        expect(not base.lost(), f"blocks gone with the value {what}: {base.lost()[:5]}")
        g.alive()
    expect(touched, "no block of the mod saves a number, so there is nothing to test: n/a")
    return f"{touched} saved numbers set to -1, set to {HUGE} or removed, then the world reloaded: every block loads and ticks"


def every_click(g: Game, base: Base):
    base.build()
    rng = random.Random(16)
    opened = 0
    for b in base.stores:
        x, y, z = base.spots[b]
        g.say("clear @s")
        g.say("kill @e[type=item]")
        g.say(f"give @s {ITEM} 40")
        g.open((x, y, z))
        slots = g.slots()
        opened += 1
        start = (g.held((x, y, z)) or 0) + g.loose()
        own = [s for s in slots if s >= 300]
        bag = [s for s in slots if s < 36]
        for n in range(max(30, 3 * len(own))):
            slot = own[n % len(own)] if n % 2 else rng.choice(own + bag)
            middle = probes._slot_middle(g.ctl, slot)
            how = rng.choice(("left", "right", "shift", "number", "double", "drop", "drag"))
            if how in ("left", "right", "shift") or not middle:
                probes._click_slot_real(g.ctl, slot, right=how == "right", shift=how == "shift")
            elif how == "double":
                g.ctl("click-at", *middle)
                g.ctl("click-at", *middle)
            elif how == "drag":
                other = probes._slot_middle(g.ctl, rng.choice(own)) or middle
                g.ctl("drag-at", *middle, *other)
            else:
                g.ctl("mouse-move", 0, 0)
                g.ctl("click-at", *middle)
                g.ctl("key", "q" if how == "drop" else str(rng.randint(1, 9)), "tap")
            g.ctl("wait", 1)
        g.wait(5)
        now = (g.held((x, y, z)) or 0) + g.loose()
        g.ctl("close")
        g.wait(5)
        expect(now == start, f"{b}: {start} items became {now} while clicking")
        shut = (g.held((x, y, z)) or 0) + g.loose()
        expect(shut == start, f"{b}: {start} items became {shut} when its screen closed")
    expect(opened, NO_SLOTS)
    return f"{opened} screens clicked at random in every way, every slot at least once: the item count never changed"


def moved_and_blown_up(g: Game, base: Base):
    held = ROOT / "mods" / g.mod / "content/data/minecraft/tags/block/enderman_holdable.json"
    taken = [b for b in base.ids if held.is_file() and b in held.read_text(encoding="utf-8")]
    base.build()
    expect(base.stores, NO_SLOTS)
    expect(not set(taken) & set(base.stores), f"an Enderman can carry off a full block: {taken}")
    for b in base.stores:
        x, y, z = base.spots[b]
        g.say("kill @e[type=item]")
        g.say(f"tp @s {x + 0.5} {y + 3} {z - 3}")
        had = g.held((x, y, z))
        g.say(f"setblock {x - 1} {y} {z} minecraft:piston[facing=east]")
        g.say(f"setblock {x - 2} {y} {z} minecraft:redstone_block")
        g.wait(12)
        stays = [p for p in ((x, y, z), (x + 1, y, z)) if g.name(p) == b]
        now = sum(g.held(p) or 0 for p in stays) + g.loose()
        expect(len(stays) < 2 and now == had, f"{b} pushed by a piston: {had} items became {now}, {len(stays)} blocks")
        g.say(f"summon minecraft:tnt {x + 0.5} {y + 1.2} {z + 0.5} {{fuse:2}}")
        g.wait(20)
        now = sum(g.held(p) or 0 for p in ((x, y, z), (x + 1, y, z)) if g.name(p) == b) + g.loose()
        expect(now <= had, f"{b} blown up: {had} items became {now}")
    return f"{len(base.stores)} full blocks pushed (contents the same) and blown up (never more items); no Enderman can take one"


def lowest_and_highest(g: Game, base: Base):
    for level in (-64, 319):
        floor = level if level < 0 else level - 1
        for i, b in enumerate(base.ids):
            x, z = 200 + STEP * (i % 10), STEP * (i // 10)
            if i % 10 == 0:
                g.say(f"tp @s 222 {floor + 3} {z - 2}")
                g.wait(40 if i == 0 else 10)
                g.say(f"fill 197 {max(-64, floor)} {z - 2} 250 {min(319, floor + 4)} {z + 2} minecraft:air")
                g.say(f"fill 197 {floor} {z - 2} 250 {floor} {z - 1} minecraft:stone")
            g.say(f"setblock {x} {level} {z} {b}")
            g.wait(5)
            expect(g.name((x, level, z)) == b, f"{b} cannot stand at height {level}")
            g.say(f"tp @s {x + 0.5} {floor + 1} {z - 1.5}")
            g.ctl("interact", x, level, z)
            g.ctl("close")
        g.alive()
    edge = 29999983
    g.say(f"tp @s {edge - 2} 103 0")
    g.wait(60)
    for i, b in enumerate(base.ids):
        z = STEP * i
        g.say(f"tp @s {edge - 1}.5 101 {z - 1.5}")
        g.wait(4)
        g.say(f"fill {edge - 2} 99 {z - 2} {edge} 99 {z + 1} minecraft:stone")
        g.say(f"fill {edge - 2} 100 {z - 2} {edge} 104 {z + 1} minecraft:air")
        g.say(f"setblock {edge} 100 {z} {b}")
        g.wait(5)
        expect(g.name((edge, 100, z)) == b, f"{b} cannot stand at the world border")
        g.ctl("interact", edge, 100, z)
        g.ctl("close")
    g.alive()
    g.say("tp @s 22 103 -4")
    return f"{len(base.ids)} blocks placed and right-clicked at heights -64 and 319 and at the world border"


def no_hands(g: Game, base: Base):
    base.build()
    before = {b: (g.name(p), g.held(p)) for b, p in base.spots.items()}
    try:
        for mode in ("adventure", "spectator"):
            for b, (x, y, z) in base.spots.items():
                if not base.stood[b]:
                    continue
                g.say("gamemode creative")
                g.say(f"tp @s {x + 0.5} {y} {z - 1.5} facing {x + 0.5} {y} {z + 0.5}")
                g.say(f"gamemode {mode}")
                g.wait(3)
                if mode == "adventure":
                    g.ctl("break", x, y, z, timeout=30)
                else:
                    g.ctl("interact", x, y, z)
                    g.ctl("close")
                expect((g.name((x, y, z)), g.held((x, y, z))) == before[b], f"{b} changed by a player in {mode} mode")
    finally:
        g.ctl("stop")
        g.say("gamemode creative")
    return f"{len(before)} blocks: none broken in adventure mode, none changed in spectator mode"


def base_blown_up(g: Game, base: Base):
    base.build()
    had = base.total()
    for x in range(0, 50, 5):
        for z in range(2, STEP * (len(base.ids) // 10 + 1) + 2, 5):
            g.say(f"summon minecraft:tnt {x + 0.5} {Y + 1} {z + 0.5} {{fuse:60}}")
    g.wait(200)
    left = sum(g.held(p) or 0 for b, p in base.spots.items() if g.name(p) == b) + g.loose()
    expect(left <= had, f"{had} items became {left}")
    was, began = g.clock(), time.time()
    time.sleep(10)
    rate = (g.clock() - was) / (time.time() - began)
    expect(rate > 18, f"only {rate:.1f} ticks a second after the explosion")
    return f"a base of {len(base.ids)} blocks blown up at once: {had} items before, {left} after, then {rate:.0f} ticks a second"


def redstone_clock(g: Game, base: Base):
    base.build()
    lamp = (-4, Y, 0)
    before = {b: (g.block(p), g.held(p)) for b, p in base.spots.items() if base.stood[b]}
    g.say(f"setblock {' '.join(map(str, lamp))} minecraft:note_block")
    spots = [lamp, *base.spots.values()]
    for x, y, z in spots:
        g.say(f"setblock {x} {y} {z + 1} minecraft:observer[facing=south]")
        g.say(f"setblock {x} {y} {z + 2} minecraft:observer[facing=north]")
    seen = set()
    for _ in range(24):
        seen.add(json.dumps(g.block(lamp), sort_keys=True))
        g.ctl("wait", 1)
    expect(len(seen) > 1, "the redstone clock does not run, so this proves nothing")
    g.say("tick rate 100")
    try:
        end = g.clock() + 6000
        while g.clock() < end:
            g.wait(200)
    finally:
        g.say("tick rate 20")
    for x, y, z in spots:
        g.say(f"fill {x} {y} {z + 1} {x} {y} {z + 2} minecraft:air")
    g.wait(60)
    expect(not base.lost(), f"gone after the clock: {base.lost()[:5]}")
    for b, (state, items) in before.items():
        now = g.held(base.spots[b])
        expect((now or 0) <= (items or 0), f"{b}: {items} items became {now}")
        expect(g.block(base.spots[b]) == state, f"{b} is stuck in another state after the clock")
    g.alive()
    return f"{len(before)} blocks switched for 6,000 ticks: same state afterwards, and no more items"


def players_things(*players: Game) -> int:
    """What the players hold, without the ground, which each of them would count."""
    return sum(p.loose() - p.ground() for p in players)


def same_slot(g: Game, base: Base):
    base.build()
    shown, rounds = base.stores, 0
    expect(shown, NO_SLOTS)
    friend = g.guest()
    for b in shown:
        pos = base.spots[b]
        for _ in range(3):
            g.say("clear @a")
            g.say("kill @e[type=item]")
            had = g.held(pos)
            g.open(pos)
            friend.open(pos)
            slot = next((s["slot"] for s in g.ctl("menu")[1].get("slots", []) if s["slot"] >= 300 and count(s)), None)
            expect(slot is not None, f"{b}: its screen does not show the item in it")
            both = [threading.Thread(target=p.ctl, args=("click-slot", slot, "shift")) for p in (g, friend)]
            for one in both:
                one.start()
            for one in both:
                one.join()
            g.wait(10)
            now = (g.held(pos) or 0) + players_things(g, friend) + g.ground()
            g.ctl("close")
            friend.ctl("close")
            expect(now == had, f"{b}: two players took from one slot and {had} items became {now}")
            g.ctl("container", *pos, ITEM, 5)
            rounds += 1
    return f"two players shift-clicked the same slot at the same moment, {rounds} times on {len(shown)} blocks: nothing doubled or lost"


def gone_with_an_item(g: Game, base: Base):
    base.build()
    shown = base.stores
    expect(shown, NO_SLOTS)
    friend = g.guest()
    pos = base.spots[shown[0]]
    g.say("clear @a")
    g.say("tp @s 22 103 -4")
    g.say("kill @e[type=item]")
    had = g.held(pos)
    friend.open(pos)
    slot = next((s["slot"] for s in friend.ctl("menu")[1].get("slots", []) if s["slot"] >= 300 and count(s)), None)
    expect(slot is not None, f"{shown[0]}: its screen does not show the item in it")
    friend.ctl("click-slot", slot)
    friend.wait(5)
    expect((friend.ctl("menu")[1].get("carried") or {}).get("item") == ITEM, "the item was not on the cursor, so this proves nothing")
    friend.kill(friend.pids())
    g.wait(60)
    friend = g.guest()
    friend.wait(20)
    now = (g.held(pos) or 0) + players_things(g, friend) + g.ground()
    expect(now == had, f"{shown[0]}: {had} items became {now} after the player lost the connection")
    return "a player's game was killed with the item on the cursor; after joining again the items are all there, once"


def broken_while_open(g: Game, base: Base):
    base.build()
    shown = base.stores
    expect(shown, NO_SLOTS)
    friend = g.guest()
    for b in shown:
        pos = base.spots[b]
        g.say("clear @a")
        g.say("kill @e[type=item]")
        had = g.held(pos)
        friend.open(pos)
        x, y, z = pos
        g.say(f"tp @s {x + 2.5} {y} {z - 1.5} facing {x + 0.5} {y} {z + 0.5}")
        g.wait(6)
        g.ctl("break", *pos, timeout=40)
        g.wait(15)
        expect(g.name(pos) != b, f"{b} could not be broken, so this proves nothing")
        expect(friend.ctl("state")[1].get("menu") is None, f"{b}: the other player's screen stayed open")
        now = players_things(g, friend) + g.ground()
        expect(now == had, f"{b}: {had} items became {now} when it was broken with its screen open")
    return f"{len(shown)} blocks broken by one player with the other's screen open: the screen closed and every item dropped once"


def dead_with_a_screen(g: Game, base: Base):
    base.build()
    spec = h.discover_mod_spec(ROOT / "mods" / g.mod)
    gear = {part: [i["id"] for i in spec["items"] if i["template"].endswith(part)] for part in ("helmet", "chestplate", "leggings", "boots")}
    places = dict(zip(gear, ("head", "chest", "legs", "feet")))
    screens = [b for b in base.stores][:1]
    for keep in ("false", "true"):
        g.say(f"gamerule keep_inventory {keep}")
        for n in range(max(1, *map(len, gear.values()))):
            g.say("clear @s")
            g.say("kill @e[type=item]")
            g.say(f"give @s {ITEM} 7")
            worn = [(places[part], ids[n]) for part, ids in gear.items() if n < len(ids)]
            for place, item in worn:
                g.say(f"item replace entity @s armor.{place} with {item}")
            g.say("gamemode survival")
            if screens:
                g.open(base.spots[screens[0]])
            g.say("kill @s")
            g.wait(10)
            g.ctl("respawn")
            g.wait(20)
            g.say("gamemode creative")
            pack = json.dumps({k: v for k, v in g.ctl("inventory")[1].items() if k not in ("held", "counts")})
            g.say("tp @s 2 103 -4")
            g.wait(20)
            ground = json.dumps([e for e in g.ctl("entities", 64)[1].get("entities", []) if e.get("kind") == "item"])
            for _, item in worn:
                seen = (pack + ground).count(f'"{item}"')
                expect(seen == 1, f"{item}: {seen} of it after a death with keep_inventory {keep}")
            expect(g.loose() == 7, f"7 items became {g.loose()} after a death with keep_inventory {keep}")
    g.say("gamerule keep_inventory false")
    return f"died with a screen open and wearing {sum(map(len, gear.values()))} pieces of its armour: dropped once, or kept with keep_inventory"


def older_version(g: Game, base: Base):
    released = f"path = mods/{g.mod}\n" in (ROOT / ".gitmodules").read_text(encoding="utf-8").replace("\r", "")
    expect(released, "no version of it has been released: n/a")
    return None


def needed_mod_missing(g: Game, base: Base, named: bool = True):
    others = g.mods.split("+")[1:]
    expect(others or not named, "it needs no other mod: n/a")
    alone = QA / f"bins_{g.mod}.txt"
    expect(alone.is_file(), f"build it alone first: bash scripts/qa/native_build.sh {g.mod}")
    try:
        lone = Game(g.mod, alone.read_text(encoding="utf-8").strip(), "_alone")
    except SystemExit:
        raise Failed(f"the game does not start without {', '.join(others) or 'other mods'}") from None
    lone.kill(lone.pids())
    log = (lone.work / "logs" / "latest.log").read_text(encoding="utf-8", errors="replace")
    for one in others if named else []:
        expect(any(one in line and g.mod in line for line in log.splitlines()), f"the log does not say that {g.mod} misses {one}")
    return f"started without {', '.join(others)}: the game runs and its log names the missing mod"


def usable_alone(recipe: dict, mod: str) -> bool:
    """Whether a recipe loads, and can be made, with no mod but this one."""
    def holds(c: dict) -> bool:
        kind = str(c.get("type", "")).split(":")[-1]
        if kind == "mod_loaded":
            return c.get("modid") in (mod, "minecraft")
        if kind == "not":
            return not holds(c.get("value") or {})
        if kind in ("and", "or"):
            return (all if kind == "and" else any)(holds(v) for v in c.get("values") or c.get("children") or [])
        return True
    if not all(holds(c) for c in recipe.get("neoforge:conditions") or []):
        return False
    parts = json.dumps({k: v for k, v in recipe.items() if k not in ("type", "result", "results", "neoforge:conditions")})
    return all(space in ("minecraft", "c", "neoforge", mod) for space in re.findall(r'"#?([a-z0-9_.-]+):[a-z0-9_./-]+"', parts))


def works_alone(g: Game, base: Base):
    told = QA / f"bins_{g.mod}.txt"
    if g.mods != g.mod or not told.is_file() or told.read_text(encoding="utf-8").strip() != g.bins:
        needed_mod_missing(g, base, named=False)
    made: dict[str, bool] = {}
    for p in (ROOT / "mods" / g.mod / "content/data").glob("*/recipe/**/*.json"):
        recipe = json.loads(p.read_text(encoding="utf-8"))
        result = recipe.get("result")
        item = (result.get("id") or result.get("item")) if isinstance(result, dict) else result
        if isinstance(item, str) and item.startswith(f"{g.mod}:"):
            made[item] = made.get(item, False) or usable_alone(recipe, g.mod)
    stuck = sorted(i for i, ok in made.items() if not ok)
    expect(not stuck, f"without other mods nothing makes {len(stuck)} of its {len(made)} items: {', '.join(stuck[:5])}")
    return f"started with no other mod, and all {len(made)} items that have a recipe can be made"


def textures(model: str, mod: str) -> set[str]:
    """Every texture a model of the mod shows, its parents' too; the particle is not seen on the block."""
    found: dict[str, str] = {}
    while model.startswith(f"{mod}:"):
        path = ROOT / "mods" / mod / "content/assets" / mod / "models" / f"{model.split(':')[1]}.json"
        if not path.is_file():
            break
        data = json.loads(path.read_text(encoding="utf-8"))
        for key, value in (data.get("textures") or {}).items():
            found.setdefault(key, value if isinstance(value, str) else value.get("sprite", ""))
        model = data.get("parent", "")
    return {v for k, v in found.items() if k != "particle" and not v.startswith("#")}


def own_textures(g: Game, base: Base):
    plain = []
    for b in base.ids:
        path = ROOT / "mods" / g.mod / "content/assets" / g.mod / "blockstates" / f"{b.split(':')[1]}.json"
        if not path.is_file():
            continue
        models = {d["model"] for d in probes.walk(json.loads(path.read_text(encoding="utf-8"))) if isinstance(d, dict) and isinstance(d.get("model"), str)}
        seen = set().union(*(textures(m, g.mod) for m in models)) if models else set()
        if any(m.startswith("minecraft:") for m in models) or (seen and all(t.startswith("minecraft:") or ":" not in t for t in seen)):
            plain.append(b)
    expect(not plain, f"only vanilla textures on {', '.join(plain[:5])}")
    return f"{len(base.ids)} blocks: none shows only vanilla textures"


def own_mobs(g: Game, base: Base):
    kinds = sorted((ROOT / "mods" / g.mod / "content/data").glob("*/horizon/entity_type/*.json"))
    expect(kinds, "it has no mobs: n/a")
    wrong = []
    for p in kinds:
        if (ROOT / "mods" / g.mod / "content/assets" / g.mod / "textures/entity" / f"{p.stem}.png").is_file():
            continue  # the mod draws it itself
        words = p.stem.split("_")
        template = json.loads(p.read_text(encoding="utf-8")).get("template")
        for n in range(len(words)):
            named = "minecraft:" + "_".join(words[n:])
            if "ummoned" in g.say(f"summon {named} 22 150 -4"):
                if template != named:
                    wrong.append(f"{p.stem} looks and acts like {template}")
                break
        g.say("kill @e[type=!player]")
    expect(not wrong, "; ".join(wrong[:5]))
    return f"{len(kinds)} mobs: each is built from the mob it is named after, or has a look of its own"


class Studio:
    """A lit white room, to compare pictures of one thing with each other."""

    AT = (22, 180, 22)

    def __init__(self, g: Game):
        self.g, (x, y, z) = g, self.AT
        g.say(f"tp @s {x + 0.5} {y + 1} {z - 9}")
        g.wait(40)
        for shape in (f"{x - 5} {y - 1} {z - 6} {x + 5} {y + 5} {z + 3} minecraft:white_concrete",
                      f"{x - 4} {y} {z - 5} {x + 4} {y + 4} {z + 2} minecraft:air",
                      f"{x - 4} {y + 5} {z - 5} {x + 4} {y + 5} {z + 2} minecraft:sea_lantern"):
            g.say(f"fill {shape}")
        g.ctl("camera", "pose", x + 0.5, y + 1.7, z - 2.6, 0, 20, "--fov", 60)
        g.ctl("options-set", "chatVisibility", 2)
        g.wait(20)
        self.empty, self.again = self.photo("empty"), self.photo("again")
        expect(not self.differ(self.empty, self.again), "two pictures of the empty room differ: the test cannot compare")

    def photo(self, name: str):
        from PIL import Image
        path = self.g.work / f"studio_{name}.png"
        path.unlink(missing_ok=True)
        self.g.ctl("screenshot", path)
        expect(path.is_file(), "the game takes no picture")
        whole = Image.open(path).convert("RGB")
        w, h = whole.size
        # The middle only: no popup, hand or hotbar, which change by themselves.
        return whole.crop((int(w * 0.35), int(h * 0.2), int(w * 0.65), int(h * 0.85))).resize((192, 234))

    def differ(self, a, b, still=None) -> bool:
        """Whether two pictures differ by more than `still`, two pictures of the same thing."""
        from PIL import ImageChops

        def changed(p, q):
            red, green, blue = ImageChops.difference(p, q).split()
            return sum(ImageChops.lighter(ImageChops.lighter(red, green), blue).histogram()[25:])
        return changed(a, b) > 2 * changed(*(still or (self.empty, self.again))) + 60

    def stand(self, item: str, slot: str):
        """A picture of an armour stand that wears the item."""
        x, y, z = self.AT
        self.g.say("kill @e[type=!player]")
        worn = f'equipment:{{{slot}:{{id:"{item}",count:1}}}}' if item else ""
        self.g.say(f"summon armor_stand {x + 0.5} {y} {z + 0.5} {{Rotation:[180f,0f]{',' + worn if worn else ''}}}")
        self.g.wait(12)
        return self.photo("stand")

    def close(self):
        self.g.say("kill @e[type=!player]")
        self.g.say("setblock {} {} {} minecraft:air".format(*self.AT))
        self.g.ctl("camera", "off")
        self.g.ctl("options-set", "chatVisibility", 0)


def own_armour(g: Game, base: Base):
    parts = {"helmet": "head", "chestplate": "chest", "leggings": "legs", "boots": "feet"}
    worn = []
    for p in sorted((ROOT / "mods" / g.mod / "content/data").glob("*/horizon/item/*.json")):
        data = json.loads(p.read_text(encoding="utf-8"))
        template = str(data.get("template", ""))
        slot = ((data.get("components") or {}).get("minecraft:equippable") or {}).get("slot")
        slot = slot or next((s for part, s in parts.items() if template.endswith("_" + part)), None)
        if slot in parts.values():
            worn.append((f"{g.mod}:{p.stem}", slot, template if template.endswith(tuple(parts)) else ""))
    expect(worn, "it has no armour: n/a")
    room = Studio(g)
    plain, same = {}, []
    for item, slot, template in worn:
        for vanilla in {"", template}:
            if (vanilla, slot) not in plain:
                plain[vanilla, slot] = room.stand(vanilla, slot)
        shown = room.stand(item, slot)
        same += [f"{item} looks like {v or 'nothing'}" for v in sorted({"", template}) if not room.differ(shown, plain[v, slot])]
    room.close()
    expect(not same, f"{len(same)} worn pieces have no look of their own: {'; '.join(same[:5])}")
    return f"{len(worn)} worn pieces: each looks different from bare and from the vanilla piece"


def fluids_seen(g: Game, base: Base):
    sheets = (ROOT / "mods" / g.mod / "content/assets" / g.mod / "textures/block").glob("*_still.png")
    fluids = [f"{g.mod}:{p.stem.removesuffix('_still')}" for p in sheets] + ["minecraft:water", "minecraft:lava"]
    room, spot, unseen, tanks = None, " ".join(map(str, Studio.AT)), [], 0
    g.say("tp @s 22 181 13")
    g.wait(40)
    for b in base.ids:
        g.say(f"setblock {spot} minecraft:air")
        g.say(f'setblock {spot} {b}{{fluids:[{{Fluid:"minecraft:water",Amount:4000}}]}}')
        if "minecraft:water" not in g.say(f"data get block {spot} fluids"):
            continue
        room = room or Studio(g)
        g.say(f"setblock {spot} minecraft:air")
        g.say(f"setblock {spot} {b}")
        g.wait(30)
        empty, seen = room.photo("tank"), {}
        g.wait(25)
        still = (empty, room.photo("tank"))
        for fluid in fluids:
            g.say(f"setblock {spot} minecraft:air")
            g.say(f'setblock {spot} {b}{{fluids:[{{Fluid:"{fluid}",Amount:4000}}]}}')
            g.wait(40)
            if fluid in g.say(f"data get block {spot} fluids"):
                seen[fluid] = room.differ(room.photo("tank"), empty, still)
        if any(seen.values()) or "tank" in b.split(":")[1]:
            tanks += 1
            unseen += [f"{b} with {fluid}" for fluid, ok in seen.items() if not ok]
    if room:
        room.close()
    expect(not unseen, f"looks empty: {', '.join(unseen[:5])}")
    expect(tanks, "no block of it shows a fluid: n/a")
    return f"{tanks} blocks show a fluid: {', '.join(fluids)} are each seen in them"


CHECKS = {"1": same_slot, "2": gone_with_an_item, "3": broken_while_open, "6": killed_in_save, "7": older_version, "8": removed_and_back, "10": bad_values, "16": every_click, "18": moved_and_blown_up,
          "27": needed_mod_missing, "31": lowest_and_highest, "36": dead_with_a_screen, "37": no_hands, "44": base_blown_up, "45": redstone_clock,
          "51": works_alone, "52": own_mobs, "53": own_armour, "54": fluids_seen, "55": own_textures}
# Every contract scenario again at this x,z. Each patch of the first crosses z = 0, at negative x.
PLACES = {"32": ("-20000,-2", "at negative x and across z = 0"), "33": ("10000000,1024", "10 million blocks out")}


def record(mod: str, found: dict[str, dict]):
    path = ROOT / "planning" / "mods" / f"{mod}.final.json"
    with WRITING:
        merged = (json.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}) | found
        order = sorted(merged, key=lambda k: (k.startswith("u"), int(k.lstrip("u"))))
        path.write_text(json.dumps({k: merged[k] for k in order}, indent=1) + "\n", encoding="utf-8", newline="\n")


def play_checks(mods: str, bins: str, wanted: list[str]) -> dict[str, dict]:
    found = {}
    g = Game(mods, bins)
    try:
        base = Base(g)
        for key in wanted:
            began = time.time()
            try:
                how = CHECKS[key](g, base)
                if how is None:  # left to an agent
                    continue
                found[key] = {"result": "pass", "how": f"final_run.py: {how}"}
            except Failed as e:
                text = str(e)
                found[key] = {"result": "n/a", "why": text[:-5]} if text.endswith(": n/a") else {"result": "fail", "how": text}
                if found[key]["result"] == "fail":  # the next test starts from a game of its own
                    g.kill(g.pids())
                    g.launch()
            if key in FILLED and base.unfilled and found[key]["result"] != "fail":
                del found[key]
                print(f"{key}: left to an agent, the other blocks are fine; these refuse the test item: {', '.join(base.unfilled)}", flush=True)
                continue
            record(g.mod, {key: found[key]})
            print(f"{key}: {found[key]['result']} ({time.time() - began:.0f} s)"
                  + (f" {found[key]['how']}" if found[key]["result"] == "fail" else ""), flush=True)
    finally:
        for one in (g, getattr(g, "friend", g)):
            one.kill(one.pids())
    return found


def run_scenarios(mods: str, bins: str, label: str, names: list[str], at: str = "0,1024") -> tuple[set[str], set[str]]:
    """Plays the named contract scenarios; which of them ran and which failed."""
    mod, *others = mods.split("+")
    listed = QA / f"final_{mod}_{label}.txt"
    listed.write_text("\n".join(names) + "\n", encoding="utf-8")

    def play(mode: str, part: str) -> tuple[set[str], set[str]]:
        run = f"final_{mod}_{label}_{mode}_{part[0]}"
        trace, report = QA / f"trace_{run}.jsonl", QA / f"part_{run}.json"
        for old in (trace, report):
            old.unlink(missing_ok=True)
        subprocess.run([sys.executable, str(ROOT / "scripts/qa/run_part.py"), mod, bins, part, "--name", run, "--only", f"@{listed}",
                        "--rate", "60", *(["--with", ",".join(others)] if others else []), f"--{mode}"],
                       cwd=ROOT, capture_output=True, env={**os.environ, "REKKIT_SCENARIOS_AT": at})
        lines = trace.read_text(encoding="utf-8").splitlines() if trace.is_file() else []
        errors = json.dumps(json.loads(report.read_text(encoding="utf-8")).get("errors", [])) if report.is_file() else ""
        # No report: the game died, so nothing it played counts.
        return ({json.loads(line)[0] for line in lines if line.endswith("]")} if report.is_file() else set(),
                {n for n in names if json.dumps(n)[1:-1] in errors})

    with ThreadPoolExecutor(3) as pool:
        played = list(pool.map(lambda one: play(*one), (("headless", "1/2"), ("headless", "2/2"), ("drawn", "1/1"))))
    ran, failed = (set().union(*sets) for sets in zip(*played))
    return ran, failed


def contract_scenarios(mod: str) -> list[dict]:
    return [s for p in sorted((ROOT / "planning" / "mods" / f"{mod}.contract").glob("*.json"))
            for s in json.loads(p.read_text(encoding="utf-8")).get("scenarios") or []]


def play_places(mods: str, bins: str, wanted: list[str]) -> dict[str, dict]:
    mod = mods.split("+")[0]
    here = set(mods.split("+"))
    every = {s["name"]: s for s in contract_scenarios(mod) if s["name"]}
    names = sorted(n for n, s in every.items() if here.issuperset(s.get("with", [])) and not here & set(s.get("without", [])))
    skipped = f", {len(every) - len(names)} more need other mods" if len(names) < len(every) else ""
    found = {}
    for key in wanted if names else []:
        at, where = PLACES[key]
        ran, failed = run_scenarios(mods, bins, key, names, at)
        bad = sorted(failed | (set(names) - ran))
        shaky = ""
        if 0 < len(bad) <= 10:  # once more, without the rest: several games at once can make a timed step late
            ran, failed = run_scenarios(mods, bins, key + "again", bad, at)
            still = sorted(failed | (set(bad) - ran))
            shaky = f"; passed only when played alone: {', '.join(n for n in bad if n not in still)}" if len(still) < len(bad) else ""
            bad = still
        found[key] = ({"result": "fail", "how": f"{len(bad)} of {len(names)} scenarios fail {where}, first: {bad[0]}"} if bad
                      else {"result": "pass", "how": f"final_run.py: all {len(names)} scenarios {where}{skipped}{shaky}"})
        print(f"{key}: {found[key]['result']}" + (f" {found[key]['how']}" if bad else ""), flush=True)
        record(mod, {key: found[key]})
    return found


def play_scenarios(mods: str, bins: str, only: set[str]) -> dict[str, dict]:
    mod = mods.split("+")[0]
    proves: dict[str, list[str]] = {}
    for s in contract_scenarios(mod):
        for key in [s["final"]] if isinstance(s.get("final"), str) else s.get("final") or []:
            if not only or key in only:
                proves.setdefault(str(key), []).append(s["name"])
    if not proves:
        return {}
    ran, failed = run_scenarios(mods, bins, "own", sorted({n for ns in proves.values() for n in ns}))
    found = {}
    for key, ns in proves.items():
        bad = [n for n in ns if n in failed or n not in ran]
        found[key] = {"result": "fail", "how": f"scenario failed or never ran: {bad[0]}"} if bad else {"result": "pass", "scenario": ns[0]}
        print(f"{key}: {found[key]['result']}" + (f" {found[key]['how']}" if bad else ""), flush=True)
    record(mod, found)
    return found


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    args = sys.argv[1:]
    if not args or args[0].startswith("-"):
        print(__doc__)
        return 2
    mods = args[0]
    mod = mods.split("+")[0]
    if mod in final_tests.THEIRS:
        print(f"{mod} is not ours: it is not tested, only added to the packs.")
        return 0
    only = set(args[args.index("--only") + 1].split(",")) if "--only" in args else set()
    final_tests.read_tests(mod)
    told = QA / f"bins_{mods}.txt"
    if "--bins" not in args and not told.is_file():
        print(f"No build of {mods}: bash scripts/qa/native_build.sh {mods}")
        return 2
    bins = args[args.index("--bins") + 1] if "--bins" in args else told.read_text(encoding="utf-8").strip()
    found = play_scenarios(mods, bins, only)
    results = ROOT / "planning" / "mods" / f"{mod}.final.json"
    meant = {k for k, r in json.loads(results.read_text(encoding="utf-8")).items() if r.get("meant")} if results.is_file() else set()
    wanted = [k for k in (*CHECKS, *PLACES) if (k in only if only else k not in meant) and k not in found]
    checks, places = [k for k in wanted if k in CHECKS], [k for k in wanted if k in PLACES]
    if checks:  # alone: one of them measures the game's speed
        found |= play_checks(mods, bins, checks)
    with ThreadPoolExecutor() as pool:  # the harness limits how many games run at once
        for one in pool.map(lambda key: play_places(mods, bins, [key]), places):
            found |= one
    todo = [line.split(".")[0] for line in final_tests.left(mod)]
    print(f"{mod}: {sum(r['result'] == 'fail' for r in found.values())} failed, {len(todo)} left: {' '.join(todo)}")
    return int(any(r["result"] == "fail" for r in found.values()))


if __name__ == "__main__":
    sys.exit(main())
