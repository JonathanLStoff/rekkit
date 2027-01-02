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

# openblocks: fifth independent review: the repairs, and what the first four did not look at

## Description

## Comments

### 2026-12-31T09:29:07Z · @parity-critic

[parity-critic] done: Fifth review: no blocker, 3 major (reversed textures, small sonic glasses, rare loot), 9 minor; the repairs of 80b451427 are right.
A, commit 80b451427: every repair compared with its Java; no finding, nothing broken found.
Screens (item dropper, block placer, panel, paint buttons, mixer, drawing table vs GuiItemDropper, GuiPaintMixer, GuiDrawingTable, BaseGuiContainer, GuiComponent*): 2 minor.
Side selector (GuiComponentSideSelector, Trackball, SidePicker): 1 minor.
Renderers in the brief's list: mirrored textures (major), tank (minor); canvas, guide, autoanvil, autoenchantmenttable, vacuumhopper, sprinkler, xpshower, luggage: none. Also compared: crane magnet, fan, glider wing, flying golden eye, projector, flag, village highlighter: none; worn sonic glasses: 1 major.
Trophies (TrophyHandler, renderers, mob models from memory): 1 minor. Golden egg and Mini Me model numbers: none.
Lang and tooltips: none. Info book: 1 minor.
Recipes (Config#register and the recipe classes): 1 minor. Loot: 1 major, 1 minor.
death/store with gzip and the command: none.
Sprinkler and devnull at HEAD (not the uncommitted changes): sprinkler none, devnull 1 minor. Unproven note: the sprinkler's block_entity_tick replies Changed every tick, so its chunk may be saved more often than needed.
Not reviewed: glider item model and leaning player, cartographer_draw, sky_draw, draw_backpack, imaginary/draw, paint can, path and rope ladder models.
Nothing was built or played; 1.7.10 vanilla and Forge code is from memory where said.

## Resolution

### 2026-12-31T09:29:08Z · @conductor

Fifth review: no blocker, 3 major (reversed textures, small sonic glasses, rare loot), 9 minor; the repairs of 80b451427 are right.
