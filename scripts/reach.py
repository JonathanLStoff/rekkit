#!/usr/bin/env python3
"""reach.py [MOD] [--write]: public functions of a mod's src/ that nothing in the game calls; --write records today's.

RustPower 2's volcano was finished and tested, and only its tests called it, so no world had one. Code counts as reached
when the hooks, or code they reach, name it. planning/unreached.json holds the ones already there: the list only shrinks."""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
KNOWN = ROOT / "planning" / "unreached.json"
PUBLIC = re.compile(r"^\s*pub (?:const )?fn (\w+)", re.M)


def end_of(text: str, start: int) -> int:
    """Where the braces opened after `start` close."""
    depth = 0
    for hit in re.compile(r"[{};]").finditer(text, start):
        if hit[0] == ";" and depth == 0:
            return hit.end()
        depth += {"{": 1, "}": -1, ";": 0}[hit[0]]
        if hit[0] == "}" and depth <= 0:
            return hit.end()
    return len(text)


def plain(path: Path) -> str:
    """The code without comments, strings' braces and test modules."""
    text = re.sub(r"(?m)//.*$", "", path.read_text(encoding="utf-8"))
    text = re.sub(r"'[{};]'", "' '", text)
    text = re.sub(r'"(?:[^"\\\n]|\\.)*"', lambda s: re.sub(r"[{};]", " ", s[0]), text)
    while (at := text.find("#[cfg(test)]")) >= 0:
        text = text[:at] + text[end_of(text, at):]
    return text


def unreached(mod_id: str) -> list[str]:
    base = ROOT / "mods" / mod_id
    code = {p.relative_to(base / "src").as_posix(): plain(p) for p in sorted((base / "src").rglob("*.rs")) if "test" not in p.stem}
    hooks = "\n".join(plain(p) for p in sorted((base / "hooks" / "src").rglob("*.rs")))
    functions = [(path, hit[1], text[hit.start():end_of(text, hit.end())]) for path, text in code.items() for hit in PUBLIC.finditer(text)]
    words = {}
    for word in re.findall(r"\w+", hooks + "\n".join(code.values())):
        words[word] = words.get(word, 0) + 1
    dead: list[int] = []
    while True:  # what only unreached code calls is unreached too
        fresh = [i for i, (_, name, body) in enumerate(functions) if i not in dead
                 and words[name] <= len(re.findall(rf"\b{name}\b", body))]
        if not fresh:
            return sorted(f"{functions[i][0]}: {functions[i][1]}" for i in dead)
        for i in fresh:
            for word in re.findall(r"\w+", functions[i][2]):
                words[word] -= 1
        dead += fresh


def problems(mod_id: str) -> list[tuple]:
    """(function, kind, owner, why), as look_checks.py reports them."""
    known = set(json.loads(KNOWN.read_text(encoding="utf-8")).get(mod_id, []))
    return [(name, "never in the game", "hook-engineer",
             "is written but nothing in the game calls it, only tests at most: call it from the hooks (a world feature is "
             "registered with register_feature_type and placed by its JSON), or delete it")
            for name in unreached(mod_id) if name not in known]


def main() -> int:
    names = [a for a in sys.argv[1:] if not a.startswith("--")]
    mods = names or sorted(p.parents[1].name for p in (ROOT / "mods").glob("*/hooks/Cargo.toml"))
    if "--write" in sys.argv[1:]:
        old = json.loads(KNOWN.read_text(encoding="utf-8")) if KNOWN.is_file() else {}
        KNOWN.write_text(json.dumps({**old, **{m: unreached(m) for m in mods}}, indent=1) + "\n", encoding="utf-8")
    found = [(m, p) for m in mods for p in problems(m)]
    for mod_id, (name, *_, why) in found:
        print(f"{mod_id}: {name} {why}")
    print(f"{len(mods)} mods checked, {len(found)} new")
    return bool(found)


if __name__ == "__main__":
    sys.exit(main())
