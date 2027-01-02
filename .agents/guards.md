# What the guards refuse, and what to do instead

The hooks (`scripts/fleet/guard.py`) check every command, read, edit and agent start. While three mods were ported on 2026-12-28 and 29 they refused about 350 calls. Those are below, most frequent first; the count is from those two days.

**A refused command did nothing at all.** The guard reads the whole command before it starts, so one refused part (a `git status` at the end) also stops every edit, commit and test before it. This cost the most: agents went on as if the first half had run. Put anything from this list in a call of its own, and after a refusal run the rest again.

**It matches text, not meaning.** A refused word counts anywhere in the command, also in a commit message, an `echo` or a search pattern. Text in a heredoc is not looked at.

| Refused | Count | Instead |
|---|---:|---|
| `grep -A`, `-B` or `-C` above 2 lines | 65 | `grep -n` for the line, then `sed -n '120,160p' <file>`: one call, `;` between them, when you can guess the range |
| Reading or searching `scripts/`, the `Makefile`, `.agents/reference.md` or `.agents/fleet-plan.md`, also with `cat`, `sed`, `grep` or `git show` | 95 | The commands below; `make help`; `<script> --help`; `make fleet-tickets SCHEMA=1` and `make contract-check SCHEMA=1` for the file formats. If the tool itself is broken, say so in your report: a tooling fix is not a role's work |
| More than 400 lines of one file in one read | 62 | `grep -n '^pub \|^    pub fn\|^impl\|^mod ' <file>` for a map, then `offset` and `limit`. A contract: `grep -n '"name"' <file>` first |
| `git status`; `git diff` without a path; `git log -p` | 26 | `git diff --stat`, `git diff -- <path>`, `git diff --name-only`. The release-clerk may use all three |
| A `**` glob without a folder to search in | 20 | Give the tool's `path` (`mods/<id>/hooks/src`) and a pattern inside it |
| `git submodule` in any form, also the harmless `status` | 17 | `git ls-tree HEAD horizon` (the pinned commit), `git -C horizon rev-parse HEAD` (what is checked out). In a worktree `horizon/` is empty on purpose: `$(python scripts/checkout.py path horizon)` is where it is |
| `grep` or the search tool on a spec (`planning/mods/<id>.md`) | 26 | `make spec-toc MOD=<id>`, then `make spec-show MOD=<id> SECTION="<heading>"` |
| Searching the decompiled Java, or over 200 lines of it in one read | 9 | `make java-find DIR=<d> TEXT=<name>`; `make java-outline DIR=<d> GREP=<name>`, then `make java-show DIR=<d> MEMBER=<Class#method>` |
| `find` deeper than one level, `ls -R`, `tree` | 10 | `ls <dir>`; the search tool inside one folder |
| The same `make java-show`, `spec-show`, `skill-show`... twice in a session | 4 | It is still in your context, further up |
| `issuectl` in a role subagent | 3 | Your report's `follow_ups` and `notes` |
| `git push`, `gh release`, `minisign`, `git reset --hard`, `--force`, `rm -rf`, and git in `horizon/` that does more than read | 2 | A person does these. For a temporary folder of your own: `rm -r <folder>` |

Who is held to it: a role agent is refused; a conductor is refused the pushes and deletes, the reads over 400 lines (200 of Java), and is only warned about the rest; a session that neither conducts nor has a ticket meets only those same refusals.

## When you stop

- **A subagent in Claude Code** may stop when every ticket it fetched has its report and the `.rs` files it wrote with the file tools are formatted, whether or not it has tickets. Only those files count, not another agent's and not the modules they name. A refusal gives the exact `rustfmt` command: run that one, not `cargo fmt`, which also changes other agents' files. Clippy, the tests and the mod's checks do not run then; they are the conductor's (`make agent-gate MOD=<id>`). A file changed only by a shell command is not known to the gate. Past its budget an agent may run nothing, so only its reports count.
- **A main session** that neither conducts nor has a ticket: rustfmt, clippy, tests and checks of every mod it wrote in. A conductor: its mod is finished.

## The commands agents read scripts to learn

| To | Run |
|---|---|
| Build the game with a mod's code | `bash scripts/qa/native_build.sh <id>` (`a+b`: one game with both). It finds CMake and Java, takes its turn, and needs no compile when only data changed. The folder is then in `tmp/qa/bins_<id>.txt` |
| Build the version that ships, once, at the end | `bash scripts/qa/native_build.sh <id> --final` |
| Play some scenarios and read why they fail | `python scripts/qa/try.py <id> <run name> '<regex>'`, with `--drawn` for those with clicks, keys or photos |
| Explain a run that is over | `python scripts/qa/try.py --why <run name>` |
| Play what a change touches | `scripts/qa/affected.sh <id> "$(cat tmp/qa/bins_<id>.txt)" origin/main` |
| Play all scenarios without a screen | `scripts/qa/suite.sh "$(cat tmp/qa/bins_<id>.txt)" <prefix> <id> 3`, then `python scripts/qa/suite_report.py <prefix>` |
| Test the hooks crate | `make hooks-cargo MOD=<id> CMD="test"` |
| Check everything before a commit | `make agent-gate MOD=<id>` |

`python` is `py -3` on Windows, or `$(scripts/fleet/python.sh)`.
