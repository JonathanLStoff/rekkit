---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
---

# buildrust: emerald item pipe scenario 'pulls what its filters name, in turn (2)' fails

## Description

Seen 12-30 in run bcs2 (ccrustsensors + buildrust build, tmp/qa/bins_cs2 era): the scenario 'pulls what its filters name, in turn (2)' of planning/mods/buildrust.contract/pipe_items_emerald.json failed. It is buildrust's own scenario, not caused by ccrustsensors (triaged in target/fleet/slices/ccsensors-p4-play.md). Not yet decided whether the scenario or the pipe's round-robin over its filter slots is wrong: play it alone on a buildrust-only build first. Also unconfirmed: extra_rustpipes' 9 block loot tables use the same 'condition' key as buildrust's; check the engine reads it (target/fleet/slices/additional-pipes-p3-play.md).
