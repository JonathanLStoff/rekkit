use super::{rename, tool_station};
use ex::crafting::NAME_LIMIT;
use mod_api::client::widgets::{Outcome, TextField, WidgetId, Widgets};
use mod_api::*;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

static TO_SERVER: OnceLock<ToServer<Rename>> = OnceLock::new();

static OPEN: Mutex<Option<View>> = Mutex::new(None);

static PENDING: Mutex<Option<Rename>> = Mutex::new(None);

const FIELD: [f32; 4] = [8.0, 4.0, 160.0, 12.0];

#[derive(PayloadCodec)]
struct Rename {
    x: i32,
    y: i32,
    z: i32,
    name: String,
}

struct View {
    place: [i32; 3],
    block: String,
    widgets: Widgets,
    name: WidgetId,
}

impl View {
    fn new(block: String, place: [i32; 3]) -> Self {
        let mut widgets = Widgets::new();
        let name = widgets.add_text_field(TextField::new(FIELD, NAME_LIMIT));
        Self {
            place,
            block,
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

fn screen(host: &dyn ClientHost) -> Option<(String, [i32; 3])> {
    let id = host.screen_menu()?.kind(host)??;
    let block: &str = &id;
    if block != tool_station::STATION_BLOCK && block != tool_station::FORGE_BLOCK {
        return None;
    }
    Some((block.to_owned(), host.screen_pos()?))
}

fn sync(host: &dyn ClientHost) -> MutexGuard<'static, Option<View>> {
    let shown = screen(host);
    let mut open = OPEN.lock().unwrap_or_else(PoisonError::into_inner);
    let same = match (open.as_ref(), shown.as_ref()) {
        (Some(view), Some((block, place))) => view.block == *block && view.place == *place,
        (None, None) => true,
        _ => false,
    };
    if !same {
        if let Some(closed) = open.take() {
            send(&closed);
        }
        *open = shown.map(|(block, place)| View::new(block, place));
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
    let Some(rect) = view.widgets.text_field(view.name).map(|text| text.rect) else {
        return false;
    };
    let on_window = [0, 1].map(|axis| at[axis] - FIELD[axis] + rect[axis]);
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
    if let Some(text) = view.widgets.text_field_mut(view.name) {
        text.rect = [
            event.origin[0] + FIELD[0],
            event.origin[1] + FIELD[1],
            FIELD[2],
            FIELD[3],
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

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut version = payloads.registrar("1");
    let to_server = version.play_to_server_typed::<Rename>(
        PayloadId("tconstruct:table_rename".to_owned()),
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
