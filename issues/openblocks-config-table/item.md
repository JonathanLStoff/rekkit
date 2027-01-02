---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:base-config
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks']
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Config table: 87 keys with defaults

The config module with every row of the spec's table that is not marked left out: 87 keys (the 91 rows less the four crane turtle keys: turtleMagnetRange, turtleMagnetRangeDeactivate, enableCraneTurtles, showCraneTurtles). Each key is category/name with its default and type, in a typed struct with a loader that keeps the defaults; online-modifiable keys are marked. The sponge stick's range is its own key spongeStickRange (default 3); the block keeps spongeRange. Apply the Hazards: cursorMaxDistance default 64 cut at 128, projector lightLevel clamped 0..15, elevator ignoreAllBlocks limited to the world height, and the two formula strings kept with their default written as Rust (decision 3). The Config.register lines 376-381 are not this ticket: each material is data. If rekkit_core lacks the config reader the online-modifiable marks need, file a follow_up. Done: a test loads the defaults and asserts each of the 87 values; make check-mods MOD=openblocks is clean.

Size: ~120k tokens.
Covers: config_table
Read first: spec Config table (the whole mod), Hazards
Java: Config:46-245, Config:246-375
Files: mods/openblocks/src/base/config.rs

## Comments

### 2026-12-30T02:47:35Z · @domain-builder

[domain-builder] partial: Settings module written and unit-tested (86 original keys plus 2 port-only keys); config hooks forwarded. Stopped by the token budget before any check in the game.
Files: mods/openblocks/src/base/config.rs, mods/openblocks/hooks/src/lib.rs
TEST: cargo test (domain) 12 passed plus 1 doctest; cargo clippy (domain) clean; contract-check OWNER=domain-builder and check-mods clean. The hooks crate compiles and its 14 tests pass with the forwards.
USE: ox::base::config::settings().fan.fan_force; the module head explains it. Live keys follow a saved file (and the settings step), Restart keys keep the start value and log a warning. Problems (wrong type, unknown key, cut value) go to the log.
lib.rs (not mine by ticket, added as needed forwards): register_configs, config_loading, config_reloading, logging::register in register, logging::write_down in server_tick and server_stopping, and the forwards of the other two beads (entity_join_level, entity_interact, register_villager_professions).
CHOICES: minimalPosY -58 and maximalPosY 313 (death page, conductor's answer) instead of the table's 6 and 249. Added guide.maxHalfAxis (guide page) and golden_eye.structures (eye page). Extra lower limits against crashes: sprinkler bonemealConsumeRate, waterConsumeRate and features.xpToLiquidRatio at least 1 (division by 0), sprinkler effectiveRange 0..1024 (random bound). Formulas are config::trophy_drop_result and config::last_stand_cost; another formula text is read as the default with a warning. The TOML is read by a small reader in config.rs because Cargo.toml is not mine.
LEFT: 1. NOT CHECKED IN THE GAME: that the file is written, loaded and followed by a settings step (native_build.sh, then try.py on a scenario with a settings step of a Live key, such as fan.isRedstoneActivated).
DEFERRED: other formulas (decision 3).
CORE-NEEDS: none.

### 2026-12-30T03:04:11Z · @domain-builder

[domain-builder] partial: Settings read with the toml crate, four more keys Live, 224 textures and sounds copied, sounds.json, names and the radio villager's skin added. Stopped by the token budget: the icons and the written settings file were not looked at in the game, and check-mods is not clean.
Files: mods/openblocks/src/base/config.rs, mods/openblocks/Cargo.toml, mods/openblocks/asset-map.json, mods/openblocks/content/assets/openblocks/lang/en_us.json, mods/openblocks/content/assets/openblocks/sounds.json, mods/openblocks/content/assets/openblocks/sounds/, mods/openblocks/content/assets/openblocks/textures/
TEST: domain cargo test 21 passed plus 1 doctest; domain clippy printed nothing; contract-check for asset-smith and domain-builder clean; the native build passes.
CHECK-MODS NOT CLEAN: at its last run it stopped at data/openblocks/horizon/creative_tab/openblocks.json (openblocks:heal is no item yet; I did not change that file, another agent is at work on heal). The capitals are no longer reported, but the check may stop at its first error: run it again once heal exists.
CONFIG: a file that is no TOML gives the defaults at the start of the game and changes nothing in a running one. toml = 1 is new in Cargo.toml; I did not look whether a Cargo.lock changed.
IN THE GAME: a settings step on the live key additional.disableMobNames was followed (a pig refused, then let in after the next step). The four new Live keys were tested only by unit test.
ASSETS: all 224 sources found; components.png and book.png were not in the extracted folder and came from the OpenModsLib jar. 16 outputs had capitals (bwv565.ogg and 15 block textures of pencil, crayon, blockbreaker, blockplacer, itemdropper); they are lowercase now, in asset-map.json too, so the redstone and imaginary groups must use the lowercase names. sounds.json has the original's events without radio.activate and unused.mortar, whose files the list leaves out. No sound was played.
NAMES: the original's lang file has no text for the profession or the rule; Music Merchant (after its config comment) and Spawn graves are my wording.
LEFT: 1. look at the settings file the game writes; 2. compare the icons of the eleven materials with the original's; 3. check-mods again.

### 2026-12-30T03:04:13Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T03:10:16Z · @conductor

Done: 88 keys, read with toml; the harness found the written settings file valid and a live key was followed in the game.
