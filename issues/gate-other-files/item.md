---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: high
closed: 2026-12-30
closed_by: conductor
---

# Stop gate: an agent is held up by another agent's file, and tickets get lost from its record

## Description

On 2026-12-30 the OpenBlocks canvas agent was finished at 06:46 and could hand in only at 07:54. `scripts/fleet/guard.py gate` refused its report because `mods/openblocks/src/imaginary/colours.rs` was not formatted, a file of another agent in the same worktree. It was told to edit only its own files, so it waited.

Two faults:
1. `run_checks` checks the whole mod (`session.touched` holds only `mods/<id>`), so with two agents in one worktree each is held up by the other's unfinished files. Proposed: for a subagent, rustfmt only the files it wrote itself; clippy and tests of the whole mod stay with the conductor's gate.
2. The gate runs these checks only when the session's record holds no tickets. The canvas agent had fetched 12 tickets and its record held none; the imaginary agent had fetched 16 and its record held 9. So one agent was checked for everything and the other for nothing, which is why the unformatted file got through. Cause not found; a guess is that two hook calls at the same time overwrite each other's record (`Session.save` writes the whole file without a lock).

A person decides about changes to the guard.

## Resolution

### 2026-12-30T13:35:18Z · @conductor

Done on chore/gate-own-files (20184942a, 6d5463254) and here (b4ceb8bad): own files only, lost tickets explained and mended, 24 tests.
