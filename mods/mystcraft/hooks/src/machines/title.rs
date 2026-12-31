use super::{Kind, REACH, TITLE_LIMIT, id_of, kind_of, set_title};
use ex::block_entities::page_binder::AGE_BOOK;
use ex::block_entities::writing_desk::{LINK_BOOK, NOTEBOOK};
use mod_api::client::widgets::{Outcome, TextField, WidgetId, Widgets};
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::bridge;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

static TO_SERVER: OnceLock<ToServer<Rename>> = OnceLock::new();

static OPEN: Mutex<Option<View>> = Mutex::new(None);

static PENDING: Mutex<Option<Rename>> = Mutex::new(None);

#[derive(PayloadCodec)]
struct Rename {
    x: i32,
    y: i32,
    z: i32,
    name: String,
}

struct View {
    place: [i32; 3],
    kind: Kind,
    widgets: Widgets,
    name: WidgetId,
}

fn field(kind: Kind) -> [f32; 4] {
    match kind {
        Kind::Desk => [62.0, 124.0, 110.0, 14.0],
        Kind::Binder => [30.0, 30.0, 120.0, 14.0],
        Kind::Link => [8.0, 20.0, 70.0, 14.0],
    }
}

impl View {
    fn new(kind: Kind, place: [i32; 3]) -> Self {
        let mut widgets = Widgets::new();
        let name = widgets.add_text_field(TextField::new(field(kind), TITLE_LIMIT));
        Self {
            place,
            kind,
            widgets,
            name,
        }
    }

    fn typed_name(&self) -> &str {
        self.widgets
            .text_field(self.name)
            .map_or("", TextField::value)
    }
}

fn screen(host: &dyn ClientHost) -> Option<(&'static str, [i32; 3])> {
    let id = host.screen_menu()?.kind(host)??;
    let kind = kind_of(&id)?;
    Some((kind.id(), host.screen_pos()?))
}

fn sync(host: &dyn ClientHost) -> MutexGuard<'static, Option<View>> {
    let shown = screen(host);
    let mut open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
    if open.as_ref().map(|view| (view.kind.id(), view.place)) != shown {
        if let Some(closed) = open.take() {
            send(&closed);
        }
        *open = shown.and_then(|(id, place)| Some(View::new(kind_of(id)?, place)));
    }
    open
}

fn send(view: &View) {
    let name = view.typed_name().trim();
    if name.is_empty() {
        return;
    }
    let [x, y, z] = view.place;
    if let Ok(mut pending) = PENDING.lock() {
        *pending = Some(Rename {
            x,
            y,
            z,
            name: name.to_owned(),
        });
    }
}

pub fn flush(host: &mut dyn ClientHost) {
    let next = PENDING.lock().ok().and_then(|mut pending| pending.take());
    if let (Some(msg), Some(to_server)) = (next, TO_SERVER.get()) {
        let _ = to_server.send(host, &msg);
    }
}

pub fn press(host: &dyn ClientHost, at: [f32; 2], button: i32) -> bool {
    let mut open = sync(host);
    let Some(view) = open.as_mut() else {
        return false;
    };
    let local = field(view.kind);
    let Some(rect) = view.widgets.text_field(view.name).map(|text| text.rect) else {
        return false;
    };
    let on_window = [0, 1].map(|axis| at[axis] - local[axis] + rect[axis]);
    !matches!(
        view.widgets.mouse_pressed(host, on_window, button, 0),
        Outcome::Ignored
    )
}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
    let mut open = sync(host);
    let Some(view) = open.as_mut() else {
        return;
    };
    let local = field(view.kind);
    if let Some(text) = view.widgets.text_field_mut(view.name) {
        text.rect = [
            event.origin[0] + local[0],
            event.origin[1] + local[1],
            local[2],
            local[3],
        ];
    }
    let _ = view.widgets.draw(event.draw, host, [f32::MIN; 2]);
}

pub fn key(host: &dyn ClientHost, key: &str, modifiers: u32) -> bool {
    let mut open = sync(host);
    let Some(view) = open.as_mut() else {
        return false;
    };
    if view.widgets.focused().is_none() {
        return false;
    }
    if let Outcome::Submitted(_) = view.widgets.key_pressed(host, key, modifiers) {
        view.widgets.set_focus(host, None);
        send(view);
    }
    true
}

pub fn typed(host: &dyn ClientHost, c: char) -> bool {
    let mut open = sync(host);
    let Some(view) = open.as_mut() else {
        return false;
    };
    if view.widgets.focused().is_none() {
        return false;
    }
    view.widgets.char_typed(host, c);
    true
}

fn near_open_menu(host: &mut dyn ServerHost, uuid: u128, pos: [i32; 3]) -> bool {
    let Some(block) = Game::new(host).map(|game| game.native_block(pos)) else {
        return false;
    };
    let Some(player) = host.player(uuid) else {
        return false;
    };
    let Some(at) = player.entity().position(&*host) else {
        return false;
    };
    let open = player
        .container_menu(&*host)
        .and_then(|menu| menu.kind(&*host))
        .flatten();
    let far: f64 = (0..3)
        .map(|i| (at[i] - f64::from(pos[i]) - 0.5).powi(2))
        .sum();
    open.as_deref() == kind_of(&block).map(Kind::id) && far <= REACH * REACH
}

pub fn rename(host: &mut dyn ServerHost, uuid: u128, pos: [i32; 3], name: &str) -> bool {
    if name.trim().is_empty() || name.chars().count() > TITLE_LIMIT {
        return false;
    }
    if !near_open_menu(host, uuid, pos) {
        return false;
    }
    let kind = {
        let Some(game) = Game::new(host) else {
            return false;
        };
        kind_of(&game.native_block(pos))
    };
    match kind {
        Some(Kind::Binder) => set_title(host, pos, name),
        Some(kind) => rename_book(host, pos, kind, name).is_some(),
        None => false,
    }
}

fn rename_book(host: &mut dyn ServerHost, pos: [i32; 3], kind: Kind, name: &str) -> Option<()> {
    let mut game = Game::new(host)?;
    let stack = game.item_slots(pos).into_iter().next()??;
    let id = id_of(stack.item())?;
    let allowed = match kind {
        Kind::Desk => id == NOTEBOOK || id == AGE_BOOK,
        _ => id == LINK_BOOK,
    };
    if !allowed {
        return None;
    }
    let mut renamed = stack.clone();
    bridge::set_custom_data(&mut renamed, &bridge::custom_data(&stack), Some(name));
    game.set_item_slot(pos, 0, Some(renamed)).then_some(())
}

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut version = payloads.registrar("1");
    let to_server = version.play_to_server_typed::<Rename>(
        PayloadId("mystcraft:machine_rename".to_owned()),
        |msg, context| {
            let uuid = context
                .player()
                .map_err(|error| format!("{error:?}"))?
                .uuid();
            let host = context
                .server_host()
                .map_err(|error| format!("{error:?}"))?;
            let _ = rename(host, uuid, [msg.x, msg.y, msg.z], &msg.name);
            Ok(())
        },
    );
    let _ = TO_SERVER.set(to_server);
}
