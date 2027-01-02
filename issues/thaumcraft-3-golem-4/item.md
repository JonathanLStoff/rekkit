---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-golem-core
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-entity', '@thaumcraft-3-entity-2', '@thaumcraft-3-entity-3', '@thaumcraft-3-golem-10', '@thaumcraft-3-golem-2', '@thaumcraft-3-golem-9', '@thaumcraft-3-mirrors', '@thaumcraft-3-mirrors-2', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Golem bodies: home, healing, right-click, drops

Attach the saved golem state, remove the zombie goals, and each tick do vis-paid healing, the teleport home and the pause. Right-click: accessories, cookies, then a call the GUI tickets fill. Death drops the carried stack once and no experience. Offer spawn_golem(kind, core, colour, position, side, owner) for the placer item. Vis comes from the aura feature. Done: the wood golem's cookie, accessory, healing, reload and drop scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~180k tokens.
Covers: wood_golem, clay_golem, advanced_clay_golem, stone_golem, advanced_stone_golem, straw_golem, tallow_golem, iron_golem_guardian, golems
Read first: spec Engine support, Golem base entity
Java: EntityGolemBase#c, EntityGolemBase#customInteraction, EntityGolemBase#x, EntityGolemBase#b, InventoryMob#dropAllItems
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs

## Comments

### 2026-12-28T05:19:50Z · @hook-engineer

[hook-engineer] partial: golems/body.rs is written whole with 12 unit tests and declared, but THE HOOKS CRATE DOES NOT BUILD NOW because of one line in it (use_up, line 621); the fix is in the notes, do it first. The lib.rs hooks are not wired, and no test, clippy or check has passed yet. Stopped by the context budget.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs
STATUS: blocked (budget), partial.

LEFT, IN ORDER
1. FIRST, the crate is broken for everyone until this is done: body.rs, fn use_up, line 621. PlayerRef::entity() takes no argument and returns an EntityRef, not an Option. Replace `let living = player.entity(host).and_then(|entity| host.living(entity)); let Some(living) = living else { return };` with `let Some(living) = host.living(player.entity()) else { return };`. These were the only 2 errors the compiler listed (cargo clippy --offline --all-targets); borrow errors and clippy warnings may still follow, as it stopped there.
2. Wire mods/thaumrust_3/hooks/src/lib.rs (not touched; re-read it, others edit it too). `use glue::entities::golems::body as golem_body;`, then: finalize_spawn: `|| golem_body::finalize(event)`; entity_join_level: `golem_body::joined(host, event);`; living_incoming_damage: end with `cancel_if(golem_body::hurt(event))` in place of Flow::Continue; living_conversion_pre: `|| golem_body::never(event.kind)`. New methods, if still missing: entity_leave_level -> golem_body::left(event); entity_interact(host: HostSide, event) -> golem_body::interact(host, event); living_drown -> cancel_if(golem_body::never(event.kind)) (its first argument is a loop context, not a host: exact type not checked, nor that the event has `kind`); living_drops(host: &mut dyn ServerHost, event) -> golem_body::drops(host, event), then Flow::Continue.
3. Run the unit tests of the hooks crate (never run), clippy, fmt, make check-mods MOD=thaumrust_3, make agent-gate MOD=thaumrust_3.
4. planning/mods/thaumrust_3.engine/entities.md was not updated. Add: `EntityRef::nbt(S) -> Option<Compound>` and `merge_nbt(S, Compound) -> bool` are /data get and /data merge; unknown root keys of a mob are kept and saved, the mob's AI survives the merge, a key cannot be removed. `MobRef::set_ai_paused(S, bool) -> Result<(), MobAiPauseRefusal>`, `ai_paused`: engine pause of goals and navigation, saved with the entity. `MobRef::stop(S)` ends its path. Goals of a part show in `goals()` under `Goal::name()`; golem goals must be named `golem_..` or joined() removes them. Daylight burning goes by the tag minecraft:burn_in_daylight, which our kinds are not in. PlayerRef::entity() takes no host.

HOOKS (written, not yet reached except the entity part): entity_part.general_entity_tick -> body::tick -> vis-paid healing every interval+1 ticks as in the original, teleport home from 48 blocks or when stuck, unpause after a hit. entity_interact -> body::interact -> accessories, cookie, else the screen registered with body::set_screen(number, open). entity_join_level -> body::joined -> removes the zombie goals, persistence. living_drops -> body::drops -> filter and carried stack once.

DESIGN: state is the synced attachment thaumrust_3:golem; the original's keys (GolemType, Decoration, Color, ...) are mirrored at the entity's root because the contracts read and merge them there, polled every 4 ticks. spawn_golem takes a struct NewGolem {kind, core, accessories, color, position, side, owner}, as the placer also has to pass the accessories. Items are used up in creative too, as EntityGolemBase#addDecoration and #customInteraction do.

NOT VERIFIED: everything at run time, including that a dying golem is still readable in living_drops and that merge_nbt inside general_entity_tick is safe.
GAPS: none in horizon found.
CHECK: make check-mods MOD=thaumrust_3 not run; make agent-gate not run.

### 2026-12-28T05:21:57Z · @hook-engineer

[hook-engineer] done: Golem bodies written and wired: saved state, zombie goals removed, vis-paid healing, teleport home, pause, right-click, single drop, spawn_golem. Compiles, 12 unit tests and both checks pass; nothing has been played in game.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/entities.md
STATUS: done
HOOKS: general_entity_tick (part per golem type) -> body::tick -> takes over merged keys, heals for vis, teleports home; entity_join_level -> joined -> removes template goals, persistence, ends a saved pause; entity_leave_level -> left; finalize_spawn -> finalize -> no baby, no gear; entity_interact -> interact -> accessory, cookie, screen; living_incoming_damage -> hurt -> ends the pause, no cactus damage; living_drown and living_conversion_pre -> never; living_drops -> drops -> inventory and carried stack once. Experience is off through experience_multiplier 0 in the entity type files.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; clippy has no errors, only never-used warnings in body.rs for the functions other tickets call (pause, set_screen, NewGolem, spawn_golem, job_at).
NOT PLAYED: the scenarios were not run. Least certain until then: that the zombie goals can be read and removed in entity_join_level (entities.md still marks it UNCONFIRMED), and that merge_nbt on each state change has no visible side effect.
FOR OTHER TICKETS: placer item: body::spawn_golem(host, level, NewGolem { kind, core, accessories, color, position, side, owner }). GUIs: body::set_screen(number, open) from register, and body::pause / body::resume when the screen opens and closes. AI: every own goal's name() must start with golem_, or joined removes it; state, update, core_stack, engine_stack read and change a golem. The three casting wands are passed through by interact for the ticket that turns a golem back into its item.
Tooltip, health, speed, range, carry cap, accessory and cookie formulas already have unit tests elsewhere in the mod (seen by name, not rerun here).

## Resolution

### 2026-12-28T05:21:57Z · @conductor

Golem bodies written and wired: saved state, zombie goals removed, vis-paid healing, teleport home, pause, right-click, single drop, spawn_golem. Compiles, 12 unit tests and both checks pass; nothing
