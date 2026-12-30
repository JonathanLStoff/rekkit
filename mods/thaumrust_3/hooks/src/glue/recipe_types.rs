use std::sync::{Arc, RwLock};

use ::serde_json::Value;
use mod_api::*;
use tc::recipes::book::{RecipeBook, TYPES};

type Cache = RwLock<Option<Arc<RecipeBook>>>;

static SERVER: Cache = RwLock::new(None);
static CLIENT: Cache = RwLock::new(None);

pub fn register(r: &mut dyn Registrar) {
    for kind in TYPES {
        r.register_recipe_type(kind);
        r.register_raw_recipe_serializer(kind, kind);
    }
}

pub fn server_book(host: &dyn Host) -> Arc<RecipeBook> {
    cached(&SERVER, host)
}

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

pub fn own_json(file: &impl ToString) -> Value {
    ::serde_json::from_str(&file.to_string()).unwrap_or_default()
}

fn load(host: &dyn Host) -> RecipeBook {
    let kinds = TYPES.map(|kind| host.recipes_of_type(kind));
    let recipes = kinds.iter().flat_map(|recipes| recipes.iter());
    let files: Vec<(&str, Value)> = recipes
        .map(|recipe| (&*recipe.id, own_json(&*recipe.json)))
        .collect();
    let (book, refused) = RecipeBook::load(files.iter().map(|(id, file)| (*id, file)));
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

pub fn data_changed() {
    forget(&SERVER);
    forget(&CLIENT);
}

pub fn received() {
    forget(&CLIENT);
}

pub fn sync(event: &mut DatapackSyncEvent<'_>) {
    event.recipe_types.extend(TYPES.map(str::to_owned));
}
