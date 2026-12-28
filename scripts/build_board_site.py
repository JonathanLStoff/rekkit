#!/usr/bin/env python3
"""Build a self-contained static HTML ticket board site from `issues/`,
`planning/mod-names.json`, `planning/fleet-board.md`, `README.md`, and
`mods/*/rekkit-release.json`.

Pure Python 3.11+ standard library only (zero external deps, no `issuectl`
required), designed to run both locally (`file://` friendly) and in GitHub
Actions for GitHub Pages.

Usage:
  python scripts/build_board_site.py --out target/board-site
"""
from __future__ import annotations

import argparse
import datetime
import html
import json
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
ISSUES_DIR = ROOT / "issues"
MODS_DIR = ROOT / "mods"
MOD_NAMES_PATH = ROOT / "planning" / "mod-names.json"
README_PATH = ROOT / "README.md"
FLEET_BOARD_PATH = ROOT / "planning" / "fleet-board.md"

STEPS = [
    (1, "Spec"),
    (2, "Scaffold"),
    (3, "Code"),
    (4, "Check"),
    (5, "Extract"),
    (6, "New Art"),
    (7, "Recheck"),
    (8, "Harness"),
    (9, "Package"),
    (10, "Human"),
    (11, "Own Art"),
]
CLOSING_STATUSES = {"done", "fixed", "wontfix", "duplicate", "cannot-reproduce", "obsolete", "closed", "resolved"}
STATUS_MAP = {
    "open": "open",
    "untriaged": "open",
    "in-progress": "in_progress",
    "in_progress": "in_progress",
    "testing": "in_progress",
    "deferred": "deferred",
    "needs-info": "blocked",
}
PRIORITY_ORDER = {"high": 1, "normal": 2, "low": 3}
SHOT_EXTS = {".png", ".jpg", ".jpeg"}


def git_info(repo_override: str | None = None) -> dict[str, str]:
    sha = ""
    branch = "main"
    repo = repo_override or "JonathanLStoff/rekkit"
    try:
        r = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "--short", "HEAD"], capture_output=True, text=True)
        if r.returncode == 0:
            sha = r.stdout.strip()
        r2 = subprocess.run(["git", "-C", str(ROOT), "branch", "--show-current"], capture_output=True, text=True)
        if r2.returncode == 0 and r2.stdout.strip():
            branch = r2.stdout.strip()
    except OSError:
        pass
    return {
        "repo": repo,
        "branch": branch,
        "sha": sha or "local",
        "built_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d %H:%M UTC"),
    }


def _strip_quotes(val: str) -> str:
    val = val.strip()
    if len(val) >= 2 and val[0] == val[-1] and val[0] in ("'", '"'):
        return val[1:-1]
    return val


def parse_frontmatter(text: str) -> tuple[dict[str, Any], str]:
    """Parse issuectl YAML frontmatter without PyYAML."""
    text = text.replace("\r\n", "\n")
    if not text.startswith("---\n"):
        return {}, text.strip()
    end = text.find("\n---\n", 4)
    if end == -1:
        if text.endswith("\n---"):
            end = len(text) - 4
            body = ""
        else:
            return {}, text.strip()
    else:
        body = text[end + 5 :].strip()
    fm_block = text[4:end]
    meta: dict[str, Any] = {}
    cur_list_key: str | None = None
    for raw_line in fm_block.splitlines():
        if not raw_line.strip() or raw_line.lstrip().startswith("#"):
            continue
        if re.match(r"^\s*-\s+", raw_line) and cur_list_key is not None:
            item = re.sub(r"^\s*-\s+", "", raw_line).strip()
            meta.setdefault(cur_list_key, []).append(_strip_quotes(item))
            continue
        m = re.match(r"^([A-Za-z0-9_-]+)\s*:\s*(.*)$", raw_line)
        if not m:
            cur_list_key = None
            continue
        key, val = m.group(1), m.group(2).strip()
        if not val:
            meta[key] = []
            cur_list_key = key
        elif val.startswith("[") and val.endswith("]"):
            inner = val[1:-1].strip()
            meta[key] = [_strip_quotes(x) for x in inner.split(",") if x.strip()] if inner else []
            cur_list_key = None
        else:
            meta[key] = _strip_quotes(val)
            cur_list_key = None
    return meta, body


def load_issues() -> list[dict[str, Any]]:
    issues: list[dict[str, Any]] = []
    if not ISSUES_DIR.is_dir():
        return issues
    for item_path in sorted(ISSUES_DIR.glob("*/item.md")):
        slug = item_path.parent.name
        if slug.startswith("."):
            continue
        try:
            raw = item_path.read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        meta, body = parse_frontmatter(raw)
        title = slug
        desc = body
        if body.startswith("# "):
            first, _, rest = body.partition("\n")
            title = first[2:].strip() or slug
            desc = rest.strip()
        desc = re.split(r"(?m)^## Beads import\b", desc, maxsplit=1)[0].strip()

        raw_status = str(meta.get("status") or "open").strip().lower()
        norm_status = "closed" if raw_status in CLOSING_STATUSES else STATUS_MAP.get(raw_status, "open")
        labels = meta.get("labels") if isinstance(meta.get("labels"), list) else []
        raw_type = str(meta.get("type") or "task").strip().lower()
        issue_type = "story" if "story" in labels else raw_type
        priority = str(meta.get("priority") or "normal").strip().lower()
        blocked_by = meta.get("blocked_by") if isinstance(meta.get("blocked_by"), list) else []
        blocked_by = [str(b).lstrip("@").strip() for b in blocked_by if str(b).strip()]

        # Cap long descriptions for fast page payload while keeping plenty of context
        if len(desc) > 1200:
            desc = desc[:1200].rstrip() + "\n…"

        issues.append(
            {
                "id": slug,
                "title": title,
                "type": issue_type,
                "raw_status": raw_status,
                "status": norm_status,
                "priority": priority,
                "priority_num": PRIORITY_ORDER.get(priority, 2),
                "epic": str(meta.get("epic") or ""),
                "labels": labels,
                "blocked_by": blocked_by,
                "created": str(meta.get("created") or ""),
                "updated": str(meta.get("updated") or ""),
                "closed": str(meta.get("closed") or ""),
                "description": desc,
            }
        )
    return issues


def load_mod_names() -> dict[str, dict[str, str]]:
    if not MOD_NAMES_PATH.is_file():
        return {}
    try:
        data = json.loads(MOD_NAMES_PATH.read_text(encoding="utf-8"))
        return data if isinstance(data, dict) else {}
    except Exception:
        return {}


def load_readme_progress() -> dict[str, dict[str, bool]]:
    """Parse README.md MOD-PROGRESS table keyed by lowercase display name."""
    out: dict[str, dict[str, bool]] = {}
    if not README_PATH.is_file():
        return out
    text = README_PATH.read_text(encoding="utf-8", errors="replace")
    m = re.search(r"<!-- MOD-PROGRESS:START -->(.*?)<!-- MOD-PROGRESS:END -->", text, re.S)
    if not m:
        return out
    for line in m.group(1).splitlines():
        if not line.startswith("|") or line.startswith("|---") or "Planning" in line:
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if len(cells) >= 6:
            out[cells[0].lower()] = {
                "planning": "✅" in cells[1],
                "code": "✅" in cells[2],
                "parity": "✅" in cells[3],
                "assets": "✅" in cells[4],
                "done": "✅" in cells[5],
            }
    return out


def load_release_metadata() -> dict[str, dict[str, Any]]:
    """Load mods/*/rekkit-release.json + screenshot counts."""
    out: dict[str, dict[str, Any]] = {}
    if not MODS_DIR.is_dir():
        return out
    for mod_dir in sorted(MODS_DIR.iterdir()):
        if not mod_dir.is_dir() or mod_dir.name == "example_mod":
            continue
        mid = mod_dir.name
        rel_path = mod_dir / "rekkit-release.json"
        rel: dict[str, Any] = {}
        if rel_path.is_file():
            try:
                rel = json.loads(rel_path.read_text(encoding="utf-8"))
            except Exception:
                rel = {}
        shots_dir = mod_dir / "screenshots"
        shots: list[str] = []
        if shots_dir.is_dir():
            for f in sorted(shots_dir.iterdir()):
                if f.is_file() and f.suffix.lower() in SHOT_EXTS and f.stat().st_size <= 1024 * 1024:
                    shots.append(f.name)
        has_hooks = (mod_dir / "hooks" / "Cargo.toml").is_file()
        has_content = (mod_dir / "content" / "horizon-mod.toml").is_file()
        info = {
            "mod_id": mid,
            "original_id": str(rel.get("original_id") or mid),
            "display_name": str(rel.get("display_name") or ""),
            "brand_approved": bool(rel.get("brand_approved", False)),
            "human_approved": bool(rel.get("human_approved", False)),
            "human_approved_at": str(rel.get("human_approved_at") or ""),
            "screenshots": shots,
            "has_hooks": has_hooks,
            "has_content": has_content,
        }
        out[mid] = info
        if info["original_id"] and info["original_id"] != mid:
            out[info["original_id"]] = info
    return out


def label_val(labels: list[str], prefix: str) -> str:
    for lb in labels:
        if lb.startswith(prefix):
            return lb[len(prefix) :]
    return ""


def build_board_data(repo_override: str | None = None) -> dict[str, Any]:
    issues = load_issues()
    mod_names = load_mod_names()
    readme_prog = load_readme_progress()
    rel_meta = load_release_metadata()

    # Map both original_id and renamed id -> display_name
    display_by_id: dict[str, str] = {}
    for orig_id, entry in mod_names.items():
        if isinstance(entry, dict):
            disp = str(entry.get("display_name") or orig_id)
            new_id = str(entry.get("id") or orig_id)
            display_by_id[orig_id] = disp
            display_by_id[new_id] = disp
    for mid, info in rel_meta.items():
        if info.get("display_name"):
            display_by_id[mid] = info["display_name"]

    # Canonical 1-epic-per-mod selection (matches scripts/fleet/tracker.py::epics())
    direct_kids: dict[str, list[dict[str, Any]]] = defaultdict(list)
    for it in issues:
        if it["epic"]:
            direct_kids[it["epic"]].append(it)

    mod_epic_cands: dict[str, list[dict[str, Any]]] = defaultdict(list)
    for it in issues:
        if it["type"] == "epic" and "mod" in it["labels"]:
            mid = label_val(it["labels"], "mod:")
            if mid:
                mod_epic_cands[mid].append(it)

    canonical_epics: dict[str, dict[str, Any]] = {}
    for mid, cands in mod_epic_cands.items():
        canonical_epics[mid] = min(
            cands,
            key=lambda e: (e["status"] != "in_progress", -len(direct_kids.get(e["id"], [])), e["created"], e["id"]),
        )

    # Map every issue to its canonical mod_id (walking epic -> story -> leaf, plus mod:<id> label)
    canonical_id_to_mod = {ep["id"]: mid for mid, ep in canonical_epics.items()}
    story_to_mod: dict[str, str] = {}
    for mid, ep in canonical_epics.items():
        for ch in direct_kids.get(ep["id"], []):
            story_to_mod[ch["id"]] = mid

    tickets_by_mod: dict[str, list[dict[str, Any]]] = defaultdict(list)
    seen_per_mod: dict[str, set[str]] = defaultdict(set)
    for it in issues:
        if it["type"] == "epic":
            continue
        mid = (
            canonical_id_to_mod.get(it["epic"])
            or story_to_mod.get(it["epic"])
            or label_val(it["labels"], "mod:")
            or ""
        )
        if mid and mid in canonical_epics and it["id"] not in seen_per_mod[mid]:
            seen_per_mod[mid].add(it["id"])
            tickets_by_mod[mid].append(it)
            it["mod_id"] = mid
        else:
            it["mod_id"] = mid

    mod_cards: list[dict[str, Any]] = []
    for mod_id, ep in canonical_epics.items():
        wave = label_val(ep["labels"], "wave:") or ("core" if mod_id == "rekkit_core" else "other")
        tier = label_val(ep["labels"], "tier:") or "—"
        path = label_val(ep["labels"], "path:") or f"mods/{mod_id}"
        needs = [lb[len("needs:") :] for lb in ep["labels"] if lb.startswith("needs:")]
        kids = tickets_by_mod.get(mod_id, [])

        stories = [k for k in kids if k["type"] == "story"]
        non_story = [k for k in kids if k["type"] != "story"]
        story_by_step = {label_val(s["labels"], "step:"): s for s in stories}

        step_states: dict[str, dict[str, Any]] = {}
        for num, name in STEPS:
            st = story_by_step.get(str(num))
            if st:
                step_kids = [
                    k for k in non_story
                    if k["epic"] == st["id"] or f"step:{num}" in k["labels"]
                ]
                done_c = sum(1 for k in step_kids if k["status"] == "closed")
                step_states[str(num)] = {
                    "name": name,
                    "status": st["status"],
                    "done": done_c,
                    "total": len(step_kids),
                }
            else:
                step_states[str(num)] = {"name": name, "status": "open", "done": 0, "total": 0}

        # Derive high-level board state matching tracker.py
        if ep["status"] == "closed":
            state = "done"
        elif ep["status"] == "deferred":
            state = "deferred"
        elif ep["status"] == "blocked" or any(k["status"] == "blocked" for k in kids):
            state = "blocked"
        elif ep["status"] == "in_progress" or any(k["status"] == "in_progress" for k in kids):
            state = "active"
        else:
            state = "queued"

        total_tickets = len(kids)
        closed_tickets = sum(1 for k in kids if k["status"] == "closed")
        open_tickets = sum(1 for k in kids if k["status"] in ("open", "in_progress", "blocked"))
        blocked_tickets = sum(1 for k in kids if k["status"] == "blocked")
        bug_open = sum(1 for k in kids if k["type"] == "bug" and k["status"] != "closed")

        disp = display_by_id.get(mod_id, mod_id.replace("_", " ").title())
        rel = rel_meta.get(mod_id, {})
        rm = readme_prog.get(disp.lower(), {})
        shots = rel.get("screenshots") or []
        horizon_ready = bool(rel.get("brand_approved") and rel.get("human_approved") and len(shots) > 0)

        mod_cards.append(
            {
                "epic_id": ep["id"],
                "mod_id": mod_id,
                "display_name": disp,
                "path": path,
                "wave": wave,
                "tier": tier,
                "needs": needs,
                "state": state,
                "priority": ep["priority"],
                "notes": (ep["description"].splitlines()[0] if ep["description"] else ""),
                "total_tickets": total_tickets,
                "closed_tickets": closed_tickets,
                "open_tickets": open_tickets,
                "blocked_tickets": blocked_tickets,
                "open_bugs": bug_open,
                "steps": step_states,
                "readme": rm,
                "release": {
                    "brand_approved": bool(rel.get("brand_approved", False)),
                    "human_approved": bool(rel.get("human_approved", False)),
                    "human_approved_at": str(rel.get("human_approved_at") or ""),
                    "screenshots": shots,
                    "has_hooks": bool(rel.get("has_hooks", False)),
                    "has_content": bool(rel.get("has_content", False)),
                    "horizon_ready": horizon_ready,
                },
            }
        )

    state_rank = {"active": 0, "blocked": 1, "queued": 2, "done": 3, "deferred": 4}
    wave_rank = {"core": 0, "1": 1, "2": 2, "3": 3, "4": 4}
    mod_cards.sort(
        key=lambda m: (
            0 if m["release"]["horizon_ready"] else 1,
            state_rank.get(m["state"], 5),
            wave_rank.get(str(m["wave"]), 9),
            m["display_name"].lower(),
        )
    )

    status_counts = Counter(i["status"] for i in issues)
    type_counts = Counter(i["type"] for i in issues)
    state_counts = Counter(m["state"] for m in mod_cards)
    horizon_ready_count = sum(1 for m in mod_cards if m["release"]["horizon_ready"])

    # Sort tickets: open/blocked/in_progress first, then priority, then recently updated
    ticket_rank = {"blocked": 0, "in_progress": 1, "open": 2, "deferred": 3, "closed": 4}
    issues.sort(
        key=lambda i: (
            ticket_rank.get(i["status"], 5),
            i["priority_num"],
            -(int(i["updated"].replace("-", "")) if re.fullmatch(r"\d{4}-\d{2}-\d{2}", i["updated"]) else 0),
            i["id"],
        )
    )

    mod_label_map = {m["mod_id"]: m["display_name"] for m in mod_cards}
    epic_label_map = {m["epic_id"]: m["display_name"] for m in mod_cards}
    for i in issues:
        i["epic_name"] = mod_label_map.get(i.get("mod_id", ""), "") or epic_label_map.get(i["epic"], "")

    return {
        "meta": git_info(repo_override),
        "summary": {
            "mods_total": len(mod_cards),
            "mods_active": state_counts.get("active", 0),
            "mods_blocked": state_counts.get("blocked", 0),
            "mods_queued": state_counts.get("queued", 0),
            "mods_done": state_counts.get("done", 0),
            "mods_horizon_ready": horizon_ready_count,
            "tickets_total": len(issues),
            "tickets_open": status_counts.get("open", 0) + status_counts.get("in_progress", 0) + status_counts.get("blocked", 0),
            "tickets_in_progress": status_counts.get("in_progress", 0),
            "tickets_blocked": status_counts.get("blocked", 0),
            "tickets_closed": status_counts.get("closed", 0),
            "tickets_deferred": status_counts.get("deferred", 0),
            "types": dict(type_counts),
        },
        "steps": [{"num": n, "name": lbl} for n, lbl in STEPS],
        "mods": mod_cards,
        "issues": issues,
    }


HTML_TEMPLATE = r"""<!doctype html>
<html lang="en" data-theme="dark">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Rekkit — Live Ticket &amp; Port Board</title>
<style>
  :root {
    --bg: #0d1117;
    --surface: #161b22;
    --surface-2: #1f2630;
    --border: #30363d;
    --text: #e6edf3;
    --muted: #8b949e;
    --accent: #f97316;
    --accent-soft: rgba(249, 115, 22, 0.14);
    --green: #3fb950;
    --green-soft: rgba(63, 185, 80, 0.14);
    --red: #f85149;
    --red-soft: rgba(248, 81, 73, 0.14);
    --yellow: #d29922;
    --yellow-soft: rgba(210, 153, 34, 0.16);
    --blue: #58a6ff;
    --blue-soft: rgba(88, 166, 255, 0.14);
    --purple: #bc8cff;
    --purple-soft: rgba(188, 140, 255, 0.14);
    --radius: 10px;
  }
  [data-theme="light"] {
    --bg: #f6f8fa;
    --surface: #ffffff;
    --surface-2: #f0f3f6;
    --border: #d0d7de;
    --text: #1f2328;
    --muted: #57606a;
    --accent: #ea580c;
    --accent-soft: rgba(234, 88, 12, 0.12);
    --green: #1a7f37;
    --green-soft: rgba(26, 127, 55, 0.12);
    --red: #cf222e;
    --red-soft: rgba(207, 34, 46, 0.12);
    --yellow: #9a6700;
    --yellow-soft: rgba(154, 103, 0, 0.14);
    --blue: #0969da;
    --blue-soft: rgba(9, 105, 218, 0.12);
    --purple: #8250df;
    --purple-soft: rgba(130, 80, 223, 0.12);
  }
  * { box-sizing: border-box; }
  body {
    margin: 0;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Inter, sans-serif;
    background: var(--bg);
    color: var(--text);
    line-height: 1.45;
  }
  a { color: var(--blue); text-decoration: none; }
  a:hover { text-decoration: underline; }
  header {
    position: sticky; top: 0; z-index: 20;
    background: var(--surface);
    border-bottom: 1px solid var(--border);
    padding: 14px 20px;
    display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 12px;
  }
  .brand { display: flex; align-items: center; gap: 10px; }
  .brand h1 { margin: 0; font-size: 1.2rem; letter-spacing: -0.02em; }
  .brand .pill {
    font-size: 0.72rem; font-weight: 600; padding: 2px 8px; border-radius: 999px;
    background: var(--accent-soft); color: var(--accent); border: 1px solid rgba(249,115,22,0.3);
  }
  .meta-bar { display: flex; align-items: center; gap: 12px; font-size: 0.82rem; color: var(--muted); }
  .btn {
    background: var(--surface-2); color: var(--text); border: 1px solid var(--border);
    padding: 6px 11px; border-radius: 7px; font-size: 0.82rem; cursor: pointer;
  }
  .btn:hover { border-color: var(--accent); }
  main { max-width: 1380px; margin: 0 auto; padding: 18px 20px 60px; }

  .kpis {
    display: grid; grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
    gap: 12px; margin-bottom: 18px;
  }
  .kpi {
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
    padding: 12px 14px;
  }
  .kpi .label { font-size: 0.75rem; color: var(--muted); text-transform: uppercase; letter-spacing: 0.04em; }
  .kpi .val { font-size: 1.55rem; font-weight: 700; margin-top: 2px; }
  .kpi .sub { font-size: 0.78rem; color: var(--muted); margin-top: 2px; }

  .tabs { display: flex; gap: 8px; border-bottom: 1px solid var(--border); margin-bottom: 16px; flex-wrap: wrap; }
  .tab {
    background: transparent; color: var(--muted); border: none; border-bottom: 2px solid transparent;
    padding: 9px 14px; font-size: 0.9rem; font-weight: 600; cursor: pointer;
  }
  .tab.active { color: var(--text); border-bottom-color: var(--accent); }
  .tab .cnt {
    font-size: 0.74rem; background: var(--surface-2); padding: 1px 6px; border-radius: 999px; margin-left: 6px;
  }

  .toolbar {
    display: flex; flex-wrap: wrap; gap: 10px; align-items: center; margin-bottom: 14px;
  }
  .search {
    flex: 1; min-width: 220px; background: var(--surface); color: var(--text);
    border: 1px solid var(--border); border-radius: 8px; padding: 8px 12px; font-size: 0.88rem;
  }
  .search:focus { outline: none; border-color: var(--accent); }
  select.filter-sel {
    background: var(--surface); color: var(--text); border: 1px solid var(--border);
    border-radius: 8px; padding: 8px 10px; font-size: 0.84rem;
  }
  .pills { display: flex; gap: 6px; flex-wrap: wrap; }
  .fpill {
    background: var(--surface); color: var(--muted); border: 1px solid var(--border);
    border-radius: 999px; padding: 5px 11px; font-size: 0.8rem; cursor: pointer;
  }
  .fpill.active { background: var(--accent-soft); color: var(--accent); border-color: var(--accent); font-weight: 600; }

  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(340px, 1fr)); gap: 12px; }
  .card {
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
    padding: 14px; cursor: pointer; transition: border-color 0.12s, transform 0.12s;
    display: flex; flex-direction: column; gap: 10px;
  }
  .card:hover { border-color: var(--accent); transform: translateY(-1px); }
  .card-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; }
  .card-title { font-weight: 700; font-size: 1rem; }
  .card-id { font-family: ui-monospace, SFMono-Regular, Consolas, monospace; font-size: 0.76rem; color: var(--muted); }
  .badges { display: flex; flex-wrap: wrap; gap: 5px; }
  .badge {
    font-size: 0.71rem; font-weight: 600; padding: 2px 7px; border-radius: 999px; white-space: nowrap;
  }
  .b-active, .b-in_progress { background: var(--blue-soft); color: var(--blue); }
  .b-done, .b-closed, .b-ok { background: var(--green-soft); color: var(--green); }
  .b-blocked, .b-high, .b-bug { background: var(--red-soft); color: var(--red); }
  .b-queued, .b-open, .b-normal { background: var(--surface-2); color: var(--muted); }
  .b-deferred, .b-low { background: var(--yellow-soft); color: var(--yellow); }
  .b-horizon { background: var(--accent-soft); color: var(--accent); }
  .b-feature, .b-story { background: var(--purple-soft); color: var(--purple); }

  .pbar { height: 7px; background: var(--surface-2); border-radius: 999px; overflow: hidden; }
  .pbar > span { display: block; height: 100%; background: var(--green); border-radius: 999px; }
  .pmeta { display: flex; justify-content: space-between; font-size: 0.76rem; color: var(--muted); }

  .steps { display: grid; grid-template-columns: repeat(11, 1fr); gap: 3px; }
  .st {
    height: 18px; border-radius: 4px; font-size: 0.65rem; font-weight: 700;
    display: flex; align-items: center; justify-content: center;
    background: var(--surface-2); color: var(--muted);
  }
  .st.closed { background: var(--green-soft); color: var(--green); }
  .st.in_progress { background: var(--blue-soft); color: var(--blue); }
  .st.blocked { background: var(--red-soft); color: var(--red); }
  .st.deferred { background: var(--yellow-soft); color: var(--yellow); }

  .ticket-list { display: flex; flex-direction: column; gap: 8px; }
  .trow {
    background: var(--surface); border: 1px solid var(--border); border-radius: 8px;
    padding: 11px 14px;
  }
  .trow-top { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px; cursor: pointer; }
  .trow-left { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; min-width: 0; }
  .trow-title { font-weight: 600; font-size: 0.92rem; }
  .trow-slug { font-family: ui-monospace, SFMono-Regular, Consolas, monospace; font-size: 0.75rem; color: var(--muted); }
  .trow-body {
    margin-top: 10px; padding-top: 10px; border-top: 1px solid var(--border);
    font-size: 0.84rem; color: var(--muted); white-space: pre-wrap; word-break: break-word;
    display: none;
  }
  .trow.expanded .trow-body { display: block; }

  table.rel-table {
    width: 100%; border-collapse: collapse; background: var(--surface);
    border: 1px solid var(--border); border-radius: var(--radius); overflow: hidden;
  }
  table.rel-table th, table.rel-table td {
    padding: 10px 12px; border-bottom: 1px solid var(--border); text-align: left; font-size: 0.86rem;
  }
  table.rel-table th { background: var(--surface-2); font-size: 0.76rem; text-transform: uppercase; color: var(--muted); }

  .drawer-backdrop {
    position: fixed; inset: 0; background: rgba(0,0,0,0.55); z-index: 40; display: none; justify-content: flex-end;
  }
  .drawer-backdrop.open { display: flex; }
  .drawer {
    width: min(720px, 96vw); height: 100%; background: var(--bg); border-left: 1px solid var(--border);
    padding: 20px; overflow-y: auto; display: flex; flex-direction: column; gap: 14px;
  }
  .drawer-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 12px; }
  .empty { text-align: center; padding: 36px; color: var(--muted); background: var(--surface); border-radius: var(--radius); border: 1px dashed var(--border); }
  .hidden { display: none !important; }
</style>
</head>
<body>
<header>
  <div class="brand">
    <h1>Rekkit Ticket Board</h1>
    <span class="pill" id="branch-pill">main</span>
  </div>
  <div class="meta-bar">
    <span id="build-meta"></span>
    <a id="repo-link" target="_blank" rel="noopener">GitHub Repo</a>
    <button class="btn" id="theme-btn" type="button">Light / Dark</button>
  </div>
</header>

<main>
  <section class="kpis" id="kpis"></section>

  <nav class="tabs">
    <button class="tab active" data-tab="mods">Mod Board <span class="cnt" id="cnt-mods">0</span></button>
    <button class="tab" data-tab="tickets">All Tickets <span class="cnt" id="cnt-tickets">0</span></button>
    <button class="tab" data-tab="release">Horizon Release Gates <span class="cnt" id="cnt-release">0</span></button>
  </nav>

  <section id="panel-mods">
    <div class="toolbar">
      <input class="search" id="mod-search" placeholder="Search mods by Rust name, original ID, or notes...">
      <div class="pills" id="mod-state-pills"></div>
      <select class="filter-sel" id="mod-wave-sel">
        <option value="all">All waves</option>
        <option value="core">Core</option>
        <option value="1">Wave 1</option>
        <option value="2">Wave 2</option>
        <option value="3">Wave 3</option>
        <option value="4">Wave 4</option>
      </select>
    </div>
    <div class="grid" id="mods-grid"></div>
  </section>

  <section id="panel-tickets" class="hidden">
    <div class="toolbar">
      <input class="search" id="ticket-search" placeholder="Search tickets by title, slug, label, or description...">
      <select class="filter-sel" id="t-status">
        <option value="active_all">Open + In Progress + Blocked</option>
        <option value="all">All statuses</option>
        <option value="open">Open</option>
        <option value="in_progress">In Progress</option>
        <option value="blocked">Blocked</option>
        <option value="deferred">Deferred</option>
        <option value="closed">Closed</option>
      </select>
      <select class="filter-sel" id="t-type">
        <option value="all">All types</option>
        <option value="bug">Bug</option>
        <option value="feature">Feature</option>
        <option value="task">Task</option>
        <option value="story">Story</option>
        <option value="epic">Epic</option>
        <option value="improvement">Improvement</option>
        <option value="chore">Chore</option>
      </select>
      <select class="filter-sel" id="t-priority">
        <option value="all">All priorities</option>
        <option value="high">High</option>
        <option value="normal">Normal</option>
        <option value="low">Low</option>
      </select>
      <select class="filter-sel" id="t-epic">
        <option value="all">All mods / epics</option>
      </select>
    </div>
    <div class="meta-bar" style="margin-bottom:10px;"><span id="ticket-count-label"></span></div>
    <div class="ticket-list" id="tickets-list"></div>
    <div style="text-align:center;margin-top:14px;">
      <button class="btn hidden" id="load-more-btn" type="button">Load 50 more</button>
    </div>
  </section>

  <section id="panel-release" class="hidden">
    <table class="rel-table">
      <thead>
        <tr>
          <th>Mod</th>
          <th>Brand Renamed</th>
          <th>26.4.1 Hooks</th>
          <th>Screenshots (&le;1 MiB)</th>
          <th>Human Approved</th>
          <th>Horizon PR Gate</th>
        </tr>
      </thead>
      <tbody id="release-tbody"></tbody>
    </table>
  </section>
</main>

<div class="drawer-backdrop" id="drawer-backdrop">
  <div class="drawer">
    <div class="drawer-head">
      <div>
        <h2 id="d-title" style="margin:0 0 4px;"></h2>
        <div class="card-id" id="d-sub"></div>
      </div>
      <button class="btn" id="drawer-close" type="button">Close</button>
    </div>
    <div class="badges" id="d-badges"></div>
    <div id="d-steps" class="steps"></div>
    <div class="pills" id="d-filter-pills"></div>
    <div class="ticket-list" id="d-tickets"></div>
  </div>
</div>

<script id="board-data" type="application/json">__BOARD_DATA_JSON__</script>
<script>
(() => {
  const DATA = JSON.parse(document.getElementById("board-data").textContent);
  const REPO_URL = "https://github.com/" + DATA.meta.repo;
  const BRANCH = DATA.meta.branch || "main";

  const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({
    "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"
  }[c]));

  // Header & Theme
  document.getElementById("branch-pill").textContent = BRANCH + " @ " + DATA.meta.sha;
  document.getElementById("build-meta").textContent = "Updated " + DATA.meta.built_at;
  const rl = document.getElementById("repo-link");
  rl.href = REPO_URL;

  const savedTheme = localStorage.getItem("rekkit-theme");
  if (savedTheme) document.documentElement.setAttribute("data-theme", savedTheme);
  document.getElementById("theme-btn").onclick = () => {
    const cur = document.documentElement.getAttribute("data-theme") === "light" ? "dark" : "light";
    document.documentElement.setAttribute("data-theme", cur);
    localStorage.setItem("rekkit-theme", cur);
  };

  // KPIs
  const S = DATA.summary;
  const pct = S.tickets_total ? Math.round((S.tickets_closed / S.tickets_total) * 100) : 0;
  document.getElementById("kpis").innerHTML = [
    { l: "Mods / Epics", v: S.mods_total, s: `${S.mods_active} active · ${S.mods_blocked} blocked · ${S.mods_done} done` },
    { l: "Horizon PR Ready", v: S.mods_horizon_ready, s: "Approved + screenshots verified" },
    { l: "Open Tickets", v: S.tickets_open, s: `${S.tickets_in_progress} in progress · ${S.tickets_blocked} blocked` },
    { l: "Closed Tickets", v: S.tickets_closed, s: `${pct}% of ${S.tickets_total} total issues` },
  ].map(k => `<div class="kpi"><div class="label">${esc(k.l)}</div><div class="val">${esc(k.v)}</div><div class="sub">${esc(k.s)}</div></div>`).join("");

  document.getElementById("cnt-mods").textContent = DATA.mods.length;
  document.getElementById("cnt-tickets").textContent = DATA.issues.length;
  const relMods = DATA.mods.filter(m => m.release.brand_approved || m.release.has_hooks || m.release.screenshots.length > 0);
  document.getElementById("cnt-release").textContent = relMods.length;

  // Tabs
  document.querySelectorAll(".tab").forEach(btn => {
    btn.onclick = () => {
      document.querySelectorAll(".tab").forEach(b => b.classList.remove("active"));
      btn.classList.add("active");
      const tab = btn.dataset.tab;
      ["mods", "tickets", "release"].forEach(p => {
        document.getElementById("panel-" + p).classList.toggle("hidden", p !== tab);
      });
    };
  });

  // Mod Board
  let modStateFilter = "all";
  const statePills = [
    ["all", "All"],
    ["horizon", "Horizon Ready"],
    ["active", "Active"],
    ["blocked", "Blocked"],
    ["queued", "Queued"],
    ["done", "Done"],
  ];
  const pillsEl = document.getElementById("mod-state-pills");
  function renderStatePills() {
    pillsEl.innerHTML = statePills.map(([k, lbl]) =>
      `<button class="fpill ${modStateFilter === k ? "active" : ""}" data-k="${k}">${esc(lbl)}</button>`
    ).join("");
    pillsEl.querySelectorAll("button").forEach(b => {
      b.onclick = () => { modStateFilter = b.dataset.k; renderStatePills(); renderMods(); };
    });
  }

  function stepStripHtml(steps) {
    return DATA.steps.map(st => {
      const info = steps[String(st.num)] || { status: "open", done: 0, total: 0 };
      const title = `${st.num}. ${st.name}: ${info.status}` + (info.total ? ` (${info.done}/${info.total})` : "");
      return `<div class="st ${esc(info.status)}" title="${esc(title)}">${st.num}</div>`;
    }).join("");
  }

  function renderMods() {
    const q = document.getElementById("mod-search").value.trim().toLowerCase();
    const w = document.getElementById("mod-wave-sel").value;
    const filtered = DATA.mods.filter(m => {
      if (modStateFilter === "horizon" && !m.release.horizon_ready) return false;
      if (modStateFilter !== "all" && modStateFilter !== "horizon" && m.state !== modStateFilter) return false;
      if (w !== "all" && String(m.wave) !== w) return false;
      if (q) {
        const hay = `${m.display_name} ${m.mod_id} ${m.notes} ${m.epic_id}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });

    const grid = document.getElementById("mods-grid");
    if (!filtered.length) {
      grid.innerHTML = `<div class="empty">No mods match this filter.</div>`;
      return;
    }
    grid.innerHTML = filtered.map(m => {
      const pctM = m.total_tickets ? Math.round((m.closed_tickets / m.total_tickets) * 100) : (m.state === "done" ? 100 : 0);
      const badges = [
        `<span class="badge b-${esc(m.state)}">${esc(m.state)}</span>`,
        `<span class="badge b-queued">W${esc(m.wave)} · ${esc(m.tier)}</span>`,
      ];
      if (m.release.horizon_ready) badges.push(`<span class="badge b-horizon">Horizon PR Ready</span>`);
      else if (m.release.screenshots.length) badges.push(`<span class="badge b-ok">${m.release.screenshots.length} shot(s)</span>`);
      if (m.open_bugs > 0) badges.push(`<span class="badge b-bug">${m.open_bugs} open bug(s)</span>`);

      return `<div class="card" data-epic="${esc(m.epic_id)}">
        <div class="card-head">
          <div>
            <div class="card-title">${esc(m.display_name)}</div>
            <div class="card-id">${esc(m.mod_id)}</div>
          </div>
          <div class="badges">${badges.join("")}</div>
        </div>
        <div>
          <div class="pbar"><span style="width:${pctM}%"></span></div>
          <div class="pmeta" style="margin-top:4px;">
            <span>${m.closed_tickets} / ${m.total_tickets} tickets closed</span>
            <span>${pctM}%</span>
          </div>
        </div>
        <div class="steps">${stepStripHtml(m.steps)}</div>
      </div>`;
    }).join("");

    grid.querySelectorAll(".card").forEach(card => {
      card.onclick = () => openDrawer(card.dataset.epic);
    });
  }

  // Ticket row template
  function ticketRowHtml(t) {
    const ghUrl = `${REPO_URL}/blob/${BRANCH}/issues/${encodeURIComponent(t.id)}/item.md`;
    const blockedHtml = t.blocked_by.length ? `<div><strong>Blocked by:</strong> ${t.blocked_by.map(esc).join(", ")}</div>` : "";
    const labelsHtml = t.labels.length ? `<div style="margin-top:4px;"><strong>Labels:</strong> ${t.labels.map(esc).join(", ")}</div>` : "";
    return `<div class="trow">
      <div class="trow-top">
        <div class="trow-left">
          <span class="badge b-${esc(t.status)}">${esc(t.status.replace("_", " "))}</span>
          <span class="badge b-${esc(t.type)}">${esc(t.type)}</span>
          ${t.priority === "high" ? `<span class="badge b-high">high</span>` : ""}
          <span class="trow-title">${esc(t.title)}</span>
          ${t.epic_name ? `<span class="badge b-queued">${esc(t.epic_name)}</span>` : ""}
        </div>
        <div class="trow-slug">${esc(t.id)}</div>
      </div>
      <div class="trow-body">
        ${t.description ? esc(t.description) + "\n\n" : ""}
        ${blockedHtml}${labelsHtml}
        <div style="margin-top:6px;">
          Updated: ${esc(t.updated || t.created || "—")} ·
          <a href="${ghUrl}" target="_blank" rel="noopener">View on GitHub ↗</a>
        </div>
      </div>
    </div>`;
  }

  function bindExpand(container) {
    container.querySelectorAll(".trow-top").forEach(top => {
      top.onclick = () => top.parentElement.classList.toggle("expanded");
    });
  }

  // Drawer for a mod
  let curDrawerEpic = null;
  let drawerFilter = "active";
  const backdrop = document.getElementById("drawer-backdrop");
  document.getElementById("drawer-close").onclick = () => backdrop.classList.remove("open");
  backdrop.onclick = (e) => { if (e.target === backdrop) backdrop.classList.remove("open"); };

  function openDrawer(epicId) {
    const m = DATA.mods.find(x => x.epic_id === epicId);
    if (!m) return;
    curDrawerEpic = epicId;
    drawerFilter = "active";
    document.getElementById("d-title").textContent = m.display_name;
    document.getElementById("d-sub").textContent = `${m.mod_id} · ${m.path} · epic: ${m.epic_id}`;
    const b = [
      `<span class="badge b-${esc(m.state)}">${esc(m.state)}</span>`,
      `<span class="badge b-queued">Wave ${esc(m.wave)} · ${esc(m.tier)}</span>`,
      m.release.brand_approved ? `<span class="badge b-ok">Renamed</span>` : `<span class="badge b-queued">Not renamed</span>`,
      m.release.screenshots.length ? `<span class="badge b-ok">${m.release.screenshots.length} screenshot(s)</span>` : `<span class="badge b-queued">0 screenshots</span>`,
      m.release.human_approved ? `<span class="badge b-horizon">Human approved (${esc(m.release.human_approved_at || "yes")})</span>` : `<span class="badge b-queued">Awaiting human test</span>`,
    ];
    document.getElementById("d-badges").innerHTML = b.join("");
    document.getElementById("d-steps").innerHTML = stepStripHtml(m.steps);
    renderDrawerTickets();
    backdrop.classList.add("open");
  }

  function renderDrawerTickets() {
    const m = DATA.mods.find(x => x.epic_id === curDrawerEpic);
    if (!m) return;
    const all = DATA.issues.filter(i => i.type !== "epic" && (i.mod_id === m.mod_id || i.epic === m.epic_id));
    const pills = [
      ["active", `Open (${all.filter(x => x.status !== "closed" && x.status !== "deferred").length})`],
      ["closed", `Closed (${all.filter(x => x.status === "closed").length})`],
      ["all", `All (${all.length})`],
    ];
    const pEl = document.getElementById("d-filter-pills");
    pEl.innerHTML = pills.map(([k, lbl]) =>
      `<button class="fpill ${drawerFilter === k ? "active" : ""}" data-k="${k}">${esc(lbl)}</button>`
    ).join("");
    pEl.querySelectorAll("button").forEach(b => {
      b.onclick = () => { drawerFilter = b.dataset.k; renderDrawerTickets(); };
    });

    const list = all.filter(x => {
      if (drawerFilter === "active") return x.status !== "closed" && x.status !== "deferred";
      if (drawerFilter === "closed") return x.status === "closed";
      return true;
    });
    const el = document.getElementById("d-tickets");
    el.innerHTML = list.length ? list.slice(0, 200).map(ticketRowHtml).join("") : `<div class="empty">No tickets in this bucket.</div>`;
    bindExpand(el);
  }

  // All Tickets explorer
  const epicSel = document.getElementById("t-epic");
  DATA.mods.forEach(m => {
    const opt = document.createElement("option");
    opt.value = m.mod_id;
    opt.textContent = `${m.display_name} (${m.mod_id})`;
    epicSel.appendChild(opt);
  });

  let ticketLimit = 50;
  function renderTickets(resetLimit = false) {
    if (resetLimit) ticketLimit = 50;
    const q = document.getElementById("ticket-search").value.trim().toLowerCase();
    const st = document.getElementById("t-status").value;
    const ty = document.getElementById("t-type").value;
    const pr = document.getElementById("t-priority").value;
    const ep = document.getElementById("t-epic").value;

    const filtered = DATA.issues.filter(i => {
      if (st === "active_all" && !["open", "in_progress", "blocked"].includes(i.status)) return false;
      if (st !== "all" && st !== "active_all" && i.status !== st) return false;
      if (ty !== "all" && i.type !== ty) return false;
      if (pr !== "all" && i.priority !== pr) return false;
      if (ep !== "all" && i.mod_id !== ep && !i.labels.includes("mod:" + ep)) return false;
      if (q) {
        const hay = `${i.title} ${i.id} ${i.epic_name} ${i.labels.join(" ")} ${i.description}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });

    document.getElementById("ticket-count-label").textContent =
      `Showing ${Math.min(ticketLimit, filtered.length)} of ${filtered.length} matching tickets`;
    const listEl = document.getElementById("tickets-list");
    listEl.innerHTML = filtered.length
      ? filtered.slice(0, ticketLimit).map(ticketRowHtml).join("")
      : `<div class="empty">No tickets match these filters.</div>`;
    bindExpand(listEl);

    const moreBtn = document.getElementById("load-more-btn");
    moreBtn.classList.toggle("hidden", filtered.length <= ticketLimit);
  }

  document.getElementById("load-more-btn").onclick = () => { ticketLimit += 50; renderTickets(false); };
  ["ticket-search", "t-status", "t-type", "t-priority", "t-epic"].forEach(id => {
    document.getElementById(id).addEventListener("input", () => renderTickets(true));
    document.getElementById(id).addEventListener("change", () => renderTickets(true));
  });

  // Horizon Release Table
  const yn = (ok, text) => `<span class="badge ${ok ? "b-ok" : "b-queued"}">${esc(text)}</span>`;
  document.getElementById("release-tbody").innerHTML = relMods.map(m => {
    const r = m.release;
    return `<tr>
      <td><strong>${esc(m.display_name)}</strong><div class="card-id">${esc(m.mod_id)}</div></td>
      <td>${yn(r.brand_approved, r.brand_approved ? "Approved" : "Pending")}</td>
      <td>${yn(r.has_hooks, r.has_hooks ? "26.4.1 hooks" : "Missing")}</td>
      <td>${yn(r.screenshots.length > 0, r.screenshots.length ? r.screenshots.length + " verified" : "0")}</td>
      <td>${yn(r.human_approved, r.human_approved ? (r.human_approved_at || "Approved") : "Needs test")}</td>
      <td>${r.horizon_ready ? `<span class="badge b-horizon">READY FOR PR</span>` : `<span class="badge b-queued">HOLD</span>`}</td>
    </tr>`;
  }).join("") || `<tr><td colspan="6" class="empty">No mods with release metadata yet.</td></tr>`;

  document.getElementById("mod-search").addEventListener("input", renderMods);
  document.getElementById("mod-wave-sel").addEventListener("change", renderMods);

  renderStatePills();
  renderMods();
  renderTickets(true);
})();
</script>
</body>
</html>
"""


def render_site(data: dict[str, Any], out_dir: Path) -> None:
    out_dir.mkdir(parents=True, exist_ok=True)
    # Escape `</script>` defensively so issue bodies can never break the inline script tag
    json_payload = json.dumps(data, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/")
    html_out = HTML_TEMPLATE.replace("__BOARD_DATA_JSON__", json_payload)
    (out_dir / "index.html").write_text(html_out, encoding="utf-8")
    (out_dir / "board-data.json").write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    (out_dir / ".nojekyll").write_text("", encoding="utf-8")


def main() -> int:
    ap = argparse.ArgumentParser(description="Build static Rekkit ticket board site for GitHub Pages.")
    ap.add_argument("--out", default=str(ROOT / "target" / "board-site"), help="Output directory (default: target/board-site)")
    ap.add_argument("--repo", default=None, help="GitHub owner/repo slug for issue links")
    args = ap.parse_args()

    out_dir = Path(args.out)
    data = build_board_data(args.repo)
    render_site(data, out_dir)
    s = data["summary"]
    idx = out_dir / "index.html"
    print(
        f"Built board site in {out_dir} ({idx.stat().st_size:,} bytes): "
        f"{s['mods_total']} mods ({s['mods_horizon_ready']} Horizon-ready), "
        f"{s['tickets_total']} tickets ({s['tickets_open']} open, {s['tickets_closed']} closed)."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
