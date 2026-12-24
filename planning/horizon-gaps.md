# Horizon engine gaps

Moved to the issue tracker: every engine gap is a bug labelled `horizon` (`issuectl ls "label:horizon" --all`).

    bd list --label horizon        # all of them
    bd show <id>                   # one, with its notes

Agents file them through their reports (`.agents/skills/horizon-hooks/SKILL.md`); a person triages each one
(upstream a Horizon PR, work around it, or defer). The entry that was here is `rk-yls` (vanilla loot-pool
`conditions` drop nothing).

## redpower_2 (2026-12-23, pinned Horizon ed102e0)

- ~~No mob health or damage hook~~ (solved 2026-12-24: `native_attack_entity` marks the blow and `native_living_incoming_damage` raises it).
- **No menu for an item (seed bag, canvas bag).** On the pinned engine `native_open_menu` only reaches LAN guests and moves no items, so neither bag can open its slots. The seed bag works around it: sneak-use takes in the player's seeds, or gives them back. The canvas bag has no workaround. 26.4.1 has real mod menus.
- **Basalt volcanoes in world generation.** They need code-driven generation. Rubber trees and indigo are data features since 2026-12-24; no trunk placer makes the 3x3 trunk, so wild trees have 2x2.
- **No crafting grid wear.** A recipe's remainder is a fixed item, so the wool card (63 uses), handsaws, drawplate and paint cans cannot lose durability in a grid (the card and the drawplate stay in it unworn, `crafting_remainder`), and a recipe cannot take a damaged one along. Needed on both engines: a hook for the crafting remainder that sees the stack.
- **An off-hand click follows a click a mod cancels.** When the client expects nothing of a block (template `iron_block`), it sends `UseItemOn` for both hands, and `native_right_click_block` runs twice. Worked round in the mod (`tools::one_hand`); a canceled main-hand click should end the use.
- **`native_chat` is silent in single player.** From a server-side hook it writes to the server half's own chat. The mod uses `native_tell` with the acting player; the hook's doc should say so.
- **The client can hang on a screenshot.** Once, with the full harness, the render thread waited for a GPU readback while the server thread waited for the world. Cause not found.
- **`/item replace block` does not reach a mod's container** ("does not have slot container.N"); `/loot spawn ... mine` calls a mod's block lootless.
- **A mod container's side table cannot depend on its facing.** `native_block_entity_container` is asked once a block id, so the buffer offers all 20 slots on every side; the original gives four per side and all 20 at the back (`TileBufferChest.getStartInventorySide`). It should be asked per block state.
- **One cover a block.** `shapes` picks boxes by one property of the *template*, so a cover, panel or slab (`gen_covers.py`) is one block against one of six faces: no several covers, wires or tubes in one space, and no strips or corners yet.
- **No "would it fit" call in the pinned engine.** `Containers::can_place` is private to `machines`; `tubes::fits` puts one item in and restores the block entity for furnaces, brewing stands and mod containers. A composter is never a tube's destination.

- **Shift-click order of a block entity's menu (redpower_2 project table, 26.1 and 26.4.1).** The original (`ContainerAdvBench.b`) sends a shift-clicked stack from the player's inventory to the 18 storage slots only, and one from the crafting grid to storage as well. The engine's quick move fills the container's slots in order, so the grid takes it first, and a mod cannot give an order or keep a slot out of it. Wanted: a range of slots (or a hook) for quick moves in and out of a mod container. The result slot is done: the mod takes the shift-press itself and crafts up to a stack.
