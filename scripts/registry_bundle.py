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
import io
import json
import re
import shutil
import subprocess
import sys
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
    "railcraft": ["Transportation", "Technology"],
    "rustpower_2": ["Technology", "Decoration", "Utility"],
}

DEFAULT_TAGS: dict[str, list[str]] = {
    "applied_energistics": ["storage", "automation", "networks", "crafting"],
    "buildrust": ["pipes", "engines", "quarry", "automation", "builders"],
    "computercraft": ["lua", "computers", "turtles", "automation"],
    "equivalent_rust_2": ["emc", "alchemy", "transmutation", "condenser"],
    "inrustrialcraft_2": ["energy", "eu", "machines", "reactors", "ores"],
    "not_enough_items": ["recipes", "utility", "inventory", "ui"],
    "railcraft": ["trains", "rails", "transport", "automation"],
    "rustpower_2": ["logic", "tubes", "frames", "microblocks", "6502"],
}

QA_PREFIXES: dict[str, tuple[str, ...]] = {
    "applied_energistics": ("ae_", "ae1", "ae2", "ae3", "ae4", "applied_energistics"),
    "buildrust": ("bc_", "buildrust"),
    "computercraft": ("cc_", "computercraft"),
    "equivalent_rust_2": ("ee_", "ee2_", "equivalent_exchange"),
    "inrustrialcraft_2": ("ic_", "ic2_", "industrialcraft"),
    "not_enough_items": ("nei_", "not_enough_items"),
    "railcraft": ("rc_", "railcraft"),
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
            if sum(1 for a in alpha.get_flattened_data() if a > 32) > (t.width * t.height) * 0.2:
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


def collect_screenshots(
    mod_dir: Path,
    mod_id: str,
    mod_name: str,
    summary: str,
    shots_dir: Path,
    override_dir: str | None,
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
            out_base = shots_dir / f"{idx:02d}_{re.sub(r'[^a-z0-9_-]', '_', src.stem.lower())}"
            written = save_shot_fit(im, out_base)
            saved.append(f"screenshots/{written.name}")
        except OSError:
            continue

    if not saved:
        sheet = make_showcase_sheet(mod_dir, mod_id, mod_name, summary, shots_dir / "01_texture_showcase")
        if sheet:
            saved.append(f"screenshots/{sheet.name}")
            source_note = "auto-generated texture showcase (replace with in-game screenshots if desired)"
    return saved, source_note or "none"


def bundle_mod(
    mod_id: str,
    ai_tool: str,
    force_ai: bool,
    mc_version: str,
    icon_override: str | None,
    shots_override: str | None,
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
        description = f"# {name}\n\n{summary}\n\nPort of {name} for the Horizon engine (Minecraft {mc_version})."
    description = description[:DESC_MAX_LEN]

    out_dir = OUT_ROOT / mid
    out_dir.mkdir(parents=True, exist_ok=True)

    icon_note = make_icon(mod_dir, mid, name, out_dir / "icon.png", icon_override)
    shots, shots_note = collect_screenshots(mod_dir, mid, name, summary, out_dir / "screenshots", shots_override)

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
    ap.add_argument("--screenshots", default=None, help="Explicit folder of screenshots to include.")
    args = ap.parse_args()

    mc_version = args.mc_version or detect_mc_version()
    if args.mod == "all":
        mod_ids = sorted(p.name for p in MODS_ROOT.iterdir() if p.is_dir() and p.name != "example_mod")
    else:
        mod_ids = [m.strip() for m in args.mod.split(",") if m.strip()]

    for mid in mod_ids:
        out_dir = bundle_mod(mid, args.ai, args.force_ai, mc_version, args.icon, args.screenshots)
        print(f"Bundle ready: {out_dir.relative_to(ROOT).as_posix()}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
