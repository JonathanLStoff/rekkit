#!/usr/bin/env python3
"""Generate 100% original, palette-locked textures locally with Retro-Diffusion/rd-flow-64.

Themes auto-selected by mod category (override with --theme; open-source mods are ALWAYS skipped):
<<<<<<< HEAD
  - factory   : Industrial & tech fallback (Clean Factory — plain grey steel, one clear accent colour)
=======
  - oxidized  : Industrial & tech fallback (Oxidized Forge — dark iron, burnished copper, verdigris patina)
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
  - arcane    : Eldritch magic mods (Arcane Purple — deep twilight plum, gilded bronze, glowing violet runes)
  - grove     : Non-OSS nature, bees & biome mods (Undertale Grove — crisp dark-outlined vibrant emerald, storybook wood, blossoms)
  - clockwork : Rail, steam & gearworks mods (Brass Clockwork — Victorian brass, walnut, ivory gauges, crimson steam)
  - aperture  : Portal, gravity & high-tech lab mods (Aperture Lab — clean ceramic white, titanium, safety orange & portal cyan)
  - hellforge : Nether, thermal & soul-flame mods (Nether Obsidian & Magma — basalt, molten lava orange, sulfur gold)
  - parchment : Alchemy & dimensional book mods (Gilded Parchment — warm cream, sepia ink, gold leaf, sapphire/emerald)
  - cyber     : Sensors, peripherals & circuit mods (Neon Synth-Cyber — midnight indigo PCB, phosphor cyan, lime & magenta)

Runs on the local GPU (RTX 3070) using X:\\rd-flow-64\\.venv and X:\\rd-flow-64\\hf_cache (0 cloud AI credits,
0 GB on C:). Optionally expands item names via a local OpenAI-compatible LLM (LLAMA_HOST / Ollama) or uses
a fast built-in RD-Flow-64-compliant 130-word caption generator tailored to each unique block/item.

Usage:
  python scripts/qa/rd_flow_retexture.py --mod rusty_nether_ores
  python scripts/qa/rd_flow_retexture.py --mod rustyrails --theme clockwork
  python scripts/qa/rd_flow_retexture.py --mod gravrust_gun --theme aperture
  python scripts/qa/rd_flow_retexture.py --all-flagged --size 64
"""
from __future__ import annotations

import argparse
import base64
import hashlib
import json
import os
import re
import subprocess
import sys
import time
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
if str(ROOT / "scripts") not in sys.path:
    sys.path.insert(0, str(ROOT / "scripts"))
import mod_license  # noqa: E402
def _default_rdflow_dir() -> Path:
    env = os.environ.get("REKKIT_RDFLOW_DIR", "").strip()
    if env:
        return Path(env)
    if os.name == "nt" and Path(r"X:\\").is_dir():
        return Path(r"X:\rd-flow-64")
    return Path.home() / ".cache" / "rekkit" / "rd-flow-64"


RDFLOW_DIR = _default_rdflow_dir()
RDFLOW_PY = RDFLOW_DIR / ".venv" / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
<<<<<<< HEAD
PALETTE_PATH = RDFLOW_DIR / "clean-factory.hex"
MIN_VRAM_MB = 6000

EMBEDDED_PALETTES: dict[str, list[str]] = {
    "clean-factory.hex": ["101216","1e2228","30353d","464c56","5f6671","7d8590","9ca4ae","bcc3cb","dde2e7","ffffff","5a1414","a81e1e","e03a2e","ff7d5c","7a3a12","c8702c","f0a050","ffd9a0","8a6a0c","dcae1e","ffe25a","1c5a26","36a03c","8ae85a","0c4a5e","1c9ab8","7ae6f4","1c3a86","3f76dc","5a2478","b03cc8","5e4024"],
=======
PALETTE_PATH = RDFLOW_DIR / "oxidized-forge.hex"
MIN_VRAM_MB = 6000

EMBEDDED_PALETTES: dict[str, list[str]] = {
    "oxidized-forge.hex": ["120e14","1c1818","2e2828","463e3c","6a5e58","9e928a","d2c8c0","4a1c0e","7c3016","b04e22","e07c3a","f5b86e","14423b","246b5e","40a68e","84e6ca","3b1616","5c2222","7d302c","b82626","f25c54","8c6214","d49a24","ffe066","1a5c9e","34c6f6","baf4ff","248c46","64e080","4c1878","9c38e0","e49eff"],
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
    "arcane-purple.hex": ["110a1a","1d132b","2e1e45","4b336b","725299","a688cc","e2d4f5","3c0f66","6b1fa8","a236e0","d946ef","f5a6ff","ffdefc","4a2c0e","8a5c1c","c79238","f5cf6e","fff0b3","103854","1d6e99","38bdf8","a6f0ff","420e24","85183e","d42c5c","ff7aa0","242038","3f395c","6c678a","9d99b8","cfc9e0","f7f2ff"],
    "undertale-grove.hex": ["0e1714","162920","214231","1b5e36","2c8a47","49b856","7ee068","bdf58c","e8ffbd","3d1e12","6b361e","9e572b","cf843a","f2ba5a","ffe494","144559","1f7a94","3ec4d4","9bf2f5","4d2666","8c4bb8","d48ef5","b52b42","f25c66","ff9eb5","2e3836","4f5e59","7c8f87","b2c4ba","e0ede3","f5f8f2","ffffff"],
    "brass-clockwork.hex": ["17110d","241913","332319","473020","5e3f27","785232","9c6c32","ba8736","d9a441","ebb854","f7d97e","fff2bd","f5ebd6","d6c9b2","24282e","3b4047","545b63","6e747d","949ca6","c4cad4","54110e","8c1d18","b82b24","e04338","ff7a6b","16423e","2a6e66","48a89c","8ae0d3","3b2e26","594538","7a604e"],
    "aperture-lab.hex": ["0e131a","17202b","243040","344459","475a70","62778f","8b9eb3","b0c1d1","cfd9e3","e4edf5","f2f6fa","ffffff","07354d","0d5c80","1488bd","1fb6ff","6ad4ff","a8f0ff","e0fbff","662306","99380a","c95110","ff7a1a","ffa640","ffd166","fff0ad","1c242e","2d3847","415063","246e48","44c47d","99f5c0"],
    "nether-hellforge.hex": ["0d080a","170e12","24151b","362129","4f303a","6e424e","915d69","ba8690","4a0c10","78161a","a8211b","c92a1e","e84118","ff5e1a","ff8421","ffa62b","ffc947","fff08a","fffad1","1e102b","301645","4f1f73","7528a8","a644e0","d87aff","f5c2ff","241a1f","3b2c33","57424c","785e6a","a68a96","d9c5ce"],
    "gilded-parchment.hex": ["1f140e","332016","4a3020","6b462b","855c38","a87c4c","c99e5b","dec083","edd6a6","f5e6c4","fcf3dc","fffcf2","5e3e0b","8c5e12","b8841c","d9a026","f2c446","ffe680","103b31","1a5c4c","248a70","2eb886","6ee0b4","a6ffd9","122b59","1e488f","3070cc","52a8ff","a3d4ff","6e1c2b","b32d45","f06c82"],
    "neon-cyber.hex": ["070814","0c0f24","141936","1d244d","242f61","31407d","3d5296","5c74bd","8ea9f2","c9d9ff","07414a","0d6e78","0fa3b1","00e5ff","6ef0ff","a6fbff","0f4a28","1a7a42","24b85e","39ff88","9effc2","4a0c3a","8c1c6e","c92899","ff38b8","ff8cd6","ffd1f0","6e4c0c","b88614","ffbe2e","ffe45e","fff7b8"],
}


def detect_gpu_vram_mb() -> int:
    """Return max NVIDIA GPU VRAM in MiB via nvidia-smi (0 if no NVIDIA GPU)."""
    try:
        r = subprocess.run(
            ["nvidia-smi", "--query-gpu=memory.total", "--format=csv,noheader,nounits"],
            capture_output=True, text=True, timeout=5,
        )
        if r.returncode == 0 and r.stdout.strip():
            vals = [int(x.strip()) for x in r.stdout.splitlines() if x.strip().isdigit()]
            return max(vals) if vals else 0
    except Exception:
        pass
    return 0


def can_run_rdflow() -> tuple[bool, str]:
    """Check whether this machine can realistically run rd-flow-64."""
    if os.environ.get("REKKIT_RDFLOW_ALLOW_CPU") == "1":
        return True, "REKKIT_RDFLOW_ALLOW_CPU=1"
    vram = detect_gpu_vram_mb()
    if vram >= MIN_VRAM_MB:
        return True, f"NVIDIA GPU ({vram} MiB VRAM)"
    if sys.platform == "darwin":
        return True, "macOS (Apple Silicon / MPS)"
    return False, f"no capable GPU detected (found {vram} MiB VRAM; need >= {MIN_VRAM_MB} MiB)"


def ensure_palettes() -> None:
    RDFLOW_DIR.mkdir(parents=True, exist_ok=True)
    for fname, colors in EMBEDDED_PALETTES.items():
        p = RDFLOW_DIR / fname
        if not p.is_file():
            p.write_text("\n".join(colors) + "\n", encoding="utf-8")


def ensure_installed() -> bool:
    """Clone Retro-Diffusion/rd-flow-64 and bootstrap its .venv + palettes if missing."""
    import shutil
    ensure_palettes()
    if RDFLOW_PY.is_file() and (RDFLOW_DIR / "rdflow").is_dir():
        return True
    print(f"[rdflow] Auto-installing Retro-Diffusion/rd-flow-64 into {RDFLOW_DIR}...", flush=True)
    try:
        if not (RDFLOW_DIR / "rdflow").is_dir():
            RDFLOW_DIR.parent.mkdir(parents=True, exist_ok=True)
            if RDFLOW_DIR.is_dir() and not (RDFLOW_DIR / ".git").exists():
                tmp_clone = RDFLOW_DIR.parent / (RDFLOW_DIR.name + ".clone")
                if tmp_clone.exists():
                    shutil.rmtree(tmp_clone, ignore_errors=True)
                subprocess.run(["git", "clone", "--depth", "1", "https://github.com/Retro-Diffusion/rd-flow-64.git", str(tmp_clone)], check=True)
                for item in tmp_clone.iterdir():
                    dest = RDFLOW_DIR / item.name
                    if not dest.exists():
                        shutil.move(str(item), str(dest))
                shutil.rmtree(tmp_clone, ignore_errors=True)
            else:
                subprocess.run(["git", "clone", "--depth", "1", "https://github.com/Retro-Diffusion/rd-flow-64.git", str(RDFLOW_DIR)], check=True)
        if not RDFLOW_PY.is_file():
            uv = shutil.which("uv")
            env = {**os.environ, "UV_CACHE_DIR": str(RDFLOW_DIR / ".cache" / "uv")}
            if uv:
                subprocess.run([uv, "venv", str(RDFLOW_DIR / ".venv"), "--python", "3.12"], env=env, check=True)
                subprocess.run(
                    [uv, "pip", "install", "--python", str(RDFLOW_PY), "torch", "torchvision",
                     "--index-url", "https://download.pytorch.org/whl/cu126"],
                    env=env, check=True,
                )
                req = RDFLOW_DIR / "requirements.txt"
                if req.is_file():
                    subprocess.run([uv, "pip", "install", "--python", str(RDFLOW_PY), "-r", str(req)], env=env, check=True)
                else:
                    subprocess.run([uv, "pip", "install", "--python", str(RDFLOW_PY), "transformers", "safetensors", "huggingface_hub", "pillow", "numpy"], env=env, check=True)
            else:
                subprocess.run([sys.executable, "-m", "venv", str(RDFLOW_DIR / ".venv")], check=True)
                subprocess.run([str(RDFLOW_PY), "-m", "pip", "install", "--upgrade", "pip"], check=True)
                subprocess.run([str(RDFLOW_PY), "-m", "pip", "install", "torch", "torchvision", "--index-url", "https://download.pytorch.org/whl/cu126"], check=True)
                req = RDFLOW_DIR / "requirements.txt"
                if req.is_file():
                    subprocess.run([str(RDFLOW_PY), "-m", "pip", "install", "-r", str(req)], check=True)
        ensure_palettes()
        return RDFLOW_PY.is_file() and (RDFLOW_DIR / "rdflow").is_dir()
    except Exception as exc:
        print(f"[rdflow] Auto-install failed: {exc}", file=sys.stderr, flush=True)
        return False

THEMES: dict[str, dict[str, str]] = {
<<<<<<< HEAD
    "factory": {
        "label": "Clean Factory",
        "palette": "clean-factory.hex",
        "tag": "rd-flow-64-factory",
        "seed_salt": "factory-v1",
        "frame": "plain light grey steel casing with a thin darker edge and one small bolt in each corner",
        "base_palette": "clean neutral steel greys with one clear accent colour",
        "trim": "plain grey steel",
        "rock": "plain medium grey stone with a few soft cracks",
        "style_tag": "clean simple industrial",
=======
    "oxidized": {
        "label": "Oxidized Forge",
        "palette": "oxidized-forge.hex",
        "tag": "rd-flow-64-oxidized",
        "seed_salt": "oxidized-v1",
        "frame": "chamfered dark iron housing with raised corner rivets and warm oxidized copper-rust patina along the bevels",
        "base_palette": "dark iron, warm burnished rust, verdigris copper patina",
        "trim": "riveted dark iron framing, warm oxidized rust, and weathered teal-patina trim",
        "rock": "dark weathered slate-iron stone cracked with angular foundry strata",
        "style_tag": "industrial oxidized-forge",
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
    },
    "arcane": {
        "label": "Arcane Purple",
        "palette": "arcane-purple.hex",
        "tag": "rd-flow-64-arcane",
        "seed_salt": "arcane-v1",
        "frame": "carved twilight-obsidian stone border inlaid with gilded antique bronze filigree and softly glowing violet runic sigils",
        "base_palette": "deep twilight purple, dark obsidian plum, gilded antique bronze, and luminous amethyst magenta",
        "trim": "dark twilight-plum stonework, gilded bronze filigree, and glowing royal amethyst crystal inlays",
        "rock": "deep twilight purple-obsidian carved stone fractured with luminescent arcane rune fissures",
        "style_tag": "purple arcane-magic 16-bit retro",
    },
    "grove": {
        "label": "Undertale Grove",
        "palette": "undertale-grove.hex",
        "tag": "rd-flow-64-grove",
        "seed_salt": "grove-v1",
        "frame": "expressive crisp dark-outlined storybook timber and lush mossy forest stone bordered with curling emerald vines and tiny golden buttercups",
        "base_palette": "deep forest outline green, vibrant sunlit emerald, warm storybook wood bark, waterfall teal, and blossom gold",
        "trim": "crisp dark-outlined vibrant emerald moss, carved warm storybook wood, and sunlit golden honey accents",
        "rock": "rich dark-outlined mossy woodland stone speckled with glowing emerald fern veins and warm earth roots",
        "style_tag": "vibrant Undertale-inspired retro pixel-art nature grove",
    },
    "clockwork": {
        "label": "Brass Clockwork",
        "palette": "brass-clockwork.hex",
        "tag": "rd-flow-64-clockwork",
        "seed_salt": "clockwork-v1",
        "frame": "polished Victorian brass bezel and oiled dark walnut timber bordered with riveted cast-iron plates, ivory pressure gauges, and crimson steam valves",
        "base_palette": "polished warm brass gold, oiled dark walnut brown, cast-iron charcoal, ivory cream dial, and crimson boiler red",
        "trim": "burnished brass gears, dark walnut trim, cast-iron corner rivets, and crimson steam pressure fittings",
        "rock": "dark soot-stained railway basalt and ironstone veined with warm brass and iron mineral seams",
        "style_tag": "Victorian steampunk brass-clockwork",
    },
    "aperture": {
        "label": "Aperture Lab Sci-Fi",
        "palette": "aperture-lab.hex",
        "tag": "rd-flow-64-aperture",
        "seed_salt": "aperture-v1",
        "frame": "clean beveled ceramic lab-white housing and brushed titanium plates divided by matte dark-slate expansion seams and crisp portal-cyan and safety-orange status strips",
        "base_palette": "crisp ceramic lab white, brushed titanium silver, matte dark slate, electric portal cyan, and high-visibility safety orange",
        "trim": "clean white ceramic panels, brushed titanium rails, matte slate seams, and glowing portal-cyan and safety-orange strips",
        "rock": "clean dark laboratory concrete-slate tiles fractured with glowing cyan and safety-orange testing conduits",
        "style_tag": "clean Aperture-inspired high-tech sci-fi lab",
    },
    "hellforge": {
        "label": "Nether Obsidian & Magma",
        "palette": "nether-hellforge.hex",
        "tag": "rd-flow-64-hellforge",
        "seed_salt": "hellforge-v1",
        "frame": "charred volcanic basalt and carved obsidian casing cracked with glowing molten lava-orange seams, sulfur-gold sparks, and dark crimson forge iron",
        "base_palette": "charred volcanic obsidian black, deep basalt maroon, incandescent lava orange, sulfur gold, and blood-ember crimson",
        "trim": "jagged dark obsidian plating, charred basalt ribs, and glowing molten magma and ember cracks",
        "rock": "charred volcanic netherrack and fractured black basalt glowing from within with molten lava fissures",
        "style_tag": "volcanic Nether obsidian and molten magma hellforge",
    },
    "parchment": {
        "label": "Gilded Parchment & Alchemy",
        "palette": "gilded-parchment.hex",
        "tag": "rd-flow-64-parchment",
        "seed_salt": "parchment-v1",
        "frame": "illuminated antique parchment and carved oak-sepia framing adorned with burnished leaf-gold filigree and faceted emerald and sapphire alchemical glass",
        "base_palette": "warm antique parchment cream, deep sepia ink outline, burnished leaf gold, alchemical emerald green, and royal sapphire blue",
        "trim": "warm sepia-outlined carved wood, antique parchment inlay, burnished leaf-gold trim, and faceted emerald-sapphire glass",
        "rock": "warm carved sandstone and aged parchment-toned masonry inlaid with leaf-gold runes and emerald-sapphire gems",
        "style_tag": "illustrated storybook RPG gilded parchment and alchemy",
    },
    "cyber": {
        "label": "Neon Synth-Cyber",
        "palette": "neon-cyber.hex",
        "tag": "rd-flow-64-cyber",
        "seed_salt": "cyber-v1",
        "frame": "midnight indigo circuit-board chassis etched with crisp phosphor-cyan and electric-lime PCB traces, beveled cobalt heatsinks, and glowing magenta telemetry nodes",
        "base_palette": "deep midnight indigo, electric cobalt slate, phosphor neon cyan, circuit-trace lime green, and vivid synth magenta",
        "trim": "midnight indigo circuit housing, glowing phosphor-cyan PCB traces, electric lime nodes, and neon magenta telemetry LEDs",
        "rock": "deep midnight-indigo crystalline basalt laced with geometric phosphor-cyan and electric-lime digital veins",
        "style_tag": "retro-futuristic neon synth-cyber circuit",
    },
}

# Explicit permission-required mod -> theme assignments (open-source mods are ALWAYS skipped by mod_license.is_open_source).
THEME_MODS: dict[str, set[str]] = {
    "clockwork": {
        "rustyrails", "railcraft",
        "ferris_carts_2", "steves_carts_2",
        "ferris_weaponry", "balkons_weaponmod",
        "rustorization", "factorization",
    },
    "aperture": {
        "gravrust_gun", "gravity_gun",
        "portal_rust", "portal_gun",
        "modular_rustsuits", "modular_powersuits",
        "rustitation_suite", "gravitation_suite",
        "mrfs", "mffs",
        "wireless_ruststone", "wireless_redstone_cbe",
    },
    "hellforge": {
        "rusty_nether_ores", "nether_ores",
        "thermal_rustpansion", "thermal_expansion",
        "thermal_rustdation", "thermal_foundation",
        "thermal_rustnamics", "thermal_dynamics",
        "thermal_rusting", "thermal_casting",
        "ruststone_arsenal", "redstone_arsenal",
        "oxidized_shards", "soul_shards",
    },
    "parchment": {
        "equivalent_rust_2", "equivalent_exchange_2",
        "equivalent_rust_3", "equivalent_exchange_3",
        "mystic_rust", "mystcraft",
        "oxidized_reliquary", "xenos_reliquary",
    },
    "cyber": {
        "ccrustsensors", "ccsensors",
        "ferrisperipherals", "misc_peripherals",
        "xyrust", "xycraft",
        "power_conrustors", "power_converters",
        "advanced_rustchines", "advanced_machines",
        "electric_rustpansion", "electric_expansion",
        "atomic_rust", "atomic_science",
        "rusty_assembly_line", "assembly_line",
        "basic_rustponents", "basic_components",
    },
    "arcane": {
        "thaumrust_3", "thaumcraft_3",
        "thaumrust_4", "thaumcraft_4",
        "thaumrust_tinkerer", "thaumic_tinkerer",
        "thaumrust_horizons", "thaumic_horizons",
        "thaumrust_energistics", "thaumic_energistics",
        "forbidden_rust", "forbidden_magic",
        "autorusty", "automagy",
        "rusting_gadgets", "witching_gadgets",
        "thaumrust_bees", "thaumic_bees",
        "rustic_bees", "magic_bees",
        "magical_crops",
    },
    "grove": {
        "ferris_bees", "extra_bees",
        "genrustry", "gendustry",
        "rustania", "botania",
        "twilight_forust", "twilight_forest",
        "rustybiomes_xl", "extrabiomes_xl",
        "extra_utilities",
    },
}


def theme_for_mod(mod_id: str, override: str = "auto") -> str:
    if override and override != "auto":
        return override
    mid = mod_id.lower()
    cid = mod_license.canonical_mod_id(mid)
    for theme_key, members in THEME_MODS.items():
        if mid in members or cid in members:
            return theme_key
<<<<<<< HEAD
    return "factory"
=======
    return "oxidized"
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819


def ensure_venv() -> None:
    """Re-exec inside X:\\rd-flow-64\\.venv if launched from system Python."""
    if os.environ.get("REKKIT_RDFLOW_IN_VENV") == "1":
        return
    if RDFLOW_PY.is_file() and Path(sys.executable).resolve() != RDFLOW_PY.resolve():
        env = dict(os.environ)
        env["REKKIT_RDFLOW_IN_VENV"] = "1"
        env.setdefault("HF_HOME", str(RDFLOW_DIR / "hf_cache"))
        env.setdefault("TORCH_HOME", str(RDFLOW_DIR / "torch_cache"))
        env["PYTHONPATH"] = str(RDFLOW_DIR) + (os.pathsep + env["PYTHONPATH"] if env.get("PYTHONPATH") else "")
        raise SystemExit(subprocess.call([str(RDFLOW_PY), str(Path(__file__).resolve()), *sys.argv[1:]], env=env))


<<<<<<< HEAD
def block_uses(mod_dir: Path, mod_id: str) -> dict[str, list[tuple[str, str]]]:
    """Texture (block/x, no .png) -> the (model, face) pairs that draw it, from the mod's own models."""
    uses: dict[str, list[tuple[str, str]]] = {}
    models = mod_dir / "content" / "assets" / mod_id / "models"
    for path in sorted(models.rglob("*.json")):
        try:
            textures = json.loads(path.read_text(encoding="utf-8")).get("textures") or {}
        except (ValueError, AttributeError):
            continue
        model = path.relative_to(models).with_suffix("").as_posix().split("/", 1)[-1]
        for face, ref in textures.items():
            if face != "particle" and isinstance(ref, str) and ref.startswith(f"{mod_id}:"):
                uses.setdefault(ref.split(":", 1)[1], []).append((model, face))
    return uses


def load_subjects(mod_dir: Path) -> dict:
    """mods/<id>/art/subjects.json: {"style": theme, "items"/"blocks": {name: what it looks like},
    "drawn": [texture prefixes a script in art/ draws, which the model must not touch]}."""
    path = mod_dir / "art" / "subjects.json"
    return json.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}


def subject_for(rel_tex: str, subjects: dict, uses: dict) -> str | None:
    table = {**subjects.get("blocks", {}), **subjects.get("items", {})}
    names = [Path(rel_tex).stem] + [m.split("/")[0] for m, _ in uses.get(rel_tex.removesuffix(".png"), [])]
    return next((table[n] for n in names if n in table), None)


def subject_caption(what: str, opaque: bool) -> str:
    """A caption around a written description: the description decides what is drawn, never the theme."""
    if opaque:
        return (f"{what} It is one flat square surface that fills the whole frame edge to edge, seen straight on from the front. "
                "The shapes are few, large and simple, with plain calm areas between them and nothing else in the frame. "
                "Edges are thin dark lines, fills are flat with two or three soft shades of each colour, and the light comes from the "
                "upper left. The palette keeps to the colours named, with clean neutral greys for metal.")
    return (f"{what} It is one single object with a clear simple outline that is easy to recognise, made of a few large plain shapes "
            "and no extra decoration. It rests still, centred in the frame, and fills about three quarters of it. "
            "The whole object is visible with a clear margin on every side and nothing cut off. The background is transparent. "
            "A thin dark outline surrounds the object. Fills are flat with two or three soft shades of each colour, a light source "
            "from the upper left and a small bright highlight. The palette keeps to the colours named, with clean neutral greys for metal.")


def fill_slot(img, reach: int = 58):
    """The object scaled up to fill its slot as vanilla's icons do; the model draws it at about half the frame."""
    from PIL import Image
    box = img.getbbox()
    if not box or max(box[2] - box[0], box[3] - box[1]) >= reach:
        return img
    part = img.crop(box)
    k = reach / max(part.size)
    size = (max(1, round(part.width * k)), max(1, round(part.height * k)))
    big = part.convert("RGBa").resize((part.width * 4, part.height * 4), Image.NEAREST).resize(size, Image.BOX).convert("RGBA")
    big.putalpha(big.getchannel("A").point(lambda a: 255 if a >= 128 else 0))
    out = Image.new("RGBA", img.size, (0, 0, 0, 0))
    out.paste(big, ((img.width - size[0]) // 2, (img.height - size[1]) // 2))
    return out


def script_drawn(mod_dir: Path, subjects: dict):
    """Which textures the mod's own art sources draw (a script, .pixels or .svg): the model must not paint over them.
    subjects.json's "drawn" says it; without one, all of a mod that has such sources."""
    if "drawn" in subjects:
        prefixes = tuple(subjects["drawn"])
        return lambda rel: bool(prefixes) and rel.startswith(prefixes)
    art = mod_dir / "art"
    has_sources = art.is_dir() and any(p.suffix in (".py", ".pixels", ".svg") for p in art.rglob("*"))
    return lambda rel: has_sources


def is_sheet(rel: str, size: tuple[int, int], has_mcmeta: bool) -> bool:
    """A layout other code reads by position (a GUI, an entity or armour skin): one picture over it destroys it."""
    w, h = size
    if rel.startswith("gui/"):
        return True
    if has_mcmeta and h % max(w, 1) == 0:
        return False
    return w != h or w > 64 or rel.split("/")[0] in ("entity", "armor", "models")
=======
def load_lang(mod_dir: Path, mod_id: str) -> dict[str, str]:
    p = mod_dir / "content" / "assets" / mod_id / "lang" / "en_us.json"
    if not p.is_file():
        return {}
    try:
        data = json.loads(p.read_text(encoding="utf-8", errors="ignore"))
        return {k: str(v) for k, v in data.items() if isinstance(v, str)}
    except ValueError:
        return {}


def friendly_name(rel_tex: str, mod_id: str, lang: dict[str, str]) -> str:
    stem = Path(rel_tex).stem
    kind = Path(rel_tex).parts[0] if Path(rel_tex).parts else "item"
    for prefix in (f"{kind}.{mod_id}.{stem}", f"block.{mod_id}.{stem}", f"item.{mod_id}.{stem}"):
        if prefix in lang:
            return lang[prefix]
    # Strip trailing face/state words cleanly while keeping them descriptive
    return re.sub(r"[_-]+", " ", stem).strip().title()


def discover_local_llm() -> tuple[str, str, dict[str, str]] | None:
    """Return (base_v1_url, model_name, headers) for a reachable local LLM, or None."""
    env_url = os.environ.get("RDFLOW_LLM_BASE_URL", "").strip().rstrip("/")
    env_model = os.environ.get("RDFLOW_LLM_MODEL", "").strip()
    if env_url and env_model:
        return env_url, env_model, {}

    sec = Path.home() / ".config" / "env" / "secrets"
    vals: dict[str, str] = {}
    if sec.is_file():
        for ln in sec.read_text(encoding="utf-8", errors="ignore").splitlines():
            if "=" in ln and not ln.lstrip().startswith("#"):
                k, v = ln.split("=", 1)
                if k.strip().startswith("LLAMA_"):
                    vals[k.strip()] = v.strip().strip("\r")

    headers: dict[str, str] = {}
    if vals.get("LLAMA_USER") and vals.get("LLAMA_PASS"):
        tok = base64.b64encode(f"{vals['LLAMA_USER']}:{vals['LLAMA_PASS']}".encode()).decode()
        headers["Authorization"] = f"Basic {tok}"

    bases: list[tuple[str, dict[str, str]]] = [("http://127.0.0.1:11434", {})]
    host = vals.get("LLAMA_HOST", "").strip().rstrip("/")
    if host:
        if host.startswith(("http://", "https://")):
            bases.append((host, headers))
        else:
            bases.append((f"http://{host}", headers))
            bases.append((f"http://{host}:8080", headers))
            bases.append((f"http://{host}:11434", headers))

    preferred = ("qwen3.5:4b", "ministral-3:8b", "phi4-mini:latest", "gemma4:e2b")
    for base, hdrs in bases:
        try:
            req = urllib.request.Request(base + "/v1/models", headers=hdrs)
            with urllib.request.urlopen(req, timeout=2) as r:
                d = json.loads(r.read().decode("utf-8", errors="ignore"))
                models = [str(m["id"]) for m in (d.get("data") or []) if isinstance(m, dict) and m.get("id")]
                if models:
                    for pref in preferred:
                        if pref in models:
                            return base + "/v1", pref, hdrs
                    return base + "/v1", models[0], hdrs
        except Exception:
            continue
    return None
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819


MINERAL_COLORS: list[tuple[str, str, str]] = [
    ("diamond", "bright sky cyan and pale ice blue", "sharp faceted crystal"),
    ("emerald", "vivid emerald green and bright mint", "octagonal crystal"),
    ("gold", "rich warm gold and pale sunlit yellow", "metallic nuggets"),
    ("iron", "brushed pale silver-steel and warm rust", "metallic ore seams"),
    ("copper", "bright burnished copper and verdigris teal patina", "oxidized metallic seams"),
    ("tin", "cool pale pewter grey and soft silver", "matte metallic clusters"),
    ("silver", "bright moonlit silver and pale steel grey", "gleaming metallic bands"),
    ("lead", "deep charcoal slate and dull blue-grey", "heavy square metallic cubes"),
    ("nickel", "warm brassy silver and pale olive-bronze", "metallic nodules"),
    ("ferrous", "warm brassy silver and pale tan-bronze", "metallic nodules"),
    ("platinum", "luminous ice cyan and bright silver-white", "fine crystalline veins"),
    ("coal", "deep soot black and dark charcoal grey", "layered carbon chunks"),
    ("redstone", "intense crimson red and glowing coral orange", "sparkling granular veins"),
    ("lapis", "deep royal cobalt blue and pale cyan flecks", "speckled mineral veins"),
    ("uranium", "glowing toxic emerald green and pale mint", "radioactive crystal rods"),
    ("ruby", "deep crimson red and bright rose highlights", "hexagonal ruby crystals"),
    ("sapphire", "deep cobalt blue and bright sky cyan", "hexagonal sapphire crystals"),
    ("peridot", "bright emerald green and warm yellow-green", "faceted olive gems"),
    ("nikolite", "bright electric cyan and deep teal patina", "crystalline blue-teal veins"),
    ("tungsten", "dark gunmetal slate and warm copper-grey", "dense angular ore chunks"),
    ("titanium", "cool bright steel and pale ice silver", "metallic angular veins"),
    ("aluminum", "clean pale silver-grey and warm light bronze", "smooth metallic pockets"),
    ("osmium", "cool steel-blue and bright sky cyan", "crystalline metallic veins"),
    ("iridium", "bright ice white and pale violet-silver", "rare gleaming metallic sparks"),
    ("sulfur", "bright golden yellow and warm amber-orange", "powdery brimstone veins"),
    ("saltpeter", "pale warm cream-grey and light silver", "chalky mineral streaks"),
    ("amber", "warm glowing honey amber and deep burnt orange", "resin gem nodules"),
    ("mithril", "luminous sky cyan and bright silver-white", "ethereal glowing veins"),
    ("adamantium", "deep forged crimson and dark iron", "dense dark red metallic ore"),
    ("cobalt", "deep saturated cobalt blue and bright cyan", "heavy metallic blue chunks"),
    ("ardite", "blazing molten orange and warm golden yellow", "fiery metallic slag veins"),
    ("steel", "heavy riveted charcoal iron and cool silver", "forged dark steel"),
    ("bronze", "warm weathered bronze and oxidized copper rust", "riveted bronze"),
    ("soul", "glowing royal violet and eerie pale lilac with verdigris accents", "arcane soul crystal"),
    ("vile", "dark obsidian charcoal with glowing royal violet and rust seams", "corrupted dark metal"),
    ("corrupt", "deep bruised purple and dark iron with glowing magenta fractures", "corrupted alloy"),
    ("supercharg", "dark slate titanium with blazing electric cyan plasma and verdigris trim", "overcharged plasma core"),
    ("grav", "riveted weathered iron and warm oxidized copper with glowing amber-orange plasma", "industrial gravity manipulator"),
]


<<<<<<< HEAD
=======
def accent_for(name: str) -> tuple[str, str]:
    low = name.lower()
    for key, colors, mat in MINERAL_COLORS:
        if key in low:
            return colors, mat
    # Deterministic distinct accent by hash so unknown items never look identical
    h = int(hashlib.sha256(low.encode()).hexdigest()[:8], 16)
    choices = [
        ("warm burnished copper and bright rust orange", "riveted copper-iron"),
        ("weathered teal patina and pale seafoam", "oxidized bronze"),
        ("glowing amber orange and warm golden yellow", "heated foundry metal"),
        ("bright electric cyan and deep steel blue", "energized steel"),
        ("royal violet and pale lilac highlights", "arcane infused iron"),
        ("deep crimson red and bright coral glow", "crimson forge alloy"),
        ("vivid emerald green and cool verdigris", "patina crystalline metal"),
    ]
    return choices[h % len(choices)]


def build_local_caption(rel_tex: str, mod_id: str, label: str, opaque: bool, theme: str = "oxidized") -> str:
    """Build a 130-165 word RD-Flow-64-compliant plain-English caption unique to each block/item."""
    tcfg = THEMES.get(theme, THEMES["oxidized"])
    low = f"{rel_tex} {label}".lower()
    colors, mat = accent_for(low)
    mod_clean = mod_id.replace("_", " ")

    # Classify subject precisely so every item type has its own distinct silhouette and details
    if opaque and any(k in low for k in ("plank", "wood_plank", "timber")):
        return (
            f"A seamless square face of {label} wooden planks fills the entire frame edge to edge. "
            f"Four horizontal storybook wood planks crafted in {tcfg['style_tag']} style span cleanly across the tile, separated by crisp dark-outlined grooves and tiny offset vertical end seams with pegged wooden dowels. "
            f"Warm organic wood grain lines, subtle knots, and gentle highlights in {tcfg['base_palette']} and {colors} give each board cozy hand-crafted warmth without any metal plates or rivets. "
            f"The view is straight-on orthographic front facing, completely flat and seamlessly tileable across all four borders with no empty margin. "
            f"Rendering uses crisp dark pixel outlines, stepped retro-RPG shading ramps, bright top-left light, and a unified {tcfg['base_palette']}, and {colors} palette."
        )

    if opaque and any(k in low for k in ("log", "bark", "trunk", "wood")) and not any(k in low for k in ("logic", "analog")):
        is_end = any(k in low for k in ("top", "end", "bottom", "heart"))
        if is_end:
            return (
                f"A seamless square face of a cut {label} tree log cross-section fills the entire frame edge to edge. "
                f"An outer ring of rugged dark-outlined tree bark encloses concentric organic growth rings of warm heartwood shaded in {tcfg['base_palette']} and {colors}, with subtle radial wood checks and a cozy hand-drawn storybook grain. "
                f"There is no metal, no glowing portal, and no machinery — purely natural cut timber. "
                f"The view is straight-on orthographic top-down, filling the square cleanly edge to edge with no empty margin. "
                f"Rendering uses crisp dark pixel linework, stepped retro pixel-art shading ramps, top-left lighting, and a unified {tcfg['base_palette']}, and {colors} palette."
            )
        return (
            f"A seamless square face of {label} natural tree bark fills the entire frame edge to edge. "
            f"Vertical furrowed bark ridges, small mossy knots, and curving organic wood fibers run top to bottom in {tcfg['style_tag']} pixel art, shaded in {tcfg['base_palette']} with delicate accents of {colors}. "
            f"There is no metal plating or industrial trim — purely tactile natural tree bark. "
            f"The view is straight-on orthographic front facing, completely flat and tileable across all four borders with no empty margin. "
            f"Rendering uses crisp dark outlines, stepped retro shading ramps, top-left directional highlights, and a unified {tcfg['base_palette']}, and {colors} palette."
        )

    if any(k in low for k in ("leaves", "leaf", "foliage", "canopy", "hedge")) and Path(rel_tex).parts and Path(rel_tex).parts[0] == "block":
        return (
            f"A dense tileable square canopy of {label} foliage fills the entire frame edge to edge. "
            f"Overlapping clusters of crisp dark-outlined storybook tree leaves in layered emerald, sunlit lime, deep forest green, and {colors} weave across the full tile with small dappled breathing gaps between leaf sprigs. "
            f"Every leaf cluster has bright sunlit top-left highlights and deep verdant shadows underneath, creating a lush vibrant Undertale-inspired woodland canopy tile that repeats seamlessly across all four edges. "
            f"The view is straight-on orthographic, filling the whole square edge to edge cleanly. "
            f"Rendering uses bold dark pixel outlines, stepped retro shading ramps, and a cohesive {tcfg['base_palette']}, and {colors} palette."
        )

    if opaque and any(k in low for k in ("soil", "humus", "peat", "bog", "dirt", "loam", "mulch", "turf", "moss", "mycelium", "grass")):
        return (
            f"A seamless square tile of natural {label} earth fills the entire frame edge to edge. "
            f"Rich organic soil clods, tiny roots, scattered pebbles, and vibrant mossy flecks in {tcfg['base_palette']} and {colors} create a cozy hand-drawn storybook ground texture with zero metal or geometric framing. "
            f"Soft stepped pixel clusters give the loam depth and readable natural variation that tiles seamlessly across all four borders. "
            f"The view is straight-on orthographic, completely flat edge to edge with no empty margin. "
            f"Rendering uses crisp dark pixel crevices, stepped retro shading ramps, top-left lighting, and a unified {tcfg['base_palette']}, and {colors} palette."
        )

    if opaque and any(k in low for k in ("hive", "beehive", "comb_block", "honeycomb")):
        return (
            f"A seamless square tile of a natural {label} bee hive fills the entire frame edge to edge. "
            f"Layered hexagonal golden wax honeycomb cells, warm storybook timber edges, and tiny glistening honey droplets in {tcfg['base_palette']} and {colors} fill the block face cleanly with cozy Undertale-inspired nature charm. "
            f"Crisp dark outlines define each hexagonal cell with bright sunlit rims and warm amber shadows tucked inside. "
            f"The view is straight-on orthographic, filling the square cleanly edge to edge with no empty margin. "
            f"Rendering uses crisp dark outlines, stepped retro shading ramps, and a cohesive {tcfg['base_palette']}, and {colors} palette."
        )

    if opaque and ("ore" in low or ("nether" in mod_id and "hellfish" not in low)):
        rock = (
            "dark volcanic crimson-brown netherrack stratified in rough jagged horizontal fissures"
            if "nether" in low else tcfg["rock"]
        )
        return (
            f"A seamless square face of {label} mineral block fills the entire frame edge to edge. "
            f"The base surface consists of {rock}, shaded with rich stepped pixel clusters along chipped stone ridges. "
            f"Embedded unevenly across the rock face are five distinct {mat} clusters coloured in {colors}, each nestled inside dark recessed cavities with crisp beveled facets catching bright light from the upper left. "
            f"Fine mineral veins and thematic accents in {tcfg['base_palette']} connect the larger pockets across the middle and lower corners, giving the tile bold readable depth. "
            f"The view is straight-on orthographic front facing, completely flat and tileable across all four borders with no empty margin. "
            f"Rendering uses crisp dark pixel crevices, stepped shading ramps, strong top-left directional highlights, and a cohesive {tcfg['base_palette']}, and {colors} palette."
        )

    if opaque and any(k in low for k in ("front", "side", "top", "bottom", "machine", "forge", "furnace", "generator", "macerator", "compressor", "extractor", "batbox", "mfe", "mfsu", "reactor", "transformer", "casing", "frame", "hull", "chest", "block", "tank", "pump", "miner", "quarry", "solar", "battery", "engine", "bench", "table", "alloy", "sorter", "filter", "buffer", "deployer", "breaker", "retriever", "regulator", "relay", "manager", "assembler", "computer", "monitor", "drive", "altar", "crucible", "pedestal", "apiary", "alveary", "carpenter", "fermenter", "squeezer", "centrifuge", "still", "bottler")):
        lit = any(k in low for k in ("lit", "active", "on", "glow", "charged"))
        face_desc = (
            "a recessed arched viewport and glowing energy core radiating intense bright light behind crisp dark grate bars"
            if ("front" in low and lit) else
            "a recessed dark chamber doorway with thick vertical bars and a deep shadowed interior"
            if "front" in low else
            "a heavy recessed circular crucible ring with radial carved plates and a glowing center aperture"
            if "top" in low else
            "crossed diagonal reinforcement struts with bold corner fasteners and dark shadowed recesses"
            if "bottom" in low else
            "layered structural paneling divided by a recessed decorative seam, carved vents, and an indicator emblem"
        )
        return (
            f"A seamless square face of a {tcfg['style_tag']} {label} block fills the entire frame edge to edge. "
            f"The outer perimeter forms a thick {tcfg['frame']}. "
            f"The central section features {face_desc}, accented in {colors} using {mat} fittings and {tcfg['trim']}. "
            f"Clean carved seams, tactile pixel texture, and bold highlights break up the flat panels for unmistakable retro-game clarity. "
            f"The view is straight-on orthographic front facing, filling the entire square cleanly edge to edge with no empty margin. "
            f"Rendering uses crisp dark linework, stepped shading ramps, bright directional light from the upper left, and a unified {tcfg['base_palette']}, and {colors} palette."
        )

    if opaque:
        return (
            f"A seamless square tile surface of {label} from {mod_clean} fills the entire frame edge to edge. "
            f"The surface features layered {tcfg['style_tag']} plates and organic or carved texture crafted from {mat}, richly accented in {colors}. "
            f"Framed with {tcfg['frame']}, crisp stepped shading creates a tactile pattern across the entire tile, with bright highlights along upper-left edges and deep shadows tucked into lower-right grooves. "
            f"Distinct surface markings unique to {label} sit balanced near the center so the block reads clearly from any distance without repeating harsh lines. "
            f"The view is straight-on orthographic, filling every corner cleanly edge to edge with no empty space. "
            f"Rendering uses crisp dark linework, stepped shading ramps, strong top-left lighting, and a unified {tcfg['base_palette']}, and {colors} palette."
        )

    # Transparent sprites: items, tools, guns, weapons, gems, cages, dusts, wires, cells, circuits, flora, bees, wands
    if any(k in low for k in ("gun", "launcher", "cannon", "rifle", "musket", "blunderbuss", "bow", "drill", "chainsaw", "laser", "wrench", "taser")):
        subj = (
            f"A {tcfg['style_tag']} {label} device sits angled in side profile across the center of the frame. "
            f"From left to right, it has a compact stock and angled grip built with {tcfg['trim']}, a thick cylindrical barrel wrapped in detailed induction rings, "
            f"a recessed central chamber glowing in {colors}, and flared emitter prongs projecting forward around a bright energy core."
        )
    elif any(k in low for k in ("wand", "staff", "scepter", "rod", "scroll", "tome", "book", "grimoire", "thaumonomicon", "phial", "jar", "vial", "potion", "focus", "amulet", "ring", "bauble")):
        subj = (
            f"An ornate {tcfg['style_tag']} {label} relic sits cleanly angled in the center of the frame. "
            f"Crafted with {tcfg['trim']}, it features delicate gilded accents, a bold unmistakable silhouette tailored to a {label}, and a brilliant glowing focal aura in {colors} radiating soft sparkles."
        )
    elif any(k in low for k in ("bee", "comb", "honey", "pollen", "flower", "petal", "sapling", "leaf", "leaves", "vine", "moss", "seed", "fruit", "berry", "crop", "sprout", "mushroom", "butterfly", "tree")):
        subj = (
            f"An expressive charming {tcfg['style_tag']} {label} nature icon sits cleanly centred in the frame. "
            f"Drawn with crisp bold dark outlines in classic indie-RPG pixel art style, it highlights rich organic shapes, soft vibrant shading in {tcfg['base_palette']}, and bright lively focal accents in {colors}."
        )
    elif any(k in low for k in ("sword", "axe", "pickaxe", "shovel", "hoe", "spear", "halberd", "knife", "dagger", "mace", "hammer", "flail", "saber", "sickle", "blade", "shears", "treetap", "scoop")):
        subj = (
            f"A crafted {tcfg['style_tag']} {label} weapon or tool rests diagonally from lower left to upper right, centred in the frame. "
            f"At the lower left sits a detailed pommel and wrapped grip leading into a chunky ornate crossguard made with {tcfg['trim']}. "
            f"Extending upward to the upper right is a bold custom-shaped head and blade of {mat}, lined with a glowing inlaid channel in {colors} and beveled cutting edges that gleam brightly on the upper-left side."
        )
    elif any(k in low for k in ("shard", "crystal", "gem", "emerald", "ruby", "sapphire", "diamond", "nikolite", "pearl", "orb", "star", "core", "lens")):
        subj = (
            f"A faceted hexagonal {label} crystal relic sits upright, centred in the frame. "
            f"The gem has crisp geometric stepped facets cut in {colors}, framed at the top and bottom by delicate clasps crafted with {tcfg['trim']}. "
            f"A brilliant luminous inner core glows near the upper-left facet while deeper shadowed planes anchor the lower right, making the silhouette bold and unmistakable."
        )
    elif any(k in low for k in ("ingot", "bar", "plate", "brick", "slab", "alloy", "sheet")):
        subj = (
            f"A heavy cast {label} bar rests in an isometric three-quarter view at the center of the frame. "
            f"The beveled rectangular bar is crafted from {mat} in {colors}, featuring chamfered side slopes, a stamped recessed central ridge, tiny corner notches, and accents in {tcfg['base_palette']}."
        )
    elif any(k in low for k in ("dust", "powder", "ash", "flour", "crushed", "pile", "sulfur", "salt", "resin", "slag")):
        subj = (
            f"A compact asymmetric mound of granular {label} rests centred in the lower-middle frame. "
            f"Fine clustered grains and tiny sparkling crystalline flecks in {colors} pile into a rounded peak with a few loose specks scattered right beside the base, shaded deeply underneath and bright along the upper-left crest."
        )
    elif any(k in low for k in ("essence", "wisp", "soul", "aura", "mana", "flame", "fire", "plasma", "glow")):
        subj = (
            f"A swirling ethereal {label} energy wisp hovers centred in the frame. "
            f"Curving luminous tendrils in {colors} and {tcfg['base_palette']} spiral tightly around a brilliant inner core, with three tiny detached glowing sparks orbiting near the edges."
        )
    elif any(k in low for k in ("cage", "spawner", "grate", "bars", "fence", "gate", "ladder")):
        subj = (
            f"A square open-lattice {label} built with {tcfg['trim']} fills the center of the frame. "
            f"Bold corner brackets frame open transparent gaps between crisscrossed vertical and horizontal bars, enclosing a glowing inner emblem in {colors} suspended at the center."
        )
    elif any(k in low for k in ("cell", "battery", "pack", "jetpack", "armor", "helmet", "chestplate", "leggings", "boots", "suit", "capacitor", "coil", "circuit", "chip", "board", "module", "card", "upgrade", "cable", "wire", "pipe", "tube")):
        subj = (
            f"A precision {tcfg['style_tag']} {label} component sits upright in clean front view, centred in the frame. "
            f"Built with {tcfg['trim']}, it features distinct geometric conduits, vents, and glowing energy strips in {colors} tailored to a {label}. "
            f"Every edge and connector has a bold silhouette and crisp stepped shading."
        )
    elif any(k in low for k in ("hellfish", "mob", "entity", "critter", "turret", "missile", "rocket", "grenade", "bomb", "cart", "boat")):
        subj = (
            f"A distinct stylized {tcfg['style_tag']} {label} sits in clean side-three-quarter view, centred in the frame. "
            f"Constructed with {tcfg['trim']} and vivid focal markings in {colors}, it shows clear silhouette anatomy with crisp outlines and sharp visual contrast."
        )
    else:
        subj = (
            f"A handcrafted {tcfg['style_tag']} {label} object sits cleanly centred in the frame. "
            f"Shaped specifically as a recognizable {label} crafted from {mat}, it combines {tcfg['trim']} with vibrant focal details in {colors}. "
            f"Distinct edges, silhouette cutouts, and stepped highlights define its shape from top to bottom."
        )

    return (
        f"{subj} "
        f"It faces cleanly forward in a balanced resting view, filling roughly two-thirds of the frame with crisp readable proportions. "
        f"The whole subject is visible with a clear margin on every side and nothing cut off. The background is transparent. "
        f"A bold crisp dark outline surrounds the subject, with stepped retro pixel-art shading ramps, a strong light source from the upper left, and a unified palette of {tcfg['base_palette']}, and {colors}."
    )


def expand_caption_via_llm(llm_cfg, rel_tex: str, label: str, opaque: bool, palette_hex: list[str], theme: str = "oxidized") -> str | None:
    if not llm_cfg:
        return None
    base, model, hdrs = llm_cfg
    tcfg = THEMES.get(theme, THEMES["oxidized"])
    try:
        from rdflow.llm import write_caption
        req = f"{tcfg['style_tag']} {label} ({'seamless square Minecraft block face tile' if opaque else 'standalone Minecraft item icon'})"
        if not hdrs:
            return write_caption(req, base=base, model=model, key="", transparent=not opaque, palette=palette_hex, attempts=2)
    except Exception:
        pass
    return None


>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
def is_transparent_texture(rel_tex: str, orig_im) -> bool:
    parts = Path(rel_tex).parts
    low = rel_tex.lower()
    if parts and parts[0] == "item":
        if "model_" in low or "gg_" in low:
            # Check if original has meaningful transparency
            alpha = orig_im.getchannel("A")
            return alpha.getextrema()[0] < 250
        return True
    if parts and parts[0] == "block":
        # Leaf blocks keep full tile coverage even when partially cutout; other cutout blocks stay transparent
        if any(k in low for k in ("leaves", "leaf", "foliage", "canopy")):
            return False
        # Blocks with cutout transparency (cages, grates, rails, torches, flowers, saplings, bars, wires, glass)
        alpha = orig_im.getchannel("A")
        if alpha.getextrema()[0] < 200:
            return True
        return False
    if parts and parts[0] in ("gui", "entity", "mob", "armor", "models"):
        alpha = orig_im.getchannel("A")
        return alpha.getextrema()[0] < 250
    return True


def collect_target_textures(mod_id: str, flagged_only: bool) -> list[Path]:
    mod_dir = ROOT / "mods" / mod_id
    tex_root = mod_dir / "content" / "assets" / mod_id / "textures"
    if not tex_root.is_dir():
        return []
    all_pngs = sorted(tex_root.rglob("*.png"))
    if not flagged_only:
        return all_pngs

    # Look for asset-map.json in mods/<id>/ or planning/mod-meta/<id>/
    flagged_rels: set[str] = set()
    for cand in (mod_dir / "asset-map.json", ROOT / "planning" / "mod-meta" / mod_id / "asset-map.json"):
        if not cand.is_file():
            continue
        try:
            data = json.loads(cand.read_text(encoding="utf-8", errors="ignore"))
            entries = data.get("assets") or data.get("entries") or (data if isinstance(data, list) else [])
            for e in entries:
                if not isinstance(e, dict):
                    continue
                if "procedural-quantized" in json.dumps(e):
                    out = str(e.get("out") or e.get("path") or e.get("target") or "").replace("\\", "/")
                    if "/textures/" in out:
                        flagged_rels.add(out.split("/textures/", 1)[1])
        except ValueError:
            pass

    if not flagged_rels:
        return all_pngs
    return [p for p in all_pngs if p.relative_to(tex_root).as_posix() in flagged_rels]


<<<<<<< HEAD
def mark_asset_map_rdflow(mod_id: str, updated_rels: set[str], theme: str = "factory") -> None:
    """Record what the model painted, so the art check can tell it from drawn art."""
    tag = THEMES.get(theme, THEMES["factory"])["tag"]
    outs = {f"content/assets/{mod_id}/textures/{rel}" for rel in updated_rels}
    for cand in (ROOT / "mods" / mod_id / "asset-map.json", ROOT / "planning" / "mod-meta" / mod_id / "asset-map.json"):
        if not cand.is_file():
            continue
        amap = json.loads(cand.read_text(encoding="utf-8"))
        amap["generated"] = [e for e in amap.get("generated", []) if e.get("out") not in outs]
        amap["generated"] += [{"source": "art/subjects.json", "out": o, "origin": "generated", "method": tag} for o in sorted(outs)]
        cand.write_text(json.dumps(amap, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
=======
def mark_asset_map_rdflow(mod_id: str, updated_rels: set[str], theme: str = "oxidized") -> None:
    mod_dir = ROOT / "mods" / mod_id
    tag = THEMES.get(theme, THEMES["oxidized"])["tag"]
    for cand in (mod_dir / "asset-map.json", ROOT / "planning" / "mod-meta" / mod_id / "asset-map.json"):
        if not cand.is_file():
            continue
        try:
            txt = cand.read_text(encoding="utf-8")
            if "procedural-quantized" in txt:
                new_txt = txt.replace("procedural-quantized", tag)
                cand.write_text(new_txt, encoding="utf-8", newline="\n")
        except OSError:
            pass
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819


def format_output(gen_im, orig_size: tuple[int, int], target_square: int, has_mcmeta: bool, extra_frames=None):
    from PIL import Image
    ow, oh = orig_size
    if ow == oh and not has_mcmeta:
        if target_square == 64:
            return gen_im
        return gen_im.resize((target_square, target_square), Image.NEAREST)

    # Animated vertical strip (H = k * W with .mcmeta)
    if has_mcmeta and ow > 0 and oh > ow and oh % ow == 0:
        frames = oh // ow
        fw = target_square
        strip = Image.new("RGBA", (fw, fw * frames), (0, 0, 0, 0))
        pool = [gen_im, *(extra_frames or [])]
        for i in range(frames):
            f_im = pool[i % len(pool)]
            if fw != 64:
                f_im = f_im.resize((fw, fw), Image.NEAREST)
            strip.paste(f_im, (0, i * fw))
        return strip

<<<<<<< HEAD
=======
    # Non-square entity/model/GUI UV atlas: preserve exact original aspect ratio & dimensions cleanly
    if ow != oh:
        canvas = Image.new("RGBA", (ow, oh), (0, 0, 0, 0))
        tile_h = oh
        tile_w = min(ow, oh)
        tile = gen_im.resize((tile_w, tile_h), Image.NEAREST)
        for x in range(0, ow, tile_w):
            canvas.paste(tile.crop((0, 0, min(tile_w, ow - x), tile_h)), (x, 0))
        return canvas

>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
    return gen_im.resize((target_square, target_square), Image.NEAREST)


def _load_flow_model(device: str, dtype):
    import torch
    from safetensors.torch import load_file
    from rdflow.pipeline import _files, _config
    from rdflow.model import PixelFlowModel

    weights_file, config_file = _files(None, None)
    model = PixelFlowModel(_config(config_file))
    state = load_file(weights_file)
    model.load_state_dict({k: v.to(dtype) for k, v in state.items()})
    return model.to(device, dtype).eval().requires_grad_(False)


def run_two_phase_chunk(jobs: list[dict], palette, steps: int, guidance: float, target_square: int, text_dev: str, model_dev: str, draw_batch: int = 4) -> list:
    """Phase 1: encode captions on GPU (or CPU fallback), free text encoder. Phase 2: draw on GPU in batches."""
    import gc
    import numpy as np
    import torch
    from PIL import Image
    from rdflow.text import TextEncoder, threads_hint
    from rdflow.flow import sample
    from rdflow.palette import decode

    threads_hint()
    dtype = torch.bfloat16 if model_dev == "cuda" and torch.cuda.is_bf16_supported() else torch.float32

    # Phase 1: Encode all captions in this chunk
    t0 = time.perf_counter()
    try:
        encoder = TextEncoder(text_dev)
    except RuntimeError as exc:
        if text_dev == "cuda" and "out of memory" in str(exc).lower():
            print("[rdflow] TextEncoder OOM on CUDA; falling back to CPU for this chunk", flush=True)
            torch.cuda.empty_cache()
            encoder = TextEncoder("cpu")
        else:
            raise

    encoded: list[tuple[torch.Tensor, torch.Tensor]] = []
    with torch.no_grad():
        enc_bs = 4 if encoder.device.type == "cuda" else 1
        for i in range(0, len(jobs), enc_bs):
            batch_caps = [j["caption"] for j in jobs[i:i + enc_bs]]
            try:
                feats, mask = encoder(batch_caps)
            except RuntimeError as exc:
                if encoder.device.type == "cuda" and "out of memory" in str(exc).lower():
                    torch.cuda.empty_cache()
                    feats_list, mask_list = [], []
                    for c in batch_caps:
                        f1, m1 = encoder([c])
                        encoded.append((f1.cpu(), m1.cpu()))
                    continue
                raise
            for b in range(len(batch_caps)):
                encoded.append((feats[b:b + 1].cpu(), mask[b:b + 1].cpu()))
    t_enc = time.perf_counter() - t0
    del encoder
    gc.collect()
    if torch.cuda.is_available():
        torch.cuda.empty_cache()

    # Phase 2: Load compact 271M drawing model on GPU and render all jobs
    t1 = time.perf_counter()
    model = _load_flow_model(model_dev, dtype)
    results = []
    with torch.no_grad():
        for j, (feats, mask) in zip(jobs, encoded):
            n = j["n_frames"]
            seeds = [j["seed"] + k for k in range(n)]
            f_dev = feats.to(model_dev, dtype).expand(n, -1, -1)
            m_dev = mask.to(model_dev).expand(n, -1)
            noise = torch.stack([torch.randn((64, 64, 4), generator=torch.Generator().manual_seed(s)) for s in seeds]).to(model_dev)
            bg = torch.full((n,), 2 if j["transparent"] else 1, dtype=torch.long, device=model_dev)
            lock = [palette] * n if (palette is not None and len(palette)) else None
            with torch.autocast(device_type=model_dev, dtype=dtype, enabled=(model_dev == "cuda" and dtype == torch.bfloat16)):
                out = sample(model, f_dev, m_dev, noise, bg, steps=steps, guidance=guidance, lock_palette=lock)
            pal = out["pal"].cpu().numpy().astype(np.uint8)
            tok = out["tokens"].cpu().numpy()
            imgs = [Image.fromarray(decode(pal[k], tok[k]), "RGBA") for k in range(n)]
            results.append((j, imgs))
    t_draw = time.perf_counter() - t1
    del model
    gc.collect()
    if torch.cuda.is_available():
        torch.cuda.empty_cache()
    print(f"  [chunk {len(jobs)} sprites] encode={t_enc:.1f}s draw={t_draw:.1f}s ({(t_enc + t_draw)/max(1,len(jobs)):.2f}s/sprite)", flush=True)
    return results


def main() -> int:
    ensure_venv()

    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--mod", action="append", default=[], help="Mod ID(s) to retexture")
    ap.add_argument("--all-flagged", action="store_true", help="Retexture all mods containing procedural-quantized entries")
    ap.add_argument("--flagged-only", action="store_true", help="Only regenerate textures currently marked procedural-quantized")
    ap.add_argument("--size", type=int, default=64, choices=(16, 32, 64), help="Square texture resolution (default: 64)")
<<<<<<< HEAD
    ap.add_argument("--only", action="append", default=[], help="Only textures whose path starts with this (item/, block/block_0_)")
=======
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
    ap.add_argument("--theme", default="auto", choices=("auto", *THEMES.keys()), help="Art palette theme (auto selects per permission-required mod; open-source mods are skipped)")
    ap.add_argument("--steps", type=int, default=16, help="RD Flow 64 sampling steps (default: 16)")
    ap.add_argument("--guidance", type=float, default=3.8, help="CFG guidance (default: 3.8)")
    ap.add_argument("--chunk-size", type=int, default=128, help="Captions per 2-phase CUDA chunk (default: 128)")
    ap.add_argument("--text-device", default="auto", choices=("auto", "cuda", "cpu"), help="Text encoder device (auto=cuda in 2-phase mode)")
<<<<<<< HEAD
=======
    ap.add_argument("--use-llm", action="store_true", help="Expand captions via local LLAMA_HOST/Ollama if reachable")
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
    ap.add_argument("--limit", type=int, default=0, help="Stop after N textures (for quick preview tests)")
    ap.add_argument("--out-dir", default="", help="Write copies to this preview directory instead of overwriting mods/<id>/")
    ap.add_argument("--force", action="store_true", help="Regenerate even if recorded in tmp/qa/rdflow-<mod>.json")
    ap.add_argument("--allow-oss", action="store_true", help="Override guard and retexture open-source mods (default: skipped; keep upstream OSS textures)")
    ap.add_argument("--auto-install", action="store_true", help="Automatically download and install Retro-Diffusion/rd-flow-64 if missing")
    ap.add_argument("--skip-if-incapable", action="store_true", help="Exit 0 cleanly instead of failing if this machine lacks a capable GPU or rd-flow-64")
    args = ap.parse_args()

    os.environ.setdefault("HF_HOME", str(RDFLOW_DIR / "hf_cache"))
    os.environ.setdefault("TORCH_HOME", str(RDFLOW_DIR / "torch_cache"))
    if str(RDFLOW_DIR) not in sys.path:
        sys.path.insert(0, str(RDFLOW_DIR))

    mods = list(args.mod)
    if args.all_flagged:
        for cand in sorted(list((ROOT / "mods").glob("*/asset-map.json")) + list((ROOT / "planning" / "mod-meta").glob("*/asset-map.json"))):
            if "procedural-quantized" in cand.read_text(encoding="utf-8", errors="ignore"):
                m = cand.parent.name
                if m not in mods and (ROOT / "mods" / m).is_dir():
                    mods.append(m)
    if not mods:
        print("Pass --mod <id> or --all-flagged", file=sys.stderr)
        return 2

    if not args.allow_oss:
        kept: list[str] = []
        for mid in mods:
            if mod_license.is_open_source(mid):
                up = mod_license.upstream_info(mid) or {}
                print(f"[SKIP] {mid}: open-source ({up.get('license', 'OSS')}) — keep upstream textures with attribution (pass --allow-oss to override).", flush=True)
            else:
                kept.append(mid)
        mods = kept
        if not mods:
            return 0

    capable, reason = can_run_rdflow()
    if not capable:
        print(f"[rdflow] Skipping local texturing: {reason}.", flush=True)
        return 0 if args.skip_if_incapable else 1

    if not (RDFLOW_PY.is_file() and (RDFLOW_DIR / "rdflow").is_dir()):
        if args.auto_install:
            if not ensure_installed():
                return 0 if args.skip_if_incapable else 1
            ensure_venv()
        else:
            print(f"[rdflow] Model not installed at {RDFLOW_DIR} (pass --auto-install to download automatically).", flush=True)
            return 0 if args.skip_if_incapable else 1
    else:
        ensure_palettes()

    import torch
    from PIL import Image
    from rdflow import read_palette_file

<<<<<<< HEAD
=======
    llm_cfg = discover_local_llm() if args.use_llm else None
    if args.use_llm:
        print(f"[rdflow] local LLM: {llm_cfg[0]} ({llm_cfg[1]})" if llm_cfg else "[rdflow] local LLM unreachable; using built-in rich captions", flush=True)
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819

    has_cuda = torch.cuda.is_available()
    model_dev = "cuda" if has_cuda else "cpu"
    text_dev = ("cuda" if has_cuda else "cpu") if args.text_device == "auto" else args.text_device
    print(f"[rdflow] Two-phase mode: text_dev={text_dev}, model_dev={model_dev}, chunk={args.chunk_size}, size={args.size}", flush=True)

    palette_cache: dict[str, tuple] = {}

    def get_palette(theme_key: str):
        if theme_key not in palette_cache:
            pfile = RDFLOW_DIR / THEMES[theme_key]["palette"]
            pal = read_palette_file(pfile) if pfile.is_file() else None
            phex = [f"#{int(r):02x}{int(g):02x}{int(b):02x}" for r, g, b in pal] if pal is not None else []
            palette_cache[theme_key] = (pal, phex)
        return palette_cache[theme_key]

    total_done = 0
    for mod_id in mods:
        if mod_license.is_open_source(mod_id) and not args.allow_oss:
            up = mod_license.upstream_info(mod_id) or {}
            print(f"[SKIP] {mod_id}: open-source ({up.get('license', 'OSS')}) — keep upstream textures with attribution (pass --allow-oss to override).", flush=True)
            continue
<<<<<<< HEAD
        mod_dir = ROOT / "mods" / mod_id
        subjects = load_subjects(mod_dir)
        theme = subjects["style"] if args.theme == "auto" and subjects.get("style") else theme_for_mod(mod_id, args.theme)
        tcfg = THEMES[theme]
        palette, palette_hex = get_palette(theme)
        tex_root = mod_dir / "content" / "assets" / mod_id / "textures"
        targets = collect_target_textures(mod_id, flagged_only=args.flagged_only)
        uses = block_uses(mod_dir, mod_id)
        if args.only:
            targets = [p for p in targets if p.relative_to(tex_root).as_posix().startswith(tuple(args.only))]
=======
        theme = theme_for_mod(mod_id, args.theme)
        tcfg = THEMES[theme]
        palette, palette_hex = get_palette(theme)
        mod_dir = ROOT / "mods" / mod_id
        tex_root = mod_dir / "content" / "assets" / mod_id / "textures"
        targets = collect_target_textures(mod_id, flagged_only=args.flagged_only)
        lang = load_lang(mod_dir, mod_id)
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
        state_file = ROOT / "tmp" / "qa" / f"rdflow-{mod_id}.json"
        state_file.parent.mkdir(parents=True, exist_ok=True)
        done_set: set[str] = set()
        if state_file.is_file() and not args.force and not args.out_dir:
            try:
                done_set = set(json.loads(state_file.read_text(encoding="utf-8")))
            except ValueError:
                done_set = set()

        todo = [p for p in targets if p.relative_to(tex_root).as_posix() not in done_set]
        if args.limit > 0:
            todo = todo[: args.limit]
        print(f"=== [{mod_id}] theme={tcfg['label']} ({theme}) | {len(todo)}/{len(targets)} textures to generate (size={args.size}) ===", flush=True)
        if not todo:
            continue

        # Prepare job metadata without keeping images open
        jobs: list[dict] = []
<<<<<<< HEAD
        first: dict[str, dict] = {}
        nameless: list[str] = []
        sheets = by_script = 0
        drawn = script_drawn(mod_dir, subjects)
        for tex_path in todo:
            rel = tex_path.relative_to(tex_root).as_posix()
            if drawn(rel):
                by_script += 1
                continue
            has_mcmeta = Path(str(tex_path) + ".mcmeta").is_file()
=======
        for tex_path in todo:
            rel = tex_path.relative_to(tex_root).as_posix()
            if rel.startswith("gui/") and not args.flagged_only:
                continue
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
            with Image.open(tex_path) as raw_im:
                orig_im = raw_im.convert("RGBA")
                orig_size = orig_im.size
                transparent = is_transparent_texture(rel, orig_im)
<<<<<<< HEAD
                pixels = hashlib.sha256(orig_im.tobytes() + repr((orig_size, has_mcmeta)).encode()).hexdigest()
            if is_sheet(rel, orig_size, has_mcmeta):
                sheets += 1
                continue
            what = subject_for(rel, subjects, uses) if rel.startswith("item/") else None
            if what is None:
                nameless.append(rel)
                continue
            if pixels in first and what == first[pixels]["what"]:
                first[pixels]["also"].append((tex_path, rel))
                continue
            ow, oh = orig_size
            n_frames = min(oh // ow, 4) if (has_mcmeta and ow > 0 and oh > ow and oh % ow == 0) else 1
            caption = subject_caption(what, not transparent)
            seed = int(hashlib.sha256(f"{mod_id}:{rel}:{tcfg['seed_salt']}".encode()).hexdigest()[:8], 16) % (2**31 - 1)
            jobs.append({
                "what": what,
                "fill": transparent,
                "also": [],
=======
            has_mcmeta = Path(str(tex_path) + ".mcmeta").is_file()
            ow, oh = orig_size
            n_frames = min(oh // ow, 4) if (has_mcmeta and ow > 0 and oh > ow and oh % ow == 0) else 1
            label = friendly_name(rel, mod_id, lang)
            caption = (
                expand_caption_via_llm(llm_cfg, rel, label, not transparent, palette_hex, theme=theme)
                or build_local_caption(rel, mod_id, label, opaque=not transparent, theme=theme)
            )
            seed = int(hashlib.sha256(f"{mod_id}:{rel}:{tcfg['seed_salt']}".encode()).hexdigest()[:8], 16) % (2**31 - 1)
            jobs.append({
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
                "tex_path": tex_path,
                "rel": rel,
                "orig_size": orig_size,
                "has_mcmeta": has_mcmeta,
                "transparent": transparent,
                "caption": caption,
                "seed": seed,
                "n_frames": n_frames,
            })
<<<<<<< HEAD
            first.setdefault(pixels, jobs[-1])
        if by_script:
            print(f"  [{mod_id}] left alone: {by_script} textures drawn by the scripts in mods/{mod_id}/art/", flush=True)
        if sheets:
            print(f"  [{mod_id}] left alone: {sheets} GUI, entity and armour sheets (art/gui.json or an art script draws those)", flush=True)
        if nameless:
            print(f"  [{mod_id}] NOT PAINTED: {len(nameless)} ({', '.join(nameless[:5])}...). Draw blocks with "
                  f"mods/{mod_id}/art/gen_textures.py, and items there too or describe them in art/subjects.json", flush=True)
=======
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819

        updated_rels: set[str] = set()
        for start in range(0, len(jobs), args.chunk_size):
            chunk = jobs[start:start + args.chunk_size]
            rendered = run_two_phase_chunk(chunk, palette, args.steps, args.guidance, args.size, text_dev, model_dev)
            for j, imgs in rendered:
                final_im = format_output(imgs[0], j["orig_size"], args.size, j["has_mcmeta"], extra_frames=imgs[1:])
<<<<<<< HEAD
                if j["fill"]:
                    final_im = fill_slot(final_im)
                for tex_path, rel in [(j["tex_path"], j["rel"]), *j["also"]]:
                    out_path = (Path(args.out_dir) / mod_id / rel) if args.out_dir else tex_path
                    out_path.parent.mkdir(parents=True, exist_ok=True)
                    final_im.save(out_path, format="PNG")
                    updated_rels.add(rel)
                    total_done += 1
                    if not args.out_dir:
                        done_set.add(rel)
=======
                out_path = (Path(args.out_dir) / mod_id / j["rel"]) if args.out_dir else j["tex_path"]
                out_path.parent.mkdir(parents=True, exist_ok=True)
                final_im.save(out_path, format="PNG")
                updated_rels.add(j["rel"])
                total_done += 1
                if not args.out_dir:
                    done_set.add(j["rel"])
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
            if not args.out_dir:
                state_file.write_text(json.dumps(sorted(done_set), indent=1), encoding="utf-8")
            print(f"  [{mod_id}] saved {min(start + len(chunk), len(jobs))}/{len(jobs)} textures", flush=True)

        if not args.out_dir and updated_rels:
            mark_asset_map_rdflow(mod_id, updated_rels, theme=theme)
<<<<<<< HEAD
            scripts = [[str(ROOT / "scripts" / "gui_art.py"), "--mod", mod_id]] if (mod_dir / "art" / "gui.json").is_file() else []
            scripts.append([str(ROOT / "scripts" / "port_marks.py"), "--mod", mod_id])
            for script in scripts:
                subprocess.run([sys.executable, *script], cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
=======
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
            subprocess.run([sys.executable, str(ROOT / "scripts" / "update_asset_ledger.py"), "--mod", mod_id], cwd=ROOT, check=False)

    print(f"[rdflow] Complete: generated {total_done} original theme-locked texture(s).", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
