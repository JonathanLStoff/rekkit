---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:other_a-config-recipes
- mod:mystcraft
- role:domain-builder-pro
- step:2
- ticket
- needs-split
blocked_by: ['@mystcraft-contracts-config', '@mystcraft-contracts-b-19']
---

# mystcraft: Config categories and recipe toggles

Five config categories; ink vial always, seven recipes gated by their general toggle. Ink vial takes two black dye and the vanilla potion (id 373), empty container is the glass bottle; the other six recipes use the ingredients in the spec's Recipes table (feather and the ids are inferred from other 1.4.7 mods). Done: toggling each option removes exactly its recipe; the ink vial is always registered.

Size: ~80k tokens.
Covers: mystcraft_config, recipe_toggles
Read first: spec Config, Recipes
Java: MystConfig#MystConfig, RecipesMyst#addRecipes
Files: mods/mystcraft/src/config.rs, mods/mystcraft/src/recipes.rs

## Comments

### 2026-12-31T20:47:51Z · @domain-builder-pro

[domain-builder-pro] partial: Ink vial is always registered; the seven toggled recipes are gated by their general toggle and a toggle off removes only its recipe. Config is parsed once and defaults written. The five Forge categories (texture, entity, debug, symbol, instability) are not represented: the file is flat key=value with no section headers, and the entity, item and block id keys are not read here.
Files: mods/mystcraft/src/config.rs, mods/mystcraft/src/recipes.rs
Call sites: hooks lib.rs:50 (Config::parse), lib.rs:88 (default_text), lib.rs:42 (recipes::enabled), lib.rs:242 (recipes::TOGGLED loop). Recipe ingredients in content/data/mystcraft/recipe match the spec table (gen_recipes.py). Not changed: adding sections changes the on-disk config format, so it needs a decision.

### 2026-12-31T20:47:51Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T21:20:37Z · @hook-engineer

[hook-engineer] partial: Config keys audited against code. Used: options.instability (lib.rs, commands.rs), options.difficultyoverride (ages.rs), seven options.crafting.<name>.enabled toggles (recipes::enabled via Toggle load conditions; seven data recipes reference mystcraft:<name>_recipe; ink vial has no condition). Dead: options.renderlabels and options.providerId are parsed into Config but nothing reads them. No code edits.
Files: mods/mystcraft/src/config.rs, mods/mystcraft/src/recipes.rs, mods/mystcraft/hooks/src/lib.rs, mods/mystcraft/content/data/mystcraft/recipe/ink_vial.json
Per-option list: instability used; difficulty used; renderlabels dead; providerId dead; crafting linkbook, notebook, receptacle, lectern, bookstand, desk, binder used. Entity, item and block id keys from the spec are not in this file and are not read; Horizon assigns registry ids. Planning/horizon-gaps.md line 199 is struck: recipe toggles work via register_load_conditions. Not built; no game scenario run.

### 2026-12-31T21:20:37Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
