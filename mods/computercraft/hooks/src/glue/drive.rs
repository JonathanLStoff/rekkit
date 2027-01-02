//! The disk drive: one slot, whose floppy disk the computers next to it mount.

use super::computers::{self, beside, folder, front};
use cc::computer::{Answer, Data, Disk};
use cc::files::{self, Source};
use mod_api::*;
use rekkit_hooks::page::{LABEL as GREY, Page};
use rekkit_hooks::{Game, bridge, component_text};
use std::hash::{DefaultHasher, Hash, Hasher};

const NAME: &str = "disk_drive";
const FLOPPY: &str = "computercraft:floppy_disk";
/// The floppy's data: its folder's number, its label.
const ID: &str = "disk_id";
const LABEL: &str = "label";
/// `floppySpaceLimit`.
const LIMIT: u64 = 524_288;
const SIZE: [f32; 2] = [176.0, 166.0];
const MENU: usize = 9;

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type(NAME).blocks(&[NAME]).build();
    if let Err(error) = r.block_entity_part(&entity, Drive) {
        log::error!("computercraft:{NAME}: {error:?}");
    }
    let block = r.block_key(&format!("computercraft:{NAME}"));
    let container = ModContainer {
        slots: MENU,
        menu: Some("computercraft:generic_9x1".into()),
        inputs: vec![0],
        outputs: vec![0],
        faces: std::array::from_fn(|_| vec![0]),
    };
    r.block_container(&block, container);
}

/// The record's name in `music_disc.<name>`.
fn record(item: &str) -> Option<&str> {
    item.strip_prefix("minecraft:music_disc_")
}

fn floppy(game: &Game, pos: [i32; 3]) -> Option<ItemStack> {
    let stack = game.item_slot(pos, 0)?;
    (game.stack(&stack).item == FLOPPY).then_some(stack)
}

/// Writes one entry of the floppy in the drive; None takes it out.
fn write(game: &mut Game, pos: [i32; 3], stack: &ItemStack, key: &str, value: Option<&str>) {
    let mut data = bridge::custom_data(stack);
    match value {
        Some(value) => data.insert(key.into(), value.into()),
        None => data.remove(key),
    };
    // Built anew: a label that was taken off must not stay as the item's name. The colour stays.
    let mut plain = game.stack(stack);
    let mut rest = stack
        .components()
        .map(|c| c.as_nbt().clone())
        .unwrap_or_default();
    rest.remove(&"minecraft:custom_name".into());
    rest.remove(&"minecraft:custom_data".into());
    plain.extra = component_text::write(&rest);
    if let Some(mut new) = game.engine(&plain) {
        let label = data.get(LABEL).cloned();
        bridge::set_custom_data(&mut new, &data, label.as_deref());
        game.set_item_slot(pos, 0, Some(new));
    }
}

/// The disk in the drive; a new floppy gets its folder's number here.
pub fn disk(game: &mut Game, pos: [i32; 3]) -> Option<Disk> {
    let stack = game.item_slot(pos, 0)?;
    let item = game.stack(&stack).item;
    let mut hash = DefaultHasher::new();
    if item != FLOPPY {
        record(&item)?;
        item.hash(&mut hash);
        return Some(Disk {
            key: hash.finish(),
            source: None,
        });
    }
    let all = folder(game)?.join("disk");
    let id = match bridge::custom_data(&stack)
        .get(ID)
        .and_then(|id| id.parse().ok())
    {
        Some(id) => id,
        None => match files::new_id(&all, 1) {
            Ok(id) => {
                write(game, pos, &stack, ID, Some(&id.to_string()));
                id
            }
            Err(error) => {
                log::error!("computercraft: no folder for a floppy disk: {error}");
                return None;
            }
        },
    };
    let id: u32 = id;
    id.hash(&mut hash);
    Some(Disk {
        key: hash.finish(),
        source: Some(Source::Folder(all.join(id.to_string()), LIMIT)),
    })
}

/// The drive's functions; the computer itself answers `hasData` and `getMountPath`.
pub fn call(game: &mut Game, pos: [i32; 3], name: &str, args: &[Data]) -> Answer {
    let stack = game.item_slot(pos, 0);
    let item = stack.as_ref().map(|s| game.stack(s).item);
    let song = item.as_deref().and_then(record).map(str::to_string);
    let floppy = floppy(game, pos);
    let entry = |key: &str| {
        floppy
            .as_ref()
            .and_then(|s| bridge::custom_data(s).remove(key))
    };
    let title = |song: &str| Data::from(format!("C418 - {song}").as_str());
    let at = pos.map(|n| f64::from(n) + 0.5);
    Ok(match name {
        "isDiskPresent" => vec![stack.is_some().into()],
        "getDiskLabel" => match (entry(LABEL), &song) {
            (Some(label), _) => vec![label.as_str().into()],
            (None, Some(song)) => vec![title(song)],
            _ => vec![Data::Nil],
        },
        "setDiskLabel" => {
            let label = match args.first() {
                None | Some(Data::Nil) => None,
                Some(text @ Data::Str(_)) => text.text(),
                Some(_) => return Err("Expected string".into()),
            };
            if let Some(stack) = &floppy {
                write(game, pos, stack, LABEL, label.as_deref());
            }
            Vec::new()
        }
        "getDiskID" => match &floppy {
            Some(_) => {
                let id = entry(ID).and_then(|id| id.parse::<f64>().ok());
                vec![id.unwrap_or(-1.0).into()]
            }
            None => Vec::new(),
        },
        "hasAudio" => vec![song.is_some().into()],
        "getAudioTitle" => vec![song.as_deref().map_or(Data::Nil, title)],
        "playAudio" => {
            if let Some(song) = song {
                game.play_sound(&format!("minecraft:music_disc.{song}"), at, 4.0, 1.0);
            }
            Vec::new()
        }
        "ejectDisk" => {
            if let Some(stack) = stack {
                let out = game.stack(&stack);
                let front = beside(pos, front(game, pos));
                if game.set_item_slot(pos, 0, None) {
                    game.pop_resource(front, out);
                    game.play_sound("minecraft:block.dispenser.dispense", at, 1.0, 1.0);
                }
            }
            Vec::new()
        }
        // shortcut: `stopAudio` leaves a playing record on, until the engine can stop a sound for all players.
        _ => Vec::new(),
    })
}

#[derive(Clone, Copy)]
struct Drive;

#[mod_api::horizon_part]
impl BlockPart for Drive {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(computers::toward_player(level, event))
    }

    /// Sneaking with a disk in hand puts it straight into an empty drive.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let (pos, player) = (event.click.pos, event.click.player);
        let held = event.click.stack?.clone();
        let mut game = Game::new(host)?.with_player(player, Some(&held));
        let item = game.stack(&held).item;
        let fits = item == FLOPPY || record(&item).is_some();
        if !fits || !game.is_sneaking() || game.item_slot(pos, 0).is_some() {
            return None;
        }
        game.set_item_slot(pos, 0, Some(held));
        game.consume_held();
        game.answer()
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Drive {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    /// The light: nothing, a thing that is no disk, a disk.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let item = event.entity.items.first().and_then(Option::as_ref);
        let item = item.map(|stack| game.stack(stack).item);
        let light = match item.as_deref() {
            None => "empty",
            Some(item) if item == FLOPPY || record(item).is_some() => "media",
            Some(_) => "item",
        };
        game.native_set_block_property(event.pos, "disk", light);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let mut slots = vec![Some([80.0, 35.0])];
        slots.resize(MENU, None);
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots,
            inventory_x: 8.0,
            inventory_y: 84.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let mut page = Page::new(
            event.draw,
            event.origin,
            "computercraft:gui/diskdrive",
            SIZE,
        );
        page.title("Disk Drive", SIZE[0], 6.0);
        page.text("Inventory", [8.0, 72.0], GREY);
    }
}
