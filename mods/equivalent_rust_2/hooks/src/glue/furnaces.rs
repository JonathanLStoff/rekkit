//! The Dark and Red Matter furnaces on the engine: the rules of `ee2::furnace` with the smelting,
//! fuel and container items the engine gives, the lit block and the two screens. The slot helpers
//! the other storage devices share are here too.

use super::{charged, kit, net, power};
use ee2::condenser;
use ee2::furnace::{Furnace as State, Tier, World};
use ee2::item::Item;
use ee2::pace;
use mod_api::*;
use rekkit_core::side::Direction;
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game, Stack, machine};

/// The engine's slots of a device, as the rules see them.
pub(super) fn load(game: &Game, entity: &Entity) -> Vec<Option<Item>> {
    entity
        .items
        .iter()
        .map(|slot| slot.as_ref().map(|stack| kit::seen(game, stack)))
        .collect()
}

/// The engine's stacks for the rules' slots; None when one of them cannot be made.
pub(super) fn engine_slots(game: &Game, now: &[Option<Item>]) -> Option<Vec<Option<ItemStack>>> {
    now.iter()
        .map(|slot| match slot {
            None => Some(None),
            Some(item) => kit::made(game, item).map(Some),
        })
        .collect()
}

/// Writes the rules' slots back, all or nothing: false, and nothing written, when a stack cannot be made.
pub(super) fn store(game: &Game, entity: &mut Entity, now: &[Option<Item>]) -> bool {
    let Some(made) = engine_slots(game, now) else {
        return false;
    };
    entity.items = made;
    true
}

/// Switches on the rings in the slots, as the chest and the condenser do.
pub(super) fn switch_rings(game: &Game, entity: &mut Entity, slots: &[Option<Item>]) {
    for (index, slot) in slots.iter().enumerate() {
        let Some(item) = slot else {
            continue;
        };
        if !condenser::is_ring(item.id()) {
            continue;
        }
        if let Some(stack) = entity.items.get_mut(index).and_then(Option::as_mut) {
            charged::switch_on(game, stack);
        }
    }
}

/// Whether the item is in the item tag `tag`.
pub(super) fn tagged(game: &Game, item: ItemKey, tag: &str) -> bool {
    let tags = game.host.tags();
    let key = Identifier::parse(tag).ok().and_then(|id| tags.key(&id));
    key.and_then(|key| tags.is_in_tag(item, key)) == Some(true)
}

/// The engine's smelting, fuel, chests and container items, as the furnace rules ask for them.
pub(super) struct Engine<'a, 'b> {
    pub(super) game: &'a mut Game<'b>,
    pub(super) pos: [i32; 3],
}

impl World for Engine<'_, '_> {
    fn smelt(&mut self, input: &Item) -> Option<Item> {
        let stack = kit::made(self.game, input)?;
        let one = Stack {
            count: 1,
            ..self.game.stack(&stack)
        };
        let out = self.game.smelt(&one)?;
        let made = self.game.engine(&out)?;
        Some(kit::seen(self.game, &made))
    }

    fn burn_time(&mut self, item: &Item) -> i32 {
        let Some(stack) = kit::made(self.game, item) else {
            return 0;
        };
        self.game.host.item_burn_time(stack.item()).unwrap_or(0)
    }

    fn is_wood(&self, item: &Item) -> bool {
        let Some(key) = self.game.key(item.id()) else {
            return false;
        };
        tagged(self.game, key, "minecraft:planks") || tagged(self.game, key, "minecraft:logs")
    }

    fn remainder(&mut self, item: &Item) -> Option<Item> {
        let stack = kit::made(self.game, item)?;
        let left = self.game.host.item_crafting_remainder(&stack)?;
        Some(kit::seen(self.game, &left))
    }

    fn roll(&mut self, n: u32) -> u32 {
        kit::roll(self.game, n)
    }

    /// `tryDropInChest`: the chest exchange of the energy network, shared with the collectors and relays.
    fn to_chest(&mut self, item: Item) -> bool {
        ee2::pace::World::to_chest(&mut net::Ports::new(self.game, self.pos), item)
    }
}

/// `receiveEnergy` of a furnace: while it could smelt, the energy is burn time.
pub(super) fn receive(
    game: &mut Game,
    pos: [i32; 3],
    tier: Tier,
    amount: i32,
    simulate: bool,
) -> bool {
    let before = kit::slots(game, pos);
    let mut now = before.clone();
    let mut state: State = net::load(game, pos);
    let taken = state.receive(
        tier,
        amount,
        simulate,
        &mut now,
        &mut Engine {
            game: &mut *game,
            pos,
        },
    );
    if !simulate {
        kit::save_slots(game, pos, &before, &now);
        net::store(game, pos, &state);
    }
    taken
}

/// One server tick of a furnace: the burn and cook steps, the lit block and the gauges.
fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, tier: Tier) {
    let mut state = machine::load::<State>(&entity.nbt).unwrap_or_default();
    let mut slots = load(game, entity);
    let speed = (pace::reciprocal(power::time_factor(game)) as i32).max(1);
    state.tick(
        tier,
        &mut slots,
        speed,
        &mut Engine {
            game: &mut *game,
            pos,
        },
    );
    kit::set_flag(game, pos, "lit", state.burning());
    let (burn, cook) = state.gauges(tier);
    if store(game, entity, &slots) {
        machine::store(&mut entity.nbt, &state);
    }
    entity.data = vec![burn, cook, i32::from(state.burning())];
}

/// The slot grid of a column: four rows from y 8, 18 apart, at each x.
fn rows(xs: &[f32]) -> Vec<[f32; 2]> {
    xs.iter()
        .flat_map(|&x| (0u8..4).map(move |n| [x, 8.0 + 18.0 * f32::from(n)]))
        .collect()
}

/// The slots of a tier in index order, as the screen draws them.
fn places(tier: Tier) -> Vec<[f32; 2]> {
    match tier {
        Tier::Dark => {
            let mut out = vec![[49.0, 53.0], [49.0, 17.0]];
            out.extend(rows(&[13.0, 31.0]));
            out.push([109.0, 35.0]);
            out.extend(rows(&[131.0, 149.0]));
            out
        }
        Tier::Red => {
            let mut out = vec![[65.0, 53.0], [65.0, 17.0]];
            out.extend(rows(&[11.0, 29.0, 47.0]));
            out.push([125.0, 35.0]);
            out.extend(rows(&[147.0, 165.0, 183.0]));
            out
        }
    }
}

/// The furnace's block entity: its tick, its screen and its slots.
struct FurnaceBlock(Tier);

#[mod_api::horizon_part]
impl BlockPart for FurnaceBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for FurnaceBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let tier = self.0;
        kit::ticked(host, event, |game, pos, entity| {
            tick(game, pos, entity, tier)
        });
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let (size, inventory) = match self.0 {
            Tier::Dark => ([178.0, 165.0], [8.0, 84.0]),
            // ContainerRMFurnace: the main inventory and the hotbar both start at x 24
            Tier::Red => ([209.0, 165.0], [24.0, 84.0]),
        };
        Some(kit::screen(size, &places(self.0), inventory))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let at = |i: usize| event.data.get(i).copied().unwrap_or(0);
        let (burn, cook, burning) = (at(0) as f32, at(1) as f32, at(2) > 0);
        match self.0 {
            Tier::Dark => {
                let mut page = Page::new(event.draw, event.origin, DARK_TEXTURE, [178.0, 165.0]);
                if burning {
                    page.part(
                        [49.0, 48.0 - burn],
                        [179.0, 12.0 - burn],
                        [14.0, burn + 2.0],
                    );
                }
                // the original draws this bar one pixel longer than the Red one
                page.part([73.0, 34.0], [179.0, 14.0], [cook + 1.0, 16.0]);
                page.text("DM Furnace", [57.0, 5.0], LABEL);
                page.text("Inventory", [57.0, 71.0], LABEL);
            }
            Tier::Red => {
                let mut page = Page::new(event.draw, event.origin, RED_TEXTURE, [209.0, 165.0]);
                if burning {
                    page.part(
                        [65.0, 48.0 - burn],
                        [210.0, 12.0 - burn],
                        [14.0, burn + 2.0],
                    );
                }
                page.part([88.0, 34.0], [210.0, 14.0], [cook, 16.0]);
                page.text("RM Furnace", [76.0, 5.0], LABEL);
                page.text("Inventory", [76.0, 71.0], LABEL);
            }
        }
    }
}

const DARK_TEXTURE: &str = "equivalent_rust_2:gui/dmfurnace";
const RED_TEXTURE: &str = "equivalent_rust_2:gui/rmfurnace";

pub fn register(r: &mut dyn Registrar) {
    for (name, tier) in [
        ("dark_matter_furnace", Tier::Dark),
        ("red_matter_furnace", Tier::Red),
    ] {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, FurnaceBlock(tier)) {
            log::error!("equivalent_rust_2:{name}: {error:?}");
        }
        net::joins(r, &entity, net::Role::Furnace(tier));
        let down = tier.side(Direction::Down).collect::<Vec<usize>>();
        let up = tier.side(Direction::Up).collect::<Vec<usize>>();
        let around = tier.side(Direction::North).collect::<Vec<usize>>();
        kit::container(
            r,
            name,
            tier.slots(),
            [down.as_slice(), up.as_slice(), around.as_slice()],
        );
    }
}
