// read off the shipped function, not guessed
//
// `REDALERT/WARHEAD.CPP` is 53 own live lines and `REDALERT/WARHEAD.H:40-117`
// is the shape they initialise. Every value below is the shipped spelling:
// `SpreadFactor(1)`, the four false flags, `Modifier[armor] = 1`, and the
// `Read_INI` keys `Spread`/`Wall`/`Wood`/`Ore`/`Explosion`/`InfDeath`/`Verses`
// (`WARHEAD.CPP:165-186`). The `Verses` default is the shipped
// `"100%%,100%%,100%%,100%%,100%%"` at `WARHEAD.CPP:174`. The enumerators are
// `DEFINES.H:2758-2767` and `:2667-2683`; the heap boundary is the flattened
// `WARHEAD_HEAP_CAPACITY`/`WARHEAD_HEAP_SLOT` and the shipped
// `FixedIHeapClass::Free` returning `false` after a successful free
// (`HEAP.CPP:471-478`).

use cnc_warhead::{
    as_pointer, delete_warhead, fixed, heap_capacity, heap_count, heap_id, heap_ptr, ini_destroy,
    ini_new, ini_put, init, new_warhead, read_ini, snapshot, ArmorType_ARMOR_ALUMINUM,
    ArmorType_ARMOR_CONCRETE, ArmorType_ARMOR_COUNT, ArmorType_ARMOR_FIRST, ArmorType_ARMOR_NONE,
    ArmorType_ARMOR_STEEL, ArmorType_ARMOR_WOOD, WarheadTypeClass, WarheadType_WARHEAD_AP,
    WarheadType_WARHEAD_COUNT, WarheadType_WARHEAD_FIRE, WarheadType_WARHEAD_HE,
    WarheadType_WARHEAD_NONE, WarheadType_WARHEAD_SA, SNAPSHOT_LEN,
};

// The heap and the INI tokenizer are process-global, so every test that
// constructs holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// The shipped one (1) and the `Verses` words the tests pin.
const ONE: i64 = 1 << 16;

fn fresh(name: &'static std::ffi::CStr) -> *mut WarheadTypeClass {
    let pointer = unsafe { new_warhead(name.as_ptr()) };
    assert!(!pointer.is_null(), "the heap refused {name:?}");
    pointer
}

#[test]
fn the_enumerators_are_the_shipped_ones() {
    assert_eq!(ArmorType_ARMOR_NONE, 0);
    assert_eq!(ArmorType_ARMOR_WOOD, 1);
    assert_eq!(ArmorType_ARMOR_ALUMINUM, 2);
    assert_eq!(ArmorType_ARMOR_STEEL, 3);
    assert_eq!(ArmorType_ARMOR_CONCRETE, 4);
    assert_eq!(ArmorType_ARMOR_COUNT, 5);
    assert_eq!(ArmorType_ARMOR_FIRST, 0);

    assert_eq!(WarheadType_WARHEAD_NONE, -1);
    assert_eq!(WarheadType_WARHEAD_SA, 0);
    assert_eq!(WarheadType_WARHEAD_HE, 1);
    assert_eq!(WarheadType_WARHEAD_AP, 2);
    assert_eq!(WarheadType_WARHEAD_FIRE, 3);
    assert_eq!(WarheadType_WARHEAD_COUNT, 8);
}

#[test]
fn the_layout_fits_the_pinned_heap_slot() {
    // `WARHEAD.H:40-117`: int, pointer, int, four one-byte bools, five
    // four-byte `fixed`s, two ints. 56 bytes on Win32 and here.
    assert_eq!(std::mem::size_of::<WarheadTypeClass>(), 56);
    assert_eq!(std::mem::size_of::<fixed>(), 4);
    assert_eq!(heap_capacity(), 16);
    assert!(std::mem::size_of::<WarheadTypeClass>() <= heap_capacity() as usize * 8);
}

#[test]
fn the_constructor_is_the_shipped_initialiser() {
    let _serial = serial();
    init();
    cnc_warhead::free_all();

    let warhead = fresh(c"SA");
    let values = unsafe { snapshot(warhead) };
    assert_eq!(values.len(), SNAPSHOT_LEN);
    assert_eq!(values[0], 0, "ID");
    assert_eq!(values[1], 1, "SpreadFactor");
    assert_eq!(&values[2..6], &[0, 0, 0, 0], "the four flags");
    assert_eq!(&values[6..11], &[ONE; 5], "every Modifier is 1");
    assert_eq!(values[11], 0, "ExplosionSet");
    assert_eq!(values[12], 0, "InfantryDeath");

    unsafe {
        assert_eq!(
            std::ffi::CStr::from_ptr(WarheadTypeClass::Name(warhead)),
            c"SA"
        );
        delete_warhead(warhead);
    }
}

#[test]
fn the_heap_hands_out_consecutive_ids_and_maps_them_back() {
    let _serial = serial();
    init();
    cnc_warhead::free_all();

    let first = fresh(c"SA");
    let second = fresh(c"HE");
    let third = fresh(c"AP");
    assert_eq!(heap_count(), 3);
    unsafe {
        assert_eq!(heap_id(first), 0);
        assert_eq!(heap_id(second), 1);
        assert_eq!(heap_id(third), 2);
        assert_eq!(heap_ptr(0), first);
        assert_eq!(heap_ptr(1), second);
        assert_eq!(heap_ptr(2), third);

        assert_eq!(as_pointer(WarheadType_WARHEAD_SA), first);
        assert_eq!(as_pointer(WarheadType_WARHEAD_HE), second);
        assert_eq!(as_pointer(WarheadType_WARHEAD_NONE), std::ptr::null_mut());

        delete_warhead(first);
        delete_warhead(second);
        delete_warhead(third);
    }
    assert_eq!(heap_count(), 0);
}

#[test]
fn a_freed_slot_is_reused_from_the_lowest_index() {
    let _serial = serial();
    init();
    cnc_warhead::free_all();

    let first = fresh(c"SA");
    let second = fresh(c"HE");
    let third = fresh(c"AP");
    unsafe { delete_warhead(second) };
    assert_eq!(heap_count(), 2);

    // The tail shifts down as `DynamicVectorClass::Delete` does, and the next
    // allocation reuses the lowest free flag.
    unsafe {
        assert_eq!(heap_ptr(0), first);
        assert_eq!(heap_ptr(1), third);
    }
    let fourth = fresh(c"FIRE");
    assert_eq!(unsafe { heap_id(fourth) }, 1);
    unsafe {
        assert_eq!(heap_ptr(2), fourth);
        delete_warhead(first);
        delete_warhead(third);
        delete_warhead(fourth);
    }
    assert_eq!(heap_count(), 0);
}

#[test]
fn an_absent_section_leaves_the_warhead_untouched() {
    let _serial = serial();
    init();
    cnc_warhead::free_all();

    let warhead = fresh(c"SA");
    let ini = ini_new();
    unsafe {
        ini_put(ini, c"OTHER".as_ptr(), c"Spread".as_ptr(), c"9".as_ptr());
        assert!(!read_ini(warhead, ini));
        let values = snapshot(warhead);
        assert_eq!(values[1], 1);
        assert_eq!(&values[6..11], &[ONE; 5]);
        ini_destroy(ini);
        delete_warhead(warhead);
    }
}

#[test]
fn read_ini_reads_every_shipped_key_and_the_verses_table() {
    let _serial = serial();
    init();
    cnc_warhead::free_all();

    let warhead = fresh(c"SA");
    let ini = ini_new();
    unsafe {
        ini_put(ini, c"SA".as_ptr(), c"Spread".as_ptr(), c"9".as_ptr());
        ini_put(ini, c"SA".as_ptr(), c"Wall".as_ptr(), c"yes".as_ptr());
        ini_put(ini, c"SA".as_ptr(), c"Wood".as_ptr(), c"true".as_ptr());
        ini_put(ini, c"SA".as_ptr(), c"Ore".as_ptr(), c"1".as_ptr());
        ini_put(ini, c"SA".as_ptr(), c"Explosion".as_ptr(), c"3".as_ptr());
        ini_put(ini, c"SA".as_ptr(), c"InfDeath".as_ptr(), c"5".as_ptr());
        ini_put(
            ini,
            c"SA".as_ptr(),
            c"Verses".as_ptr(),
            c"50%,100%,25%,0%,200%".as_ptr(),
        );
        assert!(read_ini(warhead, ini));

        let values = snapshot(warhead);
        assert_eq!(values[0], 0, "ID");
        assert_eq!(values[1], 9, "Spread");
        assert_eq!(values[2], 1, "Wall");
        assert_eq!(values[3], 1, "Wood");
        assert_eq!(values[4], 1, "Ore");
        assert_eq!(values[5], 1, "IsOrganic, ARMOR_STEEL verse is 0%");
        assert_eq!(
            &values[6..11],
            &[32768, 65536, 16384, 0, 131072],
            "Verses 50/100/25/0/200%"
        );
        assert_eq!(values[11], 3, "Explosion");
        assert_eq!(values[12], 5, "InfDeath");

        ini_destroy(ini);
        delete_warhead(warhead);
    }
}

#[test]
fn the_shipped_verses_default_is_one_hundred_percent_each() {
    let _serial = serial();
    init();
    cnc_warhead::free_all();

    let warhead = fresh(c"SA");
    let ini = ini_new();
    unsafe {
        ini_put(ini, c"SA".as_ptr(), c"Spread".as_ptr(), c"2".as_ptr());
        assert!(read_ini(warhead, ini));
        let values = snapshot(warhead);
        assert_eq!(values[1], 2);
        assert_eq!(&values[6..11], &[ONE; 5]);
        assert_eq!(values[5], 0, "IsOrganic is false when steel is 100%");
        ini_destroy(ini);
        delete_warhead(warhead);
    }
}

#[test]
fn a_short_verses_list_leaves_the_rest_zero() {
    let _serial = serial();
    init();
    cnc_warhead::free_all();

    let warhead = fresh(c"SA");
    let ini = ini_new();
    unsafe {
        ini_put(ini, c"SA".as_ptr(), c"Verses".as_ptr(), c"50%".as_ptr());
        assert!(read_ini(warhead, ini));
        let values = snapshot(warhead);
        assert_eq!(&values[6..11], &[32768, 0, 0, 0, 0]);
        assert_eq!(values[5], 1, "steel is 0, so the warhead is organic");
        ini_destroy(ini);
        delete_warhead(warhead);
    }
}

#[test]
fn a_decimal_verse_is_the_fixed_ascii_constructor() {
    let _serial = serial();
    init();
    cnc_warhead::free_all();

    let warhead = fresh(c"SA");
    let ini = ini_new();
    unsafe {
        ini_put(
            ini,
            c"SA".as_ptr(),
            c"Verses".as_ptr(),
            c"25.5,1.0,.5,0%,100%".as_ptr(),
        );
        assert!(read_ini(warhead, ini));
        let values = snapshot(warhead);
        // 25.5, 1.0, 0.5, 0, 1.0.
        assert_eq!(&values[6..11], &[1671168, 65536, 32768, 0, 65536]);
        ini_destroy(ini);
        delete_warhead(warhead);
    }
}

#[test]
fn a_second_read_replaces_the_previous_values() {
    let _serial = serial();
    init();
    cnc_warhead::free_all();

    let warhead = fresh(c"SA");
    let ini = ini_new();
    unsafe {
        ini_put(ini, c"SA".as_ptr(), c"Spread".as_ptr(), c"4".as_ptr());
        ini_put(ini, c"SA".as_ptr(), c"Wall".as_ptr(), c"yes".as_ptr());
        assert!(read_ini(warhead, ini));
        assert_eq!(snapshot(warhead)[1], 4);
        assert_eq!(snapshot(warhead)[2], 1);

        ini_put(ini, c"SA".as_ptr(), c"Spread".as_ptr(), c"7".as_ptr());
        ini_put(ini, c"SA".as_ptr(), c"Wall".as_ptr(), c"no".as_ptr());
        assert!(read_ini(warhead, ini));
        assert_eq!(snapshot(warhead)[1], 7);
        assert_eq!(snapshot(warhead)[2], 0);

        ini_destroy(ini);
        delete_warhead(warhead);
    }
}
