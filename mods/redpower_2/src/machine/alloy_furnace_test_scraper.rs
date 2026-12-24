use crate::machine::alloy_furnace::*;
#[test]
fn test_rotation_verification() {
    let t0 = TileAlloyFurnace::new(0);
    assert_eq!(t0.start_for_side(5), FUEL_SLOT);
    assert_eq!(t0.start_for_side(4), OUTPUT_SLOT);

    let t1 = TileAlloyFurnace::new(1);
    assert_eq!(t1.start_for_side(3), FUEL_SLOT);
    assert_eq!(t1.start_for_side(2), OUTPUT_SLOT);

    let t2 = TileAlloyFurnace::new(2);
    assert_eq!(t2.start_for_side(4), FUEL_SLOT);
    assert_eq!(t2.start_for_side(5), OUTPUT_SLOT);

    let t3 = TileAlloyFurnace::new(3);
    assert_eq!(t3.start_for_side(2), FUEL_SLOT);
    assert_eq!(t3.start_for_side(3), OUTPUT_SLOT);
}
