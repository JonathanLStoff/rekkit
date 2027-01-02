---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:enchant-luck-rolls
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-enchantment-data', '@openblocks-explosive-last', '@openblocks-explosive-last-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Luck rolls, canFlimFlam, prank choice and the registry table (pure)

Pure Rust, no engine types. luck.rs: the hit rule (diff = armour levels total / 3 as an integer, minus the held item's level; above 0 gives the attacker diff rolls, below 0 gives the victim -diff rolls, 0 gives none; each roll is a d20 from an injected source; a 20 sets forceNext; each roll takes its value off luck; luck below -30 after the hits sets forceNext); the check rule (forceNext: true, cooldown 300, forceNext cleared; else luck at or below 30 and the cooldown counted down to 0 gives true with cooldown set to 300 and probability p = 1.5 * |atan(luck / 250)| / pi; else false); the luck change of a prank (luck -= cost). choice.rs: the 17-entry table of the spec's prank table (key, cost, weight, luck range, safe, silent); the blacklist (safeOnly; the listed names removed, or with reverseBlacklist only the listed names run; unknown names are reported and ignored); a weighted order without repeats from an injected random; the first prank whose action returns true is used, one per check; a prank whose action fails is skipped. The actions are a trait the caller gives, so this file has no prank code. Unit tests: p at luck 0, -30, -100, -250, -500, -1000 (0, 5.7, 18.2, 37.5, 52.9, 63.3 per cent) and never above 75; the 300-tick delay and a check about every 301 ticks at luck 30 or below; the hit margins for diff 3, -1 and 0 and a roll of 20; the blacklist both ways; the weights over many draws; every cost negative. Done: cargo test passes for luck.rs and choice.rs.

Size: ~150k tokens.
Covers: player_luck, flim_flam_enchantment, flim_flam_registry
Read first: spec Flim Flam enchantment (EnchantmentFlimFlam, FlimFlamEnchantmentsHandler), Player luck (FlimFlamEnchantmentsHandler.Luck), Pranks registry (FlimFlamRegistry, blacklist)
Java: FlimFlamEnchantmentsHandler.Luck, FlimFlamEnchantmentsHandler#deliverKarma, FlimFlamRegistry
Files: mods/openblocks/src/enchant/luck.rs, mods/openblocks/src/enchant/choice.rs

## Comments

### 2026-12-31T01:16:04Z · @domain-builder

[domain-builder] done: Hit rule, probability, table of 17, blacklist and weighted order; pure, unit tests pass
Files: mods/openblocks/src/enchant/luck.rs, mods/openblocks/src/enchant/choice.rs, planning/mods/openblocks.contract/zz_luck.json
cargo test (793 passed) and clippy pass. DEFERRED: none. Used in the game by the luck store and registry (runs bbl1, bbl2, bbl5). The hit rule itself is proven by unit tests only.

## Resolution

### 2026-12-31T01:16:04Z · @conductor

Hit rule, probability, table of 17, blacklist and weighted order; pure, unit tests pass
