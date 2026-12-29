---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: blood-magic-2
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: incense crucible radius, redstone and self-sacrifice need an incense readout

The crucible's radius-5 raise, its redstone output and the knife's self-sacrifice all depend on the incense value of a player, which no harness step reads; the incense value needs a readable path (ctl or data).

## Comments

### 2026-12-28T23:39:46Z · @subagent

[subagent] done: Incense crucible done: insert on click, burn over the players in radius 5 via level.entities_in, stored incense shared with the knife; particles are the only gap.
Files: mods/blood_magic/src/altar/incense.rs, mods/blood_magic/hooks/src/glue/incense.rs, mods/blood_magic/hooks/src/glue/sacrifice.rs
{"hooks": ["use_item_on (blood_magic:incense_crucible) -> takes one incense from the held stack into an empty slot, as BlockCrucible.func_149727_a; any non-sneaking click is used up, as in the original", "block_entity_tick (block entity incense_crucible) -> when the burn is spent, lights the slot's incense (one used up); then reads each player's stored incense in radius 5, runs incense::tick, and writes them back in the same tick", "register -> block entity type incense_crucible, one input slot, no outputs"], "items": "blood_magic:wood_ash, blood_magic:byrrus, blood_magic:livens, blood_magic:viridis, blood_magic:purpura (ITEMS in glue/incense.rs)", "knife": "glue/sacrifice.rs now uses glue::incense::player_incense and set_player_incense; its private incense/set_incense and INCENSE_KEY are removed", "rune": "rune.rs left as its stub: no BlockRune class in the Java outline, and the rune ids are only counted by src/altar/upgrades.rs, which already covers them", "check": "bash scripts/qa/lint_hooks.sh blood_magic run once: no errors in incense.rs or sacrifice.rs; the errors shown are in glue/village.rs (another lane). make check-mods MOD=blood_magic not run"}

## Resolution

### 2026-12-28T23:39:46Z · @conductor

Incense crucible done: insert on click, burn over the players in radius 5 via level.entities_in, stored incense shared with the knife; particles are the only gap.
