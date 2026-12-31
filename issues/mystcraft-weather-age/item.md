---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_a-weather-symbols
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-weather', '@mystcraft-contracts-b-6', '@mystcraft-contracts-weather-2', '@mystcraft-contracts-b-7']
---

# mystcraft: Weather age symbols: nine symbols, their controllers and poem words

Build the nine weather symbols with the rarity, poem words, and timed or fixed rain and thunder in the table. Done: make contract-check clean for weather symbols; their level 3 and 4 scenarios pass.

Size: ~120k tokens.
Covers: weather_on, weather_off, weather_rain, weather_storm, weather_snow, weather_cloudy, weather_norm, weather_fast, weather_slow
Read first: spec 2. Systems
Java: symbol_WeatherNormal#registerLogic, symbol_WeatherFast#WeatherController, symbol_WeatherStorm#WeatherController#tick, symbol_WeatherRain#WeatherController#getTemperatureAtHeight, SymbolData#initialize, SymbolRarityData#initialize, SymbolPoemData#initialize
Files: mods/mystcraft/src/symbols/weather.rs
