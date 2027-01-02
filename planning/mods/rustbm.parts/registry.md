## Registry slice of RustBM (Voltz 1.0.6.168, Minecraft 1.4.7)

Read here: ZhuYao (core init), ZhuYaoWanYi (preInit and load), ZhuYaoZhaPin (preInit and load), RustBMSentry (preInit and init), BLiu, RustBMBlock, GenLiu, ShengYin, MingLing, ItYao, TIC2Runnable, TIC2Storable, ItIC2ElectricItem, ItGenZongQi, the RustBMTab class, and the constructors of every block and item they register. Vanilla items are named from their use: "unsure" marks a guess.

### Registry: config keys
Defaults, as the Java loads them (RustBM.CONFIGURATION, saved after each preInit):

| Key | Entry | Default | Java |
|---|---|---|---|
| general | Allow Chunk Loading | true | ZhuYao#init |
| general | Max Missile Distance | 10000 | ZhuYao#init |
| BlockID1 | sulfur_ore | 3880 | ZhuYao#init |
| ItemID1 | sulfur | 3901 | ZhuYao#init |
| ItemID2 | poison_powder | 3900 | ZhuYao#init |
| Radioactive Block | radioactive block (only if no oredict blockRadioactive) | BlockRadioactive.RECOMMENDED_ID (value not found) | ZhuYao#init |
| BlockID2 | glass_pressure_plate | 3881 | ZhuYaoWanYi#preInit |
| BlockID7 | glass_button | 3882 | ZhuYaoWanYi#preInit |
| BlockID5 | proximity_detector | 3885 | ZhuYaoWanYi#preInit |
| BlockID8 | spikes (poison and flammable use the same block) | 3887 | ZhuYaoWanYi#preInit |
| BlockID9 | camouflage | 3888 | ZhuYaoWanYi#preInit |
| ItemID3 | antidote | 3902 | ZhuYaoWanYi#preInit |
| ItemID10 | signal_disrupter | 3909 | ZhuYaoWanYi#preInit |
| ItemID11 | tracker | 3910 | ZhuYaoWanYi#preInit |
| BlockID3 | explosives (all kinds) | 3883 | ZhuYaoZhaPin#preInit |
| BlockID4 | machines (launcher, radar, emp, cruise, coordinator) | 3884 | ZhuYaoZhaPin#preInit |
| BlockID6 | bJia (UE BlockMulti, id not in brief) | 3886 | ZhuYaoZhaPin#preInit |
| ItemID4 | missile (all kinds) | 3903 | ZhuYaoZhaPin#preInit |
| ItemID5 | missile_module and special missiles | 3904 | ZhuYaoZhaPin#preInit |
| ItemID6 | defuser | 3905 | ZhuYaoZhaPin#preInit |
| ItemID7 | radar_gun | 3906 | ZhuYaoZhaPin#preInit |
| ItemID8 | remote_detonator | 3907 | ZhuYaoZhaPin#preInit |
| ItemID9 | laser_designator | 3908 | ZhuYaoZhaPin#preInit |
| ItemID12 | rocket_launcher | 3911 | ZhuYaoZhaPin#preInit |
| ItemID13 | grenade (all kinds) | 3912 | ZhuYaoZhaPin#preInit |
| ItemID15 | minecart (all kinds), SAME ID as ItemID12 | 3911 | ZhuYaoZhaPin#preInit |
| block Turret | gun_turret, railgun | 3517 | RustBMSentry#preInit |
| block Platform | turret_platform | 3518 | RustBMSentry#preInit |
| block Sentry Multiblock | sentry fake block (internal) | 3519 | RustBMSentry#preInit |
| item Ammunition | bullet_shell, bullet, railgun_bullet, antimatter_bullet | 20949 | RustBMSentry#preInit |
| RecipeHelper toggles | EMP Tower; '<kind> Missile', '<kind> Grenade', '<kind> Minecart' (default true) | true | ZhuYaoZhaPin#load |

### Registry: block ids and metas
Block ids (brief ids). Item meta of a machine is the tile tier and ordinal: tier-TE item meta = tier + 3 * ordinal; plain TE item meta = 6 + ordinal (BJiQi#getJiQiID); the JiQi enum order is FaSheDi 0, FaSheShiMuo 1, FaSheJia 2, LeiDaTai 3, DianCiQi 4, XiaoFaSheQi 5, YinDaoQi 6.

| Id | Java class | Meta | Texture | Shape | GUI | Energy | Java member |
|---|---|---|---|---|---|---|---|
| sulfur_ore | BLiu | 0 | 10 | cube | none | none | BLiu#BLiu |
| glass_pressure_plate | BBuoLiPan | 0 | 0 | plate | none | none | BBuoLiPan#BBuoLiPan |
| glass_button | BEnNiu | 0 | 0 | button | none | none | BEnNiu#BEnNiu |
| camouflage | BYinXing | 0 | 11 | cube | none | none | BYinXing#BYinXing |
| proximity_detector | BYinGanQi | 0 | 7 | cube | not read in this slice | machine, power via TIC2 bridge | BYinGanQi#BYinGanQi |
| spikes | BZha | 0 | 1 | cube | none | none | BZha#BZha |
| poison_spikes | BZha | 1 | 1 | cube | none | none | BZha#BZha |
| flammable_spikes | BZha | 2 | 1 | cube | none | none | BZha#BZha |
| launcher_platform_t1 | BJiQi / TFaSheDi | 0 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_platform_t2 | BJiQi / TFaSheDi | 1 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_platform_t3 | BJiQi / TFaSheDi | 2 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_control_panel_t1 | BJiQi / TFaSheShiMuo | 3 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_control_panel_t2 | BJiQi / TFaSheShiMuo | 4 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_control_panel_t3 | BJiQi / TFaSheShiMuo | 5 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_support_frame_t1 | BJiQi / TFaSheJia | 6 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_support_frame_t2 | BJiQi / TFaSheJia | 7 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| launcher_support_frame_t3 | BJiQi / TFaSheJia | 8 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| radar_station | BJiQi / TLeiDaTai | 9 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| emp_tower | BJiQi / TDianCiQi | 10 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| cruise_launcher | BJiQi / TXiaoFaSheQi | 11 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| missile_coordinator | BJiQi / TYinDaoQi | 12 | not read | not read | not read in this slice | not read (machine slice) | BJiQi#createNewTileEntity |
| condensed_explosives | BZhaDan | 0 | 16 | cube | none | none | BZhaDan#BZhaDan |
| shrapnel_explosives | BZhaDan | 1 | 16 | cube | none | none | BZhaDan#BZhaDan |
| incendiary_explosives | BZhaDan | 2 | 16 | cube | none | none | BZhaDan#BZhaDan |
| chemical_explosives | BZhaDan | 3 | 16 | cube | none | none | BZhaDan#BZhaDan |
| anvil_explosives | BZhaDan | 4 | 16 | cube | none | none | BZhaDan#BZhaDan |
| repulsive_explosives | BZhaDan | 5 | 16 | cube | none | none | BZhaDan#BZhaDan |
| attractive_explosives | BZhaDan | 6 | 16 | cube | none | none | BZhaDan#BZhaDan |
| fragmentation_explosives | BZhaDan | 7 | 16 | cube | none | none | BZhaDan#BZhaDan |
| contagious_explosives | BZhaDan | 8 | 16 | cube | none | none | BZhaDan#BZhaDan |
| sonic_explosives | BZhaDan | 9 | 16 | cube | none | none | BZhaDan#BZhaDan |
| breaching_explosives | BZhaDan | 10 | 16 | cube | none | none | BZhaDan#BZhaDan |
| rejuvenation_explosives | BZhaDan | 11 | 16 | cube | none | none | BZhaDan#BZhaDan |
| thermobaric_explosives | BZhaDan | 12 | 16 | cube | none | none | BZhaDan#BZhaDan |
| nuclear_explosives | BZhaDan | 13 | 16 | cube | none | none | BZhaDan#BZhaDan |
| emp_explosives | BZhaDan | 14 | 16 | cube | none | none | BZhaDan#BZhaDan |
| exothermic_explosives | BZhaDan | 15 | 16 | cube | none | none | BZhaDan#BZhaDan |
| endothermic_explosives | BZhaDan | 16 | 16 | cube | none | none | BZhaDan#BZhaDan |
| anti_gravitational_explosives | BZhaDan | 17 | 16 | cube | none | none | BZhaDan#BZhaDan |
| ender_explosives | BZhaDan | 18 | 16 | cube | none | none | BZhaDan#BZhaDan |
| hypersonic_explosives | BZhaDan | 19 | 16 | cube | none | none | BZhaDan#BZhaDan |
| antimatter_explosives | BZhaDan | 20 | 16 | cube | none | none | BZhaDan#BZhaDan |
| red_matter_explosives | BZhaDan | 21 | 16 | cube | none | none | BZhaDan#BZhaDan |
| gun_turret | BlockTurret | 0 | not read | not read | not read in this slice | not read | RustBMSentry#preInit |
| railgun | BlockTurret | 1 | not read | not read | not read in this slice | not read | RustBMSentry#preInit |
| turret_platform | BlockTurretPlatform | 0 | not read | not read | not read in this slice | not read | RustBMSentry#preInit |

### Registry: item ids and metas
Item ids. Explosive kinds (meta order, brief list): 0 condensed, 1 shrapnel, 2 incendiary, 3 chemical, 4 anvil, 5 repulsive, 6 attractive, 7 fragmentation, 8 contagious, 9 sonic, 10 breaching, 11 rejuvenation, 12 thermobaric, 13 nuclear, 14 emp, 15 exothermic, 16 endothermic, 17 anti_gravitational, 18 ender, 19 hypersonic, 20 antimatter, 21 red_matter.

| Id | Java class | Meta | Texture | Stack | Energy | Java member |
|---|---|---|---|---|---|---|
| sulfur | ZhuYao | 0 | 1 | 64 | none | ZhuYao#init |
| poison_powder | ZhuYao | 0 | 0 | 64 | none | ZhuYao#init |
| antidote | ItYao | 0 | 2 | 32 | none | ItYao#b |
| radar_gun | ItLeiDaQiang | 0 | 3 | 1 | IC2 electric item, max joules not read in this slice | ItLeiDaQiang#ctor |
| remote_detonator | ItYaoKong | 0 | 4 | 1 | IC2 electric item, max joules not read in this slice | ItYaoKong#setSavedCoords |
| defuser | ItJieJa | 0 | 5 | 1 | IC2 electric item, max joules not read | ItJieJa#ctor |
| laser_designator | ItLeiSheZhiBiao | 0 | 6 | 1 | IC2 electric item, max joules not read | ItLeiSheZhiBiao#ctor |
| tracker | ItGenZongQi | 0 | 0 | 1 | 100000 J max, 20 V (getMaxJoules, getVoltage) | ItGenZongQi#onLeftClickEntity |
| signal_disrupter | ItHuoLuanQi | 0 | 7 | 1 | IC2 electric item, max joules not read | ItHuoLuanQi#ctor |
| rocket_launcher | ItFaSheQi | 0 | 0 | 1 | IC2 electric item, max joules not read | ItFaSheQi#ctor |
| bullet_shell | ItemAmmo | 0 | 0 | 64 | none | RustBMSentry#init |
| bullet | ItemAmmo | 1 | 0 | 64 | none | RustBMSentry#init |
| railgun_bullet | ItemAmmo | 2 | 0 | 64 | none | RustBMSentry#init |
| antimatter_bullet | ItemAmmo | 3 | 0 | 64 | none | RustBMSentry#init |
| condensed_missile | ItDaoDan | 0 | 32 | 1 | none | ZhuYaoZhaPin#load |
| shrapnel_missile | ItDaoDan | 1 | 32 | 1 | none | ZhuYaoZhaPin#load |
| incendiary_missile | ItDaoDan | 2 | 32 | 1 | none | ZhuYaoZhaPin#load |
| chemical_missile | ItDaoDan | 3 | 32 | 1 | none | ZhuYaoZhaPin#load |
| anvil_missile | ItDaoDan | 4 | 32 | 1 | none | ZhuYaoZhaPin#load |
| repulsive_missile | ItDaoDan | 5 | 32 | 1 | none | ZhuYaoZhaPin#load |
| attractive_missile | ItDaoDan | 6 | 32 | 1 | none | ZhuYaoZhaPin#load |
| fragmentation_missile | ItDaoDan | 7 | 32 | 1 | none | ZhuYaoZhaPin#load |
| contagious_missile | ItDaoDan | 8 | 32 | 1 | none | ZhuYaoZhaPin#load |
| sonic_missile | ItDaoDan | 9 | 32 | 1 | none | ZhuYaoZhaPin#load |
| breaching_missile | ItDaoDan | 10 | 32 | 1 | none | ZhuYaoZhaPin#load |
| rejuvenation_missile | ItDaoDan | 11 | 32 | 1 | none | ZhuYaoZhaPin#load |
| thermobaric_missile | ItDaoDan | 12 | 32 | 1 | none | ZhuYaoZhaPin#load |
| nuclear_missile | ItDaoDan | 13 | 32 | 1 | none | ZhuYaoZhaPin#load |
| emp_missile | ItDaoDan | 14 | 32 | 1 | none | ZhuYaoZhaPin#load |
| exothermic_missile | ItDaoDan | 15 | 32 | 1 | none | ZhuYaoZhaPin#load |
| endothermic_missile | ItDaoDan | 16 | 32 | 1 | none | ZhuYaoZhaPin#load |
| anti_gravitational_missile | ItDaoDan | 17 | 32 | 1 | none | ZhuYaoZhaPin#load |
| ender_missile | ItDaoDan | 18 | 32 | 1 | none | ZhuYaoZhaPin#load |
| hypersonic_missile | ItDaoDan | 19 | 32 | 1 | none | ZhuYaoZhaPin#load |
| antimatter_missile | ItDaoDan | 20 | 32 | 1 | none | ZhuYaoZhaPin#load |
| red_matter_missile | ItDaoDan | 21 | 32 | 1 | none | ZhuYaoZhaPin#load |
| missile_module | ItTeBieDaoDan | 0 | 32 | 1 | none | ItTeBieDaoDan#d |
| homing_missile | ItTeBieDaoDan | 1 | 32 | 1 | none | ItTeBieDaoDan#d |
| cluster_missile | ItTeBieDaoDan | 2 | 32 | 1 | none | ItTeBieDaoDan#d |
| nuclear_cluster_missile | ItTeBieDaoDan | 3 | 32 | 1 | none | ItTeBieDaoDan#d |
| anti_ballistic_missile | ItTeBieDaoDan | 4 | 32 | 1 | none | ItTeBieDaoDan#d |
| condensed_grenade | ItShouLiuDan | 0 | 64 | 64 | none | ZhuYaoZhaPin#load |
| shrapnel_grenade | ItShouLiuDan | 1 | 64 | 64 | none | ZhuYaoZhaPin#load |
| incendiary_grenade | ItShouLiuDan | 2 | 64 | 64 | none | ZhuYaoZhaPin#load |
| chemical_grenade | ItShouLiuDan | 3 | 64 | 64 | none | ZhuYaoZhaPin#load |
| anvil_grenade | ItShouLiuDan | 4 | 64 | 64 | none | ZhuYaoZhaPin#load |
| repulsive_grenade | ItShouLiuDan | 5 | 64 | 64 | none | ZhuYaoZhaPin#load |
| attractive_grenade | ItShouLiuDan | 6 | 64 | 64 | none | ZhuYaoZhaPin#load |
| condensed_minecart | ItChe | 0 | 135 | 1 | none | ZhuYaoZhaPin#load |
| shrapnel_minecart | ItChe | 1 | 135 | 1 | none | ZhuYaoZhaPin#load |
| incendiary_minecart | ItChe | 2 | 135 | 1 | none | ZhuYaoZhaPin#load |
| chemical_minecart | ItChe | 3 | 135 | 1 | none | ZhuYaoZhaPin#load |
| anvil_minecart | ItChe | 4 | 135 | 1 | none | ZhuYaoZhaPin#load |
| repulsive_minecart | ItChe | 5 | 135 | 1 | none | ZhuYaoZhaPin#load |
| attractive_minecart | ItChe | 6 | 135 | 1 | none | ZhuYaoZhaPin#load |
| fragmentation_minecart | ItChe | 7 | 135 | 1 | none | ZhuYaoZhaPin#load |
| contagious_minecart | ItChe | 8 | 135 | 1 | none | ZhuYaoZhaPin#load |
| sonic_minecart | ItChe | 9 | 135 | 1 | none | ZhuYaoZhaPin#load |
| breaching_minecart | ItChe | 10 | 135 | 1 | none | ZhuYaoZhaPin#load |
| rejuvenation_minecart | ItChe | 11 | 135 | 1 | none | ZhuYaoZhaPin#load |
| thermobaric_minecart | ItChe | 12 | 135 | 1 | none | ZhuYaoZhaPin#load |

### Registry: entity ids
Global entity names and mod ids; tracking range and update frequency as registered in ZhuYaoZhaPin#load (RustBMSentry for turret_seat).

| Brief id | Java class | Mod id | Tracking | Update |
|---|---|---|---|---|
| missile | EDaoDan | 51 | 100 | 1 |
| explosive | EZhaDan | 50 | 50 | 5 |
| blast | EZhaPin | 52 | 100 | 5 |
| grenade | EShouLiuDan | 56 | 50 | 5 |
| explosive_minecart | EChe | 58 | 50 | 4 |
| fragment | ESuiPian | 55 | 40 | 8 |
| flying_block | EFeiBlock | 53 | 50 | 15 |
| light_beam | EGuang | 54 | 80 | 5 |
| turret_seat | EntityFakeMountable | 57 | 50 | 5 |

### Registry: recipes
Every crafting and smelting recipe of the slice, by id. Ingredients: oredict names are written as the Java has them (for the c: tag mapping); "unsure" marks a vanilla constant read from its use. Rows are ordered as the Java runs them; the per-kind loops are unrolled.

| Id | Output | Inputs (shape rows separated by /) | Method | Java |
|---|---|---|---|---|
| rcp-sulfur-smelt | sulfur x4 | sulfur_ore | smelting, 0.8 xp | ZhuYao#init:85 |
| rcp-gunpowder-coal | gunpowder x3 (Item.gunpowder) | ring of dustSulfur, centre coal (Item.coal meta 0) | shaped | ZhuYao#init:86 |
| rcp-gunpowder-charcoal | gunpowder x3 (Item.gunpowder) | ring of dustSulfur, centre charcoal (Item.coal meta 1) | shaped | ZhuYao#init:87 |
| rcp-tnt | TNT x1 (Block.tnt) | ring of Item.gunpowder, centre redstone (Item.redstone) | shaped | ZhuYao#init:88 |
| rcp-poison-powder | poison_powder x3 | Item.spiderEye + Item.rottenFlesh | shapeless | ZhuYao#init:89 |
| rcp-spikes | spikes x6 (meta 0) | CCC/BBB: C Block.cactus, B oredict ingotBronze | shaped | ZhuYaoWanYi#load:65 |
| rcp-spikes-iron | spikes x6 (meta 0) | CCC/BBB: C Block.cactus, B Item.ingotIron | shaped | ZhuYaoWanYi#load:66 |
| rcp-poison-spikes | poison_spikes x1 (meta 1) | 1x2: poison_powder over spikes (meta 0) | shaped | ZhuYaoWanYi#load:67 |
| rcp-flammable-spikes | flammable_spikes x1 (meta 2) | 1x2: dustSulfur over spikes (meta 0) | shaped | ZhuYaoWanYi#load:68 |
| rcp-camouflage | camouflage x12 | WGW/GCG/WGW: W Block.cloth, G Block.glass, C basicCircuit | shaped | ZhuYaoWanYi#load:69 |
| rcp-tracker | tracker x1 |  Z /SBS/SCS: Z Item.compass, C basicCircuit, B battery, S ingotSteel | shaped | ZhuYaoWanYi#load:70-72 |
| rcp-glass-pressure-plate | glass_pressure_plate x1 | 2 Block.glass side by side | shaped | ZhuYaoWanYi#load:73 |
| rcp-glass-button | glass_button x2 | 2 Block.glass stacked | shaped | ZhuYaoWanYi#load:74 |
| rcp-proximity-detector | proximity_detector x1 | SSS/S?S/SSS: S ingotSteel, ? tracker uncharged | shaped | ZhuYaoWanYi#load:75 |
| rcp-signal-disrupter | signal_disrupter x1 | WWW/SCS/SSS: W copperWire, C basicCircuit, S ingotSteel | shaped | ZhuYaoWanYi#load:76 |
| rcp-antidote-x6 | antidote x6 | 3x3 of Item.pumpkinSeeds, 9 items | shaped | ZhuYaoWanYi#load:77 |
| rcp-antidote | antidote x1 | 3x3 of Item.seeds | shaped | ZhuYaoWanYi#load:78 |
| rcp-rocket-launcher | rocket_launcher x1 | SCR/SB_: R radar_gun, C cruise_launcher (meta 11), B Block.stoneButton, S ingotSteel | shaped | ZhuYaoZhaPin#load:185-190 |
| rcp-radar-gun | radar_gun x1 | @#!/ $!/  !: @ Block.glass, ! ingotSteel, # basicCircuit, $ Block.stoneButton | shaped | ZhuYaoZhaPin#load:191-193 |
| rcp-remote-detonator | remote_detonator x1 | ?@@/@#$/@@@: @ ingotSteel, ? Item.redstone, # advancedCircuit, $ Block.stoneButton | shaped | ZhuYaoZhaPin#load:194-196 |
| rcp-laser-designator | laser_designator x1 | !  / ? /  @: @ remote_detonator uncharged, ? eliteCircuit, ! radar_gun uncharged | shaped | ZhuYaoZhaPin#load:197-201 |
| rcp-defuser | defuser x1 | I  / W /  C: C advancedCircuit, W wrench, I copperWire | shaped | ZhuYaoZhaPin#load:202 |
| rcp-launcher-platform-t1 | launcher_platform_t1 (item meta 0) | ! !/!C!/!!!: ! ingotBronze, C basicCircuit | shaped | ZhuYaoZhaPin#load:203 |
| rcp-launcher-platform-t2 | launcher_platform_t2 (item meta 1) | ! !/!C!/!@!: @ t1, ! ingotSteel, C advancedCircuit | shaped | ZhuYaoZhaPin#load:204-206 |
| rcp-launcher-platform-t3 | launcher_platform_t3 (item meta 2) | ! !/!C!/!@!: @ t2, ! plateSteel, C eliteCircuit | shaped | ZhuYaoZhaPin#load:207-209 |
| rcp-control-panel-t1 | launcher_control_panel_t1 (item meta 3) | !!!/!#!/!?!: ! Block.glass, # basicCircuit, ? copperWire | shaped | ZhuYaoZhaPin#load:210 |
| rcp-control-panel-t2 | launcher_control_panel_t2 (item meta 4) | !$!/!#!/!?!: $ t1, ! ingotSteel, # advancedCircuit, ? copperWire | shaped | ZhuYaoZhaPin#load:211-215 |
| rcp-control-panel-t3 | launcher_control_panel_t3 (item meta 5) | !$!/!#!/!?!: $ t2, ! Item.ingotGold, # eliteCircuit, ? copperWire | shaped | ZhuYaoZhaPin#load:216-220 |
| rcp-support-frame-t1 | launcher_support_frame_t1 (item meta 6) | ! !/!!!/! !: ! ingotBronze | shaped | ZhuYaoZhaPin#load:221 |
| rcp-support-frame-t2 | launcher_support_frame_t2 (item meta 7) | ! !/!@!/! !: @ t1, ! ingotSteel | shaped | ZhuYaoZhaPin#load:222 |
| rcp-support-frame-t3 | launcher_support_frame_t3 (item meta 8) | ! !/!@!/! !: @ t2, ! plateSteel | shaped | ZhuYaoZhaPin#load:223 |
| rcp-radar-station | radar_station (item meta 9) | ?@?/ ! /!#!: @ radar_gun uncharged, ! plateSteel, # basicCircuit, ? Item.ingotGold | shaped | ZhuYaoZhaPin#load:224-228 |
| rcp-emp-tower | emp_tower (item meta 10) | ?W?/@!@/?#?: ? plateSteel, ! eliteCircuit, @ batteryBox, # motor, W copperWire; config toggle 'EMP Tower' | shaped | ZhuYaoZhaPin#load:229-236 |
| rcp-cruise-launcher | cruise_launcher (item meta 11) | ?! /@@@: @ plateSteel, ! launcher_platform_t3, ? support_frame_t3 | shaped | ZhuYaoZhaPin#load:237-239 |
| rcp-missile-coordinator | missile_coordinator (item meta 12) | none in the files read (not found) | none | ZhuYaoZhaPin#load |
| rcp-missile-module-fuel | missile_module x1 |  @ /@#@/@?@: @ ingotSteel, # basicCircuit, ? a Fuel container (else Oil, else Item.coal); config-free | shaped | ZhuYaoZhaPin#load:241-262 |
| rcp-tebie-1 | meta 1 special missile (homing_missile, unsure) | !/?/@: @ missile_module, ? bZhaDan meta 0, ! basicCircuit | shaped | ZhuYaoZhaPin#load:268-272 |
| rcp-cluster-missile | cluster_missile x1 (meta 2) |  ! / ? /!@!: @ missile_module, ? ZhaPin qunDan missile, ! condensed missile | shaped | ZhuYaoZhaPin#load:273-280 |
| rcp-nuclear-cluster-missile | nuclear_cluster_missile x1 (meta 3) |  N /NCN: C cluster_missile, N ZhaPin yuanZi item (unsure) | shaped | ZhuYaoZhaPin#load:281-283 |
| rcp-anti-ballistic-missile | meta 4 special missile (anti_ballistic, unsure) |  B / C /BMB: B ingotBronze, C basicCircuit, M missile_module | shaped | ZhuYaoZhaPin#load:284-288 |
| rcp-condensed-missile | condensed_missile x1 | shapeless: missile_module + condensed_explosives meta 0 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-shrapnel-missile | shrapnel_missile x1 | shapeless: missile_module + shrapnel_explosives meta 1 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-incendiary-missile | incendiary_missile x1 | shapeless: missile_module + incendiary_explosives meta 2 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-chemical-missile | chemical_missile x1 | shapeless: missile_module + chemical_explosives meta 3 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-anvil-missile | anvil_missile x1 | shapeless: missile_module + anvil_explosives meta 4 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-repulsive-missile | repulsive_missile x1 | shapeless: missile_module + repulsive_explosives meta 5 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-attractive-missile | attractive_missile x1 | shapeless: missile_module + attractive_explosives meta 6 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-fragmentation-missile | fragmentation_missile x1 | shapeless: missile_module + fragmentation_explosives meta 7 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-contagious-missile | contagious_missile x1 | shapeless: missile_module + contagious_explosives meta 8 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-sonic-missile | sonic_missile x1 | shapeless: missile_module + sonic_explosives meta 9 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-breaching-missile | breaching_missile x1 | shapeless: missile_module + breaching_explosives meta 10 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-rejuvenation-missile | rejuvenation_missile x1 | shapeless: missile_module + rejuvenation_explosives meta 11 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-thermobaric-missile | thermobaric_missile x1 | shapeless: missile_module + thermobaric_explosives meta 12 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-nuclear-missile | nuclear_missile x1 | shapeless: missile_module + nuclear_explosives meta 13 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-emp-missile | emp_missile x1 | shapeless: missile_module + emp_explosives meta 14 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-exothermic-missile | exothermic_missile x1 | shapeless: missile_module + exothermic_explosives meta 15 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-endothermic-missile | endothermic_missile x1 | shapeless: missile_module + endothermic_explosives meta 16 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-anti-gravitational-missile | anti_gravitational_missile x1 | shapeless: missile_module + anti_gravitational_explosives meta 17 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-ender-missile | ender_missile x1 | shapeless: missile_module + ender_explosives meta 18 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-hypersonic-missile | hypersonic_missile x1 | shapeless: missile_module + hypersonic_explosives meta 19 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-antimatter-missile | antimatter_missile x1 | shapeless: missile_module + antimatter_explosives meta 20 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-red-matter-missile | red_matter_missile x1 | shapeless: missile_module + red_matter_explosives meta 21 | shapeless | ZhuYaoZhaPin#load:290-296 |
| rcp-condensed-grenade | condensed_grenade x1 | ?/@: @ condensed_explosives meta 0, ? Item.silk | shaped | ZhuYaoZhaPin#load:297-304 |
| rcp-shrapnel-grenade | shrapnel_grenade x1 | ?/@: @ shrapnel_explosives meta 1, ? Item.silk | shaped | ZhuYaoZhaPin#load:297-304 |
| rcp-incendiary-grenade | incendiary_grenade x1 | ?/@: @ incendiary_explosives meta 2, ? Item.silk | shaped | ZhuYaoZhaPin#load:297-304 |
| rcp-chemical-grenade | chemical_grenade x1 | ?/@: @ chemical_explosives meta 3, ? Item.silk | shaped | ZhuYaoZhaPin#load:297-304 |
| rcp-anvil-grenade | anvil_grenade x1 | ?/@: @ anvil_explosives meta 4, ? Item.silk | shaped | ZhuYaoZhaPin#load:297-304 |
| rcp-repulsive-grenade | repulsive_grenade x1 | ?/@: @ repulsive_explosives meta 5, ? Item.silk | shaped | ZhuYaoZhaPin#load:297-304 |
| rcp-attractive-grenade | attractive_grenade x1 | ?/@: @ attractive_explosives meta 6, ? Item.silk | shaped | ZhuYaoZhaPin#load:297-304 |
| rcp-condensed-minecart | condensed_minecart x1 | ?/@: ? condensed_explosives meta 0, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-shrapnel-minecart | shrapnel_minecart x1 | ?/@: ? shrapnel_explosives meta 1, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-incendiary-minecart | incendiary_minecart x1 | ?/@: ? incendiary_explosives meta 2, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-chemical-minecart | chemical_minecart x1 | ?/@: ? chemical_explosives meta 3, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-anvil-minecart | anvil_minecart x1 | ?/@: ? anvil_explosives meta 4, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-repulsive-minecart | repulsive_minecart x1 | ?/@: ? repulsive_explosives meta 5, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-attractive-minecart | attractive_minecart x1 | ?/@: ? attractive_explosives meta 6, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-fragmentation-minecart | fragmentation_minecart x1 | ?/@: ? fragmentation_explosives meta 7, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-contagious-minecart | contagious_minecart x1 | ?/@: ? contagious_explosives meta 8, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-sonic-minecart | sonic_minecart x1 | ?/@: ? sonic_explosives meta 9, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-breaching-minecart | breaching_minecart x1 | ?/@: ? breaching_explosives meta 10, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-rejuvenation-minecart | rejuvenation_minecart x1 | ?/@: ? rejuvenation_explosives meta 11, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-thermobaric-minecart | thermobaric_minecart x1 | ?/@: ? thermobaric_explosives meta 12, @ Item.minecartEmpty | shaped | ZhuYaoZhaPin#load:307-312 |
| rcp-bullet-shell | bullet_shell x16 (ammo meta 0) | T/T: T oredict ingotTin | shaped | RustBMSentry#init:99 |
| rcp-bullet | bullet x16 (ammo meta 1) | SBS/SGS/SSS: S bullet_shell, B Item.ingotIron, G Item.gunpowder | shaped | RustBMSentry#init:100 |
| rcp-railgun-bullet | railgun_bullet x2 (ammo meta 2) | D/B/B: D Item.diamond, B bullet | shaped | RustBMSentry#init:101 |
| rcp-antimatter-bullet | antimatter_bullet x1 (ammo meta 3) | A/B: A oredict antimatterGram, B railgun_bullet | shaped | RustBMSentry#init:102 |
| rcp-turret-platform | turret_platform x1 | SPS/CBC/SAS: P Block.pistonBase, A battery, S plateSteel, C Block.chest, B basicCircuit | shaped | RustBMSentry#init:103-105 |
| rcp-gun-turret | gun_turret x1 (meta 0) | SSS/CS_: C basicCircuit, S ingotSteel | shaped | RustBMSentry#init:106 |
| rcp-railgun-turret | railgun x1 (turret meta 1) | DDD/CS_/GS_: D Item.diamond, S plateSteel, C eliteCircuit, G gun_turret | shaped | RustBMSentry#init:107-111 |

### Registry: sulfur ore generation
GenLiu (the sulfur ore, oreSulfur): stack bLiu meta 0, replace 0, min level 0, max level 40 (y below 40), 25 tries per chunk (amountPerChunk), 15 steps per try (amountPerBranch), harvest pickaxe level 1. Per column and y in range: generates only when nearLava: a horizontal neighbour (sides 2 to 5) is lava (Block.lavaStill or Block.lavaMoving), or the column straight down through up to 4 air blocks has lava. placeOre then loops 15 times, placing sulfur at the start (x,y,z) when the block there is replaceable, and moves a random direction it never reads (quirk, see Quirks). The enable toggle is OreGenBase.enable(RustBM.CONFIGURATION); its key is not in these files.

### Registry: creative tab
RustBMTab (RustBMTab.INSTANCE, label "RustBM"). Its icon is RustBMTab.itemStack, set by the last preInit that runs: ZhuYaoWanYi to proximity_detector, then ZhuYaoZhaPin to explosives meta 0 (condensed), then RustBMSentry to gun_turret. The order of the three preInit calls is in the main RustBM class (not read in this slice). With no icon set, the getIconItemStack fallback is Block.tnt. Every block and item is added with the tab set. BJiQi lists 13 machine metas (JiQi count + 6) in its creative list, and RustBMBlock.addCreativeItems lists maxMetadata metas.

### Registry: sounds
ShengYin: 18 files under rustbm/, loaded on SoundLoadEvent (addSound "rustbm/<file>"): airstrike, hypersonic, missilelaunch, emp, sonicwave, machinehum, alarm, explosion1, explosionfire, gasleak, beamcharging, powerdown, targetlocked, redmatter, railgun, antigravity, antimatter, laser (.ogg). A missing file is printed as Invalid sound file.

### Registry: commands
/icbm (MingLing, name rustbm, op level 2): "/icbm lag <radius>". Radius must be 1 to 9999. It removes every EFeiBlock (set back to a block) and EZhaPin (kill) within radius of the sender; the success message is "Removed all RustBM lag sources within <radius> radius.". Any error is swallowed and the usage line is thrown instead. Sentry commands registered in RustBMSentry#init: CommandAccess, CommandUser, CommandDestroy, CommandHelp, CommandGet (their classes are in the sentry slice; not read here).

### Registry: damage sources and poison
This slice registers no damage source of its own; the outline hits only bundled libraries. ZhuYaoZhaPin#load registers the poison effects: PoisonRadiation.register() (bundled atomicscience, source "radiation": "%1$s died from radiation."), PDaDu, PChuanRanDu and PDongShang (explosion slice). The poison types of Du: DU_DU "Chemical" (not contagious) and DU_CHUAN_RAN "Contagious" (contagious). The electrocution damage source belongs to the bundled UE library (UEDamageSource). Their damage code is in the explosion and missile slices.

### Registry: IC2 energy bridge
Units: 1 joule converts to EU with the Java's ratio, UniversalElectricity.TO_IC2_RATIO (EU per joule) and IC2_RATIO (joules per EU). UniversalElectricity: IC2_RATIO = 40.0 J per EU, TO_IC2_RATIO = 1/40.
- TIC2Runnable (a machine that runs on demand): demandsEnergy = ceil(request watts x TO_IC2_RATIO); injectEnergy converts EU to joules, passes the charge to onReceive with voltage getVoltage(), and returns the rejects as EU; getMaxSafeInput 2048; acceptsEnergyFrom checks the consuming sides (all sides when none set); isAddedToEnergyNet is ticks > 0.
- TIC2Storable (a store): demandsEnergy = request watts x TO_IC2_RATIO (no ceil, unlike the runnable); getStored = joules x TO_IC2_RATIO; setStored and addEnergy use IC2_RATIO; getCapacity = max joules x TO_IC2_RATIO; getOutput = max safe input; not teleporter compatible.
- ItIC2ElectricItem (the base of electric items): getMaxCharge = max joules x TO_IC2_RATIO; getTransferLimit = max joules x 0.005 x TO_IC2_RATIO; charge clamps to max joules minus stored and to the transfer limit unless ignored; discharge takes at most stored joules (see Quirks); canUse false; no tooltip for charge.
- ItGenZongQi (tracker): 100000 J max, 20 V; while tracking drains 0.05 J per tick.

### Registry: texture indexes
Texture index = the second constructor argument where the Java passes one (the sprite sheet cell); the sheet is blocks.png, items.png or tracker.png (or the sentry sheet).
- Blocks: sulfur_ore 10 (BLiu super argument); glass_pressure_plate 0; glass_button 0; camouflage 11; proximity_detector 7; spikes, poison_spikes and flammable_spikes 1 (base; the meta offset is not read); explosives base 16 (BZhaDan argument, meta offset not read); the BJiQi machines and the sentry blocks: no texture argument, texture not read.
- Items: sulfur 1; poison_powder 0; antidote 2; radar_gun 3; remote_detonator 4; defuser 5; laser_designator 6; signal_disrupter 7; tracker 0; rocket_launcher no call (default, unsure); missiles and missile_module and special missiles base 32; grenades base 64 (stack 64); minecarts base 135 (stack 1); sentry ammo base 0.
- Settled: camouflage is cell 11 on every side; proximity detector 7 bottom, 8 top, 9 sides; ItChe sets no texture file, so its cell 135 is
  VANILLA items.png: every explosive minecart item looks like the plain minecart (minecraft:item/minecart). Missile items and the rocket
  launcher are drawn as their 3D models (RItDaoDan, RItFaSheQi). The turret platform and turrets use rustbm/sentry/textures. Cells are 32 px.
- Sheet of each: blocks.png for RustBMBlock and the glass blocks; items.png for the items.

### Registry: quirks kept and fixed
Kept (other quirks): ZhuYaoZhaPin and ZhuYaoZhaPin#load register antidote-style ids consistently; the rest listed here.
- Kept: ItemID 3911 is given to both rocket_launcher (ItemID12) and minecart (ItemID15). Forge would reject the second; the port uses unique ids and keeps the names.
- Kept: GenLiu placeOre checks and places at the start (x,y,z) every loop, so each try places one sulfur ore and the random walk is never used.
- Kept: GenLiu's 10-argument constructor passes replaceID into the minGenerateLevel slot; every value used here is 0, so the result is the same.
- Kept: TIC2Runnable.injectEnergy tests the buffer but computes rejects from the request watts. TIC2Storable tests max joules but computes from request watts.
- Kept: ItIC2ElectricItem.discharge overrides the requested amount with min(stored, transfer limit) when the transfer limit is not ignored.
- Kept: missile_coordinator has no recipe in the files read.
- Kept: the Java field names mislead: ItFaSheQi is named "launcher" (rocket_launcher) and ItHuoLuanQi is named "signalDisrupter" (signal_disrupter); the brief ids are used.
- Not ported: UpdateNotifier checks calclavia.com on init (network call, dropped with a note).
- Fixed: none (no crash or dupe was confirmed in these files beyond the duplicate ID above, which is kept as a conflict to resolve at port).

### Registry: unread and open
- Not read: TickHandler (explosion slice), ZhaPin.list and the kind classes, DaoDan.list, the GUI classes, BlockMachine, the sentry commands, the main RustBM preInit order, RecipeHelper, OreGenBase.
- bJia (BlockMulti, id 3886) is the UE multiblock block: no brief id. Open: launcher multiblock hitbox id.
- s_mine is not in the registry classes (in the other slices).
- Open: the kind order of the brief is assumed to be ZhaPin.list's order; the special missiles meta 1 and 4 are unsure (homing vs anti-ballistic).
