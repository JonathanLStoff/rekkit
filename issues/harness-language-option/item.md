---
created: 2026-12-31
updated: 2026-12-31
type: feature
status: done
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# harness: a language option for try.py

No switch for it; REKKIT_GAME_FPS was used to write lang: into options.txt. run_part.py also fails to print Chinese on a cp932 console, and relog reads the tick rate in English only.

## Resolution

### 2026-12-31T14:55:22Z · @conductor

Done: REKKIT_GAME_OPTIONS="lang:de_de" (e2e_harness.py) sets any game option for one run. Used with clouds switched on in run cl2; the options text was checked for lang.
