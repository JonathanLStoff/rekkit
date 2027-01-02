---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: high
epic: soul-shards-9
labels:
- ticket
- step:9
- mod:oxidized_shards
- role:scribe
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: README, registry credit and the mod table

1. Write mods/oxidized_shards/README.md as the other mods' READMEs are (copy the shape of one finished mod, e.g. mods/rusty_nether_ores/README.md): what the mod is, that it is a Rust port of Soul Shards by ShadwDrgn (Direwolf20 1.4.7), its blocks and items, how to collect souls, the cage tiers, the soul forge, the settings (config/oxidized_shards.toml), and what differs from the original. Take the facts from the spec with make spec-show SECTION=... (sections on tiers, cage, forge, settings, "port decisions"). Say plainly that the cage has a limit of 200 cage-made mobs within 128 blocks from tier 3, and why.
2. mods/oxidized_shards/horizon-registry.toml line 9 must read: Rust port of **Soul Shards** by ShadwDrgn.
3. The mod table in the root README.md: a row for Oxidized Shards like the others.

No em dashes, no AI mention. Files: mods/oxidized_shards/README.md, mods/oxidized_shards/horizon-registry.toml, README.md. Done when: make check-mods MOD=oxidized_shards passes. Leave live results out; the conductor adds them.

## Comments

### 2026-12-28T22:48:08Z · @scribe

[scribe] done: Wrote the Oxidized Shards README and fixed the registry credit; the root README already had the mod's row, so it is unchanged. make check-mods MOD=oxidized_shards passes.
Files: mods/oxidized_shards/README.md, mods/oxidized_shards/horizon-registry.toml
STATUS: done. FILES: mods/oxidized_shards/README.md, mods/oxidized_shards/horizon-registry.toml. The ticket's model, mods/rusty_nether_ores/README.md, does not exist in this worktree; the shape follows mods/not_enough_items/README.md. The root README.md row for Oxidized Shards (line 49) was already there: Planning and Code Finished ticked, Parity Tested, Assets Created and Done not ticked. I left the marks as they are, for the conductor to set after the live results. The README's facts come from the spec, checked against the code for the cage limit, the setting, the mob tags and the soul forge recipes. The README's /give command and cargo test command were not run. Engine gaps in the tracker were not looked up, as role subagents may not use it; the README names only the gap in the spec (Horizon cannot be asked for a mob's spawn rules). No live results are in the README.

## Resolution

### 2026-12-28T22:48:08Z · @conductor

Wrote the Oxidized Shards README and fixed the registry credit; the root README already had the mod's row, so it is unchanged. make check-mods MOD=oxidized_shards passes.
