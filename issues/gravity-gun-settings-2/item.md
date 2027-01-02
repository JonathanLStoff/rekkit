---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:other-settings
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@gravity-gun-contracts-9', '@gravity-gun-contracts-10', '@gravity-gun-gun', '@gravity-gun-hook', '@gravity-gun-held']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Settings files, read live

src/settings.rs (no Horizon types): both files' default texts with comments, reading a text into values with the default for anything bad, and reading grabBlockListIDs into names, tags and states. hooks settings.rs: register_configs with a Common and a Client file, config_loading and config_reloading (check the mod id), all settings behind the one function entities-wiring made, plus the four client ones: enableSounds, equipGraviGunSound, customModel, forceCustomModel, which the equip sound and the held model read next. enableSounds 0 drops gravrust_gun: sounds in the play_sound hook. The default fuel is glowstone dust: correct it if the wiring has redstone. Done: builds; unit tests for defaults, each bad value, each kind of list entry, whitelist; a file saved while playing is in force within two seconds. The settings scenarios pass once the keys and the pull are in.

Size: ~150k tokens.
Covers: settings
Read first: spec Settings file, 2.14 Settings and grab lists, Hook modules
Java: Settings#mapInfo
Files: mods/gravrust_gun/src/settings.rs, mods/gravrust_gun/src/lib.rs, mods/gravrust_gun/hooks/src/settings.rs, mods/gravrust_gun/hooks/src/lib.rs

## Comments

### 2026-12-28T17:52:54Z · @hook-engineer

[hook-engineer] done: Both settings files are registered, parsed with defaults for bad values, and re-read on save; enableSounds 0 drops the mod's sounds. Builds, unit tests, clippy and the gate pass; the live reload has not been played in the game.
Files: mods/gravrust_gun/src/settings.rs, mods/gravrust_gun/src/lib.rs, mods/gravrust_gun/Cargo.toml, mods/gravrust_gun/Cargo.lock, mods/gravrust_gun/hooks/src/settings.rs, mods/gravrust_gun/hooks/src/lib.rs, mods/gravrust_gun/hooks/src/targeting.rs, mods/gravrust_gun/hooks/Cargo.lock
STATUS: done
HOOKS: register_configs -> a Common and a Client file, by Horizon's default names (config/gravity_gun-common.toml, config/gravity_gun-client.toml); config_loading, config_reloading -> settings::read: checks mod_id, replaces the settings in force, logs one warning per bad value on each read; play_sound -> sound = None for gravrust_gun: sounds when enableSounds is 0.
GAPS: none.
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass; hooks tests and clippy -D warnings pass.
NOT CHECKED: 'a file saved while playing is in force within two seconds' rests on Horizon's documented once-a-second file check; no game was started. The settings scenarios wait for the keys and the pull.
FOR THE NEXT TICKETS: settings() now returns Arc<Settings>, call it each time instead of keeping it. Which blocks the gun takes: settings().lists_block(name, properties, |tag| ...) gives `listed` for rules::block_allowed; the tag comes without its '#'. Fuel: settings().fuel_item() is glowstone dust, or customFuelId with customFuel. The default was not wired as redstone: only the customFuelId default is redstone, as the spec says. Client: settings().client.{sounds, equip_sound, custom_model, forced_model}. The mode enums moved to gravity::settings; the hooks' settings module re-exports BlockMode, EntityMode and Settings.
CHOICES: a boolean takes only 0 or 1 (true/false is a wrong type, so the default); a file that is not TOML gives all defaults with one warning; a name without a namespace is minecraft:; a state matches on the properties it names; customFuelAmount takes 0 and up. The names in the files are checked for form only, not for being in the registry. CommonProxy#loadProperties could not be shown with DIR=GravityGun1.4.7v2 (no such folder), so the ranges come from the spec and Settings#mapInfo. The crate now depends on toml 1.

## Resolution

### 2026-12-28T17:52:54Z · @conductor

Both settings files are registered, parsed with defaults for bad values, and re-read on save; enableSounds 0 drops the mod's sounds. Builds, unit tests, clippy and the gate pass; the live reload has n
