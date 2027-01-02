//! A computer's files (`FileSystem`, `FileMount`): real folders of the world joined to one tree, and the read-only
//! `rom`. Programs are untrusted: every path is cleaned, so no name leads out of a mounted folder.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Bytes a file or folder counts at least.
const BLOCK: u64 = 512;
const MAX_HANDLES: usize = 128;

type Res<T> = Result<T, String>;

fn fail<T>(message: &str) -> Res<T> {
    Err(message.into())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// Path from the top of the mount, and contents.
    Fixed(Vec<(Cow<'static, str>, Cow<'static, [u8]>)>),
    /// A folder, and the bytes it may hold.
    Folder(PathBuf, u64),
}

#[derive(Debug, Clone)]
struct Mount {
    at: String,
    label: String,
    source: Source,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Read,
    Write,
    Append,
}

#[derive(Debug)]
struct Handle {
    mount: String,
    path: String,
    mode: Mode,
    /// What was read, or what is not written yet.
    data: Vec<u8>,
    at: usize,
}

#[derive(Debug, Default)]
pub struct Files {
    mounts: Vec<Mount>,
    handles: BTreeMap<u32, Handle>,
    /// Never given out twice: a program may keep the handle of a closed file.
    next: u32,
}

/// A number no computer (or disk) of this world has yet, for a new folder in `all` (`getUserDir`).
pub fn new_id(all: &Path, first: u32) -> std::io::Result<u32> {
    let last = all.join("lastid.txt");
    let kept = fs::read_to_string(&last).ok();
    let next = kept.and_then(|n| n.lines().next()?.trim().parse::<u32>().ok());
    let mut id = next.map_or(first, |n| n.saturating_add(1));
    while all.join(id.to_string()).exists() {
        id += 1;
    }
    fs::create_dir_all(all.join(id.to_string()))?;
    fs::write(last, id.to_string())?;
    Ok(id)
}

/// Cleans a path (`sanitizePath`). It starts with ".." when it leads out of the computer.
pub fn clean(path: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    for part in path.split(['/', '\\']) {
        let part: String = part
            .chars()
            .filter(|c| !c.is_control() && !"\"<>|*:?".contains(*c))
            .take(255)
            .collect();
        // Windows ignores spaces and dots at the end of a name: ".. " would be the folder above.
        let bare = part.trim_end_matches(' ');
        if bare == ".." {
            if parts.last().is_none_or(|p| p == "..") {
                parts.push("..".into());
            } else {
                parts.pop();
            }
            continue;
        }
        let bare = bare.trim_end_matches([' ', '.']);
        if !bare.is_empty() {
            parts.push(bare.into());
        }
    }
    parts.join("/")
}

pub fn combine(a: &str, b: &str) -> String {
    match (a.is_empty(), b.is_empty()) {
        (true, _) => clean(b),
        (_, true) => clean(a),
        _ => clean(&format!("{a}/{b}")),
    }
}

pub fn name(path: &str) -> String {
    let path = clean(path);
    match path.rsplit('/').next() {
        Some(name) if !name.is_empty() => name.into(),
        _ => "root".into(),
    }
}

/// `path` as seen from `folder`, when it is in there.
fn inside<'a>(folder: &str, path: &'a str) -> Option<&'a str> {
    if folder.is_empty() {
        return Some(path);
    }
    let rest = path.strip_prefix(folder)?;
    if rest.is_empty() {
        Some(rest)
    } else {
        rest.strip_prefix('/')
    }
}

/// Names that are devices on Windows, whatever follows the first dot.
fn device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    let upper = stem.to_ascii_uppercase();
    let numbered = |p: &str| {
        upper
            .strip_prefix(p)
            .is_some_and(|n| n.chars().count() == 1 && !n.starts_with(|c: char| c.is_alphabetic()))
    };
    ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&upper.as_str())
        || numbered("COM")
        || numbered("LPT")
}

fn used(folder: &PathBuf) -> u64 {
    let Ok(entries) = fs::read_dir(folder) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| match entry.file_type() {
            Ok(kind) if kind.is_dir() => BLOCK + used(&entry.path()),
            _ => size_of(&entry),
        })
        .sum()
}

fn size_of(entry: &fs::DirEntry) -> u64 {
    let len = entry.metadata().map_or(0, |m| m.len());
    (entry.file_name().len() as u64 + len).max(BLOCK)
}

impl Mount {
    fn real(&self, path: &str) -> Res<PathBuf> {
        let Source::Folder(folder, _) = &self.source else {
            return fail("Access denied");
        };
        let mut real = folder.clone();
        for part in path.split('/').filter(|p| !p.is_empty()) {
            if part == ".." {
                return fail("Invalid Path");
            }
            if device(part) {
                return fail("Access denied");
            }
            real.push(part);
        }
        Ok(real)
    }

    fn exists(&self, path: &str) -> bool {
        path.is_empty() || self.is_file(path) || self.is_dir(path)
    }

    fn is_file(&self, path: &str) -> bool {
        match &self.source {
            Source::Fixed(files) => files.iter().any(|(p, _)| *p == path),
            Source::Folder(..) => self.real(path).is_ok_and(|p| p.is_file()),
        }
    }

    fn is_dir(&self, path: &str) -> bool {
        path.is_empty()
            || match &self.source {
                Source::Fixed(files) => files
                    .iter()
                    .any(|(p, _)| inside(path, p).is_some_and(|rest| !rest.is_empty())),
                Source::Folder(..) => self.real(path).is_ok_and(|p| p.is_dir()),
            }
    }

    fn list(&self, path: &str) -> Vec<String> {
        let mut names: Vec<String> = match &self.source {
            Source::Fixed(files) => files
                .iter()
                .filter_map(|(p, _)| inside(path, p)?.split('/').next())
                .map(str::to_string)
                .collect(),
            Source::Folder(..) => self
                .real(path)
                .ok()
                .and_then(|p| fs::read_dir(p).ok())
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect(),
        };
        names.sort();
        names.dedup();
        names
    }

    fn read(&self, path: &str) -> Res<Vec<u8>> {
        match &self.source {
            Source::Fixed(files) => files
                .iter()
                .find(|(p, _)| *p == path)
                .map(|(_, data)| data.to_vec())
                .ok_or_else(|| "No such file".into()),
            Source::Folder(..) => {
                fs::read(self.real(path)?).map_err(|_| "No such file".to_string())
            }
        }
    }

    fn free(&self) -> u64 {
        match &self.source {
            Source::Fixed(_) => 0,
            Source::Folder(folder, limit) => limit.saturating_sub(used(folder)),
        }
    }
}

impl Files {
    pub fn mount(&mut self, at: &str, label: &str, source: Source) {
        let at = clean(at);
        self.mounts.retain(|m| m.at != at);
        self.mounts.push(Mount {
            at,
            label: label.into(),
            source,
        });
    }

    /// Mounts at the first free name of `at`, `at2`, `at3`...; which one.
    pub fn mount_free(&mut self, at: &str, label: &str, source: Source) -> String {
        let mut place = at.to_string();
        let mut n = 2;
        while self.exists(&place) {
            place = format!("{at}{n}");
            n += 1;
        }
        self.mount(&place, label, source);
        place
    }

    pub fn unmount(&mut self, at: &str) {
        let open: Vec<u32> = self
            .handles
            .iter()
            .filter(|(_, h)| h.mount == at)
            .map(|(id, _)| *id)
            .collect();
        open.into_iter().for_each(|id| self.close(id));
        self.mounts.retain(|m| m.at != at);
    }

    /// The mount that holds a clean path, and the path in it.
    fn find<'a>(&self, path: &'a str) -> Res<(&Mount, &'a str)> {
        if path == ".." || path.starts_with("../") {
            return fail("Invalid Path");
        }
        self.mounts
            .iter()
            .filter_map(|m| Some((m, inside(&m.at, path)?)))
            .min_by_key(|(_, rest)| rest.len())
            .ok_or_else(|| "Invalid Path".into())
    }

    pub fn exists(&self, path: &str) -> bool {
        let path = clean(path);
        self.find(&path).is_ok_and(|(m, p)| m.exists(p))
    }

    pub fn is_dir(&self, path: &str) -> bool {
        let path = clean(path);
        self.find(&path).is_ok_and(|(m, p)| m.is_dir(p))
    }

    pub fn read_only(&self, path: &str) -> bool {
        let path = clean(path);
        self.find(&path)
            .is_ok_and(|(m, p)| p.is_empty() || matches!(m.source, Source::Fixed(_)))
    }

    pub fn list(&self, path: &str) -> Res<Vec<String>> {
        let path = clean(path);
        let (mount, rest) = self.find(&path)?;
        if !mount.exists(rest) {
            return fail("No such file");
        }
        if !mount.is_dir(rest) {
            return fail("Not a directory");
        }
        let mut names = mount.list(rest);
        for other in &self.mounts {
            let (parent, name) = other.at.rsplit_once('/').unwrap_or(("", &other.at));
            if parent == path && !name.is_empty() && !names.iter().any(|n| n == name) {
                names.push(name.into());
            }
        }
        names.sort();
        Ok(names)
    }

    pub fn size(&self, path: &str) -> Res<u64> {
        let path = clean(path);
        let (mount, rest) = self.find(&path)?;
        if mount.is_dir(rest) {
            return Ok(BLOCK);
        }
        let len = match &mount.source {
            Source::Fixed(_) => mount.read(rest)?.len() as u64,
            Source::Folder(..) => fs::metadata(mount.real(rest)?)
                .map_err(|_| "No such file")?
                .len(),
        };
        Ok((name(&path).len() as u64 + len).max(BLOCK))
    }

    pub fn drive(&self, path: &str) -> Res<Option<String>> {
        let path = clean(path);
        let (mount, rest) = self.find(&path)?;
        Ok(mount.exists(rest).then(|| mount.label.clone()))
    }

    pub fn free_space(&self, path: &str) -> Res<u64> {
        let path = clean(path);
        let (mount, _) = self.find(&path)?;
        Ok(mount.free().saturating_sub(self.waiting(&mount.at)))
    }

    /// Bytes written to open files of a mount but not stored yet.
    fn waiting(&self, mount: &str) -> u64 {
        self.handles
            .values()
            .filter(|h| h.mode != Mode::Read && h.mount == mount)
            .map(|h| h.data.len() as u64)
            .sum()
    }

    fn writable<'a>(&self, path: &'a str) -> Res<(&Mount, &'a str)> {
        let (mount, rest) = self.find(path)?;
        if rest.is_empty() || matches!(mount.source, Source::Fixed(_)) {
            return fail("Access denied");
        }
        Ok((mount, rest))
    }

    pub fn make_dir(&self, path: &str) -> Res<()> {
        let path = clean(path);
        let (mount, rest) = self.find(&path)?;
        if rest.is_empty() {
            return Ok(());
        }
        let (_, rest) = self.writable(&path)?;
        if mount.is_file(rest) {
            return fail("File exists");
        }
        if mount.is_dir(rest) {
            return Ok(());
        }
        // Every missing folder on the way counts.
        let missing = rest
            .match_indices('/')
            .map(|(i, _)| &rest[..i])
            .filter(|p| !mount.is_dir(p))
            .count() as u64
            + 1;
        if self.free_space(&path)? < missing * BLOCK {
            return fail("Not enough space to create directory");
        }
        fs::create_dir_all(mount.real(rest)?).map_err(|_| "Access denied".into())
    }

    pub fn delete(&self, path: &str) -> Res<()> {
        let path = clean(path);
        let (mount, rest) = self.writable(&path)?;
        let real = mount.real(rest)?;
        let done = if mount.is_dir(rest) {
            fs::remove_dir_all(real)
        } else if mount.is_file(rest) {
            fs::remove_file(real)
        } else {
            Ok(())
        };
        done.map_err(|_| "Access denied".into())
    }

    fn check_copy(&self, from: &str, to: &str, what: &str) -> Res<()> {
        self.writable(to)?;
        if !self.exists(from) {
            return fail("No such file");
        }
        if self.exists(to) {
            return fail("File exists");
        }
        if inside(from, to).is_some() {
            return Err(format!("Can't {what} a directory inside itself"));
        }
        Ok(())
    }

    pub fn copy(&self, from: &str, to: &str) -> Res<()> {
        let (from, to) = (clean(from), clean(to));
        self.check_copy(&from, &to, "copy")?;
        self.copy_all(&from, &to)
    }

    fn copy_all(&self, from: &str, to: &str) -> Res<()> {
        if self.is_dir(from) {
            self.make_dir(to)?;
            for name in self.list(from)? {
                self.copy_all(&format!("{from}/{name}"), &format!("{to}/{name}"))?;
            }
            return Ok(());
        }
        if self.size(from)? > self.free_space(to)? {
            return fail("Copy failed.");
        }
        let (source, rest) = self.find(from)?;
        let data = source.read(rest)?;
        let (target, rest) = self.writable(to)?;
        let real = target.real(rest)?;
        real.parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(real, data))
            .map_err(|_| "Copy failed.".into())
    }

    pub fn rename(&self, from: &str, to: &str) -> Res<()> {
        let (from, to) = (clean(from), clean(to));
        self.writable(&from)?;
        self.check_copy(&from, &to, "move")?;
        self.copy_all(&from, &to)?;
        self.delete(&from)
    }

    /// Opens a file; the number of its handle.
    pub fn open(&mut self, path: &str, mode: Mode) -> Res<u32> {
        let path = clean(path);
        let (mount, rest) = if mode == Mode::Read {
            self.find(&path)?
        } else {
            self.writable(&path)?
        };
        let open = self.handles.values();
        if open.filter(|h| h.mount == mount.at).count() >= MAX_HANDLES {
            return fail("Too many open file handles.");
        }
        let mut data = Vec::new();
        if mode == Mode::Read {
            data = mount.read(rest)?;
        } else {
            let real = mount.real(rest)?;
            if mount.is_dir(rest) {
                return fail("Access denied");
            }
            if !real.exists() && self.free_space(&path)? < BLOCK {
                return fail("Not enough space to create file");
            }
            // The original does not make the folders of a new file; the mount's own it does.
            if let Source::Folder(root, _) = &mount.source {
                fs::create_dir_all(root).map_err(|_| "Access denied")?;
            }
            fs::OpenOptions::new()
                .create(true)
                .append(mode == Mode::Append)
                .write(true)
                .truncate(mode == Mode::Write)
                .open(real)
                .map_err(|_| "Access denied")?;
        }
        let handle = Handle {
            mount: mount.at.clone(),
            path: rest.into(),
            mode,
            data,
            at: 0,
        };
        let id = self.next;
        self.next += 1;
        self.handles.insert(id, handle);
        Ok(id)
    }

    fn handle(&mut self, id: u32) -> Option<&mut Handle> {
        self.handles.get_mut(&id)
    }

    pub fn read_byte(&mut self, id: u32) -> Option<u8> {
        let handle = self.handle(id)?;
        let byte = *handle.data.get(handle.at)?;
        handle.at += 1;
        Some(byte)
    }

    pub fn read_line(&mut self, id: u32) -> Option<Vec<u8>> {
        let handle = self.handle(id)?;
        let rest = handle.data.get(handle.at..).filter(|r| !r.is_empty())?;
        let end = rest.iter().position(|b| *b == b'\n');
        let line = &rest[..end.unwrap_or(rest.len())];
        let line = line.strip_suffix(b"\r").unwrap_or(line).to_vec();
        handle.at += end.map_or(rest.len(), |e| e + 1);
        Some(line)
    }

    pub fn read_all(&mut self, id: u32) -> Vec<u8> {
        let lines: Vec<_> = std::iter::from_fn(|| self.read_line(id)).collect();
        lines.join(&b'\n')
    }

    pub fn write(&mut self, id: u32, bytes: &[u8]) -> Res<()> {
        let Some(handle) = self.handles.get(&id) else {
            return Ok(());
        };
        // The folder is measured when the waiting bytes are stored, not at every small write.
        let limit = match self.mounts.iter().find(|m| m.at == handle.mount) {
            Some(mount) if handle.data.len() + bytes.len() > 4096 || handle.at == 0 => {
                Some(mount.free().saturating_sub(self.waiting(&handle.mount)))
            }
            Some(_) => None,
            None => return Ok(()),
        };
        let left = limit.unwrap_or(handle.at as u64);
        if (bytes.len() as u64) > left {
            return fail("Not enough space to write to file");
        }
        if let Some(handle) = self.handle(id) {
            handle.data.extend_from_slice(bytes);
            // While writing, `at` is the space known to be left (never 0, which asks again).
            handle.at = (left as usize - bytes.len()).max(1);
        }
        self.flush_when(id, 4096);
        Ok(())
    }

    fn flush_when(&mut self, id: u32, size: usize) {
        let Some(handle) = self.handles.get_mut(&id) else {
            return;
        };
        if handle.mode == Mode::Read || handle.data.len() < size {
            return;
        }
        if let Some(mount) = self.mounts.iter().find(|m| m.at == handle.mount) {
            store(mount, handle);
        }
        handle.data.clear();
    }

    pub fn flush(&mut self, id: u32) {
        self.flush_when(id, 1);
    }

    pub fn close(&mut self, id: u32) {
        self.flush(id);
        self.handles.remove(&id);
    }

    pub fn close_all(&mut self) {
        let open: Vec<u32> = self.handles.keys().copied().collect();
        open.into_iter().for_each(|id| self.close(id));
    }
}

/// Appends a handle's waiting bytes to its file. IO errors are ignored, as in the original.
fn store(mount: &Mount, handle: &Handle) {
    use std::io::Write;
    if handle.mode == Mode::Read || handle.data.is_empty() {
        return;
    }
    if let Ok(real) = mount.real(&handle.path) {
        let file = fs::OpenOptions::new().append(true).open(real);
        let _ = file.and_then(|mut f| f.write_all(&handle.data));
    }
}
