#!/usr/bin/env python3
"""Collect Horizon registry submission metadata and assets for a mod.

Outputs a git-ignored bundle in ``target/registry/<id>/`` containing everything
needed for the Horizon registry submission form *except* the ``.hmod`` and its
``.minisig`` (which are built and signed by ``.github/workflows/release-mods.yml``).

Usage:
  python3 scripts/registry_bundle.py --mod buildrust
  python3 scripts/registry_bundle.py --mod buildrust --ai claude
  python3 scripts/registry_bundle.py --mod buildrust --screenshots path/to/shots
  python3 scripts/registry_bundle.py --mod all
"""
from __future__ import annotations

import argparse
import hashlib
import io
import json
import math
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
MODS_ROOT = ROOT / "mods"
OUT_ROOT = ROOT / "target" / "registry"

ALLOWED_CATEGORIES = [
    "Adventure",
    "Decoration",
    "Economy",
    "Equipment",
    "Food",
    "Game mechanics",
    "Library",
    "Magic",
    "Management",
    "Minigame",
    "Mobs",
    "Optimization",
    "Social",
    "Storage",
    "Technology",
    "Transportation",
    "Utility",
    "World generation",
]

DEFAULT_CATEGORIES: dict[str, list[str]] = {
    "applied_energistics": ["Storage", "Technology"],
    "buildrust": ["Technology", "Transportation", "Utility"],
    "computercraft": ["Technology", "Utility"],
    "equivalent_rust_2": ["Magic", "Technology", "Equipment"],
    "inrustrialcraft_2": ["Technology", "Equipment", "World generation"],
    "not_enough_items": ["Utility", "Library"],
    "rustyrails": ["Transportation", "Technology"],
    "rustpower_2": ["Technology", "Decoration", "Utility"],
}

DEFAULT_TAGS: dict[str, list[str]] = {
    "applied_energistics": ["storage", "automation", "networks", "crafting"],
    "buildrust": ["pipes", "engines", "quarry", "automation", "builders"],
    "computercraft": ["lua", "computers", "turtles", "automation"],
    "equivalent_rust_2": ["emc", "alchemy", "transmutation", "condenser"],
    "inrustrialcraft_2": ["energy", "eu", "machines", "reactors", "ores"],
    "not_enough_items": ["recipes", "utility", "inventory", "ui"],
    "rustyrails": ["trains", "rails", "transport", "automation"],
    "rustpower_2": ["logic", "tubes", "frames", "microblocks", "6502"],
}

QA_PREFIXES: dict[str, tuple[str, ...]] = {
    "applied_energistics": ("ae_", "ae1", "ae2", "ae3", "ae4", "applied_energistics"),
    "buildrust": ("bc_", "buildrust"),
    "computercraft": ("cc_", "computercraft"),
    "equivalent_rust_2": ("ee_", "ee2_", "equivalent_exchange"),
    "inrustrialcraft_2": ("ic_", "ic2_", "industrialcraft"),
    "not_enough_items": ("nei_", "not_enough_items"),
    "rustyrails": ("rc_", "rustyrails"),
    "rustpower_2": ("rp_", "rp2_", "redpower"),
}

ICON_SIZE = 256
ICON_MAX_BYTES = 256 * 1024
SHOT_MAX_BYTES = 1024 * 1024
SHOT_MIN_W, SHOT_MIN_H = 320, 180
SHOT_MAX_W, SHOT_MAX_H = 3840, 2160
SHOT_MAX_COUNT = 8
DESC_MIN_LEN = 50
DESC_MAX_LEN = 10_000


def detect_mc_version() -> str:
    pkg = ROOT / "scripts" / "package_hooks.py"
    if pkg.is_file():
        m = re.search(r'game\s*=\s*"([^"]+)"', pkg.read_text(encoding="utf-8", errors="ignore"))
        if m:
            return m.group(1)
    return "26.4.1"


def repo_https_url() -> str:
    try:
        r = subprocess.run(
            ["git", "-C", str(ROOT), "remote", "get-url", "origin"],
            capture_output=True, text=True, check=False,
        )
        url = r.stdout.strip()
    except OSError:
        return ""
    if not url:
        return ""
    url = re.sub(r"\.git$", "", url)
    m = re.match(r"git@github\.com:(.+)", url)
    if m:
        url = f"https://github.com/{m.group(1)}"
    return url


def load_toml(path: Path) -> dict:
    if not path.is_file():
        return {}
    return tomllib.loads(path.read_text(encoding="utf-8"))


def slug_id(raw: str) -> str:
    return re.sub(r"[^a-z0-9_]", "_", raw.lower()).strip("_")


def clean_tags(tags: list[str]) -> list[str]:
    out: list[str] = []
    for t in tags:
        s = re.sub(r"[^a-z0-9-]", "-", t.lower().strip()).strip("-")
        if s and s not in out:
            out.append(s)
        if len(out) >= 10:
            break
    return out


def clean_categories(cats: list[str]) -> list[str]:
    lookup = {c.lower(): c for c in ALLOWED_CATEGORIES}
    out: list[str] = []
    for c in cats:
        hit = lookup.get(c.strip().lower())
        if hit and hit not in out:
            out.append(hit)
        if len(out) >= 3:
            break
    return out or ["Technology"]


def git_what_changed(mod_id: str) -> str:
    mod_rel = f"mods/{mod_id}"
    try:
        tag_r = subprocess.run(
            ["git", "-C", str(ROOT), "describe", "--tags", "--abbrev=0"],
            capture_output=True, text=True, check=False,
        )
        rev_range = f"{tag_r.stdout.strip()}..HEAD" if tag_r.returncode == 0 and tag_r.stdout.strip() else "HEAD~20..HEAD"
        r = subprocess.run(
            ["git", "-C", str(ROOT), "log", "--no-merges", "--pretty=format:- %s", rev_range, "--", mod_rel],
            capture_output=True, text=True, check=False,
        )
        lines = [ln.strip() for ln in r.stdout.splitlines() if ln.strip()][:20]
    except OSError:
        lines = []
    if not lines:
        return "Initial Horizon registry release."
    return "\n".join(lines)


def call_ai(tool: str, prompt: str) -> str | None:
    candidates = [tool] if tool not in ("auto", "none") else ["claude", "agy"]
    for name in candidates:
        exe = shutil.which(name)
        if not exe:
            continue
        if name == "claude":
            cmd = [exe, "-p", prompt]
        elif name == "agy":
            cmd = [exe, "-p", prompt]
        else:
            continue
        try:
            r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, timeout=90, check=False)
            if r.returncode == 0 and r.stdout.strip():
                return r.stdout.strip()
        except (OSError, subprocess.SubprocessError):
            continue
    return None


def parse_json_block(text: str) -> dict | None:
    text = text.strip()
    m = re.search(r"```(?:json)?\s*(\{.*?\})\s*```", text, re.DOTALL)
    raw = m.group(1) if m else text
    try:
        data = json.loads(raw)
        return data if isinstance(data, dict) else None
    except ValueError:
        s, e = raw.find("{"), raw.rfind("}")
        if s != -1 and e > s:
            try:
                data = json.loads(raw[s : e + 1])
                return data if isinstance(data, dict) else None
            except ValueError:
                return None
    return None


def collect_textures(mod_dir: Path, mod_id: str) -> list[Path]:
    tex_root = mod_dir / "content" / "assets" / mod_id / "textures"
    if not tex_root.is_dir():
        return []
    files = sorted(p for p in tex_root.rglob("*.png") if "gui" not in p.parts)
    if not files:
        files = sorted(tex_root.rglob("*.png"))
    return files


def load_font(size: int) -> ImageFont.ImageFont | ImageFont.FreeTypeFont:
    for path in (
        "C:/Windows/Fonts/segoeui.ttf",
        "C:/Windows/Fonts/arial.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ):
        if Path(path).is_file():
            try:
                return ImageFont.truetype(path, size)
            except OSError:
                pass
    return ImageFont.load_default()


def save_png_under(img: Image.Image, out: Path, max_bytes: int) -> None:
    img.save(out, "PNG", optimize=True)
    if out.stat().st_size <= max_bytes:
        return
    quant = img.convert("RGBA").quantize(colors=256)
    quant.save(out, "PNG", optimize=True)


def save_shot_fit(img: Image.Image, out: Path) -> Path:
    w, h = img.size
    scale = 1.0
    if w > SHOT_MAX_W or h > SHOT_MAX_H:
        scale = min(SHOT_MAX_W / w, SHOT_MAX_H / h)
    elif w < SHOT_MIN_W or h < SHOT_MIN_H:
        scale = max(SHOT_MIN_W / max(w, 1), SHOT_MIN_H / max(h, 1))
    if scale != 1.0:
        img = img.resize((max(SHOT_MIN_W, int(round(w * scale))), max(SHOT_MIN_H, int(round(h * scale)))), Image.NEAREST if scale > 1.5 else Image.LANCZOS)

    png_path = out.with_suffix(".png")
    buf = io.BytesIO()
    img.save(buf, "PNG", optimize=True)
    if len(buf.getvalue()) <= SHOT_MAX_BYTES:
        png_path.write_bytes(buf.getvalue())
        return png_path

    rgb = img.convert("RGB")
    jpg_path = out.with_suffix(".jpg")
    for q in range(90, 40, -5):
        buf = io.BytesIO()
        rgb.save(buf, "JPEG", quality=q, optimize=True)
        if len(buf.getvalue()) <= SHOT_MAX_BYTES:
            jpg_path.write_bytes(buf.getvalue())
            return jpg_path
    jpg_path.write_bytes(buf.getvalue())
    return jpg_path


def make_icon(mod_dir: Path, mod_id: str, mod_name: str, out: Path, override: str | None) -> str:
    if override:
        src = Path(override)
        if src.is_file():
            im = Image.open(src).convert("RGBA")
            s = min(im.size)
            left, top = (im.width - s) // 2, (im.height - s) // 2
            im = im.crop((left, top, left + s, top + s))
            target = max(64, min(1024, s))
            im = im.resize((target, target), Image.LANCZOS)
            save_png_under(im, out, ICON_MAX_BYTES)
            return f"copied from {src}"

    for candidate in (mod_dir / "icon.png", mod_dir / "art" / "icon.png"):
        if candidate.is_file():
            im = Image.open(candidate).convert("RGBA")
            s = min(im.size)
            left, top = (im.width - s) // 2, (im.height - s) // 2
            im = im.crop((left, top, left + s, top + s)).resize((ICON_SIZE, ICON_SIZE), Image.LANCZOS)
            save_png_under(im, out, ICON_MAX_BYTES)
            return f"copied from {candidate.relative_to(ROOT).as_posix()}"

    textures = collect_textures(mod_dir, mod_id)
    bg = Image.new("RGBA", (ICON_SIZE, ICON_SIZE), (28, 33, 44, 255))
    draw = ImageDraw.Draw(bg)
    draw.rectangle((4, 4, ICON_SIZE - 5, ICON_SIZE - 5), outline=(92, 138, 198, 255), width=4)

    square_tiles: list[Image.Image] = []
    for p in textures:
        try:
            t = Image.open(p).convert("RGBA")
        except OSError:
            continue
        if t.width == t.height and 8 <= t.width <= 128:
            # Skip mostly transparent sprites
            alpha = t.getchannel("A")
            pixels = alpha.get_flattened_data() if hasattr(alpha, "get_flattened_data") else alpha.getdata()
            if sum(1 for a in pixels if a > 32) > (t.width * t.height) * 0.2:
                square_tiles.append(t)
        if len(square_tiles) >= 40:
            break

    # Pick 4 visually distinct tiles across the list
    chosen: list[Image.Image] = []
    if len(square_tiles) >= 4:
        step = len(square_tiles) / 4
        chosen = [square_tiles[int(i * step)] for i in range(4)]
        tile_px = 96
        gap = 12
        start = (ICON_SIZE - (tile_px * 2 + gap)) // 2
        for idx, tile in enumerate(chosen):
            r, c = divmod(idx, 2)
            resized = tile.resize((tile_px, tile_px), Image.NEAREST)
            bg.alpha_composite(resized, (start + c * (tile_px + gap), start + r * (tile_px + gap)))
        save_png_under(bg, out, ICON_MAX_BYTES)
        return "generated 2x2 pixel-art collage from mod textures"
    elif square_tiles:
        resized = square_tiles[0].resize((176, 176), Image.NEAREST)
        bg.alpha_composite(resized, ((ICON_SIZE - 176) // 2, (ICON_SIZE - 176) // 2))
        save_png_under(bg, out, ICON_MAX_BYTES)
        return "generated from first mod texture"

    # Monogram fallback
    font = load_font(96)
    initials = "".join(w[0] for w in re.split(r"[\s_-]+", mod_name) if w)[:2].upper() or "M"
    bbox = draw.textbbox((0, 0), initials, font=font)
    tw, th = bbox[2] - bbox[0], bbox[3] - bbox[1]
    draw.text(((ICON_SIZE - tw) // 2, (ICON_SIZE - th) // 2 - 8), initials, fill=(235, 240, 248, 255), font=font)
    save_png_under(bg, out, ICON_MAX_BYTES)
    return "generated monogram fallback"


def make_showcase_sheet(mod_dir: Path, mod_id: str, mod_name: str, summary: str, out: Path) -> Path | None:
    textures = collect_textures(mod_dir, mod_id)
    if not textures:
        return None
    w, h = 1280, 720
    canvas = Image.new("RGB", (w, h), (22, 26, 35))
    draw = ImageDraw.Draw(canvas)
    title_font = load_font(44)
    sub_font = load_font(22)
    draw.text((48, 32), mod_name, fill=(240, 244, 250), font=title_font)
    short_sum = (summary[:96] + "...") if len(summary) > 99 else summary
    draw.text((48, 90), short_sum, fill=(165, 178, 198), font=sub_font)
    draw.line((48, 134, w - 48, 134), fill=(58, 70, 92), width=2)

    cols, rows = 10, 5
    cell = 96
    gap_x = (w - 96 - cols * cell) // (cols - 1)
    gap_y = 14
    top = 158
    drawn = 0
    for p in textures:
        try:
            t = Image.open(p).convert("RGBA")
        except OSError:
            continue
        if t.width < 8 or t.height < 8 or max(t.width, t.height) / min(t.width, t.height) > 2.5:
            continue
        if drawn >= cols * rows:
            break
        r, c = divmod(drawn, cols)
        x = 48 + c * (cell + gap_x)
        y = top + r * (cell + gap_y)
        draw.rounded_rectangle((x - 4, y - 4, x + cell + 4, y + cell + 4), radius=8, fill=(32, 38, 52), outline=(48, 58, 76), width=1)
        scale = min((cell - 12) / t.width, (cell - 12) / t.height)
        nw, nh = max(1, int(t.width * scale)), max(1, int(t.height * scale))
        icon = t.resize((nw, nh), Image.NEAREST)
        canvas.paste(icon, (x + (cell - nw) // 2, y + (cell - nh) // 2), icon)
        drawn += 1

    if drawn == 0:
        return None
    return save_shot_fit(canvas, out)


def _exe_suffix() -> str:
    return ".exe" if os.name == "nt" else ""


def _launcher_homes() -> list[Path]:
    homes: list[Path] = []
    if os.environ.get("HORIZON_LAUNCHER_HOME"):
        homes.append(Path(os.environ["HORIZON_LAUNCHER_HOME"]).expanduser())
    if sys.platform == "darwin":
        homes.append(Path.home() / "Library" / "Application Support" / "horizon-launcher")
    elif os.name == "nt":
        if os.environ.get("APPDATA"):
            homes.append(Path(os.environ["APPDATA"]) / "horizon-launcher")
        if Path("X:/rekkit-build/launcher").is_dir():
            homes.append(Path("X:/rekkit-build/launcher"))
    else:
        xdg = Path(os.environ.get("XDG_DATA_HOME") or (Path.home() / ".local" / "share"))
        homes.append(xdg / "horizon-launcher")
    homes.append(ROOT / "target" / "rekkit-build" / "launcher")
    seen: set[Path] = set()
    out: list[Path] = []
    for h in homes:
        try:
            r = h.resolve() if h.exists() else h
        except OSError:
            continue
        if r not in seen:
            seen.add(r)
            out.append(h)
    return out


def _has_game_bins(d: Path) -> bool:
    exe = _exe_suffix()
    return (d / f"horizon-client{exe}").is_file() and (d / f"horizon-ctl{exe}").is_file()


def _find_bins_for_mod(mod_id: str, bin_dir_override: str | None) -> Path | None:
    if bin_dir_override:
        p = Path(bin_dir_override).expanduser().resolve()
        if _has_game_bins(p):
            return p
        raise SystemExit(f"error: --bin-dir does not contain horizon-client and horizon-ctl: {p}")

    # 1. QA native build pointer (tmp/qa/bins_<mod>.txt)
    bins_txt = ROOT / "tmp" / "qa" / f"bins_{mod_id}.txt"
    if bins_txt.is_file():
        cand = Path(bins_txt.read_text(encoding="utf-8").strip())
        if _has_game_bins(cand):
            return cand

    # 2. Installed Horizon Launcher native builds that include this mod
    native_cands: list[tuple[float, Path]] = []
    for home in _launcher_homes():
        vdir = home / "versions"
        if not vdir.is_dir():
            continue
        for entry in vdir.iterdir():
            if not entry.is_dir() or not _has_game_bins(entry):
                continue
            if (entry / "horizon-native-mods" / mod_id).is_dir():
                native_cands.append((entry.stat().st_mtime, entry))
    if native_cands:
        native_cands.sort(key=lambda pair: pair[0], reverse=True)
        return native_cands[0][1]

    # 3. Build via scripts/qa/native_build.sh if the mod has a 26.4.1 hooks crate
    native_sh = ROOT / "scripts" / "qa" / "native_build.sh"
    if (MODS_ROOT / mod_id / "hooks" / "Cargo.toml").is_file() and native_sh.is_file() and shutil.which("bash"):
        print(f"[{mod_id}] Building native game binary for screenshots via scripts/qa/native_build.sh...")
        r = subprocess.run(["bash", str(native_sh), mod_id], cwd=ROOT, check=False)
        if r.returncode == 0 and bins_txt.is_file():
            cand = Path(bins_txt.read_text(encoding="utf-8").strip())
            if _has_game_bins(cand):
                return cand
    return None


def _find_resources(mc_version: str, bins: Path, resources_override: str | None) -> Path | None:
    if resources_override:
        p = Path(resources_override).expanduser().resolve()
        if p.is_dir():
            return p
        raise SystemExit(f"error: --resources directory not found: {p}")

    cands: list[Path] = [bins / ".local" / "horizon-client" / mc_version]
    e2e_src = ROOT / "target" / "e2e" / "source"
    if e2e_src.is_dir():
        cands.extend(sorted(e2e_src.glob(f"*/.local/horizon-client/{mc_version}")))
        cands.extend(sorted(e2e_src.glob("*/.local/horizon-client/26.*")))
    for home in _launcher_homes():
        vdir = home / "versions"
        if vdir.is_dir():
            cands.extend(sorted(vdir.glob(f"*/.local/horizon-client/{mc_version}")))
            cands.extend(sorted(vdir.glob("*/.local/horizon-client/26.*")))
    for c in cands:
        if c.is_dir() and any(c.iterdir()):
            return c
    return None


def _discover_mod_blocks(mod_dir: Path, mod_id: str) -> list[str]:
    block_dir = mod_dir / "content" / "data" / mod_id / "horizon" / "block"
    if not block_dir.is_dir():
        return []
    return [f"{mod_id}:{p.stem}" for p in sorted(block_dir.glob("*.json"))]


def _camera_angles(cx: float, cy: float, cz: float, tx: float, ty: float, tz: float) -> tuple[float, float]:
    dx = tx - cx
    dy = ty - cy
    dz = tz - cz
    yaw = math.degrees(math.atan2(-dx, dz))
    pitch = math.degrees(-math.atan2(dy, math.hypot(dx, dz)))
    return yaw, pitch


def _ctl_run(ctl_bin: Path, sock: Path, cwd: Path, env: dict[str, str], *words: object, timeout: int = 120) -> tuple[int, dict]:
    cmd = [str(ctl_bin), "--socket", str(sock)] + [str(w) for w in words]
    try:
        res = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=timeout)
    except subprocess.TimeoutExpired:
        return 124, {"error": f"timed out after {timeout}s"}
    lines = res.stdout.strip().splitlines()
    try:
        return res.returncode, json.loads(lines[-1]) if lines else {}
    except ValueError:
        return res.returncode, {"raw": res.stdout.strip(), "stderr": res.stderr.strip()}


def _fill_chunked(ctl, x1: int, y1: int, z1: int, x2: int, y2: int, z2: int, block: str) -> None:
    """Fill a region in chunks <= 32768 blocks so Minecraft's /fill volume limit is never hit."""
    step_x = 16
    step_z = 16
    for x in range(x1, x2 + 1, step_x):
        ex = min(x + step_x - 1, x2)
        for z in range(z1, z2 + 1, step_z):
            ez = min(z + step_z - 1, z2)
            ctl("command", f"fill {x} {y1} {z} {ex} {y2} {ez} {block}", timeout=60)


def _capture_creative_inventory_shots(ctl, mod_id: str, raw_dir: Path, max_shots: int) -> list[Path]:
    """Open the creative inventory, locate this mod's tab(s), and screenshot their items (scrolling if needed)."""
    CREATIVE_DISPLAY = 900
    shots: list[Path] = []
    prefix = f"{mod_id}:"

    def grid_slots() -> list[dict]:
        _, ui = ctl("ui", timeout=30)
        return sorted(
            (
                w for w in ui.get("widgets", [])
                if w.get("kind") == "slot" and w.get("id", "")[5:].isdigit()
                and int(w["id"][5:]) >= CREATIVE_DISPLAY
            ),
            key=lambda w: int(w["id"][5:]),
        )

    def visible_items(slots: list[dict]) -> list[str]:
        out: list[str] = []
        for w in slots:
            stack = w.get("stack")
            if isinstance(stack, dict) and isinstance(stack.get("item"), str):
                out.append(stack["item"])
        return out

    ctl("close", timeout=15)
    ctl("key", "e", "tap")
    ctl("wait", 6)
    _, ui = ctl("ui", timeout=30)
    first = grid_slots()
    if ui.get("screen") != "creative" or not first:
        return shots

    # First grid slot sits at (9, 18) inside CreativeModeInventoryScreen (same layout as e2e_harness.py)
    ox, oy = first[0]["bounds"][0] - 9, first[0]["bounds"][1] - 18
    tab_positions = (
        [(ox + col * 27 + 13, oy - 28 + 16) for col in range(5)]
        + [(ox + col * 27 + 13, oy + 132 + 16) for col in range(5)]
    )
    seen_tab_heads: set[tuple[str, ...]] = set()
    shot_idx = 0

    def capture_current_tab() -> None:
        nonlocal shot_idx
        if len(shots) >= max_shots:
            return
        slots = grid_slots()
        items = visible_items(slots)
        if not any(i.startswith(prefix) for i in items):
            return
        head = tuple(items)
        if head in seen_tab_heads:
            return
        seen_tab_heads.add(head)

        # Screenshot the top of this tab, then scroll down 5 rows at a time to capture remaining items
        prev_view: tuple[str, ...] | None = None
        for page_i in range(1, max_shots - len(shots) + 1):
            cur_view = tuple(items)
            if cur_view == prev_view or not items:
                break
            prev_view = cur_view
            shot_idx += 1
            out_png = raw_dir / f"inventory_items_{shot_idx}.png"
            ctl("scroll-at", 2, 2, 0)  # move cursor off slots so no hover tooltip covers items
            ctl("wait", 2)
            scode, sreply = ctl("screenshot", out_png, timeout=60)
            if not scode and "error" not in sreply and out_png.is_file():
                shots.append(out_png)
            if len(shots) >= max_shots or not slots:
                break
            x, y, w, h = slots[len(slots) // 2]["bounds"]
            for _ in range(5):
                ctl("scroll-at", x + w / 2, y + h / 2, -1)
                ctl("wait", 1)
            slots = grid_slots()
            items = visible_items(slots)

    prev_page: tuple[str, ...] | None = None
    for _ in range(1, 20):
        if len(shots) >= max_shots:
            break
        ctl("click-at", ox + 175 + 10, oy - 50 + 10)  # next creative tab page
        ctl("wait", 3)
        page_first = tuple(visible_items(grid_slots()))
        if page_first == prev_page:
            break
        prev_page = page_first
        capture_current_tab()
        for tx, ty in tab_positions[1:]:
            if len(shots) >= max_shots:
                break
            ctl("click-at", tx, ty)
            ctl("wait", 2)
            capture_current_tab()

    ctl("close", timeout=15)
    return shots


def _discover_mod_items(mod_dir: Path, mod_id: str) -> list[str]:
    """Return sorted `<mod_id>:<item>` IDs declared in content/data/<mod_id>/horizon/item/*.json or content/assets/<mod_id>/items/*.json."""
    found: set[str] = set()
    for rel in (
        Path("content") / "data" / mod_id / "horizon" / "item",
        Path("content") / "assets" / mod_id / "items",
    ):
        d = mod_dir / rel
        if d.is_dir():
            for p in d.rglob("*.json"):
                if p.is_file():
                    found.add(f"{mod_id}:{p.relative_to(d).with_suffix('').as_posix()}")
    return sorted(found)


def _capture_player_inventory_fallback(
    ctl,
    items: list[str],
    raw_dir: Path,
    max_shots: int,
) -> list[Path]:
    """Give up to 36 mod items per page into the player's inventory and capture the in-game inventory screen."""
    shots: list[Path] = []
    if not items or max_shots <= 0:
        return shots
    chunk_size = 36
    for page_idx, start in enumerate(range(0, len(items), chunk_size), start=1):
        if len(shots) >= max_shots:
            break
        batch = items[start : start + chunk_size]
        ctl("close", timeout=15)
        ctl("command", "clear @p", timeout=30)
        for item_id in batch:
            ctl("command", f"give @p {item_id} 1", timeout=30)
        ctl("command", "gamemode survival @p", timeout=30)
        ctl("wait", 4)
        ctl("key", "e", "tap")
        ctl("wait", 6)
        ctl("scroll-at", 2, 2, 0)
        ctl("wait", 2)
        out_png = raw_dir / f"inventory_items_{page_idx}.png"
        scode, sreply = ctl("screenshot", out_png, timeout=60)
        if not scode and "error" not in sreply and out_png.is_file():
            shots.append(out_png)
        ctl("close", timeout=15)
        ctl("command", "gamemode creative @p", timeout=30)
    return shots


def capture_in_game_screenshots(
    mod_dir: Path,
    mod_id: str,
    raw_dir: Path,
    mc_version: str,
    bin_dir_override: str | None,
    resources_override: str | None,
    windowed: bool = False,
) -> tuple[list[Path], str]:
    """Launch Horizon with the mod, place blocks on an in-world showcase platform, and capture in-game inventory shots for items."""
    blocks = _discover_mod_blocks(mod_dir, mod_id)
    items = _discover_mod_items(mod_dir, mod_id)
    if not blocks and not items:
        return [], "mod declares no blocks or items"

    bins = _find_bins_for_mod(mod_id, bin_dir_override)
    if not bins:
        return [], "no built Horizon binary found for this mod"
    resources = _find_resources(mc_version, bins, resources_override)
    if not resources:
        return [], f"no prepared Horizon {mc_version} resources found"

    exe = _exe_suffix()
    client_bin = bins / f"horizon-client{exe}"
    ctl_bin = bins / f"horizon-ctl{exe}"

    game_home = OUT_ROOT / ".game" / mod_id
    if game_home.exists():
        shutil.rmtree(game_home, ignore_errors=True)
    game_home.mkdir(parents=True, exist_ok=True)
    (game_home / ".local" / "horizon-client").mkdir(parents=True, exist_ok=True)
    res_link = game_home / ".local" / "horizon-client" / resources.name
    if os.name == "nt":
        subprocess.run(["cmd", "/c", "mklink", "/J", str(res_link), str(resources)], check=True, capture_output=True)
    else:
        res_link.symlink_to(resources)

    (game_home / "options.txt").write_text("onboardAccessibility:false\ntutorialStep:none\nrenderDistance:12\n", encoding="utf-8")
    (game_home / "horizon-extras.txt").write_text("agentControl:true\n", encoding="utf-8")
    (game_home / "horizon-mods").mkdir(exist_ok=True)
    (game_home / "horizon-mods.txt").write_text(f"mod.{mod_id}:true\n", encoding="utf-8")

    env = os.environ.copy()
    for var in ("HORIZON_LAUNCHER_HOME", "XDG_DATA_HOME", "XDG_CONFIG_HOME"):
        sub = game_home / var.lower()
        sub.mkdir(exist_ok=True)
        env[var] = str(sub)
    env.update({
        "HORIZON_HOME": str(game_home),
        "HORIZON_NO_AUDIO": "1",
        "HORIZON_TELEMETRY_URL": "off",
        "HORIZON_LAUNCHER_NO_SELF_UPDATE": "1",
        "HORIZON_NO_DISCORD": "1",
    })

    sock_root = Path("/tmp" if os.name == "posix" else tempfile.gettempdir())
    sock_dir = sock_root / f"rk-shot-{hashlib.sha1(str(game_home).encode()).hexdigest()[:8]}"
    sock_dir.mkdir(exist_ok=True)
    sock = sock_dir / ("c.json" if os.name == "nt" else "c.sock")
    if sock.exists():
        sock.unlink()

    def ctl(*words: object, timeout: int = 120) -> tuple[int, dict]:
        return _ctl_run(ctl_bin, sock, game_home, env, *words, timeout=timeout)

    raw_dir.mkdir(parents=True, exist_ok=True)
    world_name = f"Showcase_{mod_id}"
    launch_args: list[object] = [
        "launch", "--game", client_bin, "--world", world_name, "--creative", "--wait", "--resources", resources,
    ]
    if not windowed:
        launch_args.append("--offscreen")

    print(f"[{mod_id}] Launching Horizon ({bins.name}) to capture {len(blocks)} block(s) and {len(items)} item(s)...")
    code, reply = ctl(*launch_args, timeout=300)
    if code or "error" in reply:
        return [], f"failed to launch Horizon: {reply.get('error') or reply}"

    captured: list[Path] = []
    try:
        # Clean bright midday showcase environment (no chat spam or mobs)
        for cmd_text in (
            "gamerule send_command_feedback false",
            "gamerule advance_time false",
            "gamerule advance_weather false",
            "gamerule spawn_mobs false",
            "time set 6000",
            "weather clear",
            "difficulty peaceful",
            "kill @e[type=!player]",
        ):
            _, reply = ctl("command", cmd_text, timeout=30)
            if "<--[HERE]" in json.dumps(reply):
                return [], f"the game cannot read {cmd_text!r}: {reply.get('chat')}"

        hud_hidden = False
        if blocks:
            # Lay out all blocks in a clean 2D grid at y=100 with 2-block spacing
            n = len(blocks)
            cols = min(max(4, math.ceil(math.sqrt(n * 1.4))), 12)
            rows = math.ceil(n / cols)
            spacing = 2
            base_y = 200
            max_x = (cols - 1) * spacing
            max_z = (rows - 1) * spacing
            pad = 2

            # Teleport player near the showcase first so chunks around the platform are loaded
            center_x = max_x / 2.0 + 0.5
            center_z = max_z / 2.0 + 0.5
            ctl("tp", center_x, base_y + 1, -pad - 2)
            ctl("wait", 90)

            # Clear sky space and build a clean smooth stone showcase platform
            _fill_chunked(ctl, -pad, base_y, -pad, max_x + pad, base_y + 16, max_z + pad, "minecraft:air")
            _fill_chunked(ctl, -pad, base_y - 1, -pad, max_x + pad, base_y - 1, max_z + pad, "minecraft:smooth_stone")
            # Subtle border around the showcase platform
            ctl("command", f"fill {-pad} {base_y - 1} {-pad} {max_x + pad} {base_y - 1} {-pad} minecraft:polished_andesite")
            ctl("command", f"fill {-pad} {base_y - 1} {max_z + pad} {max_x + pad} {base_y - 1} {max_z + pad} minecraft:polished_andesite")
            ctl("command", f"fill {-pad} {base_y - 1} {-pad} {-pad} {base_y - 1} {max_z + pad} minecraft:polished_andesite")
            ctl("command", f"fill {max_x + pad} {base_y - 1} {-pad} {max_x + pad} {base_y - 1} {max_z + pad} minecraft:polished_andesite")

            for idx, block_id in enumerate(blocks):
                r, c = divmod(idx, cols)
                bx = c * spacing
                bz = r * spacing
                ctl("command", f"setblock {bx} {base_y} {bz} {block_id} replace", timeout=30)

            # Hide HUD and wait for all block meshes to finish uploading
            ctl("key", "f1", "tap")
            hud_hidden = True
            ctl("wait", 20)

            span = max(max_x + 2, max_z + 2, 6)
            dist = max(6.0, span * 0.72)
            height = max(4.5, span * 0.42)

            # Reserve up to 3 slots (of SHOT_MAX_COUNT=8) for in-game inventory item shots
            world_budget = max(2, SHOT_MAX_COUNT - 3)
            shots_plan: list[tuple[str, tuple[float, float, float], tuple[float, float, float]]] = [
                (
                    "01_overview_front",
                    (center_x - dist * 0.65, base_y + height, center_z - dist * 0.85),
                    (center_x, base_y + 0.5, center_z),
                ),
                (
                    "02_overview_back",
                    (center_x + dist * 0.65, base_y + height, center_z + dist * 0.85),
                    (center_x, base_y + 0.5, center_z),
                ),
            ]

            # Add close-up section shots so every block is clearly visible up close
            rows_per_section = max(3, math.ceil(rows / max(1, world_budget - len(shots_plan))))
            sec_idx = 0
            for r0 in range(0, rows, rows_per_section):
                if len(shots_plan) >= world_budget:
                    break
                r1 = min(rows - 1, r0 + rows_per_section - 1)
                sec_idx += 1
                sec_z = ((r0 + r1) / 2.0) * spacing + 0.5
                sec_span = max(max_x + 2, (r1 - r0 + 1) * spacing + 2, 6)
                sec_dist = max(5.5, sec_span * 0.68)
                sec_h = max(3.8, sec_span * 0.38)
                shots_plan.append((
                    f"{len(shots_plan) + 1:02d}_blocks_section_{sec_idx}",
                    (center_x - sec_dist * 0.35, base_y + sec_h, sec_z - sec_dist * 0.88),
                    (center_x, base_y + 0.5, sec_z),
                ))

            for shot_name, cam_pos, target_pos in shots_plan[:world_budget]:
                cx, cy, cz = cam_pos
                tx, ty, tz = target_pos
                yaw, pitch = _camera_angles(cx, cy, cz, tx, ty, tz)
                ctl("tp", tx, base_y + 1, max(-pad - 2, tz - 6))
                ctl("camera", "pose", f"{cx:.2f}", f"{cy:.2f}", f"{cz:.2f}", f"{yaw:.2f}", f"{pitch:.2f}", "--fov", "65")
                ctl("wait", 8)
                out_png = raw_dir / f"{shot_name}.png"
                scode, sreply = ctl("screenshot", out_png, timeout=60)
                if not scode and "error" not in sreply and out_png.is_file():
                    captured.append(out_png)
        else:
            ctl("wait", 15)

        # Capture in-game creative tab(s) showing all items of this mod; fall back to player inventory screen if items live in vanilla tabs
        inv_budget = SHOT_MAX_COUNT - len(captured)
        if inv_budget > 0:
            if hud_hidden:
                ctl("key", "f1", "tap")
                ctl("wait", 210)
            inv_shots = _capture_creative_inventory_shots(ctl, mod_id, raw_dir, inv_budget)
            if not inv_shots and items:
                inv_shots = _capture_player_inventory_fallback(ctl, items, raw_dir, inv_budget)
            captured.extend(inv_shots)
    finally:
        ctl("close", timeout=15)
        ctl("camera", "off", timeout=15)
        ctl("quit", timeout=60)

    if not captured:
        return [], "Horizon launched but no screenshots were written"
    return captured, f"captured in-game in Horizon ({len(blocks)} blocks, {len(items)} items across {len(captured)} shot(s))"


def collect_screenshots(
    mod_dir: Path,
    mod_id: str,
    mod_name: str,
    summary: str,
    shots_dir: Path,
    override_dir: str | None,
    mc_version: str = "26.4.1",
    capture: bool = True,
    bin_dir_override: str | None = None,
    resources_override: str | None = None,
    windowed: bool = False,
) -> tuple[list[str], str]:
    if shots_dir.exists():
        shutil.rmtree(shots_dir)
    shots_dir.mkdir(parents=True, exist_ok=True)

    sources: list[Path] = []
    source_note = ""
    if override_dir:
        d = Path(override_dir)
        if d.is_dir():
            sources = sorted(p for p in d.iterdir() if p.suffix.lower() in (".png", ".jpg", ".jpeg"))
            source_note = f"from {d}"
    if not sources and capture:
        raw_dir = OUT_ROOT / ".raw-shots" / mod_id
        if raw_dir.exists():
            shutil.rmtree(raw_dir, ignore_errors=True)
        sources, cap_note = capture_in_game_screenshots(
            mod_dir, mod_id, raw_dir, mc_version, bin_dir_override, resources_override, windowed=windowed
        )
        if sources:
            source_note = cap_note
        else:
            print(f"[{mod_id}] In-game screenshot capture skipped ({cap_note}); checking existing screenshots.", file=sys.stderr)
    if not sources and (mod_dir / "screenshots").is_dir():
        d = mod_dir / "screenshots"
        sources = sorted(p for p in d.iterdir() if p.suffix.lower() in (".png", ".jpg", ".jpeg"))
        source_note = f"from {d.relative_to(ROOT).as_posix()}"
    if not sources and (ROOT / "tmp" / "qa").is_dir():
        prefixes = QA_PREFIXES.get(mod_id, (mod_id,))
        qa_dir = ROOT / "tmp" / "qa"
        matches = []
        for p in sorted(qa_dir.iterdir()):
            if p.is_file() and p.suffix.lower() in (".png", ".jpg", ".jpeg"):
                low = p.name.lower()
                if any(low.startswith(pref) for pref in prefixes):
                    matches.append(p)
        if matches:
            sources = matches
            source_note = "matched from tmp/qa/"

    saved: list[str] = []
    for idx, src in enumerate(sources[:SHOT_MAX_COUNT], start=1):
        try:
            im = Image.open(src)
            stem = re.sub(r"^\d+_", "", src.stem.lower())
            out_base = shots_dir / f"{idx:02d}_{re.sub(r'[^a-z0-9_-]', '_', stem)}"
            written = save_shot_fit(im, out_base)
            saved.append(f"screenshots/{written.name}")
        except OSError:
            continue

    return saved, source_note or "none (in-game capture required — 2D sprite sheet fallback disabled)"


def bundle_mod(
    mod_id: str,
    ai_tool: str,
    force_ai: bool,
    mc_version: str,
    icon_override: str | None,
    shots_override: str | None,
    capture: bool = True,
    bin_dir_override: str | None = None,
    resources_override: str | None = None,
    windowed: bool = False,
) -> Path:
    mod_dir = MODS_ROOT / mod_id
    if not mod_dir.is_dir():
        raise SystemExit(f"error: mod folder not found: {mod_dir}")

    manifest = load_toml(mod_dir / "content" / "horizon-mod.toml")
    registry = load_toml(mod_dir / "horizon-registry.toml")
    release_meta = {}
    if (mod_dir / "rekkit-release.json").is_file():
        try:
            release_meta = json.loads((mod_dir / "rekkit-release.json").read_text(encoding="utf-8"))
        except ValueError:
            pass

    mid = slug_id(str(manifest.get("id") or mod_id))
    version = str(manifest.get("version") or "0.1.0")
    name = str(registry.get("name") or manifest.get("name") or mod_id)
    license_id = str(registry.get("license") or "MIT")
    authors = list(registry.get("authors") or manifest.get("authors") or ["Rekkit Contributors"])
    summary = str(registry.get("summary") or manifest.get("description") or "").strip().replace("\n", " ")
    description = str(registry.get("description") or manifest.get("description") or "").strip()
    categories = clean_categories(list(registry.get("categories") or DEFAULT_CATEGORIES.get(mod_id, ["Technology"])))
    tags = clean_tags(list(registry.get("tags") or DEFAULT_TAGS.get(mod_id, [])))
    what_changed = git_what_changed(mod_id)

    readme = mod_dir / "README.md"
    if len(description) < DESC_MIN_LEN and readme.is_file():
        description = readme.read_text(encoding="utf-8").strip()

    needs_ai = force_ai or not summary or len(description) < DESC_MIN_LEN or not tags
    ai_used = False
    if ai_tool != "none" and needs_ai:
        prompt = (
            f"Write Horizon mod registry metadata as strict JSON for mod '{name}' (id: {mid}, version: {version}).\n"
            f"Current summary: {summary!r}\n"
            f"Current description:\n{description[:1500]}\n"
            f"Recent commits:\n{what_changed}\n"
            f"Allowed categories (pick 1 to 3): {', '.join(ALLOWED_CATEGORIES)}\n"
            f"Return JSON with keys: summary (1 line, <=140 chars), description (Markdown, 120-2000 chars), "
            f"what_changed (Markdown bullets), categories (array of 1-3 allowed names), tags (array of <=10 lowercase words/digits/-)."
        )
        raw = call_ai(ai_tool, prompt)
        parsed = parse_json_block(raw) if raw else None
        if parsed:
            ai_used = True
            if force_ai or not summary:
                summary = str(parsed.get("summary") or summary).strip().replace("\n", " ")
            if force_ai or len(description) < DESC_MIN_LEN:
                description = str(parsed.get("description") or description).strip()
            if parsed.get("what_changed") and (force_ai or what_changed == "Initial Horizon registry release."):
                what_changed = str(parsed["what_changed"]).strip()
            if force_ai or not registry.get("categories"):
                if isinstance(parsed.get("categories"), list):
                    categories = clean_categories(parsed["categories"])
            if force_ai or not tags:
                if isinstance(parsed.get("tags"), list):
                    tags = clean_tags(parsed["tags"])

    if len(description) < DESC_MIN_LEN:
        description = f"# {name}\n\n{summary}\n\nNative Rust mod for the Horizon engine (Minecraft {mc_version})."
    description = description[:DESC_MAX_LEN]

    out_dir = OUT_ROOT / mid
    out_dir.mkdir(parents=True, exist_ok=True)

    icon_note = make_icon(mod_dir, mid, name, out_dir / "icon.png", icon_override)
    shots, shots_note = collect_screenshots(
        mod_dir, mid, name, summary, out_dir / "screenshots", shots_override,
        mc_version=mc_version, capture=capture, bin_dir_override=bin_dir_override,
        resources_override=resources_override, windowed=windowed,
    )

    base_repo = repo_https_url()
    source_url = f"{base_repo}/tree/main/mods/{mod_id}" if base_repo else ""
    release_hint = (
        f"{base_repo}/releases/latest/download/{mid}-{version}.hmod" if base_repo else f"{mid}-{version}.hmod"
    )

    pub_src = ROOT / "minisign.pub"
    pub_text = ""
    if pub_src.is_file():
        pub_text = pub_src.read_text(encoding="utf-8").strip()
        shutil.copyfile(pub_src, out_dir / "minisign.pub")

    (out_dir / "description.md").write_text(description + "\n", encoding="utf-8")
    (out_dir / "what-changed.md").write_text(what_changed + "\n", encoding="utf-8")

    metadata = {
        "kind": "mod",
        "id": mid,
        "version": version,
        "for_minecraft": mc_version,
        "name": name,
        "license": license_id,
        "summary": summary,
        "description_file": "description.md",
        "what_changed_file": "what-changed.md",
        "categories": categories,
        "tags": tags,
        "authors": authors,
        "authors_csv": ", ".join(authors),
        "source_url": source_url,
        "icon": "icon.png",
        "screenshots": shots,
        "brand_approved": bool(release_meta.get("brand_approved", False)),
        "artifact": {
            "built_on": "GitHub Actions (.github/workflows/release-mods.yml)",
            "expected_filename": f"{mid}-{version}.hmod",
            "expected_signature": f"{mid}-{version}.hmod.minisig",
            "expected_download_url": release_hint,
        },
        "signature": {
            "public_key_file": "minisign.pub" if pub_text else None,
            "public_key": pub_text or None,
        },
        "ai_used": ai_used,
    }
    (out_dir / "metadata.json").write_text(json.dumps(metadata, indent=2) + "\n", encoding="utf-8")

    guide = f"""# Registry Submission Bundle: {name} (`{mid}`)

Paste these values into the Horizon registry form (or PR on `horizon-rust/horizon-mods`).
The `.hmod` and `.minisig` files are built and signed by GitHub Actions.

| Field | Value |
|---|---|
| **Kind** | Mod (`.hmod`) |
| **File** | `{mid}-{version}.hmod` (from GitHub Release: {release_hint}) |
| **Id** | `{mid}` |
| **Version** | `{version}` |
| **For Minecraft** | `{mc_version}` |
| **Name** | {name} |
| **Licence** | {license_id} |
| **Summary** | {summary} |
| **Categories** | {", ".join(categories)} |
| **Tags** | {", ".join(tags)} |
| **Authors** | {", ".join(authors)} |
| **Source code** | {source_url} |
| **Icon** | `icon.png` ({icon_note}) |
| **Screenshots** | {len(shots)} file(s) in `screenshots/` ({shots_note}) |
| **Minisign public key** | `minisign.pub` |
| **Signature** | `{mid}-{version}.hmod.minisig` (from GitHub Release) |

## Files in this folder
- `metadata.json` — structured copy of all fields above
- `description.md` — Markdown description ({len(description)} chars)
- `what-changed.md` — Markdown changelog
- `icon.png` — {ICON_SIZE}x{ICON_SIZE} PNG icon
- `screenshots/` — {len(shots)} validated image(s)
- `minisign.pub` — project public key (if present at repo root)
"""
    (out_dir / "SUBMISSION.md").write_text(guide, encoding="utf-8")
    return out_dir


def main() -> int:
    ap = argparse.ArgumentParser(description="Build Horizon registry submission bundle (excluding .hmod/.minisig).")
    ap.add_argument("--mod", required=True, help="Mod folder name under mods/, or 'all'.")
    ap.add_argument("--ai", choices=("auto", "claude", "agy", "none"), default="auto", help="AI tool for missing/forced text fields.")
    ap.add_argument("--force-ai", action="store_true", help="Regenerate summary/description/changelog/tags with AI even if present.")
    ap.add_argument("--mc-version", default=None, help="Target Minecraft version (default: detected from package_hooks.py).")
    ap.add_argument("--icon", default=None, help="Explicit icon image path.")
    ap.add_argument("--screenshots", default=None, help="Explicit folder of screenshots to include (skips in-game capture).")
    ap.add_argument("--no-capture", action="store_true", help="Skip launching Horizon for in-game screenshots.")
    ap.add_argument("--bin-dir", default=None, help="Prebuilt Horizon directory containing horizon-client and horizon-ctl.")
    ap.add_argument("--resources", default=None, help="Prepared Horizon resources directory (26.4.1).")
    ap.add_argument("--windowed", action="store_true", help="Show the Horizon game window while taking screenshots (default: offscreen).")
    args = ap.parse_args()

    mc_version = args.mc_version or detect_mc_version()
    if args.mod == "all":
        mod_ids = sorted(p.name for p in MODS_ROOT.iterdir() if p.is_dir() and p.name != "example_mod")
    else:
        mod_ids = [m.strip() for m in args.mod.split(",") if m.strip()]

    for mid in mod_ids:
        out_dir = bundle_mod(
            mid, args.ai, args.force_ai, mc_version, args.icon, args.screenshots,
            capture=not args.no_capture, bin_dir_override=args.bin_dir,
            resources_override=args.resources, windowed=args.windowed,
        )
        print(f"Bundle ready: {out_dir.relative_to(ROOT).as_posix()}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
