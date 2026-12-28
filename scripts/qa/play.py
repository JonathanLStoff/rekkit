#!/usr/bin/env python3
"""play.py start MOD BINS [draw]: opens one game with the mod and leaves it running; play.py stop ends it.
MOD may be several, joined with + (rustpower_2+buildrust), as native_build.sh built them.
play.py do 'words...' ['words...' ...]: horizon-ctl commands, one reply a line ("/x" is chat command x; "~n" waits n ticks).
"> X Y Z [FEET]" stands north of a block (two away, feet at height FEET or two below it) and right-clicks it; "slot N [right] [shift]" clicks a slot of the
open menu (0-35 the player's, the menu's own from 300); "slots" lists the open menu in one line,
"close" closes it.
PLAY=<name> in the environment keeps a second game apart from the first.
PLAY_KEYS="key.<mod>.<id>:<key>\n" binds a mod's key to one horizon-ctl can press (it knows no F7)."""
import json
import os
import shlex
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import e2e_harness as h
import e2e_probes as probes

STATE = ROOT / "tmp" / "qa" / f"play{os.environ.get('PLAY', '')}.json"
STATE.parent.mkdir(parents=True, exist_ok=True)

if sys.argv[1] == "start":
    mod, bins = sys.argv[2], Path(sys.argv[3]).resolve()
    big = Path("X:/rekkit-build")  # a game folder is 300 MB and stays for its logs
    work = Path(tempfile.mkdtemp(prefix="rekkit-play-", dir=big if big.is_dir() else None)).resolve()
    sock_dir = Path("/tmp") if Path("/tmp").is_dir() else Path(tempfile.gettempdir())
    sock = Path(tempfile.mkdtemp(prefix="rk-", dir=str(sock_dir))) / ("c.json" if os.name == "nt" else "c.sock")
    res = next(h.checkout.shared("target/e2e/source").glob("*/.local/horizon-client/26.*"))
    (work / ".local/horizon-client").mkdir(parents=True)
    h.link_dir(res, work / ".local/horizon-client" / res.name)
    (work / "options.txt").write_text("onboardAccessibility:false\n", encoding="utf-8")
    (work / "horizon-extras.txt").write_text("agentControl:true\n", encoding="utf-8")
    (work / "horizon-mods").mkdir()
    for one in mod.split("+"):
        if not (bins / "horizon-native-mods" / one).is_dir():  # else the launcher built it into the game
            hm = ROOT / f"mods/{one}/target/horizon-mod/{one}.hmod"
            (work / "horizon-mods" / hm.name).write_bytes(hm.read_bytes())
    on = "".join(f"mod.{one}:true\n" for one in mod.split("+"))
    (work / "horizon-mods.txt").write_text(on + os.environ.get("PLAY_KEYS", ""), encoding="utf-8")
    env = {
        "HORIZON_HOME": str(work),
        "HORIZON_NO_AUDIO": "1",
        "HORIZON_TELEMETRY_URL": "off",
        "HORIZON_LAUNCHER_NO_SELF_UPDATE": "1",
        "HORIZON_NO_DISCORD": "1",
    }
    for k in ("HORIZON_LAUNCHER_HOME", "XDG_DATA_HOME", "XDG_CONFIG_HOME"):
        (work / k.lower()).mkdir()
        env[k] = str(work / k.lower())
    STATE.write_text(json.dumps({"work": str(work), "sock": str(sock), "env": env, "bins": str(bins), "res": str(res)}), encoding="utf-8")

st = json.loads(STATE.read_text(encoding="utf-8"))
ctl = h.Ctl(Path(st["bins"]) / f"horizon-ctl{h.EXE}", Path(st["sock"]), Path(st["work"]), {**os.environ, **st["env"]})
if sys.argv[1] == "start":
    print(ctl("launch", "--game", Path(st["bins"]) / f"horizon-client{h.EXE}", "--world", "PLAY", "--creative",
              "--offscreen" if "draw" in sys.argv else "--headless", "--wait", "--resources", st["res"], timeout=300))
elif sys.argv[1] == "stop":
    print(ctl("quit", timeout=60))
else:
    def slots():
        menu = ctl("menu")[1]
        name = lambda s: f"{s['item'].split(':')[-1]} x{s['count']}" if s else "-"
        listed = ", ".join(f"{s['slot']}: {name(s['stack'])}" for s in menu.get("slots", []))
        print("slots =>", listed or menu.get("screen"), "| hand:", name(menu.get("carried")))

    for line in sys.argv[2:]:
        first, *rest = line.split()
        if first == ">":
            x, y, z, feet = map(int, [*rest, int(rest[1]) - 2][:4])
            # "facing" aims from the feet, 1.62 below the eyes.
            for words in (["command", f"tp @s {x + 0.5} {feet} {z - 2} facing {x + 0.5} {y - 1.12:.2f} {z}.0"], ["wait", 3],
                          ["mouse", "right", "click"], ["wait", 10]):
                reply = ctl(*words, timeout=60)[1]
                if "error" in reply:
                    print(line, "=>", reply["error"])
            continue
        if first == "slot":
            reply = probes._click_slot_real(ctl, int(rest[0]), right="right" in rest, shift="shift" in rest)[1]
            ctl("wait", 4)
            if "error" in reply:
                print(line, "=>", reply["error"])
            continue
        if first == "close":  # the open screen; Escape without one would pause the game, and every wait with it
            if ctl("ui")[1].get("screen") in ("container", "inventory"):
                ctl("key", "escape", "tap")
            continue
        if first == "slots":
            slots()
            continue
        words = (
            ["wait", line[1:]] if line.startswith("~") and line[1:].isdigit()
            else ["command", line[1:]] if line.startswith("/")
            else shlex.split(line)
        )
        code, r = ctl(*words, timeout=60)
        if words[0] != "wait":
            print(line[:90], "=>", json.dumps(r.get("chat") if words[0] == "command" and "chat" in r else r)[:900])
