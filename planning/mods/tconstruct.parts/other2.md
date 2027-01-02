# tconstruct: other2 (tool actions, break and hit rules, modifier base, crafting library, rest of the library)

Source: TConstruct 1.7.10 build 991 (1.8.8 line), decompiled to assets/decompiled/TConstruct-1.7.10-1.8.8.build991. Part list: 97 files (tool classes, library tools and crafting, events, mechworks landmine). Read as code in this pass: the harvest base (break area, extra-block breaking, dig speed, stonebound term, right-click block placement), the lumber axe felling, the scythe area break, the frying pan, rapier and longsword actions, the attack-damage path, the modifier-apply path, the part lookup, the tool station lookup, the casting lookup and the detailing lookup. Outline only (behaviour from member lists, not read in full): every other file in the list. The items part already covers the shared durability, repair and modifier numbers; this part refers to it and does not repeat them. The tables of tools and modifiers are in the other3 part; the smeltery data is in other4.

Not in this part's list, so not read here: the battle sign, broadsword, hatchet, pickaxe and shovel tools; the excavator's repair cost value; the mattock's hoe and crafting-gate bodies; the cleaver's, dagger's and scythe's hit bodies; the material lists of each tool. These are open gaps at the end.

## Shared harvest rules

### Dig speed
- A broken tool digs at 0.1. A tool that cannot harvest the block (the block's harvest level is above the tool's) also digs at 0.1.
- Otherwise the speed is the sum of the mining speed of every full part (head plus each extra speed part), divided by 100 times the number of those parts, times the tool's own speed modifier (1.0 default), plus the stonebound term below.
- A block the tool is not effective on uses the normal dig speed of the game.

### Stonebound term (the only such term in the code)
- Value = 2 × the Shoddy value × ln(current damage / 72 + 1). 72 is the default; a tool class can change it (the base class keeps 72).
- It is added to dig speed (more speed as the tool wears, scaled by Shoddy). It is subtracted from the attack damage of a hit (see Attack). A negative Shoddy turns both effects around: the tool hits harder and digs slower as it wears.
- The energy-powered dig speed path adds the same term, then multiplies the result by 6; the energy use per block is that speed times 2.8.
- The word "jagged" does not occur in the decompiled code. Decision: jagged is an alias of the stonebound term with a negative Shoddy; no separate trait.

### Break area (AOE tools)
- A tool has a breaking radius and a breaking depth. The struck block is the centre; the flat face of the area is the plane of the side that was hit (a top or bottom hit makes the depth vertical; a side hit makes the depth horizontal, along the hit direction).
- Hammer and excavator: radius 1, depth 0, so a 3 by 3 flat square on the hit face. Base damage 2 for both.
- Lumber axe: radius 1, depth 1 in its base; its own felling rule overrides the area (see below).
- Each other block in the area is broken only if: the tool can harvest it, the struck block's hardness divided by the other block's is not above 10 (a far harder neighbour is left alone), and the break is not cancelled by an event or a modifier.
- Creative players break extra blocks without drops. In survival the block's drops and experience are given as normal.
- With no face hit by the ray, the tool breaks only the struck block.
- Durability: the struck block takes the after-break handler (durability per block, see the items part). The extra-block routine does not call that handler itself. Decision: extra blocks cost no durability; the tool loses durability only for the struck block. Check against the behaviour in the harness.

### Right-click on a harvest tool (block placement)
- If the next hotbar slot (slot 8 when the tool is in slot 0) holds a block item, the tool uses that block on the clicked face, as if the player had clicked with it. It is refused if the new block would be solid inside the player's box.
- The item in that slot is used once; its count drops by 1 unless creative (creative restores the count and damage). An empty slot is cleared.
- Dev-null item: the same route, with the slot temporarily selected.
- Otherwise a right-click on a tool does nothing here; the tool's own right-click (below) overrides.

### Attack (weapon base)
- Damage = the tool's Attack tag + the base damage of the tool; plus the early modifier damage; +3 << level if the attacker has strength; −2 << level if the attacker has weakness.
- Then minus the stonebound term; the result is at least 1.
- If the attacker is sprinting and the tool has a lunge multiplier above 1, damage is multiplied by that multiplier (longsword: 1.5).
- Then the later modifier damage is added (fiery, smite, anti-spider; numbers in the items part).
- The weapon damage modifier (cleaver 1.4, scythe 0.75, rapier 0.8) multiplies the part's attack before this path.
- Knockback is computed in its own path: the tool's knockback plus modifiers, and sprinting.

## Tool actions (read as code)

### Hammer (tool_hammer)
- Base damage 2. Breaks the 3 by 3 face (see Break area). Traits: harvest. Right-click: the shared block placement rule.

### Excavator (tool_excavator)
- Base damage 2, the same 3 by 3 break area as the hammer. Its repair cost and durability values are overridden (values not read). Right-click: shared rule.

### Lumber axe (tool_lumber_axe)
- Base damage 0. Felling applies when the struck block is wood (wood material or the wood check) and the player is not sneaking. Any other block takes the normal harvest.
- A tree is detected when the trunk of the same block goes up in a straight column (up to 49 blocks above the struck block) and the 3 by 3 by 3 cube at the top of the column holds more than 3 leaf blocks. A column of 50 or more is not felled.
- Felling flood-fills the same block type with the same type number (the meta value taken modulo 4) through the 3 by 3 layer above each felled block, and through the cube around the start point. A block counts as part of the tree when 9·dx² + dy² + 9·dz² is below 2500: about 16 blocks sideways and 50 up or down.
- Each felled block needs the tool's harvest level to be at least the block's level and its hardness not below 0. Before each block the active modifiers may cancel it (a cancelled block is searched but not broken).
- Each felled block: its drops and experience (not in creative), the after-break handler (durability per block), then it is removed. A long tree costs durability per block felled, so it can break the axe.
- Right-click: shared rule.

### Mattock (tool_mattock)
- Base damage 3. Dual harvest: a primary harvest type from its main material list and a secondary one from a second list; it digs with whichever suits the block.
- Right-click on a block: hoes the ground on the clicked face (the shared hoe action; body not read in full). A broken mattock does nothing on right-click.
- Build gate: when the server setting that denies mattock crafting is on, a mattock is built only from the allowed recipe. Decision: follow the setting; default allows crafting.

### Scythe (tool_scythe)
- Base damage 4, damage modifier 0.75, traits: weapon, melee, harvest.
- Breaks a 3 by 3 by 3 cube centred on the struck block, but only blocks whose material is in the scythe's list (plant-like and leaf-like materials; list not read in full). Other blocks are left alone.
- Each block: with the shears-style enchant (the "butter" modifier), shearable blocks give their sheared drops as item entities scattered around the block (pickup delay 10 ticks); other blocks drop as normal, with fortune applied to drops and experience.
- Creative: each block is removed silently.
- After a block with hardness above 0, the after-break handler runs (durability per block).
- Left-click on a mob: the weapon hit (body not read; the shared attack path applies).

### Frying pan (tool_frypan)
- Base damage 2; the damage numbers are the weapon defaults.
- Hit: knockback 1.7 and nausea (the confusion effect) for 100 ticks at level 1. Plays a hit sound on each entity it damages.
- Right-click: only when the player is sneaking, the clicked face is not the bottom face, and the face is solid. The cell in front of that face must be empty and the player must be allowed to place there. The pan is placed as its own block at that cell and the pan's stack count drops by 1 (one pan per placement). A placement plays the same hit sound.
- Otherwise the right-click does nothing. Its cooking and contents are in the pan's block (another part).

### Chisel (tool_chisel)
- Base damage 0. Not a weapon: a tool with the "utility" trait.
- Right-click does nothing (the use path returns false). Carving is done by the detailing table (see the crafting section), not by a right-click.
- It has a container item rule (leaves a container when used) and a use-duration rule; bodies not read.

### Rapier (tool_rapier)
- Base damage 2; damage modifier 0.8; durability modifier set (value not read); pierces armour.
- Right-click: when standing on the ground, the player hops up (0.32 upward) and is pushed forward by 0.5 along the look direction; no durability cost. In the air, nothing happens.
- Hit: the target's upward speed is multiplied by 0.8, and if its hurt timer is above 18 it is reduced by 5 (repeated hits land faster).

### Longsword (tool_longsword)
- Base damage 4. Lunge multiplier 1.5 on a sprinting hit (see Attack).
- Right-click: hold to charge. When the charge time exceeds 5 ticks: lift grows by 0.02 per tick + 0.2, capped at 0.56 per tick; the forward push grows by 0.05 per tick, capped at 0.925; the player is set sprinting. Release stops the lift and push.

### Cleaver (tool_cleaver)
- Base damage 5; damage modifier 1.4; durability and repair values overridden (not read). Accessory and extra durability types set (not read).
- Left-click on a mob and per-tick update: bodies not read; the shared attack path applies.

### Dagger (tool_dagger)
- Base damage 1; traits: weapon, melee, throwing. The throwing action is in another class (not read).

### Cutlass (tool_cutlass)
- Base damage 4. Only the accessory durability type is set here; every other value is the weapon default (not read in full).

### Battle sign, broadsword, hatchet, pickaxe, shovel
- Not in this part's list. Owned by the tools part (other3) and the blocks part. Open gaps.

## Modifier base rules

- A modifier applies only to a modifiable tool or item. A modifiable item exposes its base tag name, its modifier type and its traits.
- For an input tool and a set of modifier items, every registered modifier is tried in order: it must match the modifier items and be valid for the tool's type. Each applicable modifier posts a cancellable event; if not cancelled, its matching effect is added and it is applied to a copy of the tool.
- If after applying a modifier the tool's modifier count is below 0, the whole build is refused (no output). If no modifier applied, there is no output.
- The output is a copy; the input tool is not changed.
- Active tool modifiers have optional hooks: per tick, before a block break, after a block break, attack damage, late attack, knockback, critical hit and durability damage. A before-break hook returning true cancels that block's break (axe, scythe and area breaks all check it).
- A durability-damage hook that cancels stops the durability loss for that use.

## Crafting library (what each builder looks up)

### Part builder: material item to part
- A material item is looked up by its registered key (registered by item or block, with a value). The key gives a material set (shard, rod, material id).
- Given a material stack and a pattern stack: the pattern's part is matched within the set. The pattern's cost must be at most the material's value times the stack count; otherwise no part (cost table in the items part).
- A part-build event can allow or deny the result; an allowed event supplies its own stacks; a denied one returns nothing.
- Two-pattern builds (a second pattern) use the same path.

### Tool station: tool build
- The recipe map is keyed by the head, handle, accessory and extra items (accessory and extra may be empty). No recipe for the set: no tool.
- The build is the tool build of the items part, named by the given name or the head material's default name.
- Tool modifiers come from the registered tool-modifier list. A build event is posted before the build and a craft event and crafted event around the craft.
- Reinforced and shoddy: the parts' values combined (items part).

### Casting: liquid to cast
- A casting recipe is matched by the metal fluid and the cast item. A consume-cast flag decides whether the cast is used up. The lookup returns the output, the fluid amount, the cool-down delay and the render properties.
- Recipes are added with an optional render property set and an optional delay, or as a custom recipe.
- The casting table and casting basin (blocks part) call this lookup. Cast events are in the smeltery part (other4).

### Detailing: carving
- A detailing entry: an input block and its meta, an output block and its meta, and the tool it needs (a chisel). The lookup is by block and input meta.
- The chisel's right-click does not use it; carving happens in the block-use path of the blocks part (not read here).

### Other crafting classes (outline only)
- Stencil builder: blank stencils and numbered stencils by id, used by the stencil table.
- Shapeless tool recipe: a shapeless recipe whose output is a tool.
- Tool recipe data (head, handle, accessory, extra) used by the station lookup.
- Alloy, drying rack and smeltery recipe lists: other4.

## Other library files (one line each, outline only unless noted)

- Accessory interfaces: can equip, wearable texture, health boost.
- Armour mod filter, armour part set, and a dispenser that copies armour.
- Fluid render properties and fluid kind data.
- Client registrations: not read.
- Multiblock component interface, component base, multi-fluid tank and tank layer scan: blocks part owns the rules.
- Recipe registries for alloy, drying rack and smeltery: other4.
- Build, craft, cast and part-build events (cancellable): see the sections above.
- Creative tab and the central registry of materials, modifiers and active modifiers.
- Shared actions and tool bases: read above.
- Ranged materials (arrow, bow, bowstring, fletching, fletchling leaf, arrow shaft): accuracy, draw speed, mass per material.
- Custom material, dual-material part, dynamic part, tool material, part and pattern interfaces: the tool material holds the stonebound value, harvest level and durability.
- Named harvest levels; texture path helper.
- Ranged ammo and windup interfaces (minimum accuracy, ammo count, windup time).
- Mechworks landmine: its behaviour variants (block throw, default, dummy, explosive, fire charge, firework, potion, prevent explode, shears, spawn egg), the special-stack handlers (rocket fire charge), the helper, the landmine stack, the explode and special-stack logic, and the two proxies. Outline only: each behaviour is an effect chosen by the stack in the landmine; the numbers are not read.
- Tool items in this list: chisel, cleaver, cutlass, dagger, frypan, hammer, excavator, lumber axe, mattock, rapier, scythe, longsword: read above. Shortbow: outline only (bows part).

## Open gaps (decisions taken)

- Battle sign, broadsword, hatchet, pickaxe, shovel: not in this list; the tools part reads them.
- Excavator, cleaver and rapier durability values and repair costs: not read. Decision: the items-part default (1.0) until the tools part confirms.
- Mattock crafting gate body: not read. Decision: follow the server setting; default allows crafting.
- Extra-block durability: decision above (no durability for extra blocks).
- Jagged: no such term in the code; decision above (alias of stonebound with negative Shoddy).
- Scythe, cleaver and dagger hit bodies: not read; the shared attack path applies.
- Tool material lists: not read in full.
