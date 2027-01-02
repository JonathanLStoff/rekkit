#!/usr/bin/env python3
"""Stage a completed mod's files (and optional non-mod repo files) for the next git commit."""

from __future__ import annotations

import argparse
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
COMPLETED_FILE = ROOT / "tmp" / "qa" / "swarm-completed.txt"
PLANNING_SUFFIXES = (
    ".md",
    ".features.json",
    ".contract",
    ".contract_b",
    ".parts",
    ".tickets",
    ".played.json",
    ".plan.md",
)


def git(*args: str, check: bool = True) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["git", *args],
        cwd=ROOT,
        text=True,
        capture_output=True,
        check=check,
    )


def resolve_mod_aliases(mod_id: str) -> list[str]:
    ids = [mod_id]
    release_file = ROOT / "mods" / mod_id / "rekkit-release.json"
    if release_file.is_file():
        try:
            data = json.loads(release_file.read_text(encoding="utf-8"))
            orig = data.get("original_id")
            if isinstance(orig, str) and orig and orig not in ids:
                ids.append(orig)
        except Exception:
            pass
    return ids


def has_git_changes(rel_path: str) -> bool:
    proc = git("status", "--porcelain=v1", "--", rel_path, check=False)
    return bool(proc.stdout.strip())


def collect_mod_issue_paths(aliases: set[str]) -> list[str]:
    """Find changed/untracked issues/<slug>/ entries labeled with mod:<id> for any alias."""
    proc = git("status", "--porcelain=v1", "--", "issues", check=False)
    if not proc.stdout.strip():
        return []
    needles = {f"mod:{mid}" for mid in aliases}
    matched: list[str] = []
    seen_slugs: set[str] = set()
    for line in proc.stdout.splitlines():
        if len(line) < 4:
            continue
        rel = line[3:].strip().strip('"')
        if " -> " in rel:
            rel = rel.split(" -> ", 1)[1].strip().strip('"')
        parts = rel.split("/")
        if len(parts) < 2 or parts[0] != "issues":
            continue
        slug = parts[1]
        if slug in seen_slugs:
            continue
        seen_slugs.add(slug)
        item_file = ROOT / "issues" / slug / "item.md"
        if item_file.is_file():
            try:
                head = item_file.read_text(encoding="utf-8", errors="ignore")[:1024]
            except Exception:
                continue
            if any(needle in head for needle in needles):
                matched.append(f"issues/{slug}")
    return matched


def collect_mod_paths(mod_ids: list[str]) -> list[str]:
    paths: list[str] = []
    seen: set[str] = set()
    all_aliases: set[str] = set()

    def add_if_relevant(rel: str) -> None:
        if rel in seen:
            return
        if has_git_changes(rel):
            seen.add(rel)
            paths.append(rel)

    for raw_id in mod_ids:
        for mid in resolve_mod_aliases(raw_id):
            all_aliases.add(mid)
            add_if_relevant(f"mods/{mid}")
            for suffix in PLANNING_SUFFIXES:
                add_if_relevant(f"planning/mods/{mid}{suffix}")

    for issue_rel in collect_mod_issue_paths(all_aliases):
        if issue_rel not in seen:
            seen.add(issue_rel)
            paths.append(issue_rel)

    for shared in ("README.md", "planning/replaced-assets.json"):
        if has_git_changes(shared):
            add_if_relevant(shared)

    return paths


def collect_non_mod_paths() -> list[str]:
    paths: list[str] = []
    seen: set[str] = set()

    def add_rel(rel: str) -> None:
        if rel not in seen:
            seen.add(rel)
            paths.append(rel)

    proc = git("status", "--porcelain=v1", check=True)
    for line in proc.stdout.splitlines():
        if len(line) < 4:
            continue
        rel = line[3:].strip()
        if " -> " in rel:
            rel = rel.split(" -> ", 1)[1].strip()
        rel = rel.strip('"')
        if not rel or rel == "horizon" or rel.startswith("horizon/"):
            continue
        if rel.startswith("mods/"):
            continue
        if rel.startswith("planning/mods/"):
            if rel.startswith("planning/mods/rekkit_core"):
                add_rel(rel)
            continue
        add_rel(rel)

    return paths


def stage_paths(paths: list[str], dry_run: bool = False) -> int:
    if not paths:
        return 0
    if dry_run:
        for p in paths:
            print(f"[stage_mod] would stage: {p}")
        return len(paths)
    proc = subprocess.run(
        ["git", "add", "-A", "--pathspec-from-file=-", "--pathspec-file-nul"],
        cwd=ROOT,
        input="\0".join(paths).encode("utf-8"),
        capture_output=True,
        check=False,
    )
    if proc.returncode != 0:
        if proc.stderr:
            sys.stderr.buffer.write(proc.stderr)
        raise SystemExit(proc.returncode)
    return len(paths)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mods", nargs="*", help="Mod ID(s) to stage")
    parser.add_argument(
        "--from-completed",
        action="store_true",
        help="Also stage all mods listed in tmp/qa/swarm-completed.txt",
    )
    parser.add_argument(
        "--include-non-mod",
        action="store_true",
        help="Also stage non-mod repo changes (harness, scripts, crates, configs, issues; excludes horizon submodule)",
    )
    parser.add_argument("--dry-run", action="store_true", help="Print paths without staging")
    args = parser.parse_args()

    mod_ids: list[str] = list(args.mods)
    if args.from_completed and COMPLETED_FILE.is_file():
        for line in COMPLETED_FILE.read_text(encoding="utf-8").splitlines():
            mid = line.strip()
            if mid and mid not in mod_ids:
                mod_ids.append(mid)

    to_stage: list[str] = []
    if mod_ids:
        to_stage.extend(collect_mod_paths(mod_ids))
    if args.include_non_mod:
        for p in collect_non_mod_paths():
            if p not in to_stage:
                to_stage.append(p)

    count = stage_paths(to_stage, dry_run=args.dry_run)
    action = "Would stage" if args.dry_run else "Staged"
    print(f"[stage_mod] {action} {count} path(s).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
