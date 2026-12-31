//! The soldering iron (`ItemInventorySolderingIron`) and the infuser (`ItemInventoryInfuser`):
//! screens of six slots held in the item.

use super::farms::{self, Tab};
use fo::circuits::{Board, Circuit, Layout, Socket, sockets};
use mod_api::*;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_hooks::bridge::custom_data;
use rekkit_hooks::page::Page;
use rekkit_hooks::{component_text, game};
use std::collections::BTreeMap;
use std::sync::Mutex;

const SLOTS: usize = 6;
/// The blank board or the mead, what it becomes, and the first of four ingredients.
const INPUT: usize = 0;
const OUTPUT: usize = 1;
const FIRST: usize = 2;
const BACK: [f32; 4] = [12.0, 10.0, 12.0, 18.0];
const FORWARD: [f32; 4] = [130.0, 10.0, 12.0, 18.0];
const BOARD_PREFIX: &str = "forestry:circuit_board_";
const MEAD_PREFIX: &str = "forestry:beverage_";
const SEASONED: &str = "forestry:beverage_mead_curative";
/// (ingredient, its row's text, the custom data it leaves, the effect's tooltip).
const MIXTURES: [(&str, &str, &str, &str); 2] = [
    (
        "forestry:pollen_cluster",
        "Strong Curative",
        "strong_antidote",
        "Antidote III",
    ),
    (
        "forestry:crystalline_pollen_cluster",
        "Weak Curative",
        "weak_antidote",
        "Antidote II",
    ),
];

#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Iron,
    Infuser,
}

impl Tool {
    fn id(self) -> &'static str {
        match self {
            Self::Iron => "forestry:soldering_iron",
            Self::Infuser => "forestry:infuser",
        }
    }
}

#[derive(Clone, Copy)]
struct Open {
    window: i32,
    hand: Hand,
    layout: u8,
}

/// The screen each player last opened; the iron's layout is not kept past it.
static OPEN: Mutex<BTreeMap<u128, Open>> = Mutex::new(BTreeMap::new());

pub fn register(r: &mut dyn Registrar) {
    for tool in [Tool::Iron, Tool::Infuser] {
        let key = r.item_key(tool.id());
        r.item_container(&key, |_: &dyn Host| Some(SLOTS as u32));
        r.item_part(key, tool);
        r.menu_part(tool.id(), tool);
    }
}

fn last(player: u128) -> Option<Open> {
    OPEN.lock().ok()?.get(&player).copied()
}

fn open(
    host: &mut dyn ServerHost,
    player: u128,
    tool: Tool,
    hand: Hand,
    layout: u8,
    replace: MenuReplace,
) -> Option<()> {
    let id = tool.id();
    let found = host.player(player)?;
    let menu = host
        .menu_keys()
        .into_iter()
        .find(|key| key.id(host) == id)?;
    let title = Text::translate(format!("item.{}", id.replace(':', ".")), Vec::new());
    let window = found.open_mod_menu(host, menu, title, vec![layout], None, replace);
    let window = window.ok().flatten()?;
    let places = (0..SLOTS).map(|slot| MenuSlotPlace::HeldItem { hand, slot });
    if let Err(error) = found.back_mod_menu_slots(host, window, places.collect()) {
        log::error!("{id} did not open: {error:?}");
        host.close_menu(player);
        return None;
    }
    let now = Open {
        window,
        hand,
        layout,
    };
    OPEN.lock().ok()?.insert(player, now);
    Some(())
}

/// Whether a tube makes a circuit in the player's layout; a client that does not know it takes any.
fn is_tube(player: Option<u128>, item: &str) -> bool {
    let open = player.and_then(last);
    match open.and_then(|open| Layout::ALL.get(usize::from(open.layout))) {
        Some(layout) => Circuit::from_tube(*layout, item).is_some(),
        None => Layout::ALL
            .into_iter()
            .any(|layout| Circuit::from_tube(layout, item).is_some()),
    }
}

/// The circuit each tube row makes, no more of one than its limit.
fn circuits(layout: Layout, tubes: [Option<String>; 4]) -> [Option<Circuit>; 4] {
    let mut made: [Option<Circuit>; 4] = [None; 4];
    for (row, tube) in tubes.into_iter().enumerate() {
        let circuit = tube.and_then(|tube| Circuit::from_tube(layout, &tube));
        made[row] = circuit.filter(|new| {
            let placed = made.iter().flatten().filter(|old| *old == new);
            placed.count() < new.limit()
        });
    }
    made
}

fn engine(host: &dyn Host, held: &Held) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse(&held.item_id).ok()?)?;
    game::build(key, &super::loose(held))
}

/// `onSlotClick`: a board whose sockets all have a circuit is soldered.
fn solder(host: &dyn Host, event: &mut MenuSlotChangedEvent<'_>) -> Option<()> {
    let slot = |at| event.context.slot(MenuContainer::Main, at);
    if slot(OUTPUT).is_some() {
        return None;
    }
    let item = slot(INPUT)?.item().id(host).to_string();
    let open = last(event.context.player?)?;
    let layout = *Layout::ALL.get(usize::from(open.layout))?;
    let tubes = std::array::from_fn(|i| Some(slot(FIRST + i)?.item().id(host).to_string()));
    let circuits = circuits(layout, tubes);
    if circuits.iter().flatten().count() != sockets(&item)? {
        return None;
    }
    let board = Board {
        item,
        layout,
        circuits,
    };
    let made = engine(host, &super::circuits::item(&board))?;
    event.writes.push(MenuSlotWrite::new(INPUT, None));
    event.writes.push(MenuSlotWrite::new(OUTPUT, Some(made)));
    for (row, _) in circuits.iter().enumerate().filter(|(_, c)| c.is_some()) {
        event.writes.push(MenuSlotWrite::new(FIRST + row, None));
    }
    Some(())
}

/// The components of a mead with these effects.
fn seasoned_components(effects: &[&str]) -> Option<String> {
    let mut data = Compound::default();
    for key in effects {
        data.insert((*key).into(), Tag::String("1".into()));
    }
    let mut all = Compound::default();
    all.insert("minecraft:custom_data".into(), Tag::Compound(data));
    component_text::write(&all)
}

/// A seasoned mead cures poison: the strong one always, the weak one every other time.
pub fn drunk(host: &mut dyn ServerHost, stack: &ItemStack) {
    if !stack.item().id(host).starts_with(MEAD_PREFIX) {
        return;
    }
    let data = custom_data(stack);
    let even = host
        .acting_player()
        .and_then(|player| player.level(host))
        .and_then(|level| level.game_time(host))
        .is_some_and(|time| time % 2 == 0);
    if !data.contains_key(MIXTURES[0].2) && !(data.contains_key(MIXTURES[1].2) && even) {
        return;
    }
    let living = host.acting_player().and_then(|player| {
        let level = player.level(host)?;
        host.living(level.entity_by_uuid(host, EntityUuid(player.uuid()))?)
    });
    if let Some((living, poison)) = living.zip(host.effect_key("minecraft:poison")) {
        living.remove_effect(host, poison);
    }
}

/// `InfuserMixtureManager.getSeasoned`: the mead takes on each ingredient's effect, one of each used.
fn season(host: &dyn Host, event: &mut MenuSlotChangedEvent<'_>) -> Option<()> {
    let slot = |at| event.context.slot(MenuContainer::Main, at);
    if slot(OUTPUT).is_some() {
        return None;
    }
    let mead = slot(INPUT)?;
    if !mead.item().id(host).starts_with(MEAD_PREFIX) {
        return None;
    }
    let had = custom_data(mead);
    let mut used = Vec::new();
    let mut effects = Vec::new();
    for (ingredient, _, key, _) in MIXTURES {
        let at = (FIRST..SLOTS)
            .find(|&at| slot(at).is_some_and(|stack| stack.item().id(host) == ingredient));
        used.extend(at);
        if at.is_some() || had.contains_key(key) {
            effects.push(key);
        }
    }
    if used.is_empty() {
        return None;
    }
    let mut made = Held::new(SEASONED, 1);
    made.extra = seasoned_components(&effects);
    let made = engine(host, &made)?;
    // One less of a slot's stack.
    let less = |at| {
        let mut stack = slot(at)?.clone();
        let count = stack.count().checked_sub(1).filter(|count| *count > 0)?;
        stack.set_count(count).ok().map(|()| stack)
    };
    used.push(INPUT);
    for at in used {
        event.writes.push(MenuSlotWrite::new(at, less(at)));
    }
    event.writes.push(MenuSlotWrite::new(OUTPUT, Some(made)));
    Some(())
}

/// What a soldered board or a seasoned mead says of itself.
pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    const GREY: u32 = 0xFFAA_AAAA;
    let item = event.stack.item().id(host).to_string();
    if item.starts_with(MEAD_PREFIX) {
        let data = custom_data(event.stack);
        for (_, _, key, line) in MIXTURES {
            if data.contains_key(key) {
                event.lines.push((Text::literal(line), GREY));
            }
        }
    }
    if item.starts_with("forestry:electron_tube_") {
        tube_tooltip(host, event, &item);
        return;
    }
    let data = custom_data(event.stack);
    let Some(board) = Board::read(&item, |key| data.get(key).cloned()) else {
        return;
    };
    for line in super::circuits::lines(&board) {
        event.lines.push((Text::literal(line), GREY));
    }
}

/// The circuits a tube makes in each layout, while shift is held (`ItemElectronTube.func_77624_a`).
fn tube_tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>, tube: &str) {
    const GREY: u32 = 0xFFAA_AAAA;
    const WHITE: u32 = 0xFFFF_FFFF;
    let made: Vec<_> = Layout::ALL
        .into_iter()
        .filter_map(|layout| Some((layout, Circuit::from_tube(layout, tube)?)))
        .collect();
    let mut say = |line: String, colour| event.lines.push((Text::literal(line), colour));
    if made.is_empty() {
        say("<No effect>".into(), GREY);
    } else if !super::bees_items::shift_down(host) {
        say("<Hold shift for details>".into(), GREY);
    } else {
        for (layout, circuit) in made {
            say(layout.name().into(), WHITE);
            say(circuit.name().into(), GREY);
            for line in circuit.tooltip() {
                say(format!(" - {line}"), GREY);
            }
        }
    }
}

/// The layout the open screen was sent.
fn shown(host: &dyn ClientHost) -> Layout {
    let data = host.screen_extra_data();
    let at = data.and_then(|data| data.first().copied()).unwrap_or(0);
    Layout::ALL[usize::from(at) % Layout::ALL.len()]
}

/// The item in a slot of the open screen.
fn in_slot(host: &dyn ClientHost, at: usize) -> Option<String> {
    let stack = host.screen_menu()?.slot(host, at)??;
    Some(stack.item().id(host).to_string())
}

/// `getErrorStates`: what keeps the iron from soldering, as tabs beside its screen.
fn troubles(host: &dyn ClientHost) -> Vec<Tab> {
    const NO_BOARD: (u8, &str, &str) = (8, "forestry:item/circuit_board_0", "Board Missing");
    const NO_LAYOUT: (u8, &str, &str) = (9, "forestry:item/soldering_iron", "No Layouts Found");
    const MISMATCH: (u8, &str, &str) = (10, "forestry:item/electron_tube_0", "Layout Mismatch");
    let error = match in_slot(host, INPUT).and_then(|board| sockets(&board)) {
        None => Some(NO_BOARD),
        Some(sockets) => {
            let tubes: [_; 4] = std::array::from_fn(|row| in_slot(host, FIRST + row));
            if tubes.iter().take(sockets).flatten().count() != sockets {
                Some(MISMATCH)
            } else {
                let made = circuits(shown(host), tubes);
                (made.iter().flatten().count() != sockets).then_some(NO_LAYOUT)
            }
        }
    };
    farms::error_tabs(error.into_iter())
}

/// `GuiSolderingIron`: the layout's name, and what each tube row would make.
fn draw_iron(host: &dyn ClientHost, sheet: &mut Page<'_>) {
    const INK: u32 = 0x40_4040;
    const SIDES: [&str; 4] = ["North", "East", "South", "West"];
    let layout = shown(host);
    sheet.title(layout.name(), 154.0, 16.0);
    sheet.button(BACK, "<");
    sheet.button(FORWARD, ">");
    for (row, side) in SIDES.into_iter().enumerate() {
        let tube = in_slot(host, FIRST + row);
        let y = 36.0 + 20.0 * row as f32;
        let text = match tube.as_deref().and_then(|t| Circuit::from_tube(layout, t)) {
            Some(circuit) => format!("{} ({})", circuit.name(), circuit.limit()),
            None => "(No effect)".to_string(),
        };
        sheet.text(&text, [32.0, y], INK);
        if tube.is_none() && layout.socket() == Socket::Farm {
            sheet.text(side, [17.0, y], INK);
        }
    }
}

/// `GuiInfuser`: what each ingredient row adds.
fn draw_infuser(host: &dyn ClientHost, sheet: &mut Page<'_>) {
    for row in 0..SLOTS - FIRST {
        let item = in_slot(host, FIRST + row);
        let known = MIXTURES
            .iter()
            .find(|mixture| item.as_deref() == Some(mixture.0));
        let text = known.map_or("(No effect)", |mixture| mixture.1);
        sheet.text(text, [32.0, 16.0 + 20.0 * row as f32], 0x40_4040);
    }
}

#[mod_api::horizon_part]
impl ItemPart for Tool {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let first = MenuReplace::CloseFirst;
        open(host, event.player, *self, event.hand, 0, first)?;
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl MenuPart for Tool {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if !matches!(event.container, MenuContainer::Main) {
            return;
        }
        let item = event.stack.item().id(host).to_string();
        event.may_place &= match (self, event.slot) {
            (_, OUTPUT) => false,
            (Self::Iron, INPUT) => item.starts_with(BOARD_PREFIX),
            (Self::Iron, _) => is_tube(event.context.player, &item),
            (Self::Infuser, INPUT) => item.starts_with(MEAD_PREFIX),
            (Self::Infuser, _) => MIXTURES.iter().any(|mixture| mixture.0 == item),
        };
        // The iron's slots hold one each.
        if *self == Self::Iron {
            event.max_stack = 1;
        }
    }

    fn menu_slot_changed(&self, host: &dyn Host, event: &mut MenuSlotChangedEvent<'_>) {
        match self {
            Self::Iron => solder(host, event),
            Self::Infuser => season(host, event),
        };
    }

    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        // The output's and the first ingredient's height, the panel's and the inventory's.
        let (out, top, height, inventory) = match self {
            Self::Iron => (92.0, 32.0, 205.0, 123.0),
            Self::Infuser => (72.0, 12.0, 185.0, 103.0),
        };
        let rows = (0..4).map(|row| Some([12.0, top + 20.0 * row as f32]));
        Some(Screen {
            width: 176.0,
            height,
            slots: [Some([152.0, 12.0]), Some([152.0, out])]
                .into_iter()
                .chain(rows)
                .collect(),
            inventory_x: 8.0,
            inventory_y: inventory,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        match self {
            Self::Iron => {
                let size = [176.0, 205.0];
                let mut sheet = Page::new(event.draw, event.origin, "forestry:gui/solder", size);
                draw_iron(host, &mut sheet);
                for tab in troubles(host) {
                    tab.draw(&mut sheet);
                }
            }
            Self::Infuser => {
                let size = [176.0, 185.0];
                let mut sheet = Page::new(event.draw, event.origin, "forestry:gui/infuser", size);
                draw_infuser(host, &mut sheet);
            }
        }
    }

    fn menu_screen_tooltip(&self, host: &dyn ClientHost, event: &mut MenuScreenTooltipEvent<'_>) {
        if *self == Self::Iron {
            let tabs = troubles(host).into_iter();
            let over = tabs.filter(|tab| tab.holds(event.at));
            event.lines.extend(over.map(|tab| tab.tooltip));
        }
    }

    fn menu_screen_click(
        &self,
        host: &dyn ClientHost,
        event: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        if *self != Self::Iron {
            return None;
        }
        if let Some(tab) = troubles(host).iter().find(|tab| tab.holds(event.at)) {
            tab.toggle();
            // A button no layout has: the click stays off the world outside the screen.
            return Some(100);
        }
        let [x, y] = event.at;
        let hit = |[left, top, w, h]: [f32; 4]| {
            (left..left + w).contains(&x) && (top..top + h).contains(&y)
        };
        [BACK, FORWARD]
            .into_iter()
            .position(hit)
            .map(|button| button as i32)
    }

    /// The screen opens again in the next layout round.
    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let player = event.context.player;
        let Some(now) = last(player).filter(|_| *self == Self::Iron) else {
            return;
        };
        // A stale window: another menu is up.
        let menu = host.menu(player, now.window);
        let kind = menu.and_then(|menu| menu.kind(host).flatten());
        if kind.is_none_or(|kind| kind != self.id()) {
            return;
        }
        let count = Layout::ALL.len() as u8;
        let next = match event.context.id {
            0 => (now.layout + count - 1) % count,
            1 => (now.layout + 1) % count,
            _ => return,
        };
        let stay = MenuReplace::InPlace;
        open(host, player, *self, now.hand, next, stay);
    }
}
