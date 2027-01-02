---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:test-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: add the two interactions e2e-gen still finds

# thaumrust_3: add the two interactions e2e-gen still finds

`make e2e-gen MOD=thaumrust_3 ARGS=--check` says tests/e2e_actions.json lacks 2 interactions from the contract. Write them (`make e2e-gen MOD=thaumrust_3`), check them against the block's contract, and see that --check is clean.

Acceptance
- [ ] e2e-gen --check is clean and the two are right.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/tests/e2e_actions.json

## Comments

### 2026-12-29T08:05:42Z · @test-smith

[test-smith] done: Added the 2 missing stage_3 interactions; e2e-gen --check is clean and agent-gate passes (on its second run).
Files: mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 0 Rust tests added; 2 e2e interactions added (minecraft:torch on arcane_levitator; iron_golem_guardian[custom_data={core:4}] on minecraft:stone). cargo test passes, 1 existing test is ignored.
E2E: dry-run pass (not played in a live game).
CHECKED: against the contract scenarios they come from: arcane_levitator.json 'a torch stands at its side and not on its top', and the golem placed on stone in golem_dart_launcher.json. The Java was not re-read. The interaction entries carry no face or result, so the torch's side/top rule is asserted only by the contract scenario.
GATE: the first agent-gate run failed in hooks/src/glue/blocks/arcane_bore_dig.rs (unused import mined; ore_cluster and dug_up not found). I did not touch that file. It was modified at 03:00:38, and a rerun about 4 minutes later passed, so it looks like another agent's edit in progress.
GIT: git ls-files and git diff print nothing for tests/e2e_actions.json, so it appears untracked: make sure it is added when committing.
UNTESTED: nothing further in this ticket's scope.

## Resolution

### 2026-12-29T08:05:42Z · @conductor

Added the 2 missing stage_3 interactions; e2e-gen --check is clean and agent-gate passes (on its second run).
