use mod_api::*;

const TICKS: i32 = 60;

fn uuid_ints(uuid: u128) -> Vec<i32> {
    (0..4)
        .rev()
        .map(|part| (uuid >> (part * 32)) as u32 as i32)
        .collect()
}

fn memory(player: Option<u128>) -> Compound {
    let time = ("last_hurt_by_player_memory_time".into(), Tag::Int(TICKS));
    let by = player.map(|uuid| {
        let uuid = Tag::IntArray(uuid_ints(uuid));
        ("last_hurt_by_player".into(), uuid)
    });
    [time].into_iter().chain(by).collect()
}

pub fn count_as_a_players(host: &mut dyn ServerHost, foe: EntityRef, player: Option<PlayerRef>) {
    if host.mob(foe).is_none() {
        return;
    }

    let cooldown = foe.damage_cooldown_time(host);
    foe.merge_nbt(host, memory(player.map(|player| player.uuid())));
    if let Some(cooldown) = cooldown {
        foe.set_damage_cooldown_time(host, cooldown);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_uuid_is_four_ints_highest_first() {
        let uuid = 0x0000_0001_ffff_ffff_0000_0002_8000_0000;
        assert_eq!(uuid_ints(uuid), [1, -1, 2, i32::MIN]);
    }

    #[test]
    fn a_hit_counts_for_three_seconds_also_with_no_player_there() {
        let alone = memory(None);
        let time = Some(&Tag::Int(60));
        assert_eq!(alone.get(&"last_hurt_by_player_memory_time".into()), time);
        assert_eq!(alone.get(&"last_hurt_by_player".into()), None);
        let known = memory(Some(7));
        assert_eq!(known.get(&"last_hurt_by_player_memory_time".into()), time);
        assert_eq!(
            known.get(&"last_hurt_by_player".into()),
            Some(&Tag::IntArray(vec![0, 0, 0, 7]))
        );
    }
}
