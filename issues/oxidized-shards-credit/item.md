---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: soul-shards-4
labels:
- ticket
- step:4
- mod:oxidized_shards
- role:content-author
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: credit the original under its own name

The rename put the new name into the credit of the original. In mods/oxidized_shards/content/ the credits and description lines that name ShadwDrgn must credit the original: "Soul Shards by ShadwDrgn" (description: "..., as in Soul Shards by ShadwDrgn."). Only those lines; the mod's own name stays Oxidized Shards.

Files: mods/oxidized_shards/content/horizon-mod.toml and mods/oxidized_shards/asset-map.json
Done when: no line says "Oxidized Shards by ShadwDrgn"; make check-mods MOD=oxidized_shards passes.

## Comments

### 2026-12-28T19:11:57Z · @content-author

[content-author] done: The asset-map credits and the manifest description now credit "Soul Shards by ShadwDrgn"; the mod's own name is unchanged.
Files: mods/oxidized_shards/asset-map.json, mods/oxidized_shards/content/horizon-mod.toml
STATUS: done. COUNTS: no blocks, items, recipes, loot tables or lang keys changed; 2 text lines. CHECK: make check-mods MOD=oxidized_shards pass; content-gen wrote 0 files (26 kept); contract-check OWNER=content-author pass. MISSING: none. No line under mods/oxidized_shards says "Oxidized Shards by ShadwDrgn".

## Resolution

### 2026-12-28T19:11:58Z · @conductor

The asset-map credits and the manifest description now credit "Soul Shards by ShadwDrgn"; the mod's own name is unchanged.
