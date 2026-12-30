# Rekkit agent rules

Rekkit ports Java Minecraft mods (Tekkit Classic 1.2.5, Direwolf20 1.4.7, Voltz 1.1.4, Agrarian Skies 2) to Rust mods for the Horizon engine. Every agent, in any tool, follows this file; `CLAUDE.md` and `GEMINI.md` only point here.

- **A role subagent** (started on a bead): your prompt, your role file and `make fleet-task BEAD=<id> ROLE=<role>` (your brief) are all you need. Do not read `.agents/start.md`, the fleet plan or the board.
- **The main session** (a person started you): do `.agents/start.md` now, without waiting to be told. Its rules for the main session and the conductor are part of these.

## Rules

- **Clean-room behavioral implementation (ProjectRed model).** Work from the behavior spec (`planning/mods/<id>.md`, via `make spec-show`) and never quote, paste, or cite obfuscated Java methods/identifiers in Rust code. Never write "Rust port of `<original>`" in mod READMEs or `horizon-registry.toml` (only compatible open-source licensed mods keep required upstream attribution). Keep open-source upstreams under their compatible license with `LICENSE.txt` + link; for All-Rights-Reserved upstreams, write strictly from gameplay behavior or MIT-licensed open-source successors (ProjectRed, ProjectE, TechReborn). Draw all replacement textures from scratch (never pixel-trace original PNGs or recolor Minecraft textures).
- **HARD RULE — NO COMMENTS IN CODE (EVER).** Never write `//`, `///`, `//!`, or `/* ... */` comments in Rust `.rs` files or `#` comments in mod `Cargo.toml` files. All notes, rationale, edge cases, and specs belong in tickets (`issues/`), never in code comments. `scripts/strip_code_comments.py`, `scripts/package_hooks.py`, and `scripts/graduate_mod_repo.py` enforce zero comments mechanically.
- **Read narrowly; every token you read is paid again on every later turn.** No folder sweeps (recursive listings, `find`, `tree`), no `git status`, `git log -p` or bare `git diff`, no grep over the Java or the spec, no reading `scripts/` or the `Makefile` to learn a command (`make help`, `<script> --help`), nothing read twice. A role subagent's hooks refuse these.
- **Find code with the MCP tools, not by exploring** (main session; when connected): `repomap` (`repo_map`, project_root an absolute path) for a ranked map of where symbols live, `fff` (`find_files`, `grep` with `definitions_only: true` for declarations, `multi_grep`) for files and symbols. The Java and the spec stay `make java-show` / `make spec-show` only.
- **Few turns.** A role subagent wraps up at 60 turns or 500k tokens billed (each call's fresh input, cached reads at a tenth): it appends its progress to `target/fleet/progress/<bead>.md` after each piece it finishes, then writes a partial report, and a fresh agent continues.
- Only edit paths you own (your role file says which). Report anything else.
- Shared code lives in `crates/rekkit_core`: use it instead of redefining energy, stacks, tanks, grids, side config, multiblocks or frequency keys. Copy `mods/example_mod`'s shapes; do not invent layouts.
- Never put `Cargo.toml` or `.rs` files under `mods/<id>/content/`. Never edit `horizon/` (a gap is a follow_up `horizon: ...`). Every native hook checks its own namespace (`<id>:`) before acting.
- **The port is the original.** Each block's and item's contract (`planning/mods/<id>.contract/<name>.json`, from the Java) gives its shape, facing, face sprites, GUI slots, sprite, stack size, durability and a scenario per attribute; a vanilla or swapped texture, one texture on every side, a cube where the original is thin, a stock grid GUI or a machine that does nothing is a bug, never done.
- Never `git push` code branches, `gh release`, `minisign`, change the submodule, `git reset --hard`, `--force` or `rm -rf`, and never edit a version by hand (`make version-sync` does it). A human does those (only `make claim` / `make unclaim` pushes/deletes its own `claims/<mod>` lease ref).
- **Contributing & branching workflow:**
  1. **Claim before coding:** Check `make claims` (or the live coordination Sheet) and lock your mod with `make claim MOD=<id>` (atomic 24h `claims/<mod>` lease; renew with `make claim MOD=<id>`, or release with `make unclaim MOD=<id>` if stepping away). Never edit a mod claimed by someone else.
  2. **Work on a branch, merge via PR:** Never commit directly to `main` or `rel-*`. Branch off up-to-date `origin/main` using `feat/<mod>` (mod ports), `fix/<topic>` (bugfixes), or `chore/<topic>` (tooling/docs) — one mod or concern per PR.
  3. **Gate & open PR:** Pass `make agent-gate MOD=<id>` (plus `make check-mods MOD=<id>`) locally, push your branch, and open a PR into `main`. Merging to `main` automatically releases `claims/<mod>` and records the commit hash on the coordination Sheet.
  4. **Release branches (`rel-*`):** Maintainers only. Never commit directly on `rel-*`; always fast-forward/merge tested `main` onto `rel-*`.
- Never add `Co-Authored-By` trailers or AI attribution footers to git commits or pull requests.
- Role subagents never run `issuectl` or edit `issues/`: put everything for the issue tracker in your report, `target/fleet/inbox/<bead>.json`.
