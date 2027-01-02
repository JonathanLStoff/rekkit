#!/usr/bin/env python3
"""tooltip_photo.py PHOTO.png...   what a player can read in the item tooltip on a screenshot of the game.

A line drawn with no opacity keeps its room in the box and shows nothing: every mod's own lines were lost that way once,
and no check of the item's data could see it. So the harness (`expect_tooltip`) reads the picture: it finds the box, then
matches the lit pixels with the game's own font."""
from __future__ import annotations

import sys
from functools import lru_cache
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import checkout  # noqa: E402
from art import read_png  # noqa: E402

LIT = 75  # a letter's shadow is a quarter as bright as the letter: 63 at most


@lru_cache(maxsize=1)
def font() -> dict[tuple[int, ...], str]:
    """The game's ASCII letters: {the rows lit in each column, as bits: the letter}. {} with no game resources prepared here."""
    sheets = [p for root in ("target/e2e/source", "horizon") for p in checkout.shared(root).glob(
        ("*/" if root != "horizon" else "") + ".local/horizon-client/26.*/assets/minecraft/textures/font/ascii.png")]
    if not sheets:
        return {}
    w, _, sheet = read_png(max(sheets, key=lambda p: p.stat().st_mtime))
    letters = {}
    for code in range(33, 127):
        left, top = code % 16 * 8, code // 16 * 8
        columns = [sum((sheet[(top + y) * w + left + x][3] > 0) << y for y in range(8)) for x in range(8)]
        while columns and not columns[-1]:
            columns.pop()
        if columns:
            letters.setdefault(tuple(columns), chr(code))
    return letters


def box(w: int, h: int, pixels: list, scale: int) -> tuple[int, int, int, int] | None:
    """The inside of the tooltip: the biggest patch of the near-black purple the game draws tooltips on."""
    rows = {}
    for y in range(h):
        xs = [x for x, (r, g, b, _) in enumerate(pixels[y * w:(y + 1) * w]) if r < 48 and abs(r - b) <= 3 and 10 <= r - g <= 18]
        if len(xs) >= 20 * scale:
            rows[y] = xs
    runs, last = [], None
    for y in sorted(rows):
        if last is None or y - last > 10 * scale:  # a line of text that fills the box hides its background
            runs.append([])
        runs[-1].append(y)
        last = y
    runs = [r for r in runs if len(r) >= 8 * scale]
    if not runs:
        return None
    ys = max(runs, key=lambda r: sum(len(rows[y]) for y in r))
    row = max((rows[y] for y in ys), key=len)
    return row[0] + 3 * scale, ys[0] + 3 * scale, row[-1] - 3 * scale, ys[-1] - 3 * scale


def read_row(cells: list[int]) -> tuple[int, str]:
    """(columns left unread, the text) of one line, given the rows lit in each column. Letters stand one empty column apart."""
    letters, text, missed, x, gap = font(), "", 0, 0, 0
    while x < len(cells):
        if not cells[x]:
            gap += 1
            x += 1
            continue
        if text and gap >= 4:
            text += " "
        gap = 0
        for width in range(8, 0, -1):
            found = letters.get(tuple(cells[x:x + width]))
            if found and not any(cells[x + width:x + width + 1]):
                text += found
                x += width
                break
        else:
            text += "?"
            while x < len(cells) and cells[x]:
                missed += 1
                x += 1
    return missed, text


def read(path: Path) -> tuple[list[str], int]:
    """(the lines a player can read, how many lines the box has room for); ([], 0) without a tooltip."""
    w, h, pixels = read_png(path)
    scale = max(1, min(w // 320, h // 240))
    inside = box(w, h, pixels, scale)
    if inside is None:
        return [], 0
    left, top, right, bottom = inside
    lit = [[max(pixels[y * w + x][:3]) > LIT for x in range(left, right + 1)] for y in range(top, min(h, bottom + 1 + 3 * scale))]
    bands, open_ = [], False
    for y, row in enumerate(lit[:bottom - top + 1]):
        if any(row):
            if not open_:
                bands.append([y, y])
            bands[-1][1] = y
        open_ = any(row)
    lines = []
    for first, _ in bands:
        start = min(x for y in range(first, min(first + 8 * scale, len(lit))) for x, on in enumerate(lit[y]) if on)
        tries = []
        for above in range(5):  # a line with no tall letter starts lower than its row
            y0 = first - above * scale + scale // 2
            cells = []
            for x in range(start + scale // 2, len(lit[0]), scale):
                cells.append(sum((0 <= y0 + k * scale < len(lit) and lit[y0 + k * scale][x]) << k for k in range(8)))
            tries.append(read_row(cells))
        lines.append(min(tries, key=lambda t: t[0])[1])
    inner = (bottom - top + 1) / scale
    return lines, max(len(lines), 1 if inner < 16 else 1 + round((inner - 10) / 10))


def problem(path: Path, lines: int, texts: list[str]) -> str | None:
    """Why the tooltip on the screenshot is not the one expected: at least `lines` readable lines, and each of `texts` in one."""
    try:
        seen, room = read(path)
    except (OSError, ValueError) as exc:
        return f"tooltip check: no screenshot to read ({exc})"
    shown = f" ({path.name} reads {seen})"
    if not seen:
        return "tooltip check: no tooltip shows" + shown
    if len(seen) < lines:
        why = f"; the box has room for {room}, so a line is drawn see-through (its colour needs 0xFF on top)" if room > len(seen) else ""
        return f"tooltip check: {len(seen)} readable line(s) of the {lines} expected{why}{shown}"
    if texts and not font():
        return "tooltip check: the game's font is not on this computer (./setup.sh prepares it), so nothing was compared"
    missing = [t for t in texts if t not in " ".join(seen)]  # the game wraps a long line
    return f"tooltip check: no line says {missing}{shown}" if missing else None


if __name__ == "__main__":
    for name in sys.argv[1:]:
        print(name, *read(Path(name)))
