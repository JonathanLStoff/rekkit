# Mystcraft: items part

Eight item kinds, all from `com/xcompwiz/mystcraft/item` (1.4.7 build 0.10.1.00). Icons are on the items sheet `myst/items.png` (16 wide) unless noted.

### Age Book (agebook)
Class `ItemAgebook`, extends `ItemLinking`. Sprite 0,0 (index 0). Max stack 1, durability 10 (inherited from linking books). On first update in a world it binds a new age dimension (`bindToNewDim`) and stores its id; if the bound age is missing it rebinds. Crafted from a blank link item plus three pages (`createItemstack`). Right-click opens the link GUI (container 4). Using it travels the holder when the link is permitted; a following book does not drop its link entity.

### Linkbook (linkbook)
Class `ItemLinkbook`, extends `ItemLinking`. Sprite 1,0 (index 1). Max stack 1, durability 10. On first update without link data it records the link position of the entity holding it (`initialize`). Right-click opens the link GUI; travelling drops a linking entity unless the book is following.

### Notebook (notebook)
Class `ItemNotebook`. Sprite 2,0 (index 2). Max stack 1. Right-click refreshes its page list and opens notebook GUI 6. Stores pages as an inventory; `initialize` converts old tag data into page items. Tooltip lists its pages.

### Page (page)
Class `ItemPage`. Sprite 4,0 (index 4). Max stack 16, has subtypes. Holds one symbol set; a blank page gets a default page on update. `remapItemstack`: zero symbols makes the stack empty, more than one turns it into a notebook holding each symbol as a page.

### Writing Desk item (writing_desk_item)
Class `ItemWritingDesk`. Sprite 3,0 (index 3). Max stack 64 (default). Right-click on the top face places two `BlockWritingDesk` halves along the player's facing; both spots must be replaceable and have a solid block under them. Facing comes from the player's yaw (north, east, south, west). Uses one item. Clicks on side or bottom faces do nothing. Renders with the lectern item renderer.

### Ink Vial (vial)
Class `ItemInkVial`. Sprite index 32. Max stack 16. No right-click effect. Its renderer (`ItemRendererVial`) draws a glass vial with a mini stack count and a liquid level from the stored liquid stack.

### Liquid Ink (liquid)
Class `ItemLiquid`. Sprite index 15. Max stack 64 (default). Tint by pass: meta 0 is dark grey (0x666666), any other meta is white (0xFFFFFF). Used as the fluid in the ink vial renderer.

### Decay Block item (decay_block)
Class `ItemDecayBlock`, a block item for the decay block. Uses the block's texture (meta 2 of its block), not the items sheet. Max stack 64, no durability. Display name is the decay block's name plus the handler identifier for its meta (`unknown` when none matches). Placement is the block's own (blocks part).

## Shared behaviour
Linking books (`agebook`, `linkbook`) and the notebook share the update rule: on the server side, `validate`/`initialize` run once per stack when it has no data. Stack sizes and durability come from the constructors: `d(n)` max stack, `e(n)` max damage, `c(n)` icon index, `b(x,y)` sheet position (index = y*16+x).
