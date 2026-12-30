//! Copies of inventories in files of the world (`PlayerInventoryStore`): what a player had when he
//! died, what went into his grave, and what `/ob_inventory store` asks for.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use mod_api::*;
use ox::base::config;
use ox::death::store::{Id, Kind, MOST, surplus};
use ox::death::{command, gzip};

const INVENTORY: &str = "Inventory";
const SUB_INVENTORIES: &str = "SubInventories";
const ITEMS_KEY: &str = "Items";
const SLOT: &str = "Slot";
const SIZE: &str = "size";
const TYPE: &str = "Type";

/// The slots of a player: 36 he carries, four of armour and the off hand, which the original did
/// not know.
const PLAYER_SLOTS: u32 = 41;
/// How many names are tried for a file before it is given up.
const TRIES: u32 = 1000;
/// Files read in one go.
const PAGE: u32 = 1024;
/// What the game may set aside for a file that is read, in bytes.
const QUOTA: u64 = 256 << 20;

/// The ids of the files there are, for the completion of the command: that cannot look for itself.
static IDS: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn ids() -> MutexGuard<'static, Vec<String>> {
    IDS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn server_started(host: &dyn ServerHost) {
    let files = files(host.world_data_files());
    *ids() = files
        .into_iter()
        .map(|(_, id)| id.as_str().into())
        .collect();
}

pub fn server_stopped() {
    ids().clear();
}

/// The ids that begin with `prefix`, or with it as the start of a file name.
pub fn matching(prefix: &str) -> Vec<String> {
    let start = prefix.strip_prefix("inventory-").unwrap_or(prefix);
    let ids = ids();
    let fits = ids.iter().filter(|id| id.starts_with(start));
    fits.cloned().collect()
}

/// What goes into a file.
pub struct Dump<'a> {
    pub kind: Kind,
    pub player: &'a str,
    pub uuid: u128,
    /// How many slots the inventory has.
    pub size: usize,
    pub stacks: Vec<(usize, &'a ItemStack)>,
    /// What else the file tells.
    pub extras: Vec<(&'static str, Tag)>,
}

/// A list of numbers with names, as the original saves a place.
pub fn place<T>(at: [T; 3], tag: impl Fn(T) -> Tag) -> Tag {
    Tag::compound(["X", "Y", "Z"].into_iter().zip(at.map(tag)))
}

/// Saves it and gives the id and the path of the file. An error is only a text for the log: nothing
/// but the copy is lost.
pub fn write(host: &dyn ServerHost, dump: &Dump) -> Result<(Id, String), String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let millis = now.map_or(0, |since| since.as_millis() as i64);
    let bytes = packed(&root(host, dump, millis)?)?;
    let files = host.world_data_files();
    let id = save(files, dump.player, millis, dump.kind, &bytes)?;
    ids().push(id.as_str().into());
    tidy(files);
    let file = format!("horizon-mod-data/openblocks/{}", id.file());
    let path = match host.world_dir() {
        Some(world) => world.join(&file).display().to_string(),
        None => file,
    };
    Ok((id, path))
}

fn root(host: &dyn ServerHost, dump: &Dump, millis: i64) -> Result<Tag, String> {
    let mut items = Vec::new();
    for (slot, stack) in &dump.stacks {
        let Some(mut item) = stack.to_nbt(host) else {
            return Err(format!("the stack in slot {slot} cannot be written"));
        };
        // As in the original, one byte.
        item.insert(SLOT.into(), Tag::Byte(*slot as u8 as i8));
        items.push(Tag::Compound(item));
    }
    let inventory = Tag::compound([
        (SIZE, Tag::Int(dump.size as i32)),
        (ITEMS_KEY, Tag::List(items)),
    ]);
    let id = format!("{:032x}", dump.uuid);
    let parts = [&id[..8], &id[8..12], &id[12..16], &id[16..20], &id[20..]];
    let known = [
        (INVENTORY, inventory),
        ("Created", Tag::Long(millis)),
        (TYPE, Tag::String(dump.kind.name().into())),
        ("PlayerName", Tag::String(dump.player.into())),
        ("PlayerUUID", Tag::String(parts.join("-").as_str().into())),
    ];
    let extras = dump.extras.iter().cloned();
    Ok(Tag::compound(known.into_iter().chain(extras)))
}

/// As a file: the root of one has a name, an empty one.
fn packed(root: &Tag) -> Result<Vec<u8>, String> {
    let mut bytes = root.to_network_bytes().map_err(|error| error.to_string())?;
    bytes.splice(1..1, [0, 0]);
    Ok(gzip::pack(&bytes))
}

fn unpacked(file: &[u8]) -> Option<Compound> {
    let bytes = gzip::unpack(file, MOST)?;
    let (&[kind, high, low], rest) = bytes.split_first_chunk()?;
    let rest = rest.get(usize::from(u16::from_be_bytes([high, low]))..)?;
    let bytes = [&[kind], rest].concat();
    match Tag::from_network_bytes(&bytes, Some(QUOTA)).ok()?.0 {
        Tag::Compound(root) => Some(root),
        _ => None,
    }
}

/// Under the first free name.
fn save(
    files: &dyn ConfigFiles,
    player: &str,
    millis: i64,
    kind: Kind,
    bytes: &[u8],
) -> Result<Id, String> {
    for number in 0..TRIES {
        let id = Id::new(player, millis, kind, number);
        let path = ConfigPath::new(&id.file()).map_err(|error| error.to_string())?;
        match files.stat(&path) {
            Ok(Some(_)) => {}
            Ok(None) => {
                let written = files.write(&path, bytes);
                return written.map(|()| id).map_err(|error| error.to_string());
            }
            Err(error) => return Err(error.to_string()),
        }
    }
    Err("there are too many files of this second".into())
}

/// Every file of the store and when it was written.
fn files(files: &dyn ConfigFiles) -> Vec<(u64, Id)> {
    let mut found = Vec::new();
    let mut after: Option<String> = None;
    while let Ok(page) = files.list(&ConfigPath::root(), after.as_deref(), PAGE) {
        let Some(last) = page.last() else {
            break;
        };
        after = Some(last.name.clone());
        let dumps = page.iter().filter_map(|entry| {
            let id = Id::of_file(&entry.name)?;
            Some((entry.stat.modified_millis, id))
        });
        found.extend(dumps);
    }
    found
}

/// Without this the mod's room would fill, and then no file of the maps could be written either.
fn tidy(folder: &dyn ConfigFiles) {
    if ids().len() <= ox::death::store::KEPT {
        return;
    }
    for id in surplus(files(folder)) {
        let gone = ConfigPath::new(&id.file()).and_then(|path| folder.delete(&path));
        match gone {
            Ok(()) => ids().retain(|known| known != id.as_str()),
            Err(error) => log::warn!("{} is not deleted: {error}", id.file()),
        }
    }
}

/// Stacks and the slots they were in.
pub type Stacks = Vec<(usize, ItemStack)>;

/// What a file holds.
pub struct Saved {
    /// None if the file does not tell.
    pub main: Option<Stacks>,
    pub others: Vec<(String, Stacks)>,
    /// Whether the slots are those of a player: a grave has its stacks one after the other.
    pub is_of_player: bool,
}

/// None if there is no such file, or it is damaged.
pub fn read(host: &dyn ServerHost, id: &Id) -> Option<Saved> {
    let path = ConfigPath::new(&id.file()).ok()?;
    let bytes = host.world_data_files().read(&path);
    let bytes = bytes
        .inspect_err(|error| log::warn!("{} is not read: {error}", id.file()))
        .ok()?;
    let Some(root) = unpacked(&bytes) else {
        log::warn!("{} is damaged", id.file());
        return None;
    };
    let main = match root.get(&INVENTORY.into()) {
        Some(Tag::Compound(inventory)) => Some(stacks(host, inventory)),
        _ => None,
    };
    let others = match root.get(&SUB_INVENTORIES.into()) {
        Some(Tag::Compound(all)) => all
            .iter()
            .filter_map(|(name, inventory)| match inventory {
                Tag::Compound(inventory) => Some((name.to_string_lossy(), stacks(host, inventory))),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    let grave = Kind::Grave.name();
    let is_grave = matches!(root.get(&TYPE.into()), Some(Tag::String(kind)) if kind.to_string_lossy() == grave);
    Some(Saved {
        main,
        others,
        is_of_player: !is_grave,
    })
}

fn stacks(host: &dyn ServerHost, inventory: &Compound) -> Stacks {
    let Some(Tag::List(items)) = inventory.get(&ITEMS_KEY.into()) else {
        return Vec::new();
    };
    let stack = |item: &Tag| {
        let Tag::Compound(item) = item else {
            return None;
        };
        let slot = match item.get(&SLOT.into())? {
            Tag::Byte(slot) => usize::from(*slot as u8),
            Tag::Int(slot) => usize::try_from(*slot).ok()?,
            _ => return None,
        };
        let stack = ItemStack::from_nbt(host, item);
        if stack.is_none() {
            log::warn!("the stack saved in slot {slot} is of no item there is");
        }
        Some((slot, stack?))
    };
    items.iter().filter_map(stack).collect()
}

/// What `player` carries and wears, slot by slot.
pub fn store_player(
    host: &dyn ServerHost,
    player: PlayerRef,
    kind: Kind,
) -> Result<(Id, String), String> {
    let name = player.name(host).unwrap_or_default();
    let carried = player.inventory_slots(host);
    let carried = carried.ok_or("the player is not there")?;
    let at = player.entity().position(host).unwrap_or_default();
    let stacks = carried
        .iter()
        .filter(|&&(slot, _)| slot < PLAYER_SLOTS)
        .map(|(slot, stack)| (*slot as usize, stack));
    let dump = Dump {
        kind,
        player: &name,
        uuid: player.uuid(),
        size: PLAYER_SLOTS as usize,
        stacks: stacks.collect(),
        extras: vec![
            ("Location", place(at, |v| Tag::Double(v.to_bits()))),
            (SUB_INVENTORIES, Tag::Compound(Compound::default())),
        ],
    };
    write(host, &dump)
}

/// `PlayerInventoryStore.onPlayerDeath`: a copy of everything, whatever then becomes of it.
pub fn living_death(host: &dyn ServerHost, event: &LivingDeathEvent<'_>) -> Option<()> {
    if event.kind != "minecraft:player"
        || event.cancelled
        || !config::settings().additional.dump_dead_players_inventories
    {
        return None;
    }
    let player = host.living(event.entity_ref(host)?)?.player(host)?;
    if player.is_fake(host) == Some(true) {
        return None;
    }
    let name = player.name(host).unwrap_or_default();
    match store_player(host, player, Kind::Death) {
        Ok((id, path)) => log::info!(
            "Storing post-mortem inventory into {path}. It can be restored with command \
             '/ob_inventory restore {name} {}'",
            id.as_str()
        ),
        Err(error) => log::error!("Failed to store inventory for player {name}: {error}"),
    }
    None
}

/// The stacks of the part of a file called `part`.
pub fn part_of(saved: Saved, part: &str) -> Option<Stacks> {
    if part == command::MAIN {
        return saved.main;
    }
    let mut others = saved.others.into_iter();
    others.find(|(name, _)| name == part).map(|(_, all)| all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_read_as_it_was_written() {
        let place = place([1, -64, 3], Tag::Int);
        let root = Tag::compound([("GraveLocation", place), ("Placed", Tag::Byte(1))]);
        let file = packed(&root).unwrap();
        assert_eq!(unpacked(&file).map(Tag::Compound), Some(root));
        for end in 0..file.len() {
            assert_eq!(unpacked(&file[..end]), None);
        }
        assert_eq!(unpacked(&gzip::pack(&[10, 0])), None);
        assert_eq!(unpacked(&gzip::pack(&[10, 0, 9, 1])), None);
    }

    /// A folder on a disk that takes `room` more files.
    struct Folder {
        names: Mutex<Vec<String>>,
        room: usize,
    }

    impl ConfigFiles for Folder {
        fn read(&self, _: &ConfigPath) -> Result<Vec<u8>, ConfigFileError> {
            Err(ConfigFileError::NotFound)
        }

        fn write(&self, file: &ConfigPath, _: &[u8]) -> Result<(), ConfigFileError> {
            let mut names = self.names.lock().unwrap();
            if names.len() >= self.room {
                return Err(ConfigFileError::Io("the disk is full".into()));
            }
            names.push(file.as_str().into());
            Ok(())
        }

        fn list(
            &self,
            _: &ConfigPath,
            _: Option<&str>,
            _: u32,
        ) -> Result<Vec<ConfigEntry>, ConfigFileError> {
            Err(ConfigFileError::NoWorld)
        }

        fn stat(&self, path: &ConfigPath) -> Result<Option<ConfigStat>, ConfigFileError> {
            // Its own type cannot be made here; an error stands for what is there.
            let names = self.names.lock().unwrap();
            match names.iter().any(|name| name == path.as_str()) {
                true => Err(ConfigFileError::NotAFolder),
                false => Ok(None),
            }
        }

        fn delete(&self, _: &ConfigPath) -> Result<(), ConfigFileError> {
            Err(ConfigFileError::NotFound)
        }
    }

    #[test]
    fn a_disk_that_does_not_take_it_is_only_told() {
        let folder = Folder {
            names: Mutex::default(),
            room: 1,
        };
        let id = save(&folder, "../Steve", 0, Kind::Death, b"x").unwrap();
        assert_eq!(id.as_str(), "___Steve-1970-01-01_00.00.00-death-0");
        let full = save(&folder, "Zoe", 0, Kind::Death, b"x");
        assert_eq!(full, Err("the disk is full".into()));
        assert!(files(&folder).is_empty());
    }
}
