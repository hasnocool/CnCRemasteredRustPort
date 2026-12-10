// read off the shipped function, not guessed
//
// `REDALERT/ABSTRACT.CPP:90-111` (the target distance and its building
// adjustment), `:131-138` (the type constructor), `:157-160`, `:178-188` and
// `:207-210` (the four one-line virtuals), and the inline bodies in
// `ABSTRACT.H:89-139`.
//
// The distance body is `REDALERT/COORD.CPP:121-133`, the only shipped
// definition in the tree. Its lepton accessors are unsigned 16-bit
// (`INLINE.H:296-299`, `:318-321`), so `Distance(0, xy(0xFFFF, 0))` is 65535,
// not the Tiberian Dawn signed answer. The expected values below are computed
// from that body and pinned against the original compiled source by
// `cpp/harness/abstract_diff.cpp`.

use cnc_abstract::{
    set_building_target, set_coord_target, world_reset, Abstract, AbstractType, BSIZE_COUNT,
    DIR_MAX, HOUSEF_ALL, HOUSE_NONE, MOVE_OK, RTTI_UNITTYPE,
};

/// The fixture register is process-global, so every test that touches it holds
/// this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// `XY_Coord(x, y)` = `MAKE_LONG(y, x)` (`FUNCTION.H`/`INLINE.H`).
fn xy(x: u32, y: u32) -> u32 {
    (y << 16) | (x & 0xFFFF)
}

#[test]
fn the_enum_values_are_the_shipped_ones() {
    assert_eq!(RTTI_UNITTYPE, 29, "the thirtieth RTTIType enumerator");
    assert_eq!(MOVE_OK, 0);
    assert_eq!(HOUSE_NONE, -1);
    assert_eq!(DIR_MAX, 255, "Red Alert's DIR_MAX, not Tiberian Dawn's 254");
    assert_eq!(BSIZE_COUNT, 9);
    assert_eq!(HOUSEF_ALL, 0xFFFFF, "every house bit 0..19");
}

#[test]
fn the_coordinate_distance_uses_the_unsigned_leptons() {
    let a = Abstract::new_at(RTTI_UNITTYPE, 0, 0);
    // X difference 100, Y difference 200: 200 + 100/2.
    assert_eq!(a.distance_coord(xy(100, 200)), 250);
    // `Coord_X` returns `unsigned short`, so 0xFFFF is 65535, not -1.
    assert_eq!(a.distance_coord(xy(0xFFFF, 0)), 65535);
    assert_eq!(a.distance_coord(0), 0);

    // Coordinate 0 against (1000, 7000): 7000 + 1000/2.
    let b = Abstract::new_at(RTTI_UNITTYPE, 1, xy(1000, 20));
    assert_eq!(b.distance_coord(xy(3000, 7000)), 7980);
}

#[test]
fn the_object_distance_uses_the_other_target_coordinate() {
    let a = Abstract::new_at(RTTI_UNITTYPE, 0, 0);
    let b = Abstract::new_at(RTTI_UNITTYPE, 1, xy(100, 200));
    assert_eq!(a.distance_object(&b), 250);
    assert_eq!(b.distance_object(&a), 250);
}

#[test]
fn an_active_building_subtracts_the_shipped_radius() {
    let _serial = serial();
    world_reset();
    // BSIZE_55 (size 8) is 5 by 5 icons: (5+5) * (0x100/4) = 640 leptons.
    set_building_target(0, 7, true, 8, xy(0, 1000));
    let a = Abstract::new_at(RTTI_UNITTYPE, 0, 0);
    assert_eq!(a.distance_target(7), 360);
}

#[test]
fn every_building_size_subtracts_its_shipped_width_and_height() {
    let _serial = serial();
    // BDATA.CPP:3528-3542 and BDATA.CPP:3560-3571.
    let width = [1, 2, 1, 2, 2, 3, 3, 4, 5];
    let height = [1, 1, 2, 2, 3, 2, 3, 2, 5];
    for size in 0..9 {
        world_reset();
        set_building_target(0, 7, true, size, xy(0, 1000));
        let a = Abstract::new_at(RTTI_UNITTYPE, 0, 0);
        let expected = 1000 - (width[size as usize] + height[size as usize]) * 64;
        assert_eq!(a.distance_target(7), expected, "size {size}");
    }
}

#[test]
fn the_building_adjustment_clamps_at_zero() {
    let _serial = serial();
    world_reset();
    set_building_target(0, 7, true, 8, xy(0, 10));
    let a = Abstract::new_at(RTTI_UNITTYPE, 0, 0);
    assert_eq!(a.distance_target(7), 0);
}

#[test]
fn an_inactive_building_is_invisible_to_as_building() {
    let _serial = serial();
    world_reset();
    // As_Building's shipped default is check_active = true, so the radius is
    // not subtracted even though As_Coord still answers.
    set_building_target(0, 7, false, 8, xy(0, 10));
    let a = Abstract::new_at(RTTI_UNITTYPE, 0, 0);
    assert_eq!(a.distance_target(7), 10);
}

#[test]
fn a_coordinate_target_gets_no_building_adjustment() {
    let _serial = serial();
    world_reset();
    set_coord_target(0, 9, xy(100, 200));
    let a = Abstract::new_at(RTTI_UNITTYPE, 0, 0);
    assert_eq!(a.distance_target(9), 250);
}

#[test]
fn an_unregistered_target_reads_coordinate_zero() {
    let _serial = serial();
    world_reset();
    let a = Abstract::new_at(RTTI_UNITTYPE, 0, 0);
    assert_eq!(a.distance_target(1234), 0);
}

#[test]
fn the_base_constructor_writes_the_shipped_state() {
    let a = Abstract::new(29, 5);
    assert_eq!(a.rtti(), 29);
    assert_eq!(a.id(), 5);
    assert_eq!(a.coord(), 0xFFFF_FFFF, "the shipped `Coord(0xFFFFFFFFL)`");
    assert_eq!(a.height(), 0);
    assert!(!a.is_active());
    assert!(!a.is_recently_created());
}

#[test]
fn as_target_is_the_shipped_exponent_mantissa_composition() {
    // `Build_Target(RTTI, ID)` (`DEFINES.H:605-615`): RTTI in the high byte.
    let a = Abstract::new_at(RTTI_UNITTYPE, 5, xy(10, 20));
    assert_eq!(a.as_target(), (29 << 24) | 5);
    assert_eq!(
        a.what_am_i(),
        RTTI_UNITTYPE,
        "What_Am_I returns the stored RTTI"
    );
}

#[test]
fn the_type_constructor_copies_twenty_four_ini_bytes_and_forces_the_last() {
    let t = AbstractType::new(29, 7, 42, b"ABC");
    assert_eq!(t.rtti(), 29);
    assert_eq!(t.id(), 7);
    assert_eq!(t.full_name_field(), 42);
    assert_eq!(t.full_name(), 42);
    let mut expected = [0u8; 24];
    expected[0] = b'A';
    expected[1] = b'B';
    expected[2] = b'C';
    assert_eq!(t.ini_name(), expected);

    // strncpy fills all 24, then `IniName[23] = '\0'` overwrites the last.
    let name = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let t = AbstractType::new(29, 1, 1, name);
    let mut expected = [0u8; 24];
    expected[..23].copy_from_slice(&name[..23]);
    assert_eq!(t.ini_name(), expected);

    let t = AbstractType::new(29, 2, 2, b"");
    assert_eq!(t.ini_name(), [0u8; 24]);
}

#[test]
fn set_name_uses_the_same_twenty_four_byte_rule() {
    let mut t = AbstractType::new(29, 1, 1, b"INITIAL");
    t.set_name(b"XYZ");
    let mut expected = [0u8; 24];
    expected[0] = b'X';
    expected[1] = b'Y';
    expected[2] = b'Z';
    assert_eq!(t.ini_name(), expected);

    t.set_name(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ");
    let mut expected = [0u8; 24];
    expected[..23].copy_from_slice(b"ABCDEFGHIJKLMNOPQRSTUVW");
    assert_eq!(t.ini_name(), expected);
}

#[test]
fn the_type_virtuals_are_the_shipped_bodies() {
    let t = AbstractType::new(29, 7, 9, b"NAME");
    assert_eq!(t.what_am_i(), 29, "What_Am_I returns the stored RTTI");
    assert_eq!(t.as_target(), (29 << 24) | 7);
    assert_eq!(t.coord_fixup(0xDEAD_BEEF), 0xDEAD_BEEF);
    assert_eq!(t.get_ownable(), 0xFFFFF, "HOUSEF_ALLIES|SOVIET|OTHERS");
}

#[test]
fn the_base_virtuals_are_the_shipped_one_liners() {
    let mut a = Abstract::new_at(RTTI_UNITTYPE, 3, xy(100, 200));
    assert_eq!(a.center_coord(), xy(100, 200));
    assert_eq!(a.target_coord(), xy(100, 200));
    assert_eq!(a.owner(), HOUSE_NONE);
    assert_eq!(a.can_enter_cell(0), MOVE_OK);
    // `ABSTRACT.H:96`: the base name is the empty string.
    unsafe {
        assert_eq!(*a.name(), 0);
    }
    a.ai();

    assert!(!a.is_active());
    assert!(!a.is_recently_created());
    a.set_active();
    assert!(a.is_active());
    assert!(a.is_recently_created());
}
