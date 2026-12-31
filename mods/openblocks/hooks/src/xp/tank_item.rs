//! The tank in a hand: it keeps its fluid in its custom data, under `tank`, as the block does.

use mod_api::*;
use ox::base::config::settings;
use ox::xp::tank_fluid::{FluidTank, stored};
use ox::xp::tank_item;

use super::tank::{self, SAVED, TANK};

const CUSTOM_DATA: &str = "minecraft:custom_data";
const SEARCH_TAB: &str = "minecraft:search";

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(TANK);
    r.item_part(item, Words);
    r.item_capability(
        &ITEM_FLUIDS,
        TANK,
        |_: &mut dyn ServerHost, place: &ItemPlace| {
            Some(Box::new(Held(place.clone())) as Box<dyn ResourceHandler<FluidResource>>)
        },
    );
}

fn custom_data(stack: &ItemStack) -> Option<Compound> {
    match stack.components()?.as_nbt().get(&CUSTOM_DATA.into()) {
        Some(Tag::Compound(data)) => Some(data.clone()),
        _ => None,
    }
}

/// What each tank of `stack` holds.
pub fn contents(stack: &ItemStack) -> FluidTank {
    custom_data(stack).map_or_else(|| FluidTank::new(tank::size()), |data| tank::read(&data))
}

/// `stack` with `held` in each. An empty one keeps no trace, so that it stacks with new ones.
pub fn with_contents(stack: &ItemStack, held: &FluidTank) -> Option<ItemStack> {
    let mut data = custom_data(stack).unwrap_or_default();
    if held.contents.is_some() {
        tank::write(&mut data, held);
    } else {
        data.remove(&SAVED.into());
    }
    let mut change = Compound::default();
    if data.is_empty() {
        change.insert(
            format!("!{CUSTOM_DATA}").as_str().into(),
            Tag::Compound(data),
        );
    } else {
        change.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    }
    let mut stack = stack.clone();
    match stack.apply_components(&change) {
        Ok(_) => Some(stack),
        Err(error) => {
            log::error!("a tank could not keep its fluid: {error:?}");
            None
        }
    }
}

/// A full tank of each fluid, for the search tab alone: the original lists them where it is asked
/// without a tab (`BlockTank.getSubBlocks`), and `displayAllFluids` can stop it.
pub fn edit_creative_mode_tab_contents(
    host: &dyn Host,
    event: &mut EditCreativeModeTabContentsEvent<'_>,
) {
    let settings = settings();
    if event.tab.to_string() != SEARCH_TAB
        || !settings.tanks.display_all_fluids
        || !settings.switches.has(TANK)
    {
        return;
    }
    let tank = Identifier::parse(TANK)
        .ok()
        .and_then(|id| host.item_key(&id));
    let Some(empty) = tank.map(ItemStack::of) else {
        return;
    };
    let mut anchor = empty.clone();
    let fluids = host.registry_entries("minecraft:fluid").unwrap_or_default();
    let fluids = fluids.iter().map(ToString::to_string);
    for fluid in fluids.filter(|fluid| tank_item::listed(fluid)) {
        let full = stored(&fluid, i64::from(tank::size()), tank::size());
        let Some(stack) = with_contents(&empty, &full) else {
            continue;
        };
        event.edits.push(CreativeTabEdit::InsertAfter {
            anchor,
            stack: stack.clone(),
        });
        anchor = stack;
    }
}

/// A stack of tanks for whoever fills and drains it.
struct Held(ItemPlace);

impl Held {
    /// The change, and how much it moved, if the stack took it.
    fn change(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        change: impl FnOnce(&mut FluidTank, u32) -> u32,
    ) -> u32 {
        let Some(stack) = self.0.stack(host) else {
            return 0;
        };
        let mut each = contents(&stack);
        let moved = change(&mut each, stack.count());
        let Some(new) = with_contents(&stack, &each).filter(|_| moved > 0) else {
            return 0;
        };
        if self.0.edit(host, tx, |stack| *stack = new) {
            moved
        } else {
            0
        }
    }
}

impl ResourceHandler<FluidResource> for Held {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, _: usize) -> Option<FluidResource> {
        let each = contents(&self.0.stack(host)?);
        tank::resource(host, &each)
    }

    fn amount(&self, host: &mut dyn ServerHost, _: usize) -> u32 {
        let stack = self.0.stack(host);
        stack.map_or(0, |s| contents(&s).amount_mb().saturating_mul(s.count()))
    }

    fn capacity(&self, host: &mut dyn ServerHost, _: usize, _: &FluidResource) -> u32 {
        let stack = self.0.stack(host);
        stack.map_or(0, |s| tank::size().saturating_mul(s.count()))
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        _: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        let Some(fluid) = fluid.fluid().key().map(|key| key.id(&*host)) else {
            return 0;
        };
        self.change(host, tx, |each, count| {
            tank_item::fill(each, count, &fluid, amount)
        })
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        _: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        let fluid = fluid.fluid().key().map(|key| key.id(&*host));
        self.change(host, tx, |each, count| {
            if each.fluid_id() == fluid.as_deref() {
                tank_item::drain(each, count, amount)
            } else {
                0
            }
        })
    }
}

struct Words;

#[mod_api::horizon_part]
impl ItemPart for Words {
    /// `Liquid XP Tank`.
    fn item_name(&self, host: &dyn Host, event: &mut ItemNameEvent<'_>) {
        let held = contents(event.stack);
        let Some(fluid) = held.fluid_id() else {
            return;
        };
        let look = host
            .fluid_key(fluid)
            .and_then(|key| host.fluid_states().type_properties(key));
        let Some(look) = look else { return };
        let fluid = Text::translate(look.description_id, vec![]);
        *event.name = Some(Text::translate_with_fallback(
            "block.openblocks.tank.filled",
            "%s Tank",
            vec![fluid],
        ));
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        const GREY: u32 = 0xFFAA_AAAA;
        if let Some(line) = tank_item::line(&contents(event.stack)) {
            event.lines.push((Text::literal(line), GREY));
        }
    }
}
