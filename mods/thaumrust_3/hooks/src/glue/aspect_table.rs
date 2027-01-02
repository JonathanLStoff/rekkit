use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};

use ::serde_json::{Value, json};
use mod_api::*;
use tc::aspects::objects_mods;
use tc::aspects::table::{AspectTable, Facts};
use tc::net::{TableParts, table_messages};

use super::{derived_aspects, net};

static TABLE: RwLock<Option<Arc<AspectTable>>> = RwLock::new(None);

static ROWS: RwLock<Option<Arc<Vec<u8>>>> = RwLock::new(None);

static SENT: RwLock<Option<Arc<AspectTable>>> = RwLock::new(None);

static ARRIVING: Mutex<TableParts> = Mutex::new(TableParts::new());

static JOINED: Mutex<Option<HashSet<u128>>> = Mutex::new(None);

fn read<T>(from: &RwLock<Option<Arc<T>>>) -> Option<Arc<T>> {
    from.read().unwrap_or_else(PoisonError::into_inner).clone()
}

fn write<T>(to: &RwLock<Option<Arc<T>>>, value: Option<Arc<T>>) {
    *to.write().unwrap_or_else(PoisonError::into_inner) = value;
}

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn server_table() -> Arc<AspectTable> {
    read(&TABLE).unwrap_or_default()
}

pub fn client_table() -> Arc<AspectTable> {
    read(&SENT).or_else(|| read(&TABLE)).unwrap_or_default()
}

pub struct GameFacts<'a>(pub &'a dyn Host);

impl Facts for GameFacts<'_> {
    fn in_tag(&self, item: &str, tag: &str) -> bool {
        let found = || {
            let item = self.0.item_key(&Identifier::parse(item).ok()?)?;
            let tags = self.0.tags();
            tags.is_in_tag(item, tags.key(&Identifier::parse(tag).ok()?)?)
        };
        found().unwrap_or(false)
    }
}

pub fn object(compound: &Compound) -> Value {
    let entries = compound.iter();
    Value::Object(
        entries
            .map(|(k, v)| (String::from_utf16_lossy(&k.0), value(v)))
            .collect(),
    )
}

pub fn value(tag: &Tag) -> Value {
    match tag {
        Tag::End => Value::Null,
        Tag::Byte(v) => json!(v),
        Tag::Short(v) => json!(v),
        Tag::Int(v) => json!(v),
        Tag::Long(v) => json!(v),
        Tag::Float(v) => json!(f32::from_bits(*v)),
        Tag::Double(v) => json!(f64::from_bits(*v)),
        Tag::ByteArray(v) => json!(v),
        Tag::String(v) => json!(String::from_utf16_lossy(&v.0)),
        Tag::List(v) => v.iter().map(value).collect(),
        Tag::Compound(v) => object(v),
        Tag::IntArray(v) => json!(v),
        Tag::LongArray(v) => json!(v),
    }
}

struct Loader;

impl ServerReloadListener for Loader {
    fn prepare(
        &self,
        context: &ServerReloadContext,
    ) -> Result<Box<dyn ReloadApply>, ReloadResourceError> {
        let mut table = base_table();
        let mut rows: Vec<Value> = Vec::new();
        for id in context.list() {
            if !id.to_string().starts_with("thaumrust_3:") {
                continue;
            }
            let Some(bytes) = context.read(id) else {
                continue;
            };
            match table.load(bytes) {
                Ok(()) => {
                    rows.extend(::serde_json::from_slice::<Vec<Value>>(bytes).unwrap_or_default());
                }
                Err(why) => {
                    log::error!("thaumrust_3: item_aspects file {id} is left out: {why}");
                }
            }
        }
        let table = Arc::new(table);
        let rows = Arc::new(Value::Array(rows).to_string().into_bytes());
        Ok(<dyn ReloadApply>::new(move || {
            write(&TABLE, Some(table));
            write(&ROWS, Some(rows));
            write(&SENT, None);
            derived_aspects::forget();
        }))
    }
}

fn base_table() -> AspectTable {
    let mut table = AspectTable::new();
    if let Err(why) = objects_mods::add_to(&mut table) {
        log::error!("thaumrust_3: no aspects of other mods' items: {why}");
    }
    table
}

pub fn logged_in(host: &mut dyn ServerHost, event: &PlayerLoggedInEvent<'_>) {
    lock(&JOINED).get_or_insert_default().insert(event.player);
    if let Some(player) = host.player(event.player) {
        send(host, player);
    }
}

pub fn sync(host: &mut dyn ServerHost, event: &DatapackSyncEvent<'_>) {
    let uuid = event.player.uuid();
    let joined = lock(&JOINED)
        .as_ref()
        .is_some_and(|all| all.contains(&uuid));
    if joined {
        send(host, event.player);
    }
}

fn send(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(rows) = read(&ROWS) else { return };
    let Ok(messages) = table_messages(&rows) else {
        log::warn!("thaumrust_3: too many item aspects to send");
        return;
    };
    for message in &messages {
        net::to_player(host, player, message);
    }
}

pub fn logged_out(event: &PlayerLoggedOutEvent<'_>) {
    lock(&JOINED).get_or_insert_default().remove(&event.player);
}

pub fn stopped() {
    *lock(&JOINED) = None;
    derived_aspects::forget();
}

pub fn receive(part: u8, last: bool, bytes: &[u8]) {
    let Some(rows) = lock(&ARRIVING).add(part, last, bytes) else {
        return;
    };
    let mut table = base_table();
    match table.load(&rows) {
        Ok(()) => {
            write(&SENT, Some(Arc::new(table)));
            derived_aspects::forget();
        }
        Err(why) => log::warn!("thaumrust_3: the server's item aspects are ignored: {why}"),
    }
}

pub fn disconnected() {
    write(&SENT, None);
    derived_aspects::forget();
}

pub fn add_listener(event: &mut AddServerReloadListenersEvent<'_>) {
    let (Ok(id), Ok(files)) = (
        Identifier::parse("thaumrust_3:item_aspects"),
        FileToIdConverter::json("item_aspects"),
    ) else {
        return;
    };
    if let Err(why) = event.listeners.add_listener(id, files, Arc::new(Loader)) {
        log::error!("thaumrust_3: no item aspects: {why}");
    }
}
