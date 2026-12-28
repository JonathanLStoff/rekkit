#!/usr/bin/env python3
"""Find a Horizon hook or host method by name or by what it does, without reading the engine.

The engine declares about 970 hooks, one file each, and its host methods (what a hook may call) in
60 more files. This prints only the few that match, and where a Rekkit mod already uses them.

  find TEXT...   hooks and host methods whose name or first sentence has every word: name, kind and
                 the first sentence; names that match come first; at most --limit
  show NAME      one hook's or method's full declaration and doc, and every use in mods/*/hooks

`listen` hears of it, `cancel` may stop it, `collect` adds to a list, `replace` answers instead of
the game. An event has the declaration's arguments as fields, and pos, state and the like as its
doc says; compile to learn the exact type rather than reading generated code.

Usage:
  make hook-find TEXT="explosion block"
  make hook-show NAME=block_drops
  python3 scripts/hook_find.py find|show ...
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

import checkout

ROOT = Path(__file__).resolve().parents[1]
VOCAB = checkout.shared("horizon") / "crates" / "horizon-mod-vocab" / "src"
FN = re.compile(r"^\s*(?:pub(?:\([a-z]+\))?\s+)?fn\s+([a-z_][a-z0-9_]*)")
OWNER = re.compile(r"^(?:pub(?:\([a-z]+\))?\s+)?(?:trait|impl)\b(?:<[^>]*>)?\s*(?:dyn\s+)?([A-Za-z]\w*)")


def declarations():
    """Every documented fn of the hook catalogue, of the host files and of the registrars (`parts`)."""
    for area in ("hooks", "host", "parts"):
        for path in sorted((VOCAB / area).glob("*.rs")):
            lines = path.read_text(encoding="utf-8").splitlines()
            owner, doc, attrs, i = "", [], [], 0
            while i < len(lines):
                line = lines[i]
                text = line.strip()
                if m := OWNER.match(line):
                    owner, doc, attrs = m[1], [], []
                elif text.startswith("///"):
                    doc.append(text[3:].strip())
                elif text.startswith("#[notes"):
                    while i < len(lines) and not re.search(r'"#*\]\s*$', lines[i]):
                        i += 1  # long prose: the guide pages have it
                elif text.startswith("#["):
                    start = i
                    while i < len(lines) - 1 and lines[start:i + 1] and not lines[i].rstrip().endswith("]"):
                        i += 1
                    attrs.append(" ".join(part.strip() for part in lines[start:i + 1]))
                elif m := FN.match(line):
                    start = i
                    while i < len(lines) - 1 and "{" not in lines[i] and not lines[i].rstrip().endswith(";"):  # `[f64; 3]` ends nothing
                        i += 1
                    sig = "\n".join(part.rstrip() for part in lines[start:i + 1])
                    sig = re.split(r"\s*\{", sig)[0].rstrip(";").strip()
                    hook = next((a for a in attrs if a.startswith("#[hook(")), "")
                    if area == "host" or hook or (area == "parts" and "Registrar" in owner):
                        yield {"name": m[1], "kind": kind(hook, owner), "doc": doc, "sig": sig,
                               "hook": hook, "file": path.relative_to(VOCAB.parents[3]).as_posix(), "line": start + 1}
                    doc, attrs = [], []
                elif not text:
                    doc, attrs = [], []
                i += 1


def kind(hook: str, owner: str) -> str:
    if not hook:
        return "registrar" if "Registrar" in owner else f"host {owner}"
    value = dict(re.findall(r'(\w+)\s*=\s*"([^"]*)"', hook))
    part = f", {value['scope']} part" if "scope" in value else ""
    return f"hook {value.get('side', '?')} {value.get('contract', '?')}{part}"


def first_sentence(doc: list[str], width: int) -> str:
    text = re.sub(r"^Side: \w+[.]\s*", "", " ".join(doc))
    text = re.split(r"(?<=[.])\s", text, maxsplit=1)[0]
    return text if len(text) <= width else text[: width - 1] + "…"


def uses(name: str) -> list[str]:
    """Where a mod's hooks crate (or the shared one) defines or calls it."""
    word = re.compile(rf"\bfn {re.escape(name)}\b|\.{re.escape(name)}\(")
    found = []
    for folder in [*sorted(ROOT.glob("mods/*/hooks/src")), ROOT / "crates" / "rekkit_hooks" / "src"]:
        for path in sorted(folder.rglob("*.rs")):
            for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
                if word.search(line):
                    found.append(f"{path.relative_to(ROOT).as_posix()}:{n}")
    return found


def find(words: list[str], limit: int) -> int:
    words = [w.lower() for w in " ".join(words).split()]
    ranked = []
    for d in declarations():
        name, sentence = d["name"].lower(), first_sentence(d["doc"], 400).lower()
        if all(w in name or w in sentence for w in words):
            ranked.append((-sum(w in name for w in words), not d["hook"], len(name), d))
    ranked.sort(key=lambda r: r[:3])
    for *_, d in ranked[:limit]:
        print(f"{d['name']}  [{d['kind']}]  {first_sentence(d['doc'], 170)}")
    if len(ranked) > limit:
        print(f"... {len(ranked) - limit} more: add a word, or ARGS=--limit={min(len(ranked), 100)}")
    if not ranked:
        print("Nothing matches: try fewer or other words. If the engine lacks it, report a follow_up \"horizon: ...\".")
    return 0  # an answer, not a failure


def type_source(name: str) -> str | None:
    """A struct, enum or type alias of the vocabulary, with its doc and body."""
    start = re.compile(rf"^\s*pub\s+(?:struct|enum|type|trait)\s+{re.escape(name)}\b")
    for path in sorted(VOCAB.rglob("*.rs")):
        lines = path.read_text(encoding="utf-8").splitlines()
        for i, line in enumerate(lines):
            if not start.match(line):
                continue
            first = i
            while first and lines[first - 1].strip().startswith(("///", "#[")):
                first -= 1
            end = i
            if not line.rstrip().endswith(";"):
                indent = line[:len(line) - len(line.lstrip())]
                while end < len(lines) - 1 and lines[end].rstrip() not in (indent + "}", indent + ");"):
                    end += 1
            body = lines[first:end + 1]
            more = [f"    ... {len(body) - 80} more lines"] if len(body) > 80 else []
            return "\n".join([f"{path.relative_to(VOCAB.parents[3]).as_posix()}:{i + 1}", *body[:80], *more])
    return None


def show(name: str) -> int:
    if name[:1].isupper():
        source = type_source(name)
        print(source or f"No type of the hook vocabulary is called {name}.")
        return 0 if source else 1
    matches = [d for d in declarations() if d["name"] == name]
    for d in matches:
        print(f"{d['file']}:{d['line']}  [{d['kind']}]")
        print("\n".join(f"  {line}" for line in d["doc"]))
        if d["hook"]:
            print(f"  {d['hook'][:600]}")
        print(f"  {d['sig']}\n")
    types = sorted({t for d in matches for t in re.findall(r"\b[A-Z]\w+", d["sig"])}
                   - {"Option", "Vec", "Result", "String", "Box", "Self", "Some", "None"})
    if types:
        print(f"Types: {', '.join(types)} (hook-show NAME=<type> prints one)")
    if not matches:
        print(f"No hook or host method is called {name}: make hook-find TEXT=...")
        return 1
    found = uses(name)
    print(f"Used in: {', '.join(found[:12])}{f' and {len(found) - 12} more' if len(found) > 12 else ''}"
          if found else "No mod uses it yet.")
    return 0


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")  # a Windows console may be cp1252
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="action", required=True)
    f = sub.add_parser("find")
    f.add_argument("text", nargs="+")
    f.add_argument("--limit", type=int, default=20)
    s = sub.add_parser("show")
    s.add_argument("name")
    args = parser.parse_args()
    if not VOCAB.is_dir():
        print("horizon/ is not checked out: ./setup.sh", file=sys.stderr)
        return 1
    return find(args.text, args.limit) if args.action == "find" else show(args.name)


if __name__ == "__main__":
    raise SystemExit(main())
