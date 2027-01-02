---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
blocked_by: ['@tc3-bore-dust']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Haste in creative flight and on the Traveller's boots, and five small points

# thaumrust_3: Haste in creative flight and on the Traveller's boots, and five small points

Left over from the last tickets. For each: do it, or say why it is not a difference.

1. **Haste must not speed up creative flight.** New with this ticket's effect. EventHandler:243 skips Haste while the player flies. The enchantment file has no such condition, and Horizon fires the flying speed event while flying too (horizon-client motion/ladder.rs:114-131), so worn.rs air_speed multiplies flight speed by up to 2.485. Fix in hooks/src/glue/items/worn.rs: apply the factor only when the player is not flying, on client and server. The event carries no flying flag; if the living view cannot tell either, that is a horizon gap.
2. **Haste on the Boots of the Traveller gives too much speed.** EventHandler:260-266: on these boots Haste adds only 0.007 a level walking and 0.007 * 0.66 in the air (0.231 of the game's 0.02), not 0.015 and 0.495. The enchantment file adds the full amount to any boots, so with Haste III walking is 0.200 instead of 0.176 and air speed 3.135 times normal instead of 2.343. The walking part was there before this ticket. Fix in hooks/src/glue/items/worn.rs: while the boots work, lower the boots' modifiers by 0.008 (walking) and 0.264 (air) per Haste level.
3. **a shift-click on the infusion altar's result searches the sources again before the first craft, the original does not.** craft_all in hooks/src/glue/blocks/infusion_altar.rs calls sources::find and makes the offer anew before the first craft, so a source that ran low since the last search stops a shift-click craft, while a normal click goes through. The original's ContainerInfusionWorkbench#b:81-115 goes straight to the slot's take, which uses the sources already linked. It was outside this ticket (take() only), so it is left as it was.
4. **hungry chest should count golems and players as viewers together.** hooks/src/glue/blocks/hungry_chest.rs `viewers` sets the lid's count to the players alone. When a player opens or closes the chest while a golem holds it open, the golem is forgotten and the lid may shut up to 5 ticks early. The original has one counter for both (TileChestHungry:145-153). Fix there: keep the golems' count beside the players'. The file is outside this ticket's paths.
5. **two players in one golem's screen do not see each other's slot changes.** From reading the engine, not played: it mirrors backed slots after the player's own click or a write through an ItemPlace, and the golem's filter is written in its attachment. The second player's view stays old until they click (nothing is duplicated: clicks use the real filter). The original syncs container slots each tick. Fix: golem_screens*.rs tick() backs the slots again (back_mod_menu_slots) when the filter changed.
6. **aura nodes show the texels the original's alpha test leaves out.** RenderEventHandler#renderAuraNodes runs with the alpha test on, so texels of alpha <= 0.1 are not drawn; glue/aura_render.rs draws them through thaumrust_3:runes as a haze. Needs a new content/assets/thaumrust_3/shaders/pipeline/node.wgsl that returns the texel times the colour, or vec4(0) when its alpha is <= 0.1, and that shader for the seven node sheets in aura_render.rs. Confirm the 0.1 limit first: it is vanilla's default from memory. Check whether the other users of runes (glow, node_sparks, render_crystals, the sparkle) need the same.
7. **aura nodes turn about the camera's line in third person, not the player's eye.** UtilsFX:106-120 takes the axis from the player's interpolated position to the node; View::turned in glue/aura_render.rs uses event.view.camera. The same in first person, a slightly different tilt in third. host.local_player's position is per tick, so the eye has to be interpolated from the last tick's.

Point 7 only if it is a few lines.

Acceptance: unit tests for 1, 2, 3 and 4; `cargo test --locked`, `make check-mods MOD=thaumrust_3 COMPLETE=1` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src, mods/thaumrust_3/content/assets/thaumrust_3/shaders, mods/thaumrust_3/content/data/thaumrust_3/enchantment

## Comments

### 2026-12-28T22:48:09Z · @hook-engineer

[hook-engineer] done: All seven points are coded; 1 to 4 have unit tests and all checks pass. Nothing was played in the game. Point 6 rests on the 0.1 alpha limit, which could not be confirmed.
Files: mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/items/worn.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar_sources.rs, mods/thaumrust_3/hooks/src/glue/blocks/hungry_chest.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens_advanced.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/lid.rs, mods/thaumrust_3/hooks/src/glue/aura_render.rs, mods/thaumrust_3/content/assets/thaumrust_3/shaders/pipeline/node.wgsl
STATUS: done
HOOKS:
1. living_flying_speed -> worn::air_speed: does nothing for a player who flies. The event and its living view carry no flying flag, so each side notes it from PlayerRef::abilities (server player_tick_post, client client_tick_post). It is therefore up to one tick late when flight starts or stops.
2. player_tick_post -> worn::player_tick: the boots' modifiers are lowered by 0.008 (walking) and 0.264 (air) per Haste level, and replaced when the level changes. Tested against haste.json: levels 1 to 3 equal EventHandler:260-266.
3. infusion_altar::craft_all: no search before the first craft. Also, the periodic search of the block entity's tick now runs after the shift-clicks, else it could still come between the click and its craft. A search for a changed grid still comes first. The unit test covers the loop (repeat) with a model of a source, not the engine.
4. hungry_chest::viewers: adds the golems that lid.rs holds (lid::golems_at) to the players; golems and players go through one set_viewers. This also edits entities/golems/lid.rs.
5. golem_screens*::tick: backs the slots again when the golem's filter differs from what that player last saw. From reading the engine (native_menu_places.rs: backing again refreshes the menu); no unit test and not played with two players.
6. New shader node.wgsl for the seven node sheets: nothing where texel alpha times colour alpha is <= 0.1. THE 0.1 LIMIT IS NOT CONFIRMED: the mod's Java never sets an alpha function and does not turn the test off in renderAuraNodes, so the game's default applies, but the vanilla 1.4.7 source is not in assets/, so the value is still from memory. The shader was not seen compiled or drawn by the engine.
   Other users of runes: left as they are, see the follow_up.
7. In third person the nodes turn about the line from the player's eyes, interpolated between the last two ticks (EYES_AT); in first person the camera as before.
GAPS: horizon: living_flying_speed does not say whether the player flies (worked around)
CHECK: cargo test --locked (hooks) 569 passed; make check-mods MOD=thaumrust_3 COMPLETE=1 pass; make agent-gate MOD=thaumrust_3 pass.
GIT: mods/thaumrust_3 is not tracked by git here (git ls-files and git log show nothing for it), so git diff shows none of this work.

## Resolution

### 2026-12-28T22:48:09Z · @conductor

All seven points are coded; 1 to 4 have unit tests and all checks pass. Nothing was played in the game. Point 6 rests on the 0.1 alpha limit, which could not be confirmed.
