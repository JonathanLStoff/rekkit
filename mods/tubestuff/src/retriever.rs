#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Verdict {
    pub to_setup: bool,
    pub back: bool,
    pub busy: bool,
    pub unsatisfied: bool,
}

pub fn decide(target: Option<u32>, satisfied: bool, setup: bool, retriever: bool) -> Verdict {
    let mut v = Verdict::default();
    match target {
        None => v.busy = setup || retriever,
        Some(_) if !satisfied => {
            v.unsatisfied = true;
            if setup && !retriever {
                v.back = true;
            } else if !setup && !retriever {
                v.busy = true;
            }
        }
        Some(_) => {
            if retriever && !setup {
                v.to_setup = true;
                v.busy = true;
            } else {
                v.busy = !setup || retriever;
            }
        }
    }
    v
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tail {
    Idle,
    Placeholder,
    Pulse,
}

pub fn tail(counter: u32, busy: bool, unsatisfied: bool) -> Tail {
    if !counter.is_multiple_of(5) || busy {
        Tail::Idle
    } else if !unsatisfied {
        Tail::Placeholder
    } else if counter.is_multiple_of(10) {
        Tail::Pulse
    } else {
        Tail::Idle
    }
}
