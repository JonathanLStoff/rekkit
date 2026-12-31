use mod_api::*;
use rekkit_hooks::bridge::{custom_data, set_custom_data};
use rekkit_hooks::{Game, Stack};

const ITEM: &str = "tconstruct:potion_launcher";
const SPLASH: &str = "minecraft:splash_potion";
const LOADED_ITEM: &str = "tconstruct_loaded_potion";
const LOADED_EXTRA: &str = "tconstruct_loaded_potion_extra";
const THROW_SPEED: f64 = 1.0;
const PLAYER_SLOTS: usize = 36;

struct Launcher;

fn is_loaded(stack: &ItemStack) -> bool {
    custom_data(stack).contains_key(LOADED_ITEM)
}

fn accepted(item: &str) -> bool {
    matches!(item, "minecraft:potion" | SPLASH)
}

fn potion_slot(game: &mut Game<'_>) -> Option<(usize, Stack)> {
    (0..PLAYER_SLOTS).find_map(|slot| {
        let found = game.slot(slot)?;
        accepted(&found.item).then_some((slot, found))
    })
}

fn loaded_potion(stack: &ItemStack) -> Option<Stack> {
    let entries = custom_data(stack);
    Some(Stack {
        item: entries.get(LOADED_ITEM)?.clone(),
        count: 1,
        damage: 0,
        extra: entries.get(LOADED_EXTRA).cloned(),
    })
}

fn clear_loaded(stack: &mut ItemStack) {
    let mut entries = custom_data(stack);
    entries.remove(LOADED_ITEM);
    entries.remove(LOADED_EXTRA);
    set_custom_data(stack, &entries, None);
}

#[mod_api::horizon_part]
impl ItemPart for Launcher {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if is_loaded(event.stack) {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let (slot, potion) = potion_slot(&mut game)?;
        if !game.is_creative() {
            let rest = (potion.count > 1).then(|| Stack {
                count: potion.count - 1,
                ..potion.clone()
            });
            game.set_slot(slot, rest.as_ref());
        }
        let mut loaded = event.stack.clone();
        let mut entries = custom_data(&loaded);
        entries.insert(LOADED_ITEM.to_owned(), potion.item.clone());
        if let Some(extra) = &potion.extra {
            entries.insert(LOADED_EXTRA.to_owned(), extra.clone());
        }
        set_custom_data(&mut loaded, &entries, None);
        let held = game.stack(&loaded);
        game.set_held(&held);
        Some(InteractionResult::Success)
    }

    fn on_entity_swing(&self, host: HostSide, event: &mut OnEntitySwingEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        if !is_loaded(event.stack) {
            return Flow::Continue;
        }
        let Some(player) = host.acting_player().map(|p| p.uuid()) else {
            return Flow::Cancel;
        };
        let Some(mut game) = Game::new(host).map(|g| g.with_player(player, Some(event.stack)))
        else {
            return Flow::Cancel;
        };
        let Some(potion) = loaded_potion(event.stack) else {
            return Flow::Cancel;
        };
        let Some(mut item) = game.engine(&potion).and_then(|s| s.to_nbt(&*game.host)) else {
            return Flow::Cancel;
        };
        item.insert("id".into(), Tag::String(SPLASH.into()));
        let Some([eye, look]) = game.sight() else {
            return Flow::Cancel;
        };
        let dimension = game.level.dimension_id();
        let motion = look.map(|axis| axis * THROW_SPEED);
        let mut nbt = Compound::default();
        nbt.insert("Item".into(), Tag::Compound(item));
        nbt.insert(
            "Motion".into(),
            Tag::List(motion.iter().map(|v| Tag::Double(v.to_bits())).collect()),
        );
        if game.host.summon(dimension, SPLASH, eye, nbt).is_none() {
            return Flow::Cancel;
        }
        let mut cleared = event.stack.clone();
        clear_loaded(&mut cleared);
        let held = game.stack(&cleared);
        game.set_held(&held);
        Flow::Cancel
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(ITEM);
    r.item_part(key, Launcher);
}
