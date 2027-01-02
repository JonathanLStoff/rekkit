---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: in a village the highlighter powers itself through the block under it, so its lines show without redstone

## Description

## Comments

### 2026-12-31T17:47:48Z · @domain-builder-pro

[domain-builder-pro] done: The village highlighter shows its lines only with a signal that is not its own; what it gives out is unchanged.
Files: mods/openblocks/src/redstone/village_highlighter.rs, mods/openblocks/hooks/src/redstone/village_highlighter.rs, planning/mods/openblocks.contract/zz_glass.json
`powered` is now decided in one place, the block entity's tick, every tick (before: placement, neighbour change and every tenth tick), so a lever shows within a tick or so. Its own signal is skipped directly and through any solid block beside it; every other source beside it or on that block counts.
WIRE: a lit wire beside it counts when the highlighter is not giving (no village). In a village I follow the wire, at most 64 wires: the highlighter's own light falls by one with each wire, so a wire brighter than that has another source, and so has one beside a source that is no wire. This is a bounded search, not one through the whole wire. Without it a lever at the end of a wire would do nothing in a village, where the wire always reads 15.
NOT TOLD APART: a source farther than the 64 wires or 15 steps; a weak one (a comparator) whose light is below the highlighter's own where it joins, unless it touches a wire that was followed. A repeater fed by the highlighter and leading back to it counts as a source and keeps it lit. Two highlighters side by side in a village light each other.
TRIALS: 3 in zz_glass.json, all fail on native-050b304-183ce08d5d0b (glold4), pass on native-050b304-3828e3cd3744 (glhead2: 6 of 6 with the older ones; the drawn older ones in glf1, 7 of 7 with the gl trials). powered=false was read at 4 moments over 40 ticks, not at each tick.
make agent-gate MOD=openblocks: passed. 909 domain tests and the hooks crate's tests pass. Build: native-050b304-3828e3cd3744 (2 builds made).

### 2026-12-31T17:54:28Z · @conductor

Checked by the lead: photos right, trials pass (glf1, glhead2). Difference text corrected. Commit bb9b513ff.

## Resolution

### 2026-12-31T17:47:48Z · @conductor

The village highlighter shows its lines only with a signal that is not its own; what it gives out is unchanged.
