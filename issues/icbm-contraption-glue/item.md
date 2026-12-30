---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- mod:icbm
- role:hook-engineer
---

# rustbm: Contraption compile fix and camouflage glue

## Description

## Comments

### 2026-12-28T10:55:32Z · @hook-engineer

[hook-engineer] partial: Spike tick_block fixed to the LevelWriteHost signature (clippy clean); camouflage glue still empty because the copy, face look, collision and wrench need engine calls that are not in the host API.
Files: mods/icbm/hooks/src/glue/contraption.rs
{"HOOKS": "tick_block (contraption.rs) -> BlockPart::tick_block(&mut dyn LevelWriteHost, &mut TickBlockEvent) -> Flow: reads the six neighbours with LevelHost::block_state + state_block, Flow::Continue when supported or when a neighbour is not loaded, otherwise LevelWriteHost::remove_block(pos, false) and Flow::Cancel (stock tick stops only when the spike acted). Drop is NOT made (see GAPS).", "CHECK clippy": "cargo clippy --all-targets --manifest-path mods/icbm/hooks/Cargo.toml -- -D warnings -> exit 0, 'Finished dev profile'. No lint errors in any file, so none to list from other workers.", "CHECK make check-mods": "not run (out of this bead's scope to run the harness; clippy only, per brief).", "camouflage saved key verdict": "The Java is right: TYinXing.java:109 and :121 save the copied block id as 'jiaHaoMa' and the metadata as 'jiaMetadata'; qingBian0..5 (:113, :125) and 'isYing' (:116, :128). planning/mods/icbm.parts/contraption.md:196-202 and planning/mods/icbm.md:1268-1274 use the same names. planning/mods/icbm.contract/camouflage.json and gen_contracts_contraption.py CAMO L5 do not name a key at all, so the disagreement is in the notes, not the contract data. Use jiaHaoMa.", "camouflage behaviour (from Java)": "onMachineActivated (BYinXing.java:56-71): held block item copies id and stack damage via setFangGe, stack kept, true. onUseWrench (:74-82): flips one face flag via setQing(side). onSneakUseWrench (:85-92): toggles isYing, so sneak-wrench toggles collision (walk-through), not see-through. e() (:130-133): collision box only while isYing. The brief's 'toggles solid or see-through' matches the sneak wrench for collision; the per-face wrench flips the glass look.", "camouflage glue": "NOT implemented: hooks/src/glue/camouflage.rs is still the empty register(). src/camouflage.rs already has copyable() and toggle_face(), left as they were. Reason: UseItemOnEvent has no visible side or sneak field in any finished mod (grep of mods/*/hooks/src/glue for click.side/face/sneak found nothing), and no collision or copied-look draw hook was confirmed. Did not guess these.", "engine greps that found nothing": "(1) 'fn (pop_resource|drop|spawn_item|item_entity|drop_item|destroy_block)' in horizon-mod-vocab/src: only item_entity reads/setters (host/item_entities.rs), no drop call on LevelWriteHost. (2) 'pub side|pub face|pub struct UseItemOn' in horizon-mod-vocab/src/hooks: no match. (3) 'click.side|click.face|click.sneak' in mods/*/hooks/src/glue: no match.", "engine partial finds": "register_face_sprite_pickers (horizon-mod-vocab/src/hooks/register_face_sprite_pickers.rs) only picks among the mod's own atlas sprites and reads no block entity, so it cannot show the copied block's look. BlockEntityDrawContext::block (host/draw.rs:689) draws a block state inside block_entity_submit (buildrust laser/pipes pattern): the candidate route for the copied look, not wired. LevelHost::collision_shape (world/level_host.rs:204) reads collision; no hook to change it was found."}
