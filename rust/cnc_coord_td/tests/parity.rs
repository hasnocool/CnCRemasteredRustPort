//! The coordinate system's reference tests — Tiberian Dawn twin.
//!
//! Every value below is **read off the shipped function, not guessed**: the
//! extraction in `cpp/extracted/coord_td/` was compiled and asked, and the
//! differential harness (`cpp/harness/coord_td_diff.cpp`) drives the same
//! sequences through the C++ and this translation to prove they answer alike.
//!
//! The values that a first reading gets wrong, and which are pinned here:
//!
//! * `calcx`/`calcy` answer with the **zero-extended** 16-bit value, because
//!   `cwd` writes DX only. `calcx(-126, 1)` is `65535`, not `-1`; read it as
//!   sign-extended and every negative case is wrong in the same direction.
//! * `Move_Point` adds the answer into a `short`, so a large negative step
//!   wraps: `Move_Point(-3, 7, DIR_S, 300)` ends at `(-3, 303)`, not
//!   `(-3, -65233)`.
//! * `MAP_CELL_W`/`MAP_CELL_H` are **64** here, not Red Alert's 128: the north
//!   spillage entry is `-64`, and the gigundo table starts at `-126`.
//! * `DIR_MAX` is **254** here, not Red Alert's 255.

use cnc_coord_td::{
    calcx, calcy, coord, coord_move, coord_scatter, coord_snap, coord_spillage_list, coord_x,
    coord_x_lepton, coord_y, coord_y_lepton, fixed_to_cardinal, move_point, CELL, COORDINATE,
    DIR_E, DIR_MAX, DIR_MIN, DIR_N, DIR_NE, DIR_NW, DIR_S, DIR_SE, DIR_SW, DIR_SW_X1, DIR_SW_X2,
    DIR_W, FACING_COUNT, ICON_PIXEL_H, ICON_PIXEL_W, MAP_CELL_H, MAP_CELL_W, REFRESH_EOL,
};

/// The Tiberian Dawn constants, which are the hazard this twin exists for.
#[test]
fn the_constants_are_the_tiberian_dawn_values() {
    // The map is 64x64. Red Alert's is 128x128, and a spillage list built
    // against that width returns half these offsets.
    assert_eq!(MAP_CELL_W, 64);
    assert_eq!(MAP_CELL_H, 64);
    // Red Alert's DIR_MAX is 255; this one is 254.
    assert_eq!(DIR_MAX, 254);
    assert_eq!(DIR_MIN, 0);
    assert_eq!(FACING_COUNT, 8);
    assert_eq!(REFRESH_EOL, 32767);
    assert_eq!(ICON_PIXEL_W, 24);
    assert_eq!(ICON_PIXEL_H, 24);
    // The enumerators, including the harvester specials Red Alert's enum does
    // not carry.
    assert_eq!(
        (DIR_N, DIR_NE, DIR_E, DIR_SE, DIR_S, DIR_SW, DIR_W, DIR_NW),
        (0, 32, 64, 96, 128, 160, 192, 224)
    );
    assert_eq!((DIR_SW_X1, DIR_SW_X2), (152, 144));
}

/// Packing and unpacking a coordinate: two 16-bit leptons, little-endian.
#[test]
fn a_coordinate_packs_two_16_bit_leptons() {
    let c: COORDINATE = coord(0x100, 0x200);
    assert_eq!(c, 0x0200_0100);
    assert_eq!((coord_x(c), coord_y(c)), (256, 512));
    assert_eq!((coord_x_lepton(c), coord_y_lepton(c)), (0, 0));

    let c = coord(-1, -2);
    assert_eq!(c, 0xFFFE_FFFF);
    assert_eq!((coord_x(c), coord_y(c)), (-1, -2));

    let c = coord(0x1234, 0x5678);
    assert_eq!((coord_x_lepton(c), coord_y_lepton(c)), (0x34, 0x78));

    // The cell is 256 leptons square, so the cell index is the high byte and
    // the sub-cell lepton is the low byte.
    let c = coord(0x01FF, 0x0203);
    assert_eq!((coord_x(c), coord_y(c)), (511, 515));
    assert_eq!((coord_x_lepton(c), coord_y_lepton(c)), (0xFF, 0x03));
}

/// `Coord_Snap` puts a coordinate at the centre of its cell.
#[test]
fn snap_lands_on_the_cell_centre() {
    assert_eq!(coord_snap(coord(0x1234, 0x5678)), 0x5680_1280);
}

/// `calcx`/`calcy` are the shipped instruction sequence, and the answer is the
/// **zero extended** 16-bit value. A first reading that sign-extends it is
/// wrong for every negative product.
#[test]
fn calcx_and_calcy_zero_extend_the_answer() {
    // `calcx(-126, 1)` is 0xFFFF as a 16-bit register value; the shipped
    // `cwd` leaves the upper half zero, so the caller gets 65535, not -1.
    assert_eq!(calcx(-126, 1), 65535);
    assert_eq!(calcy(-126, 1), -65535);
    assert_eq!(calcx(-32768, -128), 32768);
    assert_eq!(calcy(-32768, -128), -32768);
    // The multiply is 16-bit signed, then `shl`/`rcl`/`mov` truncate.
    assert_eq!(calcx(127, 256), 254);
    assert_eq!(calcy(127, 256), -254);
    assert_eq!(calcx(127, 1), 0);
    assert_eq!(calcx(0, 0), 0);
    assert_eq!(calcx(1, 256), 2);
    assert_eq!(calcy(1, 256), -2);
}

/// `Fixed_To_Cardinal` is `COORDA.ASM`'s: 32-bit multiply truncated, `+0x80`,
/// `0xFFFF` on the `test eax,0xFF000000` overflow, else `>> 8`.
#[test]
fn fixed_to_cardinal_is_the_assembly_routine() {
    assert_eq!(fixed_to_cardinal(24, 128), 12);
    assert_eq!(fixed_to_cardinal(0, 0), 0);
    // The product wraps to 1 before the rounding add.
    assert_eq!(fixed_to_cardinal(0xFFFF_FFFF, 0xFFFF_FFFF), 0);
    // High byte set: the shipped overflow answer.
    assert_eq!(fixed_to_cardinal(0x0100_0000, 2), 65535);
    assert_eq!(fixed_to_cardinal(1000, 7), 27);
    assert_eq!(fixed_to_cardinal(1, 0x80), 1);
}

/// The small-object spillage list, all eight facings.
///
/// These are the values that pin `MAP_CELL_W` = 64: Red Alert's width would
/// make the north entry `-128` and the south entry `+128`.
#[test]
fn the_spillage_list_is_built_over_the_64_wide_map() {
    // `maxsize` 1 gives a leeway of Pixel2Lepton[11] = 117 leptons, so a
    // lepton byte outside 0x80 +/- 117 spills.
    let list = |x: i32, y: i32| coord_spillage_list(coord(x, y), 1);

    // North: Y lepton 0 (offset -128) spills.
    assert_eq!(list(0x80, 0x00), vec![0, -64, REFRESH_EOL]);
    // North-East.
    assert_eq!(list(0xFD, 0x00), vec![0, -64, 1, -63, REFRESH_EOL]);
    // East: X lepton 0xFD (offset +125) spills.
    assert_eq!(list(0xFD, 0x80), vec![0, 1, REFRESH_EOL]);
    // South-East.
    assert_eq!(list(0xFD, 0xFD), vec![0, 1, 64, 65, REFRESH_EOL]);
    // South.
    assert_eq!(list(0x80, 0xFD), vec![0, 64, REFRESH_EOL]);
    // South-West.
    assert_eq!(list(0x00, 0xFD), vec![0, -1, 64, 63, REFRESH_EOL]);
    // West.
    assert_eq!(list(0x00, 0x80), vec![0, -1, REFRESH_EOL]);
    // North-West.
    assert_eq!(list(0x00, 0x00), vec![0, -1, -64, -65, REFRESH_EOL]);
    // Centre: no spillage at all, not even the neighbouring cell.
    assert_eq!(list(0x80, 0x80), vec![0, REFRESH_EOL]);
    // Size 0 takes the same path.
    assert_eq!(
        coord_spillage_list(coord(0x80, 0x80), 0),
        vec![0, REFRESH_EOL]
    );
    // Size 24 is still the prebuilt path.
    assert_eq!(
        coord_spillage_list(coord(0x80, 0x80), 24),
        vec![0, REFRESH_EOL]
    );
}

/// The manual branch: sizes above one icon and up to two icons build the list
/// from the rounded pixel position.
#[test]
fn the_manual_spillage_list_rounds_the_pixel_position() {
    // At lepton 0,0 the object's rounded pixel position is 0; size 32 becomes
    // a half-size of 16, so it spills west and north.
    assert_eq!(
        coord_spillage_list(coord(0, 0), 32),
        vec![0, -1, -64, -65, REFRESH_EOL]
    );
    // Size 25 becomes 12 around the centre of the cell (pixel 12): east and
    // south only.
    assert_eq!(
        coord_spillage_list(coord(0x80, 0x80), 25),
        vec![0, 1, 64, 65, REFRESH_EOL]
    );
    // Size 48 becomes 24 around the centre: every edge and all but one corner.
    assert_eq!(
        coord_spillage_list(coord(0x80, 0x80), 48),
        vec![0, -1, 1, -64, 64, -65, 65, 63, -63, REFRESH_EOL]
    );
}

/// The gigundo branch: sizes above 48 answer the prebuilt 5x5 square.
#[test]
fn the_gigundo_spillage_list_is_the_5x5_square() {
    let mut want = vec![
        -126, -127, -128, -129, -130, -62, -63, -64, -65, -66, 2, 1, 0, -1, -2, 62, 63, 64, 65, 66,
        126, 127, 128, 129, 130,
    ];
    want.push(REFRESH_EOL);
    assert_eq!(coord_spillage_list(coord(0x80, 0x80), 49), want);
}

/// `Move_Point` adds the `calcx`/`calcy` answer into a `short`, so the result
/// wraps. That wrap is the shipped behaviour, and a first reading of the
/// arithmetic gets the sign of a large step wrong.
#[test]
fn move_point_wraps_into_a_short() {
    let (mut x, mut y) = (-3i16, 7i16);
    move_point(&mut x, &mut y, DIR_S, 300);
    // -65240 added to 7 is -65233, which wraps to 303 in a short.
    assert_eq!((x, y), (-3, 303));

    let (mut x, mut y) = (0x80i16, 0x80i16);
    move_point(&mut x, &mut y, DIR_E, 256);
    assert_eq!((x, y), (382, 128));

    let (mut x, mut y) = (0i16, 0i16);
    move_point(&mut x, &mut y, DIR_N, 256);
    assert_eq!((x, y), (0, -254));
}

/// `Coord_Move` takes a coordinate apart, moves the point, and packs it back.
#[test]
fn coord_move_moves_both_leptons() {
    let moved = coord_move(coord(0x80, 0x80), DIR_E, 256);
    assert_eq!(moved, 0x0080_017E);
    assert_eq!((coord_x(moved), coord_y(moved)), (382, 128));

    let moved = coord_move(coord(0x1234, 0x5678), DIR_NW, 100);
    assert_eq!(moved, 0x5633_11EE);
    assert_eq!((coord_x(moved), coord_y(moved)), (4590, 22067));
}

/// `Coord_Scatter` moves by `Random_Pick(DIR_N, DIR_MAX)`; the stub answers
/// `DIR_N`, so the result is deterministic and the `lock` snap is measurable.
#[test]
fn coord_scatter_is_deterministic_through_the_stub() {
    let c = coord(0x100, 0x100);
    let scattered = coord_scatter(c, 256, false);
    assert_eq!(scattered, 0x0002_0100);
    assert_eq!((coord_x(scattered), coord_y(scattered)), (256, 2));

    let locked = coord_scatter(c, 256, true);
    assert_eq!(locked, 0x0080_0180);
}

/// The `CELL` type is the shipped signed short; a value that overflows it
/// truncates the same way the C++ does.
#[test]
fn the_cell_type_is_a_signed_short() {
    let cell: CELL = 0x7FFF;
    assert_eq!(cell, 32767);
    let wrapped: CELL = (0x8000i32) as i16;
    assert_eq!(wrapped, -32768);
}
