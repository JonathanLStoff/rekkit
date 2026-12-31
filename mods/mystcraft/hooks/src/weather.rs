use crate::ages;
use ex::age::spec::Rain;
use mod_api::*;

const SPAN: i32 = 24000;

fn on_now(rain: Rain, time: i64) -> bool {
    match rain {
        Rain::Natural => false,
        Rain::Off => false,
        Rain::On => true,
        Rain::Cycle { on, cooldown } => {
            let period = i64::from(on.max(0)) + i64::from(cooldown.max(0));
            period > 0 && time.rem_euclid(period) < i64::from(on)
        }
    }
}

fn leaves_vanilla(rain: Rain, thunder: Rain) -> bool {
    matches!(rain, Rain::Natural) && matches!(thunder, Rain::Natural)
}

pub fn tick(host: &mut dyn ServerHost) {
    for slot in 0..ages::AGES {
        let Some(spec) = ages::spec(slot) else {
            continue;
        };
        if leaves_vanilla(spec.weather.rain, spec.weather.thunder) {
            continue;
        }
        let Some(level) = host.level(&ages::dimension(slot)) else {
            continue;
        };
        let Some(time) = level.game_time(&*host) else {
            continue;
        };
        let thundering = on_now(spec.weather.thunder, time);
        let raining = thundering || on_now(spec.weather.rain, time);
        if level.is_raining(&*host) == Some(raining)
            && level.is_thundering(&*host) == Some(thundering)
        {
            continue;
        }
        let (clear, rain) = if raining { (0, SPAN) } else { (SPAN, 0) };
        level.set_weather(host, clear, rain, raining, thundering);
    }
}
