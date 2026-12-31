use mod_api::*;

const MINE: &str = "tconstruct:landmine";
const SLOTS: usize = 4;

struct Menu;

#[mod_api::horizon_part]
impl BlockPart for Menu {}

#[mod_api::horizon_part]
impl BlockEntityPart for Menu {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        super::landmine::block_tick(host, event.pos);
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: 176.0,
            height: 166.0,
            slots: (0..SLOTS)
                .map(|slot| Some([53.0 + 18.0 * slot as f32, 20.0]))
                .collect(),
            inventory_x: 8.0,
            inventory_y: 84.0,
            own_labels: true,
            ..Screen::default()
        })
    }
}

pub(crate) fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(MINE).blocks(&[MINE]).build();
    if let Err(error) = r.block_entity_part(&entity, Menu) {
        log::error!("{MINE}: {error:?}");
    }
    let block = r.block_key(MINE);
    r.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            menu: Some(MINE.into()),
            inputs: (0..SLOTS).collect(),
            outputs: Vec::new(),
            faces: std::array::from_fn(|_| (0..SLOTS).collect()),
        },
    );
}
