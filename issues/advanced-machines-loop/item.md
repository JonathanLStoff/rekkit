---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: advanced-machines-3-2
labels:
- key:machines-sounds
- mod:advanced_rustchines
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@advanced-machines-block']
closed: 2026-12-29
closed_by: conductor
---

# advanced_rustchines: Loop and interrupt sounds, smoke, sound config

IC2's operation loops while active, the interrupt sound when the speed reaches 0, smoke on the active Rotary Macerator and Singularity Compressor, and the three sound keys in the config. Done: it builds and runs without a log error; a person listens to the sounds.

Size: ~70k tokens.
Covers: sounds, config
Read first: spec 2.6 Sound, faces and smoke, 2.7 Config
Java: TileEntityAdvancedMachine#onNetworkEvent, BlockAdvancedMachines:159-173
Files: mods/advanced_rustchines/hooks/src/glue/effects.rs, mods/advanced_rustchines/hooks/src/glue/machines.rs, mods/advanced_rustchines/hooks/src/lib.rs

## Comments

### 2026-12-29T23:29:12Z · @hook-engineer

[hook-engineer] done: The three loops, the interrupt sound, the smoke and the sound config are wired in hooks/src/glue/effects.rs. fmt, clippy -D warnings, contract-check and check-mods pass; nothing was run in the game and nobody has listened to a sound.
Files: mods/advanced_rustchines/hooks/src/glue/effects.rs, mods/advanced_rustchines/hooks/src/glue/mod.rs, mods/advanced_rustchines/hooks/src/glue/machines.rs, mods/advanced_rustchines/hooks/src/lib.rs
Loops (client, while the block is active=true): inrustrialcraft_2:machines.macerator_op / compressor_op / extractor_op, stopped by a client tick when the block is idle, gone or unloaded. Interrupt (server, on Done::interrupted): inrustrialcraft_2:machines.interrupt_one. All four are IC2's own events; the mod whose namespace a sound has must be installed, else silence. Smoke: 4 minecraft:smoke per random display tick on an active Rotary Macerator or Singularity Compressor. Config: config/advanced_rustchines.toml (Common) with advMaceratorSound, advCompressorSound, advExtractorSound and interuptSound (original spelling; the original reads it and ignores it, the port honours it); values are sound event ids, not .ogg paths; "null" is silence, and a null loop also silences the interrupt, as in the Java. A changed config reaches a loop the next time it starts. A loop the sound engine drops itself (e.g. on a resource reload) stays silent until the machine stops and starts again; unverified, IC2's port has the same shape. make agent-gate was not run: the lead limited the checks to four, and no test suite.

## Resolution

### 2026-12-29T23:29:12Z · @conductor

The three loops, the interrupt sound, the smoke and the sound config are wired in hooks/src/glue/effects.rs. fmt, clippy -D warnings, contract-check and check-mods pass; nothing was run in the game an
