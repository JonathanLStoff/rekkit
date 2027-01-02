---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:glider-vario-hooks
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-config-table', '@openblocks-asset-map', '@openblocks-variometer-frequencies', '@openblocks-hang-glider']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Variometer keys and audio stream

keys.rs registers the three mappings at client start only when hanggliderEnableThermal is on (vario_switch code 47, vol_up and vol_down unbound), with the edge rule per key and the toggle and volume calls into vario.rs. audio.rs opens one open_audio_stream of 44100 Hz 16-bit mono and feeds beeper.rs's samples in 5512-sample buffers while the variometer is enabled and the owner's glider is out; a failed open is a warning, never a crash. The watchdog stops the feed when the glider or the switch goes off. Done: the scenarios of variometer_keys (levels 1 and 3) and variometer_sound (levels 1 and 3) pass; make contract-check clean for them.

Size: ~120k tokens.
Covers: variometer_keys, variometer_sound
Read first: spec variometer, variometer keys
Java: KeyInputHandler#setup, KeyInputHandler#onKeyInput, Vario#toggle, BeepGenerator#writeSample
Files: mods/openblocks/hooks/src/glider/keys.rs, mods/openblocks/hooks/src/glider/audio.rs

## Comments

### 2026-12-30T15:20:10Z · @subagent

[subagent] partial: The V key switches the variometer on in the game; no sound has ever been played, because the test game has no audio output.
Files: mods/openblocks/hooks/src/glider/keys.rs, mods/openblocks/hooks/src/glider/audio.rs, mods/openblocks/src/glider/vario.rs, mods/openblocks/src/glider/beeper.rs, mods/openblocks/hooks/src/lib.rs
STATUS: partial
SEEN in the log of gl4 (build native-050b304-f8b99deadca7), in which V was pressed with a glider out: four lines 'the variometer stays silent: audio output is unavailable'. So the key is registered and reaches the variometer, which asks for its stream.
NOT PROVEN: that anything can be heard, how it sounds, its delay, and that it falls silent when the glider goes. The tones are covered by unit tests only.
NOT TRIED: the two volume keys, which have no key until the player chooses one; the keys being absent when enableThermal is off.
A temporary log line was taken out of audio.rs after the last build, so the file has not been compiled in its present form.
LEFT: build, make hooks-cargo, and a person who listens.

### 2026-12-30T15:20:11Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-30T16:40:24Z · @domain-builder-pro

[domain-builder-pro] partial: The switch key works and the sound is asked for; the two volume keys were never pressed in the game
Files: mods/openblocks/hooks/src/glider/keys.rs, mods/openblocks/hooks/src/glider/audio.rs
CHANGED: each press writes a line to the log (variometer on/off, volume n), as the game shows nothing. SEEN in the logs of gl9 and gl10 (both cut off, so no passes): V switches on, off, on, and while a glider is out the variometer asks for its stream and warns once that audio output is unavailable, without a crash. NOT PROVEN in the game: volume up and down. They are unbound, as in the original, and the scenario that binds them stopped at the pause menu before it reached the key screen; their steps and limits (2 to 20 by 2) have unit tests only. No sound was heard: a PERSON has to listen. TO DO: bind the keys with a scenario that has no wait step while the menu is open (clicks on 'Options...', 'Controls...', 'Key Binds...', 'Not Bound'), then read the log. RUNS: gl3 and gl4 are the earlier agent's, on build f8b99deadca7. gl5 on ab3e18af1585. gl7 (7 of 7, ended) played on another agent's build f9ec2fd45024, finished a minute before this agent's edits to entity.rs and keys.rs, so it does not prove the new follow code. gl8 (6 of 6, ended) on ea0bc81b866b with the present source. gl11 (5 of 6, ended) on ed0d70b6aedb with the present source. gl9 and gl10 (both --drawn) were CUT OFF and are no passes: a scenario of this agent pressed esc, the pause menu stopped the game, and the wait after it never ended. The run budget (6) is used up. TEST: cargo test (mods/openblocks) 514 pass; clippy -D warnings clean; hooks-cargo rc 0 (one warning, in src/paint/mixer.rs, not the glider's); check-mods rc 0. CORE-NEEDS: none.

### 2026-12-30T16:40:25Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T17:26:12Z · @conductor

Built; on, off and the volume from 2 to 20 seen in the game log of gl14. The sound itself: openblocks-person-has.
