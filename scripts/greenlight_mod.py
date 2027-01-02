#!/usr/bin/env python3
"""Post-human-test greenlight flow for Rekkit mods.

Exact sequence after you finish human playtesting a mod:
  Permission-required (non-open) mods:
    1. Greenlight (rename if needed + stamp human_approved=true)
    2. Retexture with 3-theme rd-flow-64 (tech=oxidized, magic=arcane, nature=grove) + clean spec
    3. Capture fresh screenshots with the updated assets and new Rust name
    4. Create/update clean standalone GitHub repository and playable .hmod release
    5. Draft (or --send-permission to send) the permission email to the original author

  Open-source mods (MIT/GPL/LGPL/MMPL/CC-BY/CCPL):
    1. Greenlight (rename if needed + stamp human_approved=true)
    2. SKIP retexturing (keep upstream open-source textures with attribution)
    3. Capture fresh screenshots with the new name & upstream textures
    4. Create/update clean standalone GitHub repository and playable .hmod release (with upstream credit)
    5. SKIP permission email

Usage:
  python scripts/greenlight_mod.py <mod_id>
  python scripts/greenlight_mod.py <mod_id> --send-permission
  python scripts/greenlight_mod.py <mod_id> --skip-screenshots --dry-run
"""
from __future__ import annotations

import argparse
import datetime
import json
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import mod_license  # noqa: E402


def run_step(cmd: list[str], label: str) -> None:
    print(f"\n=== [greenlight] {label} ===", flush=True)
    r = subprocess.run(cmd, cwd=ROOT)
    if r.returncode != 0:
        raise SystemExit(f"[greenlight] FAILED ({r.returncode}) during: {label}")


def resolve_renamed_id(mod_id: str) -> str:
    if (ROOT / "mods" / mod_id).is_dir():
        return mod_id
    for p in sorted((ROOT / "mods").glob("*/rekkit-release.json")):
        try:
            d = json.loads(p.read_text(encoding="utf-8"))
            if d.get("original_id") == mod_id and d.get("mod_id"):
                return str(d["mod_id"])
        except ValueError:
            pass
    return mod_id


def capture_screenshots(mod_id: str) -> int:
    qa_dir = ROOT / "tmp" / "qa"
    bin_dir = ""
    bins_file = qa_dir / f"bins_{mod_id}.txt"
    if bins_file.is_file():
        cand = bins_file.read_text(encoding="utf-8", errors="ignore").strip()
        if cand and Path(cand).is_dir():
            bin_dir = cand
    cmd = [sys.executable, str(ROOT / "scripts" / "registry_bundle.py"), "--mod", mod_id, "--ai", "none"]
    if bin_dir:
        cmd.extend(["--bin-dir", bin_dir])
    r = subprocess.run(cmd, cwd=ROOT)
    if r.returncode != 0:
        print(f"[greenlight] WARNING: automatic screenshot capture returned {r.returncode}; keeping existing screenshots if present.", flush=True)
        return 0
    src = ROOT / "target" / "registry" / mod_id / "screenshots"
    dst = ROOT / "mods" / mod_id / "screenshots"
    dst.mkdir(parents=True, exist_ok=True)
    copied = 0
    if src.is_dir():
        for p in sorted(src.iterdir()):
            if p.is_file() and p.suffix.lower() in (".png", ".jpg", ".jpeg") and p.stat().st_size <= 1024 * 1024:
                shutil.copy2(p, dst / p.name)
                copied += 1
    print(f"[greenlight] Saved {copied} fresh screenshot(s) to mods/{mod_id}/screenshots/.", flush=True)
    return copied


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("mod_id", help="Mod folder/ID under mods/ (original or renamed)")
    ap.add_argument("--owner", default="JonathanLStoff", help="GitHub owner for standalone repo")
    ap.add_argument("--theme", default="auto", choices=("auto", "oxidized", "arcane", "grove", "clockwork", "aperture", "hellforge", "parchment", "cyber"), help="Override rd-flow-64 theme (permission-required mods only)")
    ap.add_argument("--skip-retexture", action="store_true", help="Skip rd-flow-64 even on permission-required mods (e.g. if already retextured)")
    ap.add_argument("--skip-screenshots", action="store_true", help="Skip capturing new screenshots (reuse existing mods/<id>/screenshots/)")
    ap.add_argument("--send-permission", action="store_true", help="Send the permission email immediately (permission-required mods only; default drafts only)")
    ap.add_argument("--dry-run", action="store_true", help="Preview greenlight plan without writing, pushing, or emailing")
    args = ap.parse_args()

    mod_id = resolve_renamed_id(args.mod_id)
    mod_dir = ROOT / "mods" / mod_id
    if not mod_dir.is_dir():
        raise SystemExit(f"Mod folder not found: {mod_dir}")

    # 1. Rename if not yet brand_approved
    rel_path = mod_dir / "rekkit-release.json"
    rel = json.loads(rel_path.read_text(encoding="utf-8")) if rel_path.is_file() else {}
    if not rel.get("brand_approved"):
        if args.dry_run:
            print(f"[DRY RUN] Would rename {mod_id} via scripts/rename_mod.py")
        else:
            run_step([sys.executable, str(ROOT / "scripts" / "rename_mod.py"), mod_id], f"Rename {mod_id}")
            mod_id = resolve_renamed_id(mod_id)
            mod_dir = ROOT / "mods" / mod_id
            rel_path = mod_dir / "rekkit-release.json"
            rel = json.loads(rel_path.read_text(encoding="utf-8")) if rel_path.is_file() else {}

    oss = mod_license.is_open_source(mod_id)
    keep = mod_license.keeps_art(mod_id)
    track = f"OPEN-SOURCE ({'upstream' if keep else 'new'} textures, no permission email)" if oss else "PERMISSION-REQUIRED (rd-flow-64 art -> new screenshots -> clean repo -> permission email)"
    print(f"=== [greenlight] {mod_id} :: {track} ===", flush=True)

    # Stamp human_approved = true (Greenlight)
    if args.dry_run:
        print(f"[DRY RUN] Would mark mods/{mod_id}/rekkit-release.json human_approved=true")
    else:
        rel["mod_id"] = mod_id
        rel["human_approved"] = True
        rel["human_approved_at"] = datetime.date.today().isoformat()
        rel_path.write_text(json.dumps(rel, indent=2) + "\n", encoding="utf-8")
        print(f"[greenlight] Stamped human_approved=true on mods/{mod_id}/rekkit-release.json", flush=True)

    # 2. Assets: retexture a mod whose original is not MIT, until Horizon accepts it
    if keep:
        print("[greenlight] The original is MIT or Horizon accepted the mod: keeping its textures.", flush=True)
    elif args.skip_retexture:
        print(f"[greenlight] Skipping rd-flow-64 retexture (--skip-retexture).", flush=True)
    else:
        if args.dry_run:
            print(f"[DRY RUN] Would run rd_flow_retexture.py --mod {mod_id} --size 64 --theme {args.theme} and clean_spec.py")
        else:
            run_step(
                [sys.executable, str(ROOT / "scripts" / "qa" / "rd_flow_retexture.py"), "--mod", mod_id, "--size", "64", "--theme", args.theme],
                f"Generate original 64x64 textures ({args.theme}) for {mod_id}",
            )
            run_step(
                [sys.executable, str(ROOT / "scripts" / "qa" / "clean_spec.py"), "--mod", mod_id],
                f"Strip Java/jar mentions from planning/mods/{mod_id}*.md",
            )

    # 3. Capture new screenshots (with updated assets + new Rust name)
    if args.skip_screenshots:
        print("[greenlight] Skipping screenshot capture (--skip-screenshots).", flush=True)
    elif args.dry_run:
        print(f"[DRY RUN] Would capture fresh screenshots for {mod_id} into mods/{mod_id}/screenshots/")
    else:
        print(f"\n=== [greenlight] Capturing fresh screenshots for {mod_id} ===", flush=True)
        capture_screenshots(mod_id)

    if not args.dry_run:
        run_step([sys.executable, str(ROOT / "scripts" / "final_tests.py"), mod_id, "--after-art"], f"Final tests that need the new art for {mod_id}")

    # 4. Create / update clean standalone GitHub repository and release
    pub_cmd = [sys.executable, str(ROOT / "scripts" / "publish_clean_mod_repo.py"), "--mod", mod_id, "--owner", args.owner]
    if args.dry_run:
        pub_cmd.append("--dry-run")
    run_step(pub_cmd, f"Publish clean standalone repo & .hmod release for {mod_id}")

    # 5. Permission email: ONLY for permission-required mods; NEVER for open-source mods
    if oss:
        print(f"[greenlight] Open-source mod: skipping permission email. Ready for Horizon registry PR!", flush=True)
        return 0

    email_cmd = [sys.executable, str(ROOT / "scripts" / "outreach_email.py"), "--mod", mod_id]
    if args.send_permission and not args.dry_run:
        email_cmd.extend(["--send", "--yes"])
    if args.dry_run:
        print(f"[DRY RUN] Would run: {' '.join(email_cmd)}")
    else:
        run_step(email_cmd, f"{'Send' if args.send_permission else 'Draft'} permission email for {mod_id}")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
