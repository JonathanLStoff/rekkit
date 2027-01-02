#!/usr/bin/env python3
"""Sanitize planning/mods/<mod>.md (and <mod>.parts/*.md) into clean behavior-only design specs.

Removes decompiled archive paths, .jar/.zip mentions, Java class/method citations (Class#method,
func_12345_a, TileEntity*, Entity*, Block*, Item* Java references), and decompile notes while
preserving all gameplay mechanics, stats, recipes, drop tables, and behavior rules.

Usage:
  python scripts/qa/clean_spec.py --mod rusty_nether_ores
  python scripts/qa/clean_spec.py --mod rusty_nether_ores --dry-run
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# Patterns that leak decompiled Java internals or archive/jar paths
ARCHIVE_TABLE_HEADER_RE = re.compile(r"^\|\s*Version\s*\|\s*Pack\s*\|\s*Minecraft\s*\|\s*Archive\s*\|", re.I)
DECOMPILED_LINE_RE = re.compile(
    r"(?i)(?:assets/decompiled/|assets/(?:tekkit|direwolf20|agrarian|voltz)/|\.jar\b|\.zip\b|mcmod\.info|decompiled?\b|bytecode\b|vineflower\b)"
)
# Java Class#method or inline backticked Java class/method references
JAVA_METHOD_TICK_RE = re.compile(
    r"`(?:[A-Z][A-Za-z0-9_]*#[A-Za-z0-9_<>]+|func_\d+_[a-zA-Z]+|field_\d+_[a-zA-Z]+|mod_[A-Za-z0-9_]+(?:#[A-Za-z0-9_]+)?|"
    r"(?:Block|Item|TileEntity|Entity|Container|Gui|Render|Model|WorldGen|Packet|Recipe|Slot|Enum|World)[A-Z][A-Za-z0-9_]*(?:#[A-Za-z0-9_]+)?|"
    r"(?:on[A-Z]|get[A-Z]|set[A-Z]|is[A-Z]|can[A-Z]|update[A-Z]|tick[A-Z]|read[A-Z]|write[A-Z]|removedBy|quantityDropped|damageDropped|becomeAngry|register[A-Z]|handle[A-Z]|spawn[A-Z])[A-Za-z0-9_]*|"
    r"\(World[^`]*\))`"
)
JAVA_METHOD_BARE_RE = re.compile(
    r"\b(?:[A-Z][A-Za-z0-9_]*#[A-Za-z0-9_<>]+|func_\d+_[a-zA-Z]+|field_\d+_[a-zA-Z]+|mod_[A-Za-z0-9_]+#[A-Za-z0-9_]+)\b"
)
JAVA_WORD_RE = re.compile(r"\b(?:Java|decompiled?|jar|zip|archive)\b", re.I)
EMPTY_PARENS_RE = re.compile(r"\(\s*[,;:\s]*\)")
LEADING_PUNCT_RE = re.compile(r"^([ \t]*(?:[-*]\s+)?)[,;:\s]+")


def clean_markdown(text: str) -> str:
    lines = text.splitlines()
    out: list[str] = []
    skip_archive_table = False

    for ln in lines:
        # Drop the entire legacy Version/Pack/Archive/Decompiled table
        if ARCHIVE_TABLE_HEADER_RE.match(ln):
            skip_archive_table = True
            continue
        if skip_archive_table:
            if ln.strip().startswith("|"):
                continue
            skip_archive_table = False

        # Drop intro/note lines whose sole purpose is citing decompiled paths or jars
        if re.match(r"^\s*Class names without a version\b", ln, re.I):
            continue
        if re.search(r"assets/decompiled/", ln, re.I):
            continue
        if re.search(r"assets/(?:tekkit|direwolf20|agrarian|voltz)/", ln, re.I):
            continue
        if re.match(r"^\s*[-*]\s*\*\*Authors?\*\*\s*\(`mcmod\.info`\)", ln, re.I):
            continue
        if re.match(r"^\s*[-*]\s*\*\*Licence\*\*.*archive", ln, re.I):
            continue

        # Clean Java method/class citations inline
        s = JAVA_METHOD_TICK_RE.sub("", ln)
        s = JAVA_METHOD_BARE_RE.sub("", s)
        # Clean leftover "(see )" / "()" / ", ; ." artifacts from stripped citations
        s = re.sub(r"`\s*`", "", s)
        s = re.sub(r"(?:,\s*){2,}", ", ", s)
        s = re.sub(r"(?:;\s*){2,}", "; ", s)
        s = EMPTY_PARENS_RE.sub("", s)
        s = re.sub(r"\s*,\s*\.", ".", s)
        s = re.sub(r"^\s*[,;:]\s+", "", s)
        s = re.sub(r"^([ \t]*)[,;:\.\s]+(?=[A-Za-z0-9])", r"\1", s)
        # Remove remaining standalone "in the Java" / "from the jar" phrases
        s = re.sub(r"(?i)\b(?:from|in)\s+the\s+(?:decompiled?\s+)?(?:Java|jar|archive|zip)\b", "in gameplay", s)
        s = re.sub(r"(?i)\b(?:decompiled?\s+Java|Java\s+(?:code|source|switch|class|method|side))\b", "gameplay logic", s)
        s = re.sub(r"(?i)\b[A-Za-z0-9._-]+\.(?:jar|zip|java|class)\b", "game data", s)
        s = re.sub(r"  +", " ", s).rstrip()

        # Skip lines that became empty punctuation after stripping a Java citation-only line
        if ln.strip() and not re.sub(r"[\s,;:.\-\*`]+", "", s):
            continue

        out.append(s)

    cleaned = "\n".join(out)
    cleaned = re.sub(r"\n{3,}", "\n\n", cleaned).strip() + "\n"
    return cleaned


def clean_mod_specs(mod_id: str, dry_run: bool = False) -> list[Path]:
    planning = ROOT / "planning" / "mods"
    files: list[Path] = []
    main_spec = planning / f"{mod_id}.md"
    if main_spec.is_file():
        files.append(main_spec)
    parts_dir = planning / f"{mod_id}.parts"
    if parts_dir.is_dir():
        files.extend(sorted(parts_dir.glob("*.md")))

    changed: list[Path] = []
    for p in files:
        orig = p.read_text(encoding="utf-8", errors="replace")
        upd = clean_markdown(orig)
        if upd != orig:
            changed.append(p)
            if not dry_run:
                p.write_text(upd, encoding="utf-8", newline="\n")
    return changed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--mod", action="append", default=[], help="Mod ID(s) to sanitize")
    ap.add_argument("--all", action="store_true", help="Sanitize all specs under planning/mods/")
    ap.add_argument("--dry-run", action="store_true", help="Report files that would change without editing")
    args = ap.parse_args()

    mods = list(args.mod)
    if args.all:
        mods = sorted({p.stem for p in (ROOT / "planning" / "mods").glob("*.md")})
    if not mods:
        print("Pass --mod <id> or --all", file=sys.stderr)
        return 2

    total = 0
    for m in mods:
        changed = clean_mod_specs(m, dry_run=args.dry_run)
        for p in changed:
            print(f"{'[DRY RUN] ' if args.dry_run else ''}Cleaned {p.relative_to(ROOT)}")
            total += 1
    print(f"Done: {total} spec file(s) {'would be ' if args.dry_run else ''}sanitized.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
