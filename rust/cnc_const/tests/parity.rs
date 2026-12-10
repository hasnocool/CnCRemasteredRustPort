//! `REDALERT/CONST.CPP`'s tables, checked against the shipped source.
//!
//! Every expectation here was **read off the shipped function, not guessed** --
//! the initializers in `CONST.CPP`, the enumerator definitions in `DEFINES.H`,
//! and the differential harness, which sweeps every entry against the C++ side.
//! Where a first reading disagreed, the measured answer is what is pinned:
//! `VQ_COUNT` is 124 (not the 119 a count of the original Red Alert movies
//! suggested before the Retaliation block), `AdjacentCell` begins at -128 (the
//! expression is `-(MAP_CELL_W)`), and `RemapEmber` is `CC_EMBER_COLOR` (103)
//! everywhere except `BLACK` (12) at index 12.

use cnc_const::*;
use std::ffi::c_char;

fn cbytes<const N: usize>(arr: &[c_char; N]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(arr.as_ptr() as *const u8, N) }
}

fn cstr_bytes<const N: usize>(arr: &[c_char; N]) -> &str {
    let bytes = cbytes(arr);
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    std::str::from_utf8(&bytes[..end]).expect("shipped table is ASCII")
}

#[test]
fn the_access_codes_are_the_shipped_five_eleven_and_six() {
    assert_eq!(
        play_codes(),
        &[0xE079_2D6D, 0x9004_6ECF, 0xC3EE_9A26, 0xED38_2178, 0,]
    );
    assert_eq!(
        cheat_codes(),
        &[
            0xA0E2_AB53,
            0x0053_2693,
            0x7DDF_F824,
            0x2CB5_CF01,
            0xB5B6_3531,
            0xDFAB_C23A,
            0x52B1_9A22,
            0xBE79_088C,
            0xB216_AE7E,
            0x0E07_B213,
            0,
        ]
    );
    assert_eq!(
        editor_codes(),
        &[
            0xA2C0_9326,
            0x1F94_4BB3,
            0xDE07_154D,
            0x0E07_B213,
            0x16B1_70B1,
            0,
        ]
    );
}

#[test]
fn the_mission_names_are_twenty_three_and_end_at_harmless() {
    assert_eq!(missions_raw().len(), MISSION_COUNT);
    assert_eq!(MISSION_COUNT, 23, "the shipped MissionType count");
    assert_eq!(mission(0), Some("Sleep"));
    assert_eq!(mission(2), Some("Move"));
    assert_eq!(mission(10), Some("Area Guard"));
    assert_eq!(mission(MISSION_COUNT - 1), Some("Harmless"));
    assert_eq!(mission(MISSION_COUNT), None);
}

#[test]
fn the_special_weapon_text_ids_are_the_shipped_eight() {
    assert_eq!(
        special_weapon_help(),
        &[465, 468, 507, 408, 409, 414, 423, 467]
    );
    assert_eq!(special_weapon_file(0), Some("SONR"));
    assert_eq!(special_weapon_file(5), Some("CAM"));
    assert_eq!(special_weapon_file(SPC_COUNT - 1), Some("GPSS"));
    assert_eq!(SPC_COUNT, 8);
}

#[test]
fn every_name_table_keeps_its_shipped_boundaries() {
    assert_eq!(quarry_name(0), Some("N/A"));
    assert_eq!(quarry_name(QUARRY_COUNT - 1), Some("Fake Buildings"));
    assert_eq!(formation_name(0), Some("None"));
    assert_eq!(formation_name(2), Some("Loose"));
    assert_eq!(formation_name(FORMATION_COUNT - 1), Some("Line E/W"));
    assert_eq!(source_name(0), Some("North"));
    assert_eq!(source_name(SOURCE_COUNT - 1), Some("Air"));
    assert_eq!(armor_name(0), Some("none"));
    assert_eq!(armor_name(2), Some("light"));
    assert_eq!(armor_name(ARMOR_COUNT - 1), Some("concrete"));
    assert_eq!(crate_name(0), Some("Money"));
    assert_eq!(crate_name(CRATE_COUNT - 1), Some("ChronalVortex"));
}

#[test]
fn the_vq_table_has_the_retaliation_block() {
    // The measured count, not the pre-Retaliation 119.
    assert_eq!(VQ_COUNT, 124);
    assert_eq!(vq_names_raw().len(), 124);
    assert_eq!(vq_name(0), Some("AAGUN"));
    assert_eq!(vq_name(13), Some("ALLIEND"));
    assert_eq!(vq_name(14), Some("RADRRAID"));
    assert_eq!(vq_name(15), Some("SHIPYARD"));
    assert_eq!(vq_name(123), Some("RETALIATION_ANTS"));
    assert_eq!(vq_name(124), None);
}

#[test]
fn the_coordinate_offsets_are_the_shipped_values() {
    assert_eq!(
        stopping_coord_abs(),
        &[
            0x0080_0080,
            0x0040_0040,
            0x0040_00C0,
            0x00C0_0040,
            0x00C0_00C0,
        ]
    );
    assert_eq!(pixel2lepton()[0], 0);
    assert_eq!(pixel2lepton()[12], 128);
    assert_eq!(pixel2lepton()[23], 245);

    // `-(MAP_CELL_W)`, `-(MAP_CELL_W-1)`, 1, `MAP_CELL_W+1`, ...
    assert_eq!(adjacent_cell(), &[-128, -127, 1, 129, 128, 127, -1, -129]);
    assert_eq!(
        adjacent_coord(),
        &[
            0xFF00_0000,
            0xFF00_0100,
            0x0000_0100,
            0x0100_0100,
            0x0100_0000,
            0x0100_FF00,
            0x0000_FF00,
            0xFF00_FF00,
        ]
    );
    assert_eq!(FACING_COUNT, 8);
}

#[test]
fn the_crate_tables_are_eighteen_entries() {
    assert_eq!(CRATE_COUNT, 18);
    assert_eq!(
        crate_shares(),
        &[50, 20, 3, 1, 3, 5, 5, 20, 1, 1, 3, 10, 10, 10, 1, 1, 3, 5,]
    );
    assert_eq!(crate_shares().iter().sum::<i32>(), 152);
    assert!(crate_anims().iter().all(|&anim| anim == -1));
    assert!(crate_data().iter().all(|&data| data == 0));
}

#[test]
fn the_facing_tables_are_256_entries_and_round_at_their_shipped_boundaries() {
    assert_eq!(facing8()[15], 0);
    assert_eq!(facing8()[16], 1);
    assert_eq!(facing8()[255], 0);

    assert_eq!(facing16()[7], 0);
    assert_eq!(facing16()[8], 1);
    assert_eq!(facing16()[23], 1);
    assert_eq!(facing16()[24], 2);
    assert_eq!(facing16()[255], 0);

    assert_eq!(rotation16()[7], 7);
    assert_eq!(rotation16()[8], -8);
    assert_eq!(rotation16()[15], -1);
    assert_eq!(rotation16()[16], 0);

    assert_eq!(facing32()[4], 0);
    assert_eq!(facing32()[5], 1);
    assert_eq!(facing32()[255], 0);
}

#[test]
fn the_ground_colors_and_the_empty_ground_table_are_shipped() {
    assert_eq!(ground_color(), &[141, 141, 172, 21, 21, 158, 141, 141, 174]);
    assert_eq!(snow_color(), &[141, 141, 172, 21, 21, 158, 141, 141, 174]);
    assert_eq!(LAND_COUNT, 9);
    for tile in ground() {
        assert_eq!(tile.Cost, [0; 5]);
        assert!(!tile.Build);
    }
}

#[test]
fn the_theaters_are_the_three_shipped_names() {
    assert_eq!(THEATER_COUNT, 3);
    assert_eq!(cstr_bytes(&theaters()[0].Name), "TEMPERATE");
    assert_eq!(cstr_bytes(&theaters()[0].Root), "TEMPERAT");
    assert_eq!(cstr_bytes(&theaters()[0].Suffix), "TEM");
    assert_eq!(cstr_bytes(&theaters()[1].Name), "SNOW");
    assert_eq!(cstr_bytes(&theaters()[1].Root), "SNOW");
    assert_eq!(cstr_bytes(&theaters()[1].Suffix), "SNO");
    assert_eq!(cstr_bytes(&theaters()[2].Name), "INTERIOR");
    assert_eq!(cstr_bytes(&theaters()[2].Root), "INTERIOR");
    assert_eq!(cstr_bytes(&theaters()[2].Suffix), "INT");
}

#[test]
fn the_remap_tables_are_256_entries_and_keep_their_holes() {
    for table in [
        remap_civ2(),
        remap_civ4(),
        remap_civ5(),
        remap_civ6(),
        remap_civ7(),
        remap_civ8(),
        remap_civ9(),
        remap_civ10(),
    ] {
        assert_eq!(table.len(), 256);
        assert_eq!(table[0], 0);
        assert_eq!(table[255], 255);
    }

    let civ2 = remap_civ2();
    assert_eq!(civ2[7], 209);
    assert_eq!(civ2[14], 12);
    assert_eq!(civ2[118], 187);
    assert_eq!(civ2[119], 188);
    assert_eq!(civ2[159], 209);
    assert_eq!(civ2[187], 167);
    assert_eq!(civ2[188], 13);

    // `RemapEmber` is CC_EMBER_COLOR except BLACK at 12.
    let ember = remap_ember();
    assert_eq!(ember[0], 0);
    assert_eq!(ember[12], 12);
    assert_eq!(ember[13], 103);
    assert_eq!(ember[255], 103);
}

#[test]
fn the_keys_are_the_shipped_public_key_only() {
    let text = cstr_bytes(keys());
    assert_eq!(
        text,
        "[PublicKey]\n1=AihRvNoIbTn85FZRYNZRcT+i6KpU+maCsEqr3Q5q+LDB5tH7Tz2qQ38V\n\n"
    );
    assert!(!text.contains("PrivateKey"), "CHEAT_KEYS is not defined");
    assert_eq!(keys_bytes().len(), 73);
}

#[test]
fn the_test_string_is_the_shipped_watcom_padding() {
    assert_eq!(
        cstr_bytes(test_string()),
        "alskdfjlasdfjkajsdfkja;sldjfklasj9awutreqjfnfdkvnldzlknvadsjgflkasdjfkajsdfas"
    );
}
