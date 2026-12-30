//! The arcane pressure plate in the hand and in slots (`BlockWoodenDeviceRenderer#renderInventoryBlock`, setting 2):
//! thicker than the block, 1.3 times as large and raised by 0.6. All of that is in its item model's box.

use serde_json::Value;

const ITEM: &str =
    include_str!("../../content/assets/thaumrust_3/items/arcane_pressure_plate.json");
const MODEL: &str =
    include_str!("../../content/assets/thaumrust_3/models/item/arcane_pressure_plate.json");

fn read(json: &str) -> Value {
    serde_json::from_str(json).unwrap()
}

#[test]
fn the_plates_item_is_thick_large_and_raised() {
    let item = read(ITEM);
    assert_eq!(
        item["model"]["model"],
        "thaumrust_3:item/arcane_pressure_plate"
    );
    let model = read(MODEL);
    assert_eq!(model["elements"].as_array().map(Vec::len), Some(1));
    let edge = 1.0 / 16.0;
    for (corner, original) in [
        ("from", [edge, 0.0, edge]),
        ("to", [1.0 - edge, 0.125, 1.0 - edge]),
    ] {
        for (axis, raised) in [0.0, 0.6, 0.0].into_iter().enumerate() {
            // Scaled about the middle of the block, then raised.
            let at = ((original[axis] - 0.5) * 1.3 + raised + 0.5) * 16.0;
            let ours = model["elements"][0][corner][axis].as_f64().unwrap();
            assert!(
                (ours - at).abs() < 1e-6,
                "{corner} {axis}: {ours}, not {at}"
            );
        }
    }
}

#[test]
fn the_plates_item_shows_the_first_settings_sprite_undistorted() {
    let model = read(MODEL);
    assert_eq!(
        model["textures"]["all"],
        "thaumrust_3:block/arcane_pressure_plate_all"
    );
    let faces = model["elements"][0]["faces"].as_object().unwrap();
    assert_eq!(faces.len(), 6);
    for (side, face) in faces {
        let flat = side == "up" || side == "down";
        let uv = if flat {
            [1, 1, 15, 15]
        } else {
            [1, 14, 15, 16]
        };
        assert_eq!(face["uv"], serde_json::json!(uv), "{side}");
        assert_eq!(face["texture"], "#all", "{side}");
    }
}
