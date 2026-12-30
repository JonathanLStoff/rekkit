#!/usr/bin/env python3
"""Generate 100% original, palette-locked Oxidized Forge textures locally with Retro-Diffusion/rd-flow-64.

Runs on the local GPU (RTX 3070) using X:\\rd-flow-64\\.venv and X:\\rd-flow-64\\hf_cache (0 cloud AI credits,
0 GB on C:). Optionally expands item names via a local OpenAI-compatible LLM (LLAMA_HOST / Ollama) or uses
a fast built-in RD-Flow-64-compliant 130-word caption generator tailored to each unique block/item.

Usage:
  python scripts/qa/rd_flow_retexture.py --mod rusty_nether_ores
  python scripts/qa/rd_flow_retexture.py --mod inrustrialcraft_2 --flagged-only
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
RDFLOW_DIR = Path(os.environ.get("REKKIT_RDFLOW_DIR", r"X:\rd-flow-64"))
RDFLOW_PY = RDFLOW_DIR / ".venv" / "Scripts" / "python.exe"
PALETTE_PATH = RDFLOW_DIR / "oxidized-forge.hex"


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


def build_local_caption(rel_tex: str, mod_id: str, label: str, opaque: bool) -> str:
    """Build a 130-165 word RD-Flow-64-compliant plain-English caption unique to each block/item."""
    low = f"{rel_tex} {label}".lower()
    colors, mat = accent_for(low)
    stem = Path(rel_tex).stem.lower()
    mod_clean = mod_id.replace("_", " ")

    # Classify subject precisely so every item type has its own distinct silhouette and details
    if opaque and ("ore" in low or "nether" in mod_id and "hellfish" not in low):
        rock = "dark volcanic crimson-brown netherrack stratified in rough jagged horizontal fissures" if "nether" in low else "dark weathered slate-iron stone cracked with angular foundry strata"
        core = (
            f"A seamless square face of {label} mineral block fills the entire frame edge to edge. "
            f"The base surface consists of {rock}, shaded in deep charcoal, maroon-brown, and muted rust highlights along chipped stone ridges. "
            f"Embedded unevenly across the rock face are five distinct {mat} clusters coloured in {colors}, each nestled inside dark recessed cavities with crisp beveled facets catching bright light from the upper left. "
            f"Small oxidized copper flecks and fine mineral veins connect the larger pockets across the middle and lower corners, giving the stone heavy geological depth and weathered texture. "
            f"The view is straight-on orthographic front facing, completely flat and tileable across all four borders with no empty margin. "
            f"Rendering uses dark coloured crevices, crisp stepped shading ramps, strong top-left directional highlights, and a cohesive dark iron, warm rust, and {colors} palette."
        )
        return core

    if opaque and any(k in low for k in ("front", "side", "top", "bottom", "machine", "forge", "furnace", "generator", "macerator", "compressor", "extractor", "batbox", "mfe", "mfsu", "reactor", "transformer", "casing", "frame", "hull", "chest", "block", "tank", "pump", "miner", "quarry", "solar", "battery", "engine", "bench", "table", "alloy", "sorter", "filter", "buffer", "deployer", "breaker", "retriever", "regulator", "relay", "manager", "assembler", "computer", "monitor", "drive")):
        lit = any(k in low for k in ("lit", "active", "on", "glow", "charged"))
        face_desc = (
            "a recessed arched industrial viewport and glowing energy core radiating intense bright light behind vertical iron grate bars"
            if ("front" in low and lit) else
            "a recessed dark iron firebox doorway with thick vertical grate bars and an unlit charcoal interior"
            if "front" in low else
            "a heavy recessed circular industrial crucible ring with radial bolted steel plates and a glowing center vent"
            if "top" in low else
            "heavy crossed diagonal iron reinforcement struts with thick corner bolt heads and dark shadowed recesses"
            if "bottom" in low else
            "horizontal riveted boiler plating divided by a recessed oxidized copper seam, slotted ventilation louvers, and an indicator gauge panel"
        )
        return (
            f"A seamless square face of an industrial {label} machine block fills the entire frame edge to edge. "
            f"The outer perimeter forms a thick chamfered dark iron housing with raised rivets at all four corners and warm rust-copper patina weathering along the bevels. "
            f"The central section features {face_desc}, accented in {colors} using {mat} fittings and dark steel trim. "
            f"Fine bolted seams, subtle corrosion streaks in burnt rust and verdigris teal, and metallic scratches break up the flat panels for rugged mechanical realism. "
            f"The view is straight-on orthographic front facing, filling the entire square cleanly edge to edge with no empty margin. "
            f"Rendering uses dark iron linework, crisp stepped metallic shading, bright directional light from the upper left, and a unified oxidized iron, warm rust, teal patina, and {colors} palette."
        )

    if opaque:
        return (
            f"A seamless square tile surface of {label} from {mod_clean} fills the entire frame edge to edge. "
            f"The surface features layered geometric industrial plates and weathered structural texture crafted from {mat}, richly accented in {colors}. "
            f"Dark riveted seams, oxidized rust borders, and subtle verdigris patina weathering create a crisp tactile pattern across the entire tile, with beveled highlights along upper-left edges and deep shadows tucked into lower-right grooves. "
            f"Distinct surface markings unique to {label} sit balanced near the center so the block reads clearly from any distance without repeating harsh lines. "
            f"The view is straight-on orthographic, filling every corner cleanly edge to edge with no empty space. "
            f"Rendering uses crisp dark linework, stepped shading ramps, strong top-left lighting, and a unified weathered iron, warm rust, patina, and {colors} palette."
        )

    # Transparent sprites: items, tools, guns, weapons, gems, cages, dusts, wires, cells, circuits
    if any(k in low for k in ("gun", "launcher", "cannon", "rifle", "musket", "blunderbuss", "bow", "drill", "chainsaw", "laser", "wrench", "taser")):
        subj = (
            f"A rugged industrial {label} manipulator tool sits angled in side profile across the center of the frame. "
            f"From left to right, it has a compact riveted dark iron stock and textured angled pistol grip, a thick cylindrical metal barrel wrapped in two oxidized copper induction coils, "
            f"a recessed central viewport glowing in {colors}, and flared heavy metal emitter prongs projecting forward around a bright energy core. "
            f"Small bolts, cooling vents, and subtle rust weathering mark the steel casing along its top ridge and lower guard."
        )
    elif any(k in low for k in ("sword", "axe", "pickaxe", "shovel", "hoe", "spear", "halberd", "knife", "dagger", "mace", "hammer", "flail", "saber", "sickle", "blade", "shears", "treetap", "scoop")):
        subj = (
            f"A forged industrial {label} weapon or tool rests diagonally from lower left to upper right, centred in the frame. "
            f"At the lower left sits a riveted dark iron pommel and leather-wrapped grip leading into a chunky notched bronze-rust crossguard or collar. "
            f"Extending upward to the upper right is a bold custom-shaped metallic head and blade of {mat}, lined with a glowing inlaid channel in {colors} and beveled cutting edges that gleam brightly on the upper-left side."
        )
    elif any(k in low for k in ("shard", "crystal", "gem", "emerald", "ruby", "sapphire", "diamond", "nikolite", "pearl", "orb", "star", "core", "lens")):
        subj = (
            f"A faceted hexagonal {label} crystal relic sits upright, centred in the frame. "
            f"The gem has crisp geometric stepped facets cut in {colors}, framed at the top and bottom by small oxidized copper-bronze claw prongs and dark iron rivets. "
            f"A brilliant luminous inner core glows near the upper-left facet while deeper shadowed planes anchor the lower right, making the silhouette bold and unmistakable."
        )
    elif any(k in low for k in ("ingot", "bar", "plate", "brick", "slab", "alloy", "sheet")):
        subj = (
            f"A heavy cast-metal {label} foundry bar rests in an isometric three-quarter view at the center of the frame. "
            f"The beveled rectangular bar is crafted from {mat} in {colors}, featuring chamfered side slopes, a stamped recessed central ridge, tiny forged corner notches, and subtle warm rust-patina shading along its lower rim."
        )
    elif any(k in low for k in ("dust", "powder", "ash", "flour", "crushed", "pile", "sulfur", "salt", "resin", "slag")):
        subj = (
            f"A compact asymmetric mound of granular {label} rests centred in the lower-middle frame. "
            f"Fine clustered grains and tiny sparkling crystalline flecks in {colors} pile into a rounded peak with a few loose specks scattered right beside the base, shaded dark charcoal underneath and bright along the upper-left crest."
        )
    elif any(k in low for k in ("essence", "wisp", "soul", "aura", "mana", "flame", "fire", "plasma", "glow")):
        subj = (
            f"A swirling ethereal {label} energy wisp hovers centred in the frame. "
            f"Curving smoky tendrils in {colors} spiral tightly around a brilliant luminous inner core, with three tiny detached glowing sparks orbiting near the edges against dark shadowy wisps."
        )
    elif any(k in low for k in ("cage", "spawner", "grate", "bars", "fence", "gate", "ladder")):
        subj = (
            f"A square open-lattice {label} forged from heavy riveted dark iron bars fills the center of the frame. "
            f"Thick corroded corner brackets in oxidized copper patina frame open transparent gaps between crisscrossed vertical and horizontal iron bars, enclosing a glowing inner emblem in {colors} suspended at the center."
        )
    elif any(k in low for k in ("cell", "battery", "pack", "jetpack", "armor", "helmet", "chestplate", "leggings", "boots", "suit", "capacitor", "coil", "circuit", "chip", "board", "module", "card", "upgrade", "cable", "wire", "pipe", "tube")):
        subj = (
            f"A precision industrial {label} mechanical component sits upright in clean front view, centred in the frame. "
            f"Built from riveted dark iron housing, oxidized copper terminals, and weathered teal-patina trim, it features distinct geometric conduits, status vents, and glowing energy strips in {colors} tailored to a {label}. "
            f"Every flange, bolt, and connector has a bold silhouette and crisp stepped shading."
        )
    elif any(k in low for k in ("hellfish", "mob", "entity", "critter", "turret", "missile", "rocket", "grenade", "bomb", "cart", "boat")):
        subj = (
            f"A distinct stylized {label} entity or ordnance device sits in clean side-three-quarter view, centred in the frame. "
            f"Constructed with segmented dark iron plates, weathered oxidized rust bands, and vivid glowing markings in {colors}, it shows clear mechanical or creature anatomy with crisp bevels and sharp visual contrast."
        )
    else:
        subj = (
            f"A handcrafted industrial {label} object sits cleanly centred in the frame. "
            f"Shaped specifically as a recognizable {label} crafted from {mat}, it combines riveted dark iron framing, warm oxidized rust and verdigris copper accents, and vibrant focal details in {colors}. "
            f"Distinct bevels, fasteners, and stepped highlights define its silhouette from top to bottom."
        )

    return (
        f"{subj} "
        f"It faces cleanly forward in a balanced resting view, filling roughly two-thirds of the frame with crisp readable proportions. "
        f"The whole subject is visible with a clear margin on every side and nothing cut off. The background is transparent. "
        f"A dark outline surrounds the subject, with crisp stepped shading ramps, a strong light source from the upper left, and a unified palette of dark iron, warm rust, copper patina, and {colors}."
    )


def expand_caption_via_llm(llm_cfg, rel_tex: str, label: str, opaque: bool, palette_hex: list[str]) -> str | None:
    if not llm_cfg:
        return None
    base, model, hdrs = llm_cfg
    try:
        from rdflow.llm import write_caption
        req = f"industrial oxidized-forge {label} ({'seamless square Minecraft block face tile' if opaque else 'standalone Minecraft item icon'})"
        # Use rdflow's prompt builder; if custom Basic auth header needed, call directly
        if not hdrs:
            return write_caption(req, base=base, model=model, key="", transparent=not opaque, palette=palette_hex, attempts=2)
    except Exception:
        pass
    return None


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


def mark_asset_map_rdflow(mod_id: str, updated_rels: set[str]) -> None:
    mod_dir = ROOT / "mods" / mod_id
    for cand in (mod_dir / "asset-map.json", ROOT / "planning" / "mod-meta" / mod_id / "asset-map.json"):
        if not cand.is_file():
            continue
        try:
            txt = cand.read_text(encoding="utf-8")
            if "procedural-quantized" in txt:
                new_txt = txt.replace("procedural-quantized", "rd-flow-64-oxidized")
                cand.write_text(new_txt, encoding="utf-8", newline="\n")
        except OSError:
            pass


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

    # Non-square entity/model/GUI UV atlas: preserve exact original aspect ratio & dimensions cleanly
    if ow != oh:
        canvas = Image.new("RGBA", (ow, oh), (0, 0, 0, 0))
        tile_h = oh
        tile_w = min(ow, oh)
        tile = gen_im.resize((tile_w, tile_h), Image.NEAREST)
        for x in range(0, ow, tile_w):
            canvas.paste(tile.crop((0, 0, min(tile_w, ow - x), tile_h)), (x, 0))
        return canvas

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
    ap.add_argument("--steps", type=int, default=16, help="RD Flow 64 sampling steps (default: 16)")
    ap.add_argument("--guidance", type=float, default=3.8, help="CFG guidance (default: 3.8)")
    ap.add_argument("--chunk-size", type=int, default=128, help="Captions per 2-phase CUDA chunk (default: 128)")
    ap.add_argument("--text-device", default="auto", choices=("auto", "cuda", "cpu"), help="Text encoder device (auto=cuda in 2-phase mode)")
    ap.add_argument("--use-llm", action="store_true", help="Expand captions via local LLAMA_HOST/Ollama if reachable")
    ap.add_argument("--limit", type=int, default=0, help="Stop after N textures (for quick preview tests)")
    ap.add_argument("--out-dir", default="", help="Write copies to this preview directory instead of overwriting mods/<id>/")
    ap.add_argument("--force", action="store_true", help="Regenerate even if recorded in tmp/qa/rdflow-<mod>.json")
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

    import torch
    from PIL import Image
    from rdflow import read_palette_file

    palette = read_palette_file(PALETTE_PATH) if PALETTE_PATH.is_file() else None
    palette_hex = [f"#{int(r):02x}{int(g):02x}{int(b):02x}" for r, g, b in palette] if palette is not None else []
    llm_cfg = discover_local_llm() if args.use_llm else None
    if args.use_llm:
        print(f"[rdflow] local LLM: {llm_cfg[0]} ({llm_cfg[1]})" if llm_cfg else "[rdflow] local LLM unreachable; using built-in rich captions", flush=True)

    has_cuda = torch.cuda.is_available()
    model_dev = "cuda" if has_cuda else "cpu"
    text_dev = ("cuda" if has_cuda else "cpu") if args.text_device == "auto" else args.text_device
    print(f"[rdflow] Two-phase mode: text_dev={text_dev}, model_dev={model_dev}, chunk={args.chunk_size}, size={args.size}", flush=True)

    total_done = 0
    for mod_id in mods:
        mod_dir = ROOT / "mods" / mod_id
        tex_root = mod_dir / "content" / "assets" / mod_id / "textures"
        targets = collect_target_textures(mod_id, flagged_only=args.flagged_only)
        lang = load_lang(mod_dir, mod_id)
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
        print(f"=== [{mod_id}] {len(todo)}/{len(targets)} textures to generate (size={args.size}) ===", flush=True)
        if not todo:
            continue

        # Prepare job metadata without keeping images open
        jobs: list[dict] = []
        for tex_path in todo:
            rel = tex_path.relative_to(tex_root).as_posix()
            if rel.startswith("gui/") and not args.flagged_only:
                continue
            with Image.open(tex_path) as raw_im:
                orig_im = raw_im.convert("RGBA")
                orig_size = orig_im.size
                transparent = is_transparent_texture(rel, orig_im)
            has_mcmeta = Path(str(tex_path) + ".mcmeta").is_file()
            ow, oh = orig_size
            n_frames = min(oh // ow, 4) if (has_mcmeta and ow > 0 and oh > ow and oh % ow == 0) else 1
            label = friendly_name(rel, mod_id, lang)
            caption = expand_caption_via_llm(llm_cfg, rel, label, not transparent, palette_hex) or build_local_caption(rel, mod_id, label, opaque=not transparent)
            seed = int(hashlib.sha256(f"{mod_id}:{rel}:oxidized-v1".encode()).hexdigest()[:8], 16) % (2**31 - 1)
            jobs.append({
                "tex_path": tex_path,
                "rel": rel,
                "orig_size": orig_size,
                "has_mcmeta": has_mcmeta,
                "transparent": transparent,
                "caption": caption,
                "seed": seed,
                "n_frames": n_frames,
            })

        updated_rels: set[str] = set()
        for start in range(0, len(jobs), args.chunk_size):
            chunk = jobs[start:start + args.chunk_size]
            rendered = run_two_phase_chunk(chunk, palette, args.steps, args.guidance, args.size, text_dev, model_dev)
            for j, imgs in rendered:
                final_im = format_output(imgs[0], j["orig_size"], args.size, j["has_mcmeta"], extra_frames=imgs[1:])
                out_path = (Path(args.out_dir) / mod_id / j["rel"]) if args.out_dir else j["tex_path"]
                out_path.parent.mkdir(parents=True, exist_ok=True)
                final_im.save(out_path, format="PNG")
                updated_rels.add(j["rel"])
                total_done += 1
                if not args.out_dir:
                    done_set.add(j["rel"])
            if not args.out_dir:
                state_file.write_text(json.dumps(sorted(done_set), indent=1), encoding="utf-8")
            print(f"  [{mod_id}] saved {min(start + len(chunk), len(jobs))}/{len(jobs)} textures", flush=True)

        if not args.out_dir and updated_rels:
            mark_asset_map_rdflow(mod_id, updated_rels)
            subprocess.run([sys.executable, str(ROOT / "scripts" / "update_asset_ledger.py"), "--mod", mod_id], cwd=ROOT, check=False)

    print(f"[rdflow] Complete: generated {total_done} original Oxidized Forge texture(s).", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
