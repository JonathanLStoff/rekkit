#!/usr/bin/env python3
"""Tests of the guard's session records and of its stop gate: python scripts/fleet/test_guard.py [-v]

Everything runs in a temporary folder, never on the live records. The hook processes are this file started
with `hook <folder> <check>`: guard.py with its folders pointed at the temporary one. ROUNDS=<n> repeats the
parallel test (default 5)."""

from __future__ import annotations

import contextlib
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import guard  # noqa: E402
import tracker  # noqa: E402

AGENT = "agent0test"
ROUNDS = int(os.environ.get("ROUNDS") or 5)
UGLY = "fn  ugly( ){}\n"
CLEAN = "fn clean() {}\n"


def point_at(folder: Path) -> list:
    """Patches that move all the guard reads and writes into `folder`."""
    fleet = folder / "target" / "fleet"
    return [mock.patch.object(guard, "ROOT", folder), mock.patch.object(guard, "MAIN", folder),
            mock.patch.object(guard, "STATE", folder / "target" / "agent-gate"),
            mock.patch.object(guard, "STOP_FILE", folder / "target" / "fleet.stop"),
            mock.patch.object(guard, "JOURNAL", fleet / "journal.jsonl"),
            mock.patch.object(tracker, "INBOX", fleet / "inbox"), mock.patch.object(tracker, "STATE_DIRS", [fleet]),
            mock.patch.object(tracker, "ISSUES_DIR", folder / "issues"),
            mock.patch.object(guard, "flat_mode", lambda: False)]


def brief_command(*beads: str) -> str:
    return "; ".join(f"make fleet-task BEAD={b} ROLE=domain-builder" for b in beads)


class GuardTest(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp(prefix="guard-test-")).resolve()
        self.addCleanup(shutil.rmtree, self.dir, ignore_errors=True)
        for patch in point_at(self.dir):
            patch.start()
            self.addCleanup(patch.stop)
        self.record = guard.STATE / f"{AGENT}.json"

    def payload(self, agent: str | None = AGENT, **more) -> dict:
        return {"session_id": "main0test", **({"agent_id": agent} if agent else {}), **more}

    def hook(self, check: str, payload: dict) -> subprocess.Popen:
        p = subprocess.Popen([sys.executable, __file__, "hook", str(self.dir), check], stdin=subprocess.PIPE,
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding="utf-8")
        p.stdin.write(json.dumps(payload))
        p.stdin.close()
        p.stdin = None
        return p

    def saved(self) -> dict:
        return json.loads(self.record.read_text(encoding="utf-8"))

    def save_record(self, **fields) -> str:
        guard.STATE.mkdir(parents=True, exist_ok=True)
        text = json.dumps(fields)
        self.record.write_text(text, encoding="utf-8")
        return text


class Records(GuardTest):
    def test_two_copies_changed_at_once_keep_both_changes(self):
        a, b = guard.Session(self.payload()), guard.Session(self.payload())
        a.tasks.append("mod-one")
        a.reads["x.rs||"] = 1.0
        a.save()
        b.tasks.append("mod-two")
        b.touched.add("mods/two")
        b.save()
        now = guard.Session(self.payload())
        self.assertEqual(now.tasks, ["mod-one", "mod-two"])
        self.assertEqual((now.reads, now.touched), ({"x.rs||": 1.0}, {"mods/two"}))

    def test_parallel_hooks_lose_no_ticket(self):
        for n in range(ROUNDS):
            beads = [f"mod-{n}-{i}" for i in range(12)]
            hooks = [self.hook("shell", self.payload(tool_input={"command": brief_command(b)})) for b in beads]
            for p in hooks:
                _, err = p.communicate(timeout=60)
                self.assertEqual((p.returncode, err), (0, ""))
            self.assertEqual(sorted(set(beads) - set(self.saved()["tasks"])), [], f"round {n}")
        self.assertEqual(len(self.saved()["tasks"]), 12 * ROUNDS)
        self.assertEqual(list(guard.STATE.glob("*.tmp")), [])

    def test_every_ticket_of_one_command_is_recorded(self):
        guard.check_shell(self.payload(tool_input={"command": brief_command("mod-one", "mod-two", "mod-three")}))
        self.assertEqual(self.saved()["tasks"], ["mod-one", "mod-two", "mod-three"])
        self.assertEqual(self.saved()["role"], "domain-builder")

    def test_a_record_being_written_is_waited_for(self):
        text = self.save_record(tasks=["mod-one", "mod-two"], role="domain-builder")
        self.record.write_text(text[:20], encoding="utf-8")  # what a write without a replace shows for a moment
        writer = threading.Timer(0.03, lambda: self.record.write_text(text, encoding="utf-8"))
        writer.start()
        guard.Session(self.payload()).seen()
        writer.join()
        self.assertEqual(self.saved()["tasks"], ["mod-one", "mod-two"])

    def test_a_record_that_stays_damaged_stops_nobody(self):
        for damage in ("", '{"tasks": ["mod-o', "[1]"):
            self.save_record()
            self.record.write_text(damage, encoding="utf-8")
            started = time.monotonic()
            guard.check_shell(self.payload(tool_input={"command": brief_command("mod-new")}))
            self.assertLess(time.monotonic() - started, 2)
            self.assertEqual(self.saved()["tasks"], ["mod-new"])

    def test_readers_never_see_a_part_of_a_record(self):
        self.save_record(tasks=["mod-one"], reads={f"file{i}||": 1.0 for i in range(3000)})
        stop, seen = threading.Event(), []

        def read():
            while not stop.is_set():
                seen.append(guard.Session(self.payload()).tasks)
        readers = [threading.Thread(target=read) for _ in range(2)]
        for t in readers:
            t.start()
        with contextlib.redirect_stderr(io.StringIO()) as err:
            for n in range(60):
                s = guard.Session(self.payload())
                s.runs.append(f"run {n}")
                s.save()
        stop.set()
        for t in readers:
            t.join()
        self.assertEqual((err.getvalue(), self.saved()["runs"]), ("", [f"run {n}" for n in range(60)]))
        self.assertTrue(seen)
        self.assertEqual([s for s in seen if s != ["mod-one"]], [])

    def test_a_record_nobody_can_read_is_not_overwritten(self):
        text = self.save_record(tasks=["mod-one"])
        with mock.patch.object(Path, "read_text", side_effect=PermissionError("in use")), \
                contextlib.redirect_stderr(io.StringIO()) as err:
            guard.Session(self.payload()).seen()
        self.assertEqual(self.record.read_text(encoding="utf-8"), text)
        self.assertIn("not saved", err.getvalue())

    def test_a_conductor_starting_clears_its_tickets(self):
        self.save_record(tasks=["mod-one"], role="scout", idle_stops=3)
        late = guard.Session(self.payload())  # read before the start, saved after it
        with mock.patch.object(guard, "mod_named", lambda name: name):
            guard.check_shell(self.payload(tool_input={"command": "make fleet-start MOD=somemod"}))
        late.tasks.append("mod-late")
        late.save()
        now = self.saved()
        self.assertEqual((now["fleet"], now["fleets"]), ("somemod", ["somemod"]))
        self.assertEqual((now["tasks"], now["role"], now["idle_stops"]), ([], None, 0))

    def test_lists_and_counters_shrink(self):
        self.save_record(fleet="a", fleets=["a", "b"], idle_stops=4, reads={"x||": 1}, runs=["make spec-toc MOD=a"])
        s = guard.Session(self.payload())
        s.fleets, s.fleet, s.idle_stops, s.reads, s.runs = ["b"], "b", 0, {}, []
        s.save()
        now = self.saved()
        self.assertEqual((now["fleets"], now["fleet"], now["idle_stops"]), (["b"], "b", 0))
        self.assertEqual((now["reads"], now["runs"]), ({}, []))

    def test_a_field_of_another_version_is_kept(self):
        self.save_record(tasks=["mod-one"], context=123)
        guard.Session(self.payload()).seen()
        self.assertEqual(self.saved()["context"], 123)

    def holder(self) -> subprocess.Popen:
        """A process that holds the record's lock until it is killed."""
        p = subprocess.Popen([sys.executable, __file__, "hold", str(self.dir)], stdout=subprocess.PIPE, text=True)
        self.addCleanup(p.stdout.close)
        self.addCleanup(p.wait)
        self.addCleanup(p.kill)
        self.assertEqual(p.stdout.readline().strip(), "held")
        return p

    def test_a_killed_holder_leaves_no_lock(self):
        holder = self.holder()
        holder.kill()
        holder.wait()
        with guard.record_lock(AGENT) as held:
            self.assertTrue(held)

    def test_a_holder_that_hangs_delays_a_hook_only_shortly(self):
        self.holder()
        started = time.monotonic()
        guard.check_shell(self.payload(tool_input={"command": brief_command("mod-one")}))
        self.assertLess(time.monotonic() - started, 3 * guard.LOCK_WAIT)
        self.assertEqual(self.saved()["tasks"], ["mod-one"])

    def test_another_session_does_not_wait_for_the_lock(self):
        self.holder()
        started = time.monotonic()
        guard.Session(self.payload("agent1test")).seen()
        self.assertLess(time.monotonic() - started, guard.LOCK_WAIT)


@unittest.skipUnless(shutil.which("rustfmt"), "no rustfmt")
class OwnFiles(GuardTest):
    def setUp(self):
        super().setUp()
        self.src = self.dir / "mods" / "some" / "src"
        self.src.mkdir(parents=True)
        (self.dir / "mods" / "some" / "Cargo.toml").write_text('[package]\nname = "some"\nedition = "2021"\n')
        checks = mock.patch.object(guard, "run_checks", return_value=([], ""))
        self.run_checks = checks.start()
        self.addCleanup(checks.stop)

    def write(self, name: str, text: str, agent: str | None = AGENT) -> Path:
        path = self.src / name
        self.assertIsNone(guard.check_paths(self.payload(agent, tool_name="Write", tool_input={"file_path": str(path)})))
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(text.encode())
        return path

    def gate(self, agent: str | None = AGENT, **more) -> str | None:
        return guard.gate(self.payload(agent, **more), None)

    def fix(self, reason: str) -> None:
        """Run the commands the refusal gives, as an agent would."""
        bash = shutil.which("bash")
        if sys.platform == "win32" and (git := shutil.which("git")):  # not System32's bash, which is WSL's
            bash = next((str(b) for up in Path(git).parents if (b := up / "bin" / "bash.exe").is_file()), bash)
        commands = [line.strip() for line in reason.splitlines() if line.startswith("  ")]
        self.assertTrue(commands)
        for command in commands:
            self.assertIsNone(guard.check_shell(self.payload(tool_input={"command": command})))
            subprocess.run([bash, "-c", command], check=True, cwd=self.dir)

    def test_own_unformatted_file_is_refused_by_name(self):
        mine = self.write("mine.rs", UGLY)
        self.write("fine.rs", CLEAN)
        reason = self.gate()
        self.assertIn(mine.as_posix(), reason)
        self.assertIn("rustfmt --edition 2021", reason)
        self.assertNotIn("fine.rs", reason)
        self.fix(reason)
        self.assertIsNone(self.gate())
        self.run_checks.assert_not_called()

    def test_the_hook_process_refuses_the_stop(self):
        mine = self.write("mine.rs", UGLY)
        p = self.hook("gate", self.payload(hook_event_name="SubagentStop"))
        _, err = p.communicate(timeout=60)
        self.assertEqual(p.returncode, 2)
        self.assertIn(mine.as_posix(), err)

    def test_another_agents_file_is_not(self):
        self.write("mine.rs", CLEAN)
        self.write("theirs.rs", UGLY, "agent1test")
        self.assertIsNone(self.gate())
        self.assertIn("theirs.rs", self.gate("agent1test"))

    def test_another_agents_child_module_is_neither_reported_nor_changed(self):
        self.write("lib.rs", "mod theirs;\n\n" + CLEAN)
        theirs = self.write("theirs.rs", UGLY, "agent1test")
        self.assertIsNone(self.gate())
        self.write("lib.rs", "#[cfg(test)] mod theirs;\n" + UGLY)
        reason = self.gate()
        self.assertIn("lib.rs", reason)
        self.assertNotIn("theirs.rs", reason)
        self.fix(reason)
        self.assertIsNone(self.gate())
        self.assertEqual(theirs.read_text(), UGLY)
        self.assertEqual(sorted(p.name for p in self.src.iterdir()), ["lib.rs", "theirs.rs"])

    def test_an_agent_with_tickets_is_checked_too(self):
        guard.check_shell(self.payload(tool_input={"command": brief_command("mod-one")}))
        self.write("mine.rs", UGLY)
        reason = self.gate()
        self.assertIn("report on mod-one", reason)
        self.assertIn("mine.rs", reason)
        tracker.INBOX.mkdir(parents=True)
        (tracker.INBOX / "mod-one.json").write_text("{}")
        reason = self.gate()
        self.assertNotIn("report on", reason)
        self.assertIn("mine.rs", reason)
        self.write("mine.rs", CLEAN)
        self.assertIsNone(self.gate())

    def test_a_file_that_does_not_parse_is_refused_with_the_error(self):
        self.write("mine.rs", "fn broken( {\n")
        reason = self.gate()
        self.assertIn("mine.rs", reason)
        self.assertIn("unclosed delimiter", reason)

    def test_deleted_files_and_files_of_no_crate_are_skipped(self):
        self.write("gone.rs", UGLY).unlink()
        self.write("../../../tmp/scratch.rs", UGLY)
        self.assertIsNone(self.gate())

    def test_the_crates_edition_and_settings_count(self):
        hooks = self.dir / "mods" / "some" / "hooks"
        hooks.mkdir()
        (hooks / "Cargo.toml").write_text('[package]\nname = "h"\nedition = "2024"\n')
        (hooks / "rustfmt.toml").write_text("hard_tabs = true\n")
        self.write("../hooks/src/a.rs", "fn a() {\n    b()\n}\n")
        self.assertIn("rustfmt --edition 2024", self.gate())
        self.write("../hooks/src/a.rs", "fn a() {\n\tb()\n}\n")
        self.assertIsNone(self.gate())

    def test_windows_line_ends_are_no_fault(self):
        self.write("mine.rs", CLEAN.replace("\n", "\r\n"))
        self.assertIsNone(self.gate())

    def test_an_agent_over_its_budget_may_stop(self):
        # Every command but its notes and report is refused by then, rustfmt too.
        guard.check_shell(self.payload(tool_input={"command": brief_command("mod-one")}))
        self.write("mine.rs", UGLY)
        with mock.patch.object(guard, "context_tokens", return_value=guard.TASK_TOKENS + 1):
            self.assertIn("report on mod-one", self.gate())
            tracker.INBOX.mkdir(parents=True)
            (tracker.INBOX / "mod-one.json").write_text("{}")
            self.assertIsNone(self.gate())

    def test_a_main_sessions_gate_is_unchanged(self):
        self.write("mine.rs", UGLY, None)
        self.assertIsNone(self.gate(None))
        self.run_checks.assert_called_once_with({"mods/some"})
        self.run_checks.return_value = (["mods/some"], "the log")
        self.assertEqual(self.gate(None), "Checks fail for mods/some; fix them before stopping.\nthe log")


def main() -> int:
    if sys.argv[1:2] and sys.argv[1] in ("hook", "hold"):
        for patch in point_at(Path(sys.argv[2])):
            patch.start()
        if sys.argv[1] == "hold":
            guard.STATE.mkdir(parents=True, exist_ok=True)
            with guard.record_lock(AGENT):
                print("held", flush=True)
                time.sleep(60)
            return 0
        sys.argv = ["guard.py", sys.argv[3], "--format", "claude"]
        return guard.main()
    unittest.main()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
