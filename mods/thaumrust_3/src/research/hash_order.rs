//! The order in which the original's `HashMap` of researches gives them out. It
//! decides which of two that fit equally well a player gets.
//!
//! This is the map of Java 6, whose order follows from the keys, how many there
//! are and the order they were put in.

/// The buckets of a new map.
const BUCKETS: usize = 16;

/// `String#hashCode`; the keys are plain ASCII.
fn string_hash(key: &str) -> u32 {
    key.bytes().fold(0, |hash: u32, byte| {
        hash.wrapping_mul(31).wrapping_add(u32::from(byte))
    })
}

/// Which of `buckets`, a power of two, a key goes to.
fn bucket(key: &str, buckets: usize) -> usize {
    let mut hash = string_hash(key);
    hash ^= (hash >> 20) ^ (hash >> 12);
    hash ^= (hash >> 7) ^ (hash >> 4);
    hash as usize & (buckets - 1)
}

/// Different keys in the order a map gives them out, after they were put in as
/// listed.
pub fn hash_order<'a>(keys: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    // Each bucket has its newest key last: the map reads it from that end.
    let mut table: Vec<Vec<&str>> = vec![Vec::new(); BUCKETS];
    for (before, key) in keys.into_iter().enumerate() {
        let size = table.len();
        table[bucket(key, size)].push(key);
        // Three quarters full before this key: it doubles, and moving a bucket
        // newest first turns it around.
        if before >= size / 4 * 3 {
            let mut larger = vec![Vec::new(); size * 2];
            for key in newest_first(&table) {
                larger[bucket(key, size * 2)].push(key);
            }
            table = larger;
        }
    }
    newest_first(&table).collect()
}

fn newest_first<'t, 'a>(table: &'t [Vec<&'a str>]) -> impl Iterator<Item = &'a str> + 't {
    table.iter().flat_map(|bucket| bucket.iter().rev().copied())
}

#[cfg(test)]
mod tests {
    use super::super::entry::Metal;
    use super::super::research_list;
    use super::*;

    /// Worked out apart from this code, for a game without metals of other mods.
    const REAL: [&str; 81] = [
        "PORTABLEHOLE",
        "NITOR",
        "BASTRANS",
        "CRUCIBLE",
        "TINYHAT",
        "ENCHANTS",
        "TINYARMOR",
        "JAR",
        "CRYSTALCORE",
        "TABLE",
        "THAUMOMETER",
        "WAND",
        "ROBES",
        "ELEMENTALHOE",
        "GOLEMANCY",
        "GOLEMTALLOW",
        "THAUMONOMICON",
        "SILVERWOOD",
        "LEVITATOR",
        "CRYSTALCAPACITOR",
        "INFUSEDORE",
        "BALC",
        "ELEMENTALAXE",
        "BART",
        "GREATWOOD",
        "TRANSIRON",
        "WANDEXCHANGE",
        "ELEMENTALSHOVEL",
        "ARCANEPLATE",
        "GOLEMSIGHT",
        "CRYSTALCLUSTER",
        "TTOE",
        "FLUX",
        "KNOWLEDGE",
        "BOOTSTRAVELLER",
        "BASICFLUX",
        "GOLEMSTONEADV",
        "GOLEMSMART",
        "ARCANEBORE",
        "TINYGLASSES",
        "SHIMMERLEAF",
        "INFERNALFURNACE",
        "GOLEMCLAY",
        "GOLEMCLAYADV",
        "TINYDART",
        "THAUMIUM",
        "UTFT",
        "ELEMENTALSWORD",
        "TINYVISOR",
        "HUNGRYCHEST",
        "GOLEMSTONE",
        "WANDFROST",
        "ACTABLE",
        "ARCANEBELLOWS",
        "GOLEMFAST",
        "GOGGLES",
        "CINDERPEARL",
        "GUNPOWDER",
        "ARCANEDOOR",
        "GOLEMSTRONG",
        "GOLEMANCYADV",
        "TINYFEZ",
        "WANDEXCAVATE",
        "GOLEMSTRAW",
        "TALLOW",
        "WANDFIRE",
        "AURA",
        "ENCHFABRIC",
        "HANDMIRROR",
        "ELEMENTALPICKAXE",
        "JARBRAIN",
        "RESTABLE",
        "MIRROR",
        "WANDLIGHTNING",
        "SCRIBE",
        "PHIAL",
        "ARCANEEAR",
        "ALUMENTUM",
        "TINYBOWTIE",
        "MAGBLOCK",
        "ASPECT",
    ];

    fn real(found: &[Metal]) -> Vec<&'static str> {
        let list = research_list(found);
        list.in_hash_order().map(|entry| entry.key).collect()
    }

    #[test]
    fn a_key_hashes_as_in_java() {
        assert_eq!(string_hash(""), 0);
        assert_eq!(string_hash("Hello"), 69_609_650);
        assert_eq!(string_hash("polygenelubricants"), 0x8000_0000);
    }

    #[test]
    fn the_last_put_in_a_bucket_comes_first_until_the_map_grows() {
        // "Aa" and "BB" have the same hash, so they always share a bucket.
        assert_eq!(hash_order(["Aa", "BB"]), ["BB", "Aa"]);
        let pair = |others: usize| {
            let others = &["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"][..others];
            let mut order = hash_order(["Aa", "BB"].into_iter().chain(others.iter().copied()));
            order.retain(|key| key.len() == 2);
            order
        };
        assert_eq!(pair(10), ["BB", "Aa"], "twelve keys fit");
        assert_eq!(pair(11), ["Aa", "BB"], "the thirteenth doubles it");
    }

    #[test]
    fn the_real_keys_come_in_the_originals_order() {
        assert_eq!(real(&[]), REAL);
    }

    #[test]
    fn the_metals_of_other_mods_go_in_between() {
        let all = [Metal::Copper, Metal::Tin, Metal::Silver, Metal::Lead];
        let mut order = real(&all);
        assert_eq!(order.len(), 85);
        assert_eq!(order[8..11], ["CRYSTALCORE", "TRANSTIN", "TABLE"]);
        order.retain(|key| REAL.contains(key));
        assert_eq!(order, REAL);
    }
}
