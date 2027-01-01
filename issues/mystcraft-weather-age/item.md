---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_a-weather-symbols
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-weather', '@mystcraft-contracts-b-6', '@mystcraft-contracts-weather-2', '@mystcraft-contracts-b-7']
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Weather age symbols: nine symbols, their controllers and poem words

Build the nine weather symbols with the rarity, poem words, and timed or fixed rain and thunder in the table. Done: make contract-check clean for weather symbols; their level 3 and 4 scenarios pass.

Size: ~120k tokens.
Covers: weather_on, weather_off, weather_rain, weather_storm, weather_snow, weather_cloudy, weather_norm, weather_fast, weather_slow
Read first: spec 2. Systems
Java: symbol_WeatherNormal#registerLogic, symbol_WeatherFast#WeatherController, symbol_WeatherStorm#WeatherController#tick, symbol_WeatherRain#WeatherController#getTemperatureAtHeight, SymbolData#initialize, SymbolRarityData#initialize, SymbolPoemData#initialize
Files: mods/mystcraft/src/symbols/weather.rs

## Comments

### 2026-12-31T20:47:11Z · @domain-builder

[domain-builder] done: Fixed weather_cloudy fixed biome from minecraft:desert (no rain) to minecraft:forest (name settled in planning contract). weather_fast rain now on 12000 with 6000 cooldown (contract_b rain_cooldown_base 6000 and the 12000 on-time line); thunder stays 6000 on, 84000 cooldown. Rarities and poem words match the brief.
Files: mods/mystcraft/src/symbols/weather.rs
Decision: weather_fast rain on-time taken as 12000 (contract marks it an open item). Rain/thunder reach the age via AgeSpec.weather consumed by the hooks. clippy -D warnings clean; no public signature changed, hooks crate not rebuilt.

## Resolution

### 2026-12-31T20:47:11Z · @conductor

Fixed weather_cloudy fixed biome from minecraft:desert (no rain) to minecraft:forest (name settled in planning contract). weather_fast rain now on 12000 with 6000 cooldown (contract_b rain_cooldown_ba
