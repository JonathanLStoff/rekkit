---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: open
priority: high
---

# Recipe conflict check: find crafting recipes that accept the same grid

## Description

Asked by the user on 2026-12-30, after the OpenBlocks wrench turned out to have vanilla's iron bars recipe and could not be crafted. No check finds this today (`make check-mods` does not).

Build a check that reads the crafting recipes of every mod and of vanilla (the installed 26.4.1 jar; skip vanilla with a clear message when it is not there), expands `#` tags, and reports two recipes that accept the same grid and give different results: shaped (moved and mirrored), shapeless, and shaped against shapeless. Machine recipes with the same inputs in one recipe type are a second step.

- A clash with vanilla or inside one mod fails `make check-mods MOD=<id>`. A clash between two mods is only listed, because the pack decides it (`pack-recipe-overrides`).
- An accepted clash goes into a small list with its reason (the allowed list is a person's to edit).

A one-off scan on 2026-12-30 (3458 crafting recipes, 3 seconds, branch feat/openblocks) found 32 clashes: 3 with vanilla (`rustyrails:stone_brick_mossy_wall`, `rustyrails:iron_ingot_from_nuggets`, `inrustrialcraft_2:copper_block`), 13 inside inrustrialcraft_2 (looks like the UU-matter recipes, for example `chiseled_stone_bricks` and `ink_sac`; not checked against the original), 16 between mods (mostly bronze tools and armour of inrustrialcraft_2 and thermal_expansion). It does not yet read 318 vanilla recipes of other kinds, special recipes made by code, or ingredients that ask for item data, so some of the 32 may be false.
