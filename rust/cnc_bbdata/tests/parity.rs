// read off the shipped function, not guessed
//
// `REDALERT/BBDATA.CPP` is 110 own live lines and `TYPE.H:1366-1528` is the
// shape they initialise. Every value below is the shipped spelling: the
// constructor's `IsShadow`/`IsFaceless`/`IsAntiGround` true and the rest
// false, `Type(BulletType(ID))`, `ROT`/`Arming`/`Tumble` zero
// (`BBDATA.CPP:60-100`), the eighteen `Init_Heap` names in enumerator order
// (`BBDATA.CPP:150-190`), and `Read_INI`'s twenty-two keys with the `Rotates`
// inversion and the trimmed `Image` (`BBDATA.CPP:262-296`). The enumerators
// are `DEFINES.H:1334-1360`; the heap is the flattened
// `BULLET_HEAP_CAPACITY` 18 (`INIT.CPP:255`) and the shipped
// `FixedIHeapClass::Free` returning `false` after a successful free
// (`HEAP.CPP:471-478`). `One_Time`'s image token is the flattened
// `MFCD::Retrieve` FNV-1a of the `_makepath` name (`bbdatastub.h`).

use cnc_bbdata::{
    as_reference, delete_bullet, free_all, graphic_name, heap_capacity, heap_count, heap_id,
    heap_ptr, ini_destroy, ini_new, ini_put, init, init_heap, name, new_bullet, one_time, read_ini,
    snapshot, ArmorType_ARMOR_CONCRETE, ArmorType_ARMOR_COUNT, ArmorType_ARMOR_NONE,
    ArmorType_ARMOR_WOOD, BulletTypeClass, BulletType_BULLET_ACK, BulletType_BULLET_CANNON,
    BulletType_BULLET_COUNT, BulletType_BULLET_DOG, BulletType_BULLET_FIRST,
    BulletType_BULLET_INVISIBLE, BulletType_BULLET_NONE, BulletType_BULLET_NUKE_DOWN,
    RTTIType_RTTI_BULLETTYPE, SNAPSHOT_LEN,
};

// The heap is process-global, so every test that constructs holds this for
// its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn fresh(name: &'static std::ffi::CStr) -> *mut BulletTypeClass {
    let pointer = unsafe { new_bullet(name.as_ptr()) };
    assert!(!pointer.is_null(), "the heap refused {name:?}");
    pointer
}

fn c_string(pointer: *const std::ffi::c_char) -> String {
    unsafe { std::ffi::CStr::from_ptr(pointer) }
        .to_str()
        .expect("the shipped name is ASCII")
        .to_owned()
}

fn field(bullet: *const BulletTypeClass, index: usize) -> i64 {
    unsafe { snapshot(bullet)[index] }
}

#[test]
fn the_enumerators_are_the_shipped_ones() {
    assert_eq!(BulletType_BULLET_NONE, -1);
    assert_eq!(BulletType_BULLET_FIRST, 0);
    assert_eq!(BulletType_BULLET_INVISIBLE, 0);
    assert_eq!(BulletType_BULLET_CANNON, 1);
    assert_eq!(BulletType_BULLET_ACK, 2);
    assert_eq!(BulletType_BULLET_DOG, 12);
    assert_eq!(BulletType_BULLET_NUKE_DOWN, 17);
    assert_eq!(BulletType_BULLET_COUNT, 18);

    assert_eq!(RTTIType_RTTI_BULLETTYPE, 8);
    assert_eq!(ArmorType_ARMOR_NONE, 0);
    assert_eq!(ArmorType_ARMOR_WOOD, 1);
    assert_eq!(ArmorType_ARMOR_CONCRETE, 4);
    assert_eq!(ArmorType_ARMOR_COUNT, 5);
}

#[test]
fn the_layout_fits_the_pinned_heap_slot() {
    // The flattened shipped prefix plus the derived fields; the translator
    // expands each `unsigned:1` to a `u32`, so this is the translated layout
    // (the C++ harness pins 336 for the same declaration on this host).
    assert_eq!(std::mem::size_of::<BulletTypeClass>(), 440);
    assert_eq!(heap_capacity(), 18);
    assert!(std::mem::size_of::<BulletTypeClass>() <= 512);
}

#[test]
fn the_constructor_is_the_shipped_initialiser() {
    let _serial = serial();
    init();
    free_all();

    let bullet = fresh(c"Cannon");
    let values = unsafe { snapshot(bullet) };
    assert_eq!(values.len(), SNAPSHOT_LEN);
    assert_eq!(values[0], 8, "RTTI_BULLETTYPE");
    assert_eq!(values[1], 0, "ID is the heap index");
    assert_eq!(values[2], 0, "TXT_NONE");
    assert_eq!(&values[3..11], &[0, 1, 0, 0, 1, 1, 1, 0], "base flags");
    assert_eq!(values[11], 0, "ARMOR_NONE");
    assert_eq!(values[12], 0, "MaxStrength");
    assert_eq!(values[13], 0, "no image before One_Time");
    assert_eq!(
        &values[14..32],
        &[0, 1, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0],
        "the eighteen derived flags"
    );
    assert_eq!(values[32], 0, "Type(BulletType(ID))");
    assert_eq!(&values[33..36], &[0, 0, 0], "ROT/Arming/Tumble");

    unsafe {
        assert_eq!(c_string(name(bullet)), "Cannon");
        assert_eq!(c_string(graphic_name(bullet)), "");
        assert_eq!(heap_count(), 1);
        delete_bullet(bullet);
    }
    assert_eq!(heap_count(), 0);
}

#[test]
fn init_heap_constructs_the_eighteen_shipped_types_in_order() {
    let _serial = serial();
    init();
    free_all();
    init_heap();

    const NAMES: [&str; 18] = [
        "Invisible",
        "Cannon",
        "Ack",
        "Torpedo",
        "FROG",
        "HeatSeeker",
        "LaserGuided",
        "Lobbed",
        "Bomblet",
        "Ballistic",
        "Parachute",
        "Fireball",
        "LeapDog",
        "Catapult",
        "AAMissile",
        "GPSSatellite",
        "NukeUp",
        "NukeDown",
    ];
    assert_eq!(heap_count(), 18);
    for (index, expected) in NAMES.iter().enumerate() {
        let bullet = unsafe { heap_ptr(index as i32) };
        assert!(!bullet.is_null(), "slot {index} is empty");
        unsafe {
            assert_eq!(heap_id(bullet), index as i32, "slot {index} id");
            assert_eq!(c_string(name(bullet)), *expected, "slot {index} name");
            assert_eq!(field(bullet, 1), index as i64, "slot {index} ID");
            assert_eq!(field(bullet, 32), index as i64, "slot {index} Type");
            assert_eq!(field(bullet, 13), 0, "slot {index} has no image yet");
        }
    }

    // `As_Reference` is the shipped `*BulletTypes.Ptr(type)`.
    for bullet in [
        BulletType_BULLET_INVISIBLE,
        BulletType_BULLET_CANNON,
        BulletType_BULLET_DOG,
        BulletType_BULLET_NUKE_DOWN,
    ] {
        let pointer = unsafe { as_reference(bullet) };
        assert!(!pointer.is_null());
        unsafe { assert_eq!(heap_id(pointer), bullet as i32) };
    }
    free_all();
}

#[test]
fn the_heap_hands_out_consecutive_ids_and_maps_them_back() {
    let _serial = serial();
    init();
    free_all();

    let first = fresh(c"Cannon");
    let second = fresh(c"Ack");
    let third = fresh(c"Torpedo");
    unsafe {
        assert_eq!(heap_id(first), 0);
        assert_eq!(heap_id(second), 1);
        assert_eq!(heap_id(third), 2);
        assert_eq!(heap_ptr(0), first);
        assert_eq!(heap_ptr(1), second);
        assert_eq!(heap_ptr(2), third);
        assert_eq!(field(first, 32), 0, "Type is the heap id");
        assert_eq!(field(second, 32), 1);
        assert_eq!(field(third, 32), 2);
        delete_bullet(second);
    }
    assert_eq!(heap_count(), 2);
    unsafe {
        assert_eq!(heap_ptr(1), third, "the tail shifted down");
        let fourth = fresh(c"FROG");
        assert_eq!(heap_id(fourth), 1, "the lowest free slot is reused");
        assert_eq!(heap_ptr(2), fourth);
        delete_bullet(first);
        delete_bullet(third);
        delete_bullet(fourth);
    }
    assert_eq!(heap_count(), 0);
}

#[test]
fn an_absent_section_leaves_the_bullet_untouched() {
    let _serial = serial();
    init();
    free_all();

    let bullet = fresh(c"Cannon");
    let ini = ini_new();
    unsafe {
        ini_put(ini, c"OTHER".as_ptr(), c"Arm".as_ptr(), c"9".as_ptr());
        assert!(!read_ini(bullet, ini));
        assert_eq!(field(bullet, 34), 0, "Arming");
        assert_eq!(field(bullet, 33), 0, "ROT");
        ini_destroy(ini);
        delete_bullet(bullet);
    }
}

#[test]
fn read_ini_reads_every_shipped_key() {
    let _serial = serial();
    init();
    free_all();

    let bullet = fresh(c"Cannon");
    let ini = ini_new();
    unsafe {
        ini_put(ini, c"Cannon".as_ptr(), c"Arm".as_ptr(), c"7".as_ptr());
        ini_put(ini, c"Cannon".as_ptr(), c"ROT".as_ptr(), c"9".as_ptr());
        ini_put(ini, c"Cannon".as_ptr(), c"Frames".as_ptr(), c"5".as_ptr());
        ini_put(ini, c"Cannon".as_ptr(), c"High".as_ptr(), c"yes".as_ptr());
        ini_put(ini, c"Cannon".as_ptr(), c"Shadow".as_ptr(), c"no".as_ptr());
        ini_put(ini, c"Cannon".as_ptr(), c"Arcing".as_ptr(), c"1".as_ptr());
        ini_put(ini, c"Cannon".as_ptr(), c"Dropping".as_ptr(), c"0".as_ptr());
        ini_put(ini, c"Cannon".as_ptr(), c"Inviso".as_ptr(), c"yes".as_ptr());
        ini_put(
            ini,
            c"Cannon".as_ptr(),
            c"Proximity".as_ptr(),
            c"yes".as_ptr(),
        );
        ini_put(
            ini,
            c"Cannon".as_ptr(),
            c"Animates".as_ptr(),
            c"yes".as_ptr(),
        );
        ini_put(ini, c"Cannon".as_ptr(), c"Ranged".as_ptr(), c"yes".as_ptr());
        ini_put(
            ini,
            c"Cannon".as_ptr(),
            c"Inaccuate".as_ptr(),
            c"yes".as_ptr(),
        );
        ini_put(ini, c"Cannon".as_ptr(), c"AA".as_ptr(), c"yes".as_ptr());
        ini_put(ini, c"Cannon".as_ptr(), c"AG".as_ptr(), c"no".as_ptr());
        ini_put(ini, c"Cannon".as_ptr(), c"ASW".as_ptr(), c"yes".as_ptr());
        ini_put(
            ini,
            c"Cannon".as_ptr(),
            c"Degenerates".as_ptr(),
            c"yes".as_ptr(),
        );
        ini_put(
            ini,
            c"Cannon".as_ptr(),
            c"UnderWater".as_ptr(),
            c"yes".as_ptr(),
        );
        ini_put(
            ini,
            c"Cannon".as_ptr(),
            c"Parachuted".as_ptr(),
            c"yes".as_ptr(),
        );
        ini_put(ini, c"Cannon".as_ptr(), c"Rotates".as_ptr(), c"no".as_ptr());
        ini_put(
            ini,
            c"Cannon".as_ptr(),
            c"Translucent".as_ptr(),
            c"yes".as_ptr(),
        );
        ini_put(
            ini,
            c"Cannon".as_ptr(),
            c"Gigundo".as_ptr(),
            c"yes".as_ptr(),
        );
        ini_put(
            ini,
            c"Cannon".as_ptr(),
            c"Image".as_ptr(),
            c"  CANNONX  ".as_ptr(),
        );
        assert!(read_ini(bullet, ini));

        assert_eq!(field(bullet, 34), 7, "Arm");
        assert_eq!(field(bullet, 33), 9, "ROT");
        assert_eq!(field(bullet, 35), 5, "Frames");
        assert_eq!(field(bullet, 14), 1, "High");
        assert_eq!(field(bullet, 15), 0, "Shadow");
        assert_eq!(field(bullet, 16), 1, "Arcing");
        assert_eq!(field(bullet, 17), 0, "Dropping");
        assert_eq!(field(bullet, 18), 1, "Inviso");
        assert_eq!(field(bullet, 19), 1, "Proximity");
        assert_eq!(field(bullet, 20), 1, "Animates");
        assert_eq!(field(bullet, 21), 1, "Ranged");
        assert_eq!(field(bullet, 23), 1, "Inaccuate (shipped spelling)");
        assert_eq!(field(bullet, 25), 1, "AA");
        assert_eq!(field(bullet, 26), 0, "AG");
        assert_eq!(field(bullet, 27), 1, "ASW");
        assert_eq!(field(bullet, 28), 1, "Degenerates");
        assert_eq!(field(bullet, 29), 1, "UnderWater");
        assert_eq!(field(bullet, 30), 1, "Parachuted");
        assert_eq!(field(bullet, 22), 1, "Rotates no -> IsFaceless true");
        assert_eq!(field(bullet, 24), 1, "Translucent");
        assert_eq!(field(bullet, 31), 1, "Gigundo");
        assert_eq!(c_string(graphic_name(bullet)), "CANNONX");

        ini_destroy(ini);
        delete_bullet(bullet);
    }
}

#[test]
fn read_ini_keeps_the_shipped_defaults_and_parses_hex() {
    let _serial = serial();
    init();
    free_all();

    let bullet = fresh(c"Cannon");
    let ini = ini_new();
    unsafe {
        ini_put(ini, c"Cannon".as_ptr(), c"ROT".as_ptr(), c"$A".as_ptr());
        ini_put(ini, c"Cannon".as_ptr(), c"Frames".as_ptr(), c"10h".as_ptr());
        ini_put(ini, c"Cannon".as_ptr(), c"Arm".as_ptr(), c"B".as_ptr());
        assert!(read_ini(bullet, ini));
        assert_eq!(field(bullet, 33), 10, "$A is hexadecimal");
        assert_eq!(field(bullet, 35), 16, "10h is hexadecimal");
        assert_eq!(field(bullet, 34), 0, "B is atoi's decimal branch");

        // The omitted keys keep the constructor's shipped defaults.
        assert_eq!(field(bullet, 14), 0, "High stayed false");
        assert_eq!(field(bullet, 15), 1, "Shadow stayed true");
        assert_eq!(field(bullet, 22), 1, "Rotates omitted keeps IsFaceless");
        assert_eq!(field(bullet, 26), 1, "AG stayed true");

        ini_destroy(ini);
        delete_bullet(bullet);
    }
}

#[test]
fn rot_is_stored_as_the_shipped_byte() {
    let _serial = serial();
    init();
    free_all();

    let bullet = fresh(c"Cannon");
    let ini = ini_new();
    unsafe {
        ini_put(ini, c"Cannon".as_ptr(), c"ROT".as_ptr(), c"300".as_ptr());
        assert!(read_ini(bullet, ini));
        assert_eq!(field(bullet, 33), 300 & 0xFF, "unsigned char ROT truncates");
        ini_destroy(ini);
        delete_bullet(bullet);
    }
}

#[test]
fn one_time_loads_every_visible_shape_and_skips_the_invisible() {
    let _serial = serial();
    init();
    free_all();
    init_heap();

    // `BBDATA.CPP:200-240`: `_makepath(fullname, NULL, NULL,
    // bullet.GraphicName, ".SHP")` then `MFCD::Retrieve(fullname)`.
    let ini = ini_new();
    unsafe {
        let cannon = as_reference(BulletType_BULLET_CANNON);
        ini_put(
            ini,
            c"Cannon".as_ptr(),
            c"Image".as_ptr(),
            c"Cannon".as_ptr(),
        );
        assert!(read_ini(cannon, ini));

        // The shipped gate: an invisible type keeps its previous ImageData.
        let ack = as_reference(BulletType_BULLET_ACK);
        ini_put(ini, c"Ack".as_ptr(), c"Inviso".as_ptr(), c"yes".as_ptr());
        assert!(read_ini(ack, ini));

        one_time();

        assert_eq!(field(cannon, 13), 97220223, "Cannon.SHP token");
        assert_eq!(field(ack, 13), 0, "invisible Ack was not loaded");
        // Every other type's GraphicName is empty, so the name is ".SHP".
        let invisible = as_reference(BulletType_BULLET_INVISIBLE);
        assert_eq!(field(invisible, 13), 1235754863, ".SHP token");
        ini_destroy(ini);
    }
    free_all();
}
