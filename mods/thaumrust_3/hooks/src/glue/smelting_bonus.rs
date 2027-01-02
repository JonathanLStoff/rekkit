use std::sync::{Arc, RwLock};

use mod_api::*;
use tc::aspects::list::AspectList;
use tc::aspects::table::Facts;
use tc::recipes::bonus::{self, Bonuses};
use tc::research::entry::Metal;

use super::aspect_table::GameFacts;
use super::named_item::{first_of, named_item};

static BONUSES: RwLock<Option<Arc<Bonuses>>> = RwLock::new(None);

static INGOTS: RwLock<Vec<(Metal, Vec<String>)>> = RwLock::new(Vec::new());

pub fn metal_found(host: &dyn Host, metal: Metal) -> bool {
    bonus::is_found(metal, |tag| first_of(host, tag).is_some())
}

pub fn cluster_aspects(host: &dyn Host, item: &str) -> Option<AspectList> {
    bonus::cluster_aspects(item, |metal| metal_found(host, metal))
}

pub fn roll(
    host: &mut dyn ServerHost,
    level: LevelRef,
    input: &ItemStack,
    result: &ItemStack,
    bellows: u32,
) -> Option<ItemStack> {
    let bonuses = BONUSES.read().ok()?.clone()?;
    let input = input.item().id(host);
    let result = result.item().id(host);
    let facts = GameFacts(host);
    let found = bonuses.after(&input, &result, |item, tag| facts.in_tag(item, tag))?;
    let item = named_item(host, found)?;

    let count = level.with_random(host, |random| {
        bonus::roll(bellows, |bound| random.next_int_bound(bound).unwrap_or(0))
    })?;
    ItemStack::new(item, count)
}

struct BonusLoader;

impl ServerReloadListener for BonusLoader {
    fn prepare(
        &self,
        context: &ServerReloadContext,
    ) -> Result<Box<dyn ReloadApply>, ReloadResourceError> {
        let mut bonuses = Bonuses::default();
        for id in context.list() {
            if !id.to_string().starts_with("thaumrust_3:") {
                continue;
            }
            if let Some(Err(why)) = context.read(id).map(|json| bonuses.load(json)) {
                log::error!("thaumrust_3: smelting_bonus file {id} is left out: {why}");
            }
        }
        let bonuses = Arc::new(bonuses);
        Ok(<dyn ReloadApply>::new(move || {
            if let Ok(mut live) = BONUSES.write() {
                *live = Some(bonuses);
            }
        }))
    }
}

struct IngotLoader;

impl ServerReloadListener for IngotLoader {
    fn prepare(
        &self,
        context: &ServerReloadContext,
    ) -> Result<Box<dyn ReloadApply>, ReloadResourceError> {
        let read = |tag: &str| context.read(&Identifier::parse(tag).ok()?);
        let others = [Metal::Tin, Metal::Silver, Metal::Lead];
        let ingots = others.map(|metal| (metal, bonus::tag_items(bonus::ingots(metal), &read)));
        Ok(<dyn ReloadApply>::new(move || {
            if let Ok(mut live) = INGOTS.write() {
                *live = ingots.into();
            }
        }))
    }
}

pub fn add_listeners(event: &mut AddServerReloadListenersEvent<'_>) {
    let listeners: [(&str, &str, Arc<dyn ServerReloadListener>); 2] = [
        ("smelting_bonus", "smelting_bonus", Arc::new(BonusLoader)),
        ("metal_ingots", "tags/item", Arc::new(IngotLoader)),
    ];
    for (name, directory, listener) in listeners {
        let (Ok(id), Ok(files)) = (
            Identifier::parse(&format!("thaumrust_3:{name}")),
            FileToIdConverter::json(directory),
        ) else {
            continue;
        };
        if let Err(why) = event.listeners.add_listener(id, files, listener) {
            log::error!("thaumrust_3: {name} is not loaded: {why}");
        }
    }
}

pub fn data_pack_files(event: &mut DataPackFilesEvent<'_>) {
    let Ok(ingots) = INGOTS.read() else { return };
    for (metal, items) in ingots.iter() {
        let clusters = bonus::cluster_recipes(*metal, items);
        for (id, json) in clusters
            .into_iter()
            .chain(bonus::nugget_recipes(*metal, items))
        {
            let file = (format!("recipe/{id}"), json.to_string().into_bytes());
            event.files.push(file);
        }
    }
}

pub fn creative_tab(host: &dyn Host, event: &mut EditCreativeModeTabContentsEvent<'_>) {
    let tab = event.tab.to_string();
    if tab != "thaumrust_3:thaumrust_3" && tab != "minecraft:search" {
        return;
    }
    for hidden in bonus::hidden_items(|metal| metal_found(host, metal)) {
        let id = Identifier::parse(hidden).ok();
        if let Some(item) = id.and_then(|id| host.item_key(&id)) {
            let stack = ItemStack::of(item);
            event.edits.push(CreativeTabEdit::Remove { stack });
        }
    }
}
