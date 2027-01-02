---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-contracts-sun-moon-rainbow-b
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts A: sun, dark sun, moon, dark moon and rainbow symbols (second)

Write the second, independent contract of each pair for the same five symbols, from the part spec alone and without copying other_b2-contracts-sun-moon-rainbow-a. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: sun_normal, sun_dark, moon_normal, moon_dark, rainbow
Read first: spec 2. Systems
Files: planning/mods/mystcraft.contract_b/sun_normal.json, planning/mods/mystcraft.contract_b/sun_dark.json, planning/mods/mystcraft.contract_b/moon_normal.json, planning/mods/mystcraft.contract_b/moon_dark.json, planning/mods/mystcraft.contract_b/rainbow.json

## Comments

### 2026-12-31T20:42:41Z · @test-smith

[test-smith] done: Wrote second contract_b files for sun_normal (2 scenarios), sun_dark (1), moon_normal (1), moon_dark (1), rainbow (2). make contract-check MOD=mystcraft matches its contract.
Files: planning/mods/mystcraft.contract_b/sun_normal.json, planning/mods/mystcraft.contract_b/sun_dark.json, planning/mods/mystcraft.contract_b/moon_normal.json, planning/mods/mystcraft.contract_b/moon_dark.json, planning/mods/mystcraft.contract_b/rainbow.json
No existing contract_b file for these five features (render_rainbow.json covers the separate render feature, kept). Symbol ids in mystcraft_pages (sun_normal, sun_dark, moon_normal, moon_dark, rainbow) are the feature ids, not verified against the Java; the harness run will confirm. Not observable and noted in each file: rarity, poem words, random period/offset, sunset band alpha, rain fade (kept as read).

## Resolution

### 2026-12-31T20:42:41Z · @conductor

Wrote second contract_b files for sun_normal (2 scenarios), sun_dark (1), moon_normal (1), moon_dark (1), rainbow (2). make contract-check MOD=mystcraft matches its contract.
