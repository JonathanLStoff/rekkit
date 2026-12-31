use crate::ages;
use ex::age::spec::Feature;
use mod_api::*;

pub struct Gate(Option<fn(&Feature) -> bool>);

impl StructureCandidateSelector for Gate {
    fn candidate(&self, cell: &StructureCell<'_>) -> StructureCandidate {
        let open = self.0.is_some_and(|wanted| {
            ages::slot_of(cell.level)
                .and_then(ages::spec)
                .is_some_and(|spec| spec.features.iter().any(wanted))
        });
        if open {
            StructureCandidate::Vanilla
        } else {
            StructureCandidate::Skip
        }
    }
}

fn villages(f: &Feature) -> bool {
    matches!(f, Feature::Villages)
}

fn mineshafts(f: &Feature) -> bool {
    matches!(f, Feature::Mineshafts)
}

fn nether_fortress(f: &Feature) -> bool {
    matches!(f, Feature::NetherFortress)
}

pub fn register(r: &mut dyn Registrar) {
    r.register_structure_candidate_selector("village_gate", Gate(Some(villages)));
    r.register_structure_candidate_selector("mineshaft_gate", Gate(Some(mineshafts)));
    r.register_structure_candidate_selector("nether_gate", Gate(Some(nether_fortress)));
    r.register_structure_candidate_selector("sealed", Gate(None));
}
