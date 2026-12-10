// read off the shipped function, not guessed
//
// `REDALERT/WEAPON.CPP` is 109 own live lines and `REDALERT/WEAPON.H:47-120`
// is the shape they initialise. Every value below is the shipped spelling:
// `Burst(1)`, `Attack(0)`, `MaxSpeed(MPH_IMMOBILE)`, `ROF(0)`, `Range(0)`,
// `Sound(VOC_NONE)`, `Anim(ANIM_NONE)`, the two null pointers and the four
// false flags (`WEAPON.CPP:52-85`), and the INI keys
// `Supress`/`Burst`/`Damage`/`Speed`/`ROF`/`Range`/`Report`/`Anim`/`Camera`/
// `Charges`/`TurboBoost`/`Warhead`/`Projectile` (`WEAPON.CPP:204-234`). The
// enumerators are `DEFINES.H:2691-2749`, `:2758-2767`, `:2667-2683`,
// `:1336-1364`, `:1150-1164`, `:922-937`, `:3152-...`, `:2245-2343`; the heap
// boundary is the flattened `WEAPON_HEAP_CAPACITY`/`WEAPON_HEAP_SLOT` and the
// shipped `FixedIHeapClass::Free` returning `false` after a successful free
// (`HEAP.CPP:471-478`).

use cnc_weapon::{
    allowed_threats, armor_from_name, as_pointer, bullet_add, bullet_ptr, bullets_reset,
    delete_weapon, destruct_weapon, fixed, heap_capacity, heap_count, heap_id, heap_ptr,
    ini_destroy, ini_new, ini_put, init, is_wall_destroyer, name, new_weapon, read_ini, size,
    snapshot, warhead_add, warhead_ptr, warheads_reset, weapon_from_name, AnimType_ANIM_NONE,
    ArmorType_ARMOR_ALUMINUM, ArmorType_ARMOR_COUNT, ArmorType_ARMOR_FIRST, ArmorType_ARMOR_NONE,
    ArmorType_ARMOR_STEEL, ArmorType_ARMOR_WOOD, BulletType_BULLET_CANNON, BulletType_BULLET_COUNT,
    BulletType_BULLET_NONE, BulletType_BULLET_NUKE_DOWN, MPHType_MPH_IMMOBILE,
    MPHType_MPH_LIGHT_SPEED, MPHType_MPH_MEDIUM, ThreatType_THREAT_AIR, ThreatType_THREAT_BOATS,
    ThreatType_THREAT_BUILDINGS, ThreatType_THREAT_INFANTRY, ThreatType_THREAT_NORMAL,
    ThreatType_THREAT_VEHICLES, VocType_VOC_ACKNOWL, VocType_VOC_NONE, WarheadType_WARHEAD_COUNT,
    WarheadType_WARHEAD_HE, WarheadType_WARHEAD_NONE, WarheadType_WARHEAD_NUKE,
    WarheadType_WARHEAD_SA, WeaponTypeClass, WeaponType_WEAPON_ACK_ACK, WeaponType_WEAPON_COLT45,
    WeaponType_WEAPON_COUNT, WeaponType_WEAPON_NONE, WeaponType_WEAPON_REDEYE, SNAPSHOT_LEN,
};

// The heap and the foreign tables are process-global, so every test that
// constructs holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn fresh(name: &'static std::ffi::CStr) -> *mut WeaponTypeClass {
    let pointer = unsafe { new_weapon(name.as_ptr()) };
    assert!(!pointer.is_null(), "the heap refused {name:?}");
    pointer
}

/// Seed the foreign tables the INI readers scan, in enum order and with the
/// shipped `WEAPON.CPP`-reachable names.
unsafe fn seed_foreign_tables() {
    warheads_reset();
    let warheads: [(&'static std::ffi::CStr, bool); 8] = [
        (c"SA", false),
        (c"HE", false),
        (c"AP", false),
        (c"FIRE", false),
        (c"HP", false),
        (c"TESLA", false),
        (c"DOG", false),
        (c"NUKE", false),
    ];
    for (index, (name, wall)) in warheads.iter().enumerate() {
        warhead_add(index as i8, name.as_ptr(), *wall);
    }

    bullets_reset();
    let bullets: [&'static std::ffi::CStr; 18] = [
        c"INVISIBLE",
        c"CANNON",
        c"ACK",
        c"TORPEDO",
        c"FROG",
        c"HEAT",
        c"LASER",
        c"LOBBED",
        c"BOMBLET",
        c"BALLISTIC",
        c"PARACHUTE",
        c"FIREBALL",
        c"DOG",
        c"CATAPULT",
        c"AAMISSILE",
        c"GPS",
        c"NUKEUP",
        c"NUKEDOWN",
    ];
    for (index, name) in bullets.iter().enumerate() {
        bullet_add(index as i8, name.as_ptr(), false, false);
    }
}

#[test]
fn the_enumerators_are_the_shipped_ones() {
    assert_eq!(WeaponType_WEAPON_NONE, -1);
    assert_eq!(WeaponType_WEAPON_COLT45, 0);
    assert_eq!(WeaponType_WEAPON_REDEYE, 34);
    assert_eq!(WeaponType_WEAPON_COUNT, 35);

    assert_eq!(BulletType_BULLET_NONE, -1);
    assert_eq!(BulletType_BULLET_CANNON, 1);
    assert_eq!(BulletType_BULLET_NUKE_DOWN, 17);
    assert_eq!(BulletType_BULLET_COUNT, 18);

    assert_eq!(ArmorType_ARMOR_NONE, 0);
    assert_eq!(ArmorType_ARMOR_WOOD, 1);
    assert_eq!(ArmorType_ARMOR_ALUMINUM, 2);
    assert_eq!(ArmorType_ARMOR_STEEL, 3);
    assert_eq!(ArmorType_ARMOR_COUNT, 5);
    assert_eq!(ArmorType_ARMOR_FIRST, 0);

    assert_eq!(WarheadType_WARHEAD_NONE, -1);
    assert_eq!(WarheadType_WARHEAD_SA, 0);
    assert_eq!(WarheadType_WARHEAD_HE, 1);
    assert_eq!(WarheadType_WARHEAD_NUKE, 7);
    assert_eq!(WarheadType_WARHEAD_COUNT, 8);

    assert_eq!(MPHType_MPH_IMMOBILE, 0);
    assert_eq!(MPHType_MPH_MEDIUM, 18);
    assert_eq!(MPHType_MPH_LIGHT_SPEED, 255);

    assert_eq!(ThreatType_THREAT_NORMAL, 0);
    assert_eq!(ThreatType_THREAT_AIR, 4);
    assert_eq!(ThreatType_THREAT_INFANTRY, 8);
    assert_eq!(ThreatType_THREAT_VEHICLES, 16);
    assert_eq!(ThreatType_THREAT_BUILDINGS, 32);
    assert_eq!(ThreatType_THREAT_BOATS, 128);

    assert_eq!(VocType_VOC_NONE, -1);
    assert_eq!(VocType_VOC_ACKNOWL, 5);
    assert_eq!(AnimType_ANIM_NONE, -1);
}

#[test]
fn the_layout_fits_the_pinned_heap_slot() {
    // `WEAPON.H:47-120`: int, pointer, four one-bit flags, the rest as
    // declared; 64 bytes on this host, inside a 128-byte heap slot.
    assert_eq!(size(), 64);
    assert_eq!(std::mem::size_of::<fixed>(), 4);
    assert_eq!(heap_capacity(), 64);
    assert_eq!(cnc_weapon::anon_12_WEAPON_HEAP_SLOT, 128);
}

#[test]
fn the_constructor_is_the_shipped_initialiser() {
    let _serial = serial();
    init();
    cnc_weapon::free_all();

    let weapon = fresh(c"COLT45");
    let values = unsafe { snapshot(weapon) };
    assert_eq!(values.len(), SNAPSHOT_LEN);
    assert_eq!(values[0], 0, "ID");
    // The shipped initialiser list omits IsTurboBoosted; the heap's memset is
    // the only writer before construction.
    assert_eq!(values[1], 0, "IsTurboBoosted");
    assert_eq!(&values[2..5], &[0, 0, 0], "the three false flags");
    assert_eq!(values[5], 1, "Burst");
    assert_eq!(values[6], -1, "Bullet is null");
    assert_eq!(values[7], 0, "Attack");
    assert_eq!(values[8], MPHType_MPH_IMMOBILE as i64, "MaxSpeed");
    assert_eq!(values[9], -1, "WarheadPtr is null");
    assert_eq!(values[10], 0, "ROF");
    assert_eq!(values[11], 0, "Range");
    assert_eq!(values[12], VocType_VOC_NONE as i64, "Sound");
    assert_eq!(values[13], AnimType_ANIM_NONE as i64, "Anim");

    unsafe {
        assert_eq!(std::ffi::CStr::from_ptr(name(weapon)), c"COLT45", "Name");
        delete_weapon(weapon);
    }
}

#[test]
fn the_destructor_nulls_the_three_pointers() {
    let _serial = serial();
    init();
    cnc_weapon::free_all();
    unsafe {
        warheads_reset();
        warhead_add(WarheadType_WARHEAD_SA, c"SA".as_ptr(), false);
        bullets_reset();
        bullet_add(BulletType_BULLET_CANNON, c"CANNON".as_ptr(), false, false);

        let weapon = fresh(c"COLT45");
        (*weapon).WarheadPtr = warhead_ptr(0) as *const _;
        (*weapon).Bullet = bullet_ptr(0) as *const _;
        assert_eq!(snapshot(weapon)[9], 0, "warhead attached");
        assert_eq!(snapshot(weapon)[6], BulletType_BULLET_CANNON as i64);

        destruct_weapon(weapon);
        let values = snapshot(weapon);
        assert!(name(weapon).is_null(), "IniName cleared");
        assert_eq!(values[6], -1, "Bullet cleared");
        assert_eq!(values[9], -1, "WarheadPtr cleared");
        delete_weapon(weapon);
    }
}

#[test]
fn the_heap_hands_out_consecutive_ids_and_maps_them_back() {
    let _serial = serial();
    init();
    cnc_weapon::free_all();

    let first = fresh(c"COLT45");
    let second = fresh(c"RIFLE");
    let third = fresh(c"FLAMER");
    assert_eq!(heap_count(), 3);
    unsafe {
        assert_eq!(heap_id(first), 0);
        assert_eq!(heap_id(second), 1);
        assert_eq!(heap_id(third), 2);
        assert_eq!(heap_ptr(0), first);
        assert_eq!(heap_ptr(1), second);
        assert_eq!(heap_ptr(2), third);

        assert_eq!(as_pointer(WeaponType_WEAPON_COLT45), first);
        assert_eq!(as_pointer(WeaponType_WEAPON_ACK_ACK), second);
        assert_eq!(as_pointer(WeaponType_WEAPON_NONE), std::ptr::null_mut());

        delete_weapon(first);
        delete_weapon(second);
        delete_weapon(third);
    }
    assert_eq!(heap_count(), 0);
}

#[test]
fn a_freed_slot_is_reused_from_the_lowest_index() {
    let _serial = serial();
    init();
    cnc_weapon::free_all();

    let first = fresh(c"COLT45");
    let second = fresh(c"ACK");
    let third = fresh(c"VULCAN");
    unsafe { delete_weapon(second) };
    assert_eq!(heap_count(), 2);

    // The tail shifts down as `DynamicVectorClass::Delete` does, and the next
    // allocation reuses the lowest free flag.
    unsafe {
        assert_eq!(heap_ptr(0), first);
        assert_eq!(heap_ptr(1), third);
    }
    let fourth = fresh(c"MAVERICK");
    assert_eq!(unsafe { heap_id(fourth) }, 1);
    unsafe {
        assert_eq!(heap_ptr(2), fourth);
        delete_weapon(first);
        delete_weapon(third);
        delete_weapon(fourth);
    }
    assert_eq!(heap_count(), 0);
}

#[test]
fn an_absent_section_leaves_the_weapon_untouched() {
    let _serial = serial();
    init();
    cnc_weapon::free_all();

    let weapon = fresh(c"COLT45");
    let ini = ini_new();
    unsafe {
        ini_put(ini, c"OTHER".as_ptr(), c"Burst".as_ptr(), c"9".as_ptr());
        assert!(!read_ini(weapon, ini));
        let values = snapshot(weapon);
        assert_eq!(values[5], 1, "Burst untouched");
        assert_eq!(values[7], 0, "Attack untouched");
        ini_destroy(ini);
        delete_weapon(weapon);
    }
}

#[test]
fn read_ini_reads_every_shipped_key() {
    let _serial = serial();
    init();
    cnc_weapon::free_all();

    unsafe { seed_foreign_tables() };

    let weapon = fresh(c"COLT45");
    let ini = ini_new();
    unsafe {
        ini_put(
            ini,
            c"COLT45".as_ptr(),
            c"Supress".as_ptr(),
            c"yes".as_ptr(),
        );
        ini_put(ini, c"COLT45".as_ptr(), c"Burst".as_ptr(), c"3".as_ptr());
        ini_put(ini, c"COLT45".as_ptr(), c"Damage".as_ptr(), c"7".as_ptr());
        ini_put(ini, c"COLT45".as_ptr(), c"Speed".as_ptr(), c"50".as_ptr());
        ini_put(ini, c"COLT45".as_ptr(), c"ROF".as_ptr(), c"9".as_ptr());
        ini_put(ini, c"COLT45".as_ptr(), c"Range".as_ptr(), c"1.5".as_ptr());
        ini_put(
            ini,
            c"COLT45".as_ptr(),
            c"Report".as_ptr(),
            c"ACKNO".as_ptr(),
        );
        ini_put(
            ini,
            c"COLT45".as_ptr(),
            c"Anim".as_ptr(),
            c"FBALL1".as_ptr(),
        );
        ini_put(ini, c"COLT45".as_ptr(), c"Camera".as_ptr(), c"yes".as_ptr());
        ini_put(ini, c"COLT45".as_ptr(), c"Charges".as_ptr(), c"1".as_ptr());
        ini_put(
            ini,
            c"COLT45".as_ptr(),
            c"TurboBoost".as_ptr(),
            c"yes".as_ptr(),
        );
        ini_put(ini, c"COLT45".as_ptr(), c"Warhead".as_ptr(), c"HE".as_ptr());
        ini_put(
            ini,
            c"COLT45".as_ptr(),
            c"Projectile".as_ptr(),
            c"CANNON".as_ptr(),
        );
        assert!(read_ini(weapon, ini));

        let values = snapshot(weapon);
        assert_eq!(values[0], 0, "ID");
        assert_eq!(values[1], 1, "TurboBoost");
        assert_eq!(values[2], 1, "Supress");
        assert_eq!(values[3], 1, "Camera");
        assert_eq!(values[4], 1, "Charges");
        assert_eq!(values[5], 3, "Burst");
        assert_eq!(values[6], BulletType_BULLET_CANNON as i64, "Projectile");
        assert_eq!(values[7], 7, "Damage");
        // `Get_MPHType` scales 50 through `_Scale_To_256`.
        assert_eq!(values[8], 128, "Speed 50 -> 128");
        assert_eq!(values[9], WarheadType_WARHEAD_HE as i64, "Warhead");
        assert_eq!(values[10], 9, "ROF");
        // `Get_Lepton` reads a fixed and multiplies by CELL_LEPTON_W.
        assert_eq!(values[11], 384, "Range 1.5 -> 384");
        assert_eq!(values[12], VocType_VOC_ACKNOWL as i64, "Report ACKNO");
        // `Anim_From_Name` is compiled out without VIC.
        assert_eq!(values[13], AnimType_ANIM_NONE as i64, "Anim");

        ini_destroy(ini);
        delete_weapon(weapon);
    }
}

#[test]
fn the_typed_defaults_are_the_shipped_ones() {
    let _serial = serial();
    init();
    cnc_weapon::free_all();

    let weapon = fresh(c"COLT45");
    unsafe {
        (*weapon).MaxSpeed = MPHType_MPH_MEDIUM;
        (*weapon).Range = 0;
    }
    let ini = ini_new();
    unsafe {
        ini_put(ini, c"COLT45".as_ptr(), c"Supress".as_ptr(), c"no".as_ptr());
        assert!(read_ini(weapon, ini));
        let values = snapshot(weapon);
        // `Get_MPHType`'s absent key: ((18 * 100) / 256) = 7, scaled to 17.
        assert_eq!(values[8], 17, "MPH_MEDIUM's shipped round trip");
        assert_eq!(values[11], 0, "Range default");
        assert_eq!(values[12], VocType_VOC_NONE as i64, "Sound default");
        assert_eq!(values[13], AnimType_ANIM_NONE as i64, "Anim default");
        ini_destroy(ini);
        delete_weapon(weapon);
    }
}

#[test]
fn allowed_threats_reads_the_two_bullet_flags() {
    let _serial = serial();
    init();
    cnc_weapon::free_all();

    unsafe {
        bullets_reset();
        bullet_add(BulletType_BULLET_CANNON, c"AIR".as_ptr(), true, false);
        bullet_add(BulletType_BULLET_CANNON, c"GROUND".as_ptr(), false, true);
        bullet_add(BulletType_BULLET_CANNON, c"BOTH".as_ptr(), true, true);
        bullet_add(BulletType_BULLET_CANNON, c"NONE".as_ptr(), false, false);

        let weapon = fresh(c"COLT45");
        (*weapon).Bullet = bullet_ptr(0) as *const _;
        assert_eq!(allowed_threats(weapon), ThreatType_THREAT_AIR);
        (*weapon).Bullet = bullet_ptr(1) as *const _;
        assert_eq!(
            allowed_threats(weapon) as u16,
            (ThreatType_THREAT_INFANTRY
                | ThreatType_THREAT_VEHICLES
                | ThreatType_THREAT_BOATS
                | ThreatType_THREAT_BUILDINGS) as u16
        );
        (*weapon).Bullet = bullet_ptr(2) as *const _;
        assert_eq!(allowed_threats(weapon) as u16, 188);
        (*weapon).Bullet = bullet_ptr(3) as *const _;
        assert_eq!(allowed_threats(weapon), ThreatType_THREAT_NORMAL);
        delete_weapon(weapon);
    }
}

#[test]
fn is_wall_destroyer_reads_the_warhead_flag() {
    let _serial = serial();
    init();
    cnc_weapon::free_all();

    unsafe {
        warheads_reset();
        warhead_add(WarheadType_WARHEAD_SA, c"SA".as_ptr(), true);
        warhead_add(WarheadType_WARHEAD_HE, c"HE".as_ptr(), false);

        let weapon = fresh(c"COLT45");
        (*weapon).WarheadPtr = warhead_ptr(0) as *const _;
        assert!(is_wall_destroyer(weapon));
        (*weapon).WarheadPtr = warhead_ptr(1) as *const _;
        assert!(!is_wall_destroyer(weapon));
        (*weapon).WarheadPtr = std::ptr::null();
        assert!(!is_wall_destroyer(weapon));
        delete_weapon(weapon);
    }
}

#[test]
fn the_two_name_lookups_are_the_shipped_scans() {
    let _serial = serial();
    init();
    cnc_weapon::free_all();

    let _first = fresh(c"COLT45");
    let _second = fresh(c"RIFLE");
    unsafe {
        assert_eq!(
            weapon_from_name(c"colt45".as_ptr()),
            WeaponType_WEAPON_COLT45,
            "case-insensitive, first entry"
        );
        assert_eq!(
            weapon_from_name(c"rifle".as_ptr()),
            WeaponType_WEAPON_ACK_ACK,
            "the heap ID maps back through the enum"
        );
        assert_eq!(
            weapon_from_name(c"UNKNOWN".as_ptr()),
            WeaponType_WEAPON_NONE
        );
        assert_eq!(weapon_from_name(std::ptr::null()), WeaponType_WEAPON_NONE);

        assert_eq!(armor_from_name(c"none".as_ptr()), ArmorType_ARMOR_NONE);
        assert_eq!(armor_from_name(c"wood".as_ptr()), ArmorType_ARMOR_WOOD);
        assert_eq!(armor_from_name(c"LIGHT".as_ptr()), ArmorType_ARMOR_ALUMINUM);
        assert_eq!(armor_from_name(c"heavy".as_ptr()), ArmorType_ARMOR_STEEL);
        assert_eq!(
            armor_from_name(c"concrete".as_ptr()),
            cnc_weapon::ArmorType_ARMOR_CONCRETE
        );
        assert_eq!(armor_from_name(c"UNKNOWN".as_ptr()), ArmorType_ARMOR_NONE);
        assert_eq!(armor_from_name(std::ptr::null()), ArmorType_ARMOR_NONE);
    }
}

#[test]
fn a_second_read_replaces_the_first() {
    let _serial = serial();
    init();
    cnc_weapon::free_all();

    let weapon = fresh(c"COLT45");
    let ini = ini_new();
    unsafe {
        ini_put(ini, c"COLT45".as_ptr(), c"Burst".as_ptr(), c"5".as_ptr());
        assert!(read_ini(weapon, ini));
        assert_eq!(snapshot(weapon)[5], 5);

        ini_put(ini, c"COLT45".as_ptr(), c"Burst".as_ptr(), c"7".as_ptr());
        ini_put(ini, c"COLT45".as_ptr(), c"Damage".as_ptr(), c"9".as_ptr());
        assert!(read_ini(weapon, ini));
        let values = snapshot(weapon);
        assert_eq!(values[5], 7, "replaced Burst");
        assert_eq!(values[7], 9, "new Damage");
        ini_destroy(ini);
        delete_weapon(weapon);
    }
}
