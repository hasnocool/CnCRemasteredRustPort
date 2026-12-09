//! Parity tests for the Tiberian Dawn `BaseClass` translation.
//!
//! Every expectation is read off `TIBERIANDAWN/BASE.CPP` and the shipped
//! headers: the enumeration values, the INI formats, the load/save order, the
//! lookup tests and the two node operators. The differential harness
//! (`cpp/harness/base_td_diff.cpp`) runs the same cases against the shipped
//! bodies; these tests pin the Rust side alone.

use std::ffi::c_char;
use std::sync::{Mutex, MutexGuard};

use cnc_base_td::*;

static LOCK: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn ini_buffer(text: &str) -> Vec<u8> {
    let mut buffer = vec![0u8; 4096];
    buffer[..text.len()].copy_from_slice(text.as_bytes());
    buffer
}

fn buffer_text(buffer: &[u8]) -> &str {
    let end = buffer.iter().position(|b| *b == 0).unwrap_or(buffer.len());
    std::str::from_utf8(&buffer[..end]).unwrap()
}

fn nodes(base: &mut Base) -> Vec<(i32, u32)> {
    (0..base.node_count())
        .map(|index| (base.node(index).0 as i32, base.node(index).1))
        .collect()
}

// `DEFINES.H:812-892`, `655-670`, `193-220`, and `MiscAsm.cpp:875-884`.
#[test]
fn the_enumerations_and_coord_cell_are_the_shipped_ones() {
    assert_eq!(STRUCT_NONE as i32, -1);
    assert_eq!(STRUCT_WEAP as i32, 0);
    assert_eq!(STRUCT_POWER as i32, 12);
    assert_eq!(STRUCT_COUNT_TYPE as i32, 65);
    assert_eq!(HOUSE_NONE as i32, -1);
    assert_eq!(HOUSE_GOOD as i32, 0);
    assert_eq!(HOUSE_BAD as i32, 1);
    assert_eq!(RTTI_BUILDING as i32, 7);
    assert_eq!(cnc_base_td_coord_cell(0), 0);
    assert_eq!(cnc_base_td_coord_cell(0x0000_0100), 1);
    assert_eq!(cnc_base_td_coord_cell(0x0000_0200), 2);
    assert_eq!(cnc_base_td_coord_cell(0x0400_0000), 1);
    assert_eq!(cnc_base_td_coord_cell(0x0400_0100), 1);
}

// `BASE.CPP:65-110`.
#[test]
fn the_node_operators_are_the_shipped_ones() {
    assert_eq!(cnc_base_td_node_eq(0, 0x100, 0, 0x100), 1);
    assert_eq!(cnc_base_td_node_eq(0, 0x100, 1, 0x100), 0);
    assert_eq!(cnc_base_td_node_eq(0, 0x100, 0, 0x200), 0);
    assert_eq!(cnc_base_td_node_ne(0, 0x100, 1, 0x100), 1);
    assert_eq!(cnc_base_td_node_ne(0, 0x100, 0, 0x100), 0);
    assert_eq!(cnc_base_td_node_gt(0, 0x100, 0, 0x100), 1);
    assert_eq!(cnc_base_td_node_gt(5, 1, 0, 0), 1);
}

// `BASE.CPP:133-181`: the human player's house is inverted.
#[test]
fn read_ini_inverts_the_player_house_and_reads_the_nodes() {
    let _guard = serial();
    let mut base = Base::new();
    let mut buffer = ini_buffer(
        "[BASIC]\r\nPlayer=GoodGuy\r\n[Base]\r\nCount=3\r\n\
         000=WEAP,1234\r\n001=NUKE,5678\r\n002=GTWR,9012\r\n",
    );
    base.read_ini(buffer.as_mut_ptr() as *mut c_char);
    assert_eq!(base.house() as i32, HOUSE_BAD as i32);
    assert_eq!(
        nodes(&mut base),
        vec![(STRUCT_WEAP as i32, 1234), (STRUCT_POWER as i32, 5678),
             (STRUCT_GTOWER as i32, 9012)]
    );

    let mut fresh = Base::new();
    let mut buffer = ini_buffer(
        "[BASIC]\r\nPlayer=BadGuy\r\n[Base]\r\nCount=1\r\n000=WEAP,42\r\n",
    );
    fresh.read_ini(buffer.as_mut_ptr() as *mut c_char);
    assert_eq!(fresh.house() as i32, HOUSE_GOOD as i32);
    assert_eq!(nodes(&mut fresh), vec![(STRUCT_WEAP as i32, 42)]);
}

// `BASE.CPP:204-232`.
#[test]
fn write_ini_writes_the_count_and_the_type_names() {
    let _guard = serial();
    let mut base = Base::new();
    base.set_house(HOUSE_BAD);
    base.add_node(STRUCT_WEAP, 1234);
    base.add_node(STRUCT_POWER, 5678);
    let mut buffer = ini_buffer("[BASIC]\r\nPlayer=GoodGuy\r\n[Base]\r\nCount=9\r\n000=OLD,1\r\n");
    base.write_ini(buffer.as_mut_ptr() as *mut c_char);
    let text = buffer_text(&buffer);
    assert!(text.contains("Count=2"), "{}", text);
    assert!(text.contains("000=WEAP,1234"), "{}", text);
    assert!(text.contains("001=NUKE,5678"), "{}", text);
    assert!(!text.contains("OLD"), "{}", text);

    let mut reloaded = Base::new();
    reloaded.read_ini(buffer.as_mut_ptr() as *mut c_char);
    let expected = nodes(&mut base);
    assert_eq!(nodes(&mut reloaded), expected);
}

// `BASE.CPP:250-344`.
#[test]
fn save_and_load_round_trip_the_house_and_the_nodes() {
    let _guard = serial();
    let mut base = Base::new();
    base.set_house(HOUSE_BAD);
    base.add_node(STRUCT_WEAP, 1234);
    base.add_node(STRUCT_POWER, 5678);
    let mut buffer = vec![0u8; 4096];
    let written = base.save(&mut buffer);
    assert!(written > 0);
    assert_eq!(
        i32::from_le_bytes(buffer[0..4].try_into().unwrap()),
        std::mem::size_of::<BaseClass>() as i32
    );

    let mut loaded = Base::new();
    assert!(loaded.load(&mut buffer[..written as usize]));
    assert_eq!(loaded.house(), base.house());
    let expected = nodes(&mut base);
    assert_eq!(nodes(&mut loaded), expected);
}

#[test]
fn load_rejects_a_wrong_class_size() {
    let _guard = serial();
    let mut base = Base::new();
    base.add_node(STRUCT_WEAP, 1234);
    let mut buffer = vec![0u8; 4096];
    let written = base.save(&mut buffer);
    assert!(written > 0);

    buffer[0] ^= 0x01;
    let mut loaded = Base::new();
    assert!(!loaded.load(&mut buffer[..written as usize]));

    let mut truncated = vec![0u8; 4];
    assert!(!loaded.load(&mut truncated));
}

// `BASE.CPP:387-416`.
#[test]
fn get_building_finds_the_cell_building_and_the_overlappers() {
    let _guard = serial();
    let coord = 0x0000_0100u32; // cell 1
    let mut base = Base::new();
    base.add_node(STRUCT_WEAP, coord);

    let building = unsafe { cnc_base_td_building_new(STRUCT_WEAP as i32, coord, 77) };
    unsafe {
        cnc_base_td_map_clear();
        cnc_base_td_map_set_building(1, building);
    }
    assert!(base.is_built(0));
    assert_eq!(base.building_id(0), 77);

    unsafe {
        cnc_base_td_map_set_building(1, std::ptr::null_mut());
        cnc_base_td_map_set_overlapper(1, 0, building as *mut ObjectClass);
    }
    assert_eq!(base.building_id(0), 77);

    unsafe { cnc_base_td_building_destroy(building) };
    unsafe { cnc_base_td_map_clear() };
}

#[test]
fn get_building_rejects_the_wrong_coord_rtti_or_type() {
    let _guard = serial();
    let coord = 0x0000_0100u32; // cell 1
    let mut base = Base::new();
    base.add_node(STRUCT_WEAP, coord);

    let wrong_coord = unsafe {
        cnc_base_td_building_new(STRUCT_WEAP as i32, 0x0000_0200, 1)
    };
    let wrong_type = unsafe {
        cnc_base_td_building_new(STRUCT_POWER as i32, coord, 2)
    };
    let wrong_rtti = unsafe { cnc_base_td_object_new(RTTI_UNIT as i32, coord) };

    unsafe {
        cnc_base_td_map_clear();
        cnc_base_td_map_set_building(1, wrong_coord);
    }
    assert_eq!(base.building_id(0), -1);

    unsafe {
        cnc_base_td_map_set_building(1, wrong_type);
    }
    assert_eq!(base.building_id(0), -1);

    unsafe {
        cnc_base_td_map_set_building(1, std::ptr::null_mut());
        cnc_base_td_map_set_overlapper(1, 0, wrong_rtti);
    }
    assert_eq!(base.building_id(0), -1);

    unsafe {
        cnc_base_td_building_destroy(wrong_coord);
        cnc_base_td_building_destroy(wrong_type);
        cnc_base_td_object_destroy(wrong_rtti);
        cnc_base_td_map_clear();
    }
}

// `BASE.CPP:434-467`.
#[test]
fn get_node_and_is_node_match_the_type_and_the_coord() {
    let _guard = serial();
    let mut base = Base::new();
    base.add_node(STRUCT_WEAP, 0x100);
    base.add_node(STRUCT_POWER, 0x200);

    let good = unsafe { cnc_base_td_building_new(STRUCT_POWER as i32, 0x200, 9) };
    let wrong_coord = unsafe { cnc_base_td_building_new(STRUCT_POWER as i32, 0x300, 10) };
    let wrong_type = unsafe { cnc_base_td_building_new(STRUCT_WEAP as i32, 0x200, 11) };

    assert!(base.is_node(good));
    assert_eq!(base.node_index(good), 1);
    assert!(!base.is_node(wrong_coord));
    assert_eq!(base.node_index(wrong_coord), -1);
    assert!(!base.is_node(wrong_type));
    assert_eq!(base.node_index(wrong_type), -1);

    unsafe {
        cnc_base_td_building_destroy(good);
        cnc_base_td_building_destroy(wrong_coord);
        cnc_base_td_building_destroy(wrong_type);
    }
}

// `BASE.CPP:488-521`.
#[test]
fn next_buildable_skips_the_built_holes() {
    let _guard = serial();
    let mut base = Base::new();
    base.add_node(STRUCT_WEAP, 0x100); // cell 1
    base.add_node(STRUCT_WEAP, 0x200); // cell 2
    base.add_node(STRUCT_POWER, 0x300); // cell 3

    let built = unsafe { cnc_base_td_building_new(STRUCT_WEAP as i32, 0x100, 1) };
    unsafe {
        cnc_base_td_map_clear();
        cnc_base_td_map_set_building(1, built);
    }

    assert_eq!(base.next_buildable_index(STRUCT_NONE), 1);
    assert_eq!(base.next_buildable_index(STRUCT_WEAP), 1);
    assert_eq!(base.next_buildable_index(STRUCT_POWER), 2);
    assert_eq!(base.next_buildable_index(STRUCT_GTOWER), -1);

    let second = unsafe { cnc_base_td_building_new(STRUCT_WEAP as i32, 0x200, 2) };
    let third = unsafe { cnc_base_td_building_new(STRUCT_POWER as i32, 0x300, 3) };
    unsafe {
        cnc_base_td_map_set_building(2, second);
        cnc_base_td_map_set_building(3, third);
    }
    assert_eq!(base.next_buildable_index(STRUCT_NONE), -1);

    unsafe {
        cnc_base_td_building_destroy(built);
        cnc_base_td_building_destroy(second);
        cnc_base_td_building_destroy(third);
        cnc_base_td_map_clear();
    }
}

// `BDATA.CPP:4203-4213` and `HDATA.CPP:266-276`.
#[test]
fn the_name_lookups_are_case_insensitive() {
    let _guard = serial();
    assert_eq!(
        unsafe { cnc_base_td_building_from_name(c"WEAP".as_ptr()) },
        STRUCT_WEAP as i32
    );
    assert_eq!(
        unsafe { cnc_base_td_building_from_name(c"weap".as_ptr()) },
        STRUCT_WEAP as i32
    );
    assert_eq!(
        unsafe { cnc_base_td_building_from_name(c"NUKE".as_ptr()) },
        STRUCT_POWER as i32
    );
    assert_eq!(
        unsafe { cnc_base_td_building_from_name(c"NOPE".as_ptr()) },
        STRUCT_NONE as i32
    );
    assert_eq!(
        unsafe { cnc_base_td_house_from_name(c"GoodGuy".as_ptr()) },
        HOUSE_GOOD as i32
    );
    assert_eq!(
        unsafe { cnc_base_td_house_from_name(c"badguy".as_ptr()) },
        HOUSE_BAD as i32
    );
    assert_eq!(
        unsafe { cnc_base_td_house_from_name(c"Nope".as_ptr()) },
        HOUSE_NONE as i32
    );
    assert_eq!(
        unsafe { cnc_base_td_building_ini_name(STRUCT_WEAP as i32) },
        c"WEAP".as_ptr()
    );
}
