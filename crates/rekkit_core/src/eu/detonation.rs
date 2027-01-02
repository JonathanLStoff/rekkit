use std::f64::consts::{PI, TAU};
use std::ops::Range;

pub type Point = [f64; 3];
pub type Cell = [i32; 3];

const AIR_DRAG: f64 = 0.5;
const RADIUS_PER_STRENGTH: f64 = 2.5;
const RAYS_PER_AREA: f64 = 0.45;
const SALVAGE_LIMIT: f32 = 8.0;

const FRAGMENTS: usize = 5;
const FRAGMENTING_DRAG: f64 = 10.0;
const FRAGMENT_SHARE: f64 = 0.4;

const FRONT_START: usize = 4;
const FRONT_SPACING: usize = 8;
const FRONT_WIDTH: f64 = 5.0;
const FAINTEST_FRONT: f64 = 0.25;

const DAMAGE_PER_STRENGTH: f64 = 4.0;
const KNOCKBACK_PER_STRENGTH: f64 = 0.0875;

pub trait Surroundings {
    fn blast_resistance(&mut self, cell: Cell) -> Option<f32>;
    fn build_height(&self) -> Range<i32>;
    fn chance(&mut self) -> f64;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Detonation {
    pub epicenter: Point,
    pub strength: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rubble {
    pub cell: Cell,
    pub salvageable: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Impact {
    pub damage: i32,
    pub knockback: Point,
}

#[derive(Debug, Default)]
pub struct Aftermath {
    pub crater: Vec<Rubble>,
    pub impacts: Vec<Impact>,
}

impl Detonation {
    pub fn radius(&self) -> f64 {
        self.strength * RADIUS_PER_STRENGTH
    }

    pub fn resolve<S: Surroundings>(&self, bodies: &[Point], surroundings: &mut S) -> Aftermath {
        if self.strength <= 0.0 {
            return Aftermath {
                crater: Vec::new(),
                impacts: vec![Impact::default(); bodies.len()],
            };
        }
        let mut terrain = Terrain::around(self, surroundings);
        self.excavate(&mut terrain);
        let fronts = self.pressure_fronts(&mut terrain);
        Aftermath {
            crater: terrain.into_rubble(),
            impacts: bodies.iter().map(|&b| self.impact_on(b, &fronts)).collect(),
        }
    }

    fn rays(&self, count: usize) -> impl Iterator<Item = Ray> + use<> {
        let Self {
            epicenter,
            strength,
        } = *self;
        even_headings(count).map(move |heading| Ray {
            at: epicenter,
            heading,
            strength,
        })
    }

    fn excavate<S: Surroundings>(&self, terrain: &mut Terrain<'_, S>) {
        let sphere = 4.0 * PI * self.radius().powi(2);
        let coverage = (sphere * RAYS_PER_AREA).ceil() as usize;
        let mut fragments = Vec::new();
        for primary in self.rays(coverage) {
            fragments.push(primary);
            while let Some(mut ray) = fragments.pop() {
                while let Some(contact) = terrain.advance(&mut ray) {
                    terrain.scorch(&contact);
                    if contact.drag > FRAGMENTING_DRAG {
                        fragments.extend((0..FRAGMENTS).map(|_| terrain.fragment(&contact)));
                    }
                }
            }
        }
    }

    fn pressure_fronts<S: Surroundings>(&self, terrain: &mut Terrain<'_, S>) -> Vec<Contact> {
        let spacing = PI * self.radius() / FRONT_SPACING as f64;
        let count = (2.0 * spacing.powi(2)).ceil() as usize;
        self.rays(count)
            .flat_map(|mut ray| {
                std::iter::from_fn(|| terrain.advance(&mut ray))
                    .skip(FRONT_START)
                    .step_by(FRONT_SPACING)
                    .take_while(|front| front.strength >= FAINTEST_FRONT)
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    fn impact_on(&self, body: Point, fronts: &[Contact]) -> Impact {
        let (peak, total) = fronts
            .iter()
            .filter(|front| length(offset(front.at, body)) <= FRONT_WIDTH)
            .fold((0.0_f64, 0.0), |(peak, total), front| {
                (peak.max(front.strength), total + front.strength)
            });
        let away = offset(self.epicenter, body);
        let distance = length(away);
        let knockback = if distance > 0.0 {
            away.map(|axis| axis / distance * total * KNOCKBACK_PER_STRENGTH)
        } else {
            Point::default()
        };
        Impact {
            damage: (peak * DAMAGE_PER_STRENGTH) as i32,
            knockback,
        }
    }
}

fn offset(from: Point, to: Point) -> Point {
    std::array::from_fn(|axis| to[axis] - from[axis])
}

fn length(vector: Point) -> f64 {
    vector.iter().map(|axis| axis * axis).sum::<f64>().sqrt()
}

fn heading(height: f64, azimuth: f64) -> Point {
    let ring = (1.0 - height * height).max(0.0).sqrt();
    [ring * azimuth.cos(), height, ring * azimuth.sin()]
}

fn even_headings(count: usize) -> impl Iterator<Item = Point> {
    let golden_angle = PI * (3.0 - 5.0_f64.sqrt());
    (0..count).map(move |index| {
        let band = (index as f64 + 0.5) / count as f64;
        heading(1.0 - 2.0 * band, index as f64 * golden_angle)
    })
}

#[derive(Debug, Clone, Copy)]
struct Ray {
    at: Point,
    heading: Point,
    strength: f64,
}

#[derive(Debug, Clone, Copy)]
struct Contact {
    at: Point,
    slot: usize,
    material: Material,
    drag: f64,
    strength: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Material {
    Air,
    Breakable { toughness: f32 },
    Unyielding,
}

impl Material {
    const UNYIELDING_DRAG: f64 = 1000.0;

    fn of(blast_resistance: Option<f32>) -> Self {
        let Some(resistance) = blast_resistance else {
            return Self::Air;
        };
        let toughness = (resistance + 4.0) * 0.3;
        match f64::from(toughness) + AIR_DRAG {
            drag if drag > Self::UNYIELDING_DRAG => Self::Unyielding,
            drag if drag > AIR_DRAG => Self::Breakable { toughness },
            _ => Self::Air,
        }
    }

    fn drag(self) -> f64 {
        match self {
            Self::Air | Self::Unyielding => AIR_DRAG,
            Self::Breakable { toughness } => AIR_DRAG + f64::from(toughness),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Voxel {
    material: Option<Material>,
    scorched_by: f32,
}

struct Terrain<'a, S> {
    surroundings: &'a mut S,
    low: Cell,
    size: [usize; 3],
    voxels: Vec<Voxel>,
}

impl<'a, S: Surroundings> Terrain<'a, S> {
    fn around(detonation: &Detonation, surroundings: &'a mut S) -> Self {
        let longest_flight = (detonation.strength / AIR_DRAG).ceil() as i32 + 1;
        let middle = detonation.epicenter.map(|axis| axis.floor() as i32);
        let built = surroundings.build_height();
        let mut low = middle.map(|axis| axis - longest_flight);
        let mut high = middle.map(|axis| axis + longest_flight + 1);
        low[1] = low[1].max(built.start);
        high[1] = high[1].min(built.end);
        let size = std::array::from_fn(|axis| usize::try_from(high[axis] - low[axis]).unwrap_or(0));
        Self {
            surroundings,
            low,
            size,
            voxels: vec![Voxel::default(); size.iter().product()],
        }
    }

    fn slot(&self, cell: Cell) -> Option<usize> {
        cell.into_iter()
            .zip(self.low)
            .zip(self.size)
            .try_fold(0, |slot, ((at, low), size)| {
                let along = usize::try_from(at - low)
                    .ok()
                    .filter(|&along| along < size)?;
                Some(slot * size + along)
            })
    }

    fn cell(&self, slot: usize) -> Cell {
        let [_, tall, deep] = self.size;
        let along = [slot / (tall * deep), slot / deep % tall, slot % deep];
        std::array::from_fn(|axis| self.low[axis] + along[axis] as i32)
    }

    fn advance(&mut self, ray: &mut Ray) -> Option<Contact> {
        let cell = ray.at.map(|axis| axis.floor() as i32);
        let slot = self.slot(cell)?;
        let Self {
            voxels,
            surroundings,
            ..
        } = self;
        let material = *voxels[slot]
            .material
            .get_or_insert_with(|| Material::of(surroundings.blast_resistance(cell)));
        let drag = material.drag();
        let contact = Contact {
            at: ray.at,
            slot,
            material,
            drag,
            strength: ray.strength,
        };
        ray.strength -= drag;
        ray.at = std::array::from_fn(|axis| ray.at[axis] + ray.heading[axis]);
        (contact.strength >= drag).then_some(contact)
    }

    fn scorch(&mut self, contact: &Contact) {
        if matches!(contact.material, Material::Breakable { .. }) {
            let scorched_by = &mut self.voxels[contact.slot].scorched_by;
            *scorched_by = scorched_by.max(contact.strength as f32);
        }
    }

    fn fragment(&mut self, contact: &Contact) -> Ray {
        let height = 1.0 - 2.0 * self.surroundings.chance();
        let azimuth = TAU * self.surroundings.chance();
        Ray {
            at: contact.at,
            heading: heading(height, azimuth),
            strength: contact.drag * FRAGMENT_SHARE,
        }
    }

    fn into_rubble(self) -> Vec<Rubble> {
        self.voxels
            .iter()
            .enumerate()
            .filter(|(_, voxel)| voxel.scorched_by > 0.0)
            .map(|(slot, voxel)| Rubble {
                cell: self.cell(slot),
                salvageable: voxel.scorched_by <= SALVAGE_LIMIT,
            })
            .collect()
    }
}
