#!/usr/bin/env python3
"""Draft and send respectful mod-port permission emails to original authors.

Reads Gmail SMTP credentials from ../JobApplier/env.json (or ENV_FILE / latest
../JobApplier/.backup/env.*.json). Never prints or commits secrets or email addresses.

Safety defaults (modeled on JobApplier/jobapplier/email_apply):
  - Draft-only by default: writes preview files to tmp/outreach/drafts/ and sends NOTHING.
  - Requires BOTH --send and --yes to transmit real mail.
  - Deduplicates per recipient+mod in tmp/outreach/sent.json so nobody is emailed twice.
  - Attaches up to 2 in-game screenshots and includes a direct playable .hmod link
    (or attaches the .hmod binary only when --attach-hmod is passed and file <= 10 MB).

Usage:
  python scripts/outreach_email.py --list
  python scripts/outreach_email.py --all-ready
  python scripts/outreach_email.py --mod rusty_nether_ores
  python scripts/outreach_email.py --mod rusty_nether_ores --send --yes
"""
from __future__ import annotations

import argparse
import datetime
import json
import mimetypes
import os
import smtplib
import ssl
import sys
import time
from email.message import EmailMessage
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
if str(ROOT / "scripts") not in sys.path:
    sys.path.insert(0, str(ROOT / "scripts"))
import mod_license  # noqa: E402
JOBAPPLIER_DIR = ROOT.parent / "JobApplier"
OUTREACH_DIR = ROOT / "tmp" / "outreach"
CONTACTS_FILE = OUTREACH_DIR / "contacts.json"
DRAFTS_DIR = OUTREACH_DIR / "drafts"
SENT_FILE = OUTREACH_DIR / "sent.json"
HORIZON_GAME_REPO = "https://github.com/horizon-rust/horizon"
DEFAULT_FROM_ALIAS = "jonathanlstoff@gmail.com"
MAX_HMOD_ATTACH_BYTES = 10 * 1024 * 1024
MAX_SCREENSHOTS = 2
SEND_PAUSE_SECS = 20.0


def resolve_env_json(explicit: str | None = None) -> Path | None:
    cands: list[Path] = []
    if explicit:
        cands.append(Path(explicit))
    if os.environ.get("ENV_FILE"):
        cands.append(Path(os.environ["ENV_FILE"]))
    cands.append(JOBAPPLIER_DIR / "env.json")
    backup_dir = JOBAPPLIER_DIR / ".backup"
    if backup_dir.is_dir():
        backups = sorted(backup_dir.glob("env.*.json"), reverse=True)
        cands.extend(backups)
    for p in cands:
        if p.is_file():
            return p
    return None


def load_smtp_config(env_path: Path | None) -> dict[str, Any]:
    if not env_path or not env_path.is_file():
        return {}
    data = json.loads(env_path.read_text(encoding="utf-8-sig"))
    user = str(data.get("GMAIL_USERNAME") or data.get("DEFAULT_EMAIL") or "").strip()
    app_pass = str(data.get("GMAIL_APP_PASS") or "").replace(" ", "").strip()
    first = str(data.get("FIRST_NAME") or "Jonathan").strip()
    last = str(data.get("LAST_NAME") or "Stoff").strip()
    full_name = f"{first} {last}".strip() or "Jonathan Stoff"
    return {
        "env_file": str(env_path),
        "user": user,
        "app_pass": app_pass,
        "host": str(data.get("SMTP_HOST") or "smtp.gmail.com"),
        "port": int(data.get("SMTP_PORT") or 465),
        "sender_name": full_name,
    }


def load_contacts() -> list[dict[str, Any]]:
    if not CONTACTS_FILE.is_file():
        return []
    data = json.loads(CONTACTS_FILE.read_text(encoding="utf-8"))
    return data if isinstance(data, list) else []


def load_sent() -> dict[str, Any]:
    if not SENT_FILE.is_file():
        return {}
    try:
        data = json.loads(SENT_FILE.read_text(encoding="utf-8"))
        return data if isinstance(data, dict) else {}
    except ValueError:
        return {}


def save_sent(sent: dict[str, Any]) -> None:
    SENT_FILE.parent.mkdir(parents=True, exist_ok=True)
    SENT_FILE.write_text(json.dumps(sent, indent=2) + "\n", encoding="utf-8")


def find_screenshots(mod_id: str) -> list[Path]:
    sdir = ROOT / "mods" / mod_id / "screenshots"
    if not sdir.is_dir():
        return []
    files = sorted(
        p for p in sdir.iterdir()
        if p.is_file() and p.suffix.lower() in (".png", ".jpg", ".jpeg") and p.stat().st_size <= 2 * 1024 * 1024
    )
    return files[:MAX_SCREENSHOTS]


def find_standalone_repo(mod_id: str) -> str:
    return f"https://github.com/JonathanLStoff/{mod_id}"


def find_standalone_release_hmod(mod_id: str) -> tuple[str, str, Path | None]:
    """Return (release_page_url, direct_hmod_url, local_hmod_path) strictly from the mod's own standalone repo."""
    import subprocess
    repo_url = find_standalone_repo(mod_id)
    local_cands = sorted((ROOT / "target" / "release-artifacts").glob(f"{mod_id}-*.hmod"), reverse=True)
    local_path = local_cands[0] if local_cands else None
    rel_page = f"{repo_url}/releases/latest"
    direct_url = ""
    try:
        p = subprocess.run(
            ["gh", "api", f"repos/JonathanLStoff/{mod_id}/releases/latest"],
            capture_output=True, text=True, timeout=15,
        )
        if p.returncode == 0 and p.stdout.strip():
            d = json.loads(p.stdout)
            if d.get("html_url"):
                rel_page = str(d["html_url"])
            for a in d.get("assets") or []:
                name = str(a.get("name") or "")
                if name.endswith(".hmod") and a.get("browser_download_url"):
                    direct_url = str(a["browser_download_url"])
                    break
    except Exception:
        pass
    return rel_page, direct_url, local_path


def compose_email(
    contact: dict[str, Any],
    sender_name: str,
    sender_email: str,
    screenshots: list[Path],
    repo_url: str,
    rel_page: str,
    direct_hmod_url: str,
    local_hmod: Path | None,
    attach_hmod: bool,
) -> tuple[EmailMessage, str]:
    mod_id = contact["mod_id"]
    our_name = contact["our_name"]
    orig_name = contact["original_name"]
    author = contact["author"]
    extra_mods = contact.get("also_covers") or []

    also_line = ""
    if extra_mods:
        also_line = f" (and if you are also open to it, {', '.join(extra_mods)})"

    shot_note = (
        f"I attached {len(screenshots)} in-game screenshot{'s' if len(screenshots) != 1 else ''} so you can see how it looks running in Horizon."
        if screenshots else
        "I am happy to send screenshots or a playable test build whenever you would like to see it."
    )

    playable_lines = [
        f"Horizon engine repo: {HORIZON_GAME_REPO}",
        f"Mod repository: {repo_url}",
    ]
    if attach_hmod and local_hmod and local_hmod.stat().st_size <= MAX_HMOD_ATTACH_BYTES:
        playable_lines.append(f"Playable .hmod build: attached ({local_hmod.name}) and at {rel_page}")
    elif direct_hmod_url:
        playable_lines.append(f"Playable .hmod download: {direct_hmod_url}")
        playable_lines.append(f"Release page: {rel_page}")
    else:
        playable_lines.append(f"Release page: {rel_page}")
    links_block = "\n".join(playable_lines)

    subject = f"Permission to share a fan Rust port of {orig_name} for Horizon?"
    body = (
        f"Hi {author},\n\n"
        f"I have been a huge fan of {orig_name} for years. My friends and I wanted to play classic "
        f"modded Minecraft together on Horizon ({HORIZON_GAME_REPO}, a standalone Rust engine for "
        f"Minecraft 26.4.1), so I put together a working fan port called \"{our_name}\"{also_line}.\n\n"
        f"I am not trying to take credit for your mod at all - the whole goal is just to keep playing "
        f"the classics with friends and let other fans enjoy them too. Before distributing it broadly or "
        f"listing it on Horizon's mod registry, I want to ask for your permission directly:\n\n"
        f"- 100% free and non-commercial (no monetization, paywalls, or ads).\n"
<<<<<<< HEAD
        f"- Textures are either drawn new or redrawn from your originals by a local image model; no Mojang assets.\n"
=======
        f"- All textures and art are newly drawn from scratch (no copied original art or Mojang assets).\n"
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
        f"- Full, prominent credit goes to you as the original creator with links to your official pages.\n\n"
        f"{shot_note}\n"
        f"{links_block}\n\n"
        f"Would you be okay with me distributing \"{our_name}\" so other Horizon players can play it too? "
        f"A short \"yes, that is fine\" reply to this email (or on GitHub) is all Horizon's registry "
        f"reviewers need. And if you would rather I not share it publicly, I completely respect that and "
        f"will keep it strictly private.\n\n"
        f"Thanks for making {orig_name} - it gave us a ton of great memories.\n\n"
        f"Best,\n"
        f"{sender_name}\n"
    )

    msg = EmailMessage()
    msg["Subject"] = subject
    msg["From"] = f"{sender_name} <{sender_email}>" if sender_email else sender_name
    if sender_email:
        msg["Reply-To"] = f"{sender_name} <{sender_email}>"
    msg["To"] = contact["email"]
    msg.set_content(body)

    for sp in screenshots:
        ctype, _ = mimetypes.guess_type(sp.name)
        maintype, subtype = (ctype or "image/png").split("/", 1)
        msg.add_attachment(sp.read_bytes(), maintype=maintype, subtype=subtype, filename=sp.name)

    if attach_hmod and local_hmod and local_hmod.stat().st_size <= MAX_HMOD_ATTACH_BYTES:
        msg.add_attachment(
            local_hmod.read_bytes(),
            maintype="application",
            subtype="octet-stream",
            filename=local_hmod.name,
        )

    preview = (
        f"To: {contact['email']}\n"
        f"From: {msg['From']}\n"
        f"Subject: {subject}\n"
        f"Attachments: {', '.join([p.name for p in screenshots] + ([local_hmod.name] if attach_hmod and local_hmod else [])) or 'none'}\n"
        f"{'-' * 72}\n"
        f"{body}"
    )
    return msg, preview


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--list", action="store_true", help="List contacts, email availability, screenshots, and send state")
    ap.add_argument("--mod", action="append", default=[], help="Mod ID(s) to draft or send")
    ap.add_argument("--all-ready", action="store_true", help="Target every contact with an email address and screenshots")
    ap.add_argument("--env-file", default="", help="Override path to JobApplier env.json")
    ap.add_argument("--from-alias", default=DEFAULT_FROM_ALIAS, help="Preferred From address (falls back to GMAIL_USERNAME in Gmail if not an active alias)")
    ap.add_argument("--attach-hmod", action="store_true", help="Attach local .hmod binary (<=10 MB) in addition to screenshots")
    ap.add_argument("--send", action="store_true", help="Actually send via Gmail SMTP (requires --yes)")
    ap.add_argument("--yes", action="store_true", help="Confirm sending real emails")
    ap.add_argument("--force", action="store_true", help="Allow re-sending to an already-contacted recipient+mod")
    args = ap.parse_args()

    contacts = load_contacts()
    sent = load_sent()
    env_path = resolve_env_json(args.env_file or None)
    smtp_cfg = load_smtp_config(env_path)

    if args.list or (not args.mod and not args.all_ready):
        print(f"SMTP config: {smtp_cfg.get('env_file') or 'NOT FOUND'} (user set={bool(smtp_cfg.get('user'))}, app_pass set={bool(smtp_cfg.get('app_pass'))})")
        print(f"Contacts file: {CONTACTS_FILE} ({len(contacts)} entries)\n")
        for c in contacts:
            mid = c["mod_id"]
            shots = find_screenshots(mid)
            key = f"{str(c.get('email') or '').lower()}::{mid}"
            status = "SENT" if key in sent else ("READY" if c.get("email") and shots else ("EMAIL_ONLY" if c.get("email") else "NO_EMAIL"))
            print(f"  [{status:10s}] {mid:24s} ({c['original_name']:22s}) author={c['author']:18s} shots={len(shots)} channel={c.get('channel','')}")
        return 0

    if args.send and not args.yes:
        print("Refusing to send without --yes. Run without --send first to review drafts in tmp/outreach/drafts/.", flush=True)
        return 2

    selected: list[dict[str, Any]] = []
    by_mod = {c["mod_id"]: c for c in contacts}
    if args.all_ready:
        for c in contacts:
            if mod_license.is_open_source(c["mod_id"]):
                continue
            if c.get("email") and find_screenshots(c["mod_id"]):
                selected.append(c)
    else:
        for mid in args.mod:
            if mod_license.is_open_source(mid):
                up = mod_license.upstream_info(mid) or {}
                print(f"[SKIP] {mid}: open-source ({up.get('license', 'OSS')}) — no permission email needed.")
                continue
            if mid not in by_mod:
                print(f"[SKIP] {mid}: not found in {CONTACTS_FILE}")
                continue
            c = by_mod[mid]
            if not c.get("email"):
                print(f"[SKIP] {mid}: no email on file (best channel: {c.get('channel')})")
                continue
            selected.append(c)

    if not selected:
        print("No eligible email contacts selected.")
        return 0

    DRAFTS_DIR.mkdir(parents=True, exist_ok=True)
    to_send: list[tuple[dict[str, Any], EmailMessage, str, str]] = []
    for c in selected:
        mid = c["mod_id"]
        key = f"{c['email'].strip().lower()}::{mid}"
        if key in sent and not args.force:
            print(f"[SKIP] {mid}: already sent to {c['author']} on {sent[key].get('sent_at')}")
            continue
        shots = find_screenshots(mid)
        repo_url = find_standalone_repo(mid)
        rel_page, direct_hmod_url, local_hmod = find_standalone_release_hmod(mid)
        if args.send and not direct_hmod_url:
            print(f"[BLOCK] {mid}: standalone repo {repo_url} has no published .hmod release yet; skipping send.")
            continue
        from_addr = (args.from_alias or "").strip() or smtp_cfg.get("user") or ""
        msg, preview = compose_email(
            c,
            sender_name=smtp_cfg.get("sender_name") or "Jonathan Stoff",
            sender_email=from_addr,
            screenshots=shots,
            repo_url=repo_url,
            rel_page=rel_page,
            direct_hmod_url=direct_hmod_url,
            local_hmod=local_hmod,
            attach_hmod=args.attach_hmod,
        )
        if "rekkit" in preview.lower():
            print(f"[BLOCK] {mid}: draft accidentally referenced rekkit; refusing.")
            return 1
        draft_txt = DRAFTS_DIR / f"{mid}.txt"
        draft_txt.write_text(preview, encoding="utf-8")
        print(f"[DRAFT] {mid} -> {draft_txt} (screenshots={len(shots)})")
        to_send.append((c, msg, key, from_addr))

    if not args.send:
        print(f"\nDrafted {len(to_send)} email(s) in {DRAFTS_DIR}. Review them, then run with --send --yes to transmit.")
        return 0

    if not smtp_cfg.get("user") or not smtp_cfg.get("app_pass"):
        print("Missing GMAIL_USERNAME or GMAIL_APP_PASS in JobApplier env.json.", flush=True)
        return 1

    ctx = ssl.create_default_context()
    with smtplib.SMTP_SSL(smtp_cfg["host"], smtp_cfg["port"], context=ctx, timeout=30) as srv:
        srv.login(smtp_cfg["user"], smtp_cfg["app_pass"])
        for idx, (c, msg, key, send_from) in enumerate(to_send):
            if idx > 0:
                time.sleep(SEND_PAUSE_SECS)
            try:
                srv.send_message(msg, from_addr=send_from, to_addrs=[c["email"]])
            except smtplib.SMTPSenderRefused:
                msg.replace_header("From", f"{smtp_cfg.get('sender_name') or 'Jonathan Stoff'} <{smtp_cfg['user']}>")
                srv.send_message(msg, from_addr=smtp_cfg["user"], to_addrs=[c["email"]])
            sent[key] = {
                "mod_id": c["mod_id"],
                "author": c["author"],
                "sent_at": datetime.datetime.now(datetime.timezone.utc).isoformat(),
            }
            save_sent(sent)
            print(f"[SENT] {c['mod_id']} -> {c['author']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
