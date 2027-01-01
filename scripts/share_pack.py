#!/usr/bin/env python3
"""Make one .zip of every mod that a friend drops on the Horizon launcher, for internal sharing.

python scripts/share_pack.py <out.zip>

Takes the builds in the draft release `internal-original-art` (what rekkit-internal.mrpack holds), makes an instance of
them with the launcher, exports it, and imports the export again to check it. The instances live in a temporary launcher
home, so the player's own Horizon is not touched and none of their settings are in the file.
It holds other authors' artwork and mods: share it privately, never publish it.
"""
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

import checkout
import internal_pack
import release_plan

LAUNCHER = Path(os.environ.get("REKKIT_BUILD_ROOT") or checkout.shared("target/rekkit-build")) / "horizon-target" / "debug" / (
    "horizon-launcher.exe" if os.name == "nt" else "horizon-launcher")


def launcher(home, *words):
    env = {**os.environ, "HORIZON_LAUNCHER_HOME": str(home / "launcher"), "HORIZON_HOME": str(home / "game"),
           "HORIZON_TELEMETRY_URL": "off", "HORIZON_LAUNCHER_NO_SELF_UPDATE": "1", "HORIZON_NO_DISCORD": "1"}
    run = subprocess.run([LAUNCHER, "instance", *words, "--json"], env=env, capture_output=True, text=True, encoding="utf-8")
    if run.returncode:
        sys.exit(f"horizon-launcher instance {words[0]} failed:\n{run.stderr or run.stdout}")
    return run.stdout


def imported(home, file):
    """The instance the launcher makes of a file: its id and the mods in it that are turned on."""
    said = launcher(home, "import", str(file))
    made = json.loads(said[said.index("{"):])
    folder = Path(made["home"])
    on = {line[4:-5] for line in (folder / "horizon-mods.txt").read_text(encoding="utf-8").split() if line.endswith(":true")}
    return made["id"], on & internal_pack.ours(folder / "horizon-mods").keys()


def main():
    out = Path(sys.argv[1]).resolve()
    if not LAUNCHER.is_file():
        sys.exit(f"no launcher at {LAUNCHER}: run scripts/qa/native_build.sh once, which builds it")
    with tempfile.TemporaryDirectory(prefix="rekkit-share-") as temp:
        temp = Path(temp)
        subprocess.run(["gh", "release", "download", release_plan.INTERNAL_DRAFT, "-p", "*.hmod", "-D", str(temp / "mods")],
                       cwd=checkout.ROOT, check=True)
        count = internal_pack.pack(temp / "mods", temp / "pack.mrpack")
        made, _ = imported(temp / "make", temp / "pack.mrpack")
        launcher(temp / "make", "export", made, "--format", "zip", "--out", str(out))
        _, on = imported(temp / "check", out)
    if len(on) != count:
        out.unlink()
        sys.exit(f"the export held {len(on)} of {count} mods, so it was deleted")
    print(f"{out}: {count} mods, {out.stat().st_size >> 20} MiB. Drop it on the Horizon launcher, then build and play the new instance.")


if __name__ == "__main__":
    main()
