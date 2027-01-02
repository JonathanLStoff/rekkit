---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: only English texts, the original has 15 translations

## Description

## Comments

### 2026-12-31T14:37:30Z · @domain-builder-pro

[domain-builder-pro] done: 15 translations of the original added as language files; played in German and Chinese. The info book does not break Chinese lines (code, follow-up).
Files: mods/openblocks/content/assets/openblocks/lang/de_de.json, mods/openblocks/content/assets/openblocks/lang/es_ar.json, mods/openblocks/content/assets/openblocks/lang/es_es.json, mods/openblocks/content/assets/openblocks/lang/es_mx.json, mods/openblocks/content/assets/openblocks/lang/es_uy.json, mods/openblocks/content/assets/openblocks/lang/es_ve.json, mods/openblocks/content/assets/openblocks/lang/et_ee.json, mods/openblocks/content/assets/openblocks/lang/fr_fr.json, mods/openblocks/content/assets/openblocks/lang/it_it.json, mods/openblocks/content/assets/openblocks/lang/ko_kr.json, mods/openblocks/content/assets/openblocks/lang/nl_nl.json, mods/openblocks/content/assets/openblocks/lang/pl_pl.json, mods/openblocks/content/assets/openblocks/lang/pt_br.json, mods/openblocks/content/assets/openblocks/lang/ru_ru.json, mods/openblocks/content/assets/openblocks/lang/zh_cn.json
STATUS: done (data only). TEST: make check-mods MOD=openblocks pass; own check of all files pass (valid JSON, no BOM, no double keys, keys in en_us and in its order, placeholders, \n and colour codes as in en_us).
BUILD: native-data-fe6d63687aa7 (data build, no compile; made before the settings agent's later Rust changes).
RUNS: lgde (de_de) 5 scenarios, 4 pass; lgzh (zh_cn) 5 scenarios, 3 pass. The failures are the tests' English: 'filled tank item' expects 'Liquid XP Tank' (both runs), and the harness's relog reads the English tick rate line (zh). The first lgzh run played nothing: run_part.py could not print Chinese on this console (PYTHONUTF8=1 mends it).
LANGUAGE IN THE HARNESS: no switch for it. Used REKKIT_GAME_FPS=$'30\nlang:de_de', which goes as it is into options.txt.
COUNT: de 261, es_es/ar/mx/uy/ve 260 each (the five source files are identical), it 276, ru 268, zh 266, ko 168, et 111, pl 102, pt_br 67, fr 53, nl 15 of 298 keys. The rest is English in the original too, or missing there, or has no counterpart (11 keys).
FALLBACK: horizon-client-core/src/lang.rs, Language::load_with: en_us first, then the chosen language over it. es_mx etc. do not read a mod's es_es, so each has its file.
LEFT OUT: block.openblocks.guide.description in de, zh and the 5 es: they tell of an older guide (shift-click for the shape, obsidian), untrue here.
MENDED, words kept, only line breaks moved to the count of en_us: hangglider (es, it, ru, zh), unprepared_stencil (de, it, zh), credits (fr, ko, zh), laststand (ko), autoanvil (ru: a broken '.n\n'; zh), autoenchantmenttable, donation_station, paintmixer, tank, crane_control, luggage, paint_brush, config and restore_inv (zh; config: one comma became a full stop). Colour codes: de credits *Direwolf20...* to bold, ko credits' translator line not bold, zh restore_inv TAB bold, it §l/§r to §L/§R. es trophy: space at the end removed. %d, %.2f, %.1f, %06X became what en_us has; ru luck_current keeps its order with %2$s and %1$s.
ENCODING: the sources are good UTF-8; no broken letters found by pattern.
LOCALES: all 15 are in the game's language list (pack.mcmeta).
UNPROVEN: the other 13 languages were not played; the widths of their texts are computed from the game's font. I did not read every translation against the English: only those with another length, breaks or codes. Some sources hold English sentences (de restore_inv, ko config and unstable), left as they are.

## Resolution

### 2026-12-31T14:37:30Z · @conductor

15 translations of the original added as language files; played in German and Chinese. The info book does not break Chinese lines (code, follow-up).
