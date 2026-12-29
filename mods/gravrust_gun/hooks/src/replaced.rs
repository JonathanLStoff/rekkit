//! The blocks in flight that a copy has replaced, but that could not be removed before the server
//! stopped.
//!
//! The two are in different levels, and only one level can be changed at a time: marks on the
//! entities would leave a moment at which both survive a stop, or neither. So the server's stop
//! decides once, for each pair, in a file of the world's. Until then the crossings in memory know.

use crate::flying_block::KIND;
use mod_api::*;
use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The UUIDs of those still to be removed, wherever they are saved.
static REPLACED: Mutex<BTreeSet<u128>> = Mutex::new(BTreeSet::new());

fn replaced() -> MutexGuard<'static, BTreeSet<u128>> {
    REPLACED.lock().unwrap_or_else(PoisonError::into_inner)
}

fn file(host: &dyn ServerHost) -> Option<PathBuf> {
    Some(host.world_dir()?.join("gravrust_gun").join("replaced.txt"))
}

pub fn server_started(host: &dyn ServerHost) {
    let read = file(host).map(|file| read(&file));
    *replaced() = match read {
        Some(Ok(list)) => list,
        Some(Err(error)) => {
            log::error!(
                "which {KIND} were replaced cannot be read: one may be there twice: {error}"
            );
            BTreeSet::new()
        }
        None => BTreeSet::new(),
    };
}

/// Whether `uuid` is one that is to be removed.
pub fn contains(uuid: u128) -> bool {
    replaced().contains(&uuid)
}

/// `uuid` was removed.
pub fn removed(uuid: u128) {
    replaced().remove(&uuid);
}

/// Writes down, before the worlds are saved, that `more` are not to come back either.
pub fn server_stopping(host: &dyn ServerHost, more: impl IntoIterator<Item = u128>) {
    // Its own statement: the lock must be free again before the game is asked anything.
    let mut list = std::mem::take(&mut *replaced());
    list.extend(more);
    let Some(file) = file(host) else {
        if !list.is_empty() {
            log::error!("{} {KIND} may be there twice: no world folder", list.len());
        }
        return;
    };
    // Without the file both are there: twice is better than lost.
    if let Err(error) = write(&file, &list) {
        log::error!("{} {KIND} may be there twice: {error}", list.len());
    }
}

fn read(file: &Path) -> io::Result<BTreeSet<u128>> {
    match std::fs::read_to_string(file) {
        Ok(text) => Ok(from_text(&text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(BTreeSet::new()),
        Err(error) => Err(error),
    }
}

fn write(file: &Path, list: &BTreeSet<u128>) -> io::Result<()> {
    if list.is_empty() {
        return match std::fs::remove_file(file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        };
    }
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let part = file.with_extension("part");
    std::fs::write(&part, to_text(list))?;
    std::fs::rename(part, file)
}

/// One UUID a line.
fn to_text(list: &BTreeSet<u128>) -> String {
    list.iter().map(|uuid| format!("{uuid:032x}\n")).collect()
}

fn from_text(text: &str) -> BTreeSet<u128> {
    text.lines()
        .filter_map(|line| u128::from_str_radix(line.trim(), 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_read_as_it_was_written() {
        let list = BTreeSet::from([0, 1, u128::MAX]);
        assert_eq!(from_text(&to_text(&list)), list);
        assert_eq!(from_text("no uuid\n\n0a\n"), BTreeSet::from([10]));
    }

    #[test]
    fn the_file_is_there_only_while_something_is_in_it() {
        let folder = std::env::temp_dir().join(format!("gravrust_gun-{}", std::process::id()));
        let file = folder.join("deeper").join("replaced.txt");
        assert_eq!(read(&file).unwrap(), BTreeSet::new());
        write(&file, &BTreeSet::new()).unwrap();
        let list = BTreeSet::from([7]);
        write(&file, &list).unwrap();
        assert_eq!(read(&file).unwrap(), list);
        write(&file, &BTreeSet::new()).unwrap();
        assert!(!file.exists());
        std::fs::remove_dir(folder.join("deeper")).unwrap();
        std::fs::remove_dir(folder).unwrap();
    }
}
