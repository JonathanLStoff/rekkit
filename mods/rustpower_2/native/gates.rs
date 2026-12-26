// The logic gate tiles. Each uses vanilla's repeater template: `facing` is the gate's back, the
// vanilla diode puts out 15 on its front while `powered`, and `sides` names the other sides it
// puts out on (block_signal). The gates themselves are src/logic.rs.

use super::rp2;
use super::world::{facing, offset, opposite};
use rp2::logic::{self, Gate, Seen, Settings, Transceiver};
use rp2::{Direction, LogicGateKind, XorShift64};

type Game<'a> = super::super::Game<'a>;
type Entity = super::super::ModBlockEntity;

type Nbt = horizon_world::nbt::Compound;

/// Whether a signal comes into `pos` from the direction `d`. Power through a solid block is not
/// seen: this engine has no way to ask for one side's signal.
pub(super) fn input(game: &Game, pos: [i32; 3], d: Direction) -> bool {
    let at = offset(pos, d);
    let prop = |key: &str| game.native_block_property(at, key);
    logic::gives_signal(&game.native_block(at), prop, opposite(d))
}

pub(super) fn load(kind: LogicGateKind, nbt: &Nbt) -> Gate {
    let saved = match nbt.get(&"gate".into()) {
        Some(horizon_world::nbt::Tag::String(s)) => {
            serde_json::from_str(&String::from_utf16_lossy(&s.0)).ok()
        }
        _ => None,
    };
    saved
        .filter(|g: &Gate| g.kind == kind)
        .unwrap_or_else(|| Gate::new(kind))
}

fn save(gate: &Gate, nbt: &mut Nbt) {
    if let Ok(json) = serde_json::to_string(gate) {
        nbt.insert(
            "gate".into(),
            horizon_world::nbt::Tag::String(json.as_str().into()),
        );
    }
}

/// What the gate's screen set; what nobody has set yet is written down for the screen to show.
pub(super) fn settings(gate: &Gate, nbt: &mut Nbt) -> Settings {
    let mut set = Settings::of(gate.kind);
    let fields = [
        ("interval", &mut set.interval),
        ("max_count", &mut set.max),
        ("count_up", &mut set.up),
        ("count_down", &mut set.down),
    ];
    for (key, value) in fields {
        match nbt.get(&key.into()) {
            Some(horizon_world::nbt::Tag::Int(v)) => *value = i64::from(*v),
            Some(horizon_world::nbt::Tag::String(s)) => {
                *value = String::from_utf16_lossy(&s.0).parse().unwrap_or(*value);
            }
            _ => {
                let text = value.to_string();
                nbt.insert(
                    key.into(),
                    horizon_world::nbt::Tag::String(text.as_str().into()),
                );
            }
        }
    }
    set
}

/// One tick in this many, a gate's torch gives off a grain of dust.
const PUFF: u32 = 24;
/// The sound source of blocks (`SoundSource.BLOCKS`).
const BLOCKS: usize = 4;

/// The click of a gate that changes over, at half pitch as the original's.
pub fn click(game: &mut Game, pos: [i32; 3]) {
    let at = pos.map(|c| f64::from(c) + 0.5);
    game.with_level(|_, level, _| {
        level.native_play_sound("minecraft:block.lever.click", at, BLOCKS, 0.3, 0.5);
    });
}

/// Dust from one of the gate's torches, if that one is lit (`RenderLogic.randomDisplayTick`).
/// The client has no hook for it, so the server sends it.
fn puff(game: &mut Game, pos: [i32; 3], back: Direction, gate: &Gate, set: &Settings, pick: u32) {
    let Some(look) = gate.look(set).filter(|l| !l.torches.is_empty()) else {
        return;
    };
    let torch = &look.torches[pick as usize % look.torches.len()];
    if !torch.lit {
        return;
    }
    let [front, up, right] = torch.at.map(f64::from);
    let ahead = offset([0; 3], opposite(back)).map(f64::from);
    let at = [
        f64::from(pos[0]) + 0.5 + ahead[0] * front - ahead[2] * right,
        f64::from(pos[1]) + 0.5 + up,
        f64::from(pos[2]) + 0.5 + ahead[2] * front + ahead[0] * right,
    ];
    let mut dust = super::super::ParticleOptions::simple(super::super::ParticleType::Dust);
    dust.color = [1.0, 0.0, 0.0, 1.0];
    dust.scale = 1.0;
    game.with_level(|_, level, _| {
        level.native_send_particles(&dust, None, at, [0.05; 3], 0.0, 1);
    });
}

pub fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let Some(kind) = logic::kind(&entity.id) else {
        return;
    };
    let mut gate = load(kind, &entity.nbt);
    let before = gate.clone();
    if gate.kind == LogicGateKind::BusTransceiver {
        return transceive(game, pos, entity, gate.dead != 0);
    }
    let set = settings(&gate, &mut entity.nbt);
    let cell = logic::is_cell(gate.kind);
    let back = facing(game, pos);
    let mut power = 0;
    if cell {
        super::wires::tick(game, pos);
        if game.native_block_property(pos, "powered").as_deref() == Some("true") {
            power = logic::BACK;
        }
    } else {
        for d in Direction::ALL {
            let side = logic::side(back, d);
            if side != 0 && input(game, pos, d) {
                power |= side;
            }
        }
    }
    let now = game.world.game_time;
    let (block, sky) = game.native_light(pos);
    let (rain, thunder) = game.native_weather();
    let sky = sky.saturating_sub(logic::sky_darken(game.native_day_time(), rain, thunder));
    let place = pos.iter().fold(now as u64, |h, &v| {
        h.wrapping_mul(31).wrapping_add(v as u64)
    });
    let roll = (XorShift64::new(place).next_u64() >> 32) as u32;
    let light = block.max(sky);
    gate.step(
        &Seen {
            power,
            now,
            light,
            roll,
        },
        &set,
    );
    let out = gate.out(&set);
    let yes = |on: bool| if on { "true" } else { "false" }.to_string();
    // A cell's runs are the wires' to show; its own part is what it puts on the crossing one.
    let shown = if cell {
        let posts = logic::posts(back, |d| {
            let at = offset(pos, d);
            let is_cell = logic::kind(&game.native_block(at)).is_some_and(logic::is_cell);
            is_cell.then(|| facing(game, at))
        });
        vec![("lit", yes(out != 0)), ("posts", posts.to_string())]
    } else {
        vec![
            ("powered", yes(out & logic::FRONT != 0)),
            ("look", gate.look_name(&set).unwrap_or_default()),
        ]
    };
    let mut changed = false;
    for (key, value) in shown {
        if game
            .native_block_property(pos, key)
            .is_some_and(|is| is != value)
        {
            changed |= game.native_set_block_property(pos, key, &value);
        }
    }
    if changed {
        let dim = game.dim.id();
        game.native_update_signal_neighbors(dim, pos);
    }
    if !cell && roll.is_multiple_of(PUFF) {
        puff(game, pos, back, &gate, &set, roll / PUFF);
    }
    if gate != before {
        if gate.clicked(&before) {
            click(game, pos);
        }
        save(&gate, &mut entity.nbt);
        if super::pointers::has(gate.kind) {
            game.native_block_entity_sync(pos);
        }
    }
}

/// The transceiver's state, as its block entity keeps it.
pub(super) fn load_transceiver(nbt: &Nbt) -> Transceiver {
    let number = |key: &str| match nbt.get(&key.into()) {
        Some(horizon_world::nbt::Tag::String(s)) => {
            String::from_utf16_lossy(&s.0).parse().unwrap_or(0)
        }
        _ => 0u16,
    };
    Transceiver {
        front: number("s1"),
        back: number("s2"),
        wait: number("wait") as u8,
    }
}

/// One tick of the bus transceiver at `pos`.
fn transceive(game: &mut Game, pos: [i32; 3], entity: &mut Entity, swapped: bool) {
    let back = facing(game, pos);
    let behind = super::computer::bundled_at(game, pos, &[back]);
    let ahead = super::computer::bundled_at(game, pos, &[opposite(back)]);
    let mut power = 0;
    for d in Direction::ALL {
        let side = logic::side(back, d) & (logic::LEFT | logic::RIGHT);
        if side != 0 && input(game, pos, d) {
            power |= side;
        }
    }
    let inputs = power & logic::RIGHT | (power & logic::LEFT) >> 1;
    game.native_set_block_property(pos, "inputs", &inputs.to_string());
    game.native_set_block_property(pos, "swapped", if swapped { "true" } else { "false" });
    let was = load_transceiver(&entity.nbt);
    let mut now = was;
    now.step(behind, ahead, power, swapped);
    if now == was {
        return;
    }
    for (key, value) in [
        ("s1", now.front),
        ("s2", now.back),
        ("wait", u16::from(now.wait)),
    ] {
        let text = value.to_string();
        entity.nbt.insert(
            key.into(),
            horizon_world::nbt::Tag::String(text.as_str().into()),
        );
    }
    if (now.front, now.back) != (was.front, was.back) {
        game.native_block_entity_sync(pos);
    }
}

/// What the transceiver at `pos` puts on the cable at its side `d`.
pub fn transceiver(game: &mut Game, pos: [i32; 3], d: Direction) -> u16 {
    let side = logic::side(facing(game, pos), d);
    game.native_with_mod_block_entity(pos, |e| load_transceiver(&e.nbt).lines(side))
        .unwrap_or(0)
}

/// Changes the gate at `pos` with `how`: a click, or a sneaking screwdriver's next variant.
pub fn alter(game: &mut Game, pos: [i32; 3], how: fn(&mut Gate) -> bool) -> bool {
    let Some(kind) = logic::kind(&game.native_block(pos)) else {
        return false;
    };
    let done = game.native_with_mod_block_entity(pos, |entity| {
        let mut gate = load(kind, &entity.nbt);
        let before = gate.clone();
        let done = how(&mut gate);
        if done {
            save(&gate, &mut entity.nbt);
        }
        (done, gate.clicked(&before))
    });
    if matches!(done, Some((_, true))) {
        click(game, pos);
    }
    matches!(done, Some((true, _)))
}
