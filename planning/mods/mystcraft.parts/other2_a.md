# mystcraft: other2_a (weather symbols, instability providers and data tables)

Source: the 1.4.7 build (0.10.1.00). Symbol and instability classes from other2_half1. The main mod class and the config file are not in this list; see Open items.

## Symbol registrations (weather)

Registered in the symbol data initializer. Each symbol adds its own weather controller to the age. Instability cost of every weather symbol is 0 (no override of the instability modifier). Rarity is set in the rarity data table (default 1.0 if unset). Words are the poem words from the poem data table.

| symbol id | display name | what it does to the age | rarity | instability cost | poem words |
|---|---|---|---|---|---|
| weather_on | Eternal Weather | rain strength pinned to 1.0 (always raining) | 0.82 | 0 | Sustain, Static, Tradition, Stimulate |
| weather_off | No Weather | rain strength pinned to 0.0 (never raining) | 0.76 | 0 | Sustain, Static, Stimulate, Energy |
| weather_rain | Eternal Rain | rain strength 1.0, fixed biome set to rain biome | 0.82 | 0 | Sustain, Static, Rebirth, Growth |
| weather_storm | Eternal Storm | rain 1.0, thunder 1.0, fixed storm biome, lightning check | 0.82 | 0 | Sustain, Static, Nature, Power |
| weather_snow | Eternal Snow | rain strength 1.0, fixed snow biome, snow temperature | 0.82 | 0 | Sustain, Static, Inhibit, Energy |
| weather_cloudy | Overcast | rain strength 1.0, fixed overcast biome | 0.82 | 0 | Sustain, Static, Believe, Motion |
| weather_norm | Normal Weather | rain 12000 ticks on, 168000 cooldown; thunder 12000 on (base 3600), 168000 cooldown | 0.93 | 0 | Sustain, Dynamic, Tradition, Balance |
| weather_fast | Fast Weather | rain cooldown base 6000; thunder 6000 on (base 1800), cooldown 84000 (base 6000) | 0.89 | 0 | Sustain, Dynamic, Tradition, Spur |
| weather_slow | Slow Weather | rain 24000 ticks on, 336000 cooldown; thunder 24000 on (base 7200), 336000 cooldown | 0.89 | 0 | Sustain, Dynamic, Tradition, Inhibit |

Decisions:
- Registry id is the original's identifier in snake_case (the original's `WeatherNorm` becomes `weather_norm`; `WeatherOn` becomes `weather_on`).
- Eternal and fixed-state weather symbols set rain strength to 1.0 or 0.0 with no cooldown; the timed symbols use the duration and cooldown numbers above. Fast's rain duration is not read in this pass; use the same rule as normal weather with the cooldown above, and record it as an open item if it differs.

## Instability providers

Each provider is one instability source with a stabilization value (the stability threshold it costs), a minimum and maximum instability at which it is active, and a maximum level. Ids are the original's identifiers in snake_case.

| provider id | stabilization | minimum instability | maximum instability | max level | effect |
|---|---|---|---|---|---|
| blindness | 250 | 375 | none | 1 | blindness effect |
| confusion | 75 | 300 | none | 1 | confusion effect |
| crumble | 250 | 500 | none | 20 | crumble effect, one per level |
| erosion | 100 | 300 | none | 2 | erosion effect, one per level |
| explosion | 50 | 300 | none | 20 | explosion effect, one per level |
| decay_black | 500 | 700 | none | 1 | black decay effect |
| decay_blue | 300 | 400 | none | 1 | blue decay effect |
| decay_purple | 300 | 400 | none | 1 | purple decay effect |
| decay_red | 300 | 400 | none | 1 | red decay effect |
| decay_white | 750 | 1000 | none | 1 | white decay effect |
| enemy_regeneration | 75 | none | none | 10 | enemy regeneration effect |
| fatigue | 125 | none | none | 8 | fatigue effect |
| hunger | 150 | 150 | none | 8 | hunger effect |
| lightning | 75 | none | none | 20 | lightning effect |
| meteor | 375 | 525 | none | none | meteor effect |
| poison | 150 | 150 | none | 10 | poison effect, id `poisonedSurface` in the original |
| scorched | 150 | 225 | none | 2 | scorched effect |
| slow | 75 | none | none | 9 | slow effect |
| volcano | 225 | 375 | none | 3 | volcano effect |

Decisions:
- The decay green provider has stability and minimum values in the data table (stability 300, minimum 400) but no provider class is in this list. Its status is an open item; plan it as a provider with the same numbers if the classes are found elsewhere.
- Maximum instability is unset (none) for every provider here; a provider with no maximum stays active above its minimum.
- The meteor provider has no max level; treat it as a single active source.
- Instability values are kept as the original (classic-bug-policy item 16).

## Tuning constants (the config surface for this part)

These are the instability tuning tables. They are not a config file; values are the defaults.

| constant | default | used for |
|---|---|---|
| extra.sun | 25 * 4 = 100 | added score when the age has no sun symbol |
| extra.moon | 25 * 4 = 100 | added score when the age has no moon symbol |
| extra.biome | 25 * 4 = 100 | added score when the age has no biome symbol |
| extra.controller | 50 * 4 = 200 | added score when the age has no controller |
| missing.* | 25 / 25 / 25 / 50 | base values behind the extra.* entries above |
| symbol.accelerated | 250 | instability cost of the accelerated environment symbol |
| symbol.denseores | 600 | instability cost of the dense ores symbol |
| symbol.charged | -(lightning stability) / 3 = -25 | instability change for the charged symbol |
| symbol.meteors | -(meteors stability) / 3 = -125 | instability change for the meteor symbol |
| symbol.explosion | -(explosion stability) / 2 = -25 | instability change for the explosion symbol |
| symbol.scorched | -(scorched stability) / 2 = -75 | instability change for the scorched symbol |

Decisions:
- Age instability and dense ores stay as the original (classic-bug-policy item 16). No other config is changed.

## Open items

- The main mod class and the config file were not in this list; they belong to another part's pass (`other2_half2` or `other`).
- Fast weather's rain duration was not read; check against its Java before the ticket's done check.
- The decay green provider class is not in this list (see above).
- The weather controller base's shared update logic (`WeatherControllerBase`, `WeatherControllerToggleable`) was outlined but its bodies were not read here.
