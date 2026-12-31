---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:test-smith
- ticket
- needs-split
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: recheck: renderers and screens

# thaumrust_3: recheck: renderers and screens

A review only: change no file of the port. Write each finding to target/fleet/progress/<this ticket>.md when you make it. One context holds about ten classes: compare those a player meets first.

Recheck mode, over one part of the finished port (not a diff). Everything here has unit tests and has passed its contract scenarios in the

game, so do not repeat those: look for what a scenario would not notice. For each feature in the area take the original's method

(`make java-outline CLASS=`, `java-show MEMBER=`; never whole classes) and hold our Rust beside it, line by line for constants, order,

conditions and random ranges. Known kinds of fault found late in this port:

- something right on the server but wrong on the player's screen (a client's copy that moves, turns or is lit differently; an old picture name);

- an effect across dimensions or in unloaded chunks;

- a value lost on /summon or on a save and reload;

- behaviour nobody wrote a scenario for: other mobs than the player using it, dispensers, creative mode, survival costs, sounds, particles, tooltips,

  config options, what happens when a block is replaced or its chunk unloads.



Left out by the person's decision, not findings: Flying Carpet, Rod of the Nine Hells, own art. Deferred features are named in the spec.

Never report a difference you did not see in both sources: give both places (Java method:line, our file:line), what a player would notice, and how sure

you are. Report at most the 15 that matter most; rank them.



Area: Every render_*.rs and look.rs against its Java renderer (sizes, turning speeds, colours, what shows when), the bore's head and beam (TileArcaneBore:283-403, TileArcaneBoreRenderer), and the screens of altar, bore, research table, arcane worktable, hand mirror and golems (slot places, texts, bars, buttons).

Acceptance
- [ ] The report lists what was compared and what was not.
- [ ] Findings with both places, ranked.

owns: (nothing: read only)

## Comments

### 2026-12-29T08:08:56Z · @test-smith

[test-smith] partial: Read-only recheck of the bore, altar, worktable, research table, hand mirror and plain golem screens and renderers: 5 small visual differences, none serious. The other renderers and the advanced golem screens were not compared.
STATUS: partial (no port file changed)
TESTS: 0 added; cargo test passes
E2E: dry-run pass. `make e2e-gen` was NOT run: the ticket says to change no file of the port and I did not check whether it rewrites tests/e2e_actions.json.

FINDINGS, ranked (Java place / our place / what a player sees / how sure):
1. A bore that a client newly sees does not swing into place. TileArcaneBore.java:38-43 and :644 (client starts at 0,0 and setOrientation(.., false) only sets the target) / hooks/src/glue/blocks/render_arcane_bore.rs:148 and src/render/arcane_bore.rs:158 (Head::new starts at rest at its side). In the original the head swings from pointing up each time a sideways or downward bore comes into view; ours is already turned. Sure of both sources, not watched in a game.
2. Any healing of up to 1 health makes a golem flash green. EntityGolemBase.java:135-137 (event 5 only with its own healing paid from the aura) / hooks/src/glue/entities/golems/render.rs:230 and :274. A Regeneration effect that heals 1 at a time would flash it. Sure of the code; the effect case is reasoned, not tried.
3. The stone golem screen's colour name is the wrong shade. GuiGolemStone.java:48 uses 14540253 (0xDDDDDD); clay (:48) and tallow (:54) use 16645629 (0xFDFDFD) / hooks/src/glue/blocks/golem_screens.rs:424 uses WHITE for all. Barely visible. Sure.
4. The bore's second and third vortex discs are fully opaque. TileArcaneBoreRenderer.java:55 and :63 (alpha 0.8) / hooks render_arcane_bore.rs:219-235. Already noted in our comment as an engine limit (`quad` has no alpha). Sure.
5. With a marker colour set, the whole golem is shaded when hurt or healing. ModelGolem.java:99-101 resets the colour to white after the marker, so only the head keeps the shade / hooks golems/render.rs:850-855 tints every piece. Ours is arguably better; perhaps leave it. Fairly sure (vanilla's red overlay is a separate pass).

COMPARED (no other difference seen): TileArcaneBoreRenderer; TileArcaneBore client half (68-165, 193-404, 496-544, 583-725); FXBeamBore and ClientProxy#beamBore; GuiArcaneBore; GuiInfusionWorkbench; GuiArcaneWorkbench; GuiResearchTable; RenderGolemBase:18-122 (sway, passes, when a load shows); posing and drawing in ModelGolem, ModelGolemAccessories, ModelGolemAdvanced; GuiGolemClay, GuiGolemWood, GuiGolemStone, GuiGolemTallow, GuiGolemIron (texts, places, bars, buttons; the drawn golem's head only for clay and wood); GuiHandMirror and ContainerHandMirror against the first 300 lines of the hooks file.
PARTLY: TileInfusionWorkbenchRenderer (bob, lean, place in src/render/infusion_altar.rs; not its glue or motes); beam blade geometry (only the numbers passed to it).

NOT COMPARED: bore base renderer (Java read, our side not); model box sizes and UVs; carried item placement and glint (render_extras); renderers of crystals, crystal core and capacitor, floating crystal, alembic, jars, crucible, bellows, hungry chest, hole and mirror starfields, tables, flux goo, lightning; look.rs files (my one search found none under src; hooks/src was not searched); GuiGolemClayAdvanced and GuiGolemStoneAdvanced; slot places and shift-click of the altar, bore, worktable, research table and golem containers; UtilsFX#drawTag and drawCustomTooltip against AspectIcon.

OPEN QUESTION: the golem screens' colour name is drawn before the panel in Java (GuiGolemClay.java:48 before :54), after it in ours (golem_screens.rs:479-486). Whether the panel hides part of it in the original depends on the sheet's transparency at the top edge, which I did not check.

UNTESTED: no tests written, review only.

### 2026-12-29T08:13:23Z · @test-smith

[test-smith] partial: Read-only recheck of renderers and screens over two sessions: 6 visual differences. The one a player would notice is that crystal clusters are all identical and never flicker. Starfields, lightning and a few smaller renderers are still not compared.
STATUS: partial (no port file changed)
TESTS: 0 added; cargo test passes
E2E: dry-run pass. `make e2e-gen` was NOT run: the ticket says to change no file of the port and I did not check whether it rewrites tests/e2e_actions.json.

FINDINGS, ranked (Java place / our place / what a player sees / how sure). 1 is from this session; 2-6 are carried over from the first session's report and were not re-read.
1. Every crystal cluster looks the same and its light is steady. TileCrystalRenderer.java:73-94 seeds a Random from metadata and position, so each cluster has its own lean, turn and box sizes; :36 and :50-53 make each crystal's light flicker between 0.85 and 1 of 210 with the player's age / content/assets/thaumrust_3/models/block/crystal_cluster.json (five fixed matrices, light_emission 13), used by the mixed cluster's model and blockstate, and hooks/src/glue/blocks/crystal_cluster.rs has no block_entity_submit. The crystal core and capacitor do have both effects (src/render/crystals.rs:70-91, 137-153). The cluster contract notes do not mention the randomness or the flicker. Sure of the sources (of the six clusters I opened only the mixed one's model and blockstate); not watched in a game, and I did not look for a decision in the spec.
2. A bore that a client newly sees does not swing into place. TileArcaneBore.java:38-43 and :644 / hooks render_arcane_bore.rs:148 and src/render/arcane_bore.rs:158. In the original the head swings from pointing up; ours is already turned. Sure of the sources, not watched.
3. Any healing of up to 1 health makes a golem flash green. EntityGolemBase.java:135-137 (only its own healing paid from the aura) / hooks golems/render.rs:230 and :274. Sure of the code; the Regeneration case is reasoned, not tried.
4. The stone golem screen's colour name is the wrong shade. GuiGolemStone.java:48 uses 0xDDDDDD / hooks golem_screens.rs:424 uses 0xFDFDFD. Barely visible. Sure.
5. The bore's second and third vortex discs are fully opaque. TileArcaneBoreRenderer.java:55 and :63 (alpha 0.8) / hooks render_arcane_bore.rs:219-235. Our comment calls it an engine limit. Sure.
6. With a marker colour set, the whole golem is shaded when hurt or healing. ModelGolem.java:99-101 / hooks golems/render.rs:850-855. Ours is arguably better. Fairly sure.

COMPARED THIS SESSION, no other difference seen: TileCrystalCoreRenderer with its rays, and the core's beams (TileCrystalCore#g client part, ClientProxy#beam, FXBeam#a); TileCrystalCapacitorRenderer; TileBellowsRenderer, ModelBellows and the pump in TileBellows#g; TileChestHungryRenderer (the lid's easing and ticking were not read on our side); the wand in TileArcaneWorkbenchRenderer; TileJarRenderer, ModelJar, ModelBrain, and the brain's turning and wobble (TileJar#g, TileJarBrain#g); TileCrucibleRenderer (not the height formula); RenderWisp and EntityWisp#j_; BlockFluxGooRenderer#renderWorldBlock and getFluidHeight (not the block's colour multiplier); GuiGolemClayAdvanced and GuiGolemStoneAdvanced (texts, places, buttons, swatches); slot places of the bore, the arcane worktable (own slots) and the advanced clay golem.
Known engine limit, noted in our code: the core's rays are laid over the background, not added to it (render_crystals.rs:110; Java TileCrystalCoreRenderer:84).

COMPARED IN THE FIRST SESSION: TileArcaneBoreRenderer; TileArcaneBore client half; FXBeamBore and ClientProxy#beamBore; GuiArcaneBore, GuiInfusionWorkbench, GuiArcaneWorkbench, GuiResearchTable; RenderGolemBase, ModelGolem, ModelGolemAccessories, ModelGolemAdvanced (posing and drawing); GuiGolemClay, Wood, Stone, Tallow, Iron; GuiHandMirror and ContainerHandMirror against the first 300 lines of the hooks file.

PARTLY: TileResearchTableRenderer (our top model has an inkwell and a turned parchment; places and the ink bottle item not measured); TileAlembicRenderer and TileArcaneBoreBaseRenderer (Java and our blockstates read; which metadata is which facing, and the models, not checked); TileInfusionWorkbenchRenderer (not its glue or motes).

NOT COMPARED: TileHoleRenderer and TileMirrorRenderer against render_starfield.rs; FXLightningBolt against lightning.rs; aura_render.rs; villager_look.rs; golem render_extras.rs (carried item, glint); TileTableRenderer; the Block*Renderer classes except flux goo (candle, marker, levitator, wooden devices, cosmetics); TileFloatingCrystalRenderer (Java read, but I found no tile class of that name and no port of it; whether it is used is not established); model box sizes and UVs of golems, bore and tables; slot places of the altar and research table (Java read, ours not found by my search) and of the plain golems; shift-click; UtilsFX#drawTag and drawCustomTooltip.

OPEN QUESTION: the plain golem screens' colour name is drawn before the panel in Java (GuiGolemClay.java:48 before :54), after it in ours (golem_screens.rs:479-486). Whether the panel hides part of it depends on the sheet's transparency at its top edge, not checked. The advanced screens draw it last in both.

UNTESTED: no tests written, review only.

### 2026-12-29T08:13:23Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-29T08:22:55Z · @conductor

Rest in tc3-recheck-b4.
