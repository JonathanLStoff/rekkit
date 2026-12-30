//! Warded blocks: who owns one, whom keys let in, and what the `allow_warded_stone` option changes
//! (`TileOwned`, `ItemKey`, `ItemWandCasting:150-189`).
//!
//! `enforced` is that option everywhere here.

use std::collections::HashMap;

pub const DOOR: &str = "thaumrust_3:arcane_door";
pub const PLATE: &str = "thaumrust_3:arcane_pressure_plate";
pub const GLASS: &str = "thaumrust_3:warded_glass";
const STONE_SUFFIX: &str = "_warded_stone";

/// The names of all warded blocks, without the namespace.
pub const BLOCKS: [&str; 19] = [
    "arcane_door",
    "arcane_pressure_plate",
    "warded_glass",
    "white_warded_stone",
    "orange_warded_stone",
    "magenta_warded_stone",
    "light_blue_warded_stone",
    "yellow_warded_stone",
    "lime_warded_stone",
    "pink_warded_stone",
    "gray_warded_stone",
    "light_gray_warded_stone",
    "cyan_warded_stone",
    "purple_warded_stone",
    "blue_warded_stone",
    "brown_warded_stone",
    "green_warded_stone",
    "red_warded_stone",
    "black_warded_stone",
];

/// The key's sound; higher when it lets someone in than when it is linked.
pub const SOUND: &str = "thaumrust_3:key";
pub const LINK_PITCH: f32 = 0.9;
pub const ACCESS_PITCH: f32 = 1.1;

pub const NOT_LINKED: &str = "The key is not linked to this.";
pub const HAS_ACCESS: &str = "You already have access.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Stone,
    Glass,
    Door,
    Plate,
}

impl Kind {
    pub fn of(block: &str) -> Option<Self> {
        match block {
            DOOR => Some(Self::Door),
            PLATE => Some(Self::Plate),
            GLASS => Some(Self::Glass),
            _ => {
                let name = block.strip_prefix("thaumrust_3:")?;
                let stone = name.ends_with(STONE_SUFFIX) && BLOCKS.contains(&name);
                stone.then_some(Self::Stone)
            }
        }
    }

    /// How hard it is to break when wards are not enforced.
    pub fn hardness(self) -> f32 {
        match self {
            Self::Stone => 10.0,
            Self::Door => 15.0,
            Self::Glass => 5.0,
            Self::Plate => 2.0,
        }
    }

    /// The kind a key can be linked to, if it is one.
    pub fn lock(self) -> Option<Lock> {
        match self {
            Self::Door => Some(Lock::Door),
            Self::Plate => Some(Lock::Plate),
            Self::Stone | Self::Glass => None,
        }
    }
}

/// A block that keys open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    Door,
    Plate,
}

impl Lock {
    pub fn linked(self) -> &'static str {
        match self {
            Self::Door => "The key has been linked to this arcane door.",
            Self::Plate => "The key has been linked to this arcane pressure plate.",
        }
    }

    pub fn let_in(self, access: Access) -> String {
        let (use_it, share) = match self {
            Self::Door => (
                "You can now open this door.",
                " You can also grant others access.",
            ),
            Self::Plate => (
                "You will now trigger this pressure plate as if you were its owner.",
                " You can also grant others access and change its settings.",
            ),
        };
        match access {
            Access::Use => use_it.to_string(),
            Access::Share => format!("{use_it}{share}"),
        }
    }
}

/// What a guest may do: with an iron key only use the block, with a gold one also link iron keys and change a
/// plate's setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Use,
    Share,
}

impl Access {
    fn digit(self) -> char {
        match self {
            Self::Use => '0',
            Self::Share => '1',
        }
    }
}

/// A player. The original knows them by name alone; the id is what counts here, so that a new name changes
/// nothing. Without one (data written by a command) the name does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub id: Option<u128>,
}

impl Person {
    fn is(&self, player: &Self) -> bool {
        match (self.id, player.id) {
            (Some(own), Some(other)) => own == other,
            _ => !self.name.is_empty() && self.name == player.name,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guest {
    pub person: Person,
    pub access: Access,
}

impl Guest {
    /// The original's entry: the access level's digit, then the name.
    pub fn entry(&self) -> String {
        format!("{}{}", self.access.digit(), self.person.name)
    }

    pub fn from_entry(entry: &str, id: Option<u128>) -> Option<Self> {
        let (access, name) = match entry.split_at_checked(1)? {
            ("0", name) => (Access::Use, name),
            ("1", name) => (Access::Share, name),
            _ => return None,
        };
        let name = name.to_string();
        let person = Person { name, id };
        Some(Self { person, access })
    }
}

/// Who may do what with one block.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ward {
    pub owner: Option<Person>,
    pub guests: Vec<Guest>,
}

impl Ward {
    pub fn is_owner(&self, player: &Person) -> bool {
        self.owner.as_ref().is_some_and(|owner| owner.is(player))
    }

    fn has(&self, player: &Person, access: Access) -> bool {
        let mut guests = self.guests.iter();
        guests.any(|guest| guest.access == access && guest.person.is(player))
    }

    /// Whether the player opens the door or counts as the plate's owner.
    pub fn may_use(&self, player: &Person) -> bool {
        self.has(player, Access::Use) || self.may_share(player)
    }

    /// Whether the player may link iron keys and change a plate's setting.
    pub fn may_share(&self, player: &Person) -> bool {
        self.is_owner(player) || self.has(player, Access::Share)
    }

    /// Whether a plate with this ward works a door with that one: when the plate's owner may open the door. The
    /// plate's guests never count: the original compares their entries, access digit and all, with bare names
    /// (`BlockArcaneDoor:259, 274, 284`).
    pub fn works_door(&self, door: &Self) -> bool {
        self.owner.as_ref().is_some_and(|owner| door.may_use(owner))
    }

    /// A player uses a key on the block at `here` (a door's lower half); `linked` is where the key belongs.
    /// Someone let in is added.
    pub fn use_key(
        &mut self,
        player: &Person,
        key: Access,
        linked: Option<&str>,
        here: &str,
    ) -> KeyUse {
        let Some(linked) = linked else {
            let may = self.is_owner(player) || (key == Access::Use && self.may_share(player));
            return if may { KeyUse::Link } else { KeyUse::Nothing };
        };
        if linked != here {
            return KeyUse::NotLinked;
        }
        if self.may_share(player) || self.has(player, key) {
            return KeyUse::HasAccess;
        }
        let person = player.clone();
        self.guests.push(Guest {
            person,
            access: key,
        });
        KeyUse::LetIn
    }

    /// Whether this player's casting wand takes the block back.
    pub fn wand_takes(&self, player: &Person, enforced: bool) -> bool {
        !enforced || self.is_owner(player)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyUse {
    /// One of the keys becomes a key for this block.
    Link,
    /// The player was added; the key is spent.
    LetIn,
    NotLinked,
    HasAccess,
    /// An unlinked key of someone who may not link it: not even a message.
    Nothing,
}

/// The data of a key linked to a block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub location: String,
    pub lock: Lock,
}

const LOCATION: &str = "location";
const TYPE: &str = "type";

impl Link {
    pub fn new(pos: [i32; 3], lock: Lock) -> Self {
        let location = location(pos);
        Self { location, lock }
    }

    pub fn to_item(&self) -> HashMap<String, String> {
        let lock = match self.lock {
            Lock::Door => "0",
            Lock::Plate => "1",
        };
        HashMap::from([
            (LOCATION.to_string(), self.location.clone()),
            (TYPE.to_string(), lock.to_string()),
        ])
    }

    pub fn from_item(data: &HashMap<String, String>) -> Option<Self> {
        let location = data.get(LOCATION)?.clone();
        let lock = match data.get(TYPE).map(String::as_str) {
            None | Some("0") => Lock::Door,
            Some(_) => Lock::Plate,
        };
        Some(Self { location, lock })
    }

    pub fn tooltip(&self) -> [String; 3] {
        let lock = match self.lock {
            Lock::Door => "arcane door",
            Lock::Plate => "arcane pressure plate",
        };
        let parts: Vec<&str> = self.location.split(',').collect();
        let place = match parts[..] {
            [x, y, z] => format!("x {x}, z {z}, y {y}"),
            _ => self.location.clone(),
        };
        [
            "This key grants access to the".to_string(),
            format!("{lock} at"),
            place,
        ]
    }
}

/// How a key names a place.
pub fn location([x, y, z]: [i32; 3]) -> String {
    format!("{x},{y},{z}")
}

/// Whether a warded block that is gone comes back. `released` is what a creative player's break and the owner's
/// wand set (`safeToRemove`).
pub fn comes_back(enforced: bool, released: bool) -> bool {
    enforced && !released
}

/// Whether `block` has the hardness -1, which a portable hole stops at. A warded block has it only while wards are
/// enforced (`BlockWarded:20`, `BlockCosmeticOpaque:107`), whatever `speed`, the fixed one of its state, says.
pub fn unbreakable(block: &str, enforced: bool, speed: f32) -> bool {
    match Kind::of(block) {
        Some(_) => enforced,
        None => speed < 0.0,
    }
}

/// The share of the block one tick of digging breaks. `like` is the share the same player breaks of a block of
/// `like_hardness` that the same tools dig.
pub fn dig(kind: Kind, enforced: bool, like: f32, like_hardness: f32) -> f32 {
    if enforced {
        0.0
    } else {
        like * like_hardness / kind.hardness()
    }
}

/// The share a tool of `speed` digs in a tick of a block of hardness 1. The glass alone wants a pickaxe
/// (`BlockCosmeticOpaque` is rock and, unlike the others, leaves `canHarvestBlock` as it is).
pub fn share(kind: Kind, speed: f32, pickaxe: bool) -> f32 {
    if kind == Kind::Glass && !pickaxe {
        speed / 100.0
    } else {
        speed / 30.0
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_the_glass_wants_a_pickaxe() {
        // Hardness 5: 500 ticks by hand, 150 with a pickaxe no faster than it.
        let ticks = |kind, pickaxe| 1.0 / dig(kind, false, share(kind, 1.0, pickaxe), 1.0);
        assert!((ticks(Kind::Glass, false) - 500.0).abs() < 1e-2);
        assert!((ticks(Kind::Glass, true) - 150.0).abs() < 1e-2);
        for kind in [Kind::Stone, Kind::Door, Kind::Plate] {
            assert_eq!(share(kind, 1.0, false), share(kind, 1.0, true), "{kind:?}");
        }
    }

    use super::*;

    fn person(name: &str, id: u128) -> Person {
        Person {
            name: name.into(),
            id: Some(id),
        }
    }

    fn owned() -> (Ward, Person, Person, Person) {
        let (ann, bob, cid) = (person("Ann", 1), person("Bob", 2), person("Cid", 3));
        let ward = Ward {
            owner: Some(ann.clone()),
            guests: Vec::new(),
        };
        (ward, ann, bob, cid)
    }

    const HERE: &str = "1,-2,3";

    #[test]
    fn every_warded_block_has_its_kind() {
        let kinds = BLOCKS.map(|name| Kind::of(&format!("thaumrust_3:{name}")).unwrap());
        assert_eq!(kinds[..3], [Kind::Door, Kind::Plate, Kind::Glass]);
        assert!(kinds[3..].iter().all(|kind| *kind == Kind::Stone));
        for other in [
            "thaumrust_3:warded_jar",
            "thaumrust_3:pale_warded_stone",
            "minecraft:white_warded_stone",
        ] {
            assert_eq!(Kind::of(other), None, "{other}");
        }
    }

    #[test]
    fn only_the_owner_and_guests_get_in() {
        let (mut ward, ann, bob, cid) = owned();
        assert!(ward.is_owner(&ann) && ward.may_use(&ann) && ward.may_share(&ann));
        assert!(!ward.may_use(&bob));
        assert_eq!(
            ward.use_key(&bob, Access::Use, Some(HERE), HERE),
            KeyUse::LetIn
        );
        assert!(ward.may_use(&bob) && !ward.may_share(&bob) && !ward.is_owner(&bob));
        assert!(!ward.may_use(&cid));
    }

    #[test]
    fn nobody_owns_a_block_without_an_owner() {
        let nobody = Ward::default();
        let nameless = Person {
            name: String::new(),
            id: None,
        };
        assert!(!nobody.may_use(&person("Ann", 1)));
        let blank = Ward {
            owner: Some(nameless.clone()),
            guests: Vec::new(),
        };
        assert!(!blank.is_owner(&nameless));
    }

    #[test]
    fn a_player_who_rejoins_under_a_new_name_is_still_known() {
        let (mut ward, _, bob, _) = owned();
        ward.use_key(&bob, Access::Share, Some(HERE), HERE);
        assert!(ward.is_owner(&person("Anna", 1)));
        assert!(ward.may_share(&person("Rob", 2)));
        // Another player who takes the name gets nothing.
        assert!(!ward.may_use(&person("Ann", 9)));
        // Data without an id goes by the name.
        ward.owner = Some(Person {
            name: "Ann".into(),
            id: None,
        });
        assert!(ward.is_owner(&person("Ann", 9)));
    }

    #[test]
    fn who_may_link_which_key() {
        let (mut ward, ann, bob, cid) = owned();
        ward.use_key(&bob, Access::Share, Some(HERE), HERE);
        ward.use_key(&cid, Access::Use, Some(HERE), HERE);
        let mut link = |player, key| ward.use_key(player, key, None, HERE);
        assert_eq!(link(&ann, Access::Use), KeyUse::Link);
        assert_eq!(link(&ann, Access::Share), KeyUse::Link);
        assert_eq!(link(&bob, Access::Use), KeyUse::Link);
        assert_eq!(link(&bob, Access::Share), KeyUse::Nothing);
        assert_eq!(link(&cid, Access::Use), KeyUse::Nothing);
        assert_eq!(link(&person("Dee", 4), Access::Use), KeyUse::Nothing);
    }

    #[test]
    fn a_linked_key_is_refused_elsewhere_and_to_those_who_are_in() {
        let (mut ward, ann, bob, _) = owned();
        let mut open = |player, key, linked| ward.use_key(player, key, Some(linked), HERE);
        assert_eq!(open(&bob, Access::Use, "1,-2,4"), KeyUse::NotLinked);
        assert_eq!(open(&ann, Access::Use, "1,-2,4"), KeyUse::NotLinked);
        assert_eq!(open(&ann, Access::Share, HERE), KeyUse::HasAccess);
        assert_eq!(open(&bob, Access::Use, HERE), KeyUse::LetIn);
        assert_eq!(open(&bob, Access::Use, HERE), KeyUse::HasAccess);
        // A gold key adds to what an iron one gave, and an iron one then nothing.
        assert_eq!(open(&bob, Access::Share, HERE), KeyUse::LetIn);
        assert_eq!(open(&bob, Access::Use, HERE), KeyUse::HasAccess);
        assert_eq!(open(&bob, Access::Share, HERE), KeyUse::HasAccess);
        assert_eq!(ward.guests.len(), 2);
    }

    #[test]
    fn a_plate_works_the_doors_its_owner_opens() {
        let (door, ann, bob, _) = owned();
        let mut plate = Ward {
            owner: Some(bob.clone()),
            guests: Vec::new(),
        };
        assert!(door.works_door(&door) && !plate.works_door(&door));
        assert!(!Ward::default().works_door(&Ward::default()));
        for key in [Access::Use, Access::Share] {
            let mut open_to_bob = door.clone();
            open_to_bob.use_key(&bob, key, Some(HERE), HERE);
            assert!(plate.works_door(&open_to_bob));
            // The door's owner as the plate's guest does not count.
            plate.use_key(&ann, key, Some(HERE), HERE);
            assert!(plate.may_use(&ann) && !plate.works_door(&door));
        }
    }

    #[test]
    fn warded_blocks_are_unbreakable_only_while_enforced() {
        for name in BLOCKS {
            let block = format!("thaumrust_3:{name}");
            assert!(unbreakable(&block, true, -1.0), "{block}");
            assert!(!unbreakable(&block, false, -1.0), "{block}");
        }
        for enforced in [true, false] {
            assert!(unbreakable("minecraft:bedrock", enforced, -1.0));
            assert!(!unbreakable("minecraft:stone", enforced, 1.5));
        }
    }

    #[test]
    fn the_option_decides_about_wand_restoring_and_digging() {
        let (ward, ann, bob, _) = owned();
        assert!(ward.wand_takes(&ann, true) && !ward.wand_takes(&bob, true));
        assert!(!Ward::default().wand_takes(&bob, true));
        assert!(ward.wand_takes(&bob, false) && Ward::default().wand_takes(&bob, false));

        assert!(comes_back(true, false));
        assert!(!comes_back(true, true));
        assert!(!comes_back(false, false));

        for kind in [Kind::Stone, Kind::Glass, Kind::Door, Kind::Plate] {
            assert_eq!(dig(kind, true, 1.0, 0.5), 0.0);
        }
        // A bare hand digs 1 / hardness / 30 a tick.
        let hand = 1.0 / 0.5 / 30.0;
        for (kind, hardness) in [
            (Kind::Stone, 10.0),
            (Kind::Door, 15.0),
            (Kind::Glass, 5.0),
            (Kind::Plate, 2.0),
        ] {
            let share = dig(kind, false, hand, 0.5);
            assert!((share - 1.0 / hardness / 30.0).abs() < 1e-6, "{kind:?}");
        }
    }

    #[test]
    fn guests_are_kept_as_level_and_name() {
        let guest = Guest {
            person: person("Bob", 2),
            access: Access::Share,
        };
        assert_eq!(guest.entry(), "1Bob");
        assert_eq!(Guest::from_entry("1Bob", Some(2)), Some(guest));
        let iron = Guest::from_entry("0Ann", None).unwrap();
        assert_eq!((iron.access, iron.person.id), (Access::Use, None));
        for broken in ["", "2Bob", "é"] {
            assert_eq!(Guest::from_entry(broken, None), None, "{broken}");
        }
    }

    #[test]
    fn a_linked_key_says_where_it_belongs() {
        let link = Link::new([1, -2, 3], Lock::Door);
        assert_eq!(link.location, HERE);
        assert_eq!(Link::from_item(&link.to_item()), Some(link.clone()));
        assert_eq!(Link::from_item(&HashMap::new()), None);
        let lines = [
            "This key grants access to the",
            "arcane door at",
            "x 1, z 3, y -2",
        ];
        assert_eq!(link.tooltip(), lines);
        let plate = Link::new([0, 64, 0], Lock::Plate);
        assert_eq!(Link::from_item(&plate.to_item()), Some(plate.clone()));
        assert_eq!(plate.tooltip()[1], "arcane pressure plate at");
    }

    #[test]
    fn messages_name_the_block_and_what_a_gold_key_adds() {
        assert_eq!(
            Lock::Door.let_in(Access::Use),
            "You can now open this door."
        );
        assert_eq!(
            Lock::Door.let_in(Access::Share),
            "You can now open this door. You can also grant others access."
        );
        assert_eq!(
            Lock::Plate.let_in(Access::Share),
            "You will now trigger this pressure plate as if you were its owner. You can also grant others access and change its settings."
        );
        assert_ne!(Lock::Door.linked(), Lock::Plate.linked());
    }
}
