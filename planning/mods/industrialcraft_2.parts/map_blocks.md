# IC2 blocks: family map

Source: assets/decompiled/IC2 (IC2 1.115.231-lf, Minecraft 1.4.7). Names: ic2/core/init/Localization.java (no IC2.lang in the jar). 77 blocks.

### Ores
- BlockTex (copper sprite 32, tin 33, uranium 34), IC2.java:453-463; no TileEntity.
- Hardness 3/3/4, resistance 5/5/6; tool and tick rate not read.

### Rubber tree
- BlockRubWood, BlockRubLeaves, BlockRubSapling (sprite 38), BlockResin (sprite 43), IC2.java:468-473; no meta.
- Hardness and tool not read; resin sheet and rubber leaves names unconfirmed.

### Rubber sheet
- BlockRubberSheet sprite 40, IC2.java:474; no meta; also the rubber trampoline (same block).
- Hardness 0.8, resistance 2.0, bounding box 0.125 high; no TileEntity.

### Reinforced alloy blocks and fence
- BlockTex (reinforced stone, sprite 12), BlockTexGlass (reinforced glass, sprite 13), BlockIC2Door (reinforced door), BlockPoleFence (iron fence, sprite 1); IC2.java:475-483.
- Stone hardness 80 resistance 150; glass 5/150; door 50/150.

### Construction foam
- BlockFoam sprite 37 (IC2.java:486) and BlockWall sprite 96 (IC2.java:487); no meta, no TileEntity.
- Foam hardness 0.01, resistance 10, decays in 500 ticks (r_); wall hardness 3, resistance 30.

### Scaffolds
- BlockScaffold, wooden (sprite agi.d) and iron (IC2.java:488-489); no meta, no TileEntity.
- Materials only; hardness and tick rate not read.

### Metal blocks
- BlockMetal meta 0 copper, 1 tin, 2 bronze, 3 uranium (IC2.java:490; BlockMetal.java:10-20); no TileEntity.
- Hardness 4, material amq.i; copper and tin entries carry the vanilla / RedPower notes.

### Cables
- BlockCable, meta 0-12 (BlockCable.java:20-38): 0 insulated copper, 1 copper, 2 gold, 3 insulated gold, 4 2xIns gold, 5 HV, 6 insulated HV, 7 2xIns HV, 8 4xIns HV, 9 glass fibre, 10 ultra-low-current, 11 EU-detector, 12 EU-splitter.
- Hardness 0.2; TileEntityCable for 0-10, TileEntityCableDetector (11), TileEntityCableSplitter (12) (BlockCable.java:292-298).

### Generators
- BlockGenerator meta 0-5 (BlockGenerator.java:23-35): generator, geothermal, water mill, solar, wind, nuclear reactor.
- Hardness 3; TileEntityGenerator, TileEntityGeoGenerator, TileEntityWaterGenerator, TileEntitySolarGenerator, TileEntityWindGenerator, TileEntityNuclearReactorElectric (BlockGenerator.java:61-82).

### Electric storage and transformers
- BlockElectric meta 0-5 (BlockElectric.java:16-28): BatBox, MFE, MFSU, LV, MV, HV transformer.
- Hardness 1.5; TileEntityElectricBatBox, MFE, MFSU, TransformerLV/MV/HV (BlockElectric.java:86-103).

### Machine block
- BlockMachine meta 0-15 (BlockMachine.java:28-50): machine (0), iron furnace 1, electric furnace 2, macerator 3, extractor 4, compressor 5, canning machine 6, miner 7, pump 8, magnetizer 9, electrolyzer 10, recycler 11, advanced machine block 12, induction furnace 13, mass fabricator 14, terraformer 15.
- Hardness 2; meta 0 and 12 have no TileEntity case (default TileEntityBlock); others TileEntity* per meta (BlockMachine.java:92-126).

### Teleporter, Tesla coil, Crop-Matron
- BlockMachine2 meta 0-2 (BlockMachine2.java:17-26): teleporter, tesla coil, crop-matron.
- Hardness 2; TileEntityTeleporter, TileEntityTesla, TileEntityCropmatron (BlockMachine2.java:50-61).

### Personal blocks
- BlockPersonal meta 0-2 (BlockPersonal.java:17-28): personal safe, trade-o-mat, energy-o-mat.
- Resistance 6000000 (blast-proof); TileEntityPersonalChest, TileEntityTradeOMat, TileEntityEnergyOMat (BlockPersonal.java:65-80).

### Luminator
- BlockLuminator, dark and lit one block (IC2.java:497-499); hardness 0.3, resistance 0.5; lit variant light 1.0.
- No TileEntity seen (createTileEntity not read).

### Crop
- BlockCrop meta 0 (BlockCrop.java:11-24), hardness 0.8, resistance 0.2; TileEntityCrop.
- Crop-sticks and crop variants inside TileEntityCrop not read.

### Barrel
- BlockBarrel sprite 44 (BlockBarrel.java:11-17), hardness 1.0; TileEntityBarrel.
- Display name unconfirmed (no lang entry).

### Explosives
- BlockITNT (industrial TNT, isITNT true; nuke, false) and BlockDynamite (dynamite sprite 57; dynamite-o-mote sprite 56), IC2.java:504-511.
- Hardness 0; no TileEntity (explosion entities only).

### Mining pipe
- BlockMiningPipe sprite 35 and BlockMiningTip sprite 36 (IC2.java:501-502); no meta, no TileEntity seen.
- Both display "Mining Pipe" in Localization.java:60-61.

### Reactor chamber
- BlockReactorChamber sprite 67 (BlockReactorChamber.java:17-25), hardness 2; TileEntityReactorChamberElectric (via tileEntityReactorChamberClass).
- Multiblock helper reads TileEntityNuclearReactor.
