//! Glue for the arcane, infusion and crucible recipe types: declares them, has
//! them sent to the clients, and keeps the [`RecipeBook`] made of them.

use std::sync::{Arc, RwLock};

use mod_api::*;
use tc::recipes::book::{RecipeBook, TYPES};

type Cache = RwLock<Option<Arc<RecipeBook>>>;

/// The server's and the client's book; `None` until the first look after a
/// change. In single player both are in one process and can differ.
static SERVER: Cache = RwLock::new(None);
static CLIENT: Cache = RwLock::new(None);

pub fn register(r: &mut dyn Registrar) {
    for kind in TYPES {
        r.register_recipe_type(kind);
        r.register_raw_recipe_serializer(kind, kind);
    }
}

/// The recipes in force on the server.
pub fn server_book(host: &dyn Host) -> Arc<RecipeBook> {
    cached(&SERVER, host)
}

/// The recipes the server sent this client.
pub fn client_book(host: &dyn Host) -> Arc<RecipeBook> {
    cached(&CLIENT, host)
}

fn cached(cache: &Cache, host: &dyn Host) -> Arc<RecipeBook> {
    if let Some(book) = cache.read().ok().and_then(|book| book.clone()) {
        return book;
    }
    let book = Arc::new(load(host));
    if let Ok(mut cache) = cache.write() {
        *cache = Some(book.clone());
    }
    book
}

fn load(host: &dyn Host) -> RecipeBook {
    let kinds = TYPES.map(|kind| host.recipes_of_type(kind));
    let recipes = kinds.iter().flat_map(|recipes| recipes.iter());
    let (book, refused) = RecipeBook::load(recipes.map(|recipe| (&*recipe.id, &*recipe.json)));
    for (id, why) in refused {
        log::error!("thaumrust_3: recipe {id} is left out: {why}");
    }
    book
}

fn forget(cache: &Cache) {
    if let Ok(mut cache) = cache.write() {
        *cache = None;
    }
}

/// For `tags_updated`: the data packs were loaded, or a client joined.
pub fn data_changed() {
    forget(&SERVER);
    forget(&CLIENT);
}

/// For `recipes_received`.
pub fn received() {
    forget(&CLIENT);
}

/// For `datapack_sync`: the worktable, the altar and the book show recipes.
pub fn sync(event: &mut DatapackSyncEvent<'_>) {
    event.recipe_types.extend(TYPES.map(str::to_owned));
}
