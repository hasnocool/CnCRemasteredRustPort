// Parity tests for TIBERIANDAWN/CONST.CPP.
//
// Every expectation here is read off the shipped source, with the line cited.
// The shipped file is data only, so the tests are the table boundaries, the
// two type-class rows and the layouts the game indexes.
use cnc_const_td::*;

#[test]
fn the_source_names_are_the_eleven_shipped_strings() {
    // CONST.CPP:38-51.
    assert_eq!(SOURCE_COUNT, 11);
    assert_eq!(source_name(0), Some("North"));
    assert_eq!(source_name(1), Some("East"));
    assert_eq!(source_name(4), Some("Shipping"));
    assert_eq!(source_name(9), Some("HomeBase"));
    assert_eq!(source_name(10), Some("Ocean"));
    assert_eq!(source_name(11), None);
}

#[test]
fn the_stopping_offsets_are_the_shipped_five() {
    // CONST.CPP:59-65.
    assert_eq!(stopping_coord_abs(),
               &[0x00800080, 0x00400040, 0x004000C0, 0x00C00040, 0x00C000C0]);
}

#[test]
fn the_weapon_table_is_the_shipped_twenty_five_rows() {
    // CONST.CPP:73-107 (PETROGLYPH_EXAMPLE_MOD is not defined).
    assert_eq!(WEAPON_COUNT, 25);
    let w = weapons();
    assert_eq!(w[0].Fires, 0); // BULLET_SNIPER
    assert_eq!(w[0].Attack, 125);
    assert_eq!(w[0].ROF, 40);
    assert_eq!(w[0].Range, 0x0580);
    assert_eq!(w[0].Sound, 57); // VOC_SNIPER
    assert_eq!(w[0].Anim, -1); // ANIM_NONE

    // WEAPON_155MM uses VOC_TANK1 (65) and the muzzle flash (34).
    assert_eq!(w[15].Fires, 3); // BULLET_HE
    assert_eq!(w[15].Attack, 150);
    assert_eq!(w[15].Sound, 65);
    assert_eq!(w[15].Anim, 34);

    let last = w[WEAPON_COUNT - 1];
    assert_eq!(last.Fires, 18); // BULLET_TREXBITE
    assert_eq!(last.Attack, 155);
    assert_eq!(last.ROF, 30);
    assert_eq!(last.Range, 0x0180);
    assert_eq!(last.Sound, 106); // VOC_DINOATK1
    assert_eq!(last.Anim, -1);
}

#[test]
fn the_warhead_table_is_the_shipped_twelve_rows() {
    // CONST.CPP:111-124.
    assert_eq!(WARHEAD_COUNT, 12);
    let w = warheads();
    assert_eq!(w[0].SpreadFactor, 2);
    assert!(!w[0].IsWallDestroyer && !w[0].IsWoodDestroyer);
    assert!(!w[0].IsTiberiumDestroyer);
    assert_eq!(w[0].Modifier, [0x100, 0x80, 0x90, 0x40, 0x40]);

    // WARHEAD_SA vs WARHEAD_HE: the HE row does destroy all three.
    assert!(w[1].IsWallDestroyer && w[1].IsWoodDestroyer);
    assert!(w[1].IsTiberiumDestroyer);
    assert_eq!(w[1].Modifier, [0xE0, 0xC0, 0x90, 0x40, 0x100]);

    let last = w[WARHEAD_COUNT - 1];
    assert_eq!(last.SpreadFactor, 1);
    assert!(last.IsWallDestroyer && last.IsWoodDestroyer);
    assert!(!last.IsTiberiumDestroyer);
    assert_eq!(last.Modifier, [0x100, 0xC0, 0x80, 0x20, 0x08]);
}

#[test]
fn the_pixel_and_facing_tables_are_the_shipped_values() {
    // CONST.CPP:132-139, :173-183, :201-211.
    assert_eq!(pixel2lepton()[0], 0x00);
    assert_eq!(pixel2lepton()[9], 0x60);
    assert_eq!(pixel2lepton()[23], 0xF5);
    assert_eq!(facing8()[0], 0);
    assert_eq!(facing8()[16], 1);
    assert_eq!(facing8()[128], 4);
    assert_eq!(facing8()[255], 0);
    assert_eq!(facing32()[0], 0);
    assert_eq!(facing32()[128], 16);
    assert_eq!(facing32()[255], 0);
}

#[test]
fn the_adjacent_offsets_use_the_tiberian_dawn_cell_width() {
    // CONST.CPP:144-162; DEFINES.H:269-275 pins MAP_CELL_W to 64.
    assert_eq!(MAP_CELL_W, 64);
    assert_eq!(adjacent_cell(), &[-64, -63, 1, 65, 64, 63, -1, -65]);
    assert_eq!(adjacent_coord(), &[0xFF000000, 0xFF000100, 0x00000100,
                                   0x01000100, 0x01000000, 0x0100FF00,
                                   0x0000FF00, 0xFF00FF00]);
}

#[test]
fn the_ground_table_has_the_seven_shipped_lands() {
    // CONST.CPP:261-280; LAND_COUNT is 7 in DEFINES.H:1980.
    assert_eq!(LAND_COUNT, 7);
    let g = ground();
    assert_eq!(g[0].Color, 66); // LAND_CLEAR
    assert_eq!(g[0].Cost, [0x70, 0x70, 0x70, 0xA0, 0xFF, 0xC0, 0x00]);
    assert!(g[0].Build);
    assert_eq!(g[1].Color, 68); // LAND_ROAD
    assert!(g[1].Build);
    assert_eq!(g[2].Color, 11); // LAND_WATER, BLUE
    assert!(!g[2].Build);
    assert_eq!(g[4].Color, 13); // LAND_WALL, DKGREY == GREY
    assert_eq!(g[5].Color, 143); // LAND_TIBERIUM
    assert_eq!(g[6].Color, 66); // LAND_BEACH
    assert!(!g[6].Build);
}

#[test]
fn the_theaters_are_the_four_shipped_names() {
    // CONST.CPP:282-288; THEATER_COUNT is 4 in DEFINES.H:1994.
    assert_eq!(THEATER_COUNT, 4);
    assert_eq!(theater_name(0).unwrap(), b"DESERT\0\0\0\0\0\0\0\0\0\0");
    assert_eq!(theater_root(0).unwrap(), b"DESERT\0\0\0\0");
    assert_eq!(theater_suffix(0).unwrap(), b"DES\0");
    assert_eq!(theater_name(2).unwrap(), b"TEMPERATE\0\0\0\0\0\0\0");
    assert_eq!(theater_root(2).unwrap(), b"TEMPERAT\0\0");
    assert_eq!(theater_name(3).unwrap(), b"WINTER\0\0\0\0\0\0\0\0\0\0");
    assert_eq!(theater_suffix(3).unwrap(), b"WIN\0");
}

#[test]
fn the_remap_tables_keep_their_shipped_holes() {
    // CONST.CPP:294-427; the 176..191 hole is the only non-identity run.
    assert_eq!(&remap_red()[176..192],
               &[127, 126, 125, 124, 122, 46, 120, 47, 125, 124, 123, 122,
                 42, 121, 120, 120]);
    assert_eq!(&remap_blue()[176..192],
               &[2, 119, 118, 135, 136, 138, 112, 12, 118, 135, 136, 137,
                 138, 139, 114, 112]);
    assert_eq!(&remap_orange()[176..192],
               &[24, 25, 26, 27, 29, 31, 46, 47, 26, 27, 28, 29, 30, 31,
                 43, 47]);
    assert_eq!(&remap_green()[176..192],
               &[5, 165, 166, 167, 159, 142, 140, 199, 166, 167, 157, 3,
                 159, 143, 142, 141]);
    assert_eq!(&remap_ltblue()[176..192],
               &[161, 200, 201, 202, 204, 205, 206, 12, 201, 202, 203,
                 204, 205, 115, 198, 114]);
    for i in 0..256 {
        assert_eq!(remap_gold()[i], i as u8, "RemapGold[{i}]");
        assert_eq!(remap_none()[i], i as u8, "RemapNone[{i}]");
    }
}

#[test]
fn the_type_class_layouts_are_the_shipped_ones() {
    // TYPE.H:50-95 and :99-129; DEFINES.H:2004-2009 and :2460-2464.
    assert_eq!(std::mem::size_of::<WeaponTypeClass>(), 12);
    assert_eq!(std::mem::size_of::<WarheadTypeClass>(), 28);
    assert_eq!(std::mem::size_of::<TheaterDataType>(), 30);
    assert_eq!(std::mem::size_of::<GroundType>(), 12);
    assert_eq!(COORDINATE_BYTES, 4);
    assert_eq!(CELL_BYTES, 2);
}

#[test]
fn the_enumerator_values_are_the_shipped_ones() {
    // DEFINES.H:768-802, :1414, :1778-1797, :2181.
    assert_eq!(BULLET_SNIPER, 0);
    assert_eq!(BULLET_TREXBITE, 18);
    assert_eq!(BULLET_COUNT, 19);
    assert_eq!(ANIM_GUN_N, 50);
    assert_eq!(ANIM_MUZZLE_FLASH, 34);
    assert_eq!(WARHEAD_FEEDME, 11);
    assert_eq!(VOC_TANK1, 65);
    assert_eq!(VOC_DINOATK1, 106);
    assert_eq!(ARMOR_COUNT, 5);
}

#[test]
fn the_theater_char_arrays_are_nul_padded() {
    let name = theater_name(2).unwrap();
    assert_eq!(name.len(), 16);
    assert_eq!(&name[9..], &[0u8; 7]);
}
