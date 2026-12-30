# blood_magic: block registry (blocks part)

Source: `ModBlocks` (init, registerBlocksInPre: 39 `GameRegistry.registerBlock` calls), the `common/block` classes, `BlockDemonChest` (demonVillage), `LifeEssence` and `AlchemicalWizardry#preInit` (fluid), `GuiHandler` (GUI ids), `CommonProxy#registerTileEntities`. Names from `assets/decompiled/BloodMagic-1.7.10-1.3.3-17/assets/alchemicalwizardry/lang/en_US.lang` (`tile.*.name`). Textures are the icon names the Java registers (`AlchemicalWizardry:<name>`); the png paths are not read. Material names are the vanilla 1.7.10 Material for the field id shown, not read in the Java.

Most blocks are hardness 2.0, resistance 5.0 and creative tab `tabBloodMagic`; light is 0 and no harvest tool is set, unless the row says otherwise. Energy is none in every row (see Not read). Facing is `none` everywhere: no class stores a placement direction. Orientable blocks (conduit, spell blocks) turn their input and output sides by right-click (`BlockOrientable`).

Registered: 39 blocks, 75 metas (blood rune 6, ritual stone 7, spell enhancement 15, paradigm 4, modifier 4, effect 4, crystal 2, enchantment glyph 2, and 31 blocks with one meta each).

| # | id | Name (lang) | Java class | Meta | Hardness / resistance | Material | Drops | Shape | Faces (icons) | GUI | Tile entity | What a player finds |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | blood_altar | Blood Altar | BlockAltar (registry "Altar") | 0 | 2 / 5 | rock | slot item, block | TESR, no bounds | top BloodAltar_Top, side BloodAltar_SideType2, bottom BloodAltar_Bottom | no | TEAltar | Holds one blood orb or item; comparator 0-15 from the orb's charge; sigil right-clicks print info |
| 2 | blood_rune | Blood Rune | BloodRune (ItemBloodRuneBlock) | 0-5 | 2 / 5 | iron | block | full | per meta: BlankRune, AltarCapacityRune, DislocationRune, OrbCapacityRune, BetterCapacityRune, AccelerationRune | no | none | Six altar runes; effects 0,5,6,7,8,9 |
| 3 | life_essence | Life Essence | LifeEssenceBlock (BlockFluidClassic), fluid LifeEssence | 0 | not set / not set | water | none | fluid, density 2000, viscosity 2000, colour 15658734 | lifeEssenceStill | no | none | Flowing fluid; canDisplace refuses solid materials |
| 4 | speed_rune | Speed Rune | SpeedRune (extends BloodRune) | 0 | 2 / 5 | iron | block | full | SpeedRune | no | none | Altar rune, effect 1 |
| 5 | efficiency_rune | Efficiency Rune | EfficiencyRune | 0 | 2 / 5 | iron | block | full | EfficiencyRune | no | none | Altar rune, effect 2 |
| 6 | rune_of_sacrifice | Rune of Sacrifice | RuneOfSacrifice | 0 | 2 / 5 | iron | block | full | RuneOfSacrifice | no | none | Altar rune, effect 3 |
| 7 | rune_of_self_sacrifice | Rune of Self-Sacrifice | RuneOfSelfSacrifice | 0 | 2 / 5 | iron | block | full | RuneOfSelfSacrifice | no | none | Altar rune, effect 4 |
| 8 | ritual_stone | Ritual Stone | RitualStone | 0-6 | 2 / 5 | iron | block | full | per meta: RitualStone, WaterRitualStone, FireRitualStone, EarthRitualStone, AirRitualStone, DuskRitualStone, LightRitualStone | no | none | A Scribe Tool right-click sets its rune type (costs one tool use) |
| 9 | master_ritual_stone | Master Ritual Stone | BlockMasterStone (registry "masterStone") | 0 | 2 / 5 | iron | block | full | MasterStone | no | TEMasterStone | Activation crystal right-click starts the ritual; breaking or exploding it calls the TE |
| 10 | filled_socket | Filled Socket | BlockSocket (registry "bloodSocket") | 0 | 2 / 5 | rock | slot item, block | full | BloodSocket | no | TESocket | Takes an ArmourUpgrade; empty hand takes it back |
| 11 | imperfect_ritual_stone | Imperfect Ritual Stone | ImperfectRitualStone | 0 | 2 / 5 | iron | block | full | ImperfectRitualStone | no | none | Right-click reads the block on top: storm, zombie, night, or potion; costs network LP |
| 12 | soul_armour_forge | Soul Armour Forge | ArmourForge (registry "armourForge") | 0 | 2 / 5 | iron | block | full | SoulForge | no | none | Sockets laid out as a paradigm forge a bound armour piece (lightning) |
| 13 | empty_socket | Empty Socket | EmptySocket | 0 | 2 / 5 | iron | block | full, not opaque | EmptySocket | no | none | Socket slot for the armour forge |
| 14 | bloodstone_brick | Bloodstone Brick | BloodStoneBrick | 0 | 2 / 5 | iron | block | full | BloodStoneBrick | no | none | Plain brick |
| 15 | large_bloodstone_brick | Large Bloodstone Brick | LargeBloodStoneBrick | 0 | 2 / 5 | iron | block | full | LargeBloodStoneBrick | no | none | Plain brick; schematic saver target |
| 16 | alchemic_chemistry_set | Alchemic Chemistry Set | BlockWritingTable (registry "blockWritingTable") | 0 | 2 / 5 | wood | contents, block | collision [7,0,7,9,15,9] + [0,0,0,16,2,16]; TESR | top AlchemicChemistrySet, side BloodAltar_SideType2, bottom BloodAltar_Bottom | yes: GuiWritingTable / ContainerWritingTable (GUI id 0) | TEWritingTable | Right-click opens its container |
| 17 | spell_table | Spell Table | BlockHomHeart (registry "blockHomHeart") | 0 | 2 / 5 | rock | block | full | top HomHeart_top, side HomHeart_side, bottom HomHeart_bottom | no | TEHomHeart | Blank Spell right-click stores its position on the spell |
| 18 | arcane_pedestal | Arcane Pedestal | BlockPedestal (registry "blockPedestal") | 0 | 2 / 5 | rock | slot item, block | [3,0,3,13,9.6,13]; TESR | top ArcanePedestal, side and bottom BloodSocket | no | TEPedestal | Holds one item (place or take) |
| 19 | arcane_plinth | Arcane Plinth | BlockPlinth (registry "blockPlinth") | 0 | 2 / 5 | rock | slot item, block | [1,0,1,15,14,15]; TESR | top ArcanePlinth, side and bottom BloodSocket | no | TEPlinth | Holds one item (place or take) |
| 20 | teleposer | Teleposer | BlockTeleposer (registry "blockTeleposer") | 0 | 2 / 5 | rock | contents, block | full | top Teleposer_Top, sides and bottom Teleposer_Side | yes: GuiTeleposer / ContainerTeleposer (GUI id 1, when not holding a TelepositionFocus) | TETeleposer | Focus right-click stores a target; otherwise the GUI opens |
| 21 | spectral_block | Spectral Block | SpectralBlock (registry "spectralBlock") | 0 | not set / not set | rock | none | full, not opaque | SpectralBlock | no | TESpectralBlock | Temporary block that vanishes after its duration |
| 22 | blood_light | Blood Light | BlockBloodLightSource (registry "bloodLight") | 0 | not set / not set | cloth | none | collision [6.4,6.4,6.4,9.6,9.6,9.6] | BlockBloodLight | no | none | Light 15; red dust particles |
| 23 | spell_conduit | Spell Conduit | BlockConduit (extends BlockOrientable) | 0 | 2 / 5 | rock | block | TESR | top BloodAltar_Top, side BloodAltar_SideType2, bottom BloodAltar_Bottom | no | TEConduit | Right-click cycles output side, sneak cycles input |
| 24 | spell_paradigm | Particle Generator, Self Augmentator, Melee Aggregator, Tool Forger | BlockSpellParadigm (ItemSpellParadigmBlock) | 0-3 | 2 / 5 | rock | block | TESR | not read | no | TESpellParadigmBlock | Complex Spell Crystal right-click stores a position; otherwise orientable |
| 25 | spell_enhancement | Spell Empowerer, Dampener, Augmentor | BlockSpellEnhancement (ItemSpellEnhancementBlock) | 0-14 | 2 / 5 | rock | block | TESR | not read | no | TESpellEnhancementBlock | Five tiers each of empowerer, dampener and augmentor |
| 26 | spell_modifier | Spell Modifier | BlockSpellModifier (ItemSpellModifierBlock) | 0-3 | 2 / 5 | rock | block | TESR | not read | no | TESpellModifierBlock | Default, offensive, defensive, environmental |
| 27 | spell_effect | Spell Effect Block | BlockSpellEffect (ItemSpellEffectBlock) | 0-3 | 2 / 5 | rock | block | TESR | not read | no | TESpellEffectBlock | Crucible of Fire, Ice Maker, Wind Generator, Earth Former |
| 28 | spectral_container | Spectral Container | BlockSpectralContainer (registry "spectralContainer") | 0 | not set / not set | cloth | none | none (no collision, isAir) | BlockBloodLight | no | TESpectralContainer | Invisible holder of one item, times out |
| 29 | demon_portal | Demon Portal | BlockDemonPortal (registry "demonPortalMain") | 0 | 1000 / 10000 | rock | block | full | DemonPortal | no | TEDemonPortal | Hard to break; right-click goes to the TE and returns false |
| 30 | schematic_saver | Schematic Saver | BlockSchematicSaver (registry "blockSchemSaver") | 0 | 2 / 5 | rock | block | not read | not read (no icons in class) | no | TESchematicSaver | Right-click on a side sets the save area |
| 31 | alchemy_relay | Alchemy Relay | BlockReagentConduit (registry "blockReagentConduit") | 0 | 2 / 5 | cloth | block | TESR | SimpleTransCircle | no | TEReagentConduit | Moves reagents |
| 32 | alchemic_calcinator | Alchemic Calcinator | BlockAlchemicCalcinator (registry "blockAlchemicCalcinator") | 0 | 2 / 5 | rock | contents, block | TESR | not read (no icons in class) | no | TEAlchemicCalcinator | Slot 0 takes a blood orb, slot 1 any other item |
| 33 | crystal_belljar | Crystal Belljar | BlockBelljar (registry "blockCrystalBelljar") | 0 | 2 / 5 | glass | block with tank NBT | TESR | not read (no icons in class) | no | TEBellJar | Keeps reagent tanks on place and on drop; redstone output from TE |
| 34 | demon_chest | Demon's Chest | BlockDemonChest (extends BlockChest) | 0 | 2.5 / BlockChest default | wood | chest contents (not read) | chest (not read) | BlockChest default | inherited chest GUI (not read) | TEDemonChest | Chest that notifies its portal |
| 35 | crystal_cluster | Crystal Cluster, Crystal Cluster Brick | BlockCrystal (registry "blockCrystal", ItemCrystalBlock) | 0-1 | 2 / 5 | iron | block | full | meta 0 ShardCluster, meta 1 ShardClusterBrick | no | none | Two decorative variants |
| 36 | mimic_block | Mimic Block | MimicBlock (registry "blockMimic") | 0 | 2 / 5 | water | none | copies the stored block | copies the stored block | no | TEMimicBlock | Looks and hits like the block it stores; drops nothing |
| 37 | enchantment_glyph | Glyph of the Adept Enchanter, Glyph of Arcane Potential | BlockEnchantmentGlyph (registry "blockEnchantmentGlyph", ItemEnchantmentGlyphBlock) | 0-1 | 2 / 5 | iron | block | full | LargeBloodStoneBrick base; meta 0 GlyphEnchantability, meta 1 GlyphEnchantmentLevel | no | none | Enchantability 1 or level 1; stability -10 or -20 per face |
| 38 | stability_glyph | Glyph of Rigid Stability | BlockStabilityGlyph (registry "blockStabilityGlyph", ItemStabilityGlyphBlock) | 0 | 2 / 5 | iron | block | full | LargeBloodStoneBrick base; GlyphStability1 | no | none | Adds 2 stability per touching face |
| 39 | incense_crucible | Incense Crucible | BlockCrucible (registry "blockCrucible") | 0 | 2 / 1.5 | anvil | slot item, block | [5,0,5,11,10,11]; not opaque | top Crucible_Top, side Crucible_Side, bottom Crucible_Bottom | no | TECrucible | Holds one incense; redstone output; particles |

## Shapes and renderers

- Rows marked TESR (getRenderType -1) draw their model in a TileEntitySpecialRenderer, not read.
- Rows marked "full" set no bounds and do not override the render type: a cube with the sprites above.
- Rows with "not read" are the spell blocks' sprites and the blocks with no icons in their class; their model is not read.

## Not read, and open

- Tile entity registration: `CommonProxy#registerTileEntities` registers only `TEAltar` ("containerAltar") and `TEMasterStone` ("containerMasterStone"). The other block tile entities are not registered there; the place is not read (probably `AlchemicalWizardry#load`, lines 601-2354). Their registration ids are not read.
- `BlockDemonChest` inherits `BlockChest`: the chest's model, size and slots are not read.
- Spell blocks' textures and TESR models (four classes, `BlockOrientable` subclasses): not read.
- The GUI size, slots and gauges for `GuiWritingTable`, `GuiTeleposer` and the container classes: not read (this slice gives only the container class).
- Energy: no class in this slice implements an energy interface; the TE classes (where energy would live) are not read, so `energy` is null by reading the blocks only.
- Harvest tool and level: no class calls setHarvestLevel; the tool column is "not set in class".
- The lang file keys for the blood rune and spell metas are paired with metas by order, not by a read map.

## Tile entities, renderers and GUIs (gap pass)

Tile entity ids: AlchemicalWizardry.load() (AlchemicalWizardry.java:1128-1151, inside load 601-2354); CommonProxy.java:52-53 registers containerAltar and containerMasterStone again. Renderers: ClientProxy.java:155-170 (bindTileEntitySpecialRenderer; lines 165, 167, 168 not read).

| block | tile_entity_id | renderer / model / texture |
|---|---|---|
| blood_altar | containerAltar | TEAltarRenderer (ClientProxy); model models/bloodaltar-fixeUV.obj via ModelBloodAltar (IModelCustom); item renderer texture altar.png |
| master_ritual_stone | containerMasterStone | RenderMasterStone (ClientProxy); texture not read |
| filled_socket | containerSocket | no renderer bound for TESocket in ClientProxy |
| alchemic_chemistry_set | containerWritingTable | RenderWritingTable (ClientProxy); texture models/WritingTable.png |
| spell_table | containerHomHeart | no renderer bound for TEHomHeart in ClientProxy |
| arcane_pedestal | containerPedestal | RenderPedestal (ClientProxy); texture models/Pedestal.png |
| arcane_plinth | containerPlinth | RenderPlinth (ClientProxy); texture models/Plinth.png |
| teleposer | containerTeleposer | no renderer bound for TETeleposer in ClientProxy |
| spectral_block | containerSpectralBlock | none |
| spell_conduit | containerConduit | RenderConduit (ClientProxy); texture models/Conduit.png; model not read |
| spell_paradigm | containerSpellParadigmBlock | RenderSpellParadigmBlock (ClientProxy); model ModelSpellParadigmBlock (ModelBase class, file not read); texture per meta from TE.getResourceLocationForMeta (not read); item renderer names models/SpellParadigmProjectile, SpellParadigmSelf, SpellParadigmMelee, SpellParadigmTool .png |
| spell_enhancement | containerSpellEnhancementBlock | RenderSpellEnhancementBlock (ClientProxy); class and model not read; item renderer names models/SpellEnhancementPower1-4, Cost1-4, Potency1-4 .png |
| spell_modifier | containerSpellModifierBlock | RenderSpellModifierBlock (ClientProxy); model ModelSpellModifierBlock (ModelBase, file not read); texture per meta from TE (not read); item renderer names models/SpellModifierDefault, SpellModifierOffensive, SpellModifierDefensive, SpellModifierEnvironmental .png |
| spell_effect | containerSpellEffectBlock | RenderSpellEffectBlock (ClientProxy); class and model not read; item renderer names models/SpellEffectFire, SpellEffectIce, SpellEffectWind, SpellEffectEarth .png |
| spectral_container | spectralContainerTileEntity | none |
| demon_portal | containerDemonPortal | none |
| schematic_saver | containerSchematicSaver | no renderer bound for TESchematicSaver in ClientProxy |
| alchemy_relay | containerReagentConduit | RenderReagentConduit (ClientProxy); texture models/SimpleTransCircle.png; model not read |
| alchemic_calcinator | containerAlchemicCalcinator | RenderAlchemicCalcinator (ClientProxy); textures models/AlchemicalCalcinator.png and models/Reagent.png; model not read |
| crystal_belljar | containerBellJar | RenderCrystalBelljar (ClientProxy); textures models/CrystalBelljar.png and models/Reagent.png; model not read |
| demon_chest | containerDemonChest | no renderer bound for TEDemonChest in ClientProxy; BlockChest renderer inherited (not read) |
| mimic_block | containerMimic | none |
| incense_crucible | containerCrucible | none |

GUI layouts: alchemic_chemistry_set (ContainerWritingTable, GuiWritingTable 176x222, gui/WritingTable.png) and teleposer (ContainerTeleposer, GuiTeleposer 176x121, gui/Teleposer.png) are in blocks.json "gui". Demon chest: no container class; vanilla chest inherited.

