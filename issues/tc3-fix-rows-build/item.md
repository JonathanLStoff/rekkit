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
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: the attribute rows cannot build in the packed bundle: no include_str of content files outside tests

# thaumrust_3: the attribute rows cannot build in the packed bundle: no include_str of content files outside tests

The game build with the mod's bundle fails (12 errors): `glue/entities/attribute_rows.rs:13` has `include_str!("../../../../content/data/thaumrust_3/horizon/entity_type/<name>.json")`. The bundle ships only the hooks' own `src`
(and the domain crate), so no path into `content/` exists there. `make agent-gate` and `check-mods` build in the repo and do not see it.
1. Write the rows' values in Rust (template, attributes) and keep the files as they are. The test that every mob with attributes has the row of its file may read content/ (tests are not packed): it now also compares every value.
2. No other code outside `#[cfg(test)]` in mods/thaumrust_3/hooks/src or mods/thaumrust_3/src may include a file from content/ (check include_str!, include_bytes!, include!).

Acceptance
- [ ] 1 and 2; the rows are the same as now.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/hooks, mods/thaumrust_3/src, mods/thaumrust_3/tests

## Comments

### 2026-12-29T16:59:40Z · @hook-engineer

[hook-engineer] partial: Item 1 done: the attribute rows are Rust values and the packed hooks crate compiles. Item 2 not met as written: five literal includes of content/ remain outside tests; the packager inlines them, so they do not break the build.
Files: mods/thaumrust_3/hooks/src/glue/entities/attribute_rows.rs
STATUS: partial
HOOKS: Registrar::declare_entity_attributes -> attribute_rows::register -> declares the 12 living mobs' rows from Rust constants (same templates, ids and values as the entity type files; only the order inside a row may differ). The test compares every value with its file and fails on a file with attributes but no row.
CAUSE: scripts/package_hooks.py spells out include_str!/include_bytes! only when the path is a plain string literal; attribute_rows used include_str!(concat!(..)), which it leaves alone. So the ticket's premise (no include of content/ can work in the bundle) holds only for non-literal paths.
LEFT, item 2 (literal, outside cfg(test)): hooks/src/glue/entities/shard_fade.rs:12 (frostshard.png, 2 KB), hooks/src/glue/entities/golems/render.rs:23 (golem_damage.png, 70 KB), src/thaumonomicon_pages.rs:58 (pages.json, 12 KB), src/research/book.rs:128 (lang/en_us.json, 89 KB) and :214 (structures.json, 2 KB). Not rewritten: that would keep a second copy of the content in Rust. No such include is left in target/package/thaumrust_3 outside tests.
PACKED BUILD: cargo check of a scratch copy of target/package/thaumrust_3 (target/package-check-tc3, horizon-mod-api path pointed at horizon/crates because the engine supplies .horizon/sdk) finished without errors. The game itself was not built or started. target/package-check-tc3, target/package-check and the scripts target/{rows,scan_inc,scan_pack,scan_dir,mk_check,fix_check}.py are scratch and can be deleted.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test attribute_rows 2 passed.

### 2026-12-29T17:04:59Z · @hook-engineer

[hook-engineer] done: No code outside tests includes a file from content/ any more: the attribute rows are Rust values and the five other includes read copies kept inside src. The packed hooks crate passes cargo check; the game itself was not built.
Files: mods/thaumrust_3/hooks/src/glue/entities/attribute_rows.rs, mods/thaumrust_3/hooks/src/glue/entities/shard_fade.rs, mods/thaumrust_3/hooks/src/glue/entities/frostshard.png, mods/thaumrust_3/hooks/src/glue/entities/golems/render.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/golem_damage.png, mods/thaumrust_3/src/research/book.rs, mods/thaumrust_3/src/research/data/en_us.json, mods/thaumrust_3/src/research/data/pages.json, mods/thaumrust_3/src/research/data/structures.json, mods/thaumrust_3/src/thaumonomicon_pages.rs
STATUS: done
HOOKS: Registrar::declare_entity_attributes -> attribute_rows::register -> declares the 12 living mobs' rows from Rust constants (by the earlier agent; its test compares every value with the entity type files). No hook was added or changed in this run.
ITEM 2: frostshard.png, golem_damage.png, pages.json and structures.json are copied into src, and src/research/data/en_us.json has only the 348 research.* texts, the only keys english() is asked for. All other content/ includes in hooks/src and src were checked and are in cfg(test) modules.
COST: these copies must follow content/. Whoever changes a research.* text, pages.json, structures.json or either picture must also update the copy; three tests fail until they do (research::book the_embedded_data_is_the_content_files, and the_embedded_picture_is_the_content_file in shard_fade and golems::render). The JSON tests compare parsed values, so formatting may differ.
PACKED BUILD: repackaged with scripts/package_hooks.py; cargo check of the scratch copy target/package-check-tc3 (sources the same as target/package/thaumrust_3; only the horizon-mod-api path differs, pointed at horizon/crates) finished without errors. The game was not built or started.
SCRATCH, can be deleted: target/package-check-tc3, target/tc3_own_copies.py.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; the new and attribute_rows tests pass (1 in src, 4 in hooks).

## Resolution

### 2026-12-29T17:04:59Z · @conductor

No code outside tests includes a file from content/ any more: the attribute rows are Rust values and the five other includes read copies kept inside src. The packed hooks crate passes cargo check; the
