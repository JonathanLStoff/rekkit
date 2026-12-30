---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
---

# example_mod: ender_tune.json uses the recipe type example_mod:frequency_tune, which no hook registers

## Description

mods/example_mod/content/data/example_mod/recipe/ender_tune.json has type example_mod:frequency_tune. src/lib.rs:383 names it, but nothing in hooks/src/lib.rs registers a recipe type or serializer, so the game skips the recipe. New mods copy example_mod's shapes, so they copy this too: register it in the hooks crate, or take the recipe out. Seen while porting rusty_nether_ores; not changed there.
