//! The screens of the clay, stone, tallow and wood golems and of the iron guardian (`tc::golem_screens`).
//!
//! A golem's slots are its `ENTITY_ITEMS`, read and written only in its saved state: the menu shows those, so a
//! click changes the golem at once and nothing is copied back. All golems with slots have them, the advanced too.
//! They are registered before the game's own answer, which for a mob is its equipment: slots 0 and 1 its hands.
//! Only the server knows a golem's state, so it sends the client what the open screen shows.

use crate::glue::entities::golems::{body, lid, render};
use mod_api::*;
use rekkit_core::inventory::ItemStack as CoreStack;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use tc::golem_screens::{self as rules, View};
use tc::golems::state::{Core, GolemKind, GolemState, TargetSwitch};

const MOD: &str = "thaumrust_3:";
/// The rule that lets players hurt each other.
const PVP: &str = "minecraft:pvp";
/// How far from the golem the screen stays open, squared.
const REACH_SQ: f64 = 64.0;
/// Outside the window. A menu type has at least one slot and the screen must place it, also for a golem with none.
const NOWHERE: [f32; 2] = [-10_000.0, -10_000.0];

const WHITE: u32 = 0xFFFD_FDFD;
const GREY: u32 = 0xFFDD_DDDD;
const LINE_HEIGHT: f32 = 9.0;

/// The colour of a marker colour's name over the picker (`GuiGolemStone:48`, `GuiGolemClay:48`, `GuiGolemTallow:54`).
fn name_color(kind: GolemKind) -> u32 {
    match kind {
        GolemKind::Stone => GREY,
        _ => WHITE,
    }
}

struct Open {
    player: u128,
    window: i32,
    golem: u32,
    at: [f64; 3],
    /// The golem's level.
    level: Option<LevelRef>,
    gone: bool,
    sent: Option<View>,
    /// The golem's slots as the player last saw them.
    filter: Vec<Option<CoreStack>>,
}

static OPEN: Mutex<Vec<Open>> = Mutex::new(Vec::new());

/// No other call into the engine while this is held: it may close a menu, and that comes back to [`closed`].
fn open_menus() -> MutexGuard<'static, Vec<Open>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The golem's entity id, then its `View`.
#[derive(PayloadCodec)]
struct Shown {
    values: Vec<i32>,
}

static SENDER: OnceLock<ToClient<Shown>> = OnceLock::new();
/// The client's: the golem of the open screen.
static SHOWN: Mutex<Option<(u32, View)>> = Mutex::new(None);

pub fn register(r: &mut dyn Registrar) {
    register_slots(r);
    for (kind, smart) in rules::menus() {
        if let Some(name) = rules::menu_name(kind, smart) {
            r.menu_part(&format!("{MOD}{name}"), GolemMenu(kind, smart));
        }
    }
    for number in rules::KINDS.into_iter().filter_map(GolemKind::screen) {
        body::set_screen(number, open);
    }
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let channel = view.play_to_client_typed::<Shown>(
        PayloadId("thaumrust_3:golem_screen".into()),
        |shown, _| {
            if let [golem, a, b, c, d] = shown.values[..] {
                let view = View::decode([a, b, c, d]);
                let mut now = SHOWN.lock().unwrap_or_else(PoisonError::into_inner);
                *now = Some((golem.cast_unsigned(), view));
            }
            Ok(())
        },
    );
    let _ = SENDER.set(channel);
}

// The slots.

fn register_slots(r: &mut dyn Registrar) {
    for kind in GolemKind::ALL {
        if kind.slots() > 0 {
            let id = body::entity_id(kind);
            r.entity_capability_before_game(&ENTITY_ITEMS, &id, |_, golem, ()| {
                let slots: Box<dyn ResourceHandler<ItemResource>> = Box::new(GolemSlots(golem));
                Some(slots)
            });
        }
    }
}

struct GolemSlots(EntityRef);

impl GolemSlots {
    fn held(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemStack> {
        let golem = body::state(host, self.0)?;
        let stack = golem.filter().get(index)?.as_ref()?;
        body::engine_stack(host, self.0, stack)
    }

    fn put(
        &self,
        host: &mut dyn ServerHost,
        index: usize,
        resource: &ItemResource,
        count: u32,
    ) -> bool {
        let stack = if count == 0 {
            None
        } else {
            let stack = resource.to_stack(count);
            let stack = stack.and_then(|stack| body::core_stack(host, self.0, &stack));
            if stack.is_none() {
                return false;
            }
            stack
        };
        body::update(host, self.0, |golem| golem.set_filter(index, stack)) == Some(true)
    }
}

impl ResourceHandler<ItemResource> for GolemSlots {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        body::state(host, self.0).map_or(0, |golem| golem.filter().len())
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> {
        self.held(host, index).map(|stack| ItemResource::of(&stack))
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        let golem = body::state(host, self.0);
        let stack = golem.and_then(|golem| golem.filter().get(index).cloned().flatten());
        stack.map_or(0, |stack| stack.count)
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &ItemResource) -> u32 {
        let Some(golem) = body::state(host, self.0) else {
            return 0;
        };
        if index >= golem.filter().len() {
            return 0;
        }
        let item_limit = host.max_stack_size(resource.item()).unwrap_or(64);
        rules::room(golem.slot_limit(), item_limit, 0)
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        let held = self.amount(host, index);
        if held > 0 && self.resource(host, index).as_ref() != Some(resource) {
            return 0;
        }
        let space = self.capacity(host, index, resource).saturating_sub(held);
        let put = amount.min(space);
        if put > 0 && self.put(host, index, resource, held + put) {
            put
        } else {
            0
        }
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        if self.resource(host, index).as_ref() != Some(resource) {
            return 0;
        }
        let held = self.amount(host, index);
        let taken = amount.min(held);
        if taken > 0 && self.put(host, index, resource, held - taken) {
            taken
        } else {
            0
        }
    }
}

// Opening and closing.

fn is_smart(golem: &GolemState) -> bool {
    golem.core == Core::Intelligence
}

fn open(host: &mut dyn ServerHost, player: PlayerRef, golem: EntityRef) -> bool {
    let Some(state) = body::state(host, golem) else {
        return false;
    };
    let smart = is_smart(&state);
    let Some(name) = rules::menu_name(state.kind, smart) else {
        return false;
    };
    let name = format!("{MOD}{name}");
    let keys = host.menu_keys();
    let Some(key) = keys.into_iter().find(|key| key.id(&*host) == name) else {
        log::error!("no menu {name}");
        return false;
    };
    let (Some(at), Some(uuid)) = (golem.position(host), player.entity().uuid(host)) else {
        return false;
    };
    // Before the screen, so that its first frame is right.
    let view = View::of(&state);
    let sent = send(host, player, golem.id(), view).then_some(view);
    let title = Text::literal("");
    let opened = player.open_mod_menu(host, key, title, Vec::new(), None, MenuReplace::CloseFirst);
    let window = match opened {
        Ok(Some(window)) => window,
        Ok(None) => return false,
        Err(error) => {
            log::warn!("a golem's screen did not open: {error:?}");
            return false;
        }
    };
    open_menus().push(Open {
        player: uuid,
        window,
        golem: golem.id(),
        at,
        level: golem.level(host),
        gone: false,
        sent,
        filter: state.filter().to_vec(),
    });
    let slots = rules::usable_slots(state.kind, smart);
    if let Err(refusal) = show_slots(host, player, window, golem, slots) {
        log::warn!("a golem's screen has no slots: {refusal:?}");
        host.close_menu(uuid);
        return false;
    }
    body::pause(host, golem);
    true
}

/// Lets the menu show the golem's first `slots` slots. The engine sends them now and after the player's own clicks.
pub(super) fn show_slots(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    window: i32,
    golem: EntityRef,
    slots: usize,
) -> Result<(), MenuSlotBackRefusal> {
    if slots == 0 {
        return Ok(());
    }
    let places = (0..slots)
        .map(|slot| MenuSlotPlace::EntityItems {
            entity: golem,
            slot,
        })
        .collect();
    player.back_mod_menu_slots(host, window, places)
}

/// Shows the golem's slots anew if they (`now`) are not those the player last saw (`seen`): another player may have
/// changed them. What the player sees then.
pub(super) fn slots_anew(
    host: &mut dyn ServerHost,
    (player, window): (u128, i32),
    golem: EntityRef,
    now: &[Option<CoreStack>],
    seen: &[Option<CoreStack>],
    slots: usize,
) -> Option<Vec<Option<CoreStack>>> {
    if now == seen {
        return None;
    }
    let player = host.player(player)?;
    if let Err(refusal) = show_slots(host, player, window, golem, slots) {
        log::warn!("a golem's screen does not show its changed slots: {refusal:?}");
    }
    Some(now.to_vec())
}

fn send(host: &mut dyn ServerHost, player: PlayerRef, golem: u32, view: View) -> bool {
    let Some(sender) = SENDER.get() else {
        return false;
    };
    let mut values = vec![golem.cast_signed()];
    values.extend(view.encode());
    sender.send(host, player, &Shown { values }).is_ok()
}

/// `menu_closed`: the golem works again once nobody has its screen open.
pub fn closed(host: &mut dyn ServerHost, event: &MenuClosedEvent) {
    let golem = {
        let mut open = open_menus();
        let ours = |menu: &Open| menu.player == event.uuid && menu.window == event.window;
        let Some(at) = open.iter().position(ours) else {
            return;
        };
        let golem = open.remove(at).golem;
        if open.iter().any(|menu| menu.golem == golem) {
            return;
        }
        golem
    };
    if let Some(golem) = host.entity(golem) {
        body::resume(host, golem);
    }
}

/// `level_tick_post` on the server: where the golems of the open screens are, and what is new to show.
/// Also shuts the chests of the golems that left.
pub fn tick(host: &mut dyn ServerHost) {
    lid::tick(host);
    let open: Vec<_> = open_menus()
        .iter()
        .map(|menu| {
            let filter = menu.filter.clone();
            (menu.player, menu.window, menu.golem, menu.sent, filter)
        })
        .collect();
    for (uuid, window, id, sent, seen) in open {
        let golem = host.entity(id);
        let at = golem.and_then(|golem| golem.position(host));
        let state = golem.and_then(|golem| body::state(host, golem));
        let view = state.as_ref().map(View::of);
        let filter = golem.zip(state.as_ref()).and_then(|(golem, state)| {
            let slots = rules::usable_slots(state.kind, is_smart(state));
            slots_anew(host, (uuid, window), golem, state.filter(), &seen, slots)
        });
        let new = view.filter(|view| sent != Some(*view)).filter(|&view| {
            let player = host.player(uuid);
            player.is_some_and(|player| send(host, player, id, view))
        });
        let mut menus = open_menus();
        let ours = |menu: &&mut Open| menu.player == uuid && menu.window == window;
        if let Some(menu) = menus.iter_mut().find(ours) {
            // Another part of the level does not know the golem, which is not gone for that.
            let last = menu.level.map(|level| (level, menu.at));
            let holds = last.map(|last| super::held::holds(host, last));
            menu.gone = at.is_none() && super::held::is_gone(menu.gone, holds);
            menu.at = at.unwrap_or(menu.at);
            menu.level = golem.and_then(|golem| golem.level(host)).or(menu.level);
            menu.sent = new.or(menu.sent);
            if let Some(filter) = filter {
                menu.filter = filter;
            }
        }
    }
}

/// `server_stopped`.
pub fn stopped() {
    lid::stopped();
    open_menus().clear();
}

// The screen.

struct GolemMenu(GolemKind, bool);

impl GolemMenu {
    fn sheet(&self) -> &'static str {
        match self.0 {
            GolemKind::Stone => "thaumrust_3:gui/guigolemstone",
            GolemKind::Tallow => "thaumrust_3:gui/guigolemtallow",
            GolemKind::Wood => "thaumrust_3:gui/guigolemwood",
            GolemKind::IronGuardian => "thaumrust_3:gui/guigolemiron",
            _ => "thaumrust_3:gui/guigolemclay",
        }
    }

    /// The frames of the slots only a smart golem has: where they are on the sheet, and where they go.
    fn smart_frames(&self) -> Option<([f32; 4], [f32; 2])> {
        match self.0 {
            _ if !self.1 => None,
            GolemKind::Clay | GolemKind::Stone => Some(([176.0, 40.0, 52.0, 26.0], [124.0, 43.0])),
            GolemKind::Tallow => Some(([208.0, 0.0, 26.0, 26.0], [139.0, 43.0])),
            GolemKind::Wood => Some(([176.0, 72.0, 28.0, 56.0], [138.0, 10.0])),
            _ => None,
        }
    }
}

/// Draws at places counted from the panel's top left.
struct Panel<'a> {
    draw: &'a mut dyn DrawContext,
    origin: [f32; 2],
    sheet: &'static str,
}

impl Panel<'_> {
    fn at(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [self.origin[0] + x, self.origin[1] + y]
    }

    fn part(&mut self, src: [f32; 4], at: [f32; 2], tint: Option<u32>) {
        let [x, y] = self.at(at);
        self.draw
            .sprite(self.sheet, src, [x, y, src[2], src[3]], tint);
    }

    fn text(&mut self, text: &str, at: [f32; 2], argb: u32) {
        let at = self.at(at);
        self.draw.text(text, at, argb, false);
    }

    fn picker(&mut self, x: f32, color: i8, hovered: bool, name_argb: u32) {
        if let Some(rgb) = rules::color_rgb(color) {
            let at = [x + 8.0, rules::PICKER_Y + 1.0];
            self.part([200.0, 0.0, 6.0, 6.0], at, Some(0xFF00_0000 | rgb));
        }
        if hovered {
            let name = rules::color_name(color);
            let half = (self.draw.text_width(name) / 2.0).floor();
            self.text(name, [x + 11.0 - half, -1.0], name_argb);
        }
    }

    fn amount_switch(&mut self, any: bool) {
        let x = if any { 111.0 } else { 106.0 };
        self.part([176.0, 72.0, 5.0, 5.0], [x, 54.0], None);
        let text = rules::amount_text(any);
        let at = self.at([100.0 - self.draw.text_width(text) * 0.5, 55.0]);
        self.draw.text_scaled(text, at, WHITE, false, 0.5);
    }

    fn checks(&mut self, view: &View) {
        for switch in TargetSwitch::ALL {
            let [x, y, w, h] = rules::check(switch);
            let on = if view.targets.has(switch) { 16.0 } else { 0.0 };
            self.part([176.0, on, w, h], [x, y], None);
            let (label, rgb) = rules::check_label(switch);
            self.text(label, [x + 18.0, y + 2.0], 0xFF00_0000 | rgb);
        }
    }
}

#[mod_api::horizon_part]
impl MenuPart for GolemMenu {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        let mut slots: Vec<_> = rules::slots(self.0, self.1)
            .iter()
            .map(|&s| Some(s))
            .collect();
        if slots.is_empty() {
            slots.push(Some(NOWHERE));
        }
        Some(Screen {
            width: rules::SIZE[0],
            height: rules::SIZE[1],
            slots,
            inventory_x: 8.0,
            inventory_y: 84.0,
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let shown = *SHOWN.lock().unwrap_or_else(PoisonError::into_inner);
        let cursor = host.cursor();
        let over = [cursor[0] - event.origin[0], cursor[1] - event.origin[1]];
        let mut panel = Panel {
            draw: &mut *event.draw,
            origin: event.origin,
            sheet: self.sheet(),
        };
        let [w, h] = rules::SIZE;
        panel.part([0.0, 0.0, w, h], [0.0, 0.0], None);
        if let Some((frames, at)) = self.smart_frames() {
            panel.part(frames, at, None);
        }
        let Some((golem, view)) = shown else { return };
        if let Some(x) = rules::picker_x(self.0) {
            let hovered = rules::over_picker(self.0, over);
            panel.picker(x, view.color, hovered, name_color(self.0));
        }
        match self.0 {
            GolemKind::Clay => panel.amount_switch(view.any_amount),
            GolemKind::IronGuardian if self.1 => panel.checks(&view),
            _ => {}
        }
        if let Some(golem) = host.entity(golem) {
            let head = rules::head(self.0, self.1);
            render::in_screen(&mut *panel.draw, golem, event.origin, head);
        }
        let (line, most) = rules::line(self.0, self.1, view.job);
        let lines = rules::wrap(line, most, |text| panel.draw.text_width(text));
        let mut y = 11.0;
        for line in lines {
            panel.text(&line, [40.0, y], GREY);
            y += LINE_HEIGHT;
        }
    }

    fn menu_screen_click(
        &self,
        _: &dyn ClientHost,
        event: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        // Any mouse button, as in the original.
        rules::button_at(self.0, self.1, event.at)
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let player = event.context.player;
        let golem = {
            let open = open_menus();
            // The newest: an older one of the same player is about to close.
            open.iter()
                .rev()
                .find(|menu| menu.player == player)
                .map(|menu| menu.golem)
        };
        let Some(golem) = golem.and_then(|id| host.entity(id)) else {
            return;
        };
        let id = event.context.id;
        let pvp = host.game_rule(PVP) != Ok(GameRuleValue::Bool(false));
        if body::update(host, golem, |state| rules::press(state, id, pvp)) == Some(true) {
            golem.play_sound(host, "minecraft:ui.button.click", 0.2, 0.8);
        }
    }

    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        event.may_place &= event.slot < rules::usable_slots(self.0, self.1);
        // A tallow golem's limit depends on its work, which only the server's slots know.
        if matches!(self.0, GolemKind::Stone | GolemKind::Wood) {
            event.max_stack = event.max_stack.min(1);
        }
    }

    fn blockless_menu_still_valid(
        &self,
        _: &dyn LoopContext,
        event: &mut BlocklessMenuStillValidEvent<'_>,
    ) {
        event.valid &= open_menus().iter().any(|menu| {
            let away = (0..3).map(|i| (event.eye[i] - menu.at[i]).powi(2));
            menu.player == event.player && !menu.gone && away.sum::<f64>() <= REACH_SQ
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::__private::{ModPhase, PhaseOwner};
    use mod_api::testing::{FakeHost, with_mods};
    use rekkit_core::grid::BlockPos;
    use rekkit_core::side::Direction;

    const GOLEM: u32 = 7;
    const COBBLE: &str = "minecraft:cobblestone";
    const BUCKET: &str = "minecraft:bucket";

    /// Stands for a mob's two hands: the fake host has no equipment. Asked before every mod but one that comes
    /// before the game, as the game's own answer is.
    struct Hands;

    impl ResourceHandler<ItemResource> for Hands {
        fn size(&self, _: &mut dyn ServerHost) -> usize {
            panic!("the golem's hands are asked before its filter")
        }

        fn resource(&self, _: &mut dyn ServerHost, _: usize) -> Option<ItemResource> {
            panic!("the golem's hands are read")
        }

        fn amount(&self, _: &mut dyn ServerHost, _: usize) -> u32 {
            panic!("the golem's hands are read")
        }

        fn capacity(&self, _: &mut dyn ServerHost, _: usize, _: &ItemResource) -> u32 {
            panic!("the golem's hands are read")
        }

        fn insert(
            &self,
            _: &mut dyn ServerHost,
            _: &Transaction,
            _: usize,
            _: &ItemResource,
            _: u32,
        ) -> u32 {
            panic!("an item goes into the golem's hands")
        }

        fn extract(
            &self,
            _: &mut dyn ServerHost,
            _: &Transaction,
            _: usize,
            _: &ItemResource,
            _: u32,
        ) -> u32 {
            panic!("an item is taken from the golem's hands")
        }
    }

    struct Equipment;

    impl Hooks for Equipment {
        fn subscribed(&self) -> &'static [Option<HookId>] {
            &[]
        }

        fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
            for kind in GolemKind::ALL {
                r.entity_capability(&ENTITY_ITEMS, &body::entity_id(kind), |_, _, ()| {
                    Some(Box::new(Hands))
                });
            }
        }
    }

    /// The mod with nothing but the slots: all of it would need its every item.
    struct Slots;

    impl Hooks for Slots {
        fn subscribed(&self) -> &'static [Option<HookId>] {
            &[]
        }

        fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
            register_slots(r);
        }
    }

    /// A world with one golem and its slots.
    fn with_golem(kind: GolemKind, core: Core, test: impl FnOnce(&mut dyn ServerHost, EntityRef)) {
        let mods = || {
            vec![
                ModEntry::new("equipment", Box::new(Equipment)),
                ModEntry::new("thaumrust_3", Box::new(Slots)),
            ]
        };
        with_mods(mods().into(), || {
            mod_api::__private::part_tests::install_parts_fixture(&mods()).unwrap();
            let mut fake = FakeHost::new();
            fake.level.entity(GOLEM, &body::entity_id(kind)).living = true;
            fake.resolve_entity_types().unwrap();
            let items = [COBBLE, BUCKET].map(|id| Identifier::parse(id).unwrap());
            fake.registries.resolve_items(items).unwrap();
            let _world = PhaseOwner::scope(ModPhase::World);
            let host: &mut dyn ServerHost = &mut fake;
            let golem = host.entity(GOLEM).unwrap();
            let state = GolemState::new(kind, core, BlockPos::new(0, 0, 0), Direction::Up);
            body::set_state(host, golem, &state);
            test(host, golem);
        });
    }

    /// The slots as a menu gets them.
    fn slots(
        host: &mut dyn ServerHost,
        golem: EntityRef,
    ) -> Capability<dyn ResourceHandler<ItemResource>> {
        golem.capability(host, &ENTITY_ITEMS, ()).unwrap()
    }

    fn item(host: &dyn ServerHost, id: &str) -> ItemResource {
        let key = host.item_key(&Identifier::parse(id).unwrap()).unwrap();
        ItemResource::of(&ItemStack::new(key, 1).unwrap())
    }

    fn insert(host: &mut dyn ServerHost, golem: EntityRef, slot: usize, id: &str, n: u32) -> u32 {
        let slots = slots(host, golem);
        let item = item(host, id);
        host.transaction(|host, tx| Ok::<_, ()>(slots.insert(host, tx, slot, &item, n)))
            .unwrap()
    }

    fn filter(host: &mut dyn ServerHost, golem: EntityRef) -> Vec<Option<(String, u32)>> {
        let state = body::state(host, golem).unwrap();
        let slots = state.filter().iter();
        let held = slots.map(|s| s.as_ref().map(|s| (s.item_id.to_string(), s.count)));
        held.collect()
    }

    #[test]
    fn only_the_stone_golem_names_its_colour_in_grey() {
        assert_eq!(name_color(GolemKind::Stone), 0xFF00_0000 | 14_540_253);
        for kind in [GolemKind::Clay, GolemKind::Tallow] {
            assert_eq!(name_color(kind), 0xFF00_0000 | 16_645_629);
        }
    }

    #[test]
    fn the_first_and_the_last_slot_are_the_filter() {
        with_golem(GolemKind::AdvancedClay, Core::Basic, |host, golem| {
            assert_eq!(insert(host, golem, 0, COBBLE, 16), 16);
            assert_eq!(insert(host, golem, 5, BUCKET, 2), 2);
            let mut expected = vec![None; 6];
            expected[0] = Some((COBBLE.to_owned(), 16));
            expected[5] = Some((BUCKET.to_owned(), 2));
            assert_eq!(filter(host, golem), expected);
            // Another item does not go on top, and what is out is gone from the golem.
            assert_eq!(insert(host, golem, 0, BUCKET, 1), 0);
            let slots = slots(host, golem);
            let cobble = item(host, COBBLE);
            let taken =
                host.transaction(|host, tx| Ok::<_, ()>(slots.extract(host, tx, 0, &cobble, 64)));
            assert_eq!(taken, Ok(16));
            expected[0] = None;
            assert_eq!(filter(host, golem), expected);
        });
    }

    #[test]
    fn a_refused_swap_leaves_the_filter() {
        with_golem(GolemKind::Tallow, Core::Basic, |host, golem| {
            assert_eq!(insert(host, golem, 0, BUCKET, 1), 1);
            let slots = slots(host, golem);
            let (bucket, cobble) = (item(host, BUCKET), item(host, COBBLE));
            // As the engine swaps five on the cursor with the one in the slot.
            let swapped = host.transaction(|host, tx| {
                assert_eq!(slots.extract(host, tx, 0, &bucket, 1), 1);
                match slots.insert(host, tx, 0, &cobble, 5) {
                    5 => Ok(()),
                    _ => Err(()),
                }
            });
            assert_eq!(swapped, Err(()));
            assert_eq!(filter(host, golem), [Some((BUCKET.to_owned(), 1))]);
        });
    }

    #[test]
    fn each_golem_has_its_slots_and_limit() {
        use GolemKind::{AdvancedClay, AdvancedStone, Clay, Stone, Tallow, Wood};
        for (kind, core, size, limit) in [
            (Clay, Core::Basic, 1, 64),
            (Clay, Core::Intelligence, 3, 64),
            (Stone, Core::Basic, 1, 1),
            (Stone, Core::Intelligence, 3, 1),
            (Tallow, Core::Basic, 1, 1),
            (Tallow, Core::Intelligence, 1, 1),
            (Wood, Core::Basic, 0, 0),
            (Wood, Core::Intelligence, 2, 1),
            (AdvancedClay, Core::Basic, 6, 64),
            (AdvancedStone, Core::Basic, 6, 1),
        ] {
            with_golem(kind, core, |host, golem| {
                assert_eq!(slots(host, golem).size(host), size, "{kind:?} {core:?}");
                for slot in 0..size {
                    assert_eq!(insert(host, golem, slot, COBBLE, 64), limit, "{kind:?}");
                }
                assert_eq!(insert(host, golem, size, COBBLE, 64), 0, "{kind:?}");
            });
        }
    }

    /// A shift-click on `n` of an item, in the order in which the engine asks the slots: those that hold it, then
    /// the empty ones. What stays with the player.
    fn shift_in(host: &mut dyn ServerHost, golem: EntityRef, id: &str, n: u32) -> u32 {
        let (slots, item) = (slots(host, golem), item(host, id));
        let mut left = n;
        for merge in [true, false] {
            for slot in 0..slots.size(host) {
                let fits = match slots.resource(host, slot) {
                    Some(held) => merge && held == item,
                    None => !merge,
                };
                if fits && left > 0 {
                    let put = host
                        .transaction(|host, tx| {
                            Ok::<_, ()>(slots.insert(host, tx, slot, &item, left))
                        })
                        .unwrap();
                    left -= put;
                }
            }
        }
        left
    }

    fn counts(host: &mut dyn ServerHost, golem: EntityRef, id: &str) -> Vec<u32> {
        let slots = filter(host, golem).into_iter();
        slots
            .map(|slot| slot.map_or(0, |(held, n)| if held == id { n } else { 0 }))
            .collect()
    }

    #[test]
    fn a_shift_click_fills_the_started_slot_then_the_first_empty_one() {
        with_golem(GolemKind::AdvancedClay, Core::Basic, |host, golem| {
            assert_eq!(insert(host, golem, 0, BUCKET, 1), 1);
            assert_eq!(insert(host, golem, 3, COBBLE, 60), 60);
            assert_eq!(shift_in(host, golem, COBBLE, 10), 0);
            assert_eq!(counts(host, golem, COBBLE), [0, 6, 0, 64, 0, 0]);
            assert_eq!(counts(host, golem, BUCKET), [1, 0, 0, 0, 0, 0]);
        });
    }

    #[test]
    fn a_shift_click_into_full_slots_leaves_the_stack() {
        with_golem(GolemKind::AdvancedClay, Core::Basic, |host, golem| {
            for slot in 0..6 {
                assert_eq!(insert(host, golem, slot, BUCKET, 1), 1);
            }
            assert_eq!(shift_in(host, golem, COBBLE, 10), 10);
            assert_eq!(counts(host, golem, COBBLE), [0; 6]);
        });
    }

    #[test]
    fn a_shift_click_keeps_to_each_golems_slots_and_limit() {
        use GolemKind::{Clay, IronGuardian, Stone, Tallow, Wood};
        for (kind, core, held, left) in [
            (Clay, Core::Basic, vec![5], 0),
            (Clay, Core::Intelligence, vec![5, 0, 0], 0),
            (Stone, Core::Basic, vec![1], 4),
            (Stone, Core::Intelligence, vec![1, 1, 1], 2),
            (Tallow, Core::Basic, vec![1], 4),
            (Wood, Core::Intelligence, vec![1, 1], 3),
        ] {
            with_golem(kind, core, |host, golem| {
                assert_eq!(shift_in(host, golem, COBBLE, 5), left, "{kind:?}");
                assert_eq!(counts(host, golem, COBBLE), held, "{kind:?}");
                // Again: a slot at its limit takes no more.
                if left > 0 {
                    assert_eq!(shift_in(host, golem, COBBLE, 5), 5, "{kind:?}");
                }
            });
        }
        // These two show the player's slots only.
        assert_eq!(rules::usable_slots(Wood, false), 0);
        assert_eq!(rules::usable_slots(IronGuardian, false), 0);
    }

    #[test]
    fn a_shift_click_back_empties_the_slot() {
        with_golem(GolemKind::Clay, Core::Intelligence, |host, golem| {
            assert_eq!(insert(host, golem, 1, COBBLE, 30), 30);
            let (slots, cobble) = (slots(host, golem), item(host, COBBLE));
            // The player had room for 20, and then for the rest.
            for (room, left) in [(20, 10), (64, 0)] {
                host.transaction(|host, tx| Ok::<_, ()>(slots.extract(host, tx, 1, &cobble, room)))
                    .unwrap();
                assert_eq!(counts(host, golem, COBBLE), [0, left, 0]);
            }
        });
    }
}
