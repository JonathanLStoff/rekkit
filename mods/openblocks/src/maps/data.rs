use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

use super::record::{Record, State, MAX_SCALE};

const PER_FILE: u32 = 64;
pub const NUMBERS: u32 = 2000 * PER_FILE;
const INDEX: &str = "maps/index";
const VERSION: u8 = 1;
const TOLD_EVERY: u32 = 11;
pub const ASKED: usize = 256;
const KNOWN: usize = 1024;

pub trait Files {
    fn read(&self, name: &str) -> Result<Option<Vec<u8>>, String>;
    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), String>;
}

#[derive(Debug)]
struct Kept {
    packed: Option<Vec<u8>>,
    record: Option<Arc<Record>>,
}

#[derive(Debug, Default)]
struct Group {
    maps: BTreeMap<u32, Kept>,
    changed: bool,
    used: bool,
    unreadable: bool,
}

#[derive(Debug, Default)]
pub struct Maps {
    index: Option<Vec<Option<u8>>>,
    index_changed: bool,
    groups: BTreeMap<u32, Group>,
    untold: BTreeSet<u32>,
    ticks: u32,
    problems: Vec<String>,
}

impl Maps {
    pub fn get(&mut self, files: &dyn Files, id: Option<u32>) -> State<Arc<Record>> {
        let Some(id) = id.filter(|id| *id < NUMBERS) else {
            return State::Invalid;
        };
        let group = self.group(files, id);
        group.used = true;
        let Some(kept) = group.maps.get_mut(&id) else {
            return State::Empty;
        };
        if kept.record.is_none() {
            let packed = kept.packed.as_deref().unwrap_or_default();
            kept.record = Record::from_bytes(packed).map(Arc::new);
        }
        if let Some(record) = &kept.record {
            return State::Valid(record.clone());
        }
        group.maps.remove(&id);
        self.problems
            .push(format!("the height map {id} is damaged"));
        State::Empty
    }

    pub fn problems(&mut self) -> Vec<String> {
        std::mem::take(&mut self.problems)
    }

    pub fn scale(&self, id: u32) -> Option<u8> {
        *self.index.as_ref()?.get(id as usize)?
    }

    pub fn open(&mut self, files: &dyn Files) {
        self.index(files);
    }

    pub fn create(&mut self, files: &dyn Files, scale: u8) -> Option<u32> {
        let mut id = self.index(files).len() as u32;
        while id < NUMBERS && self.group(files, id).unreadable {
            id = (id / PER_FILE + 1) * PER_FILE;
        }
        if id >= NUMBERS || !self.put(files, id, Record::new(scale)) {
            return None;
        }
        self.save(files);
        Some(id)
    }

    pub fn edit(&mut self, files: &dyn Files, id: u32, change: impl FnOnce(&mut Record)) -> bool {
        let mut record = match self.get(files, Some(id)) {
            State::Valid(record) => record,
            State::Empty => Arc::default(),
            State::Invalid | State::Stub => return false,
        };
        if let Some(kept) = self.group(files, id).maps.get_mut(&id) {
            kept.record = None;
        }
        change(Arc::make_mut(&mut record));
        self.put(files, id, record)
    }

    fn put(&mut self, files: &dyn Files, id: u32, record: impl Into<Arc<Record>>) -> bool {
        let record = record.into();
        let scale = record.scale.min(MAX_SCALE);
        let group = self.group(files, id);
        if group.unreadable {
            return false;
        }
        group.changed = true;
        group.used = true;
        let kept = Kept {
            packed: None,
            record: Some(record),
        };
        group.maps.insert(id, kept);
        let index = self.index(files);
        let at = id as usize;
        if index.len() <= at {
            index.resize(at + 1, None);
        }
        if index[at] != Some(scale) {
            index[at] = Some(scale);
            self.index_changed = true;
        }
        self.untold.insert(id);
        true
    }

    pub fn tell(&mut self, id: u32) {
        if self.scale(id).is_some() {
            self.untold.insert(id);
        }
    }

    pub fn tick(&mut self) -> Vec<u32> {
        self.ticks += 1;
        if self.ticks < TOLD_EVERY {
            return Vec::new();
        }
        self.ticks = 0;
        std::mem::take(&mut self.untold).into_iter().collect()
    }

    pub fn save(&mut self, files: &dyn Files) {
        let problems = &mut self.problems;
        if self.index_changed {
            let index = self.index.as_deref().unwrap_or_default();
            match files.write(INDEX, &index_bytes(index)) {
                Ok(()) => self.index_changed = false,
                Err(error) => problems.push(format!("{INDEX} is not saved: {error}")),
            }
        }
        self.groups.retain(|number, group| {
            if group.changed {
                let name = file_name(*number);
                match files.write(&name, &group.bytes()) {
                    Ok(()) => group.changed = false,
                    Err(error) => problems.push(format!("{name} is not saved: {error}")),
                }
            }
            let stays = group.changed || std::mem::take(&mut group.used);
            stays || group.unreadable
        });
    }

    fn index(&mut self, files: &dyn Files) -> &mut Vec<Option<u8>> {
        let problems = &mut self.problems;
        self.index.get_or_insert_with(|| {
            let why = match files.read(INDEX) {
                Ok(None) => return Vec::new(),
                Ok(Some(bytes)) => match read_index(&bytes) {
                    Some(index) => return index,
                    None => "it is damaged".into(),
                },
                Err(error) => error,
            };
            problems.push(format!(
                "{INDEX} is not read, {why}: the maps are counted again"
            ));
            rebuilt(files, problems)
        })
    }

    fn group(&mut self, files: &dyn Files, id: u32) -> &mut Group {
        let number = id / PER_FILE;
        let problems = &mut self.problems;
        let group = self.groups.entry(number);
        group.or_insert_with(|| read_group(files, number, problems))
    }
}

fn file_name(number: u32) -> String {
    format!("maps/{number}")
}

fn read_group(files: &dyn Files, number: u32, problems: &mut Vec<String>) -> Group {
    let mut group = Group::default();
    let why = match files.read(&file_name(number)) {
        Ok(None) => return group,
        Ok(Some(bytes)) => match entries(&bytes, number) {
            Some(maps) => {
                group.maps = maps;
                return group;
            }
            None => "it is damaged".into(),
        },
        Err(error) => error,
    };
    problems.push(format!("{} is not read: {why}", file_name(number)));
    group.unreadable = true;
    group
}

fn rebuilt(files: &dyn Files, problems: &mut Vec<String>) -> Vec<Option<u8>> {
    let mut index = Vec::new();
    for number in 0..NUMBERS / PER_FILE {
        for (id, kept) in read_group(files, number, problems).maps {
            let record = Record::from_bytes(kept.packed.as_deref().unwrap_or_default());
            index.resize(id as usize + 1, None);
            index[id as usize] = record.map(|record| record.scale);
        }
    }
    index
}

impl Group {
    fn bytes(&mut self) -> Vec<u8> {
        let mut bytes = vec![VERSION];
        for (id, kept) in &mut self.maps {
            let record = &kept.record;
            let packed = kept.packed.get_or_insert_with(|| {
                record
                    .as_ref()
                    .map(|record| record.to_bytes())
                    .unwrap_or_default()
            });
            bytes.extend(id.to_be_bytes());
            bytes.extend((packed.len() as u32).to_be_bytes());
            bytes.extend(&*packed);
        }
        bytes
    }
}

fn entries(bytes: &[u8], number: u32) -> Option<BTreeMap<u32, Kept>> {
    let mut left = bytes.strip_prefix(&[VERSION])?;
    let mut maps = BTreeMap::new();
    while !left.is_empty() {
        let (id, rest) = left.split_first_chunk()?;
        let (length, rest) = rest.split_first_chunk()?;
        let (packed, rest) = rest.split_at_checked(u32::from_be_bytes(*length) as usize)?;
        let id = u32::from_be_bytes(*id);
        if id / PER_FILE != number {
            return None;
        }
        let kept = Kept {
            packed: Some(packed.to_vec()),
            record: None,
        };
        maps.insert(id, kept);
        left = rest;
    }
    Some(maps)
}

fn index_bytes(index: &[Option<u8>]) -> Vec<u8> {
    let scales = index.iter().map(|scale| scale.map_or(0, |scale| scale + 1));
    std::iter::once(VERSION).chain(scales).collect()
}

fn read_index(bytes: &[u8]) -> Option<Vec<Option<u8>>> {
    let scales = bytes.strip_prefix(&[VERSION])?;
    if scales.len() > NUMBERS as usize || scales.iter().any(|scale| *scale > MAX_SCALE + 1) {
        return None;
    }
    Some(scales.iter().map(|scale| scale.checked_sub(1)).collect())
}

#[derive(Debug, Default)]
pub struct Asked(BTreeMap<u128, BTreeSet<u32>>);

impl Asked {
    pub fn add(&mut self, player: u128, ids: impl IntoIterator<Item = u32>) {
        let all = self.0.entry(player).or_default();
        for id in ids {
            if all.len() < ASKED {
                all.insert(id);
            }
        }
    }

    pub fn take(&mut self, count: usize) -> Vec<(u128, Vec<u32>)> {
        let mut taken = Vec::new();
        self.0.retain(|player, ids| {
            let some: Vec<u32> = std::iter::from_fn(|| ids.pop_first()).take(count).collect();
            taken.push((*player, some));
            !ids.is_empty()
        });
        taken
    }
}

#[derive(Debug, Default)]
pub struct Copies {
    maps: BTreeMap<u32, State<Arc<Record>>>,
    order: VecDeque<u32>,
    wanted: BTreeSet<u32>,
}

impl Copies {
    pub fn get(&self, id: Option<u32>) -> State<Arc<Record>> {
        match id.filter(|id| *id < NUMBERS) {
            Some(id) => self.maps.get(&id).cloned().unwrap_or(State::Empty),
            None => State::Invalid,
        }
    }

    pub fn get_or_ask(&mut self, id: Option<u32>) -> State<Arc<Record>> {
        let found = self.get(id);
        if let (State::Empty, Some(id)) = (&found, id) {
            self.wanted.insert(id);
            self.put(id, State::Stub);
        }
        found
    }

    pub fn changed(&mut self, ids: impl IntoIterator<Item = u32>) {
        self.wanted
            .extend(ids.into_iter().filter(|id| *id < NUMBERS));
    }

    pub fn arrived(&mut self, id: u32, record: Record) {
        if id < NUMBERS {
            self.put(id, State::Valid(Arc::new(record)));
        }
    }

    pub fn questions(&mut self) -> Vec<u32> {
        std::iter::from_fn(|| self.wanted.pop_first())
            .take(ASKED)
            .collect()
    }

    fn put(&mut self, id: u32, state: State<Arc<Record>>) {
        if self.maps.insert(id, state).is_none() {
            self.order.push_back(id);
        }
        if self.order.len() > KNOWN {
            if let Some(oldest) = self.order.pop_front() {
                self.maps.remove(&oldest);
            }
        }
    }
}

pub fn ids_to_bytes(ids: &[u32]) -> Vec<u8> {
    ids.iter().flat_map(|id| id.to_be_bytes()).collect()
}

pub fn ids_from_bytes(bytes: &[u8]) -> Vec<u32> {
    let (ids, _) = bytes.as_chunks();
    ids.iter().map(|id| u32::from_be_bytes(*id)).collect()
}

pub fn map_to_bytes(id: u32, record: &Record) -> Vec<u8> {
    [&id.to_be_bytes()[..], &record.to_bytes()].concat()
}

pub fn map_from_bytes(bytes: &[u8]) -> Option<(u32, Record)> {
    let (id, record) = bytes.split_first_chunk()?;
    Some((u32::from_be_bytes(*id), Record::from_bytes(record)?))
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};

    use super::*;

    #[derive(Default)]
    struct Disk {
        files: RefCell<BTreeMap<String, Vec<u8>>>,
        broken: Cell<bool>,
        writes: Cell<u32>,
    }

    impl Files for Disk {
        fn read(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
            match self.broken.get() {
                true => Err("the disk is broken".into()),
                false => Ok(self.files.borrow().get(name).cloned()),
            }
        }

        fn write(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
            if self.broken.get() {
                return Err("the disk is broken".into());
            }
            self.writes.set(self.writes.get() + 1);
            self.files.borrow_mut().insert(name.into(), bytes.into());
            Ok(())
        }
    }

    fn centre(maps: &mut Maps, disk: &Disk, id: u32) -> Option<[i32; 2]> {
        maps.get(disk, Some(id)).valid().map(|record| record.centre)
    }

    #[test]
    fn a_number_that_is_none_and_one_without_a_map() {
        let (mut maps, disk) = (Maps::default(), Disk::default());
        assert_eq!(maps.get(&disk, None), State::Invalid);
        assert_eq!(maps.get(&disk, Some(NUMBERS)), State::Invalid);
        assert_eq!(maps.get(&disk, Some(5)), State::Empty);
        assert!(!maps.edit(&disk, u32::MAX, |_| {}));
        maps.save(&disk);
        assert!(maps.problems().is_empty());
        assert!(disk.files.borrow().is_empty());
    }

    #[test]
    fn every_new_map_has_its_own_number_and_record() {
        let (mut maps, disk) = (Maps::default(), Disk::default());
        assert_eq!(maps.create(&disk, 2), Some(0));
        assert_eq!(maps.create(&disk, 9), Some(1));
        assert_eq!([0, 1, 2].map(|id| maps.scale(id)), [Some(2), Some(4), None]);
        assert!(maps.edit(&disk, 1, |record| record.reset("x", 50, 50)));
        assert_eq!(centre(&mut maps, &disk, 0), Some([0, 0]));
        assert_eq!(centre(&mut maps, &disk, 1), Some([48, 48]));
    }

    #[test]
    fn a_damaged_file_stops_no_new_map() {
        let disk = Disk::default();
        disk.write("maps/0", b"no maps").unwrap();
        disk.write("maps/1", b"none here").unwrap();
        let mut maps = Maps::default();
        assert_eq!(maps.create(&disk, 1), Some(2 * PER_FILE));
        assert_eq!(maps.create(&disk, 2), Some(2 * PER_FILE + 1));
        maps.save(&disk);
        assert_eq!(disk.read("maps/0").unwrap().unwrap(), b"no maps");
        let mut again = Maps::default();
        assert_eq!(again.create(&disk, 0), Some(2 * PER_FILE + 2));
        assert_eq!(again.scale(2 * PER_FILE + 1), Some(2));
    }

    #[test]
    fn a_missing_record_is_made_and_its_number_not_given_again() {
        let (mut maps, disk) = (Maps::default(), Disk::default());
        assert!(maps.edit(&disk, 70, |record| record.reset("x", 16, 0)));
        assert_eq!(maps.get(&disk, Some(71)), State::Empty);
        assert_eq!(maps.create(&disk, 0), Some(71));
        assert_eq!(centre(&mut maps, &disk, 70), Some([16, 0]));
    }

    #[test]
    fn maps_are_there_again_after_a_restart() {
        let (mut maps, disk) = (Maps::default(), Disk::default());
        for scale in 0..5 {
            maps.create(&disk, scale);
        }
        maps.edit(&disk, 3, |record| record.reset("x", -100, 7));
        maps.edit(&disk, 64, |record| record.reset("y", 640, 0));
        let before = maps.get(&disk, Some(3));
        maps.save(&disk);
        assert!(maps.problems().is_empty());
        let mut maps = Maps::default();
        maps.open(&disk);
        assert_eq!(maps.scale(3), Some(3));
        assert_eq!(maps.get(&disk, Some(3)), before);
        assert_eq!(centre(&mut maps, &disk, 64), Some([640, 0]));
        assert_eq!(maps.create(&disk, 0), Some(65));
    }

    #[test]
    fn a_crash_after_a_new_map_does_not_give_its_number_again() {
        let disk = Disk::default();
        assert_eq!(Maps::default().create(&disk, 1), Some(0));
        let mut maps = Maps::default();
        assert_eq!(maps.create(&disk, 0), Some(1));
        assert_eq!(
            maps.get(&disk, Some(0)).valid().map(|record| record.scale),
            Some(1)
        );
    }

    #[test]
    fn only_what_changed_is_written() {
        let (mut maps, disk) = (Maps::default(), Disk::default());
        maps.create(&disk, 0);
        maps.edit(&disk, 0, |record| record.reset("x", 0, 0));
        maps.save(&disk);
        let before = disk.writes.get();
        maps.get(&disk, Some(0));
        maps.save(&disk);
        maps.save(&disk);
        assert_eq!(disk.writes.get(), before);
        assert!(maps.groups.is_empty());
        assert!(maps.get(&disk, Some(0)).valid().is_some());
    }

    #[test]
    fn what_could_not_be_saved_is_saved_later() {
        let (mut maps, disk) = (Maps::default(), Disk::default());
        maps.create(&disk, 0);
        maps.edit(&disk, 0, |record| record.reset("x", 32, 0));
        disk.broken.set(true);
        maps.save(&disk);
        assert_eq!(maps.problems().len(), 1);
        disk.broken.set(false);
        maps.save(&disk);
        assert!(maps.problems().is_empty());
        assert_eq!(centre(&mut Maps::default(), &disk, 0), Some([32, 0]));
    }

    #[test]
    fn a_file_that_cannot_be_read_is_not_written_over() {
        let disk = Disk::default();
        Maps::default().create(&disk, 0);
        disk.files
            .borrow_mut()
            .insert("maps/0".into(), vec![1, 0, 0]);
        let mut maps = Maps::default();
        assert_eq!(maps.get(&disk, Some(0)), State::Empty);
        assert!(!maps.edit(&disk, 0, |_| {}));
        assert_eq!(maps.create(&disk, 0), Some(PER_FILE));
        maps.save(&disk);
        assert_eq!(disk.files.borrow()["maps/0"], [1, 0, 0]);
    }

    #[test]
    fn a_lost_index_is_made_again() {
        let (mut maps, disk) = (Maps::default(), Disk::default());
        maps.create(&disk, 3);
        maps.edit(&disk, 2, |_| {});
        maps.save(&disk);
        disk.files.borrow_mut().insert(INDEX.into(), vec![1, 77]);
        let mut maps = Maps::default();
        maps.open(&disk);
        assert_eq!([0, 1, 2].map(|id| maps.scale(id)), [Some(3), None, Some(0)]);
        assert_eq!(maps.create(&disk, 0), Some(3));
    }

    #[test]
    fn changes_are_told_every_eleventh_tick() {
        let (mut maps, disk) = (Maps::default(), Disk::default());
        maps.create(&disk, 0);
        maps.tell(0);
        maps.tell(9);
        let told: Vec<_> = (0..22).map(|_| maps.tick()).collect();
        assert_eq!(told[10], [0]);
        assert_eq!(told.concat().len(), 1);
    }

    #[test]
    fn a_player_gets_what_he_asked_for_bit_by_bit() {
        let mut asked = Asked::default();
        asked.add(7, [3, 1, 2, 1]);
        asked.add(8, 0..5000);
        assert_eq!(asked.take(2), [(7, vec![1, 2]), (8, vec![0, 1])]);
        assert_eq!(asked.take(300)[0], (7, vec![3]));
        assert!(asked.take(300).is_empty());
    }

    #[test]
    fn a_client_asks_once_and_then_has_the_map() {
        let mut copies = Copies::default();
        assert_eq!(copies.get_or_ask(None), State::Invalid);
        assert_eq!(copies.get_or_ask(Some(4)), State::Empty);
        assert_eq!(copies.get_or_ask(Some(4)), State::Stub);
        assert_eq!(copies.questions(), [4]);
        assert!(copies.questions().is_empty());
        copies.arrived(4, Record::new(1));
        assert_eq!(
            copies.get(Some(4)).valid().map(|record| record.scale),
            Some(1)
        );
        copies.changed([4, 5]);
        assert!(copies.get(Some(4)).valid().is_some());
        assert_eq!(copies.questions(), [4, 5]);
    }

    #[test]
    fn a_client_forgets_the_oldest_map() {
        let mut copies = Copies::default();
        for id in 0..=KNOWN as u32 {
            copies.arrived(id, Record::new(0));
        }
        assert_eq!(copies.get(Some(0)), State::Empty);
        assert!(copies.get(Some(1)).valid().is_some());
        assert_eq!(copies.maps.len(), copies.order.len());
    }

    #[test]
    fn messages_are_read_as_they_were_written() {
        assert_eq!(ids_from_bytes(&ids_to_bytes(&[1, 1 << 20])), [1, 1 << 20]);
        assert_eq!(ids_from_bytes(&[0, 0, 0, 1, 9]), [1]);
        let mut record = Record::new(2);
        record.reset("minecraft:the_end", 160, -160);
        assert_eq!(map_from_bytes(&map_to_bytes(9, &record)), Some((9, record)));
        assert_eq!(map_from_bytes(&[1, 2]), None);
    }
}
