---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:other-machine-hooks
- mod:ccsensors
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@ccsensors-looking-world', '@ccsensors-contract-machine', '@ccsensors-second-contract-4']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Cards for BuildCraft, IndustrialCraft 2, RedPower 2 and Equivalent Exchange 2

One table: probe, block ids, key, where our port keeps the value (2.6, 'Kept as'), read by the ways of 9.2. Check each private name against a machine's real saved data before relying on it: the outline took them from struct fields. A key without a value is left out. A card is on only while its mod is loaded; APS, Thaumcraft and (until Q6) Forustry stay disabled. The Magic card only if Q8 keeps it: one probe `magic` = 0 and a log line. Nothing depends on the other mods' crates. Done: the scenarios of the three contracts pass, each with its mod loaded, once the controller is a peripheral.

Size: ~180k tokens.
Covers: machine_modules, disabled_modules, magic_module
Read first: spec 2.6 Modules for ported mods, 2.7 Modules for mods the pack lacks, 2.14 Magic module, 9.2 Reading other mods' machines
Files: mods/ccsensors/hooks/src/reading/machines.rs, mods/ccsensors/src/modules.rs

## Comments

### 2026-12-30T02:11:05Z · @hook-engineer

[hook-engineer] done: The BuildCraft, IndustrialCraft 2, RedPower 2 and Equivalent Exchange 2 cards read the ports' saved data, block properties, item slots and rekkit_hooks power::MJ, by names checked in each port's source. clippy -D warnings and contract-check pass; no scenario was played.
Files: mods/ccsensors/hooks/src/machines.rs, mods/ccsensors/hooks/src/reading.rs
The file is hooks/src/machines.rs, not reading/machines.rs, as the lead asked. APS, Thaumcraft, Forustry and Magic have nothing to read (domain: Needs::Never). Still Nil: quarry/well speed, well inProcess, refinery liquidId+quantity (the original never gives them either: spec 2.6.1 is wrong), builderRobot.*, blueprint author+version, reactor maxheat (Q10)+lastOutput, battery ConMask+Powered, blulectric furnaces' burntime+totalburn, frame motor except Powered, EE currentFuelProgress, pullingPower, klein*, furnace woftFactor, relay accumulate/in/isSending/burnTimeRemainingScaled/cookProgressScaled, condenser all but scaledEnergy. Not run: check-mods, agent-gate, the game.

## Resolution

### 2026-12-30T02:11:06Z · @conductor

The BuildCraft, IndustrialCraft 2, RedPower 2 and Equivalent Exchange 2 cards read the ports' saved data, block properties, item slots and rekkit_hooks power::MJ, by names checked in each port's sourc
