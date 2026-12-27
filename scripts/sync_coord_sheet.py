#!/usr/bin/env python3
"""Build the Rekkit Mod Coordination table (claims + main commit hashes + progress)
and optionally push it to a public Google Sheet via the Sheets API v4.

Reads:
  - planning/mod-names.json
  - remote git `claims/<mod>` lease branches (via scripts/mod_claim.py)
  - git log on `main` for each mod's latest landing commit hash
  - release_plan.py progress checks (planning, code, parity, assets, done)

In CI, set secret `GOOGLE_SERVICE_ACCOUNT_JSON` (full service account JSON) and
repo variable `COORD_SHEET_ID` (Google Sheet ID) to auto-update the public sheet.
Uses Python stdlib + `openssl` for RS256 JWT signing (zero pip installs required).
"""
from __future__ import annotations

import argparse
import base64
import csv
import datetime as dt
import json
import os
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import mod_claim as mc
import release_plan as rp

NAMES_PATH = ROOT / "planning" / "mod-names.json"
MODS_ROOT = ROOT / "mods"
PLAN_ROOT = ROOT / "planning" / "mods"
COMPLETED_PATH = ROOT / "tmp" / "qa" / "swarm-completed.txt"

HEADERS = [
    "Mod",
    "Mod ID",
    "Status",
    "Claimed By",
    "Claimed At (UTC)",
    "Expires At (UTC)",
    "Last Main Commit",
    "Commit Date",
    "Planning",
    "Code",
    "Parity",
    "Assets",
    "Done",
    "Commit Link",
]


def git_last_commit(paths: list[str]) -> tuple[str, str]:
    existing = [p for p in paths if (ROOT / p).exists()]
    if not existing:
        return "", ""
    r = subprocess.run(
        ["git", "log", "-n", "1", "--format=%h|%cs", "--", *existing],
        cwd=ROOT,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    if r.returncode != 0 or "|" not in r.stdout.strip():
        return "", ""
    sha, date = r.stdout.strip().split("|", 1)
    return sha, date


def build_rows(repo_slug: str, remote: str, skip_fetch: bool = False) -> list[list[str]]:
    names = json.loads(NAMES_PATH.read_text(encoding="utf-8"))
    claims = {} if skip_fetch else mc.fetch_claims(remote)
    completed: set[str] = set()
    if COMPLETED_PATH.is_file():
        for ln in COMPLETED_PATH.read_text(encoding="utf-8", errors="replace").splitlines():
            tok = ln.strip().split()[0] if ln.strip() else ""
            if tok and not tok.startswith("#"):
                completed.add(tok)

    rows: list[list[str]] = [HEADERS]
    for orig_id, info in names.items():
        if info.get("planned_for_later"):
            continue
        disp = info["display_name"]
        new_id = info["id"]
        mod_dir = (
            MODS_ROOT / new_id if (MODS_ROOT / new_id).is_dir()
            else (MODS_ROOT / orig_id if (MODS_ROOT / orig_id).is_dir() else None)
        )
        planned = (PLAN_ROOT / f"{new_id}.md").is_file() or (PLAN_ROOT / f"{orig_id}.md").is_file()
        code_done = bool(mod_dir and (mod_dir / "hooks" / "Cargo.toml").is_file() and (mod_dir / "src").is_dir())
        parity = bool(mod_dir and (mod_dir.name in completed or orig_id in completed or new_id in completed))
        assets_done = bool(mod_dir and (mod_dir / "content" / "assets").is_dir() and len(rp.original_assets(mod_dir)) == 0)
        done = bool(mod_dir and rp.brand_approved(mod_dir) and assets_done and parity)

        claim = claims.get(new_id) or claims.get(orig_id)
        if claim and claim.get("expired"):
            claim = None

        sha, cdate = git_last_commit([f"mods/{new_id}", f"mods/{orig_id}"])
        commit_url = f"https://github.com/{repo_slug}/commit/{sha}" if sha else ""

        if done:
            status = "Done"
        elif claim:
            status = "Claimed"
        elif code_done or planned:
            status = "Available (WIP)"
        else:
            status = "Available"

        rows.append([
            disp,
            new_id,
            status,
            claim["claimer"] if claim else "",
            claim["claimed_at"] if claim else "",
            claim["expires_at"] if claim else "",
            sha,
            cdate,
            "Yes" if planned else "No",
            "Yes" if code_done else "No",
            "Yes" if parity else "No",
            "Yes" if assets_done else "No",
            "Yes" if done else "No",
            commit_url,
        ])
    return rows


def b64url(data: bytes) -> str:
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode("ascii")


def mint_access_token(sa: dict) -> str:
    now = int(time.time())
    header = b64url(json.dumps({"alg": "RS256", "typ": "JWT"}, separators=(",", ":")).encode())
    payload = b64url(json.dumps({
        "iss": sa["client_email"],
        "scope": "https://www.googleapis.com/auth/spreadsheets",
        "aud": sa.get("token_uri", "https://oauth2.googleapis.com/token"),
        "iat": now,
        "exp": now + 3600,
    }, separators=(",", ":")).encode())
    signing_input = f"{header}.{payload}".encode("ascii")

    with tempfile.NamedTemporaryFile("w", delete=False, encoding="utf-8") as kf:
        kf.write(sa["private_key"])
        key_path = kf.name
    try:
        sig = subprocess.run(
            ["openssl", "dgst", "-sha256", "-sign", key_path],
            input=signing_input,
            capture_output=True,
            check=True,
        ).stdout
    finally:
        try:
            os.unlink(key_path)
        except OSError:
            pass

    assertion = f"{header}.{payload}.{b64url(sig)}"
    body = urllib.parse.urlencode({
        "grant_type": "urn:ietf:params:oauth:grant-type:jwt-bearer",
        "assertion": assertion,
    }).encode("ascii")
    req = urllib.request.Request(
        sa.get("token_uri", "https://oauth2.googleapis.com/token"),
        data=body,
        headers={"Content-Type": "application/x-www-form-urlencoded"},
    )
    with urllib.request.urlopen(req, timeout=20) as resp:
        return json.loads(resp.read().decode("utf-8"))["access_token"]


def push_to_sheet(sheet_id: str, tab_name: str, rows: list[list[str]], sa_json: str) -> None:
    sa = json.loads(sa_json)
    token = mint_access_token(sa)
    auth = {"Authorization": f"Bearer {token}", "Content-Type": "application/json"}
    enc_tab = urllib.parse.quote(tab_name, safe="")

    clear_req = urllib.request.Request(
        f"https://sheets.googleapis.com/v4/spreadsheets/{sheet_id}/values/{enc_tab}!A1:Z500:clear",
        data=b"{}",
        headers=auth,
        method="POST",
    )
    with urllib.request.urlopen(clear_req, timeout=20) as resp:
        resp.read()

    stamp = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%d %H:%M UTC")
    values = [
        [f"Rekkit Mod Coordination Board (auto-synced {stamp} — claim via `make claim MOD=<id>` or `workit`)"],
        *rows,
    ]
    put_url = f"https://sheets.googleapis.com/v4/spreadsheets/{sheet_id}/values/{enc_tab}!A1?valueInputOption=USER_ENTERED"
    put_req = urllib.request.Request(
        put_url,
        data=json.dumps({"values": values}).encode("utf-8"),
        headers=auth,
        method="PUT",
    )
    with urllib.request.urlopen(put_req, timeout=20) as resp:
        res = json.loads(resp.read().decode("utf-8"))
        print(f"Synced {res.get('updatedRows', len(values))} rows to Google Sheet {sheet_id} ({tab_name}).")


def push_to_webhook(webhook_url: str, token: str, tab_name: str, rows: list[list[str]]) -> None:
    stamp = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%d %H:%M UTC")
    ncols = len(rows[0]) if rows else 1
    banner = [f"Rekkit Mod Coordination Board (auto-synced {stamp} — claim via `make claim MOD=<id>` or `workit`)"] + [""] * (ncols - 1)
    payload = json.dumps({"token": token, "tab": tab_name, "values": [banner, *rows]}).encode("utf-8")
    req = urllib.request.Request(webhook_url, data=payload, headers={"Content-Type": "application/json"}, method="POST")
    with urllib.request.urlopen(req, timeout=30) as resp:
        body = resp.read().decode("utf-8", errors="replace").strip()
        print(f"Synced {len(rows) + 1} rows via Apps Script webhook ({body[:120]}).")


def main() -> int:
    ap = argparse.ArgumentParser(description="Export or sync the Rekkit mod coordination sheet.")
    ap.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", "JonathanLStoff/rekkit"))
    ap.add_argument("--remote", default="origin")
    ap.add_argument("--skip-fetch", action="store_true")
    ap.add_argument("--csv-out", type=Path, help="Write CSV snapshot to this path.")
    ap.add_argument("--sheet-id", default=os.environ.get("COORD_SHEET_ID", ""))
    ap.add_argument("--tab", default=os.environ.get("COORD_SHEET_TAB", "Mods"))
    ap.add_argument("--webhook-url", default=os.environ.get("COORD_SHEET_WEBHOOK_URL", ""))
    args = ap.parse_args()

    rows = build_rows(args.repo, args.remote, skip_fetch=args.skip_fetch)
    if args.csv_out:
        args.csv_out.parent.mkdir(parents=True, exist_ok=True)
        with args.csv_out.open("w", newline="", encoding="utf-8") as fh:
            csv.writer(fh).writerows(rows)
        print(f"Wrote {args.csv_out} ({len(rows) - 1} mods).")

    webhook_token = os.environ.get("COORD_SHEET_WEBHOOK_TOKEN", "").strip()
    sa_json = os.environ.get("GOOGLE_SERVICE_ACCOUNT_JSON", "").strip()
    if args.webhook_url and webhook_token:
        push_to_webhook(args.webhook_url, webhook_token, args.tab, rows)
    elif args.sheet_id and sa_json:
        push_to_sheet(args.sheet_id, args.tab, rows, sa_json)
    elif args.sheet_id or args.webhook_url:
        print("NOTE: Sheet sync skipped (set COORD_SHEET_WEBHOOK_URL + COORD_SHEET_WEBHOOK_TOKEN, or GOOGLE_SERVICE_ACCOUNT_JSON).")
    elif not args.csv_out:
        print(f"{'Mod':<28} {'Status':<16} {'Claimed By':<18} {'Main SHA'}")
        print("-" * 76)
        for r in rows[1:]:
            print(f"{r[0]:<28} {r[2]:<16} {r[3]:<18} {r[6]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
