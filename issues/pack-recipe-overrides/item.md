---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: open
priority: normal
---

# Pack recipe changes: a KubeJS-like layer for each pack recreation

## Description

Asked by the user on 2026-12-30: packs settle clashes between mods (those that are not with vanilla) with something like KubeJS, and our pack recreations should support that.

What is known (checked on 2026-12-30):
- Agrarian Skies 2 shipped MineTweaker3 and ModTweaker2. Their scripts are not in `assets/agrarian`, which holds only the mod jars; they come from the pack's own files and must be fetched. Whether Tekkit Classic, Direwolf20 and Voltz changed recipes (through configs, for example) is not looked up.
- A `.hpack` lists mods; its `overrides/` may hold settings files, resource packs and the stored settings of its mods, but no data packs (`horizon-mod-package/src/modpack.rs`, `check_override`).
- The engine reads `neoforge:conditions` in recipes, so a recipe can be switched off by a condition.

Proposed: one small content-only mod for each pack (for example `rekkit_agrarian_recipes`), listed in that pack's `.hpack`, holding the pack's recipe changes as data: added, replaced and removed recipes, for crafting and for machines, plus a preferred mod for each shared material. A person-readable file per pack is turned into that data by a script, so nobody writes JSON for each change.

To settle first: does one mod's recipe with the same id replace another mod's, and in which order (not checked)? If not, a gap for `horizon`. Then: translate the MineTweaker scripts, and let the recipe conflict check (`recipe-conflict-check`) run for one pack with its changes, so that a pack is finished only when no clash is left undecided.
