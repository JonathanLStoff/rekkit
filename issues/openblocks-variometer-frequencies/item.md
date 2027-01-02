---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:glider-vario
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-hangglider-hang', '@openblocks-hangglider-hang-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Variometer: frequencies, averaging, beeper samples (pure Rust, unit tests)

Pure Rust: vario.rs holds the average-to-frequency rule (sink: 300 to 600 Hz, beep rate 0; lift: 600 to 2000 Hz, beep rate 4 to 24), the five-tick window with its divide by 4.0, the volume steps (start 2560, then varioVolume << 8, range 2 to 20 by 2), and the watchdog rule (11 missed wakes of 50 ms). beeper.rs holds the sample rule: 44100 Hz 16-bit mono, 5512-sample buffers, the 50 Hz per buffer glide, the linear sweep within a buffer, the phase kept between buffers, the amplitude max(volume * master, 2), the gate (N = 44100 / rate, none at rate 0). Unit tests for each frequency edge, the window, the volume steps and clamps, the watchdog count, and the gate and the continuous tone. Done: cargo test passes for vario.rs and beeper.rs; the level-3 scenarios of variometer_sound pass at their level.

Size: ~120k tokens.
Covers: variometer_sound
Read first: spec variometer
Java: EntityHangGlider#updateVario, Vario#incVolume, Vario#resetWatchdog, BeepGenerator#generateSamplesWithSweep, BeepGenerator#setBeepFrequency
Files: mods/openblocks/src/glider/vario.rs, mods/openblocks/src/glider/beeper.rs

## Comments

### 2026-12-30T15:06:12Z · @domain-builder

[domain-builder] done: Variometer state, tones, volume steps, watchdog and the beeper's samples as pure Rust with unit tests
Files: mods/openblocks/src/glider/vario.rs, mods/openblocks/src/glider/beeper.rs
Samples are i16 values, the byte order is the mixer's matter. A pause is one sample longer than a beep, as in the Java. The five-tick window stands in flight.rs. TEST: cargo test (mods/openblocks, all glider tests) pass, clippy -D warnings clean, contract-check names nothing of these features. CORE-NEEDS: none.

## Resolution

### 2026-12-30T15:06:12Z · @conductor

Variometer state, tones, volume steps, watchdog and the beeper's samples as pure Rust with unit tests
