---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3-8
labels:
- step:8
closed: 2026-12-28
closed_by: conductor
---

# harness: hooks crates are never compiled into the game

Found on the first run of thaumrust_3 in the game, 2026-12-28. `scripts/e2e_harness.py` builds in only the old mixin bundles
(`native/mixins/<id>/`, and only with a pinned mixins revision). Mods on the 26.4.1 API have a `hooks/` crate (`mod_api::Hooks`);
the harness ignores it, says "Using the cached build <rev>-e3b0c44298fc" (the digest of nothing) and runs the game with the content only.
Every hook of every such mod is therefore untested in the game. Also: a mod the game refuses to load
("Horizon: mod <id> not loaded: ...") should end the run at once with that line, not fail 7,000 steps one by one;
and check-mods should refuse what the game's own content loader refuses.

## Comments

### 2026-12-28T14:34:23Z · @conductor

Harness changed (scripts/e2e_harness.py): hook_packages + compile_in add each mod's hooks crate (package_hooks.py's flat package) to the staged game source and to the list main_with starts with; the package goes beside the game in horizon-native-mods/<id>; a mod the game refuses ends the run at once with the reason. Horizon 241c96ae has no published SDK, so cargo horizon-mod cannot be used for it. Being tried on thaumrust_3; the maintainers' other mods with hooks/ use the same path from now on. Still open: check-mods should refuse what the game's loader refuses (sounds naming a material).

### 2026-12-28T14:57:04Z · @conductor

Works: thaumrust_3 loads in the game with its hooks crate compiled in (first build 563 s, later ones about 35 s; load check 26 s). Remaining: check-mods should refuse a sounds value that is no block; try one of the other mods with hooks/ at step 8.

## Resolution

### 2026-12-28T15:21:40Z · @conductor

Harness compiles hooks crates in, stops with the reason when the game refuses a mod; check-mods refuses a sounds value that is no vanilla block (tried on every mod's block files).
