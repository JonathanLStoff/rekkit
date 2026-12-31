---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:core-world
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# blood_rust: Core world: View, Body, Act, cell budget

src/world.rs: trait View (block, light, random, open_sky, height, day_time, entities in a box, tank and inventory at a position, may_change(owner, pos)); struct Body (id, kind, pos, box, health, player flag, owner); enum Act (Set, Break{drops}, Hurt{body, amount, cause}, Heal, Effect{body, id, ticks, amplifier}, Push, Teleport, Spawn, SpawnItem, InsertItem, TakeItem, Fluid, Reagent, Lp{owner, delta}, Explode, Sound, Particles, Lightning). Rules return acts and never touch the engine. A per-tick cell budget (rustbm's Budget): a scan over an area continues next tick. LP is not EU, RF or MJ. Done: the crate builds with these types; covers no contract id, and the lanes compile against them.

Size: ~120k tokens.
Read first: spec Design: crates, Design: rules that hold everywhere, Uses from rekkit_core
Files: mods/blood_magic/src/world.rs

## Comments

### 2026-12-28T19:03:38Z · @domain-builder-pro

[domain-builder-pro] done: mods/blood_magic/src/world.rs: shared View, Body, Class, Owner (UUID), Cell, Act, Budget, Scan and World; clippy -D warnings clean.
Files: mods/blood_magic/src/world.rs
TEST: cargo clippy -j 4 --manifest-path mods/blood_magic/Cargo.toml -- -D warnings: pass; cargo fmt applied. No tests written (owner's rule). CORE-NEEDS: none. Choices for later agents: (1) Act::act(&mut self, Act) -> bool charges blocks itself: Set and Break cost 1, Swap costs 2; when the block budget cannot cover it the act is not added and false is returned, so callers must check it. Non-block acts always return true. (2) World fields are public: view (&mut dyn View), budget (&mut Budget), tick (u64); acts are private, collected with World::finish(self) -> Vec<Act>. (3) cells_in(min, max, cursor) walks x, then z, then y, inclusive; a cursor outside the box returns an empty scan with next None; a budget stop returns next Some(cursor). Unloaded cells are skipped, not reported. (4) View defaults: open_sky false, day_time 0, tank None, inventory None, may_change false (refused unless the engine says yes); block, random, light, height and bodies are required. (5) Owner(pub u128) serializes as hyphenated 8-4-4-4-12 hex, parses with or without hyphens, and is a map key (Hash, Ord). (6) Slot = Option<ItemStack>, indexed by place in the Vec. (7) Cell.state is a BTreeMap<String, String> of the state properties the rules read; the glue fills only the ones the rules name. (8) CELL_BUDGET 50_000 and BLOCK_BUDGET 4_000 are rustbm's values, not tuned for blood magic. (9) Hurt.cause, Spawn.kind, Effect.id, Sound.name and Particles.name are &'static str; Set.id, Reagent.id and Cell.id are Name (String). (10) Owner's FromStr and TryFrom<String> use &'static str as the error type. Signatures: pub struct World<'a> { pub view: &'a mut dyn View, pub budget: &'a mut Budget, pub tick: u64, acts: Vec<Act> }; fn new(view, budget, tick); act(&mut self, Act) -> bool; set(&mut self, Pos, impl Into<Name>) -> bool; cells_in(&mut self, Pos, Pos, Pos) -> Scan; finish(self) -> Vec<Act>. Budget::spend_cell(&mut self) -> bool; spend_blocks(&mut self, u32) -> bool.

## Resolution

### 2026-12-28T19:03:38Z · @conductor

mods/blood_magic/src/world.rs: shared View, Body, Class, Owner (UUID), Cell, Act, Budget, Scan and World; clippy -D warnings clean.
