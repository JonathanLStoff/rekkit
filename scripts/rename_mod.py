#!/usr/bin/env python3
"""Suggest a Rust-themed name for a completed mod and perform a full rename.

When a mod completes final non-human testing, this script suggests a Rust-pun name
(e.g. RedPower 2 -> RustPower 2, IndustrialCraft 2 -> InrustrialCraft 2), asks the human
for approval (or accepts --name/--id), and renames the mod folder, mod ID, namespace,
manifests, contracts, and display names, stamping `mods/<new_id>/rekkit-release.json`
with `"brand_approved": true` so the GitHub release pipeline can ship it once all original
assets are replaced.

Usage:
  python3 scripts/rename_mod.py <mod_id>                  # interactive prompt
  python3 scripts/rename_mod.py <mod_id> --suggest        # print suggestion only
  python3 scripts/rename_mod.py <mod_id> --name "RustPower 2" --id rustpower_2 [--dry-run]
"""
from __future__ import annotations

import argparse
import gzip
import json
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MODS_ROOT = ROOT / "mods"
PLANNING_MODS = ROOT / "planning" / "mods"
SAVED_NAMES_PATH = ROOT / "planning" / "mod-names.json"


def load_saved_names() -> dict[str, tuple[str, str]]:
    if not SAVED_NAMES_PATH.is_file():
        return {}
    try:
        raw = json.loads(SAVED_NAMES_PATH.read_text(encoding="utf-8"))
        return {
            k: (str(v["display_name"]).strip(), str(v["id"]).strip())
            for k, v in raw.items()
            if isinstance(v, dict) and v.get("display_name") and v.get("id")
        }
    except (OSError, ValueError, KeyError):
        return {}

SUGGESTIONS: dict[str, tuple[str, str]] = {
    "redpower_2": ("RustPower 2", "rustpower_2"),
    "industrialcraft_2": ("InrustrialCraft 2", "inrustrialcraft_2"),
    "buildcraft": ("BuildRust", "buildrust"),
    "equivalent_exchange_2": ("Equivalent Rust 2", "equivalent_rust_2"),
    "computercraft": ("ComputerRust", "computerrust"),
    "applied_energistics": ("Applied Rustistics", "applied_rustistics"),
    "railcraft": ("RailRust", "railrust"),
    "thermal_expansion": ("Thermal Rustpansion", "thermal_rustpansion"),
    "forestry": ("Forustry", "forustry"),
    "enderstorage": ("EnderRust", "enderrust"),
    "iron_chests": ("Rust Chests", "rust_chests"),
    "compact_solars": ("Compact Rustlars", "compact_rustlars"),
    "additional_pipes": ("Additional RustPipes", "additional_rustpipes"),
    "advanced_machines": ("Advanced Rustchines", "advanced_rustchines"),
    "power_converters": ("RustPower Converters", "rustpower_converters"),
    "nether_ores": ("Nether RustOres", "nether_rustores"),
    "wireless_redstone_cbe": ("Wireless Ruststone", "wireless_ruststone"),
    "thaumcraft_3": ("ThaumRust 3", "thaumrust_3"),
    "twilight_forest": ("Twilight Forust", "twilight_forust"),
    "mystcraft": ("MystRust", "mystrust"),
    "portal_gun": ("RustPortal Gun", "rustportal_gun"),
    "gravity_gun": ("RustGravity Gun", "rustgravity_gun"),
    "steves_carts_2": ("Rusty Carts 2", "rusty_carts_2"),
    "modular_powersuits": ("Modular RustSuits", "modular_rustsuits"),
    "factorization": ("Rustorization", "rustorization"),
    "xycraft": ("XyRust", "xyrust"),
}

TEXT_EXTS = {
    ".rs", ".toml", ".json", ".md", ".txt", ".py", ".sh", ".svg", ".pixels", ".yml", ".yaml",
}


def slugify(display_name: str) -> str:
    s = re.sub(r"[^a-z0-9]+", "_", display_name.lower()).strip("_")
    return s or "rust_mod"


def suggest_name(mod_id: str) -> tuple[str, str]:
    if mod_id in SUGGESTIONS:
        return SUGGESTIONS[mod_id]
    words = [w for w in mod_id.split("_") if w]
    if not words:
        return ("RustMod", "rust_mod")
    if "craft" in mod_id:
        new_id = mod_id.replace("craft", "rust", 1)
        display = " ".join(w.capitalize() for w in new_id.split("_"))
        return (display, new_id)
    new_id = f"rust_{mod_id}"
    display = "Rust " + " ".join(w.capitalize() for w in words)
    return (display, new_id)


def current_display_name(mod_dir: Path, mod_id: str) -> str:
    for rel in ("content/horizon-mod.toml", "horizon-registry.toml"):
        p = mod_dir / rel
        if p.is_file():
            try:
                data = tomllib.loads(p.read_text(encoding="utf-8"))
                name = data.get("name") or (data.get("mod") or {}).get("name")
                if isinstance(name, str) and name.strip():
                    return name.strip()
            except Exception:
                pass
    return " ".join(w.capitalize() for w in mod_id.split("_"))


def read_exact(path: Path) -> str:
    """The text with its own line endings (`read_text` turns them into \\n, `write_text` into this system's)."""
    with path.open(encoding="utf-8", newline="") as f:
        return f.read()


def write_exact(path: Path, text: str) -> None:
    with path.open("w", encoding="utf-8", newline="") as f:
        f.write(text)


def rename_in_structure(path: Path, old_id: str, new_id: str, dry_run: bool) -> bool:
    """A structure file (.nbt, gzipped or not) names blocks, loot tables and entities of the mod: its strings
    have their length before them, so an id of another length cannot simply be written over."""
    raw = path.read_bytes()
    packed = raw[:2] == b"\x1f\x8b"
    data = gzip.decompress(raw) if packed else raw
    old, new = old_id.encode(), new_id.encode()
    out, i = bytearray(), 0
    for m in re.finditer(rb"(?<![a-z0-9_])" + re.escape(old) + rb"(?![a-z0-9_])", data):
        # The string that holds it: the nearest length in front that reaches past it, over printable text only.
        for start in range(m.start(), max(m.start() - 256, 1), -1):
            size = int.from_bytes(data[start - 2:start], "big")
            text = data[start:start + size]
            if start + size >= m.end() and all(32 <= c < 127 for c in text) and all(32 <= c < 127 for c in data[start:m.start()]):
                break
        else:
            sys.exit(f"{path}: no string around {old_id} at byte {m.start()}")
        if start - 2 < i:
            sys.exit(f"{path}: {old_id} twice in one string at byte {m.start()}")
        text = text.replace(old, new)
        out += data[i:start - 2] + len(text).to_bytes(2, "big") + text
        i = start + size
    if not i:
        return False
    out += data[i:]
    if not dry_run:
        path.write_bytes(gzip.compress(bytes(out), mtime=0) if packed else bytes(out))
    return True


def replace_in_tree(root: Path, old_id: str, new_id: str, old_display: str, new_display: str, dry_run: bool) -> int:
    changed = 0
    for p in sorted(root.rglob("*")):
        if not p.is_file() or "target" in p.parts or ".horizon" in p.parts:
            continue
        if p.suffix.lower() == ".nbt":
            changed += rename_in_structure(p, old_id, new_id, dry_run)
            continue
        if p.suffix.lower() not in TEXT_EXTS:
            continue
        try:
            orig = read_exact(p)
        except (OSError, UnicodeDecodeError):
            continue
        updated = orig
        # Replace exact namespace, crate suffixes (_hooks/_native), and identifier occurrences cleanly.
        updated = updated.replace(f"{old_id}:", f"{new_id}:")
        updated = updated.replace(f"{old_id}_hooks", f"{new_id}_hooks")
        updated = updated.replace(f"{old_id}_native", f"{new_id}_native")
        updated = re.sub(rf"\b{re.escape(old_id)}\b", new_id, updated)
        # The hooks' package is named with hyphens.
        updated = updated.replace(f"rekkit-{old_id.replace('_', '-')}-hooks", f"rekkit-{new_id.replace('_', '-')}-hooks")
        if old_display and old_display != new_display:
            updated = updated.replace(old_display, new_display)
        if updated != orig:
            changed += 1
            if not dry_run:
                write_exact(p, updated)
    return changed


def rename_mod(old_id: str, new_display: str, new_id: str, dry_run: bool = False) -> None:
    if not re.fullmatch(r"[a-z0-9_]{1,64}", new_id):
        raise SystemExit(f"Invalid mod ID {new_id!r}: must match ^[a-z0-9_]{{1,64}}$")
    old_dir = MODS_ROOT / old_id
    new_dir = MODS_ROOT / new_id
    already_moved = new_id != old_id and new_dir.is_dir() and (not old_dir.exists() or not any(old_dir.iterdir()))
    if not already_moved:
        if not old_dir.is_dir():
            raise SystemExit(f"Mod folder not found: {old_dir}")
        if new_id != old_id and new_dir.exists():
            raise SystemExit(f"Target mod folder already exists: {new_dir}")

    old_display = current_display_name(new_dir if already_moved else old_dir, old_id)
    print(f"{'[DRY RUN] ' if dry_run else ''}Renaming {old_id} ({old_display}) -> {new_id} ({new_display})")

    # 1. Rename nested content namespace folders (assets/<old_id>, data/<old_id>)
    base_for_sub = new_dir if already_moved else old_dir
    for sub in (
        base_for_sub / "content" / "assets" / old_id,
        base_for_sub / "content" / "data" / old_id,
        base_for_sub / "native" / "mixins" / old_id,
    ):
        if sub.is_dir() and new_id != old_id:
            dst = sub.parent / new_id
            print(f"  mv {sub.relative_to(ROOT)} -> {dst.relative_to(ROOT)}")
            if not dry_run:
                shutil.move(str(sub), str(dst))

    # 2. Rename mod folder itself
    target_dir = old_dir if (dry_run and not already_moved) else new_dir
    if new_id != old_id and not already_moved:
        print(f"  mv mods/{old_id} -> mods/{new_id}")
        if not dry_run:
            try:
                shutil.move(str(old_dir), str(new_dir))
            except PermissionError:
                if not (new_dir.is_dir() and (not old_dir.exists() or not any(old_dir.iterdir()))):
                    raise
                print(f"  note: mods/{old_id} is now empty (locked handle); continuing rename in mods/{new_id}")
    elif already_moved and old_dir.is_dir() and not dry_run:
        try:
            old_dir.rmdir()
        except OSError:
            pass

    # 3. Update text/code/manifest/lang references inside the mod folder
    # Files named after the mod itself (its creative tab), and folders inside packs and structures.
    for p in sorted(target_dir.rglob(f"{old_id}*"), key=lambda p: -len(p.parts)):
        if "target" in p.parts or old_id == new_id or p.name.split(".")[0] != old_id:
            continue
        print(f"  mv {p.relative_to(ROOT)} -> {new_id}{p.name[len(old_id):]}")
        if not dry_run:
            p.rename(p.with_name(new_id + p.name[len(old_id):]))
    n_mod = replace_in_tree(target_dir, old_id, new_id, old_display, new_display, dry_run)
    print(f"  updated {n_mod} file(s) under mods/{new_id}/")

    # 4. Rename planning spec & contracts if present
    for src, dst in (
        (PLANNING_MODS / f"{old_id}.md", PLANNING_MODS / f"{new_id}.md"),
        (PLANNING_MODS / f"{old_id}.features.json", PLANNING_MODS / f"{new_id}.features.json"),
        (PLANNING_MODS / f"{old_id}.contract", PLANNING_MODS / f"{new_id}.contract"),
        (PLANNING_MODS / f"{old_id}.setup.json", PLANNING_MODS / f"{new_id}.setup.json"),
        (PLANNING_MODS / f"{old_id}.tickets", PLANNING_MODS / f"{new_id}.tickets"),
    ):
        if src.exists() and new_id != old_id and not dst.exists():
            print(f"  mv {src.relative_to(ROOT)} -> {dst.relative_to(ROOT)}")
            if not dry_run:
                shutil.move(str(src), str(dst))
    if not dry_run:
        for p in (PLANNING_MODS / f"{new_id}.md", PLANNING_MODS / f"{new_id}.features.json"):
            if p.is_file():
                txt = read_exact(p)
                txt = txt.replace(f"{old_id}:", f"{new_id}:")
                txt = re.sub(rf"\b{re.escape(old_id)}\b", new_id, txt)
                write_exact(p, txt)
        cdir = PLANNING_MODS / f"{new_id}.contract"
        if cdir.is_dir():
            replace_in_tree(cdir, old_id, new_id, old_display, new_display, dry_run=False)

    # 5. Find and replace references across the rest of the codebase (crates/, other mods/, scripts/,
    #    planning/, issues/, README.md, Makefile), skipping horizon/, target/, tmp/, assets/, and rename_mod.py.
    skip_dirs = {".git", "horizon", "target", "tmp", "assets", ".cache", "__pycache__", ".horizon"}
    self_path = Path(__file__).resolve()
    saved_path = SAVED_NAMES_PATH.resolve()
    repo_changed = 0
    scan_roots = [
        ROOT / "crates",
        ROOT / "mods",
        ROOT / "scripts",
        ROOT / "planning",
        ROOT / "issues",
        ROOT / "README.md",
        ROOT / "Makefile",
    ]
    for sr in scan_roots:
        if not sr.exists():
            continue
        files = [sr] if sr.is_file() else sorted(sr.rglob("*"))
        for p in files:
            if not p.is_file():
                continue
            if p.resolve() in (self_path, saved_path):
                continue
            if any(part in skip_dirs for part in p.relative_to(ROOT).parts):
                continue
            # Already updated target_dir in step 3
            try:
                p.resolve().relative_to(target_dir.resolve())
                continue
            except ValueError:
                pass
            if p.name != "Makefile" and p.suffix.lower() not in TEXT_EXTS:
                continue
            try:
                orig = read_exact(p)
            except (OSError, UnicodeDecodeError):
                continue
            updated = orig.replace(f"{old_id}:", f"{new_id}:")
            updated = updated.replace(f"{old_id}_hooks", f"{new_id}_hooks")
            updated = updated.replace(f"{old_id}_native", f"{new_id}_native")
            # Avoid rewriting hyphenated issue slugs (e.g. buildcraft-1-spec) inside issues/
            pat = rf"\b{re.escape(old_id)}\b(?!-)" if "issues" in p.relative_to(ROOT).parts else rf"\b{re.escape(old_id)}\b"
            updated = re.sub(pat, new_id, updated)
            if old_display and old_display != new_display:
                updated = updated.replace(old_display, new_display)
            if updated != orig:
                repo_changed += 1
                if not dry_run:
                    write_exact(p, updated)
    print(f"  updated {repo_changed} cross-repo file(s) (crates/, mods/, scripts/, planning/, issues/, README.md, Makefile)")

    # 6. Stamp release brand approval (required by scripts/release_plan.py)
    stamp_path = target_dir / "rekkit-release.json"
    stamp = {
        "brand_approved": True,
        "human_approved": False,
        "mod_id": new_id,
        "display_name": new_display,
        "original_id": old_id,
        "original_display_name": old_display,
    }
    print(f"  write mods/{new_id}/rekkit-release.json (brand_approved=true, human_approved=false — run --approve after playtest)")
    if not dry_run:
        stamp_path.write_text(json.dumps(stamp, indent=2) + "\n", encoding="utf-8")

    # 7. Update tmp/qa/swarm-completed.txt & swarm-needs-live.txt so renamed mods aren't re-queued as brand new
    for qa_rel in ("tmp/qa/swarm-completed.txt", "tmp/qa/swarm-needs-live.txt"):
        qp = ROOT / qa_rel
        if qp.is_file():
            qorig = qp.read_text(encoding="utf-8", errors="replace")
            qupd = re.sub(rf"\b{re.escape(old_id)}\b", new_id, qorig)
            if qupd != qorig:
                print(f"  update {qa_rel} ({old_id} -> {new_id})")
                if not dry_run:
                    qp.write_text(qupd, encoding="utf-8")

    # 8. Refresh replaced-assets ledger, README progress table, and issuectl tracker consistency
    if not dry_run:
        for script_rel in ("scripts/update_asset_ledger.py", "scripts/update_readme_progress.py"):
            sp = ROOT / script_rel
            if sp.is_file():
                subprocess.run([sys.executable, str(sp)], cwd=ROOT, check=False)
        if shutil.which("issuectl"):
            subprocess.run(["issuectl", "doctor", "--fix"], cwd=ROOT, check=False)
        print(f"Done! File future tickets/fixes against MOD={new_id} (all existing mod:{old_id} / for:{old_id} labels updated).")


def main() -> int:
    ap = argparse.ArgumentParser(description="Suggest a Rust-themed name and rename a completed mod.")
    ap.add_argument("mod_id", help="Current mod folder/ID under mods/")
    ap.add_argument("--suggest", action="store_true", help="Print the suggested Rust name and exit")
    ap.add_argument("--name", help="Approved display name (e.g. 'RustPower 2')")
    ap.add_argument("--id", dest="new_id", help="Approved mod ID / namespace (default: slug of --name)")
    ap.add_argument("--approve", action="store_true", help="Mark mod as human_approved=true for Horizon release")
    ap.add_argument("--dry-run", action="store_true", help="Preview changes without modifying files")
    args = ap.parse_args()

    if args.approve:
        import datetime
        mod_dir = MODS_ROOT / args.mod_id
        if not mod_dir.is_dir():
            raise SystemExit(f"Mod folder not found: {mod_dir}")
        sp = mod_dir / "rekkit-release.json"
        data = json.loads(sp.read_text(encoding="utf-8")) if sp.is_file() else {"mod_id": args.mod_id}
        data["human_approved"] = True
        data["human_approved_at"] = datetime.date.today().isoformat()
        if not args.dry_run:
            sp.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
        print(f"Approved {args.mod_id} for Horizon release ({sp.relative_to(ROOT)}).")
        return 0

    saved = load_saved_names()
    if args.mod_id in saved:
        sug_display, sug_id = saved[args.mod_id]
        if args.suggest:
            print(f"Saved rename for {args.mod_id}: {sug_display} (id: {sug_id})")
            return 0
        print(f"Using saved name from planning/mod-names.json: {sug_display} ({sug_id})")
        rename_mod(args.mod_id, sug_display, sug_id, dry_run=args.dry_run)
        return 0

    sug_display, sug_id = suggest_name(args.mod_id)
    if args.suggest:
        print(f"Suggested rename for {args.mod_id}: {sug_display} (id: {sug_id})")
        return 0

    if args.name:
        new_display = args.name.strip()
        new_id = (args.new_id or slugify(new_display)).strip()
    else:
        print(f"Mod '{args.mod_id}' is ready for its Rust-themed release name.")
        print(f"Suggested name: {sug_display} (mod id: {sug_id})")
        ans = input(f"Enter display name [{sug_display}]: ").strip()
        new_display = ans or sug_display
        default_id = sug_id if not ans else slugify(new_display)
        ans_id = input(f"Enter mod ID/namespace [{default_id}]: ").strip()
        new_id = ans_id or default_id

    rename_mod(args.mod_id, new_display, new_id, dry_run=args.dry_run)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
