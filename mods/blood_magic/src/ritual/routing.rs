use rekkit_core::inventory::ItemStack;
use rekkit_core::side::Direction;

use super::{Ctx, Ritual, Rune, RuneKind};
use crate::world::{Act, Pos, View};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Default,

    ModItem,

    IgnMeta,

    MatchNbt,

    Global,
}

pub const OUTPUTS: [(&str, Focus); 5] = [
    ("blood_magic:default_output_routing_focus", Focus::Default),
    ("blood_magic:output_routing_focus_moditem", Focus::ModItem),
    (
        "blood_magic:output_routing_focus_ignore_meta",
        Focus::IgnMeta,
    ),
    ("blood_magic:output_routing_focus_matchnbt", Focus::MatchNbt),
    ("blood_magic:output_routing_focus_global", Focus::Global),
];

pub fn focus_of(item: &str) -> Option<Focus> {
    OUTPUTS
        .iter()
        .find(|(id, _)| *id == item)
        .map(|(_, kind)| *kind)
}

fn mod_of(item: &str) -> &str {
    item.split(':').next().unwrap_or("")
}

pub fn matches(focus: Focus, filter: &ItemStack, moved: &ItemStack) -> bool {
    let same_item = filter.item_id == moved.item_id;
    match focus {
        Focus::Global => true,
        Focus::ModItem => mod_of(&filter.item_id) == mod_of(&moved.item_id),
        Focus::IgnMeta => same_item,

        Focus::Default => same_item && filter.damage == moved.damage,
        Focus::MatchNbt => {
            same_item && filter.damage == moved.damage && filter.extra == moved.extra
        }
    }
}

pub fn accepts(focuses: &[Focus], filter: &ItemStack, moved: &ItemStack) -> bool {
    let mut rest = focuses.iter();
    let Some(&first) = rest.next() else {
        return false;
    };
    rest.fold(matches(first, filter, moved), |good, &focus| {
        if focus == Focus::MatchNbt {
            good && matches(focus, filter, moved)
        } else {
            good || matches(focus, filter, moved)
        }
    })
}

const LAYOUT: &[Rune] = &[
    Rune {
        offset: [1, 0, 1],
        kind: RuneKind::Blank,
    },
    Rune {
        offset: [1, 0, -1],
        kind: RuneKind::Blank,
    },
    Rune {
        offset: [-1, 0, -1],
        kind: RuneKind::Blank,
    },
    Rune {
        offset: [-1, 0, 1],
        kind: RuneKind::Blank,
    },
    Rune {
        offset: [2, 0, 1],
        kind: RuneKind::Fire,
    },
    Rune {
        offset: [1, 0, 2],
        kind: RuneKind::Fire,
    },
    Rune {
        offset: [2, 0, -1],
        kind: RuneKind::Fire,
    },
    Rune {
        offset: [-1, 0, 2],
        kind: RuneKind::Fire,
    },
    Rune {
        offset: [-2, 0, 1],
        kind: RuneKind::Fire,
    },
    Rune {
        offset: [1, 0, -2],
        kind: RuneKind::Fire,
    },
    Rune {
        offset: [-2, 0, -1],
        kind: RuneKind::Fire,
    },
    Rune {
        offset: [-1, 0, -2],
        kind: RuneKind::Fire,
    },
    Rune {
        offset: [4, 0, 0],
        kind: RuneKind::Water,
    },
    Rune {
        offset: [-4, 0, 0],
        kind: RuneKind::Water,
    },
    Rune {
        offset: [0, 0, -4],
        kind: RuneKind::Water,
    },
    Rune {
        offset: [0, 0, 4],
        kind: RuneKind::Water,
    },
    Rune {
        offset: [5, 0, 0],
        kind: RuneKind::Earth,
    },
    Rune {
        offset: [-5, 0, 0],
        kind: RuneKind::Earth,
    },
    Rune {
        offset: [0, 0, -5],
        kind: RuneKind::Earth,
    },
    Rune {
        offset: [0, 0, 5],
        kind: RuneKind::Earth,
    },
    Rune {
        offset: [4, 0, 4],
        kind: RuneKind::Water,
    },
    Rune {
        offset: [4, 0, -4],
        kind: RuneKind::Water,
    },
    Rune {
        offset: [-4, 0, -4],
        kind: RuneKind::Water,
    },
    Rune {
        offset: [-4, 0, 4],
        kind: RuneKind::Water,
    },
];

pub struct Routing;

impl Ritual for Routing {
    fn id(&self) -> &'static str {
        "ritual_item_routing"
    }

    fn layout(&self) -> &'static [Rune] {
        LAYOUT
    }

    fn activation_cost(&self) -> i32 {
        10_000
    }

    fn refresh_cost(&self) -> i32 {
        0
    }

    fn crystal_level(&self) -> u8 {
        1
    }

    fn period(&self) -> u64 {
        20
    }

    fn tick(&self, ctx: &mut Ctx<'_, '_>) {
        let view = &mut *ctx.world.view;
        let around = |[x, z]: [i32; 2]| [ctx.pos[0] + x, ctx.pos[1], ctx.pos[2] + z];
        let mut sources = Vec::new();
        for chest in INPUT_CHESTS {
            for focus in view
                .inventory(around(chest))
                .into_iter()
                .flatten()
                .flatten()
            {
                if focus.item_id != INPUT {
                    continue;
                }
                let Some((from, side)) = place(&*view, &focus) else {
                    continue;
                };
                if let Some(slots) = view.face_slots(from, side) {
                    sources.push((from, side, slots));
                }
            }
        }
        let mut acts = Vec::new();
        'run: for chest in OUTPUT_CHESTS {
            let Some(keys) = view.inventory(around(chest)) else {
                continue;
            };
            let (mut kinds, mut places, mut limit) = (Vec::new(), Vec::new(), 0u32);
            let mut last_was_focus = true;
            for key in keys.iter().flatten() {
                if let Some(kind) = focus_of(&key.item_id) {
                    if !last_was_focus {
                        kinds.clear();
                        places.clear();
                        limit = 0;
                    }
                    kinds.push(kind);
                    places.extend(place(&*view, key));
                    limit = limit.saturating_add(number(&*view, key, "stackLimit").unwrap_or(0));
                    last_was_focus = true;
                    continue;
                }
                last_was_focus = false;
                for &(to, to_side) in &places {
                    if view.face_slots(to, to_side).is_none() {
                        continue;
                    }
                    for (from, from_side, slots) in &sources {
                        for (slot, stack) in slots {
                            if !accepts(&kinds, key, stack) {
                                continue;
                            }
                            acts.push(Act::Route {
                                from: *from,
                                from_side: *from_side,
                                slot: *slot,
                                item: stack.clone(),
                                to,
                                to_side,
                                limit,
                            });

                            if acts.len() >= MOVES_PER_RUN {
                                break 'run;
                            }
                        }
                    }
                }
            }
        }
        for act in acts {
            ctx.world.act(act);
        }
    }
}

const INPUT: &str = "blood_magic:input_routing_focus";

const MOVES_PER_RUN: usize = 256;

const INPUT_CHESTS: [[i32; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];

const OUTPUT_CHESTS: [[i32; 2]; 4] = [[2, 2], [-2, 2], [2, -2], [-2, -2]];

fn number<T: std::str::FromStr>(view: &dyn View, focus: &ItemStack, key: &str) -> Option<T> {
    view.custom_data(focus, key)?.parse().ok()
}

fn place(view: &dyn View, focus: &ItemStack) -> Option<(Pos, Direction)> {
    let side = match number::<u8>(view, focus, "direction")? {
        0 => Direction::Down,
        1 => Direction::Up,
        2 => Direction::North,
        3 => Direction::South,
        4 => Direction::West,
        5 => Direction::East,
        _ => return None,
    };
    let at = |key| number::<i32>(view, focus, key);
    Some(([at("xCoord")?, at("yCoord")?, at("zCoord")?], side))
}
