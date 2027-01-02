# Mystcraft: entities part

Five entities from `com/xcompwiz/mystcraft/entity` (1.4.7 build 0.10.1.00), each with its renderer or none, plus one client particle that is not an entity.

### Linkbook entity (linkbook_entity)
Class `EntityLinkbook`. Spawned at the holder's feet when a linking book travels without following (`dropItemOnLink`). Holds the book item in its inventory and shows the book's age or link name. Health is the book's health (`getBookHealth`, max `getBookMaxHealth`): fire damage doubles, void damage is ignored, and at 0 health it drops the book. Renderer: the book's item sprite. Decay timer removes it when unused.

### Meteor (meteor)
Class `EntityMeteor`. Flies along its velocity with smoke and bubbles in water, and breaks blocks in its box on contact. After four ticks in the ground it explodes: one centre blast (power 5), three stacked blasts below and beside (power 10, 20, 10; the side blasts are flaming), each with break-blocks effect and, for the first and lower ones, an ore pass after (`addOresAfterExplosion`). Posts a meteor event on impact and on each explosion. A hazard: crater and fire.

### Falling block (falling_block)
Class `EntityFallingBlock`, renderer `RenderFallingBlock`. Carries a block id, metadata and optional tile entity data. Falls with gravity; on landing it places the block at the landing cell and copies its tile data (x, y, z updated), or drops the block as an item when the cell cannot take it. On its first tick it cascades: a neighbouring block of the cascade type above it drops too (`drop`), so a column falls as one. Removes itself below y -10. Sends spawn data to clients.

### Lightning bolt (lightning_bolt)
Class `EntityLightningBoltAdv`, renderer `RenderLightningBoltAdv`, packet `MPacketSpawnLightningBolt` (packet id 101, the sync packet; other pass). Spawned with a colour (default 0.45, 0.45, 0.5). Plays thunder and explosion sounds. During a thunderstorm (storm level 2 or more with sky access) it sets fire at its strike cell and around it, and it lives for 1-3 flashes. Entities within 3 blocks of the strike are struck (`a(null)`).

### Dummy (dummy)
Class `EntityDummy`, placeholder with a position, yaw and pitch and no persisted data. It removes itself on its first tick. Used by the mod to hold a fixed place; invisible.

### Link particle (not an entity, client only)
Class `EntityFXLink` (client entity-fx): a short particle that drifts along the link motion, scaled per spawn. Client effect, no server state; covered in the display pass, not here.

## Decisions
- The dummy is invisible and never saved.
- The meteor keeps its crater and ore veins (dense ores stay as the original, classic-bug-policy 16); its fire is kept.
- Lightning fire follows the original storm rule, not a server option.
