#!/usr/bin/env python3
"""Deterministic Repo Knowledge Graph (wiki/) helper for scripts/fleet/omp-loop.sh.

Maintains a lightweight, bounded Markdown wiki under target/omp/<mod>/wiki/:
  - index.md: compact 1-line-per-module map of mods/<mod> with [[wikilinks]]
  - log.md:   append-only outcomes (PASS / REVERTED / NO-PROGRESS) + failure reasons
  - notes/:   per-target short pages so a small LLM sees prior failed attempts and stops looping

Subcommands:
  init   <mod> <omp_dir>
  scope  <mod> <omp_dir> <task>
  record <mod> <omp_dir> <outcome> <directive> <reason>
  lint   <mod> <omp_dir>
"""

from __future__ import annotations

import datetime
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MAX_LOG_LINES = 40
MAX_NOTE_LINES = 20
MAX_SCOPE_CHARS = 4500


def wiki_paths(omp_dir: Path) -> tuple[Path, Path, Path]:
    wiki = omp_dir / "wiki"
    notes = wiki / "notes"
    notes.mkdir(parents=True, exist_ok=True)
    return wiki / "index.md", wiki / "log.md", notes


def slugify(text: str) -> str:
    # Prefer a .rs or .json filename stem if mentioned in the task/directive
    m = re.search(r"([a-zA-Z0-9_]+)\.(?:rs|json|toml)", text)
    if m:
        return m.group(1).lower()[:40]
    words = [w.lower() for w in re.findall(r"[a-zA-Z][a-zA-Z0-9_]{2,}", text)
             if w.lower() not in {"fix", "the", "and", "for", "with", "make", "pass", "mod", "mods", "test", "tests", "src"}]
    return "_".join(words[:3])[:40] or "general"


def summarize_rs(path: Path) -> str:
    try:
        lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
    except OSError:
        return ""
    for line in lines[:5]:
        s = line.strip()
        if s.startswith("//!"):
            return s[3:].strip()[:80]
    syms = []
    for line in lines[:120]:
        m = re.match(r"^\s*pub\s+(?:struct|enum|fn|trait)\s+([A-Za-z0-9_]+)", line)
        if m:
            syms.append(m.group(1))
            if len(syms) >= 4:
                break
    return (", ".join(syms)) if syms else f"{len(lines)} lines"


def cmd_init(mod: str, omp_dir: Path) -> None:
    index_md, log_md, notes_dir = wiki_paths(omp_dir)
    if not log_md.exists():
        log_md.write_text("# Attempt Log\n", encoding="utf-8")

    mod_dir = ROOT / "mods" / mod
    lines = [f"# {mod} Repo Index", ""]
    if mod_dir.is_dir():
        for sub, title in (("src", "Domain (`src/`)"), ("native/mixins/" + mod, "Hooks (`native/`)"), ("tests", "Tests (`tests/`)")):
            d = mod_dir / sub
            if not d.is_dir():
                continue
            files = sorted(p for p in d.rglob("*.rs") if p.is_file())
            if not files:
                continue
            lines.append(f"## {title}")
            for p in files[:35]:
                rel = p.relative_to(mod_dir).as_posix()
                stem = p.stem.lower()
                link = f" [[notes/{stem}]]" if (notes_dir / f"{stem}.md").is_file() else ""
                summary = summarize_rs(p)
                lines.append(f"- `{rel}` — {summary}{link}")
            if len(files) > 35:
                lines.append(f"- ... ({len(files) - 35} more files)")
            lines.append("")

    note_files = sorted(notes_dir.glob("*.md"))
    if note_files:
        lines.append("## Notes")
        lines.append(", ".join(f"[[notes/{p.stem}]]" for p in note_files[:20]))
        lines.append("")

    index_md.write_text("\n".join(lines), encoding="utf-8")


def cmd_scope(mod: str, omp_dir: Path, task: str) -> None:
    index_md, log_md, notes_dir = wiki_paths(omp_dir)
    if not index_md.exists():
        cmd_init(mod, omp_dir)

    out: list[str] = []
    out.append("## Repo Wiki Index")
    out.append(index_md.read_text(encoding="utf-8", errors="replace").strip()[:2000])

    # Match up to 3 relevant note pages by slug or token overlap
    tokens = {w.lower() for w in re.findall(r"[a-zA-Z0-9_]{3,}", task)}
    primary = slugify(task)
    matched: list[Path] = []
    if (notes_dir / f"{primary}.md").is_file():
        matched.append(notes_dir / f"{primary}.md")
    for p in sorted(notes_dir.glob("*.md")):
        if p in matched:
            continue
        if p.stem.lower() in tokens or any(t in p.stem.lower() for t in tokens if len(t) >= 4):
            matched.append(p)
        if len(matched) >= 3:
            break

    if matched:
        out.append("\n## Relevant Prior Notes (do NOT repeat failed approaches)")
        for p in matched:
            out.append(f"### [[notes/{p.stem}]]")
            out.append(p.read_text(encoding="utf-8", errors="replace").strip()[:800])

    if log_md.is_file():
        tail = log_md.read_text(encoding="utf-8", errors="replace").splitlines()[-10:]
        if len(tail) > 1:
            out.append("\n## Recent Attempt Log")
            out.append("\n".join(tail))

    text = "\n".join(out)
    print(text[:MAX_SCOPE_CHARS])


def cmd_record(mod: str, omp_dir: Path, outcome: str, directive: str, reason: str) -> None:
    _, log_md, notes_dir = wiki_paths(omp_dir)
    ts = datetime.datetime.now().strftime("%H:%M")
    clean_reason = " ".join(reason.split())[:180] or "-"
    clean_dir = " ".join(directive.split())[:140]
    entry = f"- [{ts}] **{outcome}** `{clean_dir}` — {clean_reason}"

    with log_md.open("a", encoding="utf-8") as f:
        f.write(entry + "\n")

    slug = slugify(directive)
    note = notes_dir / f"{slug}.md"
    if not note.exists():
        note.write_text(f"# {slug}\n", encoding="utf-8")
    with note.open("a", encoding="utf-8") as f:
        f.write(entry + "\n")

    cmd_init(mod, omp_dir)


def cmd_lint(mod: str, omp_dir: Path) -> None:
    _, log_md, notes_dir = wiki_paths(omp_dir)
    if log_md.is_file():
        lines = log_md.read_text(encoding="utf-8", errors="replace").splitlines()
        if len(lines) > MAX_LOG_LINES + 1:
            log_md.write_text("\n".join([lines[0], *lines[-MAX_LOG_LINES:]]) + "\n", encoding="utf-8")

    for note in list(notes_dir.glob("*.md")):
        lines = [l for l in note.read_text(encoding="utf-8", errors="replace").splitlines() if l.strip()]
        if len(lines) <= 1:
            note.unlink(missing_ok=True)
            continue
        if len(lines) > MAX_NOTE_LINES + 1:
            note.write_text("\n".join([lines[0], *lines[-MAX_NOTE_LINES:]]) + "\n", encoding="utf-8")

    cmd_init(mod, omp_dir)


def main() -> None:
    if len(sys.argv) < 4:
        sys.exit("usage: omp_graph.py init|scope|record|lint <mod> <omp_dir> [args...]")
    cmd, mod, omp_dir = sys.argv[1], sys.argv[2], Path(sys.argv[3])
    if cmd == "init":
        cmd_init(mod, omp_dir)
    elif cmd == "scope":
        cmd_scope(mod, omp_dir, sys.argv[4] if len(sys.argv) > 4 else "")
    elif cmd == "record":
        cmd_record(mod, omp_dir, sys.argv[4], sys.argv[5], sys.argv[6] if len(sys.argv) > 6 else "-")
    elif cmd == "lint":
        cmd_lint(mod, omp_dir)
    else:
        sys.exit(f"unknown command: {cmd}")


if __name__ == "__main__":
    main()
