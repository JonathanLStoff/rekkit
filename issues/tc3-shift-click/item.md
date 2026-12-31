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
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: a shift-click in the golem's screen goes to the player's bag, not into the golem

# thaumrust_3: a shift-click in the golem's screen goes to the player's bag, not into the golem

Played on 2026-12-28: in the screen of an advanced clay golem a shift-click on 4 cobblestone in the hotbar moves them to the player's main inventory; the golem's slots 300-305 stay empty. ContainerGolemClay#b(qx,int):57-84 (and its siblings Stone, StoneAdvanced, ClayAdvanced, Iron, Wood, Tallow) moves a stack from the player into the golem's slots, and one of the golem's to the player.

1. Give the golem's screen the original's shift-click for every golem that has slots, with each container's own ranges, order, stack limits and which items it refuses. `glue/blocks/infusion_altar.rs` and `arcane_worktable.rs` (`menu_quick_move`) show the hook.
2. Go through every other container of the mod (`make java-find DIR=assets/decompiled/Thaumcraft TEXT="public ur b(qx"`): research table, arcane bore, deconstruction and arcane tables, infusion altar, infernal furnace, hand mirror, focal and chest screens, whatever is there. For each, does our shift-click do what the original's does? Fix those that do not; list all in the report with the Java lines.

Acceptance: a unit or glue test per container for what goes where (full, half full, refused item, back to the player); `advanced clay golem takes six items each from its own colour` passes with `make e2e-mod MOD=thaumrust_3 ONLY=advanced_clay_golem` as far as its shift-clicks go; `cargo test --locked` in both crates and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src/glue/entities/golems, mods/thaumrust_3/hooks/src/glue/entities, mods/thaumrust_3/hooks/src/glue/blocks, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/src

## Comments

### 2026-12-29T01:59:12Z · @hook-engineer

[hook-engineer] partial: The ticket's cause is wrong: a shift-click into an open golem screen already works. In the failing scenario the golem's screen never opened, so the clicks landed in the player's own inventory. No game behaviour changed; shift-click tests added for the golems and the hand mirror. The acceptance scenario still FAILS until its contract is changed (test-smith).
Files: mods/thaumrust_3/hooks/src/glue/blocks/golem_screens.rs, mods/thaumrust_3/hooks/src/glue/blocks/hand_mirror_screen.rs
STATUS: partial

EVIDENCE (make e2e-mod, ONLY=advanced_clay_golem, then ONLY=clay_golem,stone_golem,tallow_golem,wood_golem,advanced_stone_golem; both runs FAILED overall)
- In the failing scenarios `menu` answers screen "other", which station_control.rs:205 gives when no inventory or menu is open, and c_click_slot answers fallback "headless_click_slot": the harness found no slot on screen and clicked the player's inventory, whose own rule is hotbar -> main.
- Where the screen did open (tallow golem fills its crucible: screen "container", real_input true) the same shift-click moved the bucket from slot 0 to golem slot 300.
- In the same scenarios top hats and cookies do not reach the golem either, and one c_attack answers 'that entity is out of reach or hidden; get closer'.
- Likely cause, not proven by a changed run: the player stands at z 1022.5 and the golem's home is at z 1025.5, about the 3 blocks of survival reach, and the harness waits 20 ticks between looking and clicking while the golem may walk. The [b] scenarios first tp to 1.5 blocks, and their golem screens open.
- I could not play it by hand: scripts/qa/play.py needs an approval this session cannot get. No scenario with a shift-click was seen passing for the advanced clay golem itself; its slots use the same engine path as the tallow golem's.

CONTAINERS (Java -> ours)
- ContainerGolemClay#b:57-84, ClayAdvanced#b:59-82, Stone#b:53-80, Tallow#b:58-81: same ranges and order through the engine's shift-click on backed slots (native_menu_places.rs click_quick_move); limits from GolemSlots::capacity. Matches.
- ContainerGolemWood#b:35-61: nothing without the intelligence core, two slots with it. Matches. ContainerGolemIron: has no golem slots and no own b. Ours moves nothing.
- ContainerGolemStoneAdvanced#b:55-78: differs, see follow_up.
- ContainerArcaneWorkbench#b:65-109, ContainerInfusionWorkbench#b:75-119: tc::arcane_worktable::route. Matches.
- ContainerArcaneBore#b:32-66: engine order plus menu_slot_rules. Matches.
- ContainerResearchTable#b:45-67: matches while one of the five item slots is free; see follow_up.
- ContainerHandMirror#b:53-75: in matches; out differs for a hand mirror, see follow_up.
- No other container class extends rq except ContainerDummy: the infernal furnace has no screen in this version. The hungry chest is not one of the mod's containers; not compared.
These comparisons are from reading the code; only the tallow golem's was seen in the game.

TESTS: new: four golem tests (started slot then first empty, full, each kind's slots and limit, back to the player) and two hand mirror tests (up to a full stack, mirror refused). The golem tests repeat the engine's slot order in a helper; they do not run the engine's own click. Already there: worktable/altar route, altar crafts, bore takes, research table accepts.

HOOKS: none added. MenuPart::menu_slot_rules, menu_quick_move and ENTITY_ITEMS were there already.
GAPS: horizon: menu_quick_move for blockless mod menus
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked pass in both crates; make e2e-mod ONLY=advanced_clay_golem FAIL (run before the tests were added; no game code changed since).

## Resolution

### 2026-12-29T02:08:57Z · @conductor

Not a fault of the mod: the golem's screen never opened, because the player stood at the edge of reach. The test driver now walks up to the creature and checks its aim (scripts/e2e_probes.py); the six-item, reload and full-home scenarios of the advanced golems pass.
