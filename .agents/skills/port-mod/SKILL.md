---
name: port-mod
description: Checklist for porting one Java mod (or the shared rekkit_core crate) to a Horizon dual-artifact Rust mod in Rekkit. Use for any scaffold, domain, content, test or release work on mods/<id>/ or crates/rekkit_core/.
---

# port-mod

What a builder (scaffolder, domain-builder, content-author, test-smith) needs. Your brief (`make fleet-task BEAD=<id> ROLE=<role>`) already holds the spec sections and Java methods your ticket names, your files with their templates and the contract format: work from it, and read anything else a section or a method at a time (`make spec-show`, `make java-show`). Write the block's or item's contract file (`planning/mods/<id>.contract/<name>.json`, the mod-spec skill) before building it.

## Layout of a mod

```text
mods/<id>/
├── Cargo.toml                         # domain crate, version = lockstep
├── horizon-registry.toml              # name, summary (<=160 chars), description, authors, license
├── asset-map.json                     # every texture/sound: slices and copies (origin original), generated (make art); credits; vanilla_ok
├── art/                               # sources of new art (SVG, .pixels) -> make art -> content/assets/<id>/...
├── src/lib.rs                         # pure Rust domain logic + HorizonNativeMod impl
├── tests/mod_tests.rs                 # unit + hook lifecycle + manifest tests
├── tests/e2e_actions.json             # harness action descriptors
├── content/                           # .hmod: data and assets only, never Cargo.toml or .rs
│   ├── horizon-mod.toml               # api = "0.2", side = "both", capabilities = ["registries"]
│   ├── data/<id>/horizon/{block,item,mob_effect,creative_tab}/*.json
│   ├── data/<id>/{recipe,loot_table/blocks}/*.json
│   └── assets/<id>/{blockstates,items,lang,models,textures,sounds}/
└── hooks/                             # the mod in the game: a crate on Horizon's mod_api (the horizon-hooks skill)
    ├── Cargo.toml                     # mod_api, rekkit_hooks, rekkit_core and the domain crate, by path; its own [workspace]
    └── src/{lib.rs,<system>.rs}       # impl mod_api::Hooks, one module per system
```

Copy shapes from `mods/example_mod`, and `hooks/` from `mods/rusty_nether_ores/hooks`; do not invent new layouts. A `native/mixins/` folder (`rustpower_2`, `example_mod`) is the old 26.3 format: a new mod has none.

## The shared crate

`crates/rekkit_core/` is a plain rlib. It is **not** under `mods/`, because `scripts/pack_mod.py` and `scripts/e2e_harness.py` treat every `mods/*/Cargo.toml` as a full dual-artifact mod. Mods depend on it with:

```toml
rekkit_core = { path = "../../crates/rekkit_core" }
```

Use core types (energy units, stacks, tanks, grids, side config, multiblock patterns, frequency keys) instead of redefining them. If core lacks something, report `CORE-NEEDS` to the conductor; do not add a local copy.

**Ores, ingots, nuggets, dusts, gears, plates, gems and metal blocks come from `mods/rekkit_materials` (Rekkit Core).** If another mod could ever want it, it goes there, never into the mod: tin, silver, bronze, steel, ruby, rubber, silicon. Missing there: add it there first. The mod names `rekkit_materials` under `[dependencies]` in `content/horizon-mod.toml`; its recipes take the tag (`#c:ingots/silver`), its results and drops name the item (`rekkit_materials:silver_ingot`). Only a material no other mod would use (thaumium, ironwood) stays in its mod, with the reason in the outline: `"only_here": {"ingots/thaumium": "why"}`. `scripts/crack_checks.py` holds the release of a mod with its own copy ("belongs in the core"); `python scripts/qa/use_core.py <id>` moves an existing one (`--keep-old` when it was ever released).

## Commands

| What | Command |
|---|---|
| The spec sections you need (beyond your brief) | `make spec-toc MOD=<id>`, `make spec-show MOD=<id> SECTION="<heading>"` |
| Content from the contract (content-author) | `make content-gen MOD=<id> NAME=<a,b>`: blockstates, models, item models, loot tables, lang, creative tab |
| A draft of tests/e2e_actions.json (test-smith) | `make e2e-gen MOD=<id>` |
| One role's contract problems | `make contract-check MOD=<id> OWNER=<role>` |
| Unit tests for one crate | `cargo test --manifest-path mods/<id>/Cargo.toml` |
| Manifest + content validation | `make check-mods MOD=<id>` |
| Everything the stop gate checks | `make agent-gate MOD=<id>` (rustfmt, clippy -D warnings, tests, check-mods, harness dry run) |
| Harness pre-flight (test-smith) | `make e2e-mod MOD=<id> DRY_RUN=1` |

## Live test

Unit tests, `check-mods` and the dry run never start the game. The contract's scenarios do (the main session or the compat-auditor runs them; other roles only read the results):

1. Build a game with the mod's hooks: `scripts/qa/native_build.sh <id> <nightly tag>` (2 to 5 minutes, or seconds when only data changed: then nothing is compiled and it waits for no turn; with `a+b` one game has both mods). Leave the version alone until the build that ships, `--final`: a new version recompiles the mod. It writes the build's path to `tmp/qa/bins_<id>.txt`.
2. All scenarios, 12 parts, 3 games at a time: `scripts/qa/suite.sh "$(cat tmp/qa/bins_<id>.txt)" <prefix> <id> 3`. Chosen ones: `ONLY=<file of names>` before it. It runs without a window, so scenarios that click or read a screen are left out; a run left with no test at all stops with exit code 2 and says so.
3. Those: `scripts/qa/run_part.py <id> <bins> 1/1 --drawn --rate 60 --name <run>`.
4. With other mods installed (a scenario says `"with": ["railcraft"]`): build `<id>+railcraft`, then `WITH=railcraft scripts/qa/suite.sh ...` or `run_part.py ... --with railcraft`.
5. The suite ends by playing what newly passed without its key action. WEAK names tests that pass all the same: back to the test-smith. After a `--drawn` run do it yourself: the same command with `--control`.
6. `make played MOD=<id>` lists what still does not count for a release.
7. `scripts/qa/suite_report.py <prefix>` lists what failed and what never ran. An exit code of 0 is not a pass: read the report, or the log's `FAILED` line for `run_part.py`.

A failed scenario is triaged from its trace (`tmp/qa/trace_<prefix>*.jsonl`), the contract and the Java: either the scenario or the port is wrong, and only the Java says which. A scenario is never loosened to pass.

## On Windows

- Commands go through Git Bash; Python is `py -3` (plain `python` may be older than 3.11). `make` sets `PYTHONUTF8=1`; set it yourself outside make.
- The native build needs CMake and JDK 25 and finds them by itself (`python scripts/build_tools.py` shows which). Set `CMAKE` or `JAVA_HOME` only for one in an unusual folder.
- `issuectl` installs with cargo: `cargo install --locked --git https://github.com/jarimustonen/issuectl --tag v0.23.3 issuectl`.
- Several scripts and the Makefile have CRLF line endings; Git Bash's `sed -i` strips them and the whole file shows as changed. Edit with the edit tools.

## Rules

- Block loot tables use Horizon's form, copied from `mods/example_mod/content/data/example_mod/loot_table/blocks/ender_chest.json`: a pool `"condition": { "type": ... }`, not vanilla's `"conditions": [...]` array, which drops nothing at the pinned Horizon (issue `horizon-vanilla-loot`).
- A missing engine feature is a follow_up in your report titled `horizon: ...`.
- Start with `make fleet-task BEAD=<id> ROLE=<role>`, end with your report in `target/fleet/inbox/<bead>.json`.
