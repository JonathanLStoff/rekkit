use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Stack;
use rekkit_hooks::page::Page;

const ID: &str = "tubestuff";
const INCINERATOR: &str = "incinerator";
const DUPLICATOR: &str = "duplicator";
const INCINERATOR_SLOTS: u32 = 9;

pub fn register(r: &mut dyn Registrar) {
    let burner = r
        .block_entity_type(INCINERATOR)
        .blocks(&[INCINERATOR])
        .build();
    let incinerator = r.block_key(&format!("{ID}:{INCINERATOR}"));
    if let Err(error) = r.block_entity_part(&burner, Burner) {
        log::error!("{ID}:{INCINERATOR}: {error:?}");
    }
    r.block_container(
        &incinerator,
        ModContainer {
            slots: INCINERATOR_SLOTS as usize,
            menu: None,
            inputs: (0..INCINERATOR_SLOTS as usize).collect(),
            outputs: Vec::new(),
            faces: std::array::from_fn(|_| (0..INCINERATOR_SLOTS as usize).collect()),
        },
    );

    let duplicator = r
        .block_entity_type(DUPLICATOR)
        .blocks(&[DUPLICATOR])
        .build();
    let block = r.block_key(&format!("{ID}:{DUPLICATOR}"));
    r.block_entity_capability_before_game(&ITEMS, &duplicator, |_, at| {
        Some(Box::new(Copies {
            level: at.level,
            pos: at.pos,
        }))
    });
    if let Err(error) = r.block_entity_part(&duplicator, Template) {
        log::error!("{ID}:{DUPLICATOR}: {error:?}");
    }
    r.block_container(
        &block,
        ModContainer {
            slots: 1,
            menu: Some(format!("{ID}:{DUPLICATOR}").as_str().into()),
            inputs: Vec::new(),
            outputs: Vec::new(),
            faces: std::array::from_fn(|_| Vec::new()),
        },
    );
}

fn is_op(host: &dyn ServerHost, uuid: u128) -> bool {
    host.player(uuid)
        .and_then(|player| player.permission_level(host))
        .is_some_and(|level| level >= 2)
}

struct Burner;

#[mod_api::horizon_part]
impl BlockPart for Burner {}

#[mod_api::horizon_part]
impl BlockEntityPart for Burner {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, _: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        for item in event
            .entity
            .items
            .iter_mut()
            .take(INCINERATOR_SLOTS as usize)
        {
            *item = None;
        }
    }
}

struct Template;

#[mod_api::horizon_part]
impl BlockPart for Template {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let uuid = event.placer.and_then(|placer| placer.uuid(host));
        if uuid.is_some_and(|uuid| is_op(host, uuid)) {
            return;
        }
        let mut game = Game::at(host, event.level);
        game.set_block(event.pos, "minecraft:air");
        let Some(uuid) = uuid else {
            return;
        };
        let mut game = game.with_player(uuid, None);
        game.give(&Stack {
            item: format!("{ID}:{DUPLICATOR}"),
            count: 1,
            damage: 0,
            extra: None,
        });
        game.native_chat("Only ops can place duplicators.");
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let uuid = event.click.player;
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(uuid, None);
        if !is_op(&*game.host, uuid) {
            game.native_chat("Only ops can open this GUI.");
            return Some(InteractionResult::Success);
        }
        let player = game.host.player(uuid)?;
        game.open_menu(pos, player);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Template {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: 190.0,
            height: 147.0,
            slots: vec![Some([86.0, 24.0])],
            inventory_x: 14.0,
            inventory_y: 67.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        Page::new(
            event.draw,
            event.origin,
            "tubestuff:gui/duplicator",
            [190.0, 147.0],
        );
    }
}

struct Copies {
    level: LevelRef,
    pos: [i32; 3],
}

impl Copies {
    fn template(&self, host: &mut dyn ServerHost) -> Option<ItemStack> {
        Game::at(host, self.level).item_slot(self.pos, 0)
    }
}

impl ResourceHandler<ItemResource> for Copies {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, _: usize) -> Option<ItemResource> {
        self.template(host).map(|stack| ItemResource::of(&stack))
    }

    fn amount(&self, host: &mut dyn ServerHost, _: usize) -> u32 {
        self.template(host).map_or(0, |stack| stack.count())
    }

    fn capacity(&self, _: &mut dyn ServerHost, _: usize, _: &ItemResource) -> u32 {
        0
    }

    fn insert(
        &self,
        _: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        _: &ItemResource,
        _: u32,
    ) -> u32 {
        0
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        match self.template(host) {
            Some(stack) if ItemResource::of(&stack) == *resource => amount.min(stack.count()),
            _ => 0,
        }
    }
}
