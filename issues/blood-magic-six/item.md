---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:ritual_core-inscription-tools
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-activation', '@blood-magic-contracts-3', '@blood-magic-contracts-4']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Six elemental inscription tools

Six inscription tools, ScribeTool with the element argument: water 1, fire 2, earth 3, dusk 5, dawn 6 (air's argument not read in the outline: check the Java). Each sets its element on the ritual stone as the Java does. Hook in ritual_items.rs. Done: make contract-check clean for the six ids; scenarios pass at their levels.

Size: ~150k tokens.
Covers: elemental_inscription_tool_water, elemental_inscription_tool_fire, elemental_inscription_tool_earth, elemental_inscription_tool_air, elemental_inscription_tool_dusk, elemental_inscription_tool_dawn
Read first: spec Blood Magic: item registry (slice: items)
Java: ScribeTool
Files: mods/blood_magic/src/ritual/mod.rs, mods/blood_magic/hooks/src/glue/ritual_items.rs

## Comments

### 2026-12-29T23:39:03Z · @domain-builder

[domain-builder] done: Six inscription tools checked against the Java: runes, wear, no LP, creative, sneak and same-rune clicks already matched; added the missing tooltip in the hooks glue. Not played in the game.
Files: mods/blood_magic/hooks/src/glue/ritual_items.rs
{
 "verified": "Against ScribeTool, its six subclasses, RitualStone#func_149727_a and SoulNetworkHandler#checkAndSetItemPlayer: ink types water 1, fire 2, earth 3, air 4, dusk 5, dawn 6; stack 1, durability 10; a survival write adds 1 wear, a creative write none; no LP; a stone already carrying that rune is still written and still wears the tool; a tool at 10 is refused and the click falls through to the air use (wear 9); a sneak click skips the stone and acts as the air use; the air use binds an unbound tool and takes 1 wear off.",
 "fixed": "hooks glue: the tools had no tooltip. Added 'The writing is on the wall...' and 'Current Owner: <name>' once bound (ScribeTool#func_77624_a).",
 "checks": "domain cargo check, clippy --all-targets -D warnings, fmt: pass. hooks-cargo clippy --all-targets -D warnings: pass. contract-check: 0 problems. check-mods: OK (existing entity-attribute warnings, not these items). cargo test and the game were not run.",
 "scenarios_to_play": {
  "elemental_inscription_tool_water": [
   "scribe takes ten uses and then the tool is spent",
   "scribe sets the stone to its ink type",
   "scribe sets the stone to ink type 1 [b]",
   "scribe costs no LP [b]",
   "ten scribes wear the tool to durability 10, the eleventh is refused [b]",
   "right-click in the air repairs one use [b]",
   "elemental_inscription_tool_water: L2: durability 10 [w]"
  ],
  "elemental_inscription_tool_fire": [
   "scribe takes ten uses and then the tool is spent",
   "scribe sets the stone to its ink type",
   "scribe sets the stone to ink type 2 [b]",
   "scribe costs no LP [b]",
   "ten scribes wear the tool to durability 10, the eleventh is refused [b]",
   "right-click in the air repairs one use [b]",
   "elemental_inscription_tool_fire: L2: durability 10 [w]"
  ],
  "elemental_inscription_tool_earth": [
   "scribe takes ten uses and then the tool is spent",
   "scribe sets the stone to its ink type",
   "scribe sets the stone to ink type 3 [b]",
   "scribe costs no LP [b]",
   "ten scribes wear the tool to durability 10, the eleventh is refused [b]",
   "right-click in the air repairs one use [b]",
   "elemental_inscription_tool_earth: L2: durability 10 [w]"
  ],
  "elemental_inscription_tool_air": [
   "scribe takes ten uses and then the tool is spent",
   "scribe sets the stone to its ink type",
   "scribe sets the stone to ink type 4 [b]",
   "scribe costs no LP [b]",
   "ten scribes wear the tool to durability 10, the eleventh is refused [b]",
   "right-click in the air repairs one use [b]",
   "elemental_inscription_tool_air: L2: durability 10 [w]"
  ],
  "elemental_inscription_tool_dusk": [
   "scribe takes ten uses and then the tool is spent",
   "scribe sets the stone to its ink type",
   "scribe sets the stone to ink type 5 [b]",
   "scribe costs no LP [b]",
   "ten scribes wear the tool to durability 10, the eleventh is refused [b]",
   "right-click in the air repairs one use [b]",
   "elemental_inscription_tool_dusk: L2: durability 10 [w]"
  ],
  "elemental_inscription_tool_dawn": [
   "scribe takes ten uses and then the tool is spent",
   "scribe sets the stone to its ink type",
   "scribe sets the stone to ink type 6 [b]",
   "scribe costs no LP [b]",
   "ten scribes wear the tool to durability 10, the eleventh is refused [b]",
   "right-click in the air repairs one use [b]",
   "elemental_inscription_tool_dawn: L2: durability 10 [w]"
  ]
 },
 "attributes_without_scenario": "None: both attributes of each tool are covered.",
 "behaviour_without_scenario": [
  "tooltip lines",
  "creative write takes no wear",
  "sneak click leaves the stone unchanged",
  "air use binds the tool to the holder"
 ],
 "deferred": "none",
 "core_needs": "none"
}

## Resolution

### 2026-12-29T23:39:04Z · @conductor

Six inscription tools checked against the Java: runes, wear, no LP, creative, sneak and same-rune clicks already matched; added the missing tooltip in the hooks glue. Not played in the game.
