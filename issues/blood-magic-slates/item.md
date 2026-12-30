---
created: 2026-12-28
updated: 2026-12-29
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:altar-slates
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
- needs-split
blocked_by: ['@blood-magic-bloodstone', '@blood-magic-altar-6', '@blood-magic-contracts', '@blood-magic-contracts-2']
---

# blood_magic: Slates: blank, reinforced, imbued, demonic, ethereal

hooks/src/glue/altar.rs (after the bloodstone ticket): the slate items. Made on the altar: blank_slate from stone (tier 1, 1000 LP), reinforced_slate from blank (tier 2, 2000 LP), imbued_slate from reinforced (tier 3, 5000 LP), demonic_slate from imbued (tier 4, 15000 LP). ethereal_slate: read its class. Done: contract-check is clean for the five ids and their scenarios at their levels pass.

Size: ~90k tokens.
Covers: blank_slate, reinforced_slate, imbued_slate, demonic_slate, ethereal_slate
Read first: spec ALTAR RECIPES (`AlchemicalWizardry#initAltarRecipes`, registry `api/altarRecipeRegistry/AltarRecipeRegistry.java`)
Files: mods/blood_magic/hooks/src/glue/altar.rs

## Comments

### 2026-12-29T22:03:56Z · @hook-engineer

[hook-engineer] partial: All five slates were already registered with content, textures and altar recipes (rows match the outline's rows 22, 29, 26, 15, 16). Added the one missing behaviour: the two-line tooltip of AWBaseItems on blank, reinforced, imbued and demonic slates (the ethereal slate's class, ItemComponents, has none), with a contract attribute and photo scenario each. Partial only because no scenario has been played: this slice excluded native_build and game runs.
Files: mods/blood_magic/hooks/src/glue/altar.rs, mods/blood_magic/hooks/src/lib.rs, planning/mods/blood_magic.contract/blank_slate.json, planning/mods/blood_magic.contract/reinforced_slate.json, planning/mods/blood_magic.contract/imbued_slate.json, planning/mods/blood_magic.contract/demonic_slate.json
clippy of the hooks crate: clean. rustfmt --check altar.rs: clean. contract-check: 5 problems before and after, none on a slate. check-mods: [OK] with entity-attribute warnings on demon mobs, not slates. Not run: agent-gate, native_build, any scenario. The new scenarios' region and min_changed 600 are worked out for an 854x480 window at GUI scale 2, not measured.

### 2026-12-29T22:11:52Z · @hook-engineer

[hook-engineer] partial: second worker started

### 2026-12-29T22:11:53Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-29T22:42:14Z · @hook-engineer

[hook-engineer] partial: Contracts and generator done; contract-check 5 -> 1. Build queued on the horizon lock; NOTHING PLAYED IN A GAME YET.
["gen_contracts_altar.py was edited but NOT run: its output has fewer scenarios than the contract files on disk (2-6 later ones per file would be lost) and changes steps of others.", "The new expulsion, plinth, sneaking and drop scenarios are unplayed."]

### 2026-12-29T22:42:14Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
