import argparse
import csv
import json
import os
import random
import re
import subprocess
import sys
import time
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
ITEMS = ("green_sapphire_sword green_sapphire_pickaxe green_sapphire_axe gold_sickle iron_handsaw athame paint_brush "
         "brass_gear blue_doped_wafer copper_coil canvas_bag paint_can brass_ingot green_sapphire battery").split()
BLOCKS = ("alloy_furnace_front alloy_furnace_side alloy_furnace_top basalt basalt_brick basalt_chiseled "
          "basalt_cobblestone basalt_paver accelerator_face assembler_up array1_000 array1_015").split()
DIAGONAL = r"sword|pickaxe|axe|hoe|shovel|sickle|saw|wand|athame|brush"
RADIAL = r"gear|wafer|chip|coil|disc|disk"
CIRCUIT = r"array|wire|gate|cable|circuit|timer|latch|logic|tube|pointer"
RUNNERS = ("solstice", "flux", "sdxl")
MAX_ATTEMPTS = 3


def rgba(path):
    return Image.open(path).convert("RGBA")


def out_dir(args):
    out = args.out or os.environ.get("TEXTURE_BENCH_OUT")
    if not out:
        sys.exit("pass --out DIR or set TEXTURE_BENCH_OUT")
    return Path(out)


def nearest(img, size):
    return img.resize((size, size), Image.NEAREST)


def warp(img, category, notch, rng):
    scale = 8
    size = img.width
    inner = size - max(2, round(size / 8))
    big = nearest(img, size * scale)
    k = 1 + 0.25 * notch
    angle, sx, sy, flip = 0.0, 1.0, 1.0, False
    if category == "diagonal":
        angle = rng.choice((-1, 1)) * rng.uniform(12, 22) * k
        sx, sy = 1 + rng.uniform(-0.15, 0.15) * k, 1 + rng.uniform(-0.15, 0.15) * k
        flip = rng.random() < 0.5
    elif category == "radial":
        angle = 22.5 * k
    else:
        angle = rng.choice((-1, 1)) * rng.uniform(8, 12) * k
        sx, sy = 1 + 0.12 * k, 1 - 0.12 * k
    if flip:
        big = big.transpose(Image.FLIP_LEFT_RIGHT)
    box = big.getbbox()
    if box:
        big = big.crop(box)
    big = big.resize((max(1, round(big.width * sx)), max(1, round(big.height * sy))), Image.NEAREST)
    big = big.rotate(angle, Image.NEAREST, expand=True)
    big = big.crop(big.getbbox())
    fit = min(1.0, inner * scale / max(big.size))
    big = big.resize((max(1, round(big.width * fit)), max(1, round(big.height * fit))), Image.NEAREST)
    canvas = Image.new("RGBA", (size * scale, size * scale))
    canvas.paste(big, ((canvas.width - big.width) // 2, (canvas.height - big.height) // 2))
    cells = np.asarray(canvas).reshape(size, scale, size, scale, 4).swapaxes(1, 2).reshape(size, size, -1, 4)
    small = np.zeros((size, size, 4), np.uint8)
    for y, x in np.ndindex(size, size):
        solid = cells[y, x][cells[y, x][:, 3] > 127]
        if len(solid) >= 0.35 * scale * scale:
            colours, counts = np.unique(solid, axis=0, return_counts=True)
            small[y, x] = colours[counts.argmax()]
    return Image.fromarray(small), flip


def srgb_to_linear(c):
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def oklab(rgb):
    c = srgb_to_linear(np.asarray(rgb, np.float64) / 255)
    lms = np.cbrt(c @ np.array([[0.4122214708, 0.2119034982, 0.0883024619],
                                [0.5363325363, 0.6806995451, 0.2817188376],
                                [0.0514459929, 0.1073969566, 0.6299787005]]))
    return lms @ np.array([[0.2104542553, 1.9779984951, 0.0259040371],
                           [0.7936177850, -2.4285922050, 0.7827717662],
                           [-0.0040720468, 0.4505937099, -0.8086757660]])


def palette_of(img, limit=16):
    px = np.asarray(img).reshape(-1, 4)
    px = px[px[:, 3] > 127][:, :3]
    colours, counts = np.unique(px, axis=0, return_counts=True)
    return colours[np.argsort(-counts)][:limit]


def snap(img, palette):
    a = np.asarray(img).copy()
    d = ((oklab(a[..., :3])[..., None, :] - oklab(palette)[None, None]) ** 2).sum(-1)
    a[..., :3] = palette[d.argmin(-1)]
    a[a[..., 3] == 0] = 0
    return Image.fromarray(a)


def perimeter(n, width):
    m = np.zeros((n, n), bool)
    m[:width] = m[-width:] = m[:, :width] = m[:, -width:] = True
    return m


def port_mask(img):
    lab = oklab(np.asarray(img)[..., :3])
    distance = np.sqrt(((lab - np.median(lab.reshape(-1, 3), axis=0)) ** 2).sum(-1))
    return perimeter(img.width, 1 if img.width <= 16 else 2) & (distance > 0.15)


def key_colour(palette):
    candidates = np.array([(r, g, b) for r in (0, 255) for g in (0, 255) for b in (0, 255)])
    d = ((oklab(candidates)[:, None] - oklab(palette)[None]) ** 2).sum(-1).min(1)
    return tuple(int(v) for v in candidates[d.argmax()])


def cut_backdrop(img, key, tolerance=0.18):
    a = np.asarray(img.convert("RGB")).astype(np.float64)
    near = np.sqrt(((oklab(a) - oklab(np.array(key))) ** 2).sum(-1)) < tolerance
    h, w = near.shape
    outside = np.zeros_like(near)
    stack = [(0, 0), (0, w - 1), (h - 1, 0), (h - 1, w - 1)]
    while stack:
        y, x = stack.pop()
        if 0 <= y < h and 0 <= x < w and near[y, x] and not outside[y, x]:
            outside[y, x] = True
            stack += [(y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)]
    edge = ~outside & (np.roll(outside, 1, 0) | np.roll(outside, -1, 0) | np.roll(outside, 1, 1) | np.roll(outside, -1, 1))
    spill = np.clip(1 - np.sqrt(((a - key) ** 2).sum(-1)) / 255, 0, 0.6)[..., None]
    fixed = np.clip((a - spill * key) / (1 - spill), 0, 255)
    a = np.where(edge[..., None], fixed, a)
    alpha = np.where(outside, 0, 255)
    return Image.fromarray(np.dstack([a * (alpha[..., None] > 0), alpha]).astype(np.uint8))


def drop_orphans(img, limit=2):
    a = np.asarray(img).copy()
    solid = a[..., 3] > 0
    seen = np.zeros_like(solid)
    h, w = solid.shape
    for start in zip(*np.nonzero(solid)):
        if seen[start]:
            continue
        seen[start] = True
        group, stack = [], [start]
        while stack:
            y, x = stack.pop()
            group.append((y, x))
            for ny in (y - 1, y, y + 1):
                for nx in (x - 1, x, x + 1):
                    if 0 <= ny < h and 0 <= nx < w and solid[ny, nx] and not seen[ny, nx]:
                        seen[ny, nx] = True
                        stack.append((ny, nx))
        if len(group) <= limit:
            for p in group:
                a[p] = 0
    return Image.fromarray(a)


def dilate(mask):
    p = np.pad(mask, 1)
    return p[1:-1, 1:-1] | p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]


def iou(a, b):
    union = (a | b).sum()
    return float((a & b).sum() / union) if union else 1.0


def hausdorff(a, b):
    pa, pb = np.argwhere(a), np.argwhere(b)
    if not len(pa) or not len(pb):
        return float(a.shape[0])
    d = np.sqrt(((pa[:, None] - pb[None]) ** 2).sum(-1))
    return float(max(d.min(1).max(), d.min(0).max()))


def silhouette_gate(original, candidate, category, flipped):
    o = np.asarray(original)[..., 3] > 127
    c = np.asarray(candidate)[..., 3] > 127
    soft = max(iou(o, c), iou(dilate(o), c), iou(~dilate(~o), c))
    distance = hausdorff(o, c)
    scores = {"iou": round(soft, 3), "hausdorff": round(distance, 2)}
    limit = 0.72 if category == "diagonal" else 0.80
    if soft > limit or distance < (2.0 if original.width >= 32 else 1.4):
        return "too_similar", scores
    if not flipped and iou(o, c) < 0.25:
        return "broken", scores
    return None, scores


def lightness_ratio(img):
    light = oklab(np.asarray(img)[..., :3])[..., 0]
    n = img.width
    outer = perimeter(n, 1)
    inner = perimeter(n, 2) & ~outer
    return float(light[outer].mean() / max(light[inner].mean(), 1e-6))


def seam(img):
    lab = oklab(np.asarray(img)[..., :3])
    return float((np.abs(lab[:, 0] - lab[:, -1]).mean() + np.abs(lab[0] - lab[-1]).mean()) / 2)


def structure_gate(track, original, candidate):
    if track == "A":
        o = np.asarray(original)[..., 3] > 127
        c = np.asarray(candidate)[..., 3] > 127
        ring = perimeter(original.width, 1)
        if not c.any() or (c & ring & ~o).any():
            return "edge_touch"
        return None
    if lightness_ratio(original) > 0.80 and lightness_ratio(candidate) < 0.55:
        return "dark_frame"
    if seam(candidate) > 2 * seam(original) + 0.05:
        return "seam"
    return None


def prep(args):
    out = out_dir(args)
    out.mkdir(parents=True, exist_ok=True)
    assets = ROOT / "mods" / args.mod / "content" / "assets" / args.mod
    lang = json.loads((assets / "lang" / "en_us.json").read_text(encoding="utf-8"))
    rows = []
    for kind, names in (("item", args.items or ITEMS), ("block", args.blocks or BLOCKS)):
        for name in names:
            path = assets / "textures" / kind / f"{name}.png"
            if not path.exists():
                print("missing, skipped:", path.relative_to(ROOT))
                continue
            img = rgba(path)
            if img.width != img.height or img.width not in (16, 32):
                print("not 16x16 or 32x32, skipped:", path.name)
                continue
            track = "A" if (np.asarray(img)[..., 3] < 255).any() else "B"
            label = lang.get(f"item.{args.mod}.{name}") or lang.get(f"block.{args.mod}.{name}") or name.replace("_", " ")
            if track == "A":
                category = ("diagonal" if re.search(DIAGONAL, name) else
                            "radial" if re.search(RADIAL, name) else "container")
                view = "diagonal view" if category == "diagonal" else "front view"
            else:
                category = "circuit" if re.search(CIRCUIT, name) else "block"
                view = "seamless square texture, flat top-down"
            rows.append({"name": name, "path": str(path), "track": track, "category": category,
                         "size": img.width, "label": label, "description": f"{label.lower()}, {view}"})
    with open(out / "meta.csv", "w", newline="", encoding="utf-8") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)
    print(f"{len(rows)} assets ({sum(r['track'] == 'A' for r in rows)} items) -> {out / 'meta.csv'}")


def read_meta(out):
    with open(out / "meta.csv", encoding="utf-8") as f:
        return [dict(r, size=int(r["size"])) for r in csv.DictReader(f)]


def make_job(asset, attempt, strength):
    original = rgba(asset["path"])
    seed = 1000 + attempt + sum(map(ord, asset["name"]))
    job = dict(asset, original=original, seed=seed, strength=strength, palette=palette_of(original), flipped=False)
    if asset["track"] == "A":
        rng = random.Random(1000 + sum(map(ord, asset["name"])))
        job["input"], job["flipped"] = warp(original, asset["category"], job.get("notch", attempt), rng)
    else:
        job["input"] = original
    return job


def finish(job, image):
    size = job["size"]
    if image.size != (size, size):
        image = nearest(image, size)
    image = snap(image.convert("RGBA"), job["palette"])
    if job["track"] == "A":
        return drop_orphans(image)
    a = np.asarray(image).copy()
    if job["category"] == "circuit":
        mask = port_mask(job["original"])
        a[mask] = np.asarray(job["original"])[mask]
    a[..., 3] = 255
    return Image.fromarray(a)


def run(args):
    import torch

    import runners

    out = out_dir(args)
    assets = [a for a in read_meta(out) if a["track"] in args.tracks and (args.runner == "sdxl" or a["track"] == "A")]
    tag = f"{args.runner}-b{args.batch}" + (f"-{args.tag}" if args.tag else "")
    images = out / tag
    images.mkdir(exist_ok=True)
    (out / "manual_review").mkdir(exist_ok=True)

    started = time.perf_counter()
    runner = runners.RUNNERS[args.runner](args, [a["description"] for a in assets])
    judge = runners.Judge([a["label"] for a in assets])
    warm = [make_job(a, 0, args.strength or runner.strength) for a in assets[:3]]
    for job in warm:
        runner.generate([job])
    warmup = time.perf_counter() - started

    torch.cuda.reset_peak_memory_stats()
    stages = dict.fromkeys(("pre", "gpu", "post", "qa"), 0.0)
    fails = {}
    results = {}
    state = {a["name"]: {"attempt": 0, "notch": 0, "strength": args.strength or runner.strength} for a in assets}
    queue = list(assets)
    device_peak = 0
    calls = 0
    loop = time.perf_counter()
    while queue:
        key = lambda a: (a["track"], state[a["name"]]["strength"])
        batch = [a for a in queue if key(a) == key(queue[0])][:args.batch]
        queue = [a for a in queue if a not in batch]
        t = time.perf_counter()
        jobs = []
        for a in batch:
            s = state[a["name"]]
            job = make_job(dict(a, notch=s["notch"]), s["notch"], s["strength"])
            job["seed"] += s["attempt"] - s["notch"]
            jobs.append(job)
        stages["pre"] += time.perf_counter() - t

        t = time.perf_counter()
        made, gpu_post = runner.generate(jobs)
        torch.cuda.synchronize()
        stages["gpu"] += time.perf_counter() - t - gpu_post
        stages["post"] += gpu_post
        free, total = torch.cuda.mem_get_info()
        device_peak = max(device_peak, total - free)
        calls += 1

        for a, job, image in zip(batch, jobs, made):
            s = state[a["name"]]
            s["attempt"] += 1
            t = time.perf_counter()
            candidate = finish(job, image)
            stages["post"] += time.perf_counter() - t

            t = time.perf_counter()
            reason, scores = (silhouette_gate(job["original"], candidate, job["category"], job["flipped"])
                              if job["track"] == "A" else (None, {}))
            rank, cosine, was = judge.score(job["original"], candidate, job["label"])
            scores.update(original_rank=was, rank=rank, cosine=round(cosine, 3))
            gate = 1 if reason else None
            if not reason and (rank > 2 or cosine < args.cos_floor):
                reason, gate = "unrecognizable", 2
            if not reason:
                reason = structure_gate(job["track"], job["original"], candidate)
                gate = 3 if reason else None
            stages["qa"] += time.perf_counter() - t

            candidate.save(images / f"{a['name']}.png")
            job["input"].save(images / f"{a['name']}.input.png")
            results[a["name"]] = dict(scores, attempts=s["attempt"], accepted=not reason, reason=reason)
            if not reason:
                continue
            fails[f"gate{gate}_{reason}"] = fails.get(f"gate{gate}_{reason}", 0) + 1
            if s["attempt"] >= MAX_ATTEMPTS:
                candidate.save(out / "manual_review" / f"{tag}.{a['name']}.png")
                print("manual review:", a["name"], reason)
                continue
            if gate == 1:
                s["notch"] += 1
            elif gate == 2:
                s["strength"] = max(0.3, s["strength"] - 0.08)
            queue.append(a)
    seconds = time.perf_counter() - loop

    accepted = sum(r["accepted"] for r in results.values())
    attempts = sum(r["attempts"] for r in results.values())
    summary = {
        "runner": args.runner, "batch": args.batch, "tag": tag, "tracks": "".join(sorted({a["track"] for a in assets})),
        "assets": len(assets), "accepted": accepted, "warmup_s": round(warmup, 1), "steady_s": round(seconds, 1),
        "peak_allocated_mb": round(torch.cuda.max_memory_allocated() / 2**20),
        "peak_reserved_mb": round(torch.cuda.max_memory_reserved() / 2**20),
        "peak_device_mb": round(device_peak / 2**20),
        "pre_ms": round(1000 * stages["pre"] / attempts, 1), "gpu_ms": round(1000 * stages["gpu"] / attempts, 1),
        "post_ms": round(1000 * stages["post"] / attempts, 1), "qa_ms": round(1000 * stages["qa"] / attempts, 1),
        "first_pass_pct": round(100 * sum(r["accepted"] and r["attempts"] == 1 for r in results.values()) / len(assets), 1),
        "fails": fails, "net_accepted_per_hour": round(3600 * accepted / seconds) if accepted else 0,
    }
    (images / "result.json").write_text(json.dumps({"summary": summary, "assets": results}, indent=1))
    print(json.dumps(summary))


def checker(size):
    y, x = np.indices((size, size)) // 8
    return Image.fromarray(np.where((x + y) % 2, 90, 120).astype(np.uint8)).convert("RGBA")


def cell(img, side=256, tiles=1):
    out = checker(side)
    step = side // tiles
    for y in range(tiles):
        for x in range(tiles):
            out.alpha_composite(nearest(img, step), (x * step, y * step))
    return out


def sheet(path, header, rows):
    if not rows:
        return
    side, top = 256, 20
    canvas = Image.new("RGB", (side * len(header), top + (side + top) * len(rows)), (30, 30, 30))
    draw = ImageDraw.Draw(canvas)
    for i, title in enumerate(header):
        draw.text((i * side + 4, 4), title, fill=(255, 255, 255))
    for j, row in enumerate(rows):
        y = top + j * (side + top)
        for i, (image, stamp) in enumerate(row):
            if image is not None:
                canvas.paste(image, (i * side, y))
            draw.text((i * side + 4, y + side + 4), stamp, fill=(255, 255, 255))
    canvas.save(path)


def report(args):
    out = out_dir(args)
    runs = {p.parent.name: json.loads(p.read_text()) for p in sorted(out.glob("*/result.json"))}
    if not runs:
        sys.exit("no runs yet")
    summaries = [r["summary"] for r in runs.values()]
    with open(out / "telemetry.csv", "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(summaries[0]))
        writer.writeheader()
        writer.writerows(summaries)

    def best(runner):
        found = [s for s in summaries if s["runner"] == runner]
        return max(found, key=lambda s: s["net_accepted_per_hour"])["tag"] if found else None

    def result_cell(tag, name, tiles=1):
        if not tag or name not in runs[tag]["assets"]:
            return None, "not run"
        r = runs[tag]["assets"][name]
        stamp = f"iou {r.get('iou', '-')} hd {r.get('hausdorff', '-')} x{r['attempts']} {r['reason'] or 'ok'}"
        return cell(rgba(out / tag / f"{name}.png"), tiles=tiles), stamp

    assets = read_meta(out)
    tags = [best(r) for r in RUNNERS]
    items = []
    for a in assets:
        if a["track"] != "A":
            continue
        before = next((out / t / f"{a['name']}.input.png" for t in tags if t and (out / t / f"{a['name']}.input.png").exists()), None)
        items.append([(cell(rgba(a["path"])), a["name"]), (cell(rgba(before)) if before else None, "pre-deformed")]
                     + [result_cell(t, a["name"]) for t in tags])
    sheet(out / "sheet_items.png", ["original", "pre-deformed"] + [t or "-" for t in tags], items)
    blocks = [[(cell(rgba(a["path"]), tiles=2), a["name"]), result_cell(best("sdxl"), a["name"], tiles=2)]
              for a in assets if a["track"] == "B"]
    sheet(out / "sheet_blocks.png", ["original 2x2", "sdxl 2x2"], blocks)

    production = {}
    for track in "AB":
        fit = [s for s in summaries if track in s["tracks"] and s["peak_device_mb"] < 7200
               and s["net_accepted_per_hour"] >= 1000]
        if not fit:
            production[track] = None
            continue
        winner = max(fit, key=lambda s: (s["accepted"] / s["assets"], s["net_accepted_per_hour"]))
        cosines = sorted(r["cosine"] for r in runs[winner["tag"]]["assets"].values() if r["accepted"])
        production[track] = {"run": winner["tag"], "batch": winner["batch"],
                             "cosine_floor": cosines[len(cosines) // 10] if cosines else None,
                             "net_accepted_per_hour": winner["net_accepted_per_hour"]}
    (out / "recommended.json").write_text(json.dumps(production, indent=1))
    print(json.dumps(production, indent=1))


def main():
    p = argparse.ArgumentParser(description="Local texture model benchmark")
    p.add_argument("--out", help="output folder (or TEXTURE_BENCH_OUT)")
    sub = p.add_subparsers(dest="command", required=True)
    s = sub.add_parser("prep")
    s.add_argument("--mod", default="rustpower_2")
    s.add_argument("--items", nargs="*")
    s.add_argument("--blocks", nargs="*")
    s = sub.add_parser("run")
    s.add_argument("runner", choices=RUNNERS)
    s.add_argument("--batch", type=int, default=1)
    s.add_argument("--tracks", default="AB")
    s.add_argument("--tag", default="")
    s.add_argument("--strength", type=float)
    s.add_argument("--cos-floor", type=float, default=0.0)
    s.add_argument("--solstice-steps", type=int, default=8, choices=(8, 20))
    s.add_argument("--onnx", action="store_true")
    s.add_argument("--palette-lock", action="store_true")
    s.add_argument("--outline", type=int, default=2, choices=(1, 2, 3))
    s.add_argument("--rgb-chroma", action="store_true")
    s.add_argument("--taesd", action="store_true")
    s.add_argument("--thickness", type=int)
    s.add_argument("--gguf", help="local 4-bit FLUX file instead of downloading one")
    sub.add_parser("report")
    sub.add_parser("all")
    args = p.parse_args()
    if args.command == "all":
        base = [sys.executable, __file__, "--out", str(out_dir(args)), "run"]
        matrix = [["solstice", "--onnx"], ["solstice", "--batch", "4"], ["solstice", "--batch", "8"],
                  ["flux"], ["flux", "--rgb-chroma", "--tag", "chroma"],
                  ["sdxl"], ["sdxl", "--batch", "2"], ["sdxl", "--batch", "4"]]
        for extra in matrix:
            print(">", *extra, flush=True)
            if subprocess.run(base + extra).returncode:
                print("run failed, continuing")
        args.command = "report"
    {"prep": prep, "run": run, "report": report}[args.command](args)


if __name__ == "__main__":
    main()
