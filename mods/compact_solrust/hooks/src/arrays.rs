use crate::{sky, wrench};
use compact_solrust::{Voltage, makes_packet};
use mod_api::*;
use rekkit_core::eu::electric_item;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::eu::give;
use rekkit_hooks::eu_machine::{self, charge_of, set_charge};
use rekkit_hooks::page::{LABEL, Page};
use rekkit_hooks::{Entity, Game};

const GUI: &str = "compact_solrust:gui/compact_solar";
const SIZE: [f32; 2] = [176.0, 166.0];
const CHARGE: usize = 0;
const CHANCE_STEPS: u32 = 1 << 24;

pub fn register(r: &mut dyn Registrar) {
    for (name, voltage) in compact_solrust::ARRAYS {
        let tier = i32::from(voltage.tier());
        let ids: Vec<String> = electric_item::NAMES
            .iter()
            .map(|item| format!("inrustrialcraft_2:{item}"))
            .filter(|id| electric_item::spec(id).is_some_and(|spec| spec.tier <= tier))
            .collect();
        let accepted: Vec<ItemKey> = ids.iter().map(|id| r.item_key(id)).collect();
        let menu = format!("compact_solrust:{name}");
        r.menu_part(&menu, ArraySlots { tier });
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        let part = ArrayBlock { voltage, accepted };
        if let Err(error) = r.block_entity_part(&entity, part) {
            log::error!("compact_solrust:{name}: {error:?}");
        }
        eu_machine::joins(r, &entity, eu_machine::nowhere, |_, _| {});
        let block = r.block_key(&format!("compact_solrust:{name}"));
        let slot = vec![CHARGE];
        r.block_container(
            &block,
            ModContainer {
                slots: 1,
                menu: Some(menu),
                inputs: vec![CHARGE],
                outputs: vec![CHARGE],
                faces: [
                    slot.clone(),
                    slot.clone(),
                    slot.clone(),
                    slot.clone(),
                    slot.clone(),
                    slot,
                ],
            },
        );
    }
}

struct ArraySlots {
    tier: i32,
}

#[mod_api::horizon_part]
impl MenuPart for ArraySlots {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        let id = event.stack.item().id(host);
        event.may_place &= electric_item::spec(&id).is_some_and(|spec| spec.tier <= self.tier);
    }
}

struct ArrayBlock {
    voltage: Voltage,
    accepted: Vec<ItemKey>,
}

#[mod_api::horizon_part]
impl BlockPart for ArrayBlock {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        wrench::used(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        Game::new(host)?
            .with_player(event.click.player, None)
            .is_sneaking()
            .then_some(InteractionResult::Consume)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for ArrayBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        tick(&mut game, event.pos, &mut entity, self.voltage);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        (!self.accepted.contains(&event.stack.item())).then_some(false)
    }

    fn menu_quick_move_v2(
        &self,
        _: &mut dyn ServerHost,
        event: &mut MenuQuickMoveV2Event<'_>,
    ) -> Flow {
        if event.slot < event.container_slots {
            return Flow::Continue;
        }
        let Some(held) = event.stack.as_ref() else {
            return Flow::Continue;
        };
        let Some(slot) = event.entity.items.get_mut(CHARGE) else {
            return Flow::Cancel;
        };
        if self.accepted.contains(&held.item()) && slot.is_none() {
            *slot = event.stack.take();
        }
        Flow::Cancel
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: vec![Some([80.0, 26.0])],
            inventory_x: 8.0,
            inventory_y: 84.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let sun = event.data.first().is_some_and(|&value| value > 0);
        let mut page = Page::new(event.draw, event.origin, GUI, SIZE);
        if sun {
            page.part([80.0, 45.0], [176.0, 0.0], [14.0, 14.0]);
        }
        page.text(title(self.voltage), [8.0, 6.0], LABEL);
        page.text("Inventory", [8.0, SIZE[1] - 94.0], LABEL);
    }
}

fn title(voltage: Voltage) -> &'static str {
    match voltage {
        Voltage::Low => "Low Voltage Solar Array",
        Voltage::Medium => "Medium Voltage Solar Array",
        Voltage::High => "High Voltage Solar Array",
    }
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, voltage: Voltage) {
    let above = [pos[0], pos[1] + 1, pos[2]];
    let sun = sky::sun_counts_at(&*game.host, game.level, above);
    entity.data = vec![i32::from(sun)];
    if !sun {
        return;
    }
    let roll = f64::from(eu_machine::roll(game, CHANCE_STEPS)) / f64::from(CHANCE_STEPS);
    if !makes_packet(sky::scale_factor(), roll) {
        return;
    }
    let packet = voltage.packet() as i32;
    let took = charge(
        game,
        entity.items.get_mut(CHARGE),
        packet,
        i32::from(voltage.tier()),
    );
    let mut left = packet - took;
    for side in Side::ALL {
        left -= give(game, pos, &[side], left);
    }
}

fn charge(game: &Game, slot: Option<&mut Option<ItemStack>>, energy: i32, tier: i32) -> i32 {
    let Some(slot) = slot else { return 0 };
    let Some(item) = slot.as_ref().filter(|item| item.count() == 1) else {
        return 0;
    };
    let Some(spec) = electric_item::spec(&game.item_id(item.item())) else {
        return 0;
    };
    let held = charge_of(item);
    let took = electric_item::charge(spec, held, energy, tier, false);
    if let Some(item) = slot.as_mut().filter(|_| took > 0) {
        set_charge(item, held + took);
    }
    took
}
