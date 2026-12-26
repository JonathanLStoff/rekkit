//! Lua values, tables and the heap they live in. Tables, functions, coroutines and captured variables are
//! indices into the heap, which frees what can no longer be reached (`Heap::sweep`).

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use super::code::Proto;
use super::vm::Thread;

/// A Lua string: bytes, not text.
pub type Str = Arc<[u8]>;

pub fn s(text: &str) -> Value {
    Value::Str(text.as_bytes().into())
}

#[derive(Debug, Clone, Default)]
pub enum Value {
    #[default]
    Nil,
    Bool(bool),
    Num(f64),
    Str(Str),
    Table(u32),
    Func(u32),
    /// A function of the machine (`lib`) or of its host, by number.
    Native(u32),
    Thread(u32),
    /// A captured local's box; only in a function's local slots, never seen by a program.
    Cell(u32),
}

impl Value {
    pub fn truthy(&self) -> bool {
        !matches!(self, Value::Nil | Value::Bool(false))
    }

    pub fn is_nil(&self) -> bool {
        matches!(self, Value::Nil)
    }

    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Nil => "nil",
            Value::Bool(_) => "boolean",
            Value::Num(_) => "number",
            Value::Str(_) => "string",
            Value::Table(_) => "table",
            Value::Func(_) | Value::Native(_) | Value::Cell(_) => "function",
            Value::Thread(_) => "thread",
        }
    }

    /// The number, or the number a string spells.
    pub fn to_num(&self) -> Option<f64> {
        match self {
            Value::Num(n) => Some(*n),
            Value::Str(text) => super::lex::number(text),
            _ => None,
        }
    }

    /// The bytes of a string or of a number's text.
    pub fn to_bytes(&self) -> Option<Str> {
        match self {
            Value::Str(text) => Some(text.clone()),
            Value::Num(n) => Some(number_text(*n).into_bytes().into()),
            _ => None,
        }
    }

    /// The text for people; bytes that are no text are replaced.
    pub fn to_text(&self) -> Option<String> {
        self.to_bytes()
            .map(|b| String::from_utf8_lossy(&b).into_owned())
    }
}

/// `LuaDouble.tojstring`: whole numbers without a point, the rest as Java writes a `float`.
pub fn number_text(n: f64) -> String {
    if n.is_nan() {
        return "nan".into();
    }
    if n.is_infinite() {
        return if n < 0.0 { "-inf" } else { "inf" }.into();
    }
    if n as i64 as f64 == n && n.abs() < 9.3e18 {
        return (n as i64).to_string();
    }
    let f = n as f32;
    if f.is_infinite() {
        return if f < 0.0 { "-Infinity" } else { "Infinity" }.into();
    }
    if f == 0.0 {
        return "0.0".into();
    }
    if (1e-3..1e7).contains(&f.abs()) {
        let text = f.to_string();
        return if text.contains('.') {
            text
        } else {
            text + ".0"
        };
    }
    let text = format!("{f:e}");
    let (digits, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let point = if digits.contains('.') { "" } else { ".0" };
    format!("{digits}{point}E{exponent}")
}

impl PartialEq for Value {
    /// Raw equality.
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Nil, Value::Nil) => true,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Num(a), Value::Num(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Table(a), Value::Table(b))
            | (Value::Func(a), Value::Func(b))
            | (Value::Native(a), Value::Native(b))
            | (Value::Thread(a), Value::Thread(b))
            | (Value::Cell(a), Value::Cell(b)) => a == b,
            _ => false,
        }
    }
}

/// A table's key: any value but nil and NaN, which `Table::set` refuses.
#[derive(Debug, Clone, PartialEq)]
struct Key(Value);

impl Eq for Key {}

impl Hash for Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::mem::discriminant(&self.0).hash(state);
        match &self.0 {
            Value::Nil => {}
            Value::Bool(b) => b.hash(state),
            // 0 and -0 are one key.
            Value::Num(n) => (if *n == 0.0 { 0.0 } else { *n }).to_bits().hash(state),
            Value::Str(text) => text.hash(state),
            Value::Table(i)
            | Value::Func(i)
            | Value::Native(i)
            | Value::Thread(i)
            | Value::Cell(i) => i.hash(state),
        }
    }
}

/// A table: a list for the keys 1.., the rest in the order they were added. A removed entry stays as nil until the
/// table grows, so a program may clear entries while it walks the table.
#[derive(Debug, Default)]
pub struct Table {
    list: Vec<Value>,
    entries: Vec<(Value, Value)>,
    index: HashMap<Key, usize>,
    pub meta: Option<u32>,
}

/// The place of a whole number of 1 or more in the list part.
fn list_index(key: &Value) -> Option<usize> {
    match key {
        Value::Num(n) if *n >= 1.0 && *n < 4e9 && n.fract() == 0.0 => Some(*n as usize - 1),
        _ => None,
    }
}

impl Table {
    pub fn get(&self, key: &Value) -> Value {
        if let Some(value) = list_index(key).and_then(|i| self.list.get(i)) {
            return value.clone();
        }
        if self.index.is_empty() || key.is_nil() {
            return Value::Nil;
        }
        self.index
            .get(&Key(key.clone()))
            .map(|&i| self.entries[i].1.clone())
            .unwrap_or_default()
    }

    pub fn get_str(&self, key: &str) -> Value {
        self.get(&s(key))
    }

    /// Sets an entry; false for a key that cannot be one (nil, NaN).
    pub fn set(&mut self, key: Value, value: Value) -> bool {
        match &key {
            Value::Nil => return false,
            Value::Num(n) if n.is_nan() => return false,
            _ => {}
        }
        if let Some(i) = list_index(&key) {
            if let Some(place) = self.list.get_mut(i) {
                *place = value;
                return true;
            }
            if i == self.list.len() && !value.is_nil() {
                self.drop_entry(&key);
                self.list.push(value);
                self.pull_in();
                return true;
            }
        }
        let key = Key(key);
        if let Some(&i) = self.index.get(&key) {
            self.entries[i].1 = value;
            return true;
        }
        if value.is_nil() {
            return true;
        }
        if self.entries.len() == self.entries.capacity() {
            self.compact();
        }
        self.index.insert(key.clone(), self.entries.len());
        self.entries.push((key.0, value));
        true
    }

    fn drop_entry(&mut self, key: &Value) {
        if self.index.is_empty() {
            return;
        }
        if let Some(&i) = self.index.get(&Key(key.clone())) {
            self.entries[i].1 = Value::Nil;
        }
    }

    /// Moves the entries that follow the list's end into it.
    fn pull_in(&mut self) {
        while !self.index.is_empty() {
            let key = Key(Value::Num(self.list.len() as f64 + 1.0));
            let Some(&i) = self.index.get(&key) else {
                return;
            };
            let value = std::mem::take(&mut self.entries[i].1);
            if value.is_nil() {
                return;
            }
            self.list.push(value);
        }
    }

    /// Forgets the removed entries, when enough of them wait.
    fn compact(&mut self) {
        let live = self.entries.iter().filter(|e| !e.1.is_nil()).count();
        if self.entries.len() < 8 || live * 2 > self.entries.len() {
            return;
        }
        self.entries.retain(|e| !e.1.is_nil());
        self.index = self
            .entries
            .iter()
            .enumerate()
            .map(|(i, e)| (Key(e.0.clone()), i))
            .collect();
    }

    /// `#t`: a border.
    pub fn len(&self) -> usize {
        match self.list.last() {
            Some(Value::Nil) => {
                let (mut low, mut high) = (0, self.list.len());
                while high - low > 1 {
                    let mid = (low + high) / 2;
                    if self.list[mid - 1].is_nil() {
                        high = mid;
                    } else {
                        low = mid;
                    }
                }
                low
            }
            _ => self.list.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The entry after `key` (nil: the first); None for a key the table does not know.
    pub fn next(&self, key: &Value) -> Option<Option<(Value, Value)>> {
        let mut at = match key {
            Value::Nil => 0,
            _ => match list_index(key) {
                Some(i) if i < self.list.len() => i + 1,
                _ => self.list.len() + self.index.get(&Key(key.clone()))? + 1,
            },
        };
        while at < self.list.len() {
            if !self.list[at].is_nil() {
                return Some(Some((Value::Num(at as f64 + 1.0), self.list[at].clone())));
            }
            at += 1;
        }
        let rest = &self.entries[(at - self.list.len()).min(self.entries.len())..];
        Some(rest.iter().find(|e| !e.1.is_nil()).cloned())
    }

    pub fn insert(&mut self, at: usize, value: Value) {
        let len = self.len();
        for i in (at..=len).rev() {
            let moved = self.get(&Value::Num(i as f64));
            self.set(Value::Num(i as f64 + 1.0), moved);
        }
        self.set(Value::Num(at as f64), value);
    }

    pub fn remove(&mut self, at: usize) -> Value {
        let len = self.len();
        let gone = self.get(&Value::Num(at as f64));
        for i in at..len {
            let moved = self.get(&Value::Num(i as f64 + 1.0));
            self.set(Value::Num(i as f64), moved);
        }
        self.set(Value::Num(len as f64), Value::Nil);
        gone
    }

    pub fn from_list(list: Vec<Value>) -> Table {
        let mut table = Table::default();
        for (i, value) in list.into_iter().enumerate() {
            table.set(Value::Num(i as f64 + 1.0), value);
        }
        table
    }

    fn weight(&self) -> usize {
        64 + self.list.capacity() * 24 + self.entries.capacity() * 88
    }
}

#[derive(Debug, Clone)]
pub struct Closure {
    pub proto: Arc<Proto>,
    pub ups: Arc<[u32]>,
    /// The table its globals live in.
    pub env: u32,
}

/// One kind of heap object: its slots, which of them are free, and which were reached by the last mark.
#[derive(Debug)]
pub struct Arena<T> {
    slots: Vec<Option<T>>,
    marked: Vec<bool>,
    free: Vec<u32>,
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            marked: Vec::new(),
            free: Vec::new(),
        }
    }
}

impl<T> Arena<T> {
    pub fn add(&mut self, item: T) -> u32 {
        if let Some(i) = self.free.pop() {
            self.slots[i as usize] = Some(item);
            return i;
        }
        self.slots.push(Some(item));
        self.marked.push(false);
        self.slots.len() as u32 - 1
    }

    pub fn at(&self, i: u32) -> &T {
        self.slots[i as usize].as_ref().expect("a live heap object")
    }

    pub fn at_mut(&mut self, i: u32) -> &mut T {
        self.slots[i as usize].as_mut().expect("a live heap object")
    }

    /// Marks an object; true the first time.
    fn mark(&mut self, i: u32) -> bool {
        !std::mem::replace(&mut self.marked[i as usize], true)
    }

    fn sweep(&mut self) {
        for (i, slot) in self.slots.iter_mut().enumerate() {
            if !std::mem::take(&mut self.marked[i]) && slot.is_some() {
                *slot = None;
                self.free.push(i as u32);
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct Heap {
    pub tables: Arena<Table>,
    pub funcs: Arena<Closure>,
    pub cells: Arena<Value>,
    pub threads: Arena<Thread>,
    /// Bytes made since the last collection, roughly.
    pub fresh: usize,
    /// Bytes alive after the last collection, roughly.
    pub live: usize,
}

impl Heap {
    pub fn table(&mut self, table: Table) -> Value {
        self.fresh += 64;
        Value::Table(self.tables.add(table))
    }

    pub fn string(&mut self, bytes: Vec<u8>) -> Value {
        self.fresh += bytes.len() + 32;
        Value::Str(bytes.into())
    }

    /// Frees everything `roots` do not lead to.
    pub fn collect(&mut self, roots: Vec<Value>) {
        let mut todo = roots;
        let mut live = 0;
        while let Some(value) = todo.pop() {
            match value {
                // A shared string is counted once in all.
                Value::Str(text) => live += text.len() / Arc::strong_count(&text).max(1) + 8,
                Value::Table(i) if self.tables.mark(i) => {
                    let table = self.tables.at(i);
                    live += table.weight();
                    todo.extend(table.list.iter().cloned());
                    for (key, value) in table.entries.iter().filter(|e| !e.1.is_nil()) {
                        todo.push(key.clone());
                        todo.push(value.clone());
                    }
                    todo.extend(table.meta.map(Value::Table));
                }
                Value::Func(i) if self.funcs.mark(i) => {
                    let func = self.funcs.at(i);
                    live += 48;
                    todo.push(Value::Table(func.env));
                    todo.extend(func.ups.iter().map(|&u| Value::Cell(u)));
                }
                Value::Cell(i) if self.cells.mark(i) => {
                    live += 24;
                    todo.push(self.cells.at(i).clone());
                }
                Value::Thread(i) if self.threads.mark(i) => {
                    let thread = self.threads.at(i);
                    live += 128 + thread.stack.len() * 24;
                    thread.roots(&mut todo);
                }
                _ => {}
            }
        }
        // A removed entry keeps its key: one that names a freed object must not meet a new object of that number.
        for table in self.tables.slots.iter_mut().flatten() {
            if table.entries.iter().any(|e| {
                e.1.is_nil() && !matches!(e.0, Value::Num(_) | Value::Str(_) | Value::Bool(_))
            }) {
                let dead: Vec<usize> = (0..table.entries.len())
                    .filter(|&i| {
                        let e = &table.entries[i];
                        e.1.is_nil()
                            && match e.0 {
                                Value::Table(k) => !self_marked(&self.tables.marked, k),
                                Value::Func(k) => !self_marked(&self.funcs.marked, k),
                                Value::Thread(k) => !self_marked(&self.threads.marked, k),
                                _ => false,
                            }
                    })
                    .collect();
                for i in dead {
                    let key = std::mem::take(&mut table.entries[i].0);
                    table.index.remove(&Key(key));
                }
            }
        }
        self.tables.sweep();
        self.funcs.sweep();
        self.cells.sweep();
        self.threads.sweep();
        self.live = live;
        self.fresh = 0;
    }
}

fn self_marked(marks: &[bool], i: u32) -> bool {
    marks.get(i as usize).copied().unwrap_or(false)
}
