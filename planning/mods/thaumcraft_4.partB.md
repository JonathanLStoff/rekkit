# Thaumcraft 4.2.3.5 - Part B: research tree data

Source: thaumcraft/common/config/ConfigResearch.java (init order: categories, BASIC, THAUMATURGY, ALCHEMY, ARTIFICE, GOLEMANCY, ELDRITCH). Names from en_US.lang (tc.research_name.*). Column key: `col,row` = grid position; `cplx` = complexity (3rd-last ResearchItem arg is row, the one after is complexity). Page codes: T text, C crafting recipe, A arcane recipe, I infusion recipe, Lst list of recipes (cast to List, type unverified), X crucible, M multiblock, G smelting, S aspect list. Siblings: the registration has no sibling field, so none is listed. "Unlocks" sentences are written here, not copied.

## Categories (registration order = ResearchCategories.registerCategory)

| # | key | shown name | icon | background | order |
|---|---|---|---|---|---|
| 0 | BASICS | unverified (no lang key in extract; grep for category names pending) | textures/items/thaumonomiconcheat.png | textures/gui/gui_researchback.png | 0 |
| 1 | THAUMATURGY | unverified (category name not in research_name list) | textures/misc/r_thaumaturgy.png | textures/gui/gui_researchback.png | 1 |
| 2 | ALCHEMY | unverified | textures/misc/r_crucible.png | textures/gui/gui_researchback.png | 2 |
| 3 | ARTIFICE | unverified | textures/misc/r_artifice.png | textures/gui/gui_researchback.png | 3 |
| 4 | GOLEMANCY | unverified | textures/misc/r_golemancy.png | textures/gui/gui_researchback.png | 4 |
| 5 | ELDRITCH | unverified | textures/misc/r_eldritch.png | textures/gui/gui_researchbackeldritch.png | 5 |

Flags legend: round, stub, auto (auto unlock), hidden, concealed, secondary, special, virtual (not present in this file's setters, so none listed), lost (not present).

## THAUMATURGY (rows registered; conditional rows noted)

| key | name | col,row | cplx | aspects | icon | parents | hidden parents | flags | warp | triggers | pages | unlocks |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| BASICTHAUMATURGY | Basic Wand Craft | 0,0 | 0 | none | iron-cap, wood-rod wand casting | - | - | round, stub, auto | - | - | T T C(WandCapIron) C(WandBasic) | Starts the wand line: the first working wand. |
| FOCUSFIRE | Wand Foci | 2,-2 | 1 | FIRE 3, MAGIC 3 | focus Fire | BASICTHAUMATURGY | - | - | - | - | T T A(FocusFire) | Opens the first wand focus and the focus branch. |
| FOCUSFROST | Wand Focus: Frost | 1,-5 | 1 | WATER 3, MAGIC 3, COLD 6 | focus Frost | FOCUSFIRE | - | concealed, secondary | - | - | T A(FocusFrost) | Frost focus for wands. |
| FOCUSHELLBAT | Wand Focus: Nine Hells | 3,-7 | 2 | TRAVEL 3, BEAST 6, FIRE 3, MAGIC 3 | focus Hellbat | - | FOCUSFIRE, INFUSION | hidden | +2 to research, +1 to item | entity Thaumcraft.Firebat; aspect FIRE | T I(FocusHellbat) | Bat-summoning focus, unlocked by finding the right creature. |
| FOCUSEXCAVATION | Wand Focus: Excavation | 0,-3 | 2 | EARTH 3, ENTROPY 3, MAGIC 3 | focus Excavation | FOCUSFIRE | - | concealed | - | - | T A(FocusExcavation) | Mining focus for wands. |
| FOCUSWARDING | Wand Focus: Warding | -2,-4 | 3 | EARTH 6, ARMOR 3, ORDER 3, MIND 3 | focus Warding | FOCUSEXCAVATION, INFUSION | - | concealed | - | - | T I(FocusWarding) | Warding focus. CONDITIONAL: registered only when Config.wardedStone is true. |
| FOCUSSHOCK | Wand Focus: Shock | 3,-5 | 1 | AIR 3, ENERGY 6, MAGIC 3 | focus Shock | FOCUSFIRE | - | concealed, secondary | - | - | T A(FocusShock) | Shock focus for wands. |
| FOCUSTRADE | Wand Focus: Equal Trade | 4,-3 | 2 | EARTH 3, EXCHANGE 6, MAGIC 3 | focus Trade | FOCUSFIRE | - | concealed | - | - | T A(FocusTrade) | Trade focus for wands. |
| FOCUSPORTABLEHOLE | Wand Focus: Portable Hole | 7,-2 | 2 | TRAVEL 3, ENTROPY 3, ELDRITCH 6, AIR 3 | focus Portable Hole | FOCUSTRADE, INFUSION | - | concealed | - | - | T I(FocusPortableHole) | Portable-hole focus for wands. |
| FOCUSPOUCH | Focus Pouch | 4,-1 | 1 | VOID 6, MAGIC 3, TOOL 3 | focus pouch | FOCUSFIRE | - | secondary | - | - | T A(FocusPouch) | Storage pouch for foci. |
| CAP_iron | (no lang key) | 0,0 | 0 | none | default wand cap | - | - | auto | - | - | none | Iron cap is given for free. Name unverified. |
| CAP_gold | Gold Wand Caps | 3,2 | 1 | METAL 3, GREED 3, TOOL 3 | gold cap | BASICTHAUMATURGY | - | - | - | - | T A(WandCapGold) | Gold wand cap. |
| CAP_thaumium | Thaumium Wand Caps | 5,4 | 2 | METAL 6, MAGIC 6, TOOL 3, AURA 3 | thaumium cap | CAP_gold, THAUMIUM, INFUSION | - | - | - | - | T A(WandCapThaumiumInert) I(WandCapThaumium) | Thaumium wand cap. |
| CAP_copper | Copper Wand Caps | 2,0 | 1 | METAL 3, EXCHANGE 3, TOOL 3 | copper cap | BASICTHAUMATURGY | - | - | - | - | T A(WandCapCopper) | Copper wand cap. CONDITIONAL: Config.foundCopperIngot. |
| CAP_silver | Silver Wand Caps | 5,1 | 1 | METAL 3, GREED 3, TOOL 3, AURA 3 | silver cap | CAP_gold, INFUSION | - | concealed | - | - | T A(WandCapSilverInert) I(WandCapSilver) | Silver wand cap. CONDITIONAL: Config.foundSilverIngot. |
| ROD_wood | (no lang key) | 0,0 | 0 | none | default wand rod | - | - | auto | - | - | none | Wood rod is free. Name unverified. |
| ROD_greatwood | Greatwood Wand Core | -5,2 | 1 | TOOL 3, TREE 6, MAGIC 3 | greatwood rod | BASICTHAUMATURGY | - | - | - | - | T A(WandRodGreatwood) | Greatwood rod. |
| ROD_reed | Reed Wand Core | -5,-1 | 2 | TOOL 3, AIR 6, PLANT 3, MAGIC 3 | reed rod | ROD_greatwood, INFUSION | - | secondary, concealed | - | - | T I(WandRodReed) | Reed rod. |
| ROD_blaze | Blaze Rod Wand Core | -7,0 | 2 | TOOL 3, FIRE 6, ENERGY 3, MAGIC 3 | blaze rod | ROD_greatwood, INFUSION | - | secondary, concealed | - | - | T I(WandRodBlaze) | Blaze rod wand core. |
| ROD_obsidian | Obsidian Wand Core | -8,2 | 2 | TOOL 3, EARTH 6, FIRE 3, MAGIC 3 | obsidian rod | ROD_greatwood, INFUSION | - | secondary, concealed | - | - | T I(WandRodObsidian) | Obsidian rod. |
| ROD_ice | Icy Wand Core | -7,4 | 2 | TOOL 3, COLD 6, WATER 3, MAGIC 3 | ice rod | ROD_greatwood, INFUSION | - | secondary, concealed | - | - | T I(WandRodIce) | Ice rod. |
| ROD_quartz | Quartz Wand Core | -5,5 | 2 | TOOL 3, ORDER 6, CRYSTAL 3, MAGIC 3 | quartz rod | ROD_greatwood, INFUSION | - | secondary, concealed | - | - | T I(WandRodQuartz) | Quartz rod. |
| ROD_bone | Bone Wand Core | -3,0 | 2 | TOOL 3, ENTROPY 6, UNDEAD 3, MAGIC 3 | bone rod | ROD_greatwood, INFUSION | - | secondary, concealed | +1 to research | - | T I(WandRodBone) | Bone rod. |
| ROD_silverwood | Silverwood Wand Core | -2,5 | 3 | TOOL 6, TREE 6, MAGIC 9 | silverwood rod | ROD_greatwood, INFUSION | - | - | - | - | T I(WandRodSilverwood) | Silverwood rod. |
| SCEPTRE | Crafting Scepters | 0,4 | 3 | TOOL 6, CRAFT 6, TREE 6, MAGIC 9 | thaumium-cap sceptre (built from ROD_silverwood) | ROD_silverwood | - | concealed | - | - | T A(3 sceptre recipes: iron/wood, gold/greatwood, thaumium/silverwood; cap + rod + resource 15) | Sceptre recipes. Each sceptre's aspect cost is the primal set scaled by cap and rod craft cost x 1.5. |
| ROD_greatwood_staff | Magic Staves | -1,7 | 1 | TOOL 3, TREE 6, MAGIC 3 | greatwood staff rod | ROD_silverwood | - | - | - | - | T T A(WandRodGreatwoodStaff) | Staff core line. |
| ROD_reed_staff | Reed Staff Core | -5,-2 | 2 | TOOL 3, AIR 6, PLANT 3, MAGIC 3 | reed staff | ROD_reed | ROD_greatwood_staff | secondary, concealed | - | - | T A(WandRodReedStaff) | Reed staff core. |
| ROD_blaze_staff | Blaze Rod Staff Core | -8,-1 | 2 | TOOL 3, FIRE 6, ENERGY 3, MAGIC 3 | blaze staff | ROD_blaze | ROD_greatwood_staff | secondary, concealed | - | - | T A(WandRodBlazeStaff) | Blaze staff core. |
| ROD_obsidian_staff | Obsidian Staff Core | -9,2 | 2 | TOOL 3, EARTH 6, FIRE 3, MAGIC 3 | obsidian staff | ROD_obsidian | ROD_greatwood_staff | secondary, concealed | - | - | T A(WandRodObsidianStaff) | Obsidian staff core. |
| ROD_ice_staff | Icy Staff Core | -8,5 | 2 | TOOL 3, COLD 6, WATER 3, MAGIC 3 | ice staff | ROD_ice | ROD_greatwood_staff | secondary, concealed | - | - | T A(WandRodIceStaff) | Ice staff core. |
| ROD_quartz_staff | Quartz Staff Core | -4,6 | 2 | TOOL 3, ORDER 6, CRYSTAL 3, MAGIC 3 | quartz staff | ROD_quartz | ROD_greatwood_staff | secondary, concealed | - | - | T A(WandRodQuartzStaff) | Quartz staff core. |
| ROD_bone_staff | Bone Staff Core | -2,-1 | 2 | TOOL 3, ENTROPY 6, UNDEAD 3, MAGIC 3 | bone staff | ROD_bone | ROD_greatwood_staff | secondary, concealed | +1 to research | - | T A(WandRodBoneStaff) | Bone staff core. |
| ROD_silverwood_staff | Silverwood Staff Core | -1,5 | 3 | TOOL 6, TREE 6, MAGIC 9 | silverwood staff | ROD_silverwood | ROD_greatwood_staff | secondary, concealed | - | - | T A(WandRodSilverwoodStaff) | Silverwood staff core. |
| WANDPED | Wand Recharge Pedestal | -9,-6 | 2 | AURA 6, MAGIC 3, EXCHANGE 3, ENERGY 3 | pedestal (stone device 5) | INFUSION, NODEPRESERVE, NODESTABILIZER | - | concealed | - | - | T I(WandPed) | Pedestal that recharges wands. |
| VISAMULET | Vis Storage | -9,-8 | 2 | AURA 3, MAGIC 6, ENERGY 3, VOID 3 | vis amulet | WANDPED | - | concealed | - | - | T I(VisAmulet) T | Vis-storing amulet. |
| WANDPEDFOC | Compound Recharge Focus | -10,-7 | 3 | AURA 6, MAGIC 6, EXCHANGE 6, ENERGY 3, TOOL 3 | pedestal focus (stone device 8) | WANDPED | - | secondary, concealed | - | - | T I(WandPedFocus) | Upgrade focus for the recharge pedestal. |
| NODESTABILIZER | Node Stabilizer | -7,-4 | 1 | AURA 4, ORDER 4, ENERGY 4 | stabilizer (stone device 9) | NODEPRESERVE | - | - | - | - | T A(NodeStabilizer) T | Node stabilizer block. |
| NODESTABILIZERADV | Advanced Node Stabilizer | -8,-3 | 2 | AURA 9, MAGIC 6, ORDER 6, ENERGY 6 | stabilizer (stone device 9) | NODESTABILIZER | - | secondary, concealed | - | - | T I(NodeStabilizerAdv) | Advanced node stabilizer. |
| VISPOWER | Harnessing Vis | -5,-6 | 2 | AURA 3, MECHANISM 3, ENERGY 6 | stone device 11 | NODESTABILIZER | - | special | - | - | T A(NodeTransducer) T T A(NodeRelay) T T | Vis transducer and relay. |
| VISCHARGERELAY | Vis Charging Relay | -7,-6 | 2 | MAGIC 3, AURA 3, MECHANISM 3, ENERGY 6 | metal device 2 | VISPOWER, WANDPED | ROD_greatwood | secondary, concealed | - | - | T A(NodeChargeRelay) | Relay that charges vis. |
| FOCALMANIPULATION | Focal Manipulation | -3,-8 | 2 | MAGIC 8, TOOL 8, CRAFT 5, CRYSTAL 5, ENERGY 5 | stone device 13 | VISPOWER | INFUSION, FOCUSFIRE | - | - | - | T A(FocalManipulator) T | Focal manipulator. |
| VAMPBAT | Tier 5 Upgrade: Vampire Bats | 4,-8 | 1 | HUNGER 5, LIFE 5, MAGIC 5 | foci/vampirebats.png | FOCUSHELLBAT | FOCALMANIPULATION | secondary | - | - | T (focus.upgrade.vampirebats.text) | Vampire-bat focus upgrade. |

THAUMATURGY registered rows: 42 unconditional + 3 conditional (FOCUSWARDING, CAP_copper, CAP_silver) = 45 when all Config flags are true; the count below lists 42 base rows (conditionals listed among them). Count check: 42 rows in this table.

## ARTIFICE (rows registered so far; the rest of the file is pending)

| key | name | col,row | cplx | aspects | icon | parents | hidden parents | flags | warp | triggers | pages | unlocks |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| BASICARTIFACE | Basic Artifacing | 0,1 | 0 | none | resource 15 | - | - | stub, round, auto | - | - | T A(PrimalCharm) C(MundaneAmulet) C(MundaneRing) C(MundaneBelt) A(MirrorGlass) | Artifacing starter page. |
| ARCANESTONE | Arcane Stone | 5,-2 | 0 | none | cosmetic solid 6 | - | - | stub, auto, round | - | - | T A(ArcaneStone1) C(ArcaneStone2) C(ArcaneStone3) C(ArcaneStone4) | Arcane stone block. |
| GRATE | Item Grate | 2,-1 | 0 | none | metal device 5 | - | - | stub, auto, round | - | - | T C(Grate) | Item grate. |
| TABLE | Table | 0,-1 | 0 | none | table block | - | - | stub, auto, round | - | - | T C(Table) | Table block. |
| ARCTABLE | Arcane Worktable | -1,-3 | 0 | none | table 15 | TABLE | - | stub, auto, round | - | - | T Lst(ArcTable) | Arcane worktable. |
| RESTABLE | Research Table | 1,-3 | 0 | none | table 1 | TABLE | - | stub, auto, round | - | - | T Lst(ResTable) | Research table. |
| THAUMOMETER | Thaumometer | 2,1 | 0 | none | thaumometer | - | - | stub, auto, round | - | - | T C(Thaumometer) | Thaumometer tool. |
| PAVETRAVEL | Paving Stone of Travel | 4,-4 | 1 | TRAVEL 3, EARTH 3, FLIGHT 3 | cosmetic solid 2 | ARCANESTONE | - | secondary | - | - | T A(PaveTravel) | Travel paving stone. |
| PAVEWARD | Paving Stone of Warding | 6,-4 | 1 | MOTION 3, TRAP 3, BEAST 3 | cosmetic solid 3 | ARCANESTONE | - | secondary | - | - | T A(PaveWard) T | Warding paving stone. |
| GOGGLES | Goggles of Revealing | 4,1 | 1 | SENSES 3, AURA 3, MAGIC 3 | goggles | THAUMOMETER | - | concealed | - | - | T A(Goggles) | Revealing goggles. |
| ARCANEEAR | Arcane Ear | 6,0 | 1 | SENSES 3, ENERGY 3, AIR 3 | wooden device 1 | GOGGLES | - | concealed | - | - | T A(ArcaneEar) | Arcane ear block. |
| SINSTONE | Sinister Lodestone | 6,2 | 1 | SENSES 3, DARKNESS 3, ELDRITCH 3, AURA 3 | compass stone 1 | GOGGLES | - | concealed | +2 to research, +1 to item | - | T I(SinStone) | Sinister lodestone. |
| LEVITATOR | Arcane Levitator | -3,-3 | 1 | MOTION 3, FLIGHT 3, AIR 3 | lifter block | NITOR | - | concealed | - | - | T A(Levitator) | Levitator block. |
| INFERNALFURNACE | Infernal Furnace | -4,-1 | 2 | FIRE 6, METAL 3, CRAFT 3, AURA 3 | foci/r_infernalfurnace.png | NITOR, ALUMENTUM | - | concealed | +2 to research | - | T Lst(InfernalFurnace) T | Infernal furnace. |
| BELLOWS | Arcane Bellows | -6,-2 | 1 | AIR 6, MECHANISM 3, MOTION 3 | wooden device 0 | INFERNALFURNACE | - | secondary, concealed | - | - | T A(Bellows) T | Arcane bellows. |
| ENCHFABRIC | Enchanted Fabric | 0,3 | 1 | CLOTH 3, MAGIC 3 | resource 7 | - | - | secondary | - | - | T A(EnchantedFabric) T A(RobeChest) A(RobeLegs) A(RobeBoots) | Enchanted fabric and robes. |
| INFUSION | Infusion | -4,5 | 2 | MAGIC 6, MECHANISM 3, CRAFT 6 | stone device 2 | DISTILESSENTIA (not in this slice) | - | concealed | - | - | T A(InfusionMatrix) A(ArcanePedestal) T L(InfusionAltar) T T T | Infusion altar line. |
| FLUXSCRUB | Flux Scrubber | -8,-3 | 1 | MAGIC 3, TRAP 3, AIR 3, WATER 3 | stone device 14 | VISPOWER, BELLOWS, TUBES | INFUSION | secondary | - | - | T A(FluxScrubber) | Flux scrubber block. |
| RUNICARMOR | Runic Shielding | 3,4 | 3 | ARMOR 6, AIR 3, MAGIC 3, ENERGY 3, MIND 3 | runic ring 1 | ENCHFABRIC | INFUSION | concealed | - | - | T T I(RunicRing) I(RunicAmulet) I(RunicGirdle) | Runic shielding line root. |
| RUNICCHARGED | Charged Ring of Shielding | 2,3 | 2 | MAGIC 3, ARMOR 3, ENERGY 6 | runic ring 2 | RUNICARMOR | - | secondary, concealed | - | - | T I(RunicRingCharged) | Charged shield ring. |
| RUNICHEALING | Revitalizing Ring of Shielding | 4,3 | 2 | MAGIC 3, ARMOR 3, HEAL 4, WATER 4 | runic ring 3 | RUNICARMOR | - | secondary, concealed | - | - | T I(RunicRingHealing) | Healing shield ring. |
| RUNICKINETIC | Kinetic Girdle of Shielding | 2,5 | 2 | MAGIC 3, ARMOR 3, AIR 6 | runic girdle 1 | RUNICARMOR | - | secondary, concealed | - | - | T I(RunicGirdleKinetic) | Kinetic shield girdle. |
| RUNICEMERGENCY | Amulet of Emergency Shielding | 4,5 | 2 | MAGIC 3, ARMOR 3, EARTH 4, VOID 4 | runic amulet 1 | RUNICARMOR | - | secondary, concealed | - | - | T I(RunicAmuletEmergency) | Emergency shield amulet. |
| BANNERS | Banners | 4,8 | 1 | SENSES 3, CLOTH 3, MAGIC 1 | wooden device 8 (coloured) | - | - | hidden, secondary | - | item wooden device 8 | T A(16 banner recipes) | Coloured banners. |
| RUNICAUGMENTATION | Runic Shielding Augmentation | 6,4 | 1 | MAGIC 3, ARMOR 3, EXCHANGE 4, GREED 4 | misc/r_runicupg.png | RUNICARMOR | - | concealed | - | - | T I(5 augmentation recipes, harden level 0-4) T | Hardening upgrades for shield items. |
| BOOTSTRAVELLER | Boots of the Traveler | -1,5 | 2 | TRAVEL 3, EARTH 3, FLIGHT 3, WATER 3 | boots traveller | ENCHFABRIC, INFUSION | - | concealed | - | - | T I(BootsTraveller) | Traveler boots. |
| HOVERHARNESS | Thaumostatic Harness | 1,7 | 3 | FLIGHT 6, TRAVEL 6, AIR 6, MECHANISM 3 | hover harness | BOOTSTRAVELLER | - | concealed | - | - | T I(HoverHarness) T | Hover harness. |
| HOVERGIRDLE | Thaumostatic Girdle | 2,7 | 3 | FLIGHT 6, TRAVEL 3, AIR 3, MOTION 6 | hover girdle | HOVERHARNESS | - | hidden, secondary | - | aspect FLIGHT | T I(HoverGirdle) | Hover girdle. |
| MIRROR | Mirror Magic | -1,8 | 2 | TRAVEL 6, ELDRITCH 3, DARKNESS 3, CRYSTAL 3 | mirror 0 | INFUSION | - | hidden | - | entity Enderman; 4 item triggers (unverified names) | T I(Mirror) T | Mirror block. CONDITIONAL: Config.allowMirrors (MIRROR, MIRRORHAND, MIRRORESSENTIA all inside it). |
| MIRRORHAND | Magical Hand Mirror | 1,9 | 2 | TOOL 6, ELDRITCH 3, CRYSTAL 3, TRAVEL 3 | hand mirror | MIRROR | - | concealed, secondary | - | - | T I(MirrorHand) | Hand mirror. Conditional as MIRROR. |
| MIRRORESSENTIA | Essentia Mirrors | -1,10 | 2 | TRAVEL 6, ELDRITCH 3, WATER 3, MAGIC 3 | mirror 6 | MIRROR | - | secondary, concealed | - | - | T I(MirrorEssentia) T | Essentia mirror. Conditional as MIRROR. |
| ARCANEBORE | Arcane Bore | -3,8 | 2 | MINE 6, MOTION 3, MECHANISM 3, TOOL 3 | wooden device 5 | FOCUSEXCAVATION, INFUSION | - | concealed | - | - | T I(ArcaneBore) T A(ArcaneBoreBase) T | Arcane bore machine. |
| ARCANELAMP | Arcane Lamp | -3,1 | 1 | LIGHT 3, SENSES 3, DARKNESS 3 | metal device 7 | NITOR | - | secondary | - | - | T A(ArcaneLamp) T(ref ARCANEBORE key) | Arcane lamp. Third page is a cross-reference to ARCANEBORE. |
| LAMPGROWTH | Lamp of Growth | -4,3 | 2 | LIGHT 3, PLANT 6, LIFE 3, CROP 3 | metal device 8 | ARCANELAMP, INFUSION | - | hidden | - | aspect LIGHT, CROP | T I(LampGrowth) | Growth lamp. |
| LAMPFERTILITY | Lamp of Fertility | -2,3 | 2 | BEAST 6, LIFE 6, LIGHT 3 | metal device 13 | ARCANELAMP, INFUSION | - | hidden | - | aspect LIGHT, LIFE | T I(LampFertility) | Fertility lamp. |
| BONEBOW | Bone Bow | -7,1 | 1 | WEAPON 3, AIR 3, MOTION 3 | bone bow | - | - | hidden | - | item arrow (any meta); item bone-type (unverified) | T A(BoneBow) | Bone bow. |
| PRIMALARROW | Primal Arrows | -9,0 | 2 | WEAPON 3, AIR 3, FIRE 3, WATER 3, EARTH 3, ORDER 3, ENTROPY 3 | primal arrow (any meta) | BONEBOW | - | concealed | - | - | T A(6 primal arrow recipes) T T | Primal arrows. |
| ELEMENTALAXE | Axe of the Stream | -7,4 | 2 | TOOL 3, WATER 3, MOTION 3 | elemental axe | THAUMIUM, INFUSION | - | concealed | - | - | T I(ElementalAxe) T | Elemental axe. |
| ELEMENTALPICK | Pickaxe of the Core | -7,3 | 2 | TOOL 3, FIRE 3, SENSES 3 | elemental pick | THAUMIUM, INFUSION | - | concealed | - | - | T I(ElementalPick) T | Elemental pickaxe. |
| ELEMENTALSWORD | Sword of the Zephyr | -7,5 | 2 | WEAPON 3, AIR 3, ENERGY 3 | elemental sword | THAUMIUM, INFUSION | - | concealed | - | - | T I(ElementalSword) | Elemental sword. |
| ELEMENTALSHOVEL | Shovel of the Earthmover | -7,6 | 2 | TOOL 3, EARTH 3, CRAFT 3 | elemental shovel | THAUMIUM, INFUSION | - | concealed | - | - | T I(ElementalShovel) T | Elemental shovel. |
| ELEMENTALHOE | Hoe of Growth | -7,7 | 2 | TOOL 3, LIFE 3, CROP 3 | elemental hoe | THAUMIUM, INFUSION | - | concealed | - | - | T I(ElementalHoe) | Elemental hoe. |
| WARDEDARCANA | Warded Arcana | -5,-4 | 2 | TOOL 6, MIND 3, MECHANISM 3, ARMOR 3 | arcane door | THAUMIUM | - | - | - | - | T A(ArcaneDoor) T A(IronKey) A(GoldKey) T A(ArcanePressurePlate) T A(WardedGlass) | Warded door and keys. CONDITIONAL: Config.wardedStone. |
| JARBRAIN | Brain in a Jar | -5,9 | 2 | HUNGER 3, MIND 3, UNDEAD 3, GREED 3 | jar 1 | INFUSION | - | hidden | +3 to research, +1 to item | item resource 3; entity Thaumcraft.BrainyZombie, GiantBrainyZombie | T I(JarBrain) | Brain jar. |
| INFUSIONENCHANTMENT | Infusion Enchantment | -6,11 | 3 | MAGIC 6, MIND 3, WEAPON 3, ARMOR 3, TOOL 3 | misc/r_enchant.png | JARBRAIN | - | concealed | - | - | T T T + 22 infusion-enchantment recipes (Repair, Haste, Ench0-Ench21) | Infusion enchantments. |
| ARMORFORTRESS | Thaumium Fortress Armor | -8,9 | 2 | METAL 3, ARMOR 5, CRAFT 5 | fortress helm | THAUMIUM, INFUSIONENCHANTMENT | - | hidden | - | aspect ARMOR | T T I(helm) I(chest) I(legs) | Fortress armor set. |
| HELMGOGGLES | Helm of Revealing | -9,7 | 2 | SENSES 5, AURA 3, ARMOR 3 | goggles | ARMORFORTRESS | GOGGLES | concealed, secondary | - | - | T I(HelmGoggles) | Goggles helm. |
| MASKGRINNINGDEVIL | Grinning Devil Faceplate | -10,8 | 2 | HEAL 5, MIND 5, ARMOR 3 | misc/r_mask0.png | ARMORFORTRESS | - | concealed, secondary | - | - | T I(MaskGrinningDevil) | Faceplate. |
| MASKANGRYGHOST | Angry Ghost Faceplate | -10,9 | 2 | ENTROPY 5, DEATH 5, ARMOR 3 | misc/r_mask1.png | ARMORFORTRESS | - | concealed, secondary | +1 to research | - | T I(MaskAngryGhost) | Faceplate. |
| MASKSIPPINGFIEND | Sipping Fiend Faceplate | -10,10 | 2 | UNDEAD 5, LIFE 5, ARMOR 3 | misc/r_mask2.png | ARMORFORTRESS | - | concealed, secondary | +1 to research | - | T I(MaskSippingFiend) | Faceplate. |

## Pending (not yet written; this part is partial)

- ALCHEMY: ConfigResearch lines 1537-2053 (not read).
- GOLEMANCY: lines 2055-2609 (not read).
- BASICS: lines 2611-2833 (not read).
- ELDRITCH: lines 2835-3112 (not read).
- Category display names (lang keys) for all six categories.

## Counts

- THAUMATURGY: 42 rows in ConfigResearch (3 are conditional: FOCUSWARDING, CAP_copper, CAP_silver).
- ARTIFICE: 50 rows (BASICARTIFACE..MASKSIPPINGFIEND). Conditional: MIRROR, MIRRORHAND, MIRRORESSENTIA (Config.allowMirrors); WARDEDARCANA (Config.wardedStone).
- ALCHEMY, GOLEMANCY, BASICS, ELDRITCH: not counted (not read).
- Row-count check against the registered entries is not complete.

## Unclear

- Category display names are not in the research_name lang list; the BASICS, THAUMATURGY, ALCHEMY, ARTIFICE, GOLEMANCY, ELDRITCH names need a grep of tc.category or a Java call (unverified).
- CAP_iron and ROD_wood have no lang key and use the 2-arg constructor (defaults unverified).
- The Read tool is refused on this file; the slice uses java-show ranges.
