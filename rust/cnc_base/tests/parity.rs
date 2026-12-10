// read off the shipped function, not guessed
//
// `REDALERT/BASE.CPP:60-540`, `BASE.H:40-124`, `TYPE.H:593-781`,
// `CELL.H:46,175,229`, `MAP.H:41,120-123`, `INI.CPP:130-159,808-829,
// 915-952,978-1020`, `CCINI.CPP:906-937`, `HDATA.CPP:404-420` and
// `COORD.CPP:66-77`. The map and the two type tables are the fixture; the
// module's own control flow is what these tests pin.

use cnc_base::{
    add_node, building_from_name, ini_get_houses, ini_get_int, ini_get_string, ini_set, load,
    mono_count, new_base, node, node_count, reset, save, set_building_type, set_occupier,
    set_overlapper, set_player_house, BaseClass, BaseNodeClass, DynamicVectorClass_BaseNodeClass_,
    HousesType_HOUSE_COUNT, HousesType_HOUSE_NONE, HousesType_HOUSE_USSR, RTTIType_RTTI_BUILDING,
    StructType_STRUCT_COUNT, StructType_STRUCT_GAP, StructType_STRUCT_NONE,
    StructType_STRUCT_POWER,
};

/// The fixture and the `strtok` cursor are process-global, so every test holds
/// this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn coord_for_cell(cell: i16) -> u32 {
    let x = (cell as u32) & 0x7F;
    let y = ((cell as u32) >> 7) & 0x7F;
    (y << 24) | (x << 8)
}

fn base_with_nodes(nodes: &[(i8, i16)]) -> BaseClass {
    let mut base = new_base();
    for (type_, cell) in nodes {
        add_node(&mut base, *type_, *cell);
    }
    base
}

#[test]
fn the_shipped_enumerations_are_pinned() {
    assert_eq!(RTTIType_RTTI_BUILDING, 5);
    assert_eq!(StructType_STRUCT_NONE, -1);
    assert_eq!(HousesType_HOUSE_NONE, -1);
    assert_eq!(HousesType_HOUSE_COUNT, 20);
    assert_eq!(StructType_STRUCT_COUNT, 84);
    assert_eq!(std::mem::size_of::<i16>(), 2);
    assert_eq!(std::mem::size_of::<u32>(), 4);
}

#[test]
fn base_node_comparisons_are_the_shipped_pairwise_tests() {
    let mut a = BaseNodeClass {
        Type: StructType_STRUCT_GAP,
        Cell: 10,
    };
    let same = BaseNodeClass {
        Type: StructType_STRUCT_GAP,
        Cell: 10,
    };
    let other = BaseNodeClass {
        Type: StructType_STRUCT_POWER,
        Cell: 10,
    };
    let other_cell = BaseNodeClass {
        Type: StructType_STRUCT_GAP,
        Cell: 11,
    };
    unsafe {
        assert_eq!(BaseNodeClass::operator_eq(&mut a, &same), 1);
        assert_eq!(BaseNodeClass::operator_eq(&mut a, &other), 0);
        assert_eq!(BaseNodeClass::operator_ne(&mut a, &same), 0);
        assert_eq!(BaseNodeClass::operator_ne(&mut a, &other_cell), 1);
        assert_eq!(BaseNodeClass::operator_gt(&mut a, &same), 1);
        assert_eq!(BaseNodeClass::operator_gt(&mut a, &other), 1);
    }
}

#[test]
fn the_node_list_keeps_the_shipped_insertion_order() {
    let _guard = serial();
    reset();
    let base = base_with_nodes(&[(StructType_STRUCT_GAP, 100), (StructType_STRUCT_POWER, 200)]);
    assert_eq!(node_count(&base), 2);
    assert_eq!(node(&base, 0).Type, StructType_STRUCT_GAP);
    assert_eq!(node(&base, 0).Cell, 100);
    assert_eq!(node(&base, 1).Type, StructType_STRUCT_POWER);
    assert_eq!(node(&base, 1).Cell, 200);
}

#[test]
fn get_node_matches_the_shipped_cell_and_building_tests() {
    let _guard = serial();
    reset();
    let mut base = base_with_nodes(&[(StructType_STRUCT_GAP, 100)]);
    unsafe {
        let by_cell = BaseClass::Get_Node_16(&mut base, 100);
        assert!(!by_cell.is_null());
        assert_eq!((*by_cell).Cell, 100);
        assert!(BaseClass::Get_Node_16(&mut base, 101).is_null());

        let by_index = BaseClass::Get_Node_15(&mut base, 0);
        assert_eq!(by_index, by_cell);
    }

    set_building_type(StructType_STRUCT_GAP, "GAP");
    let coord = coord_for_cell(100);
    let mut btype = cnc_base::BuildingTypeClass::default();
    btype.Type = StructType_STRUCT_GAP;
    let building = cnc_base::BuildingClass {
        Coord: coord,
        RTTI: RTTIType_RTTI_BUILDING,
        Class: &mut btype,
    };
    unsafe {
        let by_building = BaseClass::Get_Node_14(&mut base, &building);
        assert_eq!(by_building, BaseClass::Get_Node_15(&mut base, 0));
        assert_eq!(BaseClass::Is_Node(&mut base, &building), true);
    }
}

#[test]
fn get_building_scans_the_cell_and_its_overlappers() {
    let _guard = serial();
    reset();
    set_building_type(StructType_STRUCT_GAP, "GAP");
    let cell = 100i16;
    let coord = coord_for_cell(cell);
    set_occupier(cell, RTTIType_RTTI_BUILDING, StructType_STRUCT_POWER, coord);
    set_overlapper(
        cell,
        0,
        RTTIType_RTTI_BUILDING,
        StructType_STRUCT_GAP,
        coord,
    );

    let mut base = base_with_nodes(&[(StructType_STRUCT_GAP, cell)]);
    unsafe {
        assert_eq!(BaseClass::Is_Built(&base, 0), true);
        assert_eq!(
            BaseClass::Get_Building(&base, 0),
            BaseClass::Get_Building(&base, 0)
        );
        let building = BaseClass::Get_Building(&base, 0);
        assert!(!building.is_null());
        assert_eq!((*(*building).Class).Type, StructType_STRUCT_GAP);
    }

    // The type must match too: the same cell with a different node type is not
    // the node's building.
    let mut other = base_with_nodes(&[(StructType_STRUCT_NONE, cell)]);
    unsafe {
        assert_eq!(BaseClass::Is_Built(&other, 0), false);
        assert!(BaseClass::Get_Building(&other, 0).is_null());
    }
}

#[test]
fn next_buildable_returns_the_first_unbuilt_node() {
    let _guard = serial();
    reset();
    set_building_type(StructType_STRUCT_GAP, "GAP");
    let cell = 100i16;
    let coord = coord_for_cell(cell);
    set_occupier(cell, RTTIType_RTTI_BUILDING, StructType_STRUCT_GAP, coord);

    let mut base = base_with_nodes(&[
        (StructType_STRUCT_GAP, cell),
        (StructType_STRUCT_POWER, 200),
    ]);
    unsafe {
        let next = BaseClass::Next_Buildable(&mut base, StructType_STRUCT_NONE);
        assert_eq!(next, BaseClass::Get_Node_15(&mut base, 1));

        let next = BaseClass::Next_Buildable(&mut base, StructType_STRUCT_GAP);
        assert!(next.is_null());

        let next = BaseClass::Next_Buildable(&mut base, StructType_STRUCT_POWER);
        assert_eq!(next, BaseClass::Get_Node_15(&mut base, 1));
    }
}

#[test]
fn save_and_load_round_trip_the_shipped_words() {
    let _guard = serial();
    reset();
    set_building_type(StructType_STRUCT_GAP, "GAP");
    let mut base = base_with_nodes(&[(StructType_STRUCT_GAP, 100), (StructType_STRUCT_POWER, 200)]);
    base.House = HousesType_HOUSE_USSR;

    let mut buffer = vec![0u8; 4096];
    let written = save(&base, &mut buffer);
    assert!(written > 0);

    let mut loaded = new_base();
    assert_eq!(load(&mut loaded, &buffer[..written as usize]), true);
    assert_eq!(loaded.House, HousesType_HOUSE_USSR);
    assert_eq!(node_count(&loaded), 2);
    assert_eq!(node(&loaded, 0).Type, StructType_STRUCT_GAP);
    assert_eq!(node(&loaded, 0).Cell, 100);
    assert_eq!(node(&loaded, 1).Type, StructType_STRUCT_POWER);
    assert_eq!(node(&loaded, 1).Cell, 200);
}

#[test]
fn load_rejects_the_wrong_size_word() {
    let _guard = serial();
    reset();
    let mut base = new_base();
    let mut buffer = vec![0u8; 64];
    buffer[0..4].copy_from_slice(&1234i32.to_le_bytes());
    assert_eq!(load(&mut base, &buffer), false);
}

#[test]
fn read_ini_follows_the_shipped_player_count_and_entry_order() {
    let _guard = serial();
    reset();
    set_building_type(StructType_STRUCT_GAP, "GAP");
    set_building_type(StructType_STRUCT_POWER, "POWER");
    set_player_house(HousesType_HOUSE_USSR);
    ini_set("Base", "Player", "USSR");
    ini_set("Base", "Count", "2");
    ini_set("Base", "000", "GAP,100");
    ini_set("Base", "001", "POWER,200");

    let mut base = new_base();
    unsafe {
        let mut ini = cnc_base::CCINIClass {};
        BaseClass::Read_INI(&mut base, &mut ini);
    }
    assert_eq!(base.House, HousesType_HOUSE_USSR);
    assert_eq!(node_count(&base), 2);
    assert_eq!(node(&base, 0).Type, StructType_STRUCT_GAP);
    assert_eq!(node(&base, 0).Cell, 100);
    assert_eq!(node(&base, 1).Type, StructType_STRUCT_POWER);
    assert_eq!(node(&base, 1).Cell, 200);
    assert_eq!(mono_count(), 1);
}

#[test]
fn read_ini_defaults_the_house_to_the_local_player() {
    let _guard = serial();
    reset();
    set_player_house(HousesType_HOUSE_USSR);
    ini_set("Base", "Count", "0");

    let mut base = new_base();
    unsafe {
        let mut ini = cnc_base::CCINIClass {};
        BaseClass::Read_INI(&mut base, &mut ini);
    }
    assert_eq!(base.House, HousesType_HOUSE_USSR);
    assert_eq!(node_count(&base), 0);
}

#[test]
fn write_ini_writes_the_shipped_count_and_named_entries() {
    let _guard = serial();
    reset();
    set_building_type(StructType_STRUCT_GAP, "GAP");
    set_building_type(StructType_STRUCT_POWER, "POWER");
    let mut base = base_with_nodes(&[(StructType_STRUCT_GAP, 100), (StructType_STRUCT_POWER, 200)]);
    base.House = HousesType_HOUSE_USSR;
    unsafe {
        let mut ini = cnc_base::CCINIClass {};
        BaseClass::Write_INI(&mut base, &mut ini);
    }
    assert_eq!(ini_get_string("Base", "Player").as_deref(), Some("USSR"));
    assert_eq!(ini_get_int("Base", "Count", -1), 2);
    assert_eq!(ini_get_string("Base", "000").as_deref(), Some("GAP,100"));
    assert_eq!(ini_get_string("Base", "001").as_deref(), Some("POWER,200"));
}

#[test]
fn write_ini_clears_the_section_first_and_skips_house_none() {
    let _guard = serial();
    reset();
    ini_set("Base", "Player", "USSR");
    ini_set("Base", "Count", "9");
    ini_set("Base", "000", "GAP,100");

    let mut base = new_base();
    base.House = HousesType_HOUSE_NONE;
    unsafe {
        let mut ini = cnc_base::CCINIClass {};
        BaseClass::Write_INI(&mut base, &mut ini);
    }
    assert_eq!(ini_get_string("Base", "Player"), None);
    assert_eq!(ini_get_string("Base", "Count"), None);
    assert_eq!(ini_get_string("Base", "000"), None);
}

#[test]
fn the_ini_readers_keep_the_shipped_decimal_hex_and_trim_rules() {
    let _guard = serial();
    reset();
    ini_set("S", "decimal", "42");
    ini_set("S", "padded", "  43");
    ini_set("S", "dollar", "$1F");
    ini_set("S", "suffix", "2Ah");
    ini_set("S", "spaces", "  hello  ");
    ini_set("S", "house", "USSR");

    assert_eq!(ini_get_int("S", "decimal", -1), 42);
    assert_eq!(ini_get_int("S", "padded", -1), 43);
    assert_eq!(ini_get_int("S", "dollar", -1), 31);
    assert_eq!(ini_get_int("S", "suffix", -1), 42);
    assert_eq!(ini_get_int("S", "missing", -7), -7);
    assert_eq!(ini_get_string("S", "spaces").as_deref(), Some("hello"));
    assert_eq!(
        ini_get_houses("S", "house", HousesType_HOUSE_NONE),
        HousesType_HOUSE_USSR
    );
    assert_eq!(
        ini_get_houses("S", "missing", HousesType_HOUSE_NONE),
        HousesType_HOUSE_NONE
    );
}

#[test]
fn the_building_name_lookup_is_case_insensitive() {
    let _guard = serial();
    reset();
    set_building_type(StructType_STRUCT_GAP, "GAP");
    assert_eq!(building_from_name("gap"), StructType_STRUCT_GAP);
    assert_eq!(building_from_name("GAP"), StructType_STRUCT_GAP);
    assert_eq!(building_from_name("missing"), StructType_STRUCT_NONE);
}

#[test]
fn init_clears_the_house_and_the_node_list() {
    let _guard = serial();
    reset();
    let mut base = base_with_nodes(&[(StructType_STRUCT_GAP, 100)]);
    base.House = HousesType_HOUSE_USSR;
    unsafe {
        BaseClass::Init(&mut base);
    }
    assert_eq!(base.House, HousesType_HOUSE_NONE);
    assert_eq!(node_count(&base), 0);
}

#[test]
fn the_default_growth_keeps_adding_past_the_shipped_small_size() {
    let _guard = serial();
    reset();
    let mut base = new_base();
    for index in 0..64i16 {
        add_node(&mut base, StructType_STRUCT_GAP, index);
    }
    assert_eq!(node_count(&base), 64);
    // The fixture's fixed backing store refuses the sixty-fifth, matching the
    // shipped `Add`'s false answer when growth is unavailable.
    add_node(&mut base, StructType_STRUCT_GAP, 64);
    assert_eq!(node_count(&base), 64);
    assert_eq!(
        unsafe { DynamicVectorClass_BaseNodeClass_::Count(&base.Nodes) },
        64
    );
}
