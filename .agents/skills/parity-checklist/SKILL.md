---
name: parity-checklist
description: What the parity-critic checks when comparing a Rekkit mod port against its planning/mods/<id>.md spec. Use when reviewing a mod's diff before merge.
---

# parity-checklist

Compare the diff on `port/<id>` against `planning/mods/<id>.md`, `AGENTS.md` and `.agents/fleet-plan.md`. Every miss is a finding with file:line, severity, owner agent and fix.

## Registry

- [ ] Every block in the spec registry has `content/data/<id>/horizon/block/<name>.json`, a blockstate, a model, a lang key, a loot table, and a texture (or an `UNVERIFIED` entry in `asset-map.json`).
- [ ] Every item has its item JSON, item model, lang key and texture.
- [ ] Every item and block item is in one of the mod's creative tabs (`creative_tab/*.json`), and each tab's title is translated.
- [ ] A mod in several packs is merged: every feature of every version is in the spec and the port; a shared feature follows the newest version (behaviour, numbers, art); an older-only feature is kept.
- [ ] Mineable tags exist for blocks that need a tool.
- [ ] The contract (the outline `planning/mods/<id>.features.json` with each `planning/mods/<id>.contract/<name>.json`) is complete and true to the Java, every outlined attribute tested by a scenario: every block's shape, facing, faces and GUI slots, every item's sprite, stack size and durability, a scenario for every machine, generator and tool a player sees working. `make contract-check MOD=<id>` passes.
- [ ] The last harness run passes every test level (`levels` in summary.json: 1 placement & hitbox through 6 automation & sides; 7 is the all-mods run) and has no `2_shape`, `4_gui` or `10_scenario` failure, and the renders (`target/e2e-report/isolated_<id>/<id>_<block>_world.png`) of every machine, gate and partial block look like the original: its own art on each face, its shape, its GUI.
- [ ] Everything a player reads was read off the screen by a scenario (`expect_tooltip`, `expect_photo`), not only in the item's data.

## Logic

- [ ] Each formula in the spec appears in `src/` with the same constants and units (EU/t, MJ/t, mB, ticks). Cite both lines.
- [ ] It behaves as the original did: check the cited Java (`make java-show DIR=assets/decompiled/<archive> MEMBER=<Class#method>`, never whole files) where the spec is ambiguous, and flag a spec that misreads the Java (owner: spec-writer).
- [ ] `src/`, `hooks/` and `tests/` are our own Rust: no pasted Java method bodies, comments or obfuscated names.
- [ ] The user's decisions for this mod and the rules for all mods (`planning/classic-bug-policy.md`, in your brief) are followed: what is to be fixed is fixed, what is to stay like the original stays, and each has a scenario or test. Check the spec against them too (owner: spec-writer).
- [ ] Each state machine has every state and transition from the spec.
- [ ] Each hazard is implemented or listed under DEFERRED with a reason.
- [ ] Shared concepts use `rekkit_core` types rather than local copies.
- [ ] Tests cover every formula, threshold and state machine.

## Recipes

- [ ] Every crafting, smelting and machine recipe in the spec has a JSON file; custom types use `"<id>:<machine>"` and are read by the code that runs the machine.

## Hooks

- [ ] Every row of the spec's *Hooks needed* table is implemented or filed as a bug labelled `horizon`.
- [ ] Every hook returns early for ids outside `<id>:` (or outside a tag of the mod) and never undoes what another mod set.
- [ ] No `native/mixins/` in a new mod; the hooks crate's unit tests cover its rules.

## Assets (Recheck)

- [ ] Every texture and sound under `content/assets/` has an `asset-map.json` entry; originals are tagged `original` and `credits` names the original mod and authors.
- [ ] Every `generated` entry has its source in `art/`, the originals' size (16 px; effect icons 18) and palette, no anti-aliasing, and either fills a gap the original never had (`make fleet-gaps`) or is a redraw made by `scripts/qa/item_assets.py`.
- [ ] `make check-mods MOD=<id> COMPLETE=1` and `make art MOD=<id> ARGS=--check` pass.

## Rules

- [ ] No `Cargo.toml` or `.rs` under `content/`. Nothing changed under `horizon/`.
- [ ] Each changed file is owned by the agent that changed it (fleet-plan §3).
- [ ] No `"replace": true` on shared tags.
- [ ] Versions match across the four lockstep files.

## Verdict

Any blocker → `VERDICT: fail`. Majors fail unless the spec marks the item deferred. Minors alone → `pass` with notes.
