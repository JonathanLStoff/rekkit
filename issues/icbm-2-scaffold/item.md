---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: achingly-humdrum-wall
labels:
- mod:icbm
- step:2
- story
blocked_by: ['@icbm-1-spec']
---

# rustbm: 2 Scaffold

## Description

## Comments

### 2026-12-28T08:16:13Z · @scaffolder

[scaffolder] partial: RustBM scaffold created; check-mods, clippy (mod and hooks) and cargo test pass. The requested game=26.4.1 key is rejected by the validator and was omitted.
Files: mods/icbm/Cargo.toml, mods/icbm/src/lib.rs, mods/icbm/src/**/*.rs (empty modules, one doc line each), mods/icbm/hooks/Cargo.toml, mods/icbm/hooks/src/lib.rs, mods/icbm/hooks/src/glue/mod.rs, mods/icbm/hooks/src/glue/*.rs (13 register stubs), mods/icbm/content/horizon-mod.toml, mods/icbm/content/assets/icbm/lang/en_us.json, mods/icbm/asset-map.json, mods/icbm/horizon-registry.toml, mods/icbm/README.md
CHECK make check-mods MOD=rustbm (first run) -> FAIL, exit 1:
[ERROR] mods\rustbm\content\horizon-mod.toml: unknown keys ['game']
CHECK make check-mods MOD=rustbm (after dropping game, first run) -> FAIL, exit 1:
[ERROR] mods\rustbm\content\horizon-mod.toml: content mods must set api = '0.2'
CHECK make check-mods MOD=rustbm (final) -> PASS, exit 0:
[OK] Validated rustbm v0.1.0 (content files: 1, native sources: 15, hooks API: mod_api)
CHECK cargo clippy --manifest-path mods/icbm/Cargo.toml --all-targets -> PASS (no warnings), exit 0:
    Checking rustbm v0.1.0 (C:\Users\legoc\Desktop\Code_Projects\rekkit\mods\rustbm)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.83s
CHECK cargo clippy --manifest-path mods/icbm/hooks/Cargo.toml --all-targets -> PASS (no warnings), exit 0:
    Checking rekkit-icbm-hooks v0.1.0 (C:\Users\legoc\Desktop\Code_Projects\rekkit\mods\rustbm\hooks)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.71s
CHECK cargo test -q --manifest-path mods/icbm/Cargo.toml -> PASS, exit 0:
    test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Deviations: game key omitted (validator rejects it; example_mod has none); api = "0.2" added as example_mod does. lint_hooks.sh --help was not usable (treated --help as a mod path); clippy run directly instead. No tests/ dir (none required by check-mods).
