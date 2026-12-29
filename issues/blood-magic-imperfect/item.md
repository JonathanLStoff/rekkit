---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:ritual_core-imperfect
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-master', '@blood-magic-contracts-3', '@blood-magic-contracts-4']
closed: 2026-12-28
---

# blood_magic: Imperfect ritual stone block and right-click

Imperfect ritual stone (ImperfectRitualStone, registry imperfectRitualStone). Right-click hook (func_149727_a, 33-97) in ritual.rs follows the Java for what it does to the stone and the player. Done: make contract-check clean for imperfect_ritual_stone; its scenarios pass at their levels.

Size: ~120k tokens.
Covers: imperfect_ritual_stone
Read first: spec Imperfect ritual stone (ImperfectRitualStone#func_149727_a)
Java: ImperfectRitualStone#func_149727_a, ImperfectRitualStone#func_149651_a
Files: mods/blood_magic/src/ritual/imperfect.rs, mods/blood_magic/hooks/src/glue/ritual.rs

## Comments

### 2026-12-28T20:29:29Z · @domain-builder

[domain-builder] partial: Imperfect ritual stone right-click: water (lightning + LP), coal block (zombie spawn + lightning + LP), lapis block (lightning + LP), bedrock (lightning + LP + clicker Resistance 1 for 1200 ticks). Weather, time, and zombie potions are not in the acts API yet.
Files: mods/blood_magic/src/ritual/imperfect.rs, mods/blood_magic/hooks/src/glue/ritual.rs
STATUS: partial. TEST: cargo clippy -D warnings clean; scripts/qa/lint_hooks.sh blood_magic exit 0; make contract-check MOD=blood_magic OWNER=domain-builder pass. cargo test not run (user rule: no test runs unless asked). DEFERRED: thunderstorm weather (no weather act in the host API), night time set to the next 13800 mark (no time act), zombie potions (Act::Spawn returns no body id), ritualWeakDisabled* flags (not in Config), fake-player check (no glue counterpart), creative clicker pays nothing via Game::is_creative. Name mappings: field_150355_j = minecraft:water; field_150402_ci = minecraft:coal_block (confirmed in the spec's altar table); field_150368_y = minecraft:lapis_block and field_150357_h = minecraft:bedrock (vanilla 1.7.10 order, not confirmed); potion field_76426_n = fire_resistance, field_76420_g = strength, field_76429_m = resistance (from 1.7.10 MCP memory, not confirmed). Java returns true for water and zombie, false for night and resistance; the brief's 'false in every case' was not followed, the Java is. The rule does not check LP; the Java does not either, it syphons and goes on. syphon's bool result is ignored as the Java drain is. Config::default() is used because the glue does not load a config file yet. Only use_without_item is registered; a right-click holding an item does not reach this path. The rule's signature is click(world, net, config, pos, above, payer, clicker), not the pure LP-input form the design named.
