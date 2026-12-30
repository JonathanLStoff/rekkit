//! The world as a map sees it (`MapDataBuilder`): the blocks of a loaded chunk, and the next chunk
//! of a map drawn into its record.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::maps::builder::{Bits, Column, Seen, column, draw_chunk, hidden_blocks, jobs, next_job};
use ox::maps::record::State;

use super::data;

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// The setting the hidden blocks were read from, and those blocks.
type Hidden = (Vec<String>, Arc<BTreeSet<String>>);

static HIDDEN: Mutex<Option<Hidden>> = Mutex::new(None);

/// Read again when the setting is another one.
fn hidden() -> Arc<BTreeSet<String>> {
    let settings = settings();
    let setting = &settings.cartographer.block_blacklist;
    let mut known = HIDDEN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((of, hidden)) = &*known
        && of == setting
    {
        return hidden.clone();
    }
    let (hidden, wrong) = hidden_blocks(setting);
    for problem in wrong {
        log::warn!("{problem}");
    }
    let hidden = Arc::new(hidden);
    *known = Some((setting.clone(), hidden.clone()));
    hidden
}

struct Section {
    bottom: i32,
    /// What the map sees of each state of the section, and which of them every block is.
    seen: Vec<Seen>,
    blocks: Vec<u16>,
}

/// What a map sees of a loaded chunk.
pub struct Ground {
    /// From the bottom to the top. What is all air is left out.
    sections: Vec<Section>,
}

impl Ground {
    /// None if the chunk is not loaded: a map never loads one.
    pub fn read(host: &dyn ServerHost, level: LevelRef, chunk: [i32; 2]) -> Option<Self> {
        let hidden = hidden();
        let all = level.chunk_ref(host, chunk)?.sections(host)?;
        let sections = all
            .into_iter()
            .filter(|section| section.non_empty_blocks > 0);
        let sections = sections.map(|section| {
            let bottom = section.y * 16;
            let first = |of: usize| section.blocks.iter().position(|at| usize::from(*at) == of);
            let names = section.block_palette.iter().enumerate();
            let seen = names.map(|(at, name)| {
                let Some(cell) = first(at) else {
                    return Seen::Nothing;
                };
                let [x, y, z] = [cell & 15, cell >> 8, cell >> 4 & 15].map(|part| part as i32);
                let at = [chunk[0] * 16 + x, bottom + y, chunk[1] * 16 + z];
                see(host, level, at, name, &hidden)
            });
            let seen = seen.collect();
            Section {
                bottom,
                seen,
                blocks: section.blocks,
            }
        });
        Some(Self {
            sections: sections.collect(),
        })
    }

    /// A column by its x and z in the chunk, 0 to 15.
    pub fn column(&self, x: usize, z: usize) -> Column {
        let (Some(first), Some(last)) = (self.sections.first(), self.sections.last()) else {
            return Column::default();
        };
        column(last.bottom + 15, first.bottom, |y| {
            let section = self
                .sections
                .iter()
                .find(|section| section.bottom == y >> 4 << 4);
            let block = section.and_then(|section| {
                let cell = ((y & 15) as usize) << 8 | z << 4 | x;
                section.seen.get(usize::from(*section.blocks.get(cell)?))
            });
            block.copied().unwrap_or_default()
        })
    }
}

/// What a map sees of the state `name`, of which one is at `at`. Its fluid makes a block a liquid
/// only if it has the fluid's colour: sea grass is water, a fence in the water is a fence.
fn see(
    host: &dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
    name: &str,
    hidden: &BTreeSet<String>,
) -> Seen {
    let id = name.split('[').next().unwrap_or(name);
    let states = host.block_states();
    let state = host.block_state_id(name);
    let colour = state.and_then(|state| states.map_color(state)).unwrap_or(0);
    let is_air = state.is_none_or(|state| states.is_air(state) == Some(true));
    if colour == 0 || is_air || hidden.contains(id) {
        return Seen::Nothing;
    }
    let fluid = level.fluid_state(host, at).filter(|fluid| fluid.amount > 0);
    let liquid = fluid.and_then(|fluid| {
        // The block of a fluid has the name of its source.
        let source = fluid.fluid.id(host).replace(":flowing_", ":");
        states.map_color(host.block_state_id(&source)?)
    });
    if liquid == Some(colour) {
        Seen::Liquid(colour)
    } else {
        Seen::Ground(colour)
    }
}

/// `MapJobs.runJob`: draws the chunk nearest to the block `at` (x and z) that is loaded and not yet
/// drawn, and sets its bit. False if there is none. The chunks of a map are all drawn when every
/// bit is set.
#[expect(dead_code, reason = "the cartographer's mapping job calls it")]
pub fn run_job(
    host: &dyn ServerHost,
    level: LevelRef,
    id: u32,
    at: [i32; 2],
    done: &mut Bits,
) -> bool {
    let State::Valid(record) = data::get(host, Some(id)) else {
        // Its record is lost: there is no place to go on from.
        return false;
    };
    done.fit(record.scale);
    let left = jobs(&record, done);
    // Two owners of a record would mean a copy for every change.
    drop(record);
    let is_loaded = |chunk| {
        let chunk = level.chunk_ref(host, chunk);
        chunk.is_some_and(|chunk| chunk.loaded(host))
    };
    let Some(job) = next_job(left, at, is_loaded) else {
        return false;
    };
    let Some(ground) = Ground::read(host, level, job.chunk) else {
        return false;
    };
    let drawn = data::edit(host, id, |record| {
        draw_chunk(record, &job, |x, z| ground.column(x, z));
    });
    if drawn {
        done.set(job.bit);
    }
    drawn
}
