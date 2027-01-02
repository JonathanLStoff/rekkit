# Mystcraft: blocks part

Source: assets/decompiled/mystcraft-uni-1.4.7-0.10.1.00, the block package. Thirteen block classes read through their registration, activation, placement, break, tick and contact methods.

### writing_desk (BlockWritingDesk)
Two-half desk along its facing (foot metadata bit 8). Right-click opens GUI 0 from either half. Breaking the head drops the desk item and stored items; the foot drops nothing. Breaking one half removes the other. Hardness 2.5.

### bookbinder (BlockBookBinder)
Full cube, sprites from terrain indices 16 top, 17 side, 18 bottom. Right-click opens GUI 5. Drops stored items. Hardness 2.0, resistance 2.0.

### linkmodder (BlockLinkModifier)
Full cube, top 252, bottom 255, east and west 253, north and south 254. Right-click opens GUI 2. Drops stored items. Hardness 2.0, resistance 2.0.

### lectern (BlockLectern)
Holds one book. Faces the placer in four steps. Empty hand with a valid book inserts one copy; sneaking with an empty hand takes it back; otherwise GUI 1. Breaking drops the book. Hardness 2.0.

### bookstand (BlockBookstand)
Holds one linking book, drawn as three boxes. Faces the placer in eight steps. Inserts a linking book from an empty hand; sneak takes it back; otherwise GUI 1. Breaking drops the book. Hardness 2.0.

### receptacle (BlockBookReceptacle)
Attaches to one face (metadata 1 to 5); the face is valid only with a crystal on the neighbour on that side. Plate 6/16 thick on that face. A redstone pulse fires its linked book. Hardness 1.0. Click (read from its activation method, the block class is a container block): with no book stored, a linking book held in the main hand is moved into the receptacle (server side only, one book from the hand), and the click is consumed; with no book stored and another item held, the click does nothing. With a book stored, a click with an empty hand returns the book to the hand and clears the receptacle; the click is consumed either way.

### crystal (BlockCrystal)
Breaks itself when no receptacle next to it holds a book. Drops itself. Hardness 1.0. Blast resistance 0.5 (the second constant in its registration, read as the resistance setter; the setter's name is inferred, not confirmed).

### linkportal (BlockLinkPortal)
No collision box; visible box grows toward neighbouring portal blocks. Walking in sends the entity through the receptacle's book, keeping momentum, no platform. Removes itself when the frame tension is lost or no book is linked. Colour from the book, default 0x3333FF. Unbreakable. Drops nothing.

### starfissure (BlockStarFissure)
No box, no drop. An entity entering it travels through a link with the fissure sound, keeping its yaw.

### unstable (BlockDecay)
Behaviour per metadata through a decay handler. Tick rate 100. Unknown metadata falls back to the black handler. Drops nothing; pick-block gives the decay item with the block's metadata. Every face uses the handler's single texture (side ignored). Light comes from a per-block light table (value not read here). A block with no age data (not a Mystcraft dimension) is removed on its first tick. Instability is read per dimension, and the handlers do nothing unless the age has instability on and the global option is on.

Handlers (metadata; texture index; hardness and blast resistance; spread rule):
- **Black** (0; 32; default hardness 0.5, blast 2.5). Each tick: 1 in 50 it decays (the four horizontal neighbours turn to decay, the block below is removed, and a falling decay block is dropped); otherwise 1 in 10 it corrupts the four horizontal neighbours into decay. Its add-hook drops an unsupported decay block below it, or above it (the above case checks the metadata of the block below; kept as written, see the quirk note).
- **Red** (1; 33; hardness 1.0, blast 10.0). Each tick spreads to the six neighbours: a neighbour that is not red decay becomes red decay with chance 1 in the difficulty, where difficulty is the neighbour's blast resistance clamped to 1 to 1000 (20 for air).
- **Blue** (3; 35; hardness 5.0, blast 2.0). Same spread, meta 3; difficulty is twice the neighbour's hardness clamped to 1 to 1000 (20 for air).
- **Purple** (4; 36; hardness 0.5, blast 100.0). Same spread, meta 4; difficulty: 8 for air, 5 for decay, 3 for a solid-material block, else (hardness x 2 + blast resistance) clamped, floored at 1, times 10.
- **White** (6; 38; hardness 50.0, blast 100.0). Same spread, meta 6; difficulty 50 for air, 1 otherwise. Touching it gives the entity a potion effect at level 1 (the effect id is not resolved in this pass).
- **Yellow** (5) is not registered; it falls back to black.

Quirk: in the black add-hook's drop-above case the metadata is read from the block below. Decided: keep it as written (behaviour, not a crash).

### lavaflow and lavastill (BlockMystLavaMoving, BlockMystLavaStill)
Lava that emits light 255. Flowing lava turns into basalt with a 1 in 200 chance per random tick. Still lava has no extra behaviour. Drop nothing.

### volcanocontroller (BlockVolcanoController)
Light 255. Each random tick calls its tile entity's pipe update and effects. Hardness 1.0. Tile entity (`TileEntityVolcanoController`, read in full): it saves one integer, the pipe top (NBT name `PipeTop`), and has a private pipe-top walk that moves the pipe top up through the controller and two lava block ids, then back down to the last matching block. Nothing calls that walk, and both the pipe update and the effects methods have empty bodies in this build. So the controller does nothing in play beyond saving the integer. Decided: port the controller as a block with the saved pipe-top integer and empty update and effect hooks (the shape stays, with no volcano behaviour from this block); the volcano effect itself is in the other part.

Open problems (decided, see the tickets): decay handlers and their spread, the volcano tile entity, the linking code, and the receptacle's click method are other parts or not read here.
