---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-notes
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-research-12', '@thaumcraft-3-research-18', '@thaumcraft-3-research-19', '@thaumcraft-3-research-20']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Research notes: matching and progress

Pure logic, the random numbers passed in: the note's data and its repair, total and per-aspect progress, matching research for five offered aspects, choosing a lost research, the table press and the experiment. Says which outcome the caller must apply (progress, finished, seven to nine fragments). The table, the notes item and the crucible call it. Done: tests for each rule of the section pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: research_progress
Read first: spec Research notes progress, Research entries
Java: ResearchManager:75-126, ResearchManager:128-231, ResearchManager:283-337, ResearchNoteData:13-43
Files: mods/thaumrust_3/src/research/notes.rs

## Comments

### 2026-12-28T03:30:13Z · @domain-builder

[domain-builder] done: Research notes logic in research/notes.rs: note data and repair, progress, matching, lost research, table press, crucible experiment, with unit tests for each rule.
Files: mods/thaumrust_3/src/research/notes.rs
TEST: cargo test (161 passed), cargo clippy --all-targets -D warnings (clean), make contract-check OWNER=domain-builder (matches). The 24 contract scenarios were not played: nothing calls this module yet.

FOR THE CALLERS: `find_matching` picks the research, `Note::new` writes notes, `press` returns Press::Notes{note, progressed, finished} or Press::Fragments(7..=9); pass None for blank notes. `crucible_craft` says Known / Experiment / Refused; `can_write` says whether ink and paper allow new notes; `experiment(list, note, experiment_chance(base, count), rng)` gives finished and item_chance, and `gives_item` rolls it. Note serializes as project / tags / progress / failed, the entry the contract wants under `tcr`; call `Note::repair` after reading one only to display it (press and experiment repair by themselves). The item's damage is ResearchList::main_aspect_id.

CHOICES: (1) The failed count follows the Java (ResearchManager:160): it stops growing once at 100 or more, so the last step can leave it at up to 107 with loss 75; the spec says 'up to 100'. (2) A note is rebuilt whenever its aspects are not the research's, as the spec says; the Java (getData:309-318) only notices an unknown aspect or another number of aspects. (3) Written notes of a research the game no longer has turn into fragments at a press, and count as 0 progress; the Java would crash. (4) The Java compares total progress with == 1; the port uses >= 1.

DEFERRED: none in this section. The contract notes on the 18 entries at login being sent to that player only, and on the save after a restart, are not in this file.
CORE-NEEDS: see the follow_up.

## Resolution

### 2026-12-28T03:30:15Z · @conductor

Research notes logic in research/notes.rs: note data and repair, progress, matching, lost research, table press, crucible experiment, with unit tests for each rule.
