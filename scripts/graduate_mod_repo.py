#!/usr/bin/env python3
"""Graduate human-verified Rekkit mods into standalone GitHub repos and convert `mods/<id>` into a git submodule.

When a mod has `brand_approved: true` AND `human_approved: true` in `mods/<id>/rekkit-release.json`:
  1. Creates (or updates) public standalone repo `https://github.com/<owner>/<id>` containing:
     - All tracked files from `mods/<id>/`
     - Top-level `LICENSE` (from `mods/<id>/LICENSE.txt`/`LICENSE` or MIT matching `horizon-registry.toml`)
     - Standalone `README.md` generated from `horizon-registry.toml` + screenshots
     - `rekkit-release.json` stamped with `"standalone_repo": "https://github.com/<owner>/<id>"`
  2. Optionally (`--convert-submodule`) replaces `mods/<id>` in Rekkit with a git submodule pointing
     to `https://github.com/<owner>/<id>.git` (either on a branch + PR via `--open-pr`, or locally).

Usage:
  # Preview eligible mods (no writes):
  python scripts/graduate_mod_repo.py --all-eligible --dry-run

  # Graduate one mod (create repo + convert to submodule + open & merge PR):
  python scripts/graduate_mod_repo.py --mod buildrust --convert-submodule --open-pr --auto-merge
"""
from __future__ import annotations

import argparse
import datetime
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

import strip_code_comments

ROOT = Path(__file__).resolve().parents[1]

MIT_TEMPLATE = """MIT License

Copyright (c) {year} {authors}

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


def run(cmd: list[str], cwd: Path, env: dict[str, str], check: bool = True) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, cwd=cwd, env=env, text=True, capture_output=True, encoding="utf-8", errors="replace", check=check)


def gh_json(args: list[str], env: dict[str, str]) -> dict | list | None:
    r = subprocess.run(["gh", *args], capture_output=True, text=True, encoding="utf-8", errors="replace", env=env)
    if r.returncode != 0 or not r.stdout.strip():
        return None
    try:
        return json.loads(r.stdout)
    except ValueError:
        return None


def submodule_paths(repo: Path) -> set[str]:
    gm = repo / ".gitmodules"
    if not gm.is_file():
        return set()
    out: set[str] = set()
    for line in gm.read_text(encoding="utf-8", errors="replace").splitlines():
        m = re.match(r"^\s*path\s*=\s*(.+?)\s*$", line)
        if m:
            out.add(m.group(1).replace("\\", "/").strip("/"))
    return out


def read_release_stamp(mod_dir: Path) -> dict:
    p = mod_dir / "rekkit-release.json"
    if not p.is_file():
        return {}
    try:
        data = json.loads(p.read_text(encoding="utf-8"))
        return data if isinstance(data, dict) else {}
    except ValueError:
        return {}


def is_eligible(mod_id: str, allow_already_submodule: bool = False) -> tuple[bool, str]:
    mod_dir = ROOT / "mods" / mod_id
    if not mod_dir.is_dir():
        return False, "directory missing"
    if not allow_already_submodule and f"mods/{mod_id}" in submodule_paths(ROOT):
        return False, "already a git submodule in .gitmodules"
    stamp = read_release_stamp(mod_dir)
    if not stamp.get("brand_approved"):
        return False, "brand_approved is not true"
    if not stamp.get("human_approved"):
        return False, "human_approved is not true"
    if not (mod_dir / "content" / "horizon-mod.toml").is_file():
        return False, "missing content/horizon-mod.toml"
    return True, "eligible"


def resolve_owner(owner_arg: str, env: dict[str, str]) -> tuple[str, int | None]:
    if owner_arg:
        user = gh_json(["api", f"users/{owner_arg}"], env)
        uid = int(user["id"]) if isinstance(user, dict) and user.get("id") else None
        return owner_arg, uid
    user = gh_json(["api", "user"], env)
    if isinstance(user, dict) and user.get("login"):
        return str(user["login"]).strip(), (int(user["id"]) if user.get("id") else None)
    return "JonathanLStoff", None


def load_registry_meta(mod_dir: Path, mod_id: str) -> dict:
    meta: dict = {}
    reg = mod_dir / "horizon-registry.toml"
    if reg.is_file():
        try:
            meta = tomllib.loads(reg.read_text(encoding="utf-8"))
        except Exception:
            meta = {}
    hm = mod_dir / "content" / "horizon-mod.toml"
    if hm.is_file():
        try:
            hdata = tomllib.loads(hm.read_text(encoding="utf-8"))
            meta.setdefault("name", hdata.get("name", mod_id))
            meta.setdefault("summary", hdata.get("description", f"{mod_id} for Horizon 26.4.1."))
            meta.setdefault("authors", hdata.get("authors", ["Rekkit Contributors"]))
            meta["version"] = str(hdata.get("version", "0.1.0"))
        except Exception:
            pass
    meta.setdefault("name", mod_id)
    meta.setdefault("summary", f"{mod_id} for Horizon 26.4.1.")
    meta.setdefault("authors", ["Rekkit Contributors"])
    meta.setdefault("license", "MIT")
    return meta


KNOWN_ALIASES: dict[str, tuple[str, str, int]] = {
    "jonathan stoff": ("Jonathan Stoff", "JonathanLStoff", 94483749),
    "jonathanlstoff": ("Jonathan Stoff", "JonathanLStoff", 94483749),
    "taylor gratzer": ("Taylor Gratzer", "Nickardson", 1232124),
    "nickardson": ("Taylor Gratzer", "Nickardson", 1232124),
    "ryan shavell": ("Ryan Shavell", "Ornamus", 4063272),
    "ornamus": ("Ryan Shavell", "Ornamus", 4063272),
}


def _lookup_github_user(login: str, env: dict[str, str], cache: dict[str, dict]) -> dict | None:
    key = login.lower()
    if key in cache:
        return cache[key]
    data = gh_json(["api", f"users/{login}"], env)
    if isinstance(data, dict) and data.get("login"):
        entry = {
            "name": str(data.get("name") or data["login"]).strip(),
            "login": str(data["login"]).strip(),
            "id": int(data["id"]) if data.get("id") else 0,
        }
        cache[key] = entry
        return entry
    return None


def collect_mod_contributors(
    mod_id: str,
    mod_dir: Path,
    rekkit_slug: str,
    env: dict[str, str],
) -> tuple[list[dict], list[dict]]:
    """Return (mod_contributors, repo_contributors) as [{name, login, id}] without any personal emails."""
    user_cache: dict[str, dict] = {}
    counts: dict[str, int] = {}
    meta_by_key: dict[str, dict] = {}

    def record(raw_name: str, login: str = "", uid: int = 0) -> None:
        clean = raw_name.strip()
        if not clean or clean.lower() in ("github-actions[bot]", "dependabot[bot]", "rekkit contributors"):
            return
        alias = KNOWN_ALIASES.get(login.lower()) or KNOWN_ALIASES.get(clean.lower())
        if alias:
            name, gh_login, gh_id = alias
            key = gh_login.lower()
            meta_by_key[key] = {"name": name, "login": gh_login, "id": gh_id}
        elif login:
            info = _lookup_github_user(login, env, user_cache)
            key = login.lower()
            meta_by_key[key] = info or {"name": clean, "login": login, "id": uid}
        else:
            key = clean.lower()
            meta_by_key.setdefault(key, {"name": clean, "login": "", "id": 0})
        counts[key] = counts.get(key, 0) + 1

    # 1. Inspect git history for this mod in rekkit (preserves pre-graduation commits) and inside the mod dir
    for repo_path, pathspec in ((ROOT, f"mods/{mod_id}"), (mod_dir, ".")):
        if not (repo_path / ".git").exists():
            continue
        r = run(["git", "log", "--format=%aN", "--", pathspec], cwd=repo_path, env=env, check=False)
        if r.returncode == 0:
            for line in r.stdout.splitlines():
                record(line)

    # 2. Enrich with GitHub commits API for mods/<id> (catches new contributors whose git name isn't in KNOWN_ALIASES)
    commits = gh_json(["api", f"repos/{rekkit_slug}/commits?path=mods/{mod_id}&per_page=100"], env)
    if isinstance(commits, list):
        for c in commits:
            if not isinstance(c, dict):
                continue
            author = c.get("author") or {}
            commit_author = (c.get("commit") or {}).get("author") or {}
            login = str(author.get("login") or "").strip()
            uid = int(author.get("id") or 0) if author.get("id") else 0
            cname = str(commit_author.get("name") or login).strip()
            if login and not login.endswith("[bot]"):
                record(cname, login=login, uid=uid)

    # 3. Also preserve any contributors previously stamped in rekkit-release.json
    prev_stamp = read_release_stamp(mod_dir)
    for item in prev_stamp.get("contributors") or []:
        if isinstance(item, dict) and item.get("name"):
            record(str(item["name"]), login=str(item.get("login") or ""), uid=int(item.get("id") or 0))

    mod_contribs = [meta_by_key[k] for k, _ in sorted(counts.items(), key=lambda kv: (-kv[1], kv[0]))]

    # 4. Collect top-level Rekkit contributors for project-wide credit
    repo_contribs: list[dict] = []
    seen_repo: set[str] = set()
    gh_contribs = gh_json(["api", f"repos/{rekkit_slug}/contributors?per_page=50"], env)
    if isinstance(gh_contribs, list):
        for c in gh_contribs:
            if not isinstance(c, dict) or c.get("type") == "Bot":
                continue
            login = str(c.get("login") or "").strip()
            if not login or login.lower() in seen_repo:
                continue
            seen_repo.add(login.lower())
            alias = KNOWN_ALIASES.get(login.lower())
            if alias:
                repo_contribs.append({"name": alias[0], "login": alias[1], "id": alias[2]})
            else:
                info = _lookup_github_user(login, env, user_cache)
                repo_contribs.append(info or {"name": login, "login": login, "id": int(c.get("id") or 0)})
    if not repo_contribs:
        for name, login, uid in (
            ("Jonathan Stoff", "JonathanLStoff", 94483749),
            ("Taylor Gratzer", "Nickardson", 1232124),
            ("Ryan Shavell", "Ornamus", 4063272),
        ):
            repo_contribs.append({"name": name, "login": login, "id": uid})

    return mod_contribs, repo_contribs


def format_author_entries(mod_contribs: list[dict], existing_authors: list[str] | None = None) -> list[str]:
    """Build deduplicated authors list preserving upstream credits and appending Rekkit Contributors."""
    out: list[str] = []
    seen: set[str] = set()

    def add(label: str) -> None:
        key = label.strip().lower()
        if key and key not in seen:
            seen.add(key)
            out.append(label.strip())

    for c in mod_contribs:
        label = f"{c['name']} (@{c['login']})" if c.get("login") else c["name"]
        add(label)
    for a in (existing_authors or []):
        s = str(a).strip()
        if not s or s.lower() == "rekkit contributors":
            continue
        # Skip plain name if already represented with (@login)
        if any(s.lower() == c["name"].lower() or s.lower() == (c.get("login") or "").lower() for c in mod_contribs):
            continue
        add(s)
    add("Rekkit Contributors")
    return out


def coauthor_trailers(mod_contribs: list[dict], committer_login: str) -> list[str]:
    trailers: list[str] = []
    for c in mod_contribs:
        login = str(c.get("login") or "").strip()
        uid = int(c.get("id") or 0)
        if not login or login.lower() == committer_login.lower():
            continue
        noreply = f"{uid}+{login}@users.noreply.github.com" if uid else f"{login}@users.noreply.github.com"
        trailers.append(f"Co-authored-by: {c['name']} <{noreply}>")
    return trailers


def set_toml_package_fields(path: Path, authors: list[str], repo_url: str | None = None) -> None:
    """Update or insert authors (and optional repository) inside [package] of a Cargo.toml file."""
    if not path.is_file():
        return
    orig_text = path.read_text(encoding="utf-8")
    text = re.sub(r'(?m)^((?:repository|authors)\s*=\s*(?:"[^"]*"|\[[^\]]*\]))(\[)', r"\1\n\n\2", orig_text)
    m_pkg = re.search(r"(?m)^\[package\]\s*$", text)
    if not m_pkg:
        return
    m_next = re.search(r"(?m)^\[", text[m_pkg.end():])
    sec_start = m_pkg.end()
    sec_end = sec_start + m_next.start() if m_next else len(text)
    section = text[sec_start:sec_end]

    authors_line = f"authors = {json.dumps(authors, ensure_ascii=False)}"
    if re.search(r"(?m)^authors\s*=\s*\[.*?\][ \t]*$", section, flags=re.S):
        section = re.sub(r"(?m)^authors\s*=\s*\[.*?\][ \t]*$", authors_line, section, count=1, flags=re.S)
    else:
        section = section.rstrip("\r\n") + f"\n{authors_line}\n\n"

    if repo_url:
        repo_line = f'repository = {json.dumps(repo_url)}'
        if re.search(r"(?m)^repository\s*=\s*\".*?\"[ \t]*$", section):
            section = re.sub(r"(?m)^repository\s*=\s*\".*?\"[ \t]*$", repo_line, section, count=1)
        else:
            section = section.rstrip("\r\n") + f"\n{repo_line}\n\n"

    if not section.endswith("\n"):
        section += "\n"
    if sec_end < len(text) and not section.endswith("\n\n"):
        section += "\n"

    new_text = text[:sec_start] + section + text[sec_end:]
    if new_text != orig_text:
        path.write_text(new_text, encoding="utf-8", newline="\n")


def set_toml_top_authors(path: Path, authors: list[str]) -> None:
    """Update or insert top-level authors = [...] in horizon-mod.toml or horizon-registry.toml."""
    if not path.is_file():
        return
    text = path.read_text(encoding="utf-8")
    m_next = re.search(r"(?m)^\[", text)
    head_end = m_next.start() if m_next else len(text)
    head = text[:head_end]
    authors_line = f"authors = {json.dumps(authors, ensure_ascii=False)}"
    if re.search(r"(?m)^authors\s*=\s*\[.*?\][ \t]*$", head, flags=re.S):
        head = re.sub(r"(?m)^authors\s*=\s*\[.*?\][ \t]*$", authors_line, head, count=1, flags=re.S)
    else:
        head = head.rstrip("\r\n") + f"\n{authors_line}\n\n"
    if head and not head.endswith("\n"):
        head += "\n"
    new_text = head + text[head_end:]
    if new_text != text:
        path.write_text(new_text, encoding="utf-8", newline="\n")


OPEN_SOURCE_UPSTREAMS: dict[str, dict[str, str]] = {
    "buildrust": {
        "orig_name": "BuildCraft 3.2.0",
        "authors": "SpaceToad and BuildCraft contributors",
        "license": "MMPL-1.0.1",
        "url": "https://github.com/BuildCraft/BuildCraft/tree/3.2.0",
        "license_url": "https://github.com/BuildCraft/BuildCraft/blob/3.2.0/buildcraft_resources/LICENSE.txt",
    },
    "extra_rustpipes": {
        "orig_name": "Additional Pipes",
        "authors": "Zeldo, DaStormBringer, tcooc, and Additional Pipes contributors",
        "license": "MMPL-1.0.1",
        "url": "https://github.com/tcooc/AdditionalPipesBC",
        "license_url": "https://github.com/tcooc/AdditionalPipesBC",
    },
    "blood_rust": {
        "orig_name": "Blood Magic",
        "authors": "WayofTime and Blood Magic contributors",
        "license": "CC-BY-4.0",
        "url": "https://github.com/WayofTime/BloodMagic",
        "license_url": "https://github.com/WayofTime/BloodMagic/blob/1.7.10/LICENSE",
    },
    "forustry": {
        "orig_name": "Forestry",
        "authors": "SirSengir, mezz, and Forestry contributors",
        "license": "LGPL-3.0-or-later",
        "url": "https://github.com/ForestryMC/ForestryMC",
        "license_url": "https://github.com/ForestryMC/ForestryMC/blob/mc-1.7.10/LICENSE",
    },
    "rustbm": {
        "orig_name": "ICBM-Classic",
        "authors": "Calclavia, DarkGuardsman, and Built Broken Modding",
        "license": "MIT",
        "url": "https://github.com/BuiltBrokenModding/ICBM-Classic",
        "license_url": "https://github.com/BuiltBrokenModding/ICBM-Classic/blob/development/LICENSE",
    },
    "compact_solrust": {
        "orig_name": "CompactSolars",
        "authors": "cpw and CompactSolars contributors",
        "license": "GPL-3.0-only",
        "url": "https://github.com/cpw/compactsolars",
        "license_url": "https://github.com/cpw/compactsolars/blob/master/LICENSE",
    },
    "compact_rustlars": {
        "orig_name": "CompactSolars",
        "authors": "cpw and CompactSolars contributors",
        "license": "GPL-3.0-only",
        "url": "https://github.com/cpw/compactsolars",
        "license_url": "https://github.com/cpw/compactsolars/blob/master/LICENSE",
    },
    "rust_chests": {
        "orig_name": "IronChests",
        "authors": "cpw and IronChests contributors",
        "license": "GPL-3.0-only",
        "url": "https://github.com/cpw/ironchest",
        "license_url": "https://github.com/cpw/ironchest/blob/master/LICENSE",
    },
    "computerrust": {
        "orig_name": "CC: Tweaked / ComputerCraft",
        "authors": "Dan200, SquidDev, and CC: Tweaked contributors",
        "license": "CCPL",
        "url": "https://github.com/cc-tweaked/CC-Tweaked",
        "license_url": "https://github.com/cc-tweaked/CC-Tweaked/blob/mc-1.20.x/LICENSE",
    },
}


def render_contributors_md(
    mod_id: str,
    name: str,
    rekkit_slug: str,
    mod_contribs: list[dict],
    repo_contribs: list[dict],
    upstream_credits: list[str],
) -> str:
    def bullet(c: dict) -> str:
        if c.get("login"):
            return f"- **{c['name']}** ([@{c['login']}](https://github.com/{c['login']}))"
        return f"- **{c['name']}**"

    lines = [
        f"# Contributors — {name} (`{mod_id}`)",
        "",
        "Thank you to everyone who built, tested, and maintained this mod.",
        "",
        "## Mod Contributors",
        "",
    ]
    lines.extend(bullet(c) for c in (mod_contribs or repo_contribs))
    upstream = OPEN_SOURCE_UPSTREAMS.get(mod_id)
    if upstream or upstream_credits:
        lines.extend(["", "## Upstream / Original Mod Attribution", ""])
        if upstream:
            lines.append(
                f"- **[{upstream['orig_name']}]({upstream['url']})** by {upstream['authors']} "
                f"([{upstream['license']}]({upstream['license_url']}))"
            )
        lines.extend(f"- {u}" for u in upstream_credits if not (upstream and upstream["orig_name"].lower() in u.lower()))
    lines.append("")
    return "\n".join(lines)


PORT_PHRASE_RE = re.compile(
    r"(?im)^[ \t]*(?:Rust|Rekkit)?\s*port\s+(?:of|for)\b.*$"
)


def sanitize_mod_description(desc: str, name: str, summary: str, license_id: str, mod_id: str = "") -> str:
    """Remove 'Rust port of <mod>' boilerplate unless mod is a credited open-source port."""
    if license_id.upper().startswith("MMPL") or mod_id in OPEN_SOURCE_UPSTREAMS:
        return desc.strip()
    lines = [ln for ln in desc.splitlines() if not PORT_PHRASE_RE.match(ln)]
    cleaned = re.sub(r"\n{3,}", "\n\n", "\n".join(lines)).strip()
    if not cleaned or cleaned == f"# {name}":
        return f"# {name}\n\n{summary}".strip()
    return cleaned


def render_standalone_readme(
    mod_id: str,
    meta: dict,
    repo_url: str,
    rekkit_slug: str,
    shots: list[str],
    mod_contribs: list[dict] | None = None,
    repo_contribs: list[dict] | None = None,
) -> str:
    name = str(meta.get("name") or mod_id)
    summary = str(meta.get("summary") or "").strip()
    upstream = OPEN_SOURCE_UPSTREAMS.get(mod_id)
    lic = str(upstream["license"] if upstream else (meta.get("license") or "MIT"))
    desc = sanitize_mod_description(str(meta.get("description") or "").strip(), name, summary, lic, mod_id=mod_id)
    body = desc if desc else f"# {name}\n\n{summary}"
    if not body.lstrip().startswith("#"):
        body = f"# {name}\n\n{body}"

    shot_block = ""
    if shots:
        imgs = "\n".join(f"![{Path(s).stem}]({s})" for s in shots[:4])
        shot_block = f"\n## Screenshots\n\n{imgs}\n"

    upstream_block = ""
    if upstream:
        upstream_block = (
            "\n## Upstream Credit\n\n"
            f"Based on **[{upstream['orig_name']}]({upstream['url']})** by {upstream['authors']}, "
            f"used under [{upstream['license']}]({upstream['license_url']}).\n"
        )

    contribs_list = mod_contribs or repo_contribs or []
    contrib_block = ""
    if contribs_list:
        c_lines = "\n".join(
            f"- **{c['name']}** ([@{c['login']}](https://github.com/{c['login']}))" if c.get("login") else f"- **{c['name']}**"
            for c in contribs_list
        )
        contrib_block = (
            "\n## Contributors\n\n"
            f"{c_lines}\n\n"
            "See [CONTRIBUTORS.md](CONTRIBUTORS.md) for full credits.\n"
        )

    return (
        body.rstrip()
        + "\n"
        + shot_block
        + "\n## Installing\n\n"
        + f"Install `{mod_id}` from the **Horizon Launcher** Mods browser or download the latest `.hmod` release from "
        + f"[Releases]({repo_url}/releases/latest) and place it in `horizon-native-mods/`.\n"
        + upstream_block
        + contrib_block
        + "\n## License\n\n"
        + f"Distributed under `{lic}`. See [LICENSE](LICENSE).\n"
    )


MOD_ONLY_FILES = {
    "Cargo.toml",
    "Cargo.lock",
    "LICENSE",
    "LICENSE.txt",
    "horizon-registry.toml",
    "rekkit-release.json",
}
MOD_ONLY_DIRS = {"src", "content", "screenshots"}


def copy_mod_tree(mod_dir: Path, dest: Path) -> None:
    """Copy ONLY files strictly required for the standalone mod (no tickets, planning, generators, tests, or internal metadata)."""
    skip_dirs = {"target", ".git", "__pycache__", ".mypy_cache"}

    for fname in MOD_ONLY_FILES:
        src = mod_dir / fname
        if src.is_file():
            shutil.copy2(src, dest / fname)

    for dname in MOD_ONLY_DIRS:
        src_dir = mod_dir / dname
        if not src_dir.is_dir():
            continue
        for root_str, dirs, files in os.walk(src_dir):
            dirs[:] = [d for d in dirs if d not in skip_dirs]
            rel_root = Path(root_str).relative_to(mod_dir)
            for fname in files:
                if fname.endswith((".tmp", ".bak")):
                    continue
                out = dest / rel_root / fname
                out.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(Path(root_str) / fname, out)

    hooks_dir = mod_dir / "hooks"
    if hooks_dir.is_dir():
        if (hooks_dir / "Cargo.toml").is_file():
            (dest / "hooks").mkdir(parents=True, exist_ok=True)
            shutil.copy2(hooks_dir / "Cargo.toml", dest / "hooks" / "Cargo.toml")
        hooks_src = hooks_dir / "src"
        if hooks_src.is_dir():
            for root_str, dirs, files in os.walk(hooks_src):
                dirs[:] = [d for d in dirs if d not in skip_dirs]
                rel_root = Path(root_str).relative_to(mod_dir)
                for fname in files:
                    if fname.endswith((".tmp", ".bak")):
                        continue
                    out = dest / rel_root / fname
                    out.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(Path(root_str) / fname, out)

    # Hard rule: zero comments in mod Rust code or Cargo.toml
    strip_code_comments.strip_tree(dest)


def graduate_one(
    mod_id: str,
    owner: str,
    owner_id: int | None,
    rekkit_slug: str,
    convert_submodule: bool,
    open_pr: bool,
    auto_merge: bool,
    dry_run: bool,
    env: dict[str, str],
) -> bool:
    mod_dir = ROOT / "mods" / mod_id
    meta = load_registry_meta(mod_dir, mod_id)
    mod_contribs, repo_contribs = collect_mod_contributors(mod_id, mod_dir, rekkit_slug, env)
    authors_list = format_author_entries(mod_contribs, list(meta.get("authors") or []))
    meta["authors"] = authors_list
    trailers = coauthor_trailers(mod_contribs, owner)
    contrib_mentions = ", ".join(
        f"{c['name']} (@{c['login']})" if c.get("login") else c["name"]
        for c in (mod_contribs or repo_contribs)
    )
    repo_slug = f"{owner}/{mod_id}"
    repo_url = f"https://github.com/{repo_slug}"
    summary = re.sub(r"\s+", " ", str(meta["summary"])).strip()[:200]
    lic = str(meta.get("license") or "MIT")
    version = str(meta.get("version") or "0.1.0")

    print(f"=== Graduating {mod_id} ({meta['name']} {version}, license={lic}) -> {repo_url} ===")
    print(f"  Contributors: {contrib_mentions}")
    if dry_run:
        exists = gh_json(["api", f"repos/{repo_slug}"], env) is not None
        print(f"  [DRY RUN] Target repo {repo_slug}: {'exists (would sync)' if exists else 'missing (would create public repo)'}")
        print(f"  [DRY RUN] Would stamp authors={authors_list} into Cargo.toml, hooks/Cargo.toml, horizon-mod.toml, horizon-registry.toml")
        print(f"  [DRY RUN] Would write top-level LICENSE ({lic}), CONTRIBUTORS.md, README.md, and standalone_repo in rekkit-release.json")
        if convert_submodule:
            print(f"  [DRY RUN] Would replace mods/{mod_id} with git submodule {repo_url}.git"
                  + (" and open/merge PR on " + rekkit_slug if open_pr else ""))
        return True

    tok = env.get("GH_TOKEN", "")
    if not tok:
        print("ERROR: Set HORIZON_MODS_PR_TOKEN or GH_TOKEN to create/push standalone mod repos.", file=sys.stderr)
        return False

    # 1. Ensure target GitHub repository exists
    if gh_json(["api", f"repos/{repo_slug}"], env) is None:
        print(f"  Creating public GitHub repository {repo_slug}...")
        run(["gh", "repo", "create", repo_slug, "--public", "--description", summary], cwd=ROOT, env=env)
    else:
        print(f"  Repository {repo_slug} already exists; syncing latest files...")

    # 2. Populate standalone repo and push to main
    auth_url = f"https://x-access-token:{tok}@github.com/{repo_slug}.git"
    child_sha = ""
    with tempfile.TemporaryDirectory(prefix=f"grad-{mod_id}-") as tmp:
        work = Path(tmp) / mod_id
        cl = run(["git", "clone", "--depth", "1", auth_url, str(work)], cwd=Path(tmp), env=env, check=False)
        if cl.returncode != 0 or not (work / ".git").is_dir():
            work.mkdir(parents=True, exist_ok=True)
            run(["git", "init", "-b", "main"], cwd=work, env=env)
            run(["git", "remote", "add", "origin", auth_url], cwd=work, env=env)
        else:
            # Ensure we are on main even if repo was freshly created empty
            br = run(["git", "rev-parse", "--verify", "HEAD"], cwd=work, env=env, check=False)
            if br.returncode != 0:
                run(["git", "checkout", "-B", "main"], cwd=work, env=env)
            else:
                run(["git", "checkout", "-B", "main"], cwd=work, env=env)

        run(["git", "config", "user.name", owner], cwd=work, env=env)
        run(["git", "config", "user.email", f"{owner_id or 0}+{owner}@users.noreply.github.com"], cwd=work, env=env)

        # Clear existing tracked working files (preserve .git) so deleted files disappear cleanly
        for item in list(work.iterdir()):
            if item.name == ".git":
                continue
            if item.is_dir():
                shutil.rmtree(item)
            else:
                item.unlink()

        copy_mod_tree(mod_dir, work)

        # Stamp standalone_repo + contributors into rekkit-release.json inside child repo
        stamp_p = work / "rekkit-release.json"
        stamp = read_release_stamp(work)
        stamp["standalone_repo"] = repo_url
        if mod_contribs:
            stamp["contributors"] = [
                {"name": c["name"], "login": c.get("login", ""), "id": c.get("id", 0)}
                for c in mod_contribs
            ]
        stamp_p.write_text(json.dumps(stamp, indent=2) + "\n", encoding="utf-8", newline="\n")

        # Update authors and repository in Cargo.toml, hooks/Cargo.toml, horizon-mod.toml, horizon-registry.toml
        set_toml_package_fields(work / "Cargo.toml", authors_list, repo_url=repo_url)
        set_toml_package_fields(work / "hooks" / "Cargo.toml", authors_list, repo_url=repo_url)
        set_toml_top_authors(work / "content" / "horizon-mod.toml", authors_list)
        set_toml_top_authors(work / "horizon-registry.toml", authors_list)
        reg_p = work / "horizon-registry.toml"
        if reg_p.is_file() and not lic.upper().startswith("MMPL"):
            reg_txt = reg_p.read_text(encoding="utf-8")
            new_reg = re.sub(
                r'(?im)^[ \t]*(?:Rust|Rekkit)?\s*port\s+(?:of|for)\b.*\r?\n?',
                f"{summary}\n" if summary else "",
                reg_txt,
            )
            if new_reg != reg_txt:
                reg_p.write_text(new_reg, encoding="utf-8", newline="\n")
        strip_code_comments.strip_tree(work)

        # Ensure top-level LICENSE exists (Horizon MOD-POLICY checks repo license)
        if (work / "LICENSE.txt").is_file() and not (work / "LICENSE").is_file():
            shutil.copy2(work / "LICENSE.txt", work / "LICENSE")
        elif not (work / "LICENSE").is_file():
            authors_str = ", ".join(authors_list)
            (work / "LICENSE").write_text(
                MIT_TEMPLATE.format(year=datetime.date.today().year, authors=authors_str),
                encoding="utf-8",
                newline="\n",
            )

        shots = sorted(
            f"screenshots/{p.name}"
            for p in ((work / "screenshots").iterdir() if (work / "screenshots").is_dir() else [])
            if p.is_file() and p.suffix.lower() in (".png", ".jpg", ".jpeg")
        )
        upstream_credits = [
            a for a in authors_list
            if a.lower() != "rekkit contributors"
            and not any(a.lower().startswith(c["name"].lower()) for c in mod_contribs)
        ]
        (work / "CONTRIBUTORS.md").write_text(
            render_contributors_md(mod_id, str(meta["name"]), rekkit_slug, mod_contribs, repo_contribs, upstream_credits),
            encoding="utf-8",
            newline="\n",
        )
        (work / "README.md").write_text(
            render_standalone_readme(mod_id, meta, repo_url, rekkit_slug, shots, mod_contribs, repo_contribs),
            encoding="utf-8",
            newline="\n",
        )
        (work / ".gitignore").write_text("target/\n*.hmod\n*.minisig\n__pycache__/\n", encoding="utf-8", newline="\n")

        run(["git", "add", "-A"], cwd=work, env=env)
        st = run(["git", "status", "--porcelain"], cwd=work, env=env).stdout.strip()
        if st:
            commit_msg = f"release: {mod_id} {version}"
            if trailers:
                commit_msg += "\n\n" + "\n".join(trailers)
            run(["git", "commit", "-m", commit_msg], cwd=work, env=env)
            run(["git", "push", "-u", "origin", "main"], cwd=work, env=env)
            print(f"  Pushed {mod_id} {version} to {repo_url}")
        else:
            print(f"  {repo_url} is already up to date.")
        child_sha = run(["git", "rev-parse", "HEAD"], cwd=work, env=env).stdout.strip()

    if not convert_submodule:
        return True

    already_submod = f"mods/{mod_id}" in submodule_paths(ROOT)
    if already_submod and not open_pr:
        print(f"  mods/{mod_id} is already a git submodule in {rekkit_slug}.")
        return True

    # 3. Convert mods/<id> into a git submodule (or bump existing submodule pointer) on rekkit via PR
    if open_pr:
        rekkit_auth = f"https://x-access-token:{tok}@github.com/{rekkit_slug}.git"
        branch = f"chore/graduate-{mod_id}"
        with tempfile.TemporaryDirectory(prefix=f"submod-{mod_id}-") as tmp:
            rwork = Path(tmp) / "rekkit"
            run(["git", "clone", "--depth", "1", rekkit_auth, str(rwork)], cwd=Path(tmp), env=env)
            run(["git", "config", "user.name", owner], cwd=rwork, env=env)
            run(["git", "config", "user.email", f"{owner_id or 0}+{owner}@users.noreply.github.com"], cwd=rwork, env=env)
            run(["git", "checkout", "-B", branch], cwd=rwork, env=env)

            if already_submod:
                cur = run(["git", "rev-parse", f"HEAD:mods/{mod_id}"], cwd=rwork, env=env, check=False).stdout.strip()
                if not child_sha or cur == child_sha:
                    print(f"  mods/{mod_id} submodule pointer on {rekkit_slug} is already at {cur[:12]}.")
                    return True
                run(["git", "update-index", "--cacheinfo", f"160000,{child_sha},mods/{mod_id}"], cwd=rwork, env=env)
                sub_commit_msg = f"chore(submodules): sync {mod_id} to {child_sha[:12]} with contributor credits"
            else:
                # Preserve internal Rekkit-only metadata in planning/mod-meta/<id>/ before converting to submodule
                meta_dir = rwork / "planning" / "mod-meta" / mod_id
                preserved_meta = False
                for meta_name in ("asset-map.json", "build-proof.txt"):
                    src_meta = rwork / "mods" / mod_id / meta_name
                    if src_meta.is_file():
                        meta_dir.mkdir(parents=True, exist_ok=True)
                        shutil.copy2(src_meta, meta_dir / meta_name)
                        preserved_meta = True
                # Remove tracked directory and re-add as submodule pointing at child repo
                run(["git", "rm", "-rf", f"mods/{mod_id}"], cwd=rwork, env=env)
                sub_dir = rwork / "mods" / mod_id
                if sub_dir.exists():
                    shutil.rmtree(sub_dir)
                run(["git", "submodule", "add", "-b", "main", f"{repo_url}.git", f"mods/{mod_id}"], cwd=rwork, env=env)
                if child_sha:
                    run(["git", "-C", str(sub_dir), "checkout", child_sha], cwd=rwork, env=env)
                    run(["git", "add", ".gitmodules", f"mods/{mod_id}"], cwd=rwork, env=env)
                if preserved_meta:
                    run(["git", "add", f"planning/mod-meta/{mod_id}"], cwd=rwork, env=env)
                sub_commit_msg = f"chore(submodules): graduate {mod_id} to {repo_slug} submodule"
            if trailers:
                sub_commit_msg += "\n\n" + "\n".join(trailers)
            run(["git", "commit", "--no-verify", "-m", sub_commit_msg], cwd=rwork, env=env)
            run(["git", "push", "--force", "origin", f"HEAD:refs/heads/{branch}"], cwd=rwork, env=env)

        # Open or update PR on rekkit
        pr_title = (
            f"chore: sync {mod_id} submodule ({repo_slug}@{child_sha[:8]})"
            if already_submod
            else f"chore: graduate {mod_id} to standalone repo submodule ({repo_slug})"
        )
        pr_body = (
            f"Graduates human-approved mod `{mod_id}` (`{meta['name']} {version}`) to its own standalone repository:\n\n"
            f"- **Standalone repo:** {repo_url}\n"
            f"- **Commit pinned:** `{child_sha[:12]}`\n"
            f"- **Contributors:** {contrib_mentions}\n"
            f"- **License:** `{lic}` (top-level `LICENSE`, `CONTRIBUTORS.md`, and `README.md` published)\n"
            f"- **Submodule path:** `mods/{mod_id}`\n\n"
            f"`scripts/publish_registry_pr.py` will now point Horizon's `source` link directly to {repo_url}."
        )
        open_prs = gh_json(["api", f"repos/{rekkit_slug}/pulls?state=open&head={owner}:{branch}"], env)
        if isinstance(open_prs, list) and open_prs:
            pr_num = str(open_prs[0]["number"])
            run(["gh", "api", "-X", "PATCH", f"repos/{rekkit_slug}/pulls/{pr_num}", "-f", f"title={pr_title}", "-f", f"body={pr_body}"], cwd=ROOT, env=env)
            print(f"  Updated PR #{pr_num} on {rekkit_slug}")
        else:
            res = run(
                ["gh", "pr", "create", "--repo", rekkit_slug, "--base", "main", "--head", branch, "--title", pr_title, "--body", pr_body],
                cwd=ROOT, env=env,
            )
            url = res.stdout.strip()
            pr_num = url.rstrip("/").split("/")[-1]
            print(f"  Opened PR #{pr_num} on {rekkit_slug}: {url}")

        if auto_merge:
            m = run(["gh", "pr", "merge", pr_num, "--repo", rekkit_slug, "--merge", "--delete-branch"], cwd=ROOT, env=env, check=False)
            if m.returncode == 0:
                print(f"  Merged PR #{pr_num} on {rekkit_slug} -> mods/{mod_id} is now a git submodule!")
            else:
                print(f"  PR #{pr_num} left open (auto-merge returned {m.returncode}): {m.stderr.strip()}")
    else:
        run(["git", "rm", "-rf", f"mods/{mod_id}"], cwd=ROOT, env=env)
        if mod_dir.exists():
            shutil.rmtree(mod_dir)
        run(["git", "submodule", "add", "-b", "main", f"{repo_url}.git", f"mods/{mod_id}"], cwd=ROOT, env=env)
        print(f"  Converted local mods/{mod_id} into git submodule {repo_url}.git (ready to commit).")

    return True


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--mod", default="", help="Specific mod ID under mods/")
    ap.add_argument("--all-eligible", action="store_true", help="Graduate every human_approved mod not yet a submodule")
    ap.add_argument("--sync-existing", action="store_true", help="Also sync mods already converted to submodules")
    ap.add_argument("--owner", default="", help="GitHub owner for new mod repos (default: authenticated gh user)")
    ap.add_argument("--rekkit-repo", default="JonathanLStoff/rekkit", help="Parent Rekkit repo slug")
    ap.add_argument("--convert-submodule", action="store_true", help="Replace mods/<id> in rekkit with a git submodule")
    ap.add_argument("--open-pr", action="store_true", help="Open a PR on rekkit for the submodule conversion")
    ap.add_argument("--auto-merge", action="store_true", help="Auto-merge the graduation PR onto main")
    ap.add_argument("--dry-run", action="store_true", help="Preview actions without creating repos or pushing")
    args = ap.parse_args()

    if not args.mod and not args.all_eligible:
        print("Pass --mod <id> or --all-eligible", file=sys.stderr)
        return 2

    env = dict(os.environ)
    if env.get("HORIZON_MODS_PR_TOKEN"):
        env["GH_TOKEN"] = env["HORIZON_MODS_PR_TOKEN"]

    owner, owner_id = resolve_owner(args.owner, env)

    targets: list[str] = []
    if args.mod:
        ok, why = is_eligible(args.mod.strip(), allow_already_submodule=args.sync_existing)
        if not ok:
            print(f"Skipping {args.mod}: {why}")
            return 0
        targets.append(args.mod.strip())
    else:
        for p in sorted((ROOT / "mods").glob("*/rekkit-release.json")):
            mid = p.parent.name
            ok, _ = is_eligible(mid, allow_already_submodule=args.sync_existing)
            if ok:
                targets.append(mid)

    if not targets:
        print("No newly human-approved mods waiting to graduate.")
        return 0

    all_ok = True
    for mid in targets:
        ok = graduate_one(
            mod_id=mid,
            owner=owner,
            owner_id=owner_id,
            rekkit_slug=args.rekkit_repo,
            convert_submodule=args.convert_submodule,
            open_pr=args.open_pr,
            auto_merge=args.auto_merge,
            dry_run=args.dry_run,
            env=env,
        )
        all_ok = all_ok and ok
    return 0 if all_ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
