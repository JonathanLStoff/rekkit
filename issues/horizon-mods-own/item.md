---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: duplicate
priority: high
labels: [horizon]
closed: 2026-12-29
closed_by: conductor
---

# horizon: a mod's own log lines never reach the game's log

## Description

A hooks dll has its own copy of the log crate and nothing gives it a logger, so every log::error!, warn! and info! in mods/*/hooks is dropped. Found by gravrust_gun. No line written by a mod is in any saved latest.log of the three ports, and Horizon has no call that hands its logger over. Two effects: players never see a mod's warnings, and the harness's game log check (stage 8) cannot fail on an error a mod reports itself (over 150 such calls in the mods). Workaround: log::set_logger in the mod and Messages::console_log (mods/gravrust_gun/hooks/src/logging.rs, not yet proven live). When proven, move it to crates/rekkit_hooks.

## Resolution

### 2026-12-29T06:27:53Z · @conductor

Same as horizon-log-lines.
