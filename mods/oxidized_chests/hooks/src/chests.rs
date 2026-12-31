use crate::crystal;
use mod_api::*;
use oxidized_chests::{ID, Kind};
use rekkit_hooks::Game;
use rekkit_hooks::chest_lid;
use rekkit_hooks::page::Page;

const SLOT_ORIGIN: [f32; 2] = [12.0, 8.0];
const PITCH: f32 = 18.0;

pub fn register(r: &mut dyn Registrar) {
    for kind in Kind::ALL {
        let name = kind.name();
        let id = format!("{ID}:{name}");
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        let block = r.block_key(&id);
        if let Err(error) = r.block_entity_part(&entity, Chest { kind, block }) {
            log::error!("{id}: {error:?}");
        }
        let all = || (0..kind.slots()).collect::<Vec<_>>();
        r.block_container(
            &block,
            ModContainer {
                slots: kind.slots(),
                menu: Some(id.as_str().into()),
                inputs: all(),
                outputs: all(),
                faces: std::array::from_fn(|_| all()),
            },
        );
    }
}

pub fn lid(host: &mut dyn ServerHost, event: &ModContainerViewersEvent<'_>) {
    chest_lid::viewers(host, event, |name: &str| {
        name.strip_prefix(ID)
            .and_then(|rest| rest.strip_prefix(':'))
            .and_then(Kind::from_name)
            .is_some()
    });
}

fn player(kind: Kind) -> [f32; 2] {
    match kind {
        Kind::Iron => [12.0, 120.0],
        Kind::Gold => [12.0, 174.0],
        Kind::Copper => [12.0, 102.0],
        Kind::Silver => [12.0, 156.0],
        Kind::Diamond | Kind::Crystal | Kind::Obsidian => [39.0, 174.0],
    }
}

fn picture(kind: Kind) -> &'static str {
    match kind {
        Kind::Iron => "oxidized_chests:gui/iron_chest",
        Kind::Gold => "oxidized_chests:gui/gold_chest",
        Kind::Diamond => "oxidized_chests:gui/diamond_chest",
        Kind::Copper => "oxidized_chests:gui/copper_chest",
        Kind::Silver => "oxidized_chests:gui/silver_chest",
        Kind::Crystal => "oxidized_chests:gui/crystal_chest",
        Kind::Obsidian => "oxidized_chests:gui/obsidian_chest",
    }
}

struct Chest {
    kind: Kind,
    block: BlockKey,
}

#[mod_api::horizon_part]
impl BlockPart for Chest {
    fn on_place(&self, level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        chest_lid::placed(level, event, self.block);
        Flow::Continue
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        chest_lid::ticked(level, event);
        Flow::Continue
    }

    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(chest_lid::facing(level, event))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let [x, y, z] = event.click.pos;
        let game = Game::new(host)?;
        let blocked = game.level.is_redstone_conductor(&*game.host, [x, y + 1, z]);
        (blocked == Some(true)).then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Chest {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = self.kind == Kind::Crystal;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        if self.kind == Kind::Crystal {
            crystal::tick(host, event);
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        (self.kind == Kind::Crystal)
            .then(|| crystal::update_tag(event))
            .flatten()
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        chest_lid::submit(host, event);
        if self.kind == Kind::Crystal {
            crystal::draw(host, event);
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let columns = self.kind.columns();
        let [x, y] = player(self.kind);
        let slots = (0..self.kind.slots())
            .map(|at| {
                Some([
                    SLOT_ORIGIN[0] + PITCH * (at % columns) as f32,
                    SLOT_ORIGIN[1] + PITCH * (at / columns) as f32,
                ])
            })
            .collect();
        let [width, height] = self.kind.window();
        Some(Screen {
            width,
            height,
            slots,
            inventory_x: x,
            inventory_y: y,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        Page::new(
            event.draw,
            event.origin,
            picture(self.kind),
            self.kind.window(),
        );
    }
}
