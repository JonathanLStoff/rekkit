use mod_api::Registrar;

pub const NAMESPACE: &str = "blood_magic:";

pub const ORBS: [(&str, u8); 6] = [
    ("weak_blood_orb", 1),
    ("apprentice_blood_orb", 2),
    ("magicians_blood_orb", 3),
    ("master_blood_orb", 4),
    ("archmages_blood_orb", 5),
    ("transcendent_blood_orb", 6),
];

pub fn tier_of(item: &str) -> Option<u8> {
    let name = item.strip_prefix(NAMESPACE)?;
    ORBS.iter()
        .find(|(orb, _)| *orb == name)
        .map(|&(_, tier)| tier)
}

pub fn register(_r: &mut dyn Registrar) {}
