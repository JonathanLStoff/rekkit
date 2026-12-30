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

sys.path.insert(0, str(Path(__file__).resolve().parent))
import checkout  # noqa: E402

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


def read_exact(p: Path) -> str:
    """The text with its own line endings (read_text and write_text turn LF into CRLF on Windows)."""
    return p.read_bytes().decode("utf-8")


def write_exact(p: Path, text: str) -> None:
    p.write_bytes(text.encode("utf-8"))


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


def undouble(text: str, old_id: str, new_id: str) -> str:
    """`rusty_nether_ores:` already had the new name: replacing `nether_ores:` in it doubled the prefix."""
    prefix = new_id[: -len(old_id)] if new_id.endswith(old_id) else ""
    return text.replace(prefix + new_id, new_id) if prefix else text


def keep_own_name(text: str, old_id: str, new_id: str) -> str:
    """An item, block or tab with the mod's own name keeps it, as its files do: `gravity_gun:gravity_gun` becomes
    `gravrust_gun:gravity_gun`. The replacements before this made it `gravrust_gun:gravrust_gun`."""
    new = re.escape(new_id)
    for place in (rf"(?<![\w.-])#?{new}:(?:[\w.-]+/)*",  # an id or a path: ns:name, ns:item/name
                  rf"(?<![\w.])\w+\.{new}\.",  # a language key: item.ns.name
                  rf"(?<![\w-])(?:assets|data)/{new}/(?:[\w.-]+/)+"):  # a file under the namespace
        text = re.sub(rf"({place}){new}(?![\w-])", lambda m: m[1] + old_id, text)
    return text


def keep_own_entries(new_id: str, old_id: str) -> None:
    """The outline, tickets and contracts list that item by its name alone: `"id"` and the lists that name items."""
    files = [PLANNING_MODS / f"{new_id}.features.json"]
    for part in ("contract", "contract_b", "tickets"):
        files += sorted((PLANNING_MODS / f"{new_id}.{part}").glob("*.json"))
    for p in files:
        if p.is_file():
            text = read_exact(p)
            kept = re.sub(rf'(?m)^(\s*(?:"id": )?"){re.escape(new_id)}(",?\s*)$', lambda m: m[1] + old_id + m[2], text)
            if kept != text:
                write_exact(p, kept)


def original_authors(old_display: str, files: list[Path]) -> set[str]:
    """Who made the original, as its asset map ("X by Author") and spec ("**Author** ...: Author") say."""
    found: set[str] = set()
    for p in files:
        if p.is_file():
            text = read_exact(p)
            found |= set(re.findall(rf"{re.escape(old_display)}\s+by\s+([\w.]+)", text))
            found |= set(re.findall(r"\bAuthors?\b\*{0,2}[^:\n]*:\*{0,2}\s*([\w.]+)", text))
    return {a.rstrip(".") for a in found} - {""}


def new_display_name(text: str, old_display: str, new_display: str, authors: set[str]) -> str:
    """`text` with the port's name for the original's, except where the original itself is meant: credited to
    its author, or as what this is a port of."""
    if not old_display or old_display == new_display:
        return text
    who = "|".join(re.escape(a) for a in sorted(authors))
    before = r"\bport of |\boriginal " + (rf"|\b(?:{who})'s " if who else "")
    after = rf"(?!\*{{0,2}}\s+by\s+(?:{who})\b)" if who else ""
    return re.sub(rf"(?i:({before})(\*{{0,2}}))?{re.escape(old_display)}{after}",
                  lambda m: m[0] if m[1] else new_display, text)


def replace_in_tree(root: Path, old_id: str, new_id: str, old_display: str, new_display: str, dry_run: bool,
                    authors: set[str] = frozenset()) -> int:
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
        updated = keep_own_name(undouble(re.sub(rf"\b{re.escape(old_id)}\b", new_id, updated), old_id, new_id), old_id, new_id)
        # The hooks' package is named with hyphens.
        updated = updated.replace(f"rekkit-{old_id.replace('_', '-')}-hooks", f"rekkit-{new_id.replace('_', '-')}-hooks")
        updated = new_display_name(updated, old_display, new_display, authors)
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

    source = new_dir if already_moved else old_dir
    authors = original_authors(old_display, [source / "asset-map.json", PLANNING_MODS / f"{old_id}.md", PLANNING_MODS / f"{new_id}.md"])
    print(f"  the original's author: {', '.join(sorted(authors)) or 'not found, so check the credits by hand'}")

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
    n_mod = replace_in_tree(target_dir, old_id, new_id, old_display, new_display, dry_run, authors)
    print(f"  updated {n_mod} file(s) under mods/{new_id}/")

    # 4. Rename planning spec & contracts if present
    for src, dst in (
        (PLANNING_MODS / f"{old_id}.md", PLANNING_MODS / f"{new_id}.md"),
        (PLANNING_MODS / f"{old_id}.features.json", PLANNING_MODS / f"{new_id}.features.json"),
        *((PLANNING_MODS / f"{old_id}.{part}", PLANNING_MODS / f"{new_id}.{part}")
          for part in ("contract", "contract_b", "parts", "tickets", "setup.json")),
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
                txt = keep_own_name(undouble(re.sub(rf"\b{re.escape(old_id)}\b", new_id, txt), old_id, new_id), old_id, new_id)
                write_exact(p, txt)
        cdir = PLANNING_MODS / f"{new_id}.contract"
        if cdir.is_dir():
            replace_in_tree(cdir, old_id, new_id, old_display, new_display, False, authors)

    # 5. Find and replace references across the rest of the codebase (crates/, other mods/, scripts/,
    #    planning/, issues/, README.md, Makefile), skipping horizon/, target/, tmp/, assets/, and rename_mod.py.
    skip_dirs = {".git", "horizon", "target", "tmp", "assets", ".cache", "__pycache__", ".horizon"}
    self_path = Path(__file__).resolve()
    saved_path = SAVED_NAMES_PATH.resolve()
    repo_changed = 0
    # The tracker is the main checkout's, shared by every worktree (scripts/checkout.py). From a worktree
    # only this mod's own issues change there, and none while another conductor files reports.
    issues, in_worktree = checkout.MAIN / "issues", checkout.MAIN.resolve() != ROOT.resolve()
    labels = re.compile(rf"\b(?:mod|for):{re.escape(old_id)}\b(?!-)")

    def own_issue(path: Path) -> bool:
        item = issues / path.relative_to(issues).parts[0] / "item.md"
        return item.is_file() and bool(labels.search(item.read_text(encoding="utf-8", errors="replace")))

    scan_roots = [
        ROOT / "crates",
        ROOT / "mods",
        ROOT / "scripts",
        ROOT / "planning",
        ROOT / "README.md",
        ROOT / "Makefile",
    ]
    # Whose issues they are is settled before any of them changes.
    own = [p for p in sorted(issues.rglob("*")) if p.is_file() and (not in_worktree or own_issue(p))] \
        if issues.is_dir() else []

    def rewrite(files: list[Path], base: Path) -> None:
        nonlocal repo_changed
        for p in files:
            if not p.is_file():
                continue
            if p.resolve() in (self_path, saved_path):
                continue
            if any(part in skip_dirs for part in p.relative_to(base).parts):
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
            rel = p.relative_to(base).parts
            # Another mod's own code/content may share a block or item name with old_id (e.g. rustpower_2:charging_bench
            # vs mod charging_bench): only rewrite explicit cross-mod namespace/crate/path references there, never bare words.
            other_mod = rel[0] == "mods" and len(rel) > 1 and rel[1] != new_id
            # Avoid rewriting hyphenated issue slugs (e.g. buildcraft-1-spec) inside issues/
            pat = rf"(?<![:/\.])\b{re.escape(old_id)}\b(?!-)" if "issues" in rel else rf"(?<![:/\.])\b{re.escape(old_id)}\b"
            # planning/*.md (the packs' mod lists, the bug policy) and the scripts name the original mod.
            of_original = rel[0] == "scripts" or (rel[0] == "planning" and len(rel) == 2)

            def line(text: str) -> str:
                # A line with both names says which became which (pack_hpack.py's pairs): it stays.
                if re.search(rf"\b{re.escape(old_id)}\b", text) and re.search(rf"\b{re.escape(new_id)}\b|{re.escape(new_display)}", text):
                    return text
                text = text.replace(f"{old_id}:", f"{new_id}:")
                text = text.replace(f"{old_id}_hooks", f"{new_id}_hooks").replace(f"{old_id}_native", f"{new_id}_native")
                if other_mod:
                    text = text.replace(f"mods/{old_id}", f"mods/{new_id}")
                    if p.suffix.lower() == ".toml":
                        text = re.sub(rf"^(\s*){re.escape(old_id)}(\s*=)", rf"\g<1>{new_id}\g<2>", text)
                    return undouble(text, old_id, new_id)
                text = keep_own_name(undouble(re.sub(pat, new_id, text), old_id, new_id), old_id, new_id)
                return text if of_original else new_display_name(text, old_display, new_display, authors)
            updated = "".join(line(part) for part in orig.splitlines(keepends=True))
            if updated != orig:
                repo_changed += 1
                if not dry_run:
                    write_exact(p, updated)

    for sr in scan_roots:
        if sr.exists():
            rewrite([sr] if sr.is_file() else sorted(sr.rglob("*")), ROOT)
    with checkout.machine_lock("inbox"):
        rewrite(own, checkout.MAIN)
    print(f"  updated {repo_changed} cross-repo file(s) (crates/, mods/, scripts/, planning/, issues/, README.md, Makefile)")

    if not dry_run:
        keep_own_entries(new_id, old_id)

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
        for script_rel, words in (("scripts/update_asset_ledger.py", ["--mod", new_id]), ("scripts/update_readme_progress.py", [])):
            sp = ROOT / script_rel
            if sp.is_file():
                subprocess.run([sys.executable, str(sp), *words], cwd=ROOT, check=False)
        if shutil.which("issuectl") and not in_worktree:  # it repairs every issue, also other conductors'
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
    # A console's code page may lack a character printed here; that must not stop a rename halfway.
    sys.stdout.reconfigure(errors="replace")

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
