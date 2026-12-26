"""The mod's kinds of damage (`IC2DamageSource`)."""

from PIL import Image

from gen_lib import ASSETS, DATA, MOD, merge, write

DEATHS = {"electricity": "%1$s was electrocuted", "nuke": "%1$s was nuked", "radiation": "%1$s died from radiation"}

if __name__ == "__main__":
    for name in DEATHS:
        write(DATA / f"damage_type/{name}.json",
              {"exhaustion": 0.0, "message_id": f"inrustrialcraft_2.{name}", "scaling": "never"})
    texts = {f"death.attack.inrustrialcraft_2.{name}": text for name, text in DEATHS.items()}
    merge(ASSETS / "lang/en_us.json", lambda lang: lang.update(texts))
    # `IC2Potion.radiation`; the original borrows the poison icon, this one shows the uranium cell.
    write(DATA / "horizon/mob_effect/radiation.json", {"category": "harmful", "color": 5149489})
    merge(ASSETS / "lang/en_us.json", lambda lang: lang.update({f"effect.{MOD}.radiation": "Radiation"}))
    icon = Image.new("RGBA", (18, 18))
    icon.paste(Image.open(ASSETS / "textures/item/item_038.png").convert("RGBA"), (1, 1))
    (ASSETS / "textures/mob_effect").mkdir(parents=True, exist_ok=True)
    icon.save(ASSETS / "textures/mob_effect/radiation.png")
