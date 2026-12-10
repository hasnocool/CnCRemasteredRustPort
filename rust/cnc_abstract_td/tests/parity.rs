// read off the shipped function, not guessed
//
// `TIBERIANDAWN/ABSTRACT.CPP:55-77` (the target distance and its building
// adjustment), `ABSTRACT.CPP:96-106` (the type constructor and its four
// one-line virtuals), `ABSTRACT.CPP:109-131` (the vtable restore), and the
// inline bodies in `ABSTRACT.H:86-121`.
//
// The distance body has no live C++ definition in the tree: `FUNCTION.H`'s
// `Distance_Coord` is the `#if (0)` MASM pragma, and the `#ifdef NEVER`
// fallback beside it is the only shipped C spelling. The expected values below
// are computed from that fallback and the packed-byte accessors
// (`FUNCTION.H:745-748`), and the differential harness checks them against the
// original compiled source.

use cnc_abstract_td::{
    destruct_calls, destruct_reset, set_building_target, set_coord_target, world_reset, Abstract,
    AbstractType, BSIZE_COUNT, HOUSE_NONE, MOVE_OK, RTTI_ABSTRACTTYPE,
};

/// The fixture register and destructor counter are process-global, so every
/// test that touches them holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// `XY_Coord(x, y)` = `MAKE_LONG(y, x)` (`FUNCTION.H:744`).
fn xy(x: u32, y: u32) -> u32 {
    (y << 16) | (x & 0xFFFF)
}

/// `XY_Cell(x, y)` = `(y << 6) | x` (`FUNCTION.H:743`).
fn cell_xy(x: u32, y: u32) -> i16 {
    ((y << 6) | x) as i16
}

#[test]
fn the_enum_values_are_the_shipped_ones() {
    assert_eq!(RTTI_ABSTRACTTYPE, 10, "the eleventh RTTIType enumerator");
    assert_eq!(MOVE_OK, 0);
    assert_eq!(HOUSE_NONE, -1);
    assert_eq!(BSIZE_COUNT, 9);
}

#[test]
fn the_coordinate_distance_is_the_shipped_max_plus_half_min() {
    let a = Abstract::new(0);
    // X difference 100, Y difference 200: 200 + 100/2.
    assert_eq!(a.distance_coord(xy(100, 200)), 250);
    // The accessors read signed 16-bit halves; x = 0xFFFF is -1.
    assert_eq!(a.distance_coord(xy(0xFFFF, 0)), 1);
    assert_eq!(a.distance_coord(0), 0);

    let b = Abstract::new(xy(100, 200));
    assert_eq!(b.distance_coord(0), 250);
}

#[test]
fn the_cell_distance_uses_the_cell_bitfield() {
    let a = Abstract::new(0);
    // Coord 0 is cell 0. Cell (3, 4) is 4*64+3; 4 + 3/2 = 5.
    assert_eq!(a.distance_cell(cell_xy(3, 4)), 5);
    assert_eq!(a.distance_cell(0), 0);
}

#[test]
fn the_object_distance_uses_the_other_target_coordinate() {
    let a = Abstract::new(0);
    let b = Abstract::new(xy(100, 200));
    assert_eq!(a.distance_object(&b), 250);
    assert_eq!(b.distance_object(&a), 250);
}

#[test]
fn an_active_building_subtracts_the_shipped_radius() {
    let _serial = serial();
    world_reset();
    // BSIZE_55 (size 8) is 5 by 5 icons: (5+5) * (0x100/4) = 640 leptons.
    set_building_target(0, 7, true, 8, xy(0, 1000));
    let a = Abstract::new(0);
    assert_eq!(a.distance_target(7), 360);
}

#[test]
fn every_building_size_subtracts_its_shipped_width_and_height() {
    let _serial = serial();
    // BDATA.CPP:4702-4717 and BDATA.CPP:4733-4748.
    let width = [1, 2, 1, 2, 2, 3, 3, 4, 5];
    let height = [1, 1, 2, 2, 3, 2, 3, 2, 5];
    for size in 0..9 {
        world_reset();
        set_building_target(0, 7, true, size, xy(0, 1000));
        let a = Abstract::new(0);
        let expected = 1000 - (width[size as usize] + height[size as usize]) * 64;
        assert_eq!(a.distance_target(7), expected, "size {size}");
    }
}

#[test]
fn the_building_adjustment_clamps_at_zero() {
    let _serial = serial();
    world_reset();
    set_building_target(0, 7, true, 8, xy(0, 10));
    let a = Abstract::new(0);
    assert_eq!(a.distance_target(7), 0);
}

#[test]
fn an_inactive_building_is_invisible_to_as_building() {
    let _serial = serial();
    world_reset();
    // As_Building's shipped default is check_active = true (TARGET.CPP:372-378),
    // so the radius is not subtracted even though As_Coord still answers.
    set_building_target(0, 7, false, 8, xy(0, 10));
    let a = Abstract::new(0);
    assert_eq!(a.distance_target(7), 10);
}

#[test]
fn a_coordinate_target_gets_no_building_adjustment() {
    let _serial = serial();
    world_reset();
    set_coord_target(0, 9, xy(100, 200));
    let a = Abstract::new(0);
    assert_eq!(a.distance_target(9), 250);
}

#[test]
fn an_unregistered_target_reads_coordinate_zero() {
    let _serial = serial();
    world_reset();
    let a = Abstract::new(0);
    assert_eq!(a.distance_target(1234), 0);
}

#[test]
fn the_type_constructor_copies_nine_ini_bytes_and_forces_the_last() {
    let t = AbstractType::new(42, b"ABC");
    assert_eq!(t.name(), 42);
    assert_eq!(t.full_name(), 42);
    assert_eq!(t.ini_name(), [b'A', b'B', b'C', 0, 0, 0, 0, 0, 0]);

    // strncpy fills all nine, then `IniName[8] = '\0'` overwrites the ninth.
    let t = AbstractType::new(1, b"ABCDEFGHI");
    assert_eq!(
        t.ini_name(),
        [b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H', 0]
    );

    let t = AbstractType::new(2, b"ABCDEFGH");
    assert_eq!(
        t.ini_name(),
        [b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H', 0]
    );

    let t = AbstractType::new(3, b"");
    assert_eq!(t.ini_name(), [0; 9]);
}

#[test]
fn set_name_uses_the_same_nine_byte_rule() {
    let mut t = AbstractType::new(1, b"INITIAL");
    t.set_name(b"XYZ");
    assert_eq!(t.ini_name(), [b'X', b'Y', b'Z', 0, 0, 0, 0, 0, 0]);
    t.set_name(b"ABCDEFGHI");
    assert_eq!(
        t.ini_name(),
        [b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H', 0]
    );
}

#[test]
fn the_type_virtuals_are_the_shipped_one_liners() {
    let t = AbstractType::new(9, b"NAME");
    assert_eq!(t.what_am_i(), RTTI_ABSTRACTTYPE);
    assert_eq!(t.coord_fixup(0xDEAD_BEEF), 0xDEAD_BEEF);
    assert_eq!(t.get_ownable(), 0xFFFF);
}

#[test]
fn the_base_virtuals_are_the_shipped_one_liners() {
    let mut a = Abstract::new(xy(100, 200));
    assert_eq!(a.center_coord(), xy(100, 200));
    assert_eq!(a.target_coord(), xy(100, 200));
    assert_eq!(a.owner(), HOUSE_NONE);
    assert_eq!(a.can_enter_cell(0), MOVE_OK);
    a.ai();

    assert!(!a.is_active());
    assert!(!a.is_recently_created());
    a.set_active();
    assert!(a.is_active());
    assert!(a.is_recently_created());
}

#[test]
fn delete_this_restores_the_first_word_and_runs_the_closure_destructor() {
    let _serial = serial();
    destruct_reset();
    let mut a = Abstract::new(0x1122_3344);
    let before = a.first_word();
    assert_eq!(before, 0x1122_3344);

    a.delete_this();

    assert_eq!(
        a.first_word(),
        before,
        "the first word is restored verbatim"
    );
    assert_eq!(destruct_calls(), 1);
    assert_eq!(a.coord(), before, "the flattened first word is Coord");
}
