use charging_rustbench::bench::{DUST, OVERCLOCKER, SINGLE_USE_BATTERY, accepts};
use charging_rustbench::bench::{Done, SLOTS, SOURCE, STORAGE, TRANSFORMER, World};
use mod_api::*;
use rekkit_core::eu::electric_item;
use rekkit_hooks::eu::{EU_ITEM, EuItem};

fn keys<'a>(
    r: &mut dyn Registrar,
    ic2: bool,
    ids: impl IntoIterator<Item = &'a str>,
) -> Vec<ItemKey> {
    ids.into_iter()
        .filter(|id| ic2 || id.starts_with("minecraft:"))
        .map(|id| r.item_key(id))
        .collect()
}

pub fn upgrade_items(r: &mut dyn Registrar, ic2: bool) -> Vec<ItemKey> {
    keys(r, ic2, [OVERCLOCKER, TRANSFORMER, STORAGE])
}

pub fn source_items(r: &mut dyn Registrar, ic2: bool) -> Vec<ItemKey> {
    let electric = electric_item::NAMES.map(|name| format!("inrustrialcraft_2:{name}"));
    let ids = electric
        .iter()
        .map(String::as_str)
        .filter(|id| accepts(SOURCE, id))
        .chain([DUST, SINGLE_USE_BATTERY]);
    keys(r, ic2, ids)
}

type Opened = (ItemPlace, Capability<dyn EuItem>);

pub struct Slots<'a> {
    host: &'a mut dyn ServerHost,
    tx: &'a Transaction,
    items: Vec<Option<ItemStack>>,
    open: [Option<Opened>; SLOTS],
    moved: bool,
}

impl<'a> Slots<'a> {
    pub fn new(
        host: &'a mut dyn ServerHost,
        tx: &'a Transaction,
        items: &[Option<ItemStack>],
    ) -> Self {
        Self {
            host,
            tx,
            items: items.to_vec(),
            open: std::array::from_fn(|_| None),
            moved: false,
        }
    }

    pub fn finish(mut self, done: &Done) -> Option<Vec<Option<ItemStack>>> {
        for (slot, open) in self.open.iter().enumerate() {
            if let Some((place, _)) = open
                && done.into_items[slot] != 0
            {
                self.items[slot] = self.host.scratch_take(self.tx, place);
                self.moved = true;
            }
        }
        self.moved.then_some(self.items)
    }

    fn stack(&self, slot: usize) -> Option<&ItemStack> {
        self.items.get(slot)?.as_ref()
    }

    fn opened(&mut self, slot: usize) -> Option<&Opened> {
        if self.open[slot].is_none() {
            let stack = self.stack(slot)?.clone();
            let place = self.host.scratch_stack(self.tx, stack).ok().flatten()?;
            let electric = place.capability(self.host, &EU_ITEM)?;
            self.open[slot] = Some((place, electric));
        }
        self.open[slot].as_ref()
    }
}

impl World for Slots<'_> {
    fn count(&self, slot: usize) -> u32 {
        self.stack(slot).map_or(0, ItemStack::count)
    }

    fn is(&self, slot: usize, id: &str) -> bool {
        self.stack(slot)
            .is_some_and(|stack| stack.item().id(&*self.host) == id)
    }

    fn electric(&self, slot: usize) -> bool {
        self.stack(slot)
            .is_some_and(|stack| EU_ITEM.covers(&*self.host, stack.item()))
    }

    fn charge(&mut self, slot: usize, energy: i32, tier: i32) -> i32 {
        self.opened(slot);
        self.open[slot]
            .as_ref()
            .map_or(0, |(_, item)| item.charge(self.host, energy, tier, false))
    }

    fn discharge(&mut self, slot: usize, room: i32, tier: i32) -> i32 {
        self.opened(slot);
        self.open[slot]
            .as_ref()
            .map_or(0, |(_, item)| item.discharge(self.host, room, tier, false))
    }

    fn split_one(&mut self, from: usize, to: usize) {
        let Some(stack) = self.items[from].take() else {
            return;
        };
        let mut one = stack.clone();
        if one.set_count(1).is_err() {
            self.items[from] = Some(stack);
            return;
        }
        self.items[from] = stack.shrink(1);
        self.items[to] = Some(one);
        self.moved = true;
    }

    fn use_one(&mut self, slot: usize) {
        self.items[slot] = self.items[slot].take().and_then(|stack| stack.shrink(1));
        self.moved = true;
    }
}
