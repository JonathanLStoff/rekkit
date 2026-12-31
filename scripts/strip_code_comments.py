#!/usr/bin/env python3
"""Strip all comments from Rust (.rs) and Cargo.toml files safely without corrupting literals.

Hard rule: mod source code must contain zero comments (`//`, `///`, `//!`, `/* ... */`) and
mod Cargo.toml files must contain zero `#` comments.
"""
from __future__ import annotations

import argparse
from pathlib import Path


def strip_rust_comments(src: str) -> str:
    """State-machine stripper for Rust comments; preserves strings, raw strings, byte strings, and char literals."""
    n = len(src)
    i = 0
    out: list[str] = []

    while i < n:
        ch = src[i]

        # Raw strings: r"...", r#"..."#, br"...", br#"..."#, cr"...", cr#"..."#
        if ch in ("r", "b", "c"):
            j = i
            if ch in ("b", "c") and j + 1 < n and src[j + 1] == "r":
                j += 1
            if src[j] == "r":
                k = j + 1
                while k < n and src[k] == "#":
                    k += 1
                if k < n and src[k] == '"':
                    hashes = k - (j + 1)
                    end_delim = '"' + ("#" * hashes)
                    pos = src.find(end_delim, k + 1)
                    if pos == -1:
                        out.append(src[i:])
                        break
                    end = pos + len(end_delim)
                    out.append(src[i:end])
                    i = end
                    continue

        # Normal or byte/c string literal
        if ch == '"' or (ch in ("b", "c") and i + 1 < n and src[i + 1] == '"'):
            start = i
            if ch in ("b", "c"):
                i += 1
            i += 1
            while i < n:
                c = src[i]
                if c == "\\":
                    i += 2
                    continue
                if c == '"':
                    i += 1
                    break
                i += 1
            out.append(src[start:i])
            continue

        # Character or byte-char literal (distinguish from lifetime like 'a or 'static)
        if ch == "'" or (ch == "b" and i + 1 < n and src[i + 1] == "'"):
            start = i
            q = i + 1 if ch == "b" else i
            if q + 2 < n and src[q + 1] == "\\":
                end = q + 2
                while end < n and src[end] != "'" and src[end] != "\n":
                    end += 1
                if end < n and src[end] == "'":
                    out.append(src[start : end + 1])
                    i = end + 1
                    continue
            elif q + 2 < n and src[q + 2] == "'" and src[q + 1] != "\n":
                out.append(src[start : q + 3])
                i = q + 3
                continue

        # Line comments: //, ///, //!
        if ch == "/" and i + 1 < n and src[i + 1] == "/":
            i += 2
            while i < n and src[i] != "\n":
                i += 1
            continue

        # Nested block comments: /* ... */
        if ch == "/" and i + 1 < n and src[i + 1] == "*":
            depth = 1
            i += 2
            while i < n and depth > 0:
                if src[i] == "/" and i + 1 < n and src[i + 1] == "*":
                    depth += 1
                    i += 2
                elif src[i] == "*" and i + 1 < n and src[i + 1] == "/":
                    depth -= 1
                    i += 2
                else:
                    if src[i] == "\n":
                        out.append("\n")
                    i += 1
            continue

        out.append(ch)
        i += 1

    # Collapse trailing whitespace on lines and excess blank lines left behind by stripped comment blocks
    lines = [ln.rstrip() for ln in "".join(out).splitlines()]
    cleaned: list[str] = []
    blank_run = 0
    for ln in lines:
        if ln == "":
            if not cleaned:
                continue
            blank_run += 1
            if blank_run <= 1:
                cleaned.append("")
        else:
            blank_run = 0
            cleaned.append(ln)
    while cleaned and cleaned[-1] == "":
        cleaned.pop()
    return ("\n".join(cleaned) + "\n") if cleaned else ""


def strip_toml_comments(src: str) -> str:
    """Remove `#` comments from Cargo.toml while preserving `#` inside quoted strings."""
    cleaned: list[str] = []
    blank_run = 0
    for raw in src.splitlines():
        in_sq = False
        in_dq = False
        esc = False
        cut = len(raw)
        for idx, c in enumerate(raw):
            if esc:
                esc = False
                continue
            if in_dq:
                if c == "\\":
                    esc = True
                elif c == '"':
                    in_dq = False
            elif in_sq:
                if c == "'":
                    in_sq = False
            else:
                if c == '"':
                    in_dq = True
                elif c == "'":
                    in_sq = True
                elif c == "#":
                    cut = idx
                    break
        ln = raw[:cut].rstrip()
        if ln == "":
            if raw.strip().startswith("#"):
                continue
            if not cleaned:
                continue
            blank_run += 1
            if blank_run <= 1:
                cleaned.append("")
        else:
            blank_run = 0
            cleaned.append(ln)
    while cleaned and cleaned[-1] == "":
        cleaned.pop()
    return ("\n".join(cleaned) + "\n") if cleaned else ""


def strip_tree(root: Path, check_only: bool = False) -> list[Path]:
    """Strip comments from all .rs files under src/ & hooks/src/ and Cargo.toml files under root."""
    dirty: list[Path] = []
    for p in sorted(root.rglob("*")):
        if not p.is_file():
            continue
        if any(part in ("target", ".git", "__pycache__") for part in p.parts):
            continue
        if p.suffix == ".rs":
            old = p.read_text(encoding="utf-8")
            new = strip_rust_comments(old)
            if new != old:
                dirty.append(p)
                if not check_only:
                    p.write_text(new, encoding="utf-8", newline="\n")
        elif p.name == "Cargo.toml":
            old = p.read_text(encoding="utf-8")
            new = strip_toml_comments(old)
            if new != old:
                dirty.append(p)
                if not check_only:
                    p.write_text(new, encoding="utf-8", newline="\n")
    return dirty


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("paths", nargs="+", help="Files or directories to strip/check")
    ap.add_argument("--check", action="store_true", help="Exit 1 if any comments remain (do not modify)")
    args = ap.parse_args()

    dirty: list[Path] = []
    for raw in args.paths:
        p = Path(raw)
        if p.is_dir():
            dirty.extend(strip_tree(p, check_only=args.check))
        elif p.is_file():
            old = p.read_text(encoding="utf-8")
            new = strip_rust_comments(old) if p.suffix == ".rs" else strip_toml_comments(old)
            if new != old:
                dirty.append(p)
                if not args.check:
                    p.write_text(new, encoding="utf-8", newline="\n")

    if args.check:
        for p in dirty:
            print(f"COMMENTS FOUND: {p}")
        return 1 if dirty else 0

    print(f"Stripped comments from {len(dirty)} file(s).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
