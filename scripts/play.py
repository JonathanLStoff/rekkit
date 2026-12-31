#!/usr/bin/env python3
"""Play Horizon with Rekkit mods: the human's look at a finished port.

Uses the newest build with the mods' code (scripts/qa/native_build.sh makes it) and refuses one that is older than the
mods' files; mods without code need none. Then opens Horizon in a window with the
chosen mods (default: every mod) in a game folder that is kept between runs, target/play/<mods>/.
A new world, "Rekkit test" (creative), gets a showcase plot first: every block of every mod placed
in a row per mod at y=100, from x=0. Close the game window when done; run it again to come back.

Usage:
  make play MOD=rustpower_2         one mod
  make play                         every mod
  make playtest                     compile & play every mod in the playtest phase at once
  make playtest LIST=1              list mods currently in the playtest phase
<<<<<<< HEAD
  make play-completed               the same with every mod you already approved as well (LIST=1 lists them)
  python3 scripts/play.py [--playtest | --completed] [--mod a,b] [--build] [--fresh] [--offscreen]
=======
  python3 scripts/play.py [--playtest] [--mod a,b] [--build] [--fresh] [--offscreen]
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import e2e_harness as h  # noqa: E402
<<<<<<< HEAD
import look_checks  # noqa: E402
import mod_claim  # noqa: E402
=======
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
import mod_license  # noqa: E402
import pack_mod  # noqa: E402

PLAY = h.TARGET_ROOT / "play"
WORLD = "Rekkit test"
SHOWCASE_STAGES = {"2_clear_plot", "2_floor_plot", "2_plot_ready", "2_place_mod_block", "2_block_lands"}
ADDON_DEPS: dict[str, tuple[str, ...]] = {
    "extra_rustpipes": ("buildrust",),
    "advanced_rustchines": ("inrustrialcraft_2",),
    "charging_rustbench": ("inrustrialcraft_2",),
    "chargerust_pads": ("inrustrialcraft_2",),
    "compact_solrust": ("inrustrialcraft_2",),
    "inrustrial_nuclear_control": ("inrustrialcraft_2",),
    "rustitation_suite": ("inrustrialcraft_2",),
    "ferris_bees": ("forustry",),
    "thaumrust_bees": ("forustry",),
    "genrustry": ("forustry",),
}


def discover_playtest_mods(all_dirs: list[Path]) -> list[str]:
<<<<<<< HEAD
    """Return sorted mod IDs currently in the playtest phase (brand_approved=true, human_approved!=true) that are
    finished: completed, unclaimed, and past texturing where this machine can texture at all."""

    done_file = h.ROOT / "tmp" / "qa" / "swarm-completed.txt"
    completed = set(done_file.read_text(encoding="utf-8").split()) if done_file.is_file() else set()
    ready: list[str] = []
    claimed = {mod for mod, c in mod_claim.fetch_claims().items() if not c["expired"]}
=======
    """Return sorted mod IDs currently in the playtest phase (brand_approved=true, human_approved!=true)."""
    ready: list[str] = []
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
    for d in all_dirs:
        if d.name == "example_mod":
            continue
        if not ((d / "hooks" / "Cargo.toml").is_file() and (d / "content" / "horizon-mod.toml").is_file()):
            continue
        rp = d / "rekkit-release.json"
        if not rp.is_file():
            continue
        try:
            rel = json.loads(rp.read_text(encoding="utf-8"))
        except ValueError:
            continue
        if rel.get("brand_approved") and not rel.get("human_approved"):
<<<<<<< HEAD
            # A claim means a worker is still on it, whatever its release flags say.
            aliases = mod_claim.mod_aliases(d.name)
            why = ("claimed, still being worked on" if claimed & aliases
                   else "not marked complete" if not completed & aliases
                   else "item textures pending" if rel.get("asset_status") == "pending"
                   else "art to redraw" if mod_needs_retexture(d.name)
                   else "")
            if why:
                print(f"[playtest] Skipping {d.name}: {why}", file=sys.stderr)
                continue
=======
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
            ready.append(d.name)
    return sorted(ready)


<<<<<<< HEAD
def discover_approved_mods(all_dirs: list[Path]) -> list[str]:
    """Return sorted mod IDs a person approved (human_approved=true) that have code here and nobody is working on."""
    claimed = {mod for mod, c in mod_claim.fetch_claims().items() if not c["expired"]}
    approved = []
    for d in all_dirs:
        rp = d / "rekkit-release.json"
        if not (rp.is_file() and (d / "hooks" / "Cargo.toml").is_file()
                and json.loads(rp.read_text(encoding="utf-8")).get("human_approved")):
            continue
        if claimed & mod_claim.mod_aliases(d.name):
            print(f"[play] Skipping {d.name}: approved, but claimed and being worked on", file=sys.stderr)
            continue
        approved.append(d.name)
    return approved


=======
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
def resolve_companion_deps(mod_ids: list[str], available: set[str]) -> list[str]:
    """Return sorted companion dependency mod IDs required by any mod in mod_ids."""
    chosen = set(mod_ids)
    deps: set[str] = set()
    for mid in mod_ids:
        for dep in ADDON_DEPS.get(mid, ()):
            if dep in available and dep not in chosen:
                deps.add(dep)
    return sorted(deps)


def find_bash() -> str:
    for cand in (
        shutil.which("bash"),
        r"C:\Program Files\Git\bin\bash.exe",
        r"C:\Program Files\Git\usr\bin\bash.exe",
    ):
        if cand and Path(cand).is_file():
            return str(cand)
    raise h.HarnessError("Git Bash (`bash`) not found on PATH; needed to run scripts/qa/native_build.sh.")


def mod_needs_retexture(mod_id: str) -> bool:
<<<<<<< HEAD
    """True when a mod still has textures the local model painted where its own script must draw (look_checks.art)."""
    return any(kind == "art" for _, kind, _, _ in look_checks.art(mod_id))
=======
    """True when a permission-required mod still has textures not yet generated by rd-flow-64."""
    if mod_license.is_open_source(mod_id):
        return False
    tex_root = h.MODS_ROOT / mod_id / "content" / "assets" / mod_id / "textures"
    if not tex_root.is_dir():
        return False
    all_rels = {
        p.relative_to(tex_root).as_posix()
        for p in tex_root.rglob("*.png")
        if not p.relative_to(tex_root).as_posix().startswith("gui/")
    }
    if not all_rels:
        return False
    state_file = h.ROOT / "tmp" / "qa" / f"rdflow-{mod_id}.json"
    if not state_file.is_file():
        return True
    try:
        done = set(json.loads(state_file.read_text(encoding="utf-8")))
    except ValueError:
        return True
    return bool(all_rels - done)
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819


def run_native_build(hooked_ids: list[str]) -> None:
    bash = find_bash()
    joined = "+".join(hooked_ids)
    print(f"[play] Compiling native Horizon build with {len(hooked_ids)} mod(s): {', '.join(hooked_ids)}", flush=True)
    r = subprocess.run([bash, "scripts/qa/native_build.sh", joined], cwd=h.ROOT)
    if r.returncode != 0:
        raise h.HarnessError(f"native_build.sh failed (exit {r.returncode}) for: {joined}")


def harness_args(args: argparse.Namespace) -> argparse.Namespace:
    return argparse.Namespace(bin_dir=args.bin_dir, horizon_rev=args.horizon_rev, rebuild=args.rebuild,
                              resources=args.resources, prepare=args.prepare, minecraft_dir=args.minecraft_dir,
                              server_jar=args.server_jar)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--mod", action="append", help="Mod id(s), comma-separated (default: every mod)")
    parser.add_argument("--playtest", action="store_true",
                        help="Select every mod in the playtest phase (brand_approved=true, human_approved=false), compile them together, and launch")
<<<<<<< HEAD
    parser.add_argument("--completed", action="store_true", help="--playtest plus every approved mod (human_approved=true)")
=======
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
    parser.add_argument("--list", action="store_true", help="Print selected playtest mods and exit without building or launching")
    parser.add_argument("--build", action="store_true", help="Automatically compile a combined native build via scripts/qa/native_build.sh if missing/stale")
    parser.add_argument("--no-deps", action="store_true", help="With --playtest, do not auto-include companion base mods (e.g. buildrust, inrustrialcraft_2)")
    parser.add_argument("--exclude", action="append", default=[], help="Mod id(s) to exclude, comma-separated")
    parser.add_argument("--fresh", action="store_true", help="Start over with a new game folder and world")
    parser.add_argument("--offscreen", action="store_true", help="No window (for checking this command itself)")
    parser.add_argument("--prepare", action=argparse.BooleanOptionalAction, default=True,
                        help="Build missing resources from your Minecraft 26.4.1 install (default: True)")
    parser.add_argument("--resources", type=Path,
                        help="Prepared resources (default: target/e2e/source/<rev12>/.local/horizon-client/26.4.1)")
    parser.add_argument("--minecraft-dir", help="Official launcher game directory")
    parser.add_argument("--server-jar", help="Minecraft 26.4.1 server jar")
    parser.add_argument("--bin-dir", type=Path, help="Prebuilt horizon-client and horizon-ctl")
    parser.add_argument("--horizon-rev", default="submodule", help="Horizon commit to build (default: submodule)")
    parser.add_argument("--rebuild", action="store_true", help="Ignore the cached build for this mod set")
    args = parser.parse_args()

    all_dirs = sorted(p for p in h.MODS_ROOT.iterdir() if p.is_dir() and (p / "Cargo.toml").is_file())
    available_ids = {p.name for p in all_dirs}
    excludes = {m.strip() for raw in (args.exclude or []) for m in raw.split(",") if m.strip()}
    playtest_ids: list[str] = []
    companion_ids: list[str] = []

<<<<<<< HEAD
    approved_ids: list[str] = []

    if args.playtest or args.completed:
        args.playtest = args.build = True
        if args.completed:
            approved_ids = [m for m in discover_approved_mods(all_dirs) if m not in excludes]
        playtest_ids = [m for m in discover_playtest_mods(all_dirs) if m not in excludes]
        if not playtest_ids and not approved_ids:
            print("[playtest] No mods currently waiting in the playtest phase (brand_approved=true, human_approved=false).")
            return 0
        if not args.no_deps:
            companion_ids = [m for m in resolve_companion_deps(playtest_ids + approved_ids, available_ids) if m not in excludes]
        selected_ids = playtest_ids + approved_ids + companion_ids
=======
    if args.playtest:
        args.build = True
        playtest_ids = [m for m in discover_playtest_mods(all_dirs) if m not in excludes]
        if not playtest_ids:
            print("[playtest] No mods currently waiting in the playtest phase (brand_approved=true, human_approved=false).")
            return 0
        if not args.no_deps:
            companion_ids = [m for m in resolve_companion_deps(playtest_ids, available_ids) if m not in excludes]
        selected_ids = playtest_ids + companion_ids
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
        if args.list:
            sys.path.insert(0, str(h.ROOT / "scripts" / "qa"))
            import rd_flow_retexture as rdf  # noqa: E402
            print(f"Mods in playtest phase ({len(playtest_ids)}):")
            for mid in playtest_ids:
                if mod_license.is_open_source(mid):
                    status = "open-source (upstream art)"
                else:
<<<<<<< HEAD
                    tex_state = "art to redraw (make contract-check)" if mod_needs_retexture(mid) else "custom art ready"
                    status = f"permission-required · {tex_state}"
                print(f"  - {mid:26s} [{status}]")
            if approved_ids:
                print(f"Approved mods ({len(approved_ids)}): {', '.join(approved_ids)}")
=======
                    theme = rdf.theme_for_mod(mid)
                    tex_state = "pending workit rd-flow-64" if mod_needs_retexture(mid) else "custom art ready"
                    status = f"permission-required · theme={theme} · {tex_state}"
                print(f"  - {mid:26s} [{status}]")
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
            if companion_ids:
                print(f"Auto-loaded companion deps ({len(companion_ids)}): {', '.join(companion_ids)}")
            return 0
        args.mod = [",".join(selected_ids)]
    elif args.list:
        dirs_preview = [d for d in h.selected_mods(args.mod, all_dirs) if d.name not in excludes]
        print(f"Selected mods ({len(dirs_preview)}): {', '.join(d.name for d in dirs_preview)}")
        return 0

    try:
        dirs = [d for d in h.selected_mods(args.mod, all_dirs) if d.name not in excludes]
        if not dirs:
            raise h.HarnessError("No mods selected after applying --exclude.")
        for d in dirs:
            try:
                pack_mod.process_mod(d, pack=True)
            except pack_mod.ValidationError as exc:
                if not (args.playtest and (d / "hooks" / "Cargo.toml").is_file()):
                    raise
                print(f"[play] {d.name} does not validate right now, playing what was last built: {exc}", file=sys.stderr)
        specs = [h.discover_mod_spec(d) for d in dirs]
        hargs = harness_args(args)
        sub = h.ensure_submodule(fetch=False)
        hooked_ids = [s["id"] for s in specs if (h.MODS_ROOT / s["id"] / "hooks" / "Cargo.toml").is_file()]
<<<<<<< HEAD
        if hargs.bin_dir is None and hooked_ids:
            if not (args.rebuild and args.build):
                try:
                    hargs.bin_dir = h.hooks_build(specs, current=True)
                except h.HarnessError:
                    if not args.build:
                        raise
            if hargs.bin_dir is None:
                try:
                    run_native_build(hooked_ids)
                except h.HarnessError as exc:
                    print(f"[play] {exc}\n[play] Trying the last build that worked instead.", file=sys.stderr)
                # Not current=True: workers edit the sources while the build compiles.
                hargs.bin_dir = h.hooks_build(specs)
=======
        if hargs.bin_dir is None:
            if args.rebuild and args.build and hooked_ids:
                run_native_build(hooked_ids)
                hargs.bin_dir = h.hooks_build(specs, current=True)
            else:
                try:
                    hargs.bin_dir = h.hooks_build(specs, current=True)
                except h.HarnessError:
                    if not (args.build and hooked_ids):
                        raise
                    run_native_build(hooked_ids)
                    hargs.bin_dir = h.hooks_build(specs, current=True)
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
        bins, rev = h.prepare_build(specs, hargs, sub)
        if args.bin_dir is None and hargs.bin_dir:
            print(f"[play] Using the build with the mods' code: {bins}")
            rev = h.build_revision(args.horizon_rev, specs, sub)  # whose prepared resources it plays with
        resources = h.resources_for(rev, hargs)
    except (h.HarnessError, pack_mod.ValidationError) as exc:
        print(f"[play] {exc}", file=sys.stderr)
        if "out of date" in str(exc):
            print("[play] To play that older build as it is: --bin-dir <its folder>", file=sys.stderr)
        return 1

    names = [s["id"] for s in specs]
<<<<<<< HEAD
    key = "completed" if args.completed else "playtest" if args.playtest else (names[0] if len(names) == 1 else "all" if len(names) == len(all_dirs) else "-".join(names)[:60])
=======
    key = "playtest" if args.playtest else (names[0] if len(names) == 1 else "all" if len(names) == len(all_dirs) else "-".join(names)[:60])
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
    home = PLAY / key
    if args.fresh:
        shutil.rmtree(home, ignore_errors=True)
    (home / ".local" / "horizon-client").mkdir(parents=True, exist_ok=True)
    link = home / ".local" / "horizon-client" / h.GAME_VERSION
    if link.is_symlink() or link.exists():
        if link.resolve() != resources.resolve():
            link.unlink() if link.is_symlink() else os.rmdir(link)
    if not link.exists():
        h.link_dir(resources, link)
    if not (home / "options.txt").is_file():
        (home / "options.txt").write_text("onboardAccessibility:false\n", encoding="utf-8")
    (home / "horizon-extras.txt").write_text("agentControl:true\n", encoding="utf-8")
    mods_dir = home / "horizon-mods"
    shutil.rmtree(mods_dir, ignore_errors=True)
    mods_dir.mkdir()
    for spec in specs:
        if (bins / "horizon-native-mods" / spec["id"]).is_dir():
            continue  # built into the game; a second copy is refused
        hmod = h.TARGET_ROOT / "mods" / spec["id"] / "horizon-mod" / f"{spec['id']}.hmod"
        shutil.copy2(hmod, mods_dir / hmod.name)
    (home / "horizon-mods.txt").write_text("".join(f"mod.{n}:true\n" for n in names), encoding="utf-8")

    env = os.environ.copy()
    for var in ("HORIZON_LAUNCHER_HOME", "XDG_DATA_HOME", "XDG_CONFIG_HOME"):
        (home / var.lower()).mkdir(exist_ok=True)
        env[var] = str(home / var.lower())
    env.update({"HORIZON_HOME": str(home), "HORIZON_TELEMETRY_URL": "off", "HORIZON_LAUNCHER_NO_SELF_UPDATE": "1",
                "HORIZON_NO_DISCORD": "1"})
    # A short socket path: Unix sockets are capped at about 104 bytes.
    sock_dir = Path("/tmp" if os.name == "posix" else h.tempfile.gettempdir()) / f"rk-play-{hashlib.sha1(str(home).encode()).hexdigest()[:8]}"
    sock_dir.mkdir(exist_ok=True)
    ctl = h.Ctl(bins / f"horizon-ctl{h.EXE}", sock_dir / ("c.json" if os.name == "nt" else "c.sock"), home, env)

    print(f"[play] Opening Horizon {rev[:12]} with {', '.join(names)} (game folder {home})")
    launch = ["launch", "--game", bins / f"horizon-client{h.EXE}", "--world", WORLD, "--creative", "--wait",
              "--resources", resources] + (["--offscreen"] if args.offscreen else [])
    code, reply = ctl(*launch, timeout=900)
    if code or "error" in reply:
        print(f"[play] The game did not start: {json.dumps(reply)}", file=sys.stderr)
        return 1

    marker = home / ".showcase.json"
    if not marker.is_file() or json.loads(marker.read_text(encoding="utf-8")).get("mods") != names:
        print("[play] Placing every block on the showcase plot")
        for plot, spec in enumerate(specs):
            for step in h.build_action_plan(spec, plot_index=plot):
                if step.get("stage") in SHOWCASE_STAGES:
                    ctl(*h.step_words(step, home), timeout=120)
        marker.write_text(json.dumps({"mods": names}), encoding="utf-8")
    ctl("tp", 0.5, 100, -3.5)

    if args.offscreen:
        ctl("quit", timeout=60)
        print("[play] Checked offscreen and closed.")
        return 0
    if args.playtest:
        print(f"\n[playtest] Horizon is open in \"{WORLD}\" with {len(playtest_ids)} playtest mod(s)"
<<<<<<< HEAD
              + (f" and {len(approved_ids)} approved mod(s)" if approved_ids else "")
=======
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
              + (f" (+ {len(companion_ids)} companion dep(s): {', '.join(companion_ids)})" if companion_ids else "") + ".")
        print("[playtest] Every block is laid out in rows at y=100 from x=0. After testing any mod, greenlight it:")
        for mid in playtest_ids:
            print(f"  make greenlight MOD={mid}")
    else:
        print(f"[play] Horizon is open in world \"{WORLD}\": every block is on the showcase plot in front of you "
              f"(one row per mod, from x=0, y=100). Close the window when you are done; `make play"
              f"{' MOD=' + ','.join(names) if key != 'all' else ''}` brings you back.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
