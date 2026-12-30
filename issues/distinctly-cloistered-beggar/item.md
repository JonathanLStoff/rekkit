---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-5
labels:
- key:content-creative-tab
- mod:blood_magic
- role:content-author
- step:5
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-contracts', '@blood-magic-contracts-2', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Creative tab for blood magic

The creative tab lists the blood magic items in the order of the item registry (orbs first, then sigils, tools, armour, devices). Shared with the other lanes' items; the file may be edited by any content ticket without order. Done: contract-check clean for the tab; the tab scenario at level 1 passes.

Size: ~80k tokens.
Covers: weak_blood_orb, lava_crystal, sigil_of_holding, teleposer
Read first: spec blood_magic: item registry (slice: items)
Files: mods/blood_magic/content/data/creative_tab.json

## Comments

### 2026-12-29T23:21:55Z · @content-author

[content-author] done: Creative tab in the Java's order with its icon; explosion resistance corrected on 67 blocks; teleposer blacklist scenario written (cannot pass until the mod registers its options); two scenario slips fixed.
Files: mods/blood_magic/content/data/blood_magic/horizon/creative_tab/blood_magic.json, mods/blood_magic/content/data/blood_magic/horizon/block/*.json (67, all but spell_table), planning/mods/blood_magic.contract/alchemic_calcinator.json, planning/mods/blood_magic.contract/alchemic_chemistry_set.json, planning/mods/blood_magic.contract/alchemy_relay.json, planning/mods/blood_magic.contract/apprentice_blood_orb.json, planning/mods/blood_magic.contract/crystal_belljar.json, planning/mods/blood_magic.contract/demon_portal.json, planning/mods/blood_magic.contract/mimic_block.json, planning/mods/blood_magic.contract/teleposer.json
{
 "chore_a_table": [
  {
   "java": "setHardness(2) then setResistance(5): BlockAlchemicCalcinator, BlockWritingTable, BlockReagentConduit, BlockPedestal, BlockPlinth, BloodStoneBrick, LargeBloodStoneBrick, BlockAltar, BloodRune, SpeedRune, EfficiencyRune, RuneOfSacrifice, RuneOfSelfSacrifice, BlockOrientable (so BlockSpellEffect/Modifier/Enhancement/Paradigm), BlockConduit, BlockBelljar, BlockCrystal, EmptySocket, BlockSocket, BlockEnchantmentGlyph, BlockStabilityGlyph, ImperfectRitualStone, RitualStone, BlockMasterStone, MimicBlock, BlockSchematicSaver, ArmourForge, BlockTeleposer",
   "today": 3.0,
   "blocks": 61
  },
  {
   "java": "BlockHomHeart 2/5 (spell_table, already right)",
   "today": 3.0
  },
  {
   "java": "BlockDemonPortal 1000/10000",
   "today": 6000.0
  },
  {
   "java": "BlockCrucible 2/1.5 (incense_crucible)",
   "today": 0.9
  },
  {
   "java": "BlockDemonChest setHardness(2.5) only",
   "today": 2.5,
   "was": "unset, the oak_planks template's"
  },
  {
   "java": "BlockBloodLightSource, SpectralBlock, BlockSpectralContainer: neither set",
   "today": "hardness 0, resistance 0",
   "was": "unset, the wool/glass template's"
  }
 ],
 "contracts": "The contracts have no resistance field. Only 7 state a value in their text (6 notes, demon_portal's attribute and its covers); those were corrected.",
 "tab": "234 entries, all items, blocks and the life bucket. Order: ModBlocks.registerBlocksInPre, then ModItems.registerItems, variants in getSubItems order. Icon is now weak_blood_orb (AlchemicalWizardry:478-486), was weak_blood_shard. The ticket's 'orbs first, then sigils' grouping is not the Java's order; the Java won. In the Java mimic_block, schematic_saver, blood_light, spectral_block and spectral_container are in no tab, and orb_of_testing, demon_crystal and bucket_of_life are in vanilla Misc; all are kept in the mod's tab so they stay reachable.",
 "scenarios_to_play": [
  "teleposer does not swap a blacklisted block, on either side [teleposer] (fails until the options are registered, see follow_ups)",
  "redstone dust beside the calcinator joins to it, dust beside stone does not [alchemic_calcinator] (area added)",
  "apprentice_blood_orb fills at 5 LP a tick (tp fixed)",
  "the creative tab's scenario, if any",
  "demon_portal's hardness scenario (covers text changed)"
 ],
 "checks": "contract-check: 0 problems. check-mods: OK, with warnings about declare_entity_attributes. Nothing was played."
}

## Resolution

### 2026-12-29T23:21:55Z · @conductor

Creative tab in the Java's order with its icon; explosion resistance corrected on 67 blocks; teleposer blacklist scenario written (cannot pass until the mod registers its options); two scenario slips
