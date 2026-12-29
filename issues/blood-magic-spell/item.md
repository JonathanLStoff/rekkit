---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:spells-chain
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@blood-magic-core', '@blood-magic-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Spell chain: effects, buffer, enhancement limits, meta mapping

Spell chain and effect data. mod.rs declares every spell module and creates empty stubs (no bodies yet) for: cost.rs, paradigm.rs, projectile.rs, projectile_weather.rs, crystal.rs, tool.rs, blaster.rs, bazooka.rs, table.rs, core.rs, core_element.rs, simple/{earth_bender,explosions,fire_burst,frozen_water,holy_blast,lightning_bolt,teleport,watery_grave,wind_gust}.rs and impact/{earth,fire,ice,wind}_{proj,self,melee,tool}.rs. impact/mod.rs is the dispatch keyed by (element, modifier, paradigm) and calls those stubs; a missing key returns no impact. chain.rs: the paradigm block runs the chain from its output: each block applies its change, then passes the paradigm to the block at its output side only if that block accepts input from that side (the conduit passes straight through). Effect blocks (meta 0 fire, 1 ice, 2 wind, 3 earth; any other meta gives fire) push a new SpellEffect onto the buffer. Modifier blocks (0 default, 1 offensive, 2 defensive, 3 environmental; other gives default) set the modifier of the last buffered effect. Enhancement blocks (0-4 power, 5-9 cost, 10-14 potency; other gives cost) add one level to the last buffered effect while its level is below the limit (limits 1 to 5 by meta order); above the limit nothing happens; with an empty buffer they enhance the paradigm (melee: nothing). effect.rs: SpellEffect keeps type, modifier, power, cost and potency counts. Five element and paradigm pairs have no impact body (tool default and defensive earth, tool defensive fire, projectile defensive wind, tool default wind): they keep their paradigm change and cost, add no impact. Keep that quirk. Rules return core-world Acts; no engine calls. Done: make contract-check MOD=blood_magic clean for spell_chain; its L3 scenarios (buffer order, limit at 5, meta mapping) pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/.

Size: ~170k tokens.
Covers: spell_chain
Read first: spec Chain (tile entities, common/tileEntity TESpell*), Table block meta (common/tileEntity TESpell*Block getters, meta read from the world)
Java: TESpellBlock#modifySpellParadigm, TESpellBlock#getTileAtOutput, TESpellBlock#canInputRecieveOutput, TESpellEnhancementBlock#getLimit, SpellEffect#enhanceEffect, SpellEffect#getTag
Files: mods/blood_magic/src/spell/mod.rs, mods/blood_magic/src/spell/chain.rs, mods/blood_magic/src/spell/effect.rs, mods/blood_magic/src/spell/impact/mod.rs

## Comments

### 2026-12-28T19:23:47Z · @domain-builder-pro

[domain-builder-pro] partial: Spell chain, effect buffer, enhancement limits and meta mapping written in spell/effect.rs, spell/chain.rs and spell/impact/mod.rs; rustfmt clean; clippy blocked by an unowned file (alchemy/recipe.rs:97); impact table is empty so no effect has an impact body yet.
Files: mods/blood_magic/src/spell/effect.rs, mods/blood_magic/src/spell/chain.rs, mods/blood_magic/src/spell/impact/mod.rs
TEST: cargo test not run (user rule: no tests unless asked). cargo clippy -q --manifest-path mods/blood_magic/Cargo.toml --all-targets -- -D warnings: FAIL, one error in src/alchemy/recipe.rs:97 (redundant closure), not in my files; no warnings from my three files. rustfmt: clean. make contract-check MOD=blood_magic not run; the L3 scenarios need the harness. DEFERRED: SpellEffect NBT tag (getTag: class, type, modifier, power, cost, potency; needs the NBT layer); impact bodies for all 16 element/modifier/paradigm keys (lanes add IMPACTS entries); the Spells glue that reads output/input facing and canInputRecieve (getOutputDirection, getInputDirection, canInputRecieve not in the brief). Meta mapping done: Paradigm::from_meta (chain.rs), Element::from_meta, Modifier::from_meta, enhancement_from_meta (effect.rs). Open questions: (1) Paradigm enhancement with an empty buffer is applied without the limit check, read from the spec wording; the Java for the paradigm side (TESpellEnhancementBlock applySpellChange, SpellParadigm enhance) was not read, so confirm. (2) 'Current level' in the limit check is taken as the count of the block's own kind (power, cost or potency); confirm against Java. (3) Enhancement meta other than 0 to 14 gives cost with limit 0 as getLimit returns 0; so it adds nothing to an effect but still enhances an empty-buffer paradigm (uncapped). (4) Conduit: modelled as Block::Pass; its pass-through direction is decided by the glue's Spells::block_at, not confirmed against Java. Design: Paradigm lives in chain.rs, not paradigm.rs (not owned); Impact is fn(&Strike) -> Vec<Act>, Strike holds effect, at and body; the walk stops on a revisited position where Java would overflow.

### 2026-12-28T19:26:31Z · @domain-builder-pro

[domain-builder-pro] partial: Spell chain, effect buffer, enhancement limits and meta mapping done; Java checked on the four open questions and code corrected; earth/ice/wind tool stubs added; rustfmt and blood_magic clippy -D warnings pass. Impact table still empty.
Files: mods/blood_magic/src/spell/effect.rs, mods/blood_magic/src/spell/chain.rs, mods/blood_magic/src/spell/impact/mod.rs, mods/blood_magic/src/spell/impact/earth_tool.rs, mods/blood_magic/src/spell/impact/ice_tool.rs, mods/blood_magic/src/spell/impact/wind_tool.rs
TEST: cargo test not run (no tests). cargo clippy -q --manifest-path mods/blood_magic/Cargo.toml --all-targets -- -D warnings: pass. rustfmt: clean. Java: TESpellEnhancementBlock#applySpellChange (lines 11-29) reads parad.getBufferedEffectPower/Cost/Potency, which return 0 with no buffered effect (SpellParadigm lines 71-74), so the limit check runs with count 0; with a valid meta (limit 1 to 5) it calls applyEnhancement, which goes to enhanceParadigm when the buffer is empty (SpellParadigm lines 25-36); SpellParadigmMelee#enhanceParadigm (lines 15-16) is empty. Limit applies to the paradigm path too: code now checks limit > 0 there (previously it enhanced unconditionally, which was wrong). Count is the block's own kind: enhancementType (TESpellEnhancementBlock lines 95-119), last effect via getBufferedEffect (SpellParadigm lines 52-54). Meta outside 0-14: enhancementType is cost, getLimit returns 0 (lines 57-93), 0 < 0 is false, so nothing happens. Conduit: TEConduit#applySpellChange (TEConduit lines 21-22) is empty; it inherits canInputRecieve true and canInputRecieveOutput (TESpellBlock lines 35-37); rule written in Block::Pass doc. DEFERRED: impact bodies (IMPACTS empty); Spells glue for output and input directions (TEOrientable, not read); SpellEffect NBT tag (getTag). Java method names checked: TESpellBlock#getOutputDirection and getInputDirection are not declared there (they come from IOrientable/TEOrientable).

### 2026-12-28T19:26:31Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T19:28:47Z · @conductor

Chain, buffer, limits and meta mapping written; the paradigm limit, limit kind, out-of-range meta and conduit rules were confirmed against the Java. Impact bodies, the Spells glue and saved data belong to the later spell tickets. No tests written or run.
