---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:core-config
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-core']
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Config: incense colours and gap-fill defaults

src/config.rs: the BloodMagicConfiguration values with the defaults of the gap-fill section. Incense colour list default "100,f; 80,7; 60,e; 40,6; 25,c; 10,4". Read the other defaults there (lockdown, altar and ritual costs). Unknown keys are ignored on load. Done: the crate builds and a config load gives every default; covers the config feature, which has no contract id.

Size: ~100k tokens.
Covers: config
Read first: spec Config (BloodMagicConfiguration), Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298)
Java: BloodMagicConfiguration#syncConfig
Files: mods/blood_magic/src/config.rs

## Comments

### 2026-12-28T19:34:04Z · @domain-builder

[domain-builder] done: Config struct with the gap-fill options and defaults in config.rs; clippy and rustfmt pass.
Files: mods/blood_magic/src/config.rs
FILES: mods/blood_magic/src/config.rs. Config is serde with #[serde(default)] and a Default impl holding every gap-fill default: color_list (DEFAULT_COLOR_LIST "100,f; 80,7; 60,e; 40,6; 25,c; 10,4"), dungeon loot chances, 17 custom potion IDs, meteor settings and ore-weight lists (diamond 4 pairs, stone 3, iron 8, netherStar 7), allowed crushed ores, WimpySettings, ritual/weak/alchemy blacklists as BTreeMap<String,bool> (empty means all false), teleposer blacklist (empty), demon configs, sigil Lp costs, weak ritual costs (5000 each), ClientSettings HUD offsets and ritual animation. LOCKDOWN_ALTAR const false, since syncConfig forces lockdownAltar off. parse(text) falls back to defaults on bad JSON, matching not_enough_items. Unknown keys are ignored by serde. Ritual costs (rituals_a) are excluded per spec. TEST: cargo clippy -q --manifest-path mods/blood_magic/Cargo.toml --all-targets -- -D warnings: pass (exit 0); rustfmt --check: pass. No tests written per instruction. DEFERRED: ritual costs (rituals_a.md); nothing else. CORE-NEEDS: none.

## Resolution

### 2026-12-28T19:34:04Z · @conductor

Config struct with the gap-fill options and defaults in config.rs; clippy and rustfmt pass.
