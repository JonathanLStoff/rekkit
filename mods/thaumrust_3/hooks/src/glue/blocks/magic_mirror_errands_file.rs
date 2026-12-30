//! The errands of all levels in one file of the world, as they were at the last save of the world.
//!
//! A level's saved data does not do: a mod can write only that of the level that ticks, a region has none, and a
//! stack sent after the last tick of its target's level would be in neither.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use mod_api::*;
use rekkit_hooks::component_text;
use serde::{Deserialize, Serialize};
use tc::magic_mirror::Place;

use super::magic_mirror_errands::Errand;
use super::removed::Removed;

const NAME: &str = "mirror_errands.json";
/// Where one that cannot be read is put aside.
const UNREAD: &str = "mirror_errands.unread.json";

/// How long after a save of the server's the regions may still write their parts of it: each does so at the end
/// of its next tick, and no hook tells when.
const REGIONS_SAVE: Duration = Duration::from_secs(5);

type Sent = (String, [i32; 3], Errand);

/// What is known of the file of the open world.
pub struct File(Mutex<State>);

struct State {
    read: bool,
    written: Vec<Sent>,
    /// The last access failed, which was logged.
    failed: bool,
    /// The last save of the server's.
    saved: Option<Instant>,
}

#[derive(Serialize, Deserialize)]
struct Line {
    to: Place,
    errand: Errand,
    stack: Option<String>,
}

impl File {
    pub const fn new() -> Self {
        Self(Mutex::new(State::NEW))
    }

    /// Before the errands of a tick: queues what an earlier run of the server left, once.
    pub fn restore(&self, files: &dyn ConfigFiles, errands: &Removed<Errand>) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if state.read {
            return;
        }
        let saved = match path(NAME).and_then(|name| files.read(&name)) {
            Ok(bytes) => decode(&bytes).unwrap_or_else(|| {
                log::error!("{NAME} cannot be read; it is kept as {UNREAD}");
                if let Err(error) = path(UNREAD).and_then(|name| files.write(&name, &bytes)) {
                    log::error!("{UNREAD} was not written: {error}");
                }
                Vec::new()
            }),
            Err(ConfigFileError::NotFound) => Vec::new(),
            // Tried again in the next tick, and not written over until then.
            Err(error) => return state.fail("read", &error),
        };
        for (dimension, pos, errand) in &saved {
            errands.push_new(dimension, *pos, errand.clone());
        }
        state.read = true;
        state.written = saved;
        state.failed = false;
    }

    /// The server saves: writes what waits now, and lets the regions do so for a while.
    pub fn save(&self, files: &dyn ConfigFiles, errands: &Removed<Errand>, now: Instant) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).saved = Some(now);
        self.keep(files, errands);
    }

    /// Whether a region may still have to write its part of the last save.
    pub fn regions_may_save(&self, now: Instant) -> bool {
        let state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        (state.saved).is_some_and(|saved| now.saturating_duration_since(saved) < REGIONS_SAVE)
    }

    /// Writes what waits now, if that changed. Only for a save: it waits for the disk.
    pub fn keep(&self, files: &dyn ConfigFiles, errands: &Removed<Errand>) {
        // Locked first, so that of two regions the later one writes the later state.
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if !state.read {
            return;
        }
        let mut now = errands.all();
        now.retain(|(.., errand)| errand.outlives_the_server());
        if now == state.written {
            return;
        }
        match path(NAME).and_then(|name| files.write(&name, &encode(&now))) {
            Ok(()) => {
                state.written = now;
                state.failed = false;
            }
            Err(error) => state.fail("written", &error),
        }
    }

    /// `server_stopped`: the next world has a file of its own.
    pub fn forget(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = State::NEW;
    }
}

impl State {
    const NEW: Self = Self {
        read: false,
        written: Vec::new(),
        failed: false,
        saved: None,
    };

    fn fail(&mut self, what: &str, error: &ConfigFileError) {
        if !self.failed {
            log::error!("{NAME} was not {what}: {error}");
        }
        self.failed = true;
    }
}

fn path(name: &str) -> Result<ConfigPath, ConfigFileError> {
    ConfigPath::new(name)
}

fn encode(sent: &[Sent]) -> Vec<u8> {
    let lines = sent.iter().map(|(dimension, pos, errand)| Line {
        to: Place::new(dimension, *pos),
        errand: errand.clone(),
        stack: errand.stack().and_then(component_text::write),
    });
    serde_json::json!(lines.collect::<Vec<_>>())
        .to_string()
        .into_bytes()
}

fn decode(bytes: &[u8]) -> Option<Vec<Sent>> {
    let lines: Vec<Line> = serde_json::from_slice(bytes).ok()?;
    let sent = lines.into_iter().map(|line| {
        let stack = match &line.stack {
            Some(text) => Some(component_text::read(text)?),
            None => None,
        };
        let errand = line.errand.with_stack(stack);
        Some((line.to.dimension, line.to.pos, errand))
    });
    sent.collect()
}

#[cfg(test)]
mod tests {
    use super::super::magic_mirror_errands::{Kind, errand};
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;

    const NETHER: &str = "minecraft:the_nether";
    const TO: [i32; 3] = [1, 64, -3];

    /// The world's folder, which outlives a server.
    #[derive(Default)]
    struct Folder {
        files: RefCell<HashMap<String, Vec<u8>>>,
        broken: Cell<bool>,
        writes: Cell<u32>,
    }

    impl Folder {
        fn check(&self) -> Result<(), ConfigFileError> {
            if self.broken.get() {
                return Err(ConfigFileError::Io("broken".into()));
            }
            Ok(())
        }
    }

    impl ConfigFiles for Folder {
        fn read(&self, file: &ConfigPath) -> Result<Vec<u8>, ConfigFileError> {
            self.check()?;
            let files = self.files.borrow();
            let bytes = files.get(&String::from(file)).cloned();
            bytes.ok_or(ConfigFileError::NotFound)
        }

        fn write(&self, file: &ConfigPath, bytes: &[u8]) -> Result<(), ConfigFileError> {
            self.check()?;
            self.writes.set(self.writes.get() + 1);
            let mut files = self.files.borrow_mut();
            files.insert(String::from(file), bytes.to_vec());
            Ok(())
        }

        fn list(
            &self,
            _: &ConfigPath,
            _: Option<&str>,
            _: u32,
        ) -> Result<Vec<ConfigEntry>, ConfigFileError> {
            unimplemented!()
        }

        fn stat(&self, _: &ConfigPath) -> Result<Option<ConfigStat>, ConfigFileError> {
            unimplemented!()
        }

        fn delete(&self, _: &ConfigPath) -> Result<(), ConfigFileError> {
            unimplemented!()
        }
    }

    /// One run of the server: its memory, which a stop clears.
    struct Server {
        file: File,
        errands: Removed<Errand>,
    }

    impl Server {
        fn start() -> Self {
            Self {
                file: File::new(),
                errands: Removed::new(),
            }
        }

        /// The end of a level's tick in the server's own part, as `magic_mirror_errands::tick`: the stacks that
        /// came out.
        fn tick(&self, folder: &Folder, dimension: &str) -> Vec<Option<Compound>> {
            self.file.restore(folder, &self.errands);
            let ready = self.errands.take_held(dimension, |_| true);
            let stacks = ready.into_iter().map(|(_, sent)| sent.stack().cloned());
            stacks.collect()
        }

        fn save(&self, folder: &Folder) {
            self.file.save(folder, &self.errands, Instant::now());
        }

        fn send(&self, kind: Kind, stack: Option<Compound>) {
            let from = Place::new("minecraft:overworld", TO);
            self.errands.push(NETHER, TO, errand(kind, from, stack));
        }
    }

    fn stack() -> Compound {
        let name = Tag::String("Büro".into());
        let components = Tag::Compound([("name".into(), name)].into());
        [
            ("count".into(), Tag::Int(64)),
            ("components".into(), components),
        ]
        .into()
    }

    #[test]
    fn a_stack_sent_in_the_last_tick_arrives_once_after_a_restart() {
        let folder = Folder::default();
        let server = Server::start();
        assert!(server.tick(&folder, NETHER).is_empty());
        // The nether ticked before the overworld, whose tick is the server's last.
        server.send(Kind::Arrive, Some(stack()));
        assert!(server.tick(&folder, "minecraft:overworld").is_empty());
        server.save(&folder);

        let server = Server::start();
        assert!(server.tick(&folder, "minecraft:overworld").is_empty());
        assert_eq!(server.tick(&folder, NETHER), [Some(stack())]);
        assert!(server.tick(&folder, NETHER).is_empty());
        server.save(&folder);

        let server = Server::start();
        assert!(server.tick(&folder, NETHER).is_empty());
    }

    #[test]
    fn ticks_write_nothing_and_a_save_writes_once() {
        let folder = Folder::default();
        let server = Server::start();
        for _ in 0..20 {
            server.send(Kind::Arrive, Some(stack()));
            server.tick(&folder, "minecraft:overworld");
        }
        assert_eq!(folder.writes.get(), 0);
        // `world_save_start`, then `level_save` for each level.
        server.save(&folder);
        server.save(&folder);
        assert_eq!(folder.writes.get(), 1);
        assert_eq!(Server::start().tick(&folder, NETHER).len(), 20);
    }

    #[test]
    fn regions_write_only_for_a_while_after_a_save() {
        let folder = Folder::default();
        let server = Server::start();
        let now = Instant::now();
        assert!(!server.file.regions_may_save(now));
        server.file.save(&folder, &server.errands, now);
        assert!(server.file.regions_may_save(now));
        assert!(!server.file.regions_may_save(now + REGIONS_SAVE));
        server.file.forget();
        assert!(!server.file.regions_may_save(now));
    }

    #[test]
    fn a_world_does_not_get_the_errands_of_the_last_one() {
        let (one, other) = (Folder::default(), Folder::default());
        let server = Server::start();
        server.send(Kind::Arrive, Some(stack()));
        server.tick(&one, "minecraft:overworld");
        server.save(&one);
        server.errands.clear();
        server.file.forget();
        assert!(server.tick(&other, NETHER).is_empty());
        server.file.forget();
        assert_eq!(server.tick(&one, NETHER), [Some(stack())]);
    }

    #[test]
    fn a_question_is_not_asked_again_after_a_restart() {
        let folder = Folder::default();
        let server = Server::start();
        server.send(Kind::Ask(7), None);
        server.send(Kind::Unlink, None);
        server.tick(&folder, "minecraft:overworld");
        server.save(&folder);
        assert_eq!(Server::start().tick(&folder, NETHER), [None]);
    }

    #[test]
    fn a_file_that_cannot_be_opened_for_a_while_loses_nothing() {
        let folder = Folder::default();
        let server = Server::start();
        server.send(Kind::Arrive, Some(stack()));
        server.tick(&folder, "minecraft:overworld");
        server.save(&folder);

        let server = Server::start();
        folder.broken.set(true);
        assert!(server.tick(&folder, NETHER).is_empty());
        server.save(&folder);
        server.send(Kind::Unlink, None);
        folder.broken.set(false);
        assert_eq!(server.tick(&folder, NETHER), [None, Some(stack())]);
    }

    #[test]
    fn a_damaged_file_is_put_aside() {
        let folder = Folder::default();
        let damaged = b"[{".to_vec();
        let mut files = folder.files.borrow_mut();
        files.insert(NAME.into(), damaged.clone());
        drop(files);
        let server = Server::start();
        server.send(Kind::Arrive, Some(stack()));
        server.tick(&folder, "minecraft:overworld");
        server.save(&folder);
        assert_eq!(folder.files.borrow()[UNREAD], damaged);
        assert_eq!(Server::start().tick(&folder, NETHER), [Some(stack())]);
    }
}
