use crate::bees::{self, Caste, Condition};
use crate::genetics::climate::{Humidity, Temperature};
use crate::{butterflies, trees};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Root {
    Bees,
    Trees,
    Butterflies,
}

impl Root {
    pub fn uid(self) -> &'static str {
        match self {
            Self::Bees => "rootBees",
            Self::Trees => "rootTrees",
            Self::Butterflies => "rootButterflies",
        }
    }

    pub fn holds(self, item: &str) -> bool {
        match self {
            Self::Bees => Caste::of(item).is_some(),
            Self::Trees => matches!(item, "forustry:sapling" | "forustry:pollen_fertile"),
            Self::Butterflies => matches!(
                item,
                "forustry:butterfly_ge" | "forustry:serum_ge" | "forustry:caterpillar_ge"
            ),
        }
    }

    pub fn of_item(item: &str) -> Option<Self> {
        if item.ends_with("_sapling") && trees::of_vanilla(item).is_some() {
            return Some(Self::Trees);
        }
        [Self::Bees, Self::Trees, Self::Butterflies]
            .into_iter()
            .find(|root| root.holds(item))
    }

    pub fn complexity(self, uid: &str) -> u32 {
        if self == Self::Butterflies {
            return butterflies::species(uid).complexity().max(1) as u32;
        }
        1 + advancement(&Cross::all(), uid, &mut HashSet::new())
    }

    pub fn lineage(self, genus: &str) -> Option<[&'static str; 4]> {
        let (class, order, family) = match self {
            Self::Bees => ("Insecta", "Hymnoptera", "Apidae"),
            Self::Butterflies => {
                let family = match genus {
                    "Opisthograptis" | "Chiasmia" => "Geometridae",
                    "Attacus" => "Saturniidae",
                    "Pieris" | "Gonepteryx" | "Anthocharis" | "Colias" | "Pontia"
                    | "Celastrina" => "Pieridae",
                    "Papilio" | "Protographium" => "Papilionidae",
                    _ => "Nymphalidae",
                };
                ("Insecta", "Lepidoptera", family)
            }
            Self::Trees => match genus {
                "Diospyros" => ("Asterids", "Ericales", "Ebenaceae"),
                "Acacia" | "Dalbergia" | "Millettia" | "Pterocarpus" => {
                    ("Asterids", "Ericales", "Fabaceae")
                }
                "Tabebuia" => ("Asterids", "Lamiales", "Bignoniaceae"),
                "Tectona" => ("Asterids", "Lamiales", "Lamiaceae"),
                "Phoenix" => ("Commelinids", "Arecales", "Arecaceae"),
                "Betula" => ("Rosids", "Fagales", "Betulaceae"),
                "Castanea" | "Quercus" => ("Rosids", "Fagales", "Fagaceae"),
                "Juglans" => ("Rosids", "Fagales", "Juglandaceae"),
                "Prunus" => ("Rosids", "Rosales", "Rosaceae"),
                "Shorea" => ("Rosids", "Malvales", "Dipterocarpaceae"),
                "Adansonia" | "Ceiba" | "Ochroma" | "Talipariti" | "Tilia" => {
                    ("Rosids", "Malvales", "Malvaceae")
                }
                "Chlorocardium" | "Populus" | "Salix" => ("Rosids", "Malpighiales", "Salicaceae"),
                "Citrus" => ("Rosids", "Sapindales", "Rutaceae"),
                "Acer" => ("Rosids", "Sapindales", "Sapindaceae"),
                "Astronium" => ("Rosids", "Sapindales", "Anacardiaceae"),
                "Picea" | "Pinus" | "Larix" => ("Pinopsida", "Pinales", "Pinaceae"),
                "Sequoia" | "Sequoiadendron" => ("Pinopsida", "Pinales", "Cupressaceae"),
                _ => return None,
            },
        };
        let kingdom = if self == Self::Trees {
            "Plantae"
        } else {
            "Animalia"
        };
        Some([kingdom, class, order, family])
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sort {
    pub root: Root,
    pub uid: &'static str,
    pub name: &'static str,
    pub colour: u32,
}

pub fn sorts() -> impl Iterator<Item = Sort> {
    let sort = |root, uid, name, colour| Sort {
        root,
        uid,
        name,
        colour,
    };
    let bees = bees::SPECIES.iter();
    let trees = trees::SPECIES.iter();
    let flies = butterflies::SPECIES.iter();
    bees.map(move |s| sort(Root::Bees, s.uid, s.name, s.colours[0]))
        .chain(trees.map(move |s| sort(Root::Trees, s.uid, s.name, s.colour)))
        .chain(flies.map(move |s| sort(Root::Butterflies, s.uid, s.name, s.colour)))
}

pub fn sort(uid: &str) -> Option<Sort> {
    sorts().find(|sort| sort.uid == uid)
}

pub fn name(uid: &'static str) -> &'static str {
    sort(uid).map_or(uid, |sort| sort.name)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cross {
    pub root: Root,
    pub parents: [&'static str; 2],
    pub result: &'static str,
    pub chance: f32,
    pub secret: bool,
    pub conditions: Vec<Condition>,
}

impl Cross {
    pub fn all() -> Vec<Self> {
        let bees = bees::MUTATIONS.iter().map(|m| Self {
            root: Root::Bees,
            parents: m.parents,
            result: m.result,
            chance: m.chance,
            secret: m.secret,
            conditions: m.conditions.to_vec(),
        });
        let heat = |(low, high): (Temperature, Temperature)| Condition::Heat(low, high);
        let wet = |(low, high): (Humidity, Humidity)| Condition::Wet(low, high);
        let trees = trees::MUTATIONS.iter().map(|m| Self {
            root: Root::Trees,
            parents: m.parents,
            result: m.result,
            chance: m.chance,
            secret: false,
            conditions: m.heat.map(heat).into_iter().chain(m.wet.map(wet)).collect(),
        });
        bees.chain(trees).collect()
    }

    pub fn of(&self, one: &str, two: &str) -> bool {
        self.parents == [one, two] || self.parents == [two, one]
    }
}

fn advancement(all: &[Cross], uid: &str, seen: &mut HashSet<&'static str>) -> u32 {
    if let Some(sort) = sort(uid) {
        seen.insert(sort.uid);
    }
    let mut highest = 0;
    for cross in all.iter().filter(|cross| cross.result == uid) {
        for parent in cross.parents {
            if !seen.contains(parent) {
                highest = highest.max(advancement(all, parent, seen));
            }
        }
    }
    1 + highest
}
