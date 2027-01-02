use crate::buffer::{Key, key, override_on, routers, set_override};
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Stack;
use rekkit_hooks::peripheral::{Caller, Mount, PERIPHERAL, Peripheral, Reply, Value};
use std::sync::atomic::{AtomicI64, Ordering};
use tubestuff::buffer::{self as rules};

const KIND: &str = "immibis.tubestuff.buffer";
const METHODS: [&str; 9] = [
    "getItemID",
    "getQuantity",
    "getDamage",
    "moveItems",
    "emitStack",
    "setOverride",
    "getOverride",
    "setNotify",
    "getNotify",
];
const WRONG: &str = "Wrong arguments";
const INVALID: &str = "Invalid method index";
const EMPTY: f64 = 0.0;

static TOKEN: AtomicI64 = AtomicI64::new(0);

pub fn register(r: &mut dyn Registrar, entity: &BlockEntityTypeKey) {
    r.block_entity_capability(&PERIPHERAL, entity, |_, at| {
        Some(Box::new(BufferPeripheral(at)))
    });
}

struct BufferPeripheral(BlockSide);

impl Peripheral for BufferPeripheral {
    fn kind(&self, _: &mut dyn ServerHost) -> String {
        KIND.into()
    }

    fn methods(&self, _: &mut dyn ServerHost) -> Vec<String> {
        METHODS.map(String::from).into()
    }

    fn call(
        &self,
        host: &mut dyn ServerHost,
        caller: Caller,
        method: &str,
        args: Vec<Value>,
    ) -> Reply {
        let BlockSide { level, pos, .. } = self.0;
        let k = key(level, pos);
        let mut game = Game::at(host, level);
        match method {
            "getItemID" => read(&mut game, pos, &args, |s| Value::from(s.item.as_str())),
            "getQuantity" => read(&mut game, pos, &args, |s| Value::Num(f64::from(s.count))),
            "getDamage" => read(&mut game, pos, &args, |s| Value::Num(f64::from(s.damage))),
            "moveItems" => move_items(&mut game, pos, &args),
            "emitStack" => emit(&mut game, pos, &args),
            "setOverride" => set_flag(&mut game, pos, &args),
            "getOverride" => Reply::values(vec![
                Value::Bool(true),
                Value::Bool(override_on(&mut game, pos)),
            ]),
            "setNotify" => notify(k, &args, caller),
            "getNotify" => {
                let listed = routers()
                    .get(&k)
                    .is_some_and(|r| r.notify.contains(&caller.id));
                Reply::values(vec![Value::Bool(true), Value::Bool(listed)])
            }
            _ => Reply::error(INVALID),
        }
    }

    fn mounts(&self, _: &mut dyn ServerHost) -> Vec<Mount> {
        Vec::new()
    }

    fn attached(&self, _: &mut dyn ServerHost, _: Caller) {}
}

fn whole(n: f64) -> Option<u32> {
    (n.fract() == 0.0 && n >= 0.0 && n <= f64::from(u32::MAX)).then_some(n as u32)
}

fn slot(args: &[Value]) -> Result<usize, &'static str> {
    let Some(Value::Num(n)) = args.first() else {
        return Err(WRONG);
    };
    rules::slot_index(*n).ok_or(rules::OUT_OF_RANGE)
}

fn read(game: &mut Game, pos: [i32; 3], args: &[Value], pick: fn(&Stack) -> Value) -> Reply {
    match slot(args) {
        Err(words) => Reply::error(words),
        Ok(at) => {
            let value = game
                .item_slot(pos, at as u32)
                .map(|s| game.stack(&s))
                .map_or(Value::Num(EMPTY), |s| pick(&s));
            Reply::values(vec![Value::Bool(true), value])
        }
    }
}

fn move_items(game: &mut Game, pos: [i32; 3], args: &[Value]) -> Reply {
    if !override_on(game, pos) {
        return Reply::error(rules::NOT_OVERRIDE);
    }
    let (Some(Value::Num(from)), Some(Value::Num(to)), Some(Value::Num(count))) =
        (args.first(), args.get(1), args.get(2))
    else {
        return Reply::error(WRONG);
    };
    let (Some(from), Some(to), Some(count)) = (
        rules::slot_index(*from),
        rules::slot_index(*to),
        whole(*count),
    ) else {
        return Reply::error(rules::OUT_OF_RANGE);
    };
    let source = game.item_slot(pos, from as u32).map(|s| game.stack(&s));
    let target = game.item_slot(pos, to as u32).map(|s| game.stack(&s));
    let max = game
        .item_slot(pos, from as u32)
        .and_then(|s| game.host.max_stack_size(s.item()))
        .unwrap_or(1);
    let from_count = source.as_ref().map_or(0, |s| s.count);
    let to_count = target.as_ref().map_or(0, |s| s.count);
    let clash = match (&source, &target) {
        (Some(a), Some(b)) => a.item != b.item || a.damage != b.damage,
        _ => false,
    };
    if let Err(words) = rules::move_check(from, to, count, from_count, to_count, clash, max) {
        return Reply::error(words);
    }
    if count == 0 {
        return Reply::values(vec![Value::Bool(true)]);
    }
    let Some(src) = source else {
        return Reply::error(rules::INSUFFICIENT);
    };
    let rest = Stack {
        count: from_count - count,
        ..src.clone()
    };
    let grown = Stack {
        count: to_count + count,
        ..src
    };
    let put_to = game.engine(&grown);
    let put_from = if rest.count == 0 {
        None
    } else {
        game.engine(&rest)
    };
    if !game.set_item_slot(pos, to as u32, put_to)
        || !game.set_item_slot(pos, from as u32, put_from)
    {
        return Reply::error("Slot could not be written");
    }
    Reply::values(vec![Value::Bool(true)])
}

fn emit(game: &mut Game, pos: [i32; 3], args: &[Value]) -> Reply {
    let Some(Value::Num(n)) = args.first() else {
        return Reply::error(WRONG);
    };
    let on = override_on(game, pos);
    let mut routers = routers();
    let router = routers.entry(key(game.level, pos)).or_default();
    match rules::emit_check(on, *n, router.pending.is_some()) {
        Err(words) => Reply::error(words),
        Ok(at) => {
            router.pending = Some(at);
            router.counter = 20;
            let token = TOKEN.fetch_add(1, Ordering::Relaxed) + 1;
            Reply::values(vec![Value::Bool(true), Value::Num(token as f64)])
        }
    }
}

fn set_flag(game: &mut Game, pos: [i32; 3], args: &[Value]) -> Reply {
    let Some(Value::Bool(on)) = args.first() else {
        return Reply::error(WRONG);
    };
    set_override(game, pos, *on);
    if !*on {
        let filled = game.item_slots(pos).iter().filter(|s| s.is_some()).count();
        routers().entry(key(game.level, pos)).or_default().counter = rules::delay(filled);
    }
    Reply::values(vec![Value::Bool(true)])
}

fn notify(k: Key, args: &[Value], caller: Caller) -> Reply {
    let Some(Value::Bool(on)) = args.first() else {
        return Reply::error(WRONG);
    };
    let mut routers = routers();
    let router = routers.entry(k).or_default();
    router.notify.retain(|&id| id != caller.id);
    if *on {
        router.notify.push(caller.id);
    }
    Reply::values(vec![Value::Bool(true)])
}
