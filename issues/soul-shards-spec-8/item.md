---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: soul-shards-3-2
labels:
- step:3
- mod:oxidized_shards
- role:domain-builder
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards spec: which light animals, blazes, silverfish, slimes and bats use

'Soul cage spawn rules' defines light once, darkened by the hour and by 10 in a thunderstorm, and the code follows it for every row. From memory of 1.4.7 (vanilla's classes are not in our archives, so not checked), animals used the full light without the hour's darkening, so cows would also spawn on open grass at night, and the fixed 10 for thunder applied to the dark-loving monsters only. If confirmed, correct the spec, then is_pasture and light() in mods/oxidized_shards/src/spawn_rules.rs.

## Comments

### 2026-12-28T18:27:32Z · @conductor

Confirmed from memory of 1.4.7 by the conductor too (vanilla's classes are not in the archives, a person reviews the numbers). The spec's section 'Soul cage spawn rules' is corrected. Do: in mods/oxidized_shards/src/spawn_rules.rs, is_pasture (and the any-other animal row) reads the full light, no darkening at all; the fixed 10 for a thunderstorm applies only to the 'dark' rule; blaze, silverfish, slime and bat use the ordinary darkening of the hour and weather. Say in the Place trait what each reading gives. Unit tests for a cow on open grass at midnight and for a blaze and a zombie in a thunderstorm at noon.
Files: mods/oxidized_shards/src/spawn_rules.rs. Done when: the crate's tests pass. If the hooks' Place impl must change, say so in a follow_up.

### 2026-12-28T18:41:06Z · @domain-builder

[domain-builder] done: Animals read the full light, by night too; the fixed 10 for a thunderstorm applies to the 'dark' rule only; blaze, silverfish, slime and bat use the ordinary darkening of hour and weather.
Files: mods/oxidized_shards/src/spawn_rules.rs
STATUS: done
FILES: mods/oxidized_shards/src/spawn_rules.rs (is_pasture, is_dark, light, new full_light and light_less; docs of Place's light readings; two new tests: only_monsters_of_the_dark_take_a_storm_as_10, animals_spawn_on_open_grass_at_midnight).
TEST: cargo test pass (58); cargo clippy -D warnings pass; contract-check pass; cargo fmt --check clean.
DEFERRED: none. The rules follow the corrected spec, whose numbers are from memory of 1.4.7 and wait for a person's review.
HOOKS: the Place impl in mods/oxidized_shards/hooks/src/cage.rs needs no change: the trait's methods are the same, sky_light is the Sky layer's brightness and sky_darkening is get_sky_darken. Not checked in the engine: that get_sky_darken includes the weather, which blaze, silverfish, slime and bat now rely on in a storm (before, the fixed 10 hid it). The unit tests give the darkening themselves, so they do not show it.
CORE-NEEDS: none

## Resolution

### 2026-12-28T18:41:08Z · @conductor

Animals read the full light, by night too; the fixed 10 for a thunderstorm applies to the 'dark' rule only; blaze, silverfish, slime and bat use the ordinary darkening of hour and weather.
