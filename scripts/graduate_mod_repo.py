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


def render_standalone_readme(mod_id: str, meta: dict, repo_url: str, rekkit_slug: str, shots: list[str]) -> str:
    name = str(meta.get("name") or mod_id)
    summary = str(meta.get("summary") or "").strip()
    desc = str(meta.get("description") or "").strip()
    lic = str(meta.get("license") or "MIT")
    body = desc if desc else f"# {name}\n\n{summary}"
    if not body.lstrip().startswith("#"):
        body = f"# {name}\n\n{body}"

    shot_block = ""
    if shots:
        imgs = "\n".join(f"![{Path(s).stem}]({s})" for s in shots[:4])
        shot_block = f"\n## Screenshots\n\n{imgs}\n"

    return (
        body.rstrip()
        + "\n"
        + shot_block
        + "\n## Installing\n\n"
        + f"Install `{mod_id}` from the **Horizon Launcher** Mods browser or download the latest `.hmod` release from "
        + f"[`{rekkit_slug}` releases](https://github.com/{rekkit_slug}/releases/tag/{mod_id}) and place it in `horizon-native-mods/`.\n\n"
        + "## Building from Source\n\n"
        + f"This repository is mounted as a submodule at `mods/{mod_id}` inside [`{rekkit_slug}`](https://github.com/{rekkit_slug}) "
        + "(which provides the shared `rekkit_core`, `rekkit_hooks`, and `horizon` workspace crates):\n\n"
        + "```bash\n"
        + f"git clone --recurse-submodules https://github.com/{rekkit_slug}.git\n"
        + "cd rekkit\n"
        + f"make hooks-cargo MOD={mod_id} ARGS=\"test\"\n"
        + f"python scripts/package_hooks.py {mod_id}\n"
        + "```\n\n"
        + "## License\n\n"
        + f"Distributed under `{lic}`. See [LICENSE](LICENSE).\n"
    )


def copy_mod_tree(mod_dir: Path, dest: Path) -> None:
    """Copy mod files cleanly, skipping build caches and nested .git dirs."""
    skip_dirs = {"target", ".git", "__pycache__", ".mypy_cache"}
    for root_str, dirs, files in os.walk(mod_dir):
        dirs[:] = [d for d in dirs if d not in skip_dirs]
        rel_root = Path(root_str).relative_to(mod_dir)
        for fname in files:
            if fname.endswith((".tmp", ".bak")):
                continue
            src = Path(root_str) / fname
            out = dest / rel_root / fname
            out.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(src, out)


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
    repo_slug = f"{owner}/{mod_id}"
    repo_url = f"https://github.com/{repo_slug}"
    summary = re.sub(r"\s+", " ", str(meta["summary"])).strip()[:200]
    lic = str(meta.get("license") or "MIT")
    version = str(meta.get("version") or "0.1.0")

    print(f"=== Graduating {mod_id} ({meta['name']} {version}, license={lic}) -> {repo_url} ===")
    if dry_run:
        exists = gh_json(["api", f"repos/{repo_slug}"], env) is not None
        print(f"  [DRY RUN] Target repo {repo_slug}: {'exists (would sync)' if exists else 'missing (would create public repo)'}")
        print(f"  [DRY RUN] Would write top-level LICENSE ({lic}), README.md, and standalone_repo in rekkit-release.json")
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

        # Stamp standalone_repo into rekkit-release.json inside child repo
        stamp_p = work / "rekkit-release.json"
        stamp = read_release_stamp(work)
        stamp["standalone_repo"] = repo_url
        stamp_p.write_text(json.dumps(stamp, indent=2) + "\n", encoding="utf-8", newline="\n")

        # Ensure top-level LICENSE exists (Horizon MOD-POLICY checks repo license)
        if (work / "LICENSE.txt").is_file() and not (work / "LICENSE").is_file():
            shutil.copy2(work / "LICENSE.txt", work / "LICENSE")
        elif not (work / "LICENSE").is_file():
            authors = ", ".join(str(a) for a in (meta.get("authors") or ["Rekkit Contributors"]))
            (work / "LICENSE").write_text(
                MIT_TEMPLATE.format(year=datetime.date.today().year, authors=authors),
                encoding="utf-8",
                newline="\n",
            )

        shots = sorted(
            f"screenshots/{p.name}"
            for p in ((work / "screenshots").iterdir() if (work / "screenshots").is_dir() else [])
            if p.is_file() and p.suffix.lower() in (".png", ".jpg", ".jpeg")
        )
        (work / "README.md").write_text(
            render_standalone_readme(mod_id, meta, repo_url, rekkit_slug, shots),
            encoding="utf-8",
            newline="\n",
        )
        (work / ".gitignore").write_text("target/\n*.hmod\n*.minisig\n__pycache__/\n", encoding="utf-8", newline="\n")

        run(["git", "add", "-A"], cwd=work, env=env)
        st = run(["git", "status", "--porcelain"], cwd=work, env=env).stdout.strip()
        if st:
            run(["git", "commit", "-m", f"chore: sync {mod_id} {version} from {rekkit_slug}"], cwd=work, env=env)
            run(["git", "push", "-u", "origin", "main"], cwd=work, env=env)
            print(f"  Pushed {mod_id} {version} to {repo_url}")
        else:
            print(f"  {repo_url} is already up to date.")
        child_sha = run(["git", "rev-parse", "HEAD"], cwd=work, env=env).stdout.strip()

    if not convert_submodule:
        return True

    if f"mods/{mod_id}" in submodule_paths(ROOT):
        print(f"  mods/{mod_id} is already a git submodule in {rekkit_slug}.")
        return True

    # 3. Convert mods/<id> into a git submodule in a clean clone of rekkit and open/merge PR
    if open_pr:
        rekkit_auth = f"https://x-access-token:{tok}@github.com/{rekkit_slug}.git"
        branch = f"chore/graduate-{mod_id}"
        with tempfile.TemporaryDirectory(prefix=f"submod-{mod_id}-") as tmp:
            rwork = Path(tmp) / "rekkit"
            run(["git", "clone", "--depth", "1", rekkit_auth, str(rwork)], cwd=Path(tmp), env=env)
            run(["git", "config", "user.name", owner], cwd=rwork, env=env)
            run(["git", "config", "user.email", f"{owner_id or 0}+{owner}@users.noreply.github.com"], cwd=rwork, env=env)
            run(["git", "checkout", "-B", branch], cwd=rwork, env=env)

            # Remove tracked directory and re-add as submodule pointing at child repo
            run(["git", "rm", "-rf", f"mods/{mod_id}"], cwd=rwork, env=env)
            sub_dir = rwork / "mods" / mod_id
            if sub_dir.exists():
                shutil.rmtree(sub_dir)
            run(["git", "submodule", "add", "-b", "main", f"{repo_url}.git", f"mods/{mod_id}"], cwd=rwork, env=env)
            if child_sha:
                run(["git", "-C", str(sub_dir), "checkout", child_sha], cwd=rwork, env=env)
                run(["git", "add", ".gitmodules", f"mods/{mod_id}"], cwd=rwork, env=env)
            run(["git", "commit", "--no-verify", "-m", f"chore(submodules): graduate {mod_id} to {repo_slug} submodule"], cwd=rwork, env=env)
            run(["git", "push", "--force", "origin", f"HEAD:refs/heads/{branch}"], cwd=rwork, env=env)

        # Open or update PR on rekkit
        pr_title = f"chore: graduate {mod_id} to standalone repo submodule ({repo_slug})"
        pr_body = (
            f"Graduates human-approved mod `{mod_id}` (`{meta['name']} {version}`) to its own standalone repository:\n\n"
            f"- **Standalone repo:** {repo_url}\n"
            f"- **Commit pinned:** `{child_sha[:12]}`\n"
            f"- **License:** `{lic}` (top-level `LICENSE` + `README.md` published)\n"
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
