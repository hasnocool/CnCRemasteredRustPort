// read off the shipped unit, not guessed
//
// `TIBERIANDAWN/BBDATA.CPP` is 495 own live lines and `TYPE.H:232-1310` is the
// shape they initialise. Every value below is the shipped spelling: the
// nineteen static entries in `Pointers` order (`BBDATA.CPP:45-300`), the
// constructor's twenty writes (`BBDATA.CPP:560-600`), and `One_Time`'s
// `_makepath` name plus `MixFileClass::Retrieve` token (`BBDATA.CPP:600-640`).
// The enumerators are `DEFINES.H:768-802` / `:1778-1797` / `:1849-1857` /
// `:611-625` / `:1414`. The flattened `RawFileClass` base is `WWFILE.H`.

use cnc_bbdata_td::{
    as_reference, construct_fresh, destroy, name, one_time, snapshot,
    BulletTypeClass, BulletType_BULLET_APDS, BulletType_BULLET_BULLET,
    BulletType_BULLET_CHEMSPRAY, BulletType_BULLET_COUNT, BulletType_BULLET_FIRST,
    BulletType_BULLET_FLAME, BulletType_BULLET_GRENADE, BulletType_BULLET_HEADBUTT,
    BulletType_BULLET_HE, BulletType_BULLET_HONEST_JOHN, BulletType_BULLET_LASER,
    BulletType_BULLET_NAPALM, BulletType_BULLET_NONE, BulletType_BULLET_NUKE_DOWN,
    BulletType_BULLET_NUKE_UP, BulletType_BULLET_SAM, BulletType_BULLET_SNIPER,
    BulletType_BULLET_SPREADFIRE, BulletType_BULLET_SSM, BulletType_BULLET_SSM2,
    BulletType_BULLET_TOW, BulletType_BULLET_TREXBITE, SNAPSHOT_LEN,
    AnimType_ANIM_ATOM_BLAST, AnimType_ANIM_FRAG1, AnimType_ANIM_NONE,
    AnimType_ANIM_PIFF, ArmorType_ARMOR_CONCRETE, ArmorType_ARMOR_COUNT,
    ArmorType_ARMOR_NONE, MPHType_MPH_FAST, MPHType_MPH_LIGHT_SPEED,
    WarheadType_WARHEAD_COUNT, WarheadType_WARHEAD_FEEDME,
    WarheadType_WARHEAD_FIRE, WarheadType_WARHEAD_HOLLOW_POINT,
};

// `One_Time` writes the table's `ImageData`, so every case holds this for its
// whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn c_string(pointer: *const std::ffi::c_char) -> String {
    unsafe { std::ffi::CStr::from_ptr(pointer) }
        .to_str()
        .expect("the shipped name is ASCII")
        .to_owned()
}

fn entry(index: i8) -> *const BulletTypeClass {
    unsafe { as_reference(index) }
}

fn field(bullet: *const BulletTypeClass, index: usize) -> i64 {
    unsafe { snapshot(bullet)[index] }
}

const NAMES: [&str; 19] = [
    "50cal", "50cal", "120mm", "120mm", "DRAGON", "DRAGON", "MISSILE",
    "DRAGON", "FLAME", "FLAME", "BOMBLET", "BOMB", "Laser", "ATOMICUP",
    "ATOMICDN", "MISSILE", "50cal", "GORE", "CHEW",
];

// `[IsHigh, IsArcing, IsHoming, IsDropping, IsInvisible, IsProximityArmed,
// IsFlameEquipped, IsFueled, IsFaceless, IsInaccurate, IsTranslucent,
// IsAntiAircraft, MaxSpeed, Warhead, Explosion, ROT, Arming, Range]`, the
// shipped declaration order of `TYPE.H:1195-1310`.
const ENTRIES: [[i64; 18]; 19] = [
    [0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 255, 8, 12, 0, 0, 0],
    [0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 255, 0, 12, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 100, 2, 6, 0, 0, 0],
    [1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 30, 1, 7, 0, 0, 0],
    [1, 0, 1, 0, 0, 1, 1, 1, 0, 1, 1, 1, 60, 1, 2, 5, 7, 0],
    [1, 0, 1, 0, 0, 1, 1, 1, 0, 1, 1, 1, 60, 1, 2, 7, 9, 0],
    [1, 0, 1, 0, 0, 1, 1, 1, 0, 0, 0, 1, 100, 2, 4, 10, 0, 0],
    [1, 0, 1, 0, 0, 1, 1, 1, 0, 0, 1, 1, 60, 2, 5, 5, 3, 0],
    [0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 40, 3, -1, 0, 12, 12],
    [0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 40, 1, -1, 0, 12, 12],
    [1, 0, 0, 1, 0, 0, 0, 0, 1, 0, 1, 0, 12, 3, 9, 0, 24, 24],
    [1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 0, 12, 1, 5, 0, 0, 0],
    [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 255, 4, -1, 0, 0, 0],
    [1, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 100, 1, 2, 0, 0, 0],
    [1, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 100, 1, 60, 0, 0, 0],
    [1, 0, 0, 0, 0, 1, 1, 1, 0, 0, 0, 0, 40, 3, 10, 10, 10, 0],
    [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 255, 1, 13, 0, 0, 0],
    [0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 255, 10, -1, 0, 0, 0],
    [0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 255, 11, -1, 0, 0, 0],
];

// `ClassSniper` spells `BULLET_BULLET` and `ClassBullet` does too; the table
// order is by `Pointers`, not by `Type`.
const TYPES: [i8; 19] = [
    1, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
];

// The `One_Time` image tokens; the invisible entries keep their null.
const TOKENS: [i64; 19] = [
    0, 0, 1769255359, 1769255359, 2023107465, 2023107465, 2781207669,
    2023107465, 0, 0, 120675521, 1807674547, 0, 389130839, 4024279377,
    2781207669, 0, 0, 0,
];

#[test]
fn the_enumerators_are_the_shipped_ones() {
    assert_eq!(BulletType_BULLET_NONE, -1);
    assert_eq!(BulletType_BULLET_FIRST, 0);
    assert_eq!(BulletType_BULLET_SNIPER, 0);
    assert_eq!(BulletType_BULLET_BULLET, 1);
    assert_eq!(BulletType_BULLET_APDS, 2);
    assert_eq!(BulletType_BULLET_HE, 3);
    assert_eq!(BulletType_BULLET_SSM, 4);
    assert_eq!(BulletType_BULLET_SSM2, 5);
    assert_eq!(BulletType_BULLET_SAM, 6);
    assert_eq!(BulletType_BULLET_TOW, 7);
    assert_eq!(BulletType_BULLET_FLAME, 8);
    assert_eq!(BulletType_BULLET_CHEMSPRAY, 9);
    assert_eq!(BulletType_BULLET_NAPALM, 10);
    assert_eq!(BulletType_BULLET_GRENADE, 11);
    assert_eq!(BulletType_BULLET_LASER, 12);
    assert_eq!(BulletType_BULLET_NUKE_UP, 13);
    assert_eq!(BulletType_BULLET_NUKE_DOWN, 14);
    assert_eq!(BulletType_BULLET_HONEST_JOHN, 15);
    assert_eq!(BulletType_BULLET_SPREADFIRE, 16);
    assert_eq!(BulletType_BULLET_HEADBUTT, 17);
    assert_eq!(BulletType_BULLET_TREXBITE, 18);
    assert_eq!(BulletType_BULLET_COUNT, 19);
    assert_eq!(WarheadType_WARHEAD_COUNT, 12);
    assert_eq!(WarheadType_WARHEAD_HOLLOW_POINT, 8);
    assert_eq!(WarheadType_WARHEAD_FEEDME, 11);
    assert_eq!(WarheadType_WARHEAD_FIRE, 3);
    assert_eq!(ArmorType_ARMOR_NONE, 0);
    assert_eq!(ArmorType_ARMOR_CONCRETE, 4);
    assert_eq!(ArmorType_ARMOR_COUNT, 5);
    assert_eq!(MPHType_MPH_LIGHT_SPEED, 255);
    assert_eq!(MPHType_MPH_FAST, 40);
    assert_eq!(AnimType_ANIM_NONE, -1);
    assert_eq!(AnimType_ANIM_PIFF, 12);
    assert_eq!(AnimType_ANIM_FRAG1, 2);
    assert_eq!(AnimType_ANIM_ATOM_BLAST, 60);
}

#[test]
fn the_layout_is_the_flattened_shipped_declaration() {
    let _serial = serial();
    // The translator expands each `unsigned:1` to a `u32`, so this is the
    // translated layout (the C++ harness pins 56 for the same declaration).
    assert_eq!(std::mem::size_of::<BulletTypeClass>(), 136);
    assert_eq!(SNAPSHOT_LEN, 32);
    assert_eq!(unsafe { snapshot(entry(0)) }.len(), SNAPSHOT_LEN);
}

#[test]
fn the_table_is_the_nineteen_shipped_entries() {
    let _serial = serial();
    for (index, expected) in TYPES.iter().enumerate() {
        let bullet = entry(index as i8);
        assert_eq!(field(bullet, 25), *expected as i64, "entry {index} Type");
        assert_eq!(c_string(unsafe { name(bullet) }), NAMES[index]);
        assert_eq!(field(bullet, 0), 0, "TXT_NONE");
        assert_eq!(field(bullet, 9), 0, "ARMOR_NONE");
        assert_eq!(field(bullet, 10), 0, "MaxStrength");
        assert_eq!(field(bullet, 12), 0, "no radar icon");
        let flags: Vec<i64> = (13..25).map(|i| field(bullet, i)).collect();
        assert_eq!(flags, ENTRIES[index][..12], "entry {index} flags");
        let tail: Vec<i64> = (26..32).map(|i| field(bullet, i)).collect();
        assert_eq!(tail, ENTRIES[index][12..], "entry {index} fields");
        // `As_Reference` is stable: the same table slot each call.
        assert_eq!(bullet, entry(index as i8));
    }
}

#[test]
fn the_constructor_is_the_shipped_initialiser() {
    let _serial = serial();
    let bullet = unsafe {
        construct_fresh(
            BulletType_BULLET_HE,
            c"ABCDEFGHI".as_ptr(),
            true,
            false,
            true,
            false,
            true,
            false,
            true,
            false,
            true,
            false,
            true,
            false,
            7,
            9,
            MPHType_MPH_FAST,
            5,
            WarheadType_WARHEAD_FIRE,
            AnimType_ANIM_FRAG1,
        )
    };
    assert!(!bullet.is_null());
    assert_eq!(c_string(unsafe { name(bullet) }), "ABCDEFGH");
    let values = unsafe { snapshot(bullet) };
    assert_eq!(values[0], 0, "TXT_NONE");
    assert_eq!(&values[1..9], &[0, 1, 0, 0, 1, 1, 0, 1], "base flags");
    assert_eq!(values[9], 0, "ARMOR_NONE");
    assert_eq!(values[10], 0, "MaxStrength");
    assert_eq!(values[11], 0, "no image");
    assert_eq!(values[12], 0, "no radar icon");
    assert_eq!(
        &values[13..25],
        &[1, 1, 0, 0, 1, 0, 1, 0, 1, 0, 1, 0],
        "derived flags"
    );
    assert_eq!(values[25], 3, "BULLET_HE");
    assert_eq!(values[26], 40, "MPH_FAST");
    assert_eq!(values[27], 3, "WARHEAD_FIRE");
    assert_eq!(values[28], 2, "ANIM_FRAG1");
    assert_eq!(values[29], 5, "ROT");
    assert_eq!(values[30], 7, "Arming");
    assert_eq!(values[31], 9, "Range");
    unsafe { destroy(bullet) };
}

#[test]
fn one_time_loads_every_visible_shape_and_skips_the_invisible() {
    let _serial = serial();
    one_time();
    for index in 0..19 {
        let bullet = entry(index as i8);
        assert_eq!(
            field(bullet, 11),
            TOKENS[index],
            "entry {index} ImageData token"
        );
        assert_eq!(field(bullet, 12), 0, "RadarIcon untouched");
    }
    // The eleven visible entries get the token of `<IniName>.SHP`.
    assert_eq!(TOKENS.iter().filter(|token| **token != 0).count(), 11);
}

#[test]
fn one_time_is_idempotent() {
    let _serial = serial();
    one_time();
    let before: Vec<i64> = (0..19).map(|i| field(entry(i as i8), 11)).collect();
    one_time();
    let after: Vec<i64> = (0..19).map(|i| field(entry(i as i8), 11)).collect();
    assert_eq!(before, after);
}
