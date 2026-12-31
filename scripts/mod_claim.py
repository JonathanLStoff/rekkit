#!/usr/bin/env python3
"""Atomic async mod claiming using lightweight remote Git lease branches (`claims/<mod>`).

Each claim is a single empty-tree orphan commit pushed to `origin` at
`refs/heads/claims/<mod>`. Because Git rejects non-fast-forward creates atomically,
two contributors claiming the same mod simultaneously cannot both succeed.

Claims carry JSON metadata in the commit message (claimer, host, timestamps,
base_sha) and auto-expire after TTL hours (default 24h) if not renewed.
When changes land on `main`, CI calls `release-merged` to clear the claim and
sync the landing commit hash to the public coordination Google Sheet.
"""
from __future__ import annotations

import argparse
import datetime as dt
import functools
import json
import os
import re
import shutil
import socket
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EMPTY_TREE = "4b825dc642cb6eb9a060e54bf8d69288fbee4904"
CLAIM_PREFIX = "refs/heads/claims/"
REMOTE_PREFIX = "refs/rekkit-claims/"


@functools.cache
def gh_auth() -> tuple[str, ...]:
    """Git options that sign in to github.com with the gh login; none when gh is not signed in."""
    try:
        r = subprocess.run(["gh", "auth", "token", "--hostname", "github.com"], capture_output=True)
    except OSError:
        return ()
    if r.returncode != 0:
        return ()
    key = "credential.https://github.com.helper"
    # The empty value drops the machine's other helpers, which can hold a stale login.
    return ("-c", f"{key}=", "-c", f"{key}=!gh auth git-credential")


def git(*args: str, input_text: str | None = None, check: bool = False) -> subprocess.CompletedProcess[str]:
    auth = gh_auth() if args[0] in ("fetch", "push") else ()
    return subprocess.run(
        ["git", *auth, *args],
        cwd=ROOT,
        env={**os.environ, "GIT_TERMINAL_PROMPT": "0"},
        input=input_text,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        check=check,
    )


def utc_now() -> dt.datetime:
    return dt.datetime.now(dt.timezone.utc)


def parse_iso(val: str | None) -> dt.datetime | None:
    if not val:
        return None
    try:
        return dt.datetime.fromisoformat(val.replace("Z", "+00:00"))
    except ValueError:
        return None


KNOWN_GITHUB_USERS: dict[str, str] = {
    "jonathan stoff": "JonathanLStoff",
    "jonathanlstoff": "JonathanLStoff",
    "taylor gratzer": "Nickardson",
    "nickardson": "Nickardson",
    "ryan shavell": "Ornamus",
    "ornamus": "Ornamus",
}


def canonical_handle(raw: str, email: str = "") -> str:
    s = (raw or "").strip()
    if s.lower() in KNOWN_GITHUB_USERS:
        return KNOWN_GITHUB_USERS[s.lower()]
    if email:
        m = re.match(r"^(?:\d+\+)?([^@]+)@users\.noreply\.github\.com$", email.strip(), re.I)
        if m:
            login = m.group(1)
            return KNOWN_GITHUB_USERS.get(login.lower(), login)
    return s


def local_identity() -> dict[str, str]:
    name = git("config", "user.name").stdout.strip() or os.environ.get("USERNAME") or os.environ.get("USER") or "unknown"
    email = git("config", "user.email").stdout.strip() or ""
    gh_user = os.environ.get("GITHUB_ACTOR") or git("config", "github.user").stdout.strip() or ""
    if not gh_user and shutil.which("gh"):
        r = subprocess.run(["gh", "api", "user", "--jq", ".login"], capture_output=True, text=True)
        if r.returncode == 0:
            gh_user = r.stdout.strip()
    handle = canonical_handle(gh_user or name, email=email)
    return {
        "name": name,
        "email": email,
        "github_user": handle or name,
        "host": socket.gethostname(),
    }


def fetch_claims(remote: str = "origin") -> dict[str, dict]:
    """Fetch all remote claims/* refs into local refs/rekkit-claims/* without touching working tree."""
    git("fetch", "--prune", "--no-tags", remote, f"+{CLAIM_PREFIX}*:{REMOTE_PREFIX}*")
    r = git("for-each-ref", "--format=%(refname)%00%(objectname)%00%(contents)%1e", f"{REMOTE_PREFIX}")
    claims: dict[str, dict] = {}
    if r.returncode != 0:
        return claims
    now = utc_now()
    for block in r.stdout.split("\x1e"):
        block = block.strip("\r\n")
        if "\x00" not in block:
            continue
        parts = block.split("\x00", 2)
        if len(parts) < 3:
            continue
        refname, oid, body = parts
        mod_id = refname.removeprefix(REMOTE_PREFIX)
        meta: dict = {}
        try:
            meta = json.loads(body.strip())
        except ValueError:
            meta = {"raw": body.strip()}
        exp = parse_iso(meta.get("expires_at"))
        expired = bool(exp and exp <= now)
        raw_claimer = meta.get("github_user") or meta.get("name") or "unknown"
        claims[mod_id] = {
            "mod": mod_id,
            "oid": oid,
            "claimer": canonical_handle(str(raw_claimer), email=str(meta.get("email") or "")) or "unknown",
            "name": meta.get("name") or "",
            "email": meta.get("email") or "",
            "host": meta.get("host") or "",
            "claimed_at": meta.get("claimed_at") or "",
            "expires_at": meta.get("expires_at") or "",
            "base_sha": meta.get("base_sha") or "",
            "expired": expired,
        }
    return claims


def mod_aliases(mod_id: str) -> set[str]:
    """Return {mod_id} plus its original/Rustified counterpart from planning/mod-names.json."""
    out = {mod_id}
    names_path = ROOT / "planning" / "mod-names.json"
    if names_path.is_file():
        try:
            for orig_id, info in json.loads(names_path.read_text(encoding="utf-8")).items():
                new_id = info.get("id", orig_id)
                if mod_id in (orig_id, new_id):
                    out.update((orig_id, new_id))
        except (OSError, ValueError):
            pass
    return out


def is_same_owner(claim: dict, ident: dict[str, str]) -> bool:
    if claim.get("email") and ident.get("email") and claim["email"].lower() == ident["email"].lower():
        return True
    if claim.get("claimer") and ident.get("github_user") and claim["claimer"].lower() == ident["github_user"].lower():
        return True
    return False


def cmd_list(args: argparse.Namespace) -> int:
    claims = fetch_claims(args.remote)
    ident = local_identity()
    active = {k: v for k, v in claims.items() if not v["expired"]}
    if args.others_only:
        others = sorted(k for k, v in active.items() if not is_same_owner(v, ident))
        if args.json:
            print(json.dumps(others))
        else:
            print(" ".join(others))
        return 0
    if args.json:
        print(json.dumps(claims, indent=2))
        return 0
    if not claims:
        print("No active mod claims.")
        return 0
    print(f"{'Mod':<28} {'Status':<10} {'Claimed By':<20} {'Expires (UTC)'}")
    print("-" * 82)
    for mod_id in sorted(claims):
        c = claims[mod_id]
        st = "EXPIRED" if c["expired"] else "CLAIMED"
        print(f"{mod_id:<28} {st:<10} {c['claimer']:<20} {c['expires_at']}")
    return 0


def claim_tree(remote: str) -> str:
    """Reuse main's existing tree (zero extra Git objects) so GitHub Actions triggers coord-sheet.yml on claims/*."""
    for ref in (f"{remote}/main:", "HEAD:"):
        r = git("rev-parse", "--verify", ref)
        if r.returncode == 0 and r.stdout.strip():
            return r.stdout.strip()
    return EMPTY_TREE


def cmd_claim(args: argparse.Namespace) -> int:
    mod_id = args.mod.strip()
    ident = local_identity()
    claims = fetch_claims(args.remote)
    existing = claims.get(mod_id)
    for alias in mod_aliases(mod_id) - {mod_id}:
        other = claims.get(alias)
        if other and not other["expired"] and not is_same_owner(other, ident) and not args.force:
            print(
                f"LOCKED: {mod_id} (as {alias}) is already claimed by {other['claimer']} until {other['expires_at']}",
                file=sys.stderr,
            )
            return 2
    now = utc_now()
    expires = now + dt.timedelta(hours=args.ttl_hours)
    base_sha = git("rev-parse", "--short", "HEAD").stdout.strip()

    payload = {
        "mod": mod_id,
        "name": ident["name"],
        "email": ident["email"],
        "github_user": ident["github_user"],
        "host": ident["host"],
        "claimed_at": now.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "expires_at": expires.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "base_sha": base_sha,
    }

    commit_res = git("commit-tree", claim_tree(args.remote), input_text=json.dumps(payload, separators=(",", ":")) + "\n")
    if commit_res.returncode != 0:
        print(f"ERROR: git commit-tree failed: {commit_res.stderr.strip()}", file=sys.stderr)
        return 1
    new_oid = commit_res.stdout.strip()
    ref = f"{CLAIM_PREFIX}{mod_id}"

    if existing:
        if not existing["expired"] and not is_same_owner(existing, ident) and not args.force:
            print(
                f"LOCKED: {mod_id} is already claimed by {existing['claimer']} until {existing['expires_at']}",
                file=sys.stderr,
            )
            return 2
        push = git("push", f"--force-with-lease={ref}:{existing['oid']}", args.remote, f"{new_oid}:{ref}")
    else:
        push = git("push", args.remote, f"{new_oid}:{ref}")

    if push.returncode != 0:
        if "[rejected]" in push.stderr or "[remote rejected]" in push.stderr:
            print(f"LOCKED: {mod_id} was claimed by someone else first: {push.stderr.strip()}", file=sys.stderr)
            return 2
        print(f"ERROR: could not push the claim on {mod_id} (try `gh auth login`): {push.stderr.strip()}", file=sys.stderr)
        return 1
    git("update-ref", f"{REMOTE_PREFIX}{mod_id}", new_oid)

    action = "Renewed" if (existing and is_same_owner(existing, ident)) else "Claimed"
    print(f"{action} {mod_id} as {ident['github_user']} (expires {payload['expires_at']})")
    return 0


def cmd_release(args: argparse.Namespace) -> int:
    mod_id = args.mod.strip()
    ident = local_identity()
    claims = fetch_claims(args.remote)
    existing = claims.get(mod_id)
    if not existing:
        print(f"{mod_id} is not claimed.")
        return 0
    if not existing["expired"] and not is_same_owner(existing, ident) and not args.force:
        print(
            f"REFUSED: {mod_id} is claimed by {existing['claimer']}; pass --force to override.",
            file=sys.stderr,
        )
        return 2
    ref = f"{CLAIM_PREFIX}{mod_id}"
    push = git("push", f"--force-with-lease={ref}:{existing['oid']}", args.remote, f":{ref}")
    if push.returncode != 0:
        print(f"ERROR releasing {mod_id}: {push.stderr.strip()}", file=sys.stderr)
        return 1
    git("update-ref", "-d", f"{REMOTE_PREFIX}{mod_id}")
    git("update-ref", "-d", f"refs/remotes/{args.remote}/claims/{mod_id}")
    print(f"Released claim on {mod_id}.")
    return 0


def cmd_release_merged(args: argparse.Namespace) -> int:
    """Release claims for any mod under mods/<id>/ touched in a commit range (used by CI on push to main)."""
    diff_range = f"{args.before}..{args.after}" if args.before and set(args.before) != {"0"} else f"{args.after}^..{args.after}"
    r = git("diff", "--name-only", diff_range)
    if r.returncode != 0:
        r = git("diff-tree", "--no-commit-id", "--name-only", "-r", args.after)
    touched: set[str] = set()
    for line in r.stdout.splitlines():
        parts = Path(line).parts
        if len(parts) >= 2 and parts[0] == "mods":
            touched.add(parts[1])

    names_path = ROOT / "planning" / "mod-names.json"
    aliases: dict[str, set[str]] = {}
    if names_path.is_file():
        for orig_id, info in json.loads(names_path.read_text(encoding="utf-8")).items():
            new_id = info.get("id", orig_id)
            pair = {orig_id, new_id}
            aliases[orig_id] = pair
            aliases[new_id] = pair

    to_release: set[str] = set()
    for m in touched:
        to_release.add(m)
        to_release.update(aliases.get(m, set()))

    claims = fetch_claims(args.remote)
    released = []
    for mod_id, existing in claims.items():
        if mod_id in to_release or (args.prune_expired and existing["expired"]):
            ref = f"{CLAIM_PREFIX}{mod_id}"
            push = git("push", f"--force-with-lease={ref}:{existing['oid']}", args.remote, f":{ref}")
            if push.returncode == 0:
                released.append(mod_id)
                print(f"Released claim: {mod_id}")
    if not released:
        print("No matching or expired claims to release.")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description="Atomic Git-backed mod claim coordinator for Rekkit.")
    ap.add_argument("--remote", default="origin", help="Git remote name (default: origin).")
    sub = ap.add_subparsers(dest="cmd", required=True)

    p_list = sub.add_parser("list", help="List active remote claims.")
    p_list.add_argument("--json", action="store_true")
    p_list.add_argument("--others-only", action="store_true", help="Only print mod IDs claimed by someone else.")
    p_list.set_defaults(fn=cmd_list)

    p_claim = sub.add_parser("claim", help="Atomically claim a mod (or renew your own claim).")
    p_claim.add_argument("mod")
    p_claim.add_argument("--ttl-hours", type=int, default=24)
    p_claim.add_argument("--force", action="store_true")
    p_claim.set_defaults(fn=cmd_claim)

    p_rel = sub.add_parser("release", help="Release an active claim.")
    p_rel.add_argument("mod")
    p_rel.add_argument("--force", action="store_true")
    p_rel.set_defaults(fn=cmd_release)

    p_merged = sub.add_parser("release-merged", help="Release claims for mods landed on main (CI helper).")
    p_merged.add_argument("--before", default="")
    p_merged.add_argument("--after", default="HEAD")
    p_merged.add_argument("--prune-expired", action="store_true")
    p_merged.set_defaults(fn=cmd_release_merged)

    args = ap.parse_args()
    return args.fn(args)


if __name__ == "__main__":
    raise SystemExit(main())
