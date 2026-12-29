---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:armour-omega
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-bound', '@blood-magic-scaffold', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-alchemy', '@blood-magic-contracts-13', '@blood-magic-contracts-14']
---

# blood_magic: Omega armour: paradigms, substitution, reagent drain, regen, revert

Activation needs all four bound pieces worn; convertPlayerArmour swaps each for the paradigm's omega piece. Substitute copies NBT, caps enchantability at 70 and enchant levels at 30, drops illegal enchants and merges pairs at half count. Reagent drain 1.0 per tick from the player's reagent unless stalling is on. Regen each tickRate ticks (Haste divides it by 1.5^(amp+1), min 1) heals min(reagent / costPerPoint, healPerTick, missing) and costs that reagent; a hit sets a 400 tick cooldown. Missing a piece sets reagent and max reagent to 0; reagent at 0 reverts every omega piece (revertArmour). Additional HP absorbs damage first. isStructureIntact stays true, as the original stub (name it in the contract). Done: make contract-check clean for omega_armour; its level 1, 3 and 4 scenarios pass.

Size: ~200k tokens.
Covers: omega_armour
Read first: spec Omega armour (OmegaArmour, OmegaParadigm, OmegaRegistry, OmegaStructureHandler), Event hooks (AlchemicalWizardryEventHooks, custom-potion logic left out)
Java: OmegaParadigm, OmegaRegistry, OmegaArmour
Files: mods/blood_magic/src/omega/paradigm.rs, mods/blood_magic/hooks/src/glue/omega.rs

## Comments

### 2026-12-28T23:40:02Z · @subagent

[subagent] partial: Omega rules written (elements, structure check, paradigm rules); game-side conversion refused; lint not run.
Files: mods/blood_magic/src/omega/elements.rs, mods/blood_magic/src/omega/glyph.rs, mods/blood_magic/src/omega/paradigm.rs, mods/blood_magic/hooks/src/glue/omega.rs
{"STATUS": "partial", "HOOKS": "none wired; register() is empty. convert_worn is refused (returns false).", "CHECK": "not run (turn limit reached before lint)", "EXPORT": "pub(super) fn convert_worn(host: &mut dyn ServerHost, player: u128, element: Element, stability: i32, affinity: i32, enchantability: i32, enchantment_level: i32, pos: [i32; 3]) -> bool  (in blood_magic hooks glue/omega.rs; Element = blood_magic::omega::elements::Element)", "AGREE_BOUND": "bound element ids assumed as blood_magic:bound_<piece>_<element>, piece helmet|plate|leggings|boots, element fire|water|earth|wind (elements.rs BOUND_IDS). Bound lane must register these exactly.", "UNCONFIRMED": "armour slot indices (inventory 36-39) and the Game stack constructor are not confirmed; the spectral container id blood_magic:spectral_container and air minecraft:air are assumed.", "NOT_DONE": "omega item parts (inventory tick upkeep, revert to bound piece with data, repair, attribute boosts by biome/Y/dimension, illegal enchant lists), enchant roll (host EnchantmentHelper gap), player reagent store (gap), wind glide flag (Entity field to confirm)."}
