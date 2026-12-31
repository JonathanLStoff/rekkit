---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: independent review 1 of 4: transport, redstone, simple, gadgets, world, decor

## Description

## Comments

### 2026-12-31T05:44:58Z · @parity-critic

[parity-critic] done: Transport, redstone, simple, gadgets, world and decor compared with the Java: no blocker, 4 major and 7 minor follow-ups.
Only read, nothing built or played; vanilla 1.7.10 behaviour is from memory where said.
transport: elevators, fan (blocks, tile entities, handlers): only the shared 'solid' finding.
redstone: big button, target, bear trap, village highlighter: only the shared 'solid' finding.
simple: heal, ladder, path, rope ladder, scaffolding, sponge, stick: ladder, 'solid', one to play.
world: block breaker, block placer, item dropper, cannon, item projectile, library actions: 3 found, 2 to play. item_dropper_screen not read.
gadgets: /dev/null, cursor, wrench, tasty clay and bricks, slimalyzer, pedometer, sonic glasses and sound icons, info book, lore: 6 findings. Tail of the lore grammar (after 'POWER') and PageBuilder not compared; pictures of /dev/null only skimmed.
decor: flag, sky, trophy with all behaviours, trophy drop, donation station: 5. trophy_item_models and the pose table src/decor/trophy_draw.rs not read; recipes not compared with Config.
Tally: 0 blockers, 4 major, 7 minor follow-ups (some hold several points).

## Resolution

### 2026-12-31T05:44:59Z · @conductor

Transport, redstone, simple, gadgets, world and decor compared with the Java: no blocker, 4 major and 7 minor follow-ups.
