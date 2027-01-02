use crate::age::spec::Rain;
use crate::age::AgeBuilder;
use crate::symbols::Symbol;

fn set_weather(b: &mut AgeBuilder, rain: Rain, thunder: Rain, biome: Option<&str>, snow: bool) {
    b.spec.weather.rain = rain;
    b.spec.weather.thunder = thunder;
    b.spec.weather.fixed_biome = biome.map(str::to_string);
    b.spec.weather.snow = snow;
}

fn on(b: &mut AgeBuilder) {
    set_weather(b, Rain::On, Rain::Natural, None, false);
}

fn off(b: &mut AgeBuilder) {
    set_weather(b, Rain::Off, Rain::Off, None, false);
}

fn rain(b: &mut AgeBuilder) {
    set_weather(b, Rain::On, Rain::Natural, Some("minecraft:plains"), false);
}

fn storm(b: &mut AgeBuilder) {
    set_weather(b, Rain::On, Rain::On, Some("minecraft:plains"), false);
}

fn snow(b: &mut AgeBuilder) {
    set_weather(b, Rain::On, Rain::Natural, Some("minecraft:taiga"), true);
}

fn cloudy(b: &mut AgeBuilder) {
    set_weather(b, Rain::On, Rain::Natural, Some("minecraft:desert"), false);
}

fn normal(b: &mut AgeBuilder) {
    set_weather(
        b,
        Rain::Cycle {
            on: 12000,
            cooldown: 168000,
        },
        Rain::Cycle {
            on: 12000,
            cooldown: 168000,
        },
        None,
        false,
    );
}

fn fast(b: &mut AgeBuilder) {
    set_weather(
        b,
        Rain::Cycle {
            on: 6000,
            cooldown: 84000,
        },
        Rain::Cycle {
            on: 6000,
            cooldown: 84000,
        },
        None,
        false,
    );
}

fn slow(b: &mut AgeBuilder) {
    set_weather(
        b,
        Rain::Cycle {
            on: 24000,
            cooldown: 336000,
        },
        Rain::Cycle {
            on: 24000,
            cooldown: 336000,
        },
        None,
        false,
    );
}

pub const SYMBOLS: &[Symbol] = &[
    Symbol {
        id: "weather_on",
        rarity: 0.82,
        words: ["Sustain", "Static", "Tradition", "Stimulate"],
        instability: 0,
        apply: on,
    },
    Symbol {
        id: "weather_off",
        rarity: 0.76,
        words: ["Sustain", "Static", "Stimulate", "Energy"],
        instability: 0,
        apply: off,
    },
    Symbol {
        id: "weather_rain",
        rarity: 0.82,
        words: ["Sustain", "Static", "Rebirth", "Growth"],
        instability: 0,
        apply: rain,
    },
    Symbol {
        id: "weather_storm",
        rarity: 0.82,
        words: ["Sustain", "Static", "Nature", "Power"],
        instability: 0,
        apply: storm,
    },
    Symbol {
        id: "weather_snow",
        rarity: 0.82,
        words: ["Sustain", "Static", "Inhibit", "Energy"],
        instability: 0,
        apply: snow,
    },
    Symbol {
        id: "weather_cloudy",
        rarity: 0.82,
        words: ["Sustain", "Static", "Believe", "Motion"],
        instability: 0,
        apply: cloudy,
    },
    Symbol {
        id: "weather_norm",
        rarity: 0.93,
        words: ["Sustain", "Dynamic", "Tradition", "Balance"],
        instability: 0,
        apply: normal,
    },
    Symbol {
        id: "weather_fast",
        rarity: 0.89,
        words: ["Sustain", "Dynamic", "Tradition", "Spur"],
        instability: 0,
        apply: fast,
    },
    Symbol {
        id: "weather_slow",
        rarity: 0.89,
        words: ["Sustain", "Dynamic", "Tradition", "Inhibit"],
        instability: 0,
        apply: slow,
    },
];
