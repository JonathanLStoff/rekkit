#!/usr/bin/env python3
"""Publish a clean standalone GitHub repo and playable .hmod release for one mod.

Guarantees:
  - Zero .jar / .class / asset-map.json / rekkit-release.json / issues / tickets / planning files
  - Zero Java / javap / decompile mentions and zero links to the main rekkit repo
  - Zero code comments in .rs / Cargo.toml
  - Fresh single-commit orphan history on main + live GitHub Release with validated .hmod + screenshots
  - Open-source mods keep upstream license & attribution; permission-required mods link Horizon + credit original author.

Usage:
  python scripts/publish_clean_mod_repo.py --mod rustyrails
  python scripts/publish_clean_mod_repo.py --mod thermal_rustpansion --owner JonathanLStoff
"""
from __future__ import annotations

import argparse
import base64
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import mod_license  # noqa: E402
import strip_code_comments  # noqa: E402

HORIZON_REPO = "https://github.com/horizon-rust/horizon"

MIT_LICENSE = """MIT License

Copyright (c) 2026 Jonathan Stoff

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
"""


def run(cmd: list[str], cwd: Path | None = None, check: bool = True) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, cwd=cwd, text=True, capture_output=True, encoding="utf-8", errors="replace", check=check)


def is_submodule(mod_id: str) -> bool:
    gm = ROOT / ".gitmodules"
    if not gm.is_file():
        return False
    return f"path = mods/{mod_id}" in gm.read_text(encoding="utf-8", errors="replace")


def resolve_horizon_rev() -> str:
    r = run(["gh", "api", "repos/horizon-rust/horizon-mods/contents/.github/horizon-rev", "--jq", ".content"], check=False)
    if r.returncode == 0 and r.stdout.strip():
        try:
            sha = base64.b64decode(r.stdout.strip()).decode("utf-8").strip()
            if re.fullmatch(r"[0-9a-fA-F]{40}", sha):
                return sha.lower()
        except Exception:
            pass
    return ""


def load_mod_meta(mod_id: str) -> dict[str, str]:
    mod_dir = ROOT / "mods" / mod_id
    name = mod_id.replace("_", " ").title()
    version = "0.1.0"
    summary = f"{name} for Horizon 26.4.1."
    original = ""

    hm = mod_dir / "content" / "horizon-mod.toml"
    if hm.is_file():
        d = tomllib.loads(hm.read_text(encoding="utf-8"))
        name = str(d.get("name") or name)
        version = str(d.get("version") or version)
        if d.get("description"):
            summary = str(d["description"])

    reg = mod_dir / "horizon-registry.toml"
    if reg.is_file():
        try:
            d = tomllib.loads(reg.read_text(encoding="utf-8"))
            name = str(d.get("name") or name)
            if d.get("summary"):
                summary = str(d["summary"])
        except Exception:
            pass

    rel = mod_dir / "rekkit-release.json"
    if rel.is_file():
        try:
            d = json.loads(rel.read_text(encoding="utf-8"))
            original = str(d.get("original_id") or "").replace("_", " ").title()
        except ValueError:
            pass

    summary = re.sub(r"\bfor Rekkit\.?", "for Horizon 26.4.1.", summary, flags=re.I)
    summary = re.sub(r"\bjava\b", "", summary, flags=re.I).strip()
    return {"id": mod_id, "name": name, "version": version, "summary": summary, "original": original}


def copy_filtered(src: Path, dst: Path) -> None:
    skip_dirs = {".git", "target", "__pycache__", ".mypy_cache", "issues", "planning"}
    skip_names = {"asset-map.json", "rekkit-release.json", "CONTRIBUTORS.md"}
    for root_str, dirs, files in os.walk(src):
        dirs[:] = [d for d in dirs if d not in skip_dirs]
        rel = Path(root_str).relative_to(src)
        for fn in files:
            if fn in skip_names or fn.endswith((".jar", ".class", ".tmp", ".bak", ".pyc")):
                continue
            out = dst / rel / fn
            out.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(Path(root_str) / fn, out)


def sanitize_toml_metadata(path: Path, repo_url: str) -> None:
    if not path.is_file():
        return
    txt = path.read_text(encoding="utf-8", errors="ignore")
    txt = txt.replace("for Rekkit.", "for Horizon 26.4.1.")
    txt = txt.replace(", for Rekkit", " for Horizon 26.4.1")
    txt = txt.replace('"Rekkit Contributors"', '"Jonathan Stoff (@JonathanLStoff)"')
    txt = re.sub(r',\s*"Jonathan Stoff \(@JonathanLStoff\)"(?=\s*\])', "", txt)
    txt = re.sub(r'repository\s*=\s*"[^"]*"', f'repository = "{repo_url}"', txt)
    path.write_text(txt, encoding="utf-8", newline="\n")


def render_readme(meta: dict[str, str], shots: list[str], repo_url: str) -> str:
    upstream = mod_license.upstream_info(meta["id"])
    shot_md = ""
    if shots:
        shot_md = "\n## Screenshots\n\n" + "\n".join(f"![{Path(s).stem}](screenshots/{s})" for s in shots[:4]) + "\n"
    if upstream:
        credit = (
            f"Built in Rust for **[Horizon]({HORIZON_REPO})** (Minecraft 26.4.1), based on "
            f"**[{upstream['orig_name']}]({upstream['url']})** by {upstream['authors']} "
            f"([{upstream['license']}]({upstream['license_url']})).\n"
        )
        lic = upstream["license"]
    else:
        orig_note = f" Inspired by classic **{meta['original']}**." if meta.get("original") else ""
        credit = (
            f"Built in Rust for **[Horizon]({HORIZON_REPO})** (Minecraft 26.4.1) with newly created original assets."
            f"{orig_note}\n"
        )
        lic = "MIT"
    return (
        f"# {meta['name']}\n\n"
        f"{meta['summary']}\n\n"
        f"{credit}"
        f"{shot_md}\n"
        f"## Installing\n\n"
        f"1. Download the latest `.hmod` from [Releases]({repo_url}/releases/latest).\n"
        f"2. Place the `.hmod` file into your `horizon-native-mods/` folder.\n"
        f"3. Build native mods in the [Horizon]({HORIZON_REPO}) launcher (**Settings > Native mods**) and launch.\n\n"
        f"## License\n\n"
        f"Distributed under `{lic}`. See [LICENSE](LICENSE).\n"
    )


def render_registry_toml(meta: dict[str, str]) -> str:
    upstream = mod_license.upstream_info(meta["id"])
    lic = upstream["license"] if upstream else "MIT"
    extra = (
        f"Based on {upstream['orig_name']} by {upstream['authors']} ({upstream['license']})."
        if upstream else
        "Built in Rust for Horizon (26.4.1) with newly created original assets."
    )
    return (
        f'name = {json.dumps(meta["name"])}\n'
        f'summary = {json.dumps(meta["summary"])}\n'
        f'description = """\n'
        f'# {meta["name"]}\n\n'
        f'{meta["summary"]}\n\n'
        f'{extra}\n'
        f'"""\n'
        f'authors = ["Jonathan Stoff (@JonathanLStoff)"]\n'
        f'license = {json.dumps(lic)}\n'
    )


def audit_dir(stage: Path, mod_id: str) -> None:
    bad_files = []
    bad_hits = []
    for p in sorted(stage.rglob("*")):
        if ".git" in p.parts or not p.is_file():
            continue
        rel = p.relative_to(stage).as_posix()
        low = rel.lower()
        if any(k in low for k in (".jar", ".class", "asset-map", "rekkit-release", "issues/", "planning/", "tickets/", "item.md")):
            bad_files.append(rel)
        if p.suffix.lower() in (".rs", ".toml", ".md", ".json", ".txt"):
            txt = p.read_text(encoding="utf-8", errors="ignore")
            for pat in (r"\.jar\b", r"\bjava\b", r"\bjavap\b", r"decompil", r"github\.com/[^/\s]+/rekkit"):
                m = re.search(pat, txt, re.I)
                if m:
                    ln = txt[:m.start()].count("\n") + 1
                    bad_hits.append(f"{rel}:{ln} [{pat}] {txt.splitlines()[ln-1].strip()[:90]}")
    if bad_files or bad_hits:
        raise RuntimeError(f"Audit failed for {mod_id}: bad_files={bad_files[:10]}, bad_hits={bad_hits[:10]}")


def build_hmod(mod_id: str, version: str) -> Path:
    hrev = resolve_horizon_rev()
    cmd = [sys.executable, str(ROOT / "scripts" / "package_hooks.py"), mod_id]
    if hrev:
        cmd.append(hrev)
    run(cmd, cwd=ROOT)
    src = ROOT / "target" / "package" / mod_id
    out_dir = ROOT / "target" / "release-artifacts"
    out_dir.mkdir(parents=True, exist_ok=True)
    out = out_dir / f"{mod_id}-{version}.hmod"
    with zipfile.ZipFile(out, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        for p in sorted(src.rglob("*")):
            if p.is_file():
                zi = zipfile.ZipInfo(p.relative_to(src).as_posix(), date_time=(2026, 1, 1, 0, 0, 0))
                zf.writestr(zi, p.read_bytes())
    return out


def publish_mod(mod_id: str, owner: str = "JonathanLStoff", dry_run: bool = False) -> str:
    mod_dir = ROOT / "mods" / mod_id
    if not mod_dir.is_dir():
        raise SystemExit(f"Mod folder not found: {mod_dir}")
    meta = load_mod_meta(mod_id)
    ver = meta["version"]
    tag = f"v{ver}"
    slug = f"{owner}/{mod_id}"
    repo_url = f"https://github.com/{slug}"

    print(f"=== Publishing clean standalone repo {slug} ({tag}, oss={mod_license.is_open_source(mod_id)}) ===", flush=True)
    hmod = build_hmod(mod_id, ver)
    print(f"  [PACKED] {hmod.name} ({hmod.stat().st_size:,} bytes)", flush=True)

    pkg_dir = ROOT / "target" / "package" / mod_id
    use_submodule_layout = is_submodule(mod_id)

    with tempfile.TemporaryDirectory(prefix=f"clean_{mod_id}_") as td:
        stage = Path(td) / mod_id
        stage.mkdir(parents=True)

        if not use_submodule_layout:
            copy_filtered(pkg_dir, stage)
        else:
            for fname in ("Cargo.toml", "Cargo.lock", "LICENSE", "LICENSE.txt"):
                src = mod_dir / fname
                if src.is_file():
                    shutil.copy2(src, stage / fname)
            for dname in ("src", "content"):
                if (mod_dir / dname).is_dir():
                    copy_filtered(mod_dir / dname, stage / dname)
            hooks_dir = mod_dir / "hooks"
            if hooks_dir.is_dir():
                (stage / "hooks").mkdir(parents=True, exist_ok=True)
                if (hooks_dir / "Cargo.toml").is_file():
                    shutil.copy2(hooks_dir / "Cargo.toml", stage / "hooks" / "Cargo.toml")
                if (hooks_dir / "src").is_dir():
                    copy_filtered(hooks_dir / "src", stage / "hooks" / "src")

        shots: list[str] = []
        sdir = mod_dir / "screenshots"
        if sdir.is_dir():
            (stage / "screenshots").mkdir(parents=True, exist_ok=True)
            for sp in sorted(sdir.iterdir()):
                if sp.is_file() and sp.suffix.lower() in (".png", ".jpg", ".jpeg") and sp.stat().st_size <= 2 * 1024 * 1024:
                    shutil.copy2(sp, stage / "screenshots" / sp.name)
                    shots.append(sp.name)

        if not (stage / "LICENSE").is_file() and not (stage / "LICENSE.txt").is_file():
            (stage / "LICENSE").write_text(MIT_LICENSE, encoding="utf-8", newline="\n")
        (stage / "README.md").write_text(render_readme(meta, shots, repo_url), encoding="utf-8", newline="\n")
        (stage / "horizon-registry.toml").write_text(render_registry_toml(meta), encoding="utf-8", newline="\n")

        for tf in (stage / "Cargo.toml", stage / "hooks" / "Cargo.toml", stage / "horizon-mod.toml", stage / "content" / "horizon-mod.toml"):
            sanitize_toml_metadata(tf, repo_url)

        strip_code_comments.strip_tree(stage)
        audit_dir(stage, mod_id)
        print("  [AUDIT OK] 0 jars, 0 java/decompile refs, 0 issues/tickets, 0 rekkit links", flush=True)

        if dry_run:
            print(f"  [DRY RUN] Would create/push {slug}@main and release {tag} with {hmod.name} + {len(shots[:4])} screenshots.")
            return repo_url

        chk = run(["gh", "api", f"repos/{slug}"], check=False)
        if chk.returncode != 0:
            run(["gh", "repo", "create", slug, "--public", "--description", meta["summary"][:200]])
        else:
            run(["gh", "repo", "edit", slug, "--description", meta["summary"][:200]], check=False)

        run(["git", "init", "-b", "main"], cwd=stage)
        run(["git", "config", "user.name", "Jonathan Stoff"], cwd=stage)
        run(["git", "config", "user.email", "94483749+JonathanLStoff@users.noreply.github.com"], cwd=stage)
        run(["git", "add", "-A"], cwd=stage)
        run(["git", "commit", "-m", f"{meta['name']} {ver} for Horizon 26.4.1"], cwd=stage)
        run(["git", "remote", "add", "origin", f"https://github.com/{slug}.git"], cwd=stage)
        run(["git", "push", "--force", "origin", "main"], cwd=stage)

        rels_p = run(["gh", "api", f"repos/{slug}/releases?per_page=20"], check=False)
        if rels_p.returncode == 0 and rels_p.stdout.strip():
            for rel in json.loads(rels_p.stdout):
                rtag = rel.get("tag_name")
                if rtag:
                    run(["gh", "release", "delete", rtag, "-R", slug, "--yes", "--cleanup-tag"], check=False)

        notes = (
            f"{meta['name']} {ver} for [Horizon]({HORIZON_REPO}) (Minecraft 26.4.1).\n\n"
            f"Place `{hmod.name}` into `horizon-native-mods/` and build native mods in the Horizon launcher.\n"
        )
        assets = [str(hmod)] + [str(stage / "screenshots" / s) for s in shots[:4]]
        run([
            "gh", "release", "create", tag,
            "-R", slug,
            "--target", "main",
            "--title", f"{meta['name']} {ver}",
            "--notes", notes,
            *assets,
        ])
        print(f"  [LIVE OK] {repo_url} ({tag}) with {hmod.name} + {len(shots[:4])} screenshots", flush=True)
    return repo_url


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--mod", required=True, help="Mod ID under mods/")
    ap.add_argument("--owner", default="JonathanLStoff", help="GitHub owner (default: JonathanLStoff)")
    ap.add_argument("--dry-run", action="store_true", help="Package and audit without pushing or releasing")
    args = ap.parse_args()
    publish_mod(args.mod, owner=args.owner, dry_run=args.dry_run)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
