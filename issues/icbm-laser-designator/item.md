---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:radar_emp-laser-designator
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-contracts-radar', '@icbm-contracts-radar-2', '@icbm-signal-disrupter', '@icbm-launcher-registry', '@icbm-launcher-control', '@icbm-cruise-launcher', '@icbm-launcher-screens']
---

# rustbm: Laser designator: frequency and air strike

Add the designator's frequency (NBT), the launcher pick-up, the 400-block air-strike call (5000 J threshold, 200-block launcher box, same-frequency launchers, cruise targets on the hit block) and the strike timer (20-tick messages, one launch every 40 ticks). Reads frequency.rs, does not edit it. Done: contract-check clean for laser_designator; its level 2 and 3 scenarios pass.

Size: ~150k tokens.
Covers: laser_designator, air_strike_call
Read first: spec radar_emp: laser designator
Java: ItLeiSheZhiBiao#a, ItLeiSheZhiBiao#getFrequency, ItLeiSheZhiBiao#setFrequency
Files: mods/icbm/src/launcher.rs, mods/icbm/hooks/src/glue/launcher.rs
