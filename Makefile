-include .env
export
# Every script reads and prints UTF-8, also on a Windows console (cp1252) or into a pipe there.
PYTHONUTF8 := 1

# The scripts need Python 3.11+ (tomllib); pick the newest one on PATH. Recipes avoid Unix-only
# shell so they run under cmd.exe too (GNU make on Windows, e.g. `winget install ezwinports.make`).
ifndef PYTHON
ifeq ($(OS),Windows_NT)
PYTHON := $(if $(shell py -3 -c "print(1)"),py -3,python)
else
PYTHON := $(shell scripts/fleet/python.sh 2>/dev/null || echo python3)
endif
endif
OUT ?= ./assets
CACHE ?= ./.cache/modpacks
FORCE ?= 0
JAR ?=
DIR ?=
MOD ?=
DRY_RUN ?= 0
REV ?=
EXTRACT_OUT ?= ./assets/extracted
ARGS ?=
BEAD ?=
ROLE ?=
COMPLETE ?= 0

export CURSEFORGE_API_KEY

.PHONY: claims claim unclaim coord-sheet contract-compare gui-gauges test-gaps final-tests final-run fleet-flat fleet-local contract-check fleet-contract fleet-parts fleet-tickets fleet-ready setup doctor all tekkit direwolf20 agrarian voltz list clean help extract-jar extract-assets test-mods check-mods pack-mods e2e-setup e2e-mod e2e-all-mods integration-test agents agents-check agent-gate fleet-next fleet-models agy omp omporch ompm365 ompstop fleet-start fleet-resume tasks watch board-html board-live tickets-live fleet-stop \
	fleet-task fleet-inbox fleet-features fleet-gaps core-need version-sync fleet-status fleet-context spec-toc spec-show board decompile java-outline java-show java-find hook-find hook-show hooks-cargo art play horizon-baseline horizon-status horizon-pull pull \
	fleet-dispatch content-gen e2e-gen skill-toc skill-show conductor-step spec-merge token-audit registry-bundle

all: tekkit direwolf20 agrarian voltz

setup:
	$(PYTHON) scripts/setup.py $(ARGS)

doctor:
	$(PYTHON) scripts/setup.py --check

tekkit:
	$(PYTHON) scripts/fetch_modpacks.py tekkit --output "$(OUT)" --cache "$(CACHE)" $(if $(filter 1,$(FORCE)),--force,)

direwolf20:
	$(PYTHON) scripts/fetch_modpacks.py direwolf20 --output "$(OUT)" --cache "$(CACHE)" $(if $(filter 1,$(FORCE)),--force,)

agrarian:
	$(PYTHON) scripts/fetch_modpacks.py agrarian --output "$(OUT)" --cache "$(CACHE)" $(if $(filter 1,$(FORCE)),--force,)

voltz:
	$(PYTHON) scripts/fetch_modpacks.py voltz --output "$(OUT)" --cache "$(CACHE)" $(if $(filter 1,$(FORCE)),--force,)

list:
	$(PYTHON) scripts/fetch_modpacks.py list

clean:
	$(PYTHON) -c "import shutil, sys; [shutil.rmtree(p, ignore_errors=True) for p in sys.argv[1:]]" "$(OUT)" "$(CACHE)"

extract-jar:
	$(PYTHON) scripts/extract_jar_assets.py $(if $(JAR),--jar "$(JAR)",) $(if $(EXTRACT_OUT),--output "$(EXTRACT_OUT)",) $(ARGS)

extract-assets:
	$(PYTHON) scripts/extract_jar_assets.py $(if $(JAR),--jar "$(JAR)",) $(if $(DIR),--dir "$(DIR)",) $(if $(EXTRACT_OUT),--output "$(EXTRACT_OUT)",) $(ARGS)

# One target per crate (test-mod/crates/<id>/Cargo.toml and test-mod/mods/<id>/Cargo.toml), so no shell loop is needed.
test-mods: $(addprefix test-mod/,$(wildcard crates/*/Cargo.toml) $(wildcard mods/*/Cargo.toml))

test-mod/%:
	$(info ==> Testing $*)
	cargo test --manifest-path "$*"

# COMPLETE=1 also fails on any asset 26.4.1 needs that the mod lacks (the New assets and Recheck steps).
check-mods:
	$(PYTHON) scripts/pack_mod.py --check-only $(if $(filter 1,$(COMPLETE)),--complete,) $(if $(MOD),--mod "$(MOD)",)

pack-mods:
	$(PYTHON) scripts/pack_mod.py $(if $(MOD),--mod "$(MOD)",)

# The mod with its hooks/ code, as Horizon builds it and the release zips it: target/package/<id>.
.PHONY: package-mod original-assets share-pack external
package-mod:
	$(if $(MOD),,$(error Usage: make package-mod MOD=<id>))
	$(PYTHON) scripts/package_hooks.py "$(MOD)"

# Every mod of the internal draft release in one .zip for the launcher, to share privately: make share-pack [ZIP=file.zip]
share-pack:
	$(PYTHON) scripts/share_pack.py "$(or $(ZIP),target/rekkit-internal.zip)"

# The source of other people's mods in our packs, for fixes we send them (external/README.md): make external
external:
	git submodule update --init --checkout $(addprefix external/,$(shell git config -f .gitmodules --get-regexp "^submodule.external/.*path" | sed "s|.*external/||"))

original-assets:
	$(if $(MOD),,$(error Usage: make original-assets MOD=<id>))
	$(PYTHON) scripts/release_plan.py --mod "$(MOD)" --assets

registry-bundle:
	$(PYTHON) scripts/registry_bundle.py $(if $(MOD),--mod "$(MOD)",) $(if $(AI),--ai "$(AI)",) $(if $(filter 1,$(FORCE_AI)),--force-ai,) $(if $(SCREENSHOTS),--screenshots "$(SCREENSHOTS)",) $(if $(ICON),--icon "$(ICON)",) $(if $(MC_VERSION),--mc-version "$(MC_VERSION)",) $(ARGS)

E2E_FLAGS = $(if $(MOD),--mod "$(MOD)",) $(if $(REV),--horizon-rev "$(REV)",) $(if $(filter 1,$(DRY_RUN)),--dry-run,) $(ARGS)

e2e-setup:
	$(PYTHON) scripts/e2e_harness.py --phase both --setup-only $(E2E_FLAGS)

e2e-mod:
	$(PYTHON) scripts/e2e_harness.py --phase isolated $(E2E_FLAGS)

e2e-all-mods:
	$(PYTHON) scripts/e2e_harness.py --phase all-mods $(E2E_FLAGS)

integration-test:
	$(PYTHON) scripts/e2e_harness.py --phase both $(E2E_FLAGS)

# Agents: .agents/ is the source; each tool's copy is generated from it.
agents:
	$(PYTHON) scripts/fleet/sync_agents.py

agents-check:
	$(PYTHON) scripts/fleet/sync_agents.py --check

# The port against its contract (planning/mods/<id>.features.json): shapes, facing, every face's and icon's
# sprite pixel for pixel, stack sizes and durability. COMPLETE=1 check-mods runs it too.
contract-check:
	$(PYTHON) scripts/contract_check.py $(if $(filter 1,$(SCHEMA)),--schema,--mod "$(MOD)") $(if $(OWNER),--owner $(OWNER),) $(if $(filter 1,$(VERBOSE)),--limit 0,)

# What the original's own files say about the port (planning/test-plan.md).
gui-gauges:
	$(PYTHON) scripts/gui_gauges.py --mod "$(MOD)" $(ARGS)

test-gaps:
	$(PYTHON) scripts/qa/test_gaps.py "$(MOD)" $(ARGS)

final-tests:
	$(PYTHON) scripts/final_tests.py "$(MOD)" $(ARGS)

final-run:
	$(PYTHON) scripts/final_run.py "$(MOD)" $(ARGS)

contract-compare:
	$(PYTHON) scripts/qa/contract_compare.py "$(MOD)" $(ARGS)

# Content and e2e drafts from a mod's contract (the mechanical files no agent should write by hand).
content-gen:
	$(PYTHON) scripts/content_gen.py --mod "$(MOD)" $(if $(NAME),--name "$(NAME)",) $(ARGS)

e2e-gen:
	$(PYTHON) scripts/e2e_gen.py --mod "$(MOD)" $(ARGS)

# Local models only: how many agents this machine's memory holds on the selected model (1 = no subagents).
fleet-local:
	$(PYTHON) scripts/fleet/local_capacity.py $(ARGS)

# Flat mode: no subagents, one linear session does every role (saves tokens). MODE=on|off|status.
fleet-flat:
	$(PYTHON) scripts/fleet/flat.py $(or $(MODE),status)

# Step 1: the decompiled code in parts one spec-writer can read in ~200k tokens (one writer per part).
fleet-parts:
	$(PYTHON) scripts/fleet/parts.py $(MOD)

# The spec-writers' tickets (planning/mods/<id>.tickets/*.json): CHECK=1 only validates (sizes, roles,
# order, files two tickets edit at once, coverage); otherwise files them with their order.
fleet-tickets:
	$(PYTHON) scripts/fleet/tracker.py $(if $(filter 1,$(SCHEMA)),tickets-schema,$(if $(filter 1,$(CHECK)),tickets-check,tickets)) $(MOD)

# The spec-writers' part outlines and attributes into the spec and outline (fleet-tickets runs it too).
spec-merge:
	$(PYTHON) scripts/fleet/spec_merge.py $(MOD)

# Tickets whose predecessors are all closed: one agent each (fleet-dispatch works them).
fleet-ready:
	$(PYTHON) scripts/fleet/tracker.py ready $(MOD)

# The ticket loop without an LLM: a fresh headless agent per ready ticket, at most MAX at once.
fleet-dispatch:
	$(PYTHON) scripts/fleet/dispatch.py $(MOD) $(if $(AGENT),--agent $(AGENT),) $(if $(MAX),--max $(MAX),) $(if $(BUDGET),--budget $(BUDGET),) $(if $(filter 1,$(FALLBACK)),--fallback,) $(if $(filter 1,$(CONDUCTOR)),--conductor,)

# agy picks the next ready ticket, writes its prompt file, and runs it on omp (local gemma4:26b-mlx, thinking off).
# One ticket per run.
omp-agy:
	$(PYTHON) scripts/fleet/omp_agy.py $(MOD)

# Token audit samples on agy (planning/token_audit/): N runs of each, compared with the baseline.
token-audit:
	$(PYTHON) planning/token_audit/harness/audit.py $(if $(SAMPLES),--samples "$(SAMPLES)",) $(if $(N),--n $(N),) $(if $(MODEL),--model "$(MODEL)",) $(ARGS)

# File each contract difference as a bead under the step that owns it.
fleet-contract:
	$(PYTHON) scripts/fleet/tracker.py contract $(MOD)

agent-gate:
	$(PYTHON) scripts/fleet/guard.py gate $(if $(MOD),--mod "$(MOD)",)

fleet-next:
	$(PYTHON) scripts/fleet/run_next.py $(if $(AGENT),--agent $(AGENT),) $(if $(filter 1,$(FALLBACK)),--fallback,) $(MOD)

# agy on this repository with its terminal sandbox off (the port needs the network, the issue tracker and the game).
agy:
	$(PYTHON) scripts/fleet/agy.py $(ARGS)

# Overnight mod builder on local models (scripts/fleet/omp-loop.sh, from orbitx's omporch): a planner and a builder
# alternate on one mod, the builder in a write jail (mods/<id>, crates/rekkit_core, target only); make agent-gate and
# contract-check judge each turn, ticket reports are filed with fleet-inbox. Memory and logs: target/omp/<id>/.
# STOP_HOUR=8 by default; OMP_RESET=1 wipes the memory, OMP_ONCE=1 runs one iteration.
# omp: no planner (gate, then ready tickets, then contract problems).
omp:
	scripts/fleet/omp-loop.sh loop queue $(MOD)

# omporch: a local model plans each turn from compacted memory, a fresh local builder does the piece.
omporch:
	scripts/fleet/omp-loop.sh loop orch $(MOD)

# ompm365: a stronger planner (M365_MODEL, default m365/gpt-5.5-think-deeper) refocuses the local builder.
ompm365:
	scripts/fleet/omp-loop.sh loop m365 $(MOD)

# ompstop: stop a running loop (kills its whole process group, escalates to KILL).
ompstop:
	@pgid=$$(ps -eo pgid,command | awk '/[o]mp-loop\.sh loop/{print $$1; exit}'); \
	if [ -z "$$pgid" ]; then echo "no omp loop running"; exit 0; fi; \
	echo "stopping omp loop (process group $$pgid)"; \
	kill -TERM -$$pgid 2>/dev/null || true; sleep 1; \
	if ps -eo command | grep -q '[o]mp-loop\.sh loop'; then kill -KILL -$$pgid 2>/dev/null || true; sleep 1; fi; \
	if ps -eo command | grep -q '[o]mp-loop\.sh loop'; then echo "WARNING: omp loop still running"; else echo "stopped"; fi

# The model chain headless runs use (.agents/models.json) and which models are resting after a limit.
fleet-models:
	$(PYTHON) scripts/fleet/models.py $(if $(AGENT),--prefer $(AGENT),) $(ARGS)

# The conductor's first command for a mod: claim it (the hooks hold the session until it is
# finished), create its stories in the tracker, and check Horizon itself at the pinned revision.
fleet-start:
	$(PYTHON) scripts/fleet/guard.py claim $(MOD)
	$(PYTHON) scripts/fleet/tracker.py start $(MOD)
	-$(PYTHON) scripts/e2e_harness.py --baseline --no-fetch
	$(PYTHON) scripts/fleet/resume.py $(MOD)

# Where a mod's run stands after a crash, lost credits or a network drop: steps, interrupted subagents
# and how to restart them, unfiled reports, the last conductor's actions.
fleet-resume:
	$(PYTHON) scripts/fleet/resume.py $(MOD)

fleet-stop:
	$(PYTHON) scripts/fleet/guard.py stop

# A role subagent's first command: it works BEAD as ROLE and reports to target/fleet/inbox/.
fleet-task:
	$(PYTHON) scripts/fleet/guard.py task $(BEAD) $(if $(ROLE),--role $(ROLE),)

fleet-inbox:
	$(PYTHON) scripts/fleet/tracker.py inbox $(MOD)

fleet-features:
	$(PYTHON) scripts/fleet/tracker.py features $(MOD)

fleet-gaps:
	$(PYTHON) scripts/fleet/tracker.py gaps $(MOD)

# Every mod (and rekkit_core) changed since main one patch version past main's, in lockstep, once per branch.
# Run right before the build that ships (native_build.sh --final does): a new version recompiles the mod.
version-sync:
	$(PYTHON) scripts/version_sync.py $(if $(MOD),--mod $(MOD),) $(ARGS)

# Shared code a mod needs: a bead under rekkit_core (reopened if closed), done within this mod's run.
core-need:
	$(PYTHON) scripts/fleet/tracker.py core-need $(MOD) --title "$(TITLE)" --why "$(WHY)"

fleet-status:
	$(PYTHON) scripts/fleet/tracker.py status $(MOD)

# One short page per mod: tracker state, spec, every original archive in every pack, what is decompiled
# and what the mod folder holds (instead of exploring with ls and find).
fleet-context:
	$(PYTHON) scripts/fleet/context.py $(MOD)

# A spec a section at a time (builders read only what their bead needs).
spec-toc:
	$(PYTHON) scripts/fleet/spec.py toc $(MOD)

spec-show:
	$(PYTHON) scripts/fleet/spec.py show $(MOD) "$(SECTION)"

# A skill, or the conductor's instructions for one step, a section at a time.
skill-toc:
	$(PYTHON) scripts/fleet/spec.py skill-toc $(SKILL)

skill-show:
	$(PYTHON) scripts/fleet/spec.py skill-show $(SKILL) "$(SECTION)"

conductor-step:
	$(PYTHON) scripts/fleet/spec.py step $(STEP)

board:
	$(PYTHON) scripts/fleet/tracker.py board

# Looking at the progress: the mod in progress on one screen, redrawn every 30 s, or a browser page.
tasks:
	@$(PYTHON) scripts/fleet/view.py tasks $(MOD)

watch:
	@$(PYTHON) scripts/fleet/view.py watch $(MOD)

board-html:
	$(PYTHON) scripts/fleet/view.py html

board-live:
	$(PYTHON) scripts/fleet/view.py serve

# Every issue in a web page (filter, search, read the wording), like Jira.
tickets-live:
	$(PYTHON) scripts/fleet/view.py tickets-live

decompile:
	$(PYTHON) scripts/decompile.py --jar "$(JAR)" $(ARGS)

# Decompiled Java a piece at a time: the outline, then only the members needed.
java-outline:
	$(PYTHON) scripts/java_outline.py outline "$(DIR)" $(if $(GREP),--grep "$(GREP)",) $(ARGS)

java-show:
	$(PYTHON) scripts/java_outline.py show "$(DIR)" "$(MEMBER)" $(ARGS)

java-find:
	$(PYTHON) scripts/java_outline.py find "$(DIR)" "$(TEXT)" $(ARGS)

hook-find:
	$(PYTHON) scripts/hook_find.py find $(TEXT) $(ARGS)

hook-show:
	$(PYTHON) scripts/hook_find.py show "$(NAME)"

# cargo on a mod's hooks crate; in a worktree against the main checkout's horizon/
hooks-cargo:
	$(PYTHON) scripts/hooks_cargo.py "$(MOD)" $(or $(CMD),test)

art:
	$(PYTHON) scripts/art.py --mod $(MOD) $(ARGS)
	$(if $(wildcard mods/$(MOD)/art/gui.json),$(PYTHON) scripts/gui_art.py --mod $(MOD) $(ARGS),)

play:
	$(PYTHON) scripts/play.py $(if $(MOD),--mod "$(MOD)",) $(ARGS)

.PHONY: playtest play-completed
play-completed: PLAY_SET := --completed
playtest play-completed:
	$(PYTHON) scripts/play.py $(or $(PLAY_SET),--playtest) \
		$(if $(filter 1 true yes,$(LIST)),--list,) \
		$(if $(filter 1 true yes,$(FRESH)),--fresh,) \
		$(if $(filter 1 true yes,$(REBUILD)),--rebuild,) \
		$(if $(filter 1 true yes,$(NO_DEPS)),--no-deps,) \
		$(if $(EXCLUDE),--exclude "$(EXCLUDE)",) $(ARGS)

claims:
	$(PYTHON) scripts/mod_claim.py list $(ARGS)

claim:
	$(PYTHON) scripts/mod_claim.py claim "$(MOD)" $(ARGS)

unclaim:
	$(PYTHON) scripts/mod_claim.py release "$(MOD)" $(ARGS)

coord-sheet:
	$(PYTHON) scripts/sync_coord_sheet.py $(ARGS)

horizon-baseline:
	$(PYTHON) scripts/e2e_harness.py --baseline $(ARGS)

horizon-status:
	$(PYTHON) scripts/e2e_harness.py --status

# A person's: force the horizon submodule to origin/main (local changes and stuck operations dropped,
# errors shown and skipped, .local/ kept). Agents are blocked from it.
horizon-pull:
	$(PYTHON) scripts/horizon_pull.py $(if $(BRANCH),--branch "$(BRANCH)",)

# A person's: fast-forward this repository from its remote, then horizon-pull. Agents are blocked from it.
pull:
	git pull --ff-only
	$(PYTHON) scripts/horizon_pull.py $(if $(BRANCH),--branch "$(BRANCH)",)

# Printed by make itself: cmd.exe would treat the | and < in it as pipes and redirects.
define HELP
make setup [ARGS="--skip-packs --skip-build"]
                      Set up everything a machine can (same as ./setup.sh or setup.cmd); names what needs a person
make doctor           Report what is set up and what is missing; changes nothing
make all              Download and collect all four modpacks
make tekkit           Tekkit Classic 1.2.5 (Technic 3.1.2): server pack and client build (the art)
make direwolf20       Direwolf20 1.4.7 (FTB 5.3.2)
make agrarian         Agrarian Skies 2 1.7.10 (CurseForge 2.0.6a)
make voltz            Voltz 1.4.7 (Technic 1.1.4: RustBM, Atomic Science, Assembly Line, Electric Expansion, MFFS, Mekanism)
make list             Show pinned sources and versions
make clean            Remove ./assets and the download cache
make all FORCE=1      Redownload instead of using cached archives/mods
make extract-jar JAR=mod.jar [EXTRACT_OUT=./assets/extracted] [ARGS="--ext png,ogg"]
                      Extract assets (textures, audio, scripts) from a mod archive
make extract-assets [DIR=path/to/mods] [EXTRACT_OUT=./assets/extracted] [ARGS="..."]
                      Batch extract assets from all mod archives in a folder
make test-mods        Run cargo test across all Rust mod crates under ./mods/
make check-mods [MOD=example_mod]
                      Validate .hmod content and .hnmod native manifests/assets
make pack-mods [MOD=example_mod]
                      Package deterministic .hmod (content only) and, for a mod with native/, .hnmod
make package-mod MOD=<id>
                      The mod with its hooks/ code in target/package/<id>, which the release publishes
make original-assets MOD=<id>
                      List the original textures and sounds a mod still ships (starts nothing)
make registry-bundle MOD=<id|all> [AI=auto|claude|agy|none] [FORCE_AI=1] [SCREENSHOTS=dir] [ICON=img]
                      Build git-ignored Horizon registry submission bundle in target/registry/<id>/ (no .hmod)
make e2e-setup [MOD=a,b] [REV=submodule|pinned|latest|<sha>]
                      Fetch the horizon submodule, apply native mixins, build horizon-client (no game)
make e2e-mod [MOD=a,b] [REV=...] [DRY_RUN=1]
                      Phase 1: build, boot Horizon with one mod at a time, run all 7 action stages
make e2e-all-mods [MOD=a,b] [REV=...] [DRY_RUN=1]
                      Phase 2: boot Horizon with the selected mods (default: all) loaded together
make integration-test [MOD=a,b] [REV=...] [DRY_RUN=1]
                      Phase 1 + Phase 2; fails on any command error, game-log ERROR/panic or crash
make agents           Regenerate each agent tool's copy of .agents/ (Claude Code: .claude/); agents-check reports drift
make agent-gate [MOD=a,b]
                      Tests, check-mods and harness dry run for the mods/crates you changed (what the stop hooks run)
make fleet-next [AGENT=agy|claude|codex] [MOD=<id>] [FALLBACK=1]
                      One headless conductor run on one board row (AGENT_CMD="<cli flags>" for any other agent);
                      it relaunches the agent until the row is finished, on the model the tool is on, and stops
                      when that model hits a quota or rate limit (FALLBACK=1: on to the next of .agents/models.json)
make fleet-dispatch MOD=<id> [AGENT=<tool>] [MAX=2] [BUDGET=<tokens>] [FALLBACK=1] [CONDUCTOR=1]
                      The ticket loop without an LLM: a fresh headless agent per ready ticket (a role's first
                      alone), reports filed, tokens in target/fleet/usage.jsonl; exits 2 for the conductor, 3 for a person
make agy [ARGS="--agent conductor"]
                      Start agy here with its terminal sandbox off (the fleet's hooks still guard it)
make omp | omporch | ompm365 [MOD=<id>] [STOP_HOUR=8] [OMP_RESET=1] [OMP_ONCE=1] / make ompstop
                      Overnight build loop on local models (omp): the next piece (failing gate, ready ticket,
                      contract problem) goes to a jailed builder; agent-gate judges it (target/omp/<id>/).
                      omp: no planner; omporch: a local planner; ompm365: m365 plans (M365_MODEL)
make fleet-models [ARGS=--clear]
                      The model chain and which models are resting after a limit (--clear: none)
make fleet-start MOD=<id>
                      The conductor's first command: claims the mod, creates its stories, checks Horizon
make fleet-stop       Tell every fleet agent to stop at the end of its current turn
make fleet-task BEAD=<id> ROLE=<role>
                      A role subagent's first command: its whole brief; it reports to target/fleet/inbox/<id>.json
make fleet-tickets MOD=<id> [CHECK=1] / fleet-tickets SCHEMA=1 / spec-merge MOD=<id>
                      File the spec-writers' tickets (CHECK=1: only validate) / their format / merge the part files
make fleet-inbox [MOD=<id>]
                      File the mod's subagent reports in the tracker (the conductor); in a worktree MOD is its branch's
make fleet-features MOD=<id> / fleet-gaps MOD=<id> / fleet-status [MOD=<id>]
                      Features from the spec's list / New-assets features from the completeness check / progress
make board            Regenerate planning/fleet-board.md from issues/
make decompile JAR=<archive>
                      Original mod -> Java source in assets/decompiled/ (spec-writer and reviewer only)
make java-outline DIR=<decompiled> [GREP=<regex>] [ARGS=--classes|--consts]
                      Classes and members with line ranges (read this, not whole files)
make java-show DIR=<decompiled> MEMBER=<Class#method|Class:120-180> / java-find DIR=<d> TEXT=<name>
                      One member's source / where a name occurs
make hook-find TEXT="<words>" / hook-show NAME=<hook or host method>
                      The engine's hooks and host methods that match / one's declaration, doc and uses in our mods
make hooks-cargo MOD=<id> [CMD="test"]
                      cargo on the mod's hooks crate (test, "clippy --all-targets -- -D warnings"), also in a worktree
make version-sync [MOD=<id>] [ARGS=--check]
                      Mods/core changed since main one patch version past main's (once per branch, before the build that ships)
make core-need MOD=<id> TITLE="<what>" [WHY="<why it is shared>"]
                      Shared code the mod needs, filed under rekkit_core (conductor; done in this mod's run)
make tasks [MOD=<id>] / make watch [MOD=<id>]
                      The mod in progress on one screen: steps, what is worked, open items, bugs, subagents
                      (watch: redrawn every 30 s)
make board-live / make board-html
                      The board in your browser: every mod, and the current mod as a column per step
                      (live: http://127.0.0.1:8765, refreshes itself)
make tickets-live     Every ticket in a Jira-style page (http://127.0.0.1:8766): filter, search, read the wording
make fleet-resume MOD=<id>
                      Where the mod's run stands after a crash or lost credits: what to restart, what is waiting
make fleet-context MOD=<id>
                      One page: the mod's tracker state, spec, original archives in every pack, decompiled folders
make spec-toc MOD=<id> / spec-show MOD=<id> SECTION="<heading text>"
                      The spec's headings with line ranges / just the sections you need
make skill-toc SKILL=<name> / skill-show SKILL=<name> SECTION="<heading>" / conductor-step STEP=<n>
                      A skill's headings / one section of it / the conductor's instructions for one step
make content-gen MOD=<id> [NAME=a,b] [ARGS=--check|--force] / e2e-gen MOD=<id>
                      Blockstates, models, loot tables, lang, creative tab from the contract / a tests/e2e_actions.json draft
make contract-compare MOD=<id> [ARGS=--merge]
                      The two test writers' contracts against each other; merged once the Java settled every difference
make gui-gauges MOD=<id> / test-gaps MOD=<id> [ARGS=--names]
                      Gauges that miss their well, against the original's sheets / machines no scenario proves
make final-run MOD=<id>[+<id>] [ARGS="--only 16,u1"]
                      Plays the final tests a script can play and records them; prints only failures
make final-tests MOD=<id> [ARGS=--after-art]
                      The final tests still left, after the code and before the rename and new art (planning/final-tests.md)
make contract-check MOD=<id> [OWNER=<role>] [VERBOSE=1] / contract-check SCHEMA=1
                      The port against its contract (40 lines; one role's; all) / the contract file's format
make token-audit [SAMPLES=s0-start,s3a-full] [N=2] [MODEL=<agy model>]
                      Token-audit samples on agy, compared with the baseline (planning/token_audit/)
make art MOD=<id>     mods/<id>/art/*.svg|*.pixels -> PNGs at the original size and palette
                      mods/<id>/art/gui.json -> its screens, each drawn from its slots and bars
make check-mods MOD=<id> COMPLETE=1
                      Also fail on any asset Minecraft 26.4.1 needs that the mod lacks
make play [MOD=<id>]  Open Horizon in a window with the mod (default: all mods) and a showcase world
make horizon-baseline / horizon-status
                      Build and run Horizon with no mods at the pinned revision / show the result
make horizon-pull [BRANCH=main]
                      Force the horizon submodule to the remote's newest commit (yours to run)
make pull [BRANCH=main]
                      git pull this repository (fast-forward only), then make horizon-pull (yours to run)
make swarm-inf [MOD=<id>] [SWARM_ORCH_MODEL=claude-opus-5-6] [SWARM_AGENT_MODEL=haiku] [REMOTE=auto] [DRY_RUN=1]
                      Continuous Opus 5.6 orchestrator + Haiku subagent swarm (alias: make swam-inf); auto-advances to
                      the next incomplete mod until interrupted or usage limit is hit (tmp/qa/swarm-journal.md)
make swarm-max [MOD=<id>] [MODS="a b c"] [WORKMAX_MODS=3] [REMOTE=auto] [DRY_RUN=1]
                      3-tier concurrent swarm: 1 Fable 5.2 high orchestrator -> 3 Opus high workers -> up to 2 Sonnet
                      high leaves each, running 3 mods concurrently in a shared-time non-blocking pool
make qa-affected MOD=<id> BINS=<dir> [BASE=HEAD]
                      Run only contract scenarios affected by current git changes (drawn mode: real mouse + photo checks)
make qa-suite MOD=<id> BINS=<dir> [PREFIX=suite] [JOBS=3]
                      Run the full 12-part headless scenario suite once per batch (logs in tmp/qa/)
make rename-mod MOD=<id>
                      Suggest a Rust-themed name (e.g. RustPower 2) and perform full mod/folder/namespace rename
make greenlight MOD=<id> [SEND=1] [THEME=auto|oxidized|arcane|grove|clockwork|aperture|hellforge|parchment|cyber]
                      Post-human-test flow: greenlight -> rd-flow-64 (permission mods only) -> new screenshots -> clean repo & release -> permission email (permission mods only)
make assets-inf [MOD=<id>] [ASSETS_PASSES=0] [DRY_RUN=1]
                      Continuous Claude loop replacing copied original textures/sounds with procedural mods/<id>/art/ assets
make assets-agy-inf [MOD=<id>] [ASSETS_PASSES=0] [DRY_RUN=1]
                      Same continuous asset-replacement loop powered by agy (scripts/fleet/agy.py)
make workit [MOD=<id>] [ASSET_TOOL=claude|agy] [DRY_RUN=1]
                      Full contributor pipeline: 1 Opus 5.6 orchestrator -> 4x Haiku workers (single track, 1 mod)
make workit-plus [MOD=<id>] [MODS="a b"] [WORKIT_PLUS_WORKERS=8] [WORKIT_PLUS_MODS=2] [ASSET_TOOL=claude|agy] [DRY_RUN=1]
                      Mid-tier high-throughput pipeline: 1 Opus 5.6 orchestrator -> 8x Haiku workers across 2 mods (single track, no worktree)
make workmax [MOD=<id>] [MODS="a b c"] [WORKMAX_MODS=3] [ASSET_TOOL=claude|agy] [DRY_RUN=1]
                      Max-speed 3-mod pipeline: Fable 5.2 high orchestrator -> 3x Opus high workers -> up to 2x Sonnet
                      high leaves each, with inline rename/assets/screenshots and Opus+Sonnet between-pass drain
CURSEFORGE_API_KEY is optional for Agrarian Skies 2: without a working key it falls back
                      to the public CurseForge download of pack 2.0.6 (file 3016703).
endef

STOP_HOUR         ?= 3
STOP_MINUTE       ?= 55
OVERNIGHT_PASSES  ?= 0
IDLE_SEC          ?= 180
OVERNIGHT_MODEL   ?= claude-opus-5-6
REMOTE            ?= auto
SWARM_ORCH_MODEL      ?= claude-opus-5-6
SWARM_AGENT_MODEL     ?= haiku
SWARM_WORKER_EFFORT   ?= low
SWARM_TEAMS           ?= 0
SWARM_EFFORT          ?= medium
SWARM_MAX_SUBAGENTS   ?= 4
SWARM_MAX_COMPACTIONS ?= 2
SWARM_MAX_TURNS       ?= 120
SWARM_MAX_MINUTES     ?= 120
SWARM_IDLE_SEC        ?= 300
SWARM_PASSES          ?= $(OVERNIGHT_PASSES)
WORKIT_PLUS_WORKERS   ?= 8
WORKIT_PLUS_MODS      ?= 2
WORKMAX_ORCH_MODEL           ?= claude-fable-5-2
WORKMAX_WORKER_MODEL         ?= opus
WORKMAX_LEAF_MODEL           ?= sonnet
WORKMAX_EFFORT               ?= high
WORKMAX_WORKER_EFFORT        ?= medium
WORKMAX_LEAF_EFFORT          ?= low
WORKMAX_MAX_WORKERS          ?= 5
WORKMAX_MAX_LEAVES           ?= 3
WORKMAX_MODS                 ?= 5
WORKMAX_IDLE_SEC             ?= 300
WORKMAX_MAX_COMPACTIONS      ?= $(SWARM_MAX_COMPACTIONS)
WORKMAX_MAX_TURNS            ?= $(SWARM_MAX_TURNS)
WORKMAX_MAX_MINUTES          ?= 120
WORKMAX_PASSES               ?= $(SWARM_PASSES)
WORKMAX_ASSETS_ORCH_MODEL    ?= claude-opus-5-6
WORKMAX_ASSETS_AGENT_MODEL   ?= sonnet
WORKMAX_ASSETS_EFFORT        ?= high
WORKMAX_ASSETS_MAX_SUBAGENTS ?= 3
DRY_RUN               ?= 0

.PHONY: overnight overnight-inf swarm-inf swam-inf swarm-max qa-affected qa-suite rename-mod greenlight assets-inf assets-agy-inf workit workit-plus workmax workmax-turbo workmax-turbo-stop workmax-rescue
overnight:
	@scripts/qa/run-overnight.sh \
		--stop-hour $(STOP_HOUR) --stop-minute $(STOP_MINUTE) \
		--max-passes $(OVERNIGHT_PASSES) --idle-seconds $(IDLE_SEC) \
		--model "$(OVERNIGHT_MODEL)" \
		$(if $(MOD),--mod "$(MOD)",) \
		$(if $(filter 1 true yes,$(REMOTE)),--remote-control,$(if $(filter 0 false no,$(REMOTE)),--no-remote-control,))

overnight-inf:
	@scripts/qa/run-overnight.sh \
		--until-limit \
		--max-passes $(OVERNIGHT_PASSES) --idle-seconds $(IDLE_SEC) \
		--model "$(OVERNIGHT_MODEL)" \
		$(if $(MOD),--mod "$(MOD)",) \
		$(if $(filter 1 true yes,$(REMOTE)),--remote-control,$(if $(filter 0 false no,$(REMOTE)),--no-remote-control,))

swarm-inf:
	@bash scripts/qa/run-swarm.sh \
		--until-limit \
		--max-passes $(SWARM_PASSES) --idle-seconds $(IDLE_SEC) \
		--orch-model "$(SWARM_ORCH_MODEL)" \
		--agent-model "$(SWARM_AGENT_MODEL)" \
		--effort "$(SWARM_EFFORT)" \
		--max-subagents "$(SWARM_MAX_SUBAGENTS)" \
		--max-compactions "$(SWARM_MAX_COMPACTIONS)" \
		--max-turns "$(SWARM_MAX_TURNS)" \
		$(if $(filter 1 true yes,$(SWARM_TEAMS)),--agent-teams,--no-agent-teams) \
		$(if $(MOD),--mod "$(MOD)",) \
		$(if $(filter 1 true yes,$(REMOTE)),--remote-control,$(if $(filter 0 false no,$(REMOTE)),--no-remote-control,)) \
		$(if $(filter 1 true yes,$(DRY_RUN)),--dry-run,)

swam-inf: swarm-inf

swarm-max:
	@bash scripts/qa/run-swarm.sh \
		--until-limit \
		--topology workmax \
		--max-passes $(WORKMAX_PASSES) --idle-seconds $(WORKMAX_IDLE_SEC) \
		--orch-model "$(WORKMAX_ORCH_MODEL)" \
		--worker-model "$(WORKMAX_WORKER_MODEL)" \
		--leaf-model "$(WORKMAX_LEAF_MODEL)" \
		--effort "$(WORKMAX_EFFORT)" \
		--worker-effort "$(WORKMAX_WORKER_EFFORT)" \
		--leaf-effort "$(WORKMAX_LEAF_EFFORT)" \
		--max-workers "$(WORKMAX_MAX_WORKERS)" \
		--max-leaves "$(WORKMAX_MAX_LEAVES)" \
		--concurrent-mods "$(WORKMAX_MODS)" \
		--max-compactions "$(WORKMAX_MAX_COMPACTIONS)" \
		--max-turns "$(WORKMAX_MAX_TURNS)" \
		--max-minutes "$(WORKMAX_MAX_MINUTES)" \
		--asset-tool "$(ASSET_TOOL)" \
		$(if $(MOD),--mod "$(MOD)",) \
		$(if $(MODS),--mods "$(MODS)",) \
		$(if $(filter 1 true yes,$(REMOTE)),--remote-control,$(if $(filter 0 false no,$(REMOTE)),--no-remote-control,)) \
		$(if $(filter 1 true yes,$(DRY_RUN)),--dry-run,)

BINS   ?=
BASE   ?= HEAD
PREFIX ?= suite
JOBS   ?= 3

qa-affected:
	@bash scripts/qa/affected.sh "$(or $(MOD),rustpower_2)" "$(BINS)" "$(BASE)" $(ARGS)

qa-suite:
	@bash scripts/qa/suite.sh "$(BINS)" "$(PREFIX)" "$(or $(MOD),rustpower_2)" "$(JOBS)"

ASSETS_PASSES ?= 0
ASSET_TOOL    ?= claude

rename-mod:
	@$(PYTHON) scripts/rename_mod.py "$(MOD)" $(ARGS)

greenlight:
	$(if $(MOD),,$(error Usage: make greenlight MOD=<id> [SEND=1] [THEME=auto|oxidized|arcane|grove|clockwork|aperture|hellforge|parchment|cyber]))
	@$(PYTHON) scripts/greenlight_mod.py "$(MOD)" \
		$(if $(THEME),--theme "$(THEME)",) \
		$(if $(filter 1 true yes,$(SEND)),--send-permission,) \
		$(if $(filter 1 true yes,$(DRY_RUN)),--dry-run,) $(ARGS)

assets-inf:
	@bash scripts/qa/run-assets.sh \
		--tool claude \
		--until-limit \
		--max-passes $(ASSETS_PASSES) \
		$(if $(MOD),--mod "$(MOD)",) \
		$(if $(filter 1 true yes,$(DRY_RUN)),--dry-run,)

assets-agy-inf:
	@bash scripts/qa/run-assets.sh \
		--tool agy \
		--until-limit \
		--max-passes $(ASSETS_PASSES) \
		$(if $(MOD),--mod "$(MOD)",) \
		$(if $(filter 1 true yes,$(DRY_RUN)),--dry-run,)

workit:
	@bash scripts/qa/run-workit.sh \
		--mode workit \
		--asset-tool "$(ASSET_TOOL)" \
		--orch-model "$(SWARM_ORCH_MODEL)" \
		--worker-model "$(SWARM_AGENT_MODEL)" \
		--effort "$(SWARM_EFFORT)" \
		--worker-effort "$(SWARM_WORKER_EFFORT)" \
		--max-workers "$(SWARM_MAX_SUBAGENTS)" \
		--idle-seconds "$(SWARM_IDLE_SEC)" \
		--max-compactions "$(SWARM_MAX_COMPACTIONS)" \
		--max-turns "$(SWARM_MAX_TURNS)" \
		--max-minutes "$(SWARM_MAX_MINUTES)" \
		$(if $(MOD),--mod "$(MOD)",) \
		$(if $(filter 1 true yes,$(REMOTE)),--remote-control,$(if $(filter 0 false no,$(REMOTE)),--no-remote-control,)) \
		$(if $(filter 1 true yes,$(DRY_RUN)),--dry-run,)

workit-plus:
	@bash scripts/qa/run-workit.sh \
		--mode workit \
		--asset-tool "$(ASSET_TOOL)" \
		--orch-model "$(SWARM_ORCH_MODEL)" \
		--worker-model "$(SWARM_AGENT_MODEL)" \
		--effort "$(SWARM_EFFORT)" \
		--worker-effort "$(SWARM_WORKER_EFFORT)" \
		--max-workers "$(WORKIT_PLUS_WORKERS)" \
		--concurrent-mods "$(if $(MOD),1,$(WORKIT_PLUS_MODS))" \
		--idle-seconds "$(SWARM_IDLE_SEC)" \
		--max-compactions "$(SWARM_MAX_COMPACTIONS)" \
		--max-turns "$(SWARM_MAX_TURNS)" \
		--max-minutes "$(SWARM_MAX_MINUTES)" \
		$(if $(MOD),--mod "$(MOD)",) \
		$(if $(MODS),--mods "$(MODS)",) \
		$(if $(filter 1 true yes,$(REMOTE)),--remote-control,$(if $(filter 0 false no,$(REMOTE)),--no-remote-control,)) \
		$(if $(filter 1 true yes,$(DRY_RUN)),--dry-run,)

workmax:
	@bash scripts/qa/run-workit.sh \
		--mode workmax \
		--asset-tool "$(ASSET_TOOL)" \
		--orch-model "$(WORKMAX_ORCH_MODEL)" \
		--worker-model "$(WORKMAX_WORKER_MODEL)" \
		--leaf-model "$(WORKMAX_LEAF_MODEL)" \
		--effort "$(WORKMAX_EFFORT)" \
		--worker-effort "$(WORKMAX_WORKER_EFFORT)" \
		--leaf-effort "$(WORKMAX_LEAF_EFFORT)" \
		--max-workers "$(WORKMAX_MAX_WORKERS)" \
		--max-leaves "$(WORKMAX_MAX_LEAVES)" \
		--concurrent-mods "$(WORKMAX_MODS)" \
		--idle-seconds "$(WORKMAX_IDLE_SEC)" \
		--max-compactions "$(WORKMAX_MAX_COMPACTIONS)" \
		--max-turns "$(WORKMAX_MAX_TURNS)" \
		--max-minutes "$(WORKMAX_MAX_MINUTES)" \
		--assets-orch-model "$(WORKMAX_ASSETS_ORCH_MODEL)" \
		--assets-agent-model "$(WORKMAX_ASSETS_AGENT_MODEL)" \
		--assets-effort "$(WORKMAX_ASSETS_EFFORT)" \
		--assets-subagent-effort "$(WORKMAX_ASSETS_EFFORT)" \
		--assets-max-subagents "$(WORKMAX_ASSETS_MAX_SUBAGENTS)" \
		$(if $(MOD),--mod "$(MOD)",) \
		$(if $(MODS),--mods "$(MODS)",) \
		$(if $(filter 1 true yes,$(REMOTE)),--remote-control,$(if $(filter 0 false no,$(REMOTE)),--no-remote-control,)) \
		$(if $(filter 1 true yes,$(DRY_RUN)),--dry-run,)

workmax-turbo:
	@pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/qa/start-turbo.ps1 $(if $(filter 1 true yes,$(DRY_RUN)),-DryRun,)

workmax-turbo-stop:
	@pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/qa/stop-turbo.ps1

workmax-rescue:
	@$(PYTHON) scripts/qa/worktree_sync.py rescue --path X:/rekkit-workmax-b --main .

help:
	$(info $(HELP))
	@cd .
