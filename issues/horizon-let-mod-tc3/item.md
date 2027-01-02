---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: let a mod read the note block instrument of any block state

The engine knows it (StateFacts.instrument in horizon-world) but no host call gives it. The arcane ear must compare the instrument the game gives the block below it and uses its own table by tags and names (tc::arcane_ear::tone_below), which can differ for rarer and modded blocks. Replace the table once the call exists.
