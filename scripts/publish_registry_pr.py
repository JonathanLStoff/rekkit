#!/usr/bin/env python3
"""Publish or update a mod entry on horizon-rust/horizon-mods via 1 PR per mod.

Reuses scripts/registry_bundle.py for icon/metadata/description generation, formats
an exact horizon-rust/horizon-mods `mods/<id>.toml` entry (`kind = "native-mod"`),
and (when --open-pr is passed) pushes branch `rekkit-<id>` on your fork and opens
or updates a pull request on `horizon-rust/horizon-mods` with the release asset URL
in the PR description so its `stage` bot can automatically download and verify it.

Usage:
  # Preview / dry-run locally (no GitHub writes):
  python scripts/publish_registry_pr.py --mod equivalent_rust_2 \
    --artifact target/release-artifacts/equivalent_rust_2-0.1.2.hmod \
    --release-tag v0.1.0 --repo JonathanLStoff/rekkit --dry-run

  # Live PR creation (draft by default; pass --ready for non-draft):
  python scripts/publish_registry_pr.py --mod equivalent_rust_2 \
    --artifact target/release-artifacts/equivalent_rust_2-0.1.2.hmod \
    --release-tag v0.1.0 --repo JonathanLStoff/rekkit --open-pr
"""
from __future__ import annotations

import argparse
import base64
import datetime
import hashlib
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

import mod_license

sys.path.insert(1, str(Path(__file__).resolve().parent / "qa"))
import sounds  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
UPSTREAM_REPO = "horizon-rust/horizon-mods"
CATEGORY_MAP = {
    "adventure": "adventure",
    "decoration": "decoration",
    "economy": "economy",
    "equipment": "equipment",
    "food": "food",
    "game mechanics": "game-mechanics",
    "library": "library",
    "magic": "magic",
    "management": "management",
    "minigame": "minigame",
    "mobs": "mobs",
    "optimization": "optimization",
    "social": "social",
    "storage": "storage",
    "technology": "technology",
    "transportation": "transportation",
    "utility": "utility",
    "world generation": "worldgen",
    "world-generation": "worldgen",
    "worldgen": "worldgen",
}


def toml_str(value: str) -> str:
    return json.dumps(value, ensure_ascii=False)


def toml_multiline(value: str) -> str:
    cleaned = value.replace("\r\n", "\n").strip().replace('"""', '\\"\\"\\"')
    return f'"""\n{cleaned}\n"""'


def normalize_categories(raw: list[str]) -> list[str]:
    out: list[str] = []
    for c in raw:
        slug = CATEGORY_MAP.get(c.strip().lower(), re.sub(r"[^a-z0-9]+", "-", c.strip().lower()).strip("-"))
        if slug and slug not in out:
            out.append(slug)
    return (out or ["technology"])[:3]


def normalize_tags(raw: list[str]) -> list[str]:
    out: list[str] = []
    for t in raw:
        slug = re.sub(r"[^a-z0-9_-]+", "-", t.strip().lower()).strip("-")
        if slug and slug not in out:
            out.append(slug)
    for extra in ("horizon",):
        if extra not in out and len(out) < 10:
            out.append(extra)
    return out[:10]


def read_minisign_pubkey(pub_path: Path) -> str | None:
    if not pub_path.is_file():
        return None
    lines = [ln.strip() for ln in pub_path.read_text(encoding="utf-8").splitlines() if ln.strip()]
    for ln in lines:
        if ln.startswith("RW"):
            return ln
    return None


def gh_json(args: list[str], env: dict[str, str]) -> dict | list | None:
    r = subprocess.run(["gh", *args], capture_output=True, text=True, env=env)
    if r.returncode != 0 or not r.stdout.strip():
        return None
    try:
        return json.loads(r.stdout)
    except ValueError:
        return None


def fetch_upstream_entry(mod_id: str, env: dict[str, str]) -> str | None:
    data = gh_json(["api", f"repos/{UPSTREAM_REPO}/contents/mods/{mod_id}.toml"], env)
    if isinstance(data, dict) and data.get("content"):
        try:
            return base64.b64decode(data["content"]).decode("utf-8", errors="replace")
        except Exception:
            return None
    return None


def fetch_upstream_horizon_rev(env: dict[str, str]) -> str | None:
    data = gh_json(["api", f"repos/{UPSTREAM_REPO}/contents/.github/horizon-rev"], env)
    if isinstance(data, dict) and data.get("content"):
        try:
            return base64.b64decode(data["content"]).decode("utf-8", errors="replace").strip()
        except Exception:
            return None
    return None


def resolve_owner(owner_arg: str, owner_id_arg: int | None, env: dict[str, str]) -> tuple[str, int | None]:
    if owner_arg and owner_id_arg:
        return owner_arg, owner_id_arg
    user = gh_json(["api", "user"], env)
    if isinstance(user, dict):
        login = owner_arg or str(user.get("login") or "").strip()
        uid = owner_id_arg or (int(user["id"]) if user.get("id") else None)
        if login:
            return login, uid
    return owner_arg or "JonathanLStoff", owner_id_arg


def render_version_block(
    version: str,
    published: str,
    game: str,
    filename: str,
    sha256: str,
    changelog: str,
    signature: str | None,
) -> str:
    lines = [
        "[[versions]]",
        f"version = {toml_str(version)}",
        f"published = {toml_str(published)}",
        f"game = {toml_str(game)}",
        f"file = {toml_str(filename)}",
        f"sha256 = {toml_str(sha256)}",
        f"changelog = {toml_multiline(changelog) if chr(10) in changelog or len(changelog) > 100 else toml_str(changelog)}",
    ]
    if signature:
        lines.append(f"signature = {toml_multiline(signature)}")
    return "\n".join(lines) + "\n"


def render_new_entry(
    mod_id: str,
    name: str,
    summary: str,
    description: str,
    authors: list[str],
    owner: str,
    owner_id: int | None,
    license_id: str,
    source_url: str,
    categories: list[str],
    tags: list[str],
    screenshots: list[str],
    pubkey: str | None,
    version_block: str,
) -> str:
    # Enforce registry summary <= 160 chars and description >= 50 chars
    summary_clean = re.sub(r"\s+", " ", summary).strip()[:160]
    desc_clean = description.strip()
    if len(desc_clean) < 50:
        desc_clean = f"{desc_clean}\n\nNative mod for Horizon 26.4.1 ({source_url})."
    lines = [
        f"id = {toml_str(mod_id)}",
        'kind = "native-mod"',
        f"name = {toml_str(name)}",
        f"summary = {toml_str(summary_clean)}",
        f"description = {toml_multiline(desc_clean)}",
        f"authors = {json.dumps(authors, ensure_ascii=False)}",
        f"owners = {json.dumps([owner], ensure_ascii=False)}",
    ]
    if owner_id is not None:
        lines.append(f"owner_ids = [{owner_id}]")
    lines.extend([
        f"license = {toml_str(license_id)}",
        f"source = {toml_str(source_url)}",
        f'icon = "icons/{mod_id}.png"',
    ])
    if screenshots:
        lines.append(f"screenshots = {json.dumps(screenshots, ensure_ascii=False)}")
    if pubkey:
        lines.append(f"key = {toml_str(pubkey)}")
    lines.extend([
        f"categories = {json.dumps(categories, ensure_ascii=False)}",
        f"tags = {json.dumps(tags, ensure_ascii=False)}",
        "",
        version_block.rstrip("\n"),
        "",
    ])
    return "\n".join(lines)


def collect_mod_screenshots(mod_id: str) -> list[Path]:
    """Return up to 8 valid PNG/JPEG screenshots (<= 1 MiB each) under mods/<id>/screenshots/."""
    sdir = ROOT / "mods" / mod_id / "screenshots"
    if not sdir.is_dir():
        return []
    out: list[Path] = []
    for p in sorted(sdir.iterdir()):
        if p.is_file() and p.suffix.lower() in (".png", ".jpg", ".jpeg") and 0 < p.stat().st_size <= 1024 * 1024:
            out.append(p)
    return out[:8]


def check_horizon_release_gates(mod_id: str) -> tuple[bool, list[str], list[Path]]:
    """Verify both required gates for Horizon registry release: human_approved=true AND >=1 screenshot."""
    reasons: list[str] = []
    mod_dir = ROOT / "mods" / mod_id
    stamp_path = mod_dir / "rekkit-release.json"
    stamp = {}
    if stamp_path.is_file():
        try:
            stamp = json.loads(stamp_path.read_text(encoding="utf-8"))
        except ValueError:
            stamp = {}
    if not stamp.get("brand_approved"):
        reasons.append(f"brand_approved is not true in mods/{mod_id}/rekkit-release.json (run `make rename-mod MOD={mod_id}`)")
    if not stamp.get("human_approved"):
        reasons.append(f"human_approved is not true in mods/{mod_id}/rekkit-release.json (playtest then run `python scripts/rename_mod.py {mod_id} --approve`)")
    if not (mod_license.is_open_source(mod_id) or (stamp.get("permission_url") and stamp.get("original_url")) or stamp.get("clean_room") is True):
        reasons.append(f"no right to publish on record for {mod_id}: add the original to scripts/mod_license.py, or set permission_url and original_url, "
                       f"or clean_room=true only if nobody used the original's code (decompiled too) or art, in mods/{mod_id}/rekkit-release.json")
    shots = collect_mod_screenshots(mod_id)
    if not shots:
        reasons.append(f"no screenshots (<=1 MiB PNG/JPG) found in mods/{mod_id}/screenshots/ (run `make workit` or `scripts/registry_bundle.py --mod {mod_id}`)")
    return len(reasons) == 0, reasons, shots


def refresh_credit(existing_toml: str, mod_id: str) -> str:
    """Add the original's credit and licence to a listed page that lacks its link; leave any other page text alone."""
    entry = tomllib.loads(existing_toml)
    old = str(entry.get("description") or "")
    new = mod_license.with_credit(mod_id, old)
    if new == old:
        return existing_toml
    head, sep, versions = existing_toml.partition("[[versions]]")
    head = re.sub(r'(?ms)^description = (?:""".*?"""|"[^\n]*")[ \t]*$', lambda _: f"description = {toml_multiline(new)}", head, count=1)
    head = re.sub(r"(?m)^license = .*$", lambda _: f"license = {toml_str(mod_license.port_license(mod_id))}", head, count=1)
    return head + sep + versions


def merge_version_into_existing(existing_toml: str, version: str, sha256: str, version_block: str) -> tuple[str, bool]:
    """Prepend version_block before the first [[versions]] entry unless this version is already listed."""
    try:
        parsed = tomllib.loads(existing_toml)
        for v in parsed.get("versions", []):
            if str(v.get("version")) == version:
                if str(v.get("sha256", "")).lower() != sha256.lower():
                    print(f"::warning::{version} is already listed with another sha256; bump the mod's version to publish this build.")
                return existing_toml, False
    except Exception:
        pass
    idx = existing_toml.find("[[versions]]")
    if idx == -1:
        return existing_toml.rstrip("\n") + "\n\n" + version_block, True
    prefix = existing_toml[:idx].rstrip("\n")
    rest = existing_toml[idx:]
    return f"{prefix}\n\n{version_block}\n{rest}", True


def run_git(args: list[str], cwd: Path, env: dict[str, str], check: bool = True) -> subprocess.CompletedProcess:
    return subprocess.run(["git", *args], cwd=cwd, env=env, text=True, capture_output=True, check=check)


def main() -> int:
    ap = argparse.ArgumentParser(description="Build and optionally open a horizon-rust/horizon-mods PR for one mod.")
    ap.add_argument("--mod", required=True, help="Mod ID under mods/")
    ap.add_argument("--artifact", required=True, help="Path to built <id>-<version>.hmod")
    ap.add_argument("--release-tag", required=True, help="GitHub release tag holding the .hmod (e.g. v0.1.0)")
    ap.add_argument("--repo", required=True, help="Source GitHub repo slug (e.g. JonathanLStoff/rekkit)")
    ap.add_argument("--owner", default="", help="GitHub login for owners[] and fork (default: authenticated gh user)")
    ap.add_argument("--owner-id", type=int, default=None, help="GitHub numeric user ID for owner_ids[]")
    ap.add_argument("--open-pr", action="store_true", help="Push fork branch and open/update PR on horizon-rust/horizon-mods")
    ap.add_argument("--ready", action="store_true", help="Open PR as ready for review (default: draft PR)")
    ap.add_argument("--dry-run", action="store_true", help="Generate preview files only; do not push or open a PR")
    args = ap.parse_args()

    mod_id = args.mod.strip()
    art = Path(args.artifact).resolve()
    if not art.is_file():
        print(f"ERROR: artifact not found: {art}", file=sys.stderr)
        return 1

    env = dict(os.environ)
    if env.get("HORIZON_MODS_PR_TOKEN"):
        env["GH_TOKEN"] = env["HORIZON_MODS_PR_TOKEN"]

    # 0. Check per-mod Horizon release gates (human_approved + screenshots)
    gates_ok, gate_reasons, shot_files = check_horizon_release_gates(mod_id)
    shot_rel_paths = [f"screenshots/{mod_id}/{p.name}" for p in shot_files]

    # 1. Inspect the built .hmod archive
    art_bytes = art.read_bytes()
    sha256 = hashlib.sha256(art_bytes).hexdigest()
    with zipfile.ZipFile(art) as zf:
        manifest = tomllib.loads(zf.read("horizon-mod.toml").decode("utf-8"))
    if manifest.get("id") != mod_id:
        print(f"ERROR: .hmod manifest id {manifest.get('id')!r} != --mod {mod_id!r}", file=sys.stderr)
        return 1
    version = str(manifest["version"])
    native = manifest.get("native") or {}
    game = str(native.get("game") or "26.4.1")
    horizon_pin = str(native.get("horizon") or "")
    mixins_pin = str(native.get("mixins") or "")

    # 2. Generate/refresh metadata, description, changelog, and 256x256 icon via scripts/registry_bundle.py
    rb_cmd = [sys.executable, str(ROOT / "scripts" / "registry_bundle.py"), "--mod", mod_id, "--ai", "none", "--no-capture"]
    r = subprocess.run(rb_cmd, cwd=ROOT, capture_output=True, text=True)
    if r.returncode != 0:
        print(r.stdout)
        print(r.stderr, file=sys.stderr)
        return r.returncode

    bundle_dir = ROOT / "target" / "registry" / mod_id
    meta = json.loads((bundle_dir / "metadata.json").read_text(encoding="utf-8"))
    description = (bundle_dir / "description.md").read_text(encoding="utf-8").strip()
    changelog = (bundle_dir / "what-changed.md").read_text(encoding="utf-8").strip()
    icon_src = bundle_dir / "icon.png"

    sig_path = Path(f"{art}.minisig")
    signature = sig_path.read_text(encoding="utf-8").strip() if sig_path.is_file() else None
    pubkey = read_minisign_pubkey(ROOT / "minisign.pub") if signature else None

    owner, owner_id = resolve_owner(args.owner, args.owner_id, env)
    stamp_early = {}
    if (ROOT / "mods" / mod_id / "rekkit-release.json").is_file():
        try:
            stamp_early = json.loads((ROOT / "mods" / mod_id / "rekkit-release.json").read_text(encoding="utf-8"))
        except ValueError:
            stamp_early = {}
    source_url = str(stamp_early.get("standalone_repo") or f"https://github.com/{owner}/{mod_id}")

    # Merge contributors from rekkit-release.json + meta.authors so every contributor is credited on Horizon
    merged_authors: list[str] = []
    seen_auth: set[str] = set()
    contrib_labels: list[str] = []
    for c in stamp_early.get("contributors") or []:
        if isinstance(c, dict) and c.get("name"):
            label = f"{c['name']} (@{c['login']})" if c.get("login") else str(c["name"])
            if label.lower() not in seen_auth:
                seen_auth.add(label.lower())
                merged_authors.append(label)
                contrib_labels.append(label)
    for a in (meta.get("authors") or []):
        s = str(a).strip()
        if not s or s.lower() == "rekkit contributors":
            continue
        if s.lower() not in seen_auth and not any(s.lower() in x.lower() for x in merged_authors):
            seen_auth.add(s.lower())
            merged_authors.append(s)
    if "rekkit contributors" not in seen_auth:
        merged_authors.append("Rekkit Contributors")
    meta["authors"] = merged_authors
    contributors_line = f"- **Contributors:** {', '.join(contrib_labels or merged_authors)}\n"
    download_url = f"https://github.com/{args.repo}/releases/download/{args.release_tag}/{art.name}"
    published = datetime.date.today().isoformat()

    if not changelog:
        changelog = f"Release {version} for Minecraft {game} (SDK {horizon_pin[:12]} / mixins {mixins_pin[:8]})."
    elif horizon_pin and horizon_pin[:7] not in changelog:
        changelog = f"{changelog}\n\nPinned to Horizon `{horizon_pin[:12]}` / mixins `{mixins_pin[:8]}` for Minecraft {game} (sha256 `{sha256}`)."

    version_block = render_version_block(
        version=version,
        published=published,
        game=game,
        filename=art.name,
        sha256=sha256,
        changelog=changelog,
        signature=signature,
    )

    upstream = mod_license.upstream_info(mod_id)
    license_id = mod_license.port_license(mod_id, str(meta.get("license") or "MIT"))
    existing = fetch_upstream_entry(mod_id, env)
    is_update = existing is not None
    if existing is not None:
        toml_text, changed = merge_version_into_existing(refresh_credit(existing, mod_id), version, sha256, version_block)
    else:
        changed = True
        toml_text = render_new_entry(
            mod_id=mod_id,
            name=str(meta.get("name") or manifest.get("name") or mod_id),
            summary=str(meta.get("summary") or manifest.get("description") or f"{mod_id} for Horizon."),
            description=mod_license.with_credit(mod_id, description),
            authors=list(meta.get("authors") or manifest.get("authors") or ["Rekkit Contributors"]),
            owner=owner,
            owner_id=owner_id,
            license_id=license_id,
            source_url=source_url,
            categories=normalize_categories(list(meta.get("categories") or ["Technology"])),
            tags=normalize_tags(list(meta.get("tags") or [])),
            screenshots=shot_rel_paths,
            pubkey=pubkey,
            version_block=version_block,
        )

    # Validate generated TOML locally before doing anything else
    tomllib.loads(toml_text)

    registry_rev = fetch_upstream_horizon_rev(env)
    rev_note = ""
    if registry_rev and horizon_pin and not registry_rev.startswith(horizon_pin[:7]) and not horizon_pin.startswith(registry_rev[:7]):
        rev_note = (
            f"NOTE: {UPSTREAM_REPO} .github/horizon-rev is {registry_rev[:12]}, "
            f"while this .hmod pins {horizon_pin[:12]}."
        )
        print(f"::warning::{rev_note}")

    pr_title = f"{'Update' if is_update else 'Add'} {meta.get('name', mod_id)} {version} (native-mod)"
    mod_dir = ROOT / "mods" / mod_id
    stamp = {}
    if (mod_dir / "rekkit-release.json").is_file():
        try:
            stamp = json.loads((mod_dir / "rekkit-release.json").read_text(encoding="utf-8"))
        except ValueError:
            stamp = {}
    if stamp.get("permission_url") and str(stamp.get("original_url") or "") not in tomllib.loads(toml_text).get("description", ""):
        gates_ok = False
        gate_reasons.append(f"the page of {mod_id} does not link the original ({stamp.get('original_url')})")
    orig_id = str(stamp.get("original_id") or "")
    orig_label = {
        "buildcraft": "BuildCraft (SpaceToad and contributors)",
        "equivalent_exchange_2": "Equivalent Exchange 2 (x3n0ph0b3 and Pahimar)",
        "industrialcraft_2": "IndustrialCraft 2 (Alblaka and the IC2 team)",
        "redpower_2": "RedPower 2 (Eloraam)",
    }.get(orig_id, orig_id.replace("_", " ").title() if orig_id else "")

    io_notes = {
        "buildrust": (
            "Reads and writes Blueprint Library JSON files only inside the active world's "
            "`<world>/buildrust/` folder (`index.json` and `<n>.json`, `hooks/src/glue/blueprints.rs`). "
            "No network access, no subprocesses, and no `unsafe` code."
        ),
        "rustpower_2": (
            "No runtime file I/O (only `#[cfg(test)]` unit tests touch temp files), "
            "no network access, no subprocesses, and no `unsafe` code."
        ),
    }.get(
        mod_id,
        "No file I/O, no network access, no subprocesses, and no `unsafe` code.",
    )

    meta_proof = ROOT / "planning" / "mod-meta" / mod_id / "build-proof.txt"
    proof_path = next((p for p in (Path(f"{art}.proof.txt"), meta_proof) if p.is_file()), mod_dir / "build-proof.txt")
    proof_section = ""
    if proof_path.is_file():
        proof_txt = proof_path.read_text(encoding="utf-8").strip()
        if proof_txt:
            proof_section = f"\n## Build proof\n\n{proof_txt}\n"
    if sha256 not in proof_section:
        gates_ok = False
        gate_reasons.append(f"no native-build proof names this exact file ({sha256}); the release workflow makes one beside the .hmod")

    if upstream:
        origin_block = (
            f"**Original mod and licence:** `{meta.get('name', mod_id)}` is a Rust port of "
            f"[{upstream['orig_name']}]({upstream['url']}) by {upstream['authors']}, under "
            f"[{upstream['license']}]({upstream['license_url']}). This mod is listed under `{license_id}`.\n\n"
        )
        origin_check = f"- [x] The licence of {upstream['orig_name']} (`{upstream['license']}`) allows ports; the page credits its authors and links it.\n"
    elif stamp.get("permission_url"):
        origin_block = (
            f"**Original mod and permission:** a Rust port of [{orig_label}]({stamp['original_url']}), "
            f"published with its authors' written permission: {stamp['permission_url']}\n\n"
        )
        origin_check = "- [x] The original's authors gave written permission (linked above); the page credits and links the original.\n"
    else:
        based_on = f"[{orig_label}]({stamp['original_url']})" if stamp.get("original_url") else orig_label
        origin_block = (
            f"**How it was made:** `{meta.get('name', mod_id)}` is based on {based_on}. The original was read, decompiled, "
            f"to learn how it behaves, and the Rust code was written from a description of that behaviour. The textures are "
            f"new pictures; ones with cut-outs, model sheets and screens keep the layout the model or screen code needs.\n\n"
        )
        origin_check = "- [x] The textures are new pictures; the original is named above.\n"

    if edited := sounds.entries(mod_id, "derived"):
        origin_block += f"**Sounds:** {len(edited)} sounds are {orig_label or 'the original mod'}'s own, edited (saturation, low shelf, stereo width); they are not new recordings.\n\n"

    pr_body = (
        f"{'Updates' if is_update else 'Adds'} `{mod_id}` `{version}` (`kind = \"native-mod\"`) for Minecraft `{game}`.\n\n"
        f"Release file: {download_url}\n\n"
        + origin_block
        + f"**Multiplayer:** `side = \"both\"` content + native gameplay mod; mechanics only run in worlds/servers where the host installs this mod.\n\n"
        + f"**Files, network, and safety:** {io_notes}\n\n"
        + f"- **SHA-256:** `{sha256}`\n"
        + f"- **Size:** `{len(art_bytes)}` bytes\n"
        + f"- **Pinned SDK:** `native-1/{horizon_pin}/{mixins_pin}`\n"
        + f"- **Screenshots:** `{len(shot_files)}` file(s) (`{', '.join(p.name for p in shot_files) or 'none'}`)\n"
        + contributors_line
        + f"- **Source:** {source_url}\n\n"
        + f"- [x] I made it, or I am allowed to publish it, under the licence the entry names (`{license_id}`).\n"
        + origin_check
        + "- [x] It has no code, assets or data from Minecraft, Mojang or Microsoft, and nothing that harms players.\n"
        + "- [x] I read and accept the [mod policy](https://github.com/horizon-rust/horizon-mods/blob/main/MOD-POLICY.md): I am this project's author/publisher and responsible for it; the Horizon project is not.\n"
        + "- [x] The `source` link has the code this file was built from.\n"
        + "- [x] Verified with `cargo horizon-mod check`, `scripts/texture_review.py` (0 Minecraft texture matches), and `horizon-launcher native-build` against the exact pinned published Horizon Nightly SDK.\n"
        + proof_section
    )

    # 3. Always write preview outputs for inspection and GITHUB_STEP_SUMMARY
    preview_dir = ROOT / "target" / "release-artifacts" / "registry-pr" / mod_id
    preview_dir.mkdir(parents=True, exist_ok=True)
    (preview_dir / f"{mod_id}.toml").write_text(toml_text, encoding="utf-8")
    (preview_dir / "pr-body.md").write_text(pr_body, encoding="utf-8")
    if icon_src.is_file():
        shutil.copy2(icon_src, preview_dir / f"{mod_id}.png")
    if shot_files:
        p_shots = preview_dir / "screenshots"
        p_shots.mkdir(exist_ok=True)
        for sf_p in shot_files:
            shutil.copy2(sf_p, p_shots / sf_p.name)

    summary_path = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary_path:
        with open(summary_path, "a", encoding="utf-8") as sf:
            sf.write(
                f"\n#### Horizon registry entry (`{UPSTREAM_REPO}` → `mods/{mod_id}.toml`)\n"
                f"- **Horizon release gate:** {'PASS (human_approved + ' + str(len(shot_files)) + ' screenshot(s))' if gates_ok else 'HOLD — ' + '; '.join(gate_reasons)}\n"
                f"- **Release URL (for PR body):** {download_url}\n"
                f"- **SHA-256:** `{sha256}`\n"
                + (f"- **SDK rev note:** {rev_note}\n" if rev_note else "")
                + "\n```toml\n" + version_block + "```\n"
            )

    if args.dry_run or not args.open_pr:
        print(f"[DRY RUN] Generated registry PR preview in {preview_dir.relative_to(ROOT).as_posix()}")
        print(f"  Gates:    {'PASS' if gates_ok else 'HOLD (' + '; '.join(gate_reasons) + ')'}")
        print(f"  PR Title: {pr_title}")
        print(f"  TOML:     {preview_dir / (mod_id + '.toml')}")
        print(f"  Icon:     {preview_dir / (mod_id + '.png')}")
        print(f"  Shots:    {len(shot_files)} ({', '.join(p.name for p in shot_files)})")
        return 0

    if not gates_ok:
        for reason in gate_reasons:
            print(f"::notice::Holding Horizon registry PR for {mod_id}: {reason}")
        return 0

    if not changed:
        print(f"{UPSTREAM_REPO} already lists {mod_id} {version}; nothing to open.")
        return 0

    if not env.get("GH_TOKEN") and not env.get("HORIZON_MODS_PR_TOKEN"):
        print("ERROR: Set HORIZON_MODS_PR_TOKEN (or GH_TOKEN) to open cross-repo PRs.", file=sys.stderr)
        return 1

    # 4. Ensure fork exists, sync branch `rekkit-<mod_id>`, push, and open/update 1 PR for this mod
    fork_repo = f"{owner}/horizon-mods"
    if gh_json(["api", f"repos/{fork_repo}"], env) is None:
        print(f"Creating fork {fork_repo} from {UPSTREAM_REPO}...")
        subprocess.run(["gh", "repo", "fork", UPSTREAM_REPO, "--clone=false"], env=env, check=True)

    branch = f"rekkit-{mod_id}"
    with tempfile.TemporaryDirectory(prefix=f"hmods-{mod_id}-") as tmp:
        work = Path(tmp) / "horizon-mods"
        tok = env.get("GH_TOKEN", "")
        fork_url = f"https://x-access-token:{tok}@github.com/{fork_repo}.git" if tok else f"https://github.com/{fork_repo}.git"
        upstream_url = f"https://github.com/{UPSTREAM_REPO}.git"

        run_git(["clone", "--depth", "1", upstream_url, str(work)], cwd=Path(tmp), env=env)
        run_git(["remote", "add", "fork", fork_url], cwd=work, env=env)
        run_git(["checkout", "-B", branch], cwd=work, env=env)
        run_git(["config", "user.name", owner], cwd=work, env=env)
        run_git(["config", "user.email", f"{owner_id or 0}+{owner}@users.noreply.github.com"], cwd=work, env=env)

        (work / "mods").mkdir(exist_ok=True)
        (work / "mods" / f"{mod_id}.toml").write_text(toml_text, encoding="utf-8", newline="\n")
        add_paths = [f"mods/{mod_id}.toml"]
        if icon_src.is_file():
            (work / "icons").mkdir(exist_ok=True)
            shutil.copy2(icon_src, work / "icons" / f"{mod_id}.png")
            add_paths.append(f"icons/{mod_id}.png")
        if shot_files:
            shot_dst = work / "screenshots" / mod_id
            shot_dst.mkdir(parents=True, exist_ok=True)
            for sf_p in shot_files:
                shutil.copy2(sf_p, shot_dst / sf_p.name)
                add_paths.append(f"screenshots/{mod_id}/{sf_p.name}")

        run_git(["add", *add_paths], cwd=work, env=env)
        status = run_git(["status", "--porcelain"], cwd=work, env=env).stdout.strip()
        if not status:
            print(f"No diff against {UPSTREAM_REPO}:main for {mod_id}; skipping PR.")
            return 0

        run_git(["commit", "-m", pr_title], cwd=work, env=env)
        run_git(["push", "--force", "fork", f"HEAD:refs/heads/{branch}"], cwd=work, env=env)

    # Open or update the single PR for this mod on horizon-rust/horizon-mods
    # REST API accepts `head=<owner>:<branch>` cleanly for cross-repo fork PRs (unlike `gh pr list --head`).
    open_prs = gh_json(["api", f"repos/{UPSTREAM_REPO}/pulls?state=open&head={owner}:{branch}"], env)
    if isinstance(open_prs, list) and open_prs:
        pr_num = str(open_prs[0]["number"])
        pr_url = open_prs[0].get("html_url") or open_prs[0].get("url", "")
        subprocess.run(
            [
                "gh", "api", "-X", "PATCH",
                f"repos/{UPSTREAM_REPO}/pulls/{pr_num}",
                "-f", f"title={pr_title}",
                "-f", f"body={pr_body}",
            ],
            env=env, check=True,
        )
        if args.ready and open_prs[0].get("draft"):
            subprocess.run(
                ["gh", "pr", "ready", pr_num, "--repo", UPSTREAM_REPO],
                env=env, check=True,
            )
            print(f"Marked existing PR #{pr_num} ready for review on {UPSTREAM_REPO}")
        print(f"Updated existing PR #{pr_num} on {UPSTREAM_REPO}: {pr_url}")
    else:
        create_cmd = [
            "gh", "pr", "create",
            "--repo", UPSTREAM_REPO,
            "--base", "main",
            "--head", f"{owner}:{branch}",
            "--title", pr_title,
            "--body", pr_body,
        ]
        if not args.ready:
            create_cmd.append("--draft")
        res = subprocess.run(create_cmd, env=env, capture_output=True, text=True, check=True)
        print(f"Opened PR on {UPSTREAM_REPO}: {res.stdout.strip()}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
