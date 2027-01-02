---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: soul-shards-4
labels:
- step:4
- mod:oxidized_shards
- role:content-author
- needs-human
closed: 2026-12-29
---

# oxidized_shards: creative tab id

The creative tab's file kept its old name, so the tab's id is oxidized_shards:soul_shards instead of oxidized_shards:oxidized_shards (spec, "Creative tab"). Rename content/data/oxidized_shards/horizon/creative_tab/soul_shards.json to oxidized_shards.json (git mv); its contents stay. Check that the language key is the tab's.

Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/creative_tab/
Done when: make check-mods MOD=oxidized_shards passes.

## Comments

### 2026-12-28T19:37:03Z · @content-author

[content-author] blocked: Rename not done: git mv was refused with 'This command requires approval', which a subagent cannot obtain. No files changed; the tab id is still oxidized_shards:soul_shards.
STATUS: blocked. COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys changed. CHECK: make check-mods MOD=oxidized_shards pass, contract-check OWNER=content-author pass, content-gen wrote 0 files; all three ran on the UNRENAMED tree, so they do not show the ticket is done (check-mods does not catch the wrong tab id). Remaining, with approval, from the repo root: git mv mods/oxidized_shards/content/data/oxidized_shards/horizon/creative_tab/soul_shards.json mods/oxidized_shards/content/data/oxidized_shards/horizon/creative_tab/oxidized_shards.json ; then rerun the three checks. Language key verified: the tab's title is itemGroup.oxidized_shards.oxidized_shards and en_us.json line 2 defines it as 'Oxidized Shards', so no lang change is needed. No other route to the rename was tried, and no copy was made (it would register two tabs). MISSING: the rename.

## Resolution

### 2026-12-29T06:20:14Z · @issuectl

No rename needed; no file was renamed. A tab named like its mod keeps the original's name, as in rusty_nether_ores (nether_ores.json). The spec and items.json named the wrong id and are corrected instead.
