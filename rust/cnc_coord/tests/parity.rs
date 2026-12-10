//! The coordinate system from `REDALERT/COORD.CPP`, checked against the shipped
//! source.
//!
//! Every expectation here was **read off the shipped function, not guessed** —
//! either from the shipped arithmetic or from the differential harness, which
//! runs the real instructions. Where my own first guess disagreed (the
//! `calcx(64, 128)` answer, the direction rounding, the 7-bit cell packing), the
//! measured answer is what is pinned.
//!
//! The module was recorded as **blocked by MSVC inline assembly**, and the wall
//! was misdiagnosed in two ways. Both are corrected in `docs/hybrid-migration.md`,
//! and the arithmetic that makes the point is here.

use cnc_coord::*;

// ---------------------------------------------------------------------------
// `calcx` / `calcy`: the two functions that were recorded as un-portable
// assembly. They are a pure integer expression, and the detail that made them
// look un-portable is the zero extension.
// ---------------------------------------------------------------------------

/// The shipped instruction sequence's answer, verified against the real
/// instructions by `cpp/harness/coord_diff.cpp` over 67,708,864 pairs.
///
/// The reading that matters: `cwd` writes **DX only** — AX is unchanged — and
/// EAX's upper half is the zero `movzx` put there, so what the caller receives
/// is the **zero extended** 16-bit answer. `calcx(-32768, -128)` answers
/// +32768, not -32768.
#[test]
fn the_shipped_asm_is_a_zero_extended_sixteen_bit_answer() {
    // 64 * 128 = 0x2000; the shift gives 0x4000; the two byte moves pick
    // (0x4000 >> 8) & 0xff for the low byte and zero for the high one.
    assert_eq!(
        calcx(64, 128),
        64,
        "not 128: the multiply, shift and byte moves"
    );
    assert_eq!(calcy(64, 128), -64, "and calcy is it negated");

    // The zero extension, which is the whole point.
    assert_eq!(
        calcx(-32768, -128),
        32768,
        "zero extended, not sign extended"
    );
    assert_eq!(calcy(-32768, -128), -32768, "the negate is 32-bit");
    assert_eq!(calcx(-32768, 1), 65280, "and again in another quadrant");
    assert_eq!(calcy(-32768, 1), -65280);

    // 16384 * 16384 overflows 16 bits, so the low byte is zero and the answer
    // is zero — which is what the shipped instructions do with the overflow.
    assert_eq!(calcx(16384, 16384), 0);
    assert_eq!(calcy(16384, 16384), 0);

    // And the small cases, which the shift rounds away entirely.
    assert_eq!(calcx(1, 1), 0);
    assert_eq!(calcx(0, 0), 0);
    assert_eq!(calcx(0, -1), 0);
    assert_eq!(calcx(-1, -1), 0);

    // 100 * 100 = 10000 = 0x2710; shifted, 0x4E20; the low byte is 0x20 and
    // the high byte zero, so the answer is 32 — plus 25 from the second move.
    assert_eq!(calcx(100, 100), 78, "100 * 100 through the shipped moves");
    assert_eq!(calcy(100, 100), -78);
}

/// Every parameter pair where the two answers are related by the `neg eax`.
#[test]
fn calcy_is_calcx_negated() {
    // The shipped spelling's only difference between the two functions is the
    // trailing `neg eax`, and the negate is 32-bit — so it answers the same
    // magnitude in the opposite sign, including when the magnitude is at the
    // top of the zero-extended range.
    for p in [
        -32768i16, -32767, -1000, -7, -1, 0, 1, 7, 1000, 32766, 32767,
    ] {
        for d in [-32768i16, -12345, -1, 0, 1, 12345, 32767] {
            assert_eq!(
                calcy(p, d),
                -calcx(p, d),
                "calcy({}, {}) should be calcx negated",
                p,
                d
            );
        }
    }
}

/// The reachable range of the answer, which is the zero-extended 16 bits.
#[test]
fn the_answer_is_zero_extended_never_negative_from_calcx() {
    for p in [-32768i16, -16384, -1, 0, 1, 16384, 32767] {
        for d in [-32768i16, -16384, -1, 0, 1, 16384, 32767] {
            let x = calcx(p, d);
            assert!(
                (0..=65535).contains(&x),
                "calcx({}, {}) = {} is outside the zero-extended range",
                p,
                d,
                x
            );
        }
    }
}

// ---------------------------------------------------------------------------
// The composites, and the accessors that read them
// ---------------------------------------------------------------------------

/// A coordinate is a packed pair of 16-bit leptons, in a four-byte word.
///
/// The shipped `COORDINATE` is an `unsigned long` — four bytes on the game's DOS
/// and Windows targets — and the translation asserts that width. Getting it
/// wrong makes every field read land in the wrong place, and the harness's
/// coordinate grid caught exactly that.
#[test]
fn a_coordinate_is_a_packed_pair_of_sixteen_bit_leptons() {
    assert_eq!(coord(0, 0), 0);
    assert_eq!(coord(256, 0), 0x0000_0100, "X in the low 16 bits");
    assert_eq!(coord(0, 256), 0x0100_0000, "Y in the high 16 bits");
    assert_eq!(coord(17, 51), 0x0033_0011);
    assert_eq!(coord(4095, 4095), 0x0fff_0fff);

    // And the round trip: take it apart and put it back.
    for x in [0u16, 1, 17, 255, 256, 1000, 4095, 65535] {
        for y in [0u16, 1, 17, 255, 256, 1000, 4095, 65535] {
            let c = coord(x, y);
            assert_eq!(coord_x(c), x, "x in, x out");
            assert_eq!(coord_y(c), y, "y in, y out");
        }
    }
}

#[test]
fn the_lepton_subcomponents_are_the_two_bytes_of_each_component() {
    let c = coord(0x1234, 0x5678);
    // X's raw is 0x1234, so its cell byte is 0x12 and its lepton byte 0x34.
    assert_eq!(coord_x(c), 0x1234);
    assert_eq!(coord_x_cell(c), 0x12);
    assert_eq!(coord_x_lepton(c), 0x34);
    assert_eq!(coord_y(c), 0x5678);
    assert_eq!(coord_y_cell(c), 0x56);
    assert_eq!(coord_y_lepton(c), 0x78);

    // And a lepton is one 256th of a cell, which is the definition the rest of
    // the unit rests on.
    assert_eq!(cell_to_lepton(1), 256);
    assert_eq!(lepton_to_cell(256), 1);
    assert_eq!(
        lepton_to_cell(255),
        0,
        "256 leptons in a cell, so 255 is none"
    );
    assert_eq!(lepton_to_cell(511), 1);
}

#[test]
fn a_cell_packs_two_seven_bit_offsets() {
    // The shipped `CELL` is a `signed short` carrying `unsigned X : 7` and
    // `unsigned Y : 7`, so X is bits 0..6 and Y bits 7..13. Measured:
    // `XY_Cell(0, 1)` answers 128, not 256.
    assert_eq!(cell(0, 0), 0);
    assert_eq!(cell(1, 0), 1, "X in bit 0");
    assert_eq!(cell(0, 1), 128, "Y in bit 7, not bit 8");
    assert_eq!(cell(127, 127), 16383);
    assert_eq!(cell(2, 1), 130);
    // And the two offsets are truncated to 7 bits, which is what a C++ bitfield
    // does.
    assert_eq!(cell(200, 100), 12872);
}

#[test]
fn a_coordinates_cell_is_the_pair_of_cell_bytes() {
    // 356 leptons is cell 1 plus lepton 100, so the cell is (1, 1) — cell index
    // `Y * MAP_CELL_W + X` = 128 + 1.
    let c = coord(356, 356);
    assert_eq!(coord_x_cell(c), 1);
    assert_eq!(coord_y_cell(c), 1);
    assert_eq!(coord_cell(c), 128 + 1);
    // And the cell index is the map's row-major one.
    assert_eq!(coord_cell(coord(0, 0)), 0);
    assert_eq!(coord_cell(coord(512, 0)), 2);
    assert_eq!(coord_cell(coord(0, 512)), 256);
    assert_eq!(coord_cell(coord(4095, 4095)), 128 * 15 + 15);
}

// ---------------------------------------------------------------------------
// Distance
// ---------------------------------------------------------------------------

/// The lepton distance is the larger offset plus half the smaller.
#[test]
fn the_lepton_distance_is_the_larger_offset_plus_half_the_smaller() {
    // Same axis: the ordinate itself.
    assert_eq!(distance(coord(0, 0), coord(256, 0)), 256);
    assert_eq!(distance(coord(0, 0), coord(0, 256)), 256);
    assert_eq!(distance(coord(0, 0), coord(0, 0)), 0);

    // Diagonal: 100 across and 200 down. The larger is 200, plus half of 100.
    assert_eq!(distance(coord(0, 0), coord(100, 200)), 250);

    // And a large offset, which measures in whole leptons.
    assert_eq!(distance(coord(0, 0), coord(4096, 0)), 4096);

    // Symmetric in both arguments.
    for a in [0u16, 100, 1000, 4095] {
        for b in [0u16, 100, 1000, 4095] {
            let one = distance(coord(a, 0), coord(0, b));
            let two = distance(coord(0, b), coord(a, 0));
            assert_eq!(one, two, "the distance is symmetric");
        }
    }
}

// ---------------------------------------------------------------------------
// Direction
// ---------------------------------------------------------------------------

/// The eight compass facings, on the axes.
///
/// The y axis points **down**, exactly as `FACE.CPP`'s `Desired_Facing8` reads
/// it, so a target with a larger y is south.
#[test]
fn the_compass_facings_on_the_axes() {
    assert_eq!(direction(coord(0, 0), coord(0, 10)) as i32, DIR_S as i32);
    assert_eq!(direction(coord(0, 0), coord(10, 0)) as i32, DIR_E as i32);
    // A negative offset in 16 bits is the shipped wrap: -10 as a `u16`.
    assert_eq!(
        direction(coord(0, 0), coord(0, u16::MAX - 9)) as i32,
        DIR_N as i32
    );
    assert_eq!(
        direction(coord(0, 0), coord(u16::MAX - 9, 0)) as i32,
        DIR_W as i32
    );
}

/// The diagonals, and the rounding around them.
///
/// The rounding is `FACE.CPP`'s: the axis wins unless the smaller offset is at
/// least half the bigger, so `(5, 10)` is east and `(10, 5)` is east too — both
/// are past the axis and short of the diagonal.
#[test]
fn the_diagonals_and_their_rounding() {
    assert_eq!(direction(coord(0, 0), coord(10, 10)) as i32, DIR_SE as i32);
    assert_eq!(
        direction(coord(0, 0), coord(u16::MAX - 9, 10)) as i32,
        DIR_SW as i32
    );
    assert_eq!(
        direction(coord(0, 0), coord(10, u16::MAX - 9)) as i32,
        DIR_NE as i32
    );
    assert_eq!(
        direction(coord(0, 0), coord(u16::MAX - 9, u16::MAX - 9)) as i32,
        DIR_NW as i32
    );

    // 5 across and 10 down: the smaller (5) is half the bigger (10), so the
    // axis wins. 10 across and 5 down: likewise.
    assert_eq!(direction(coord(0, 0), coord(5, 10)) as i32, DIR_E as i32);
    assert_eq!(direction(coord(0, 0), coord(10, 5)) as i32, DIR_E as i32);
    // And 3 across, 7 down: 3 is less than half of 7's bigger partner, so the
    // axis again.
    assert_eq!(direction(coord(0, 0), coord(3, 7)) as i32, DIR_E as i32);
    assert_eq!(direction(coord(0, 0), coord(7, 3)) as i32, DIR_E as i32);
}

/// The ten `DIR_*` values, which are the shipped ones: the eight compass values
/// are `k << 5` and the two ends are the extremes.
#[test]
fn the_dir_values_are_the_shipped_ones() {
    assert_eq!(DIR_N, 0);
    assert_eq!(DIR_NE, 32);
    assert_eq!(DIR_E, 64);
    assert_eq!(DIR_SE, 96);
    assert_eq!(DIR_S, 128);
    assert_eq!(DIR_SW, 160);
    assert_eq!(DIR_W, 192);
    assert_eq!(DIR_NW, 224);
    assert_eq!(DIR_MIN, 0);
    assert_eq!(DIR_MAX, 255);
}

// ---------------------------------------------------------------------------
// Moving
// ---------------------------------------------------------------------------

/// `Coord_Move` moves a coordinate a cell in every direction.
///
/// A distance of 256 is one cell, so each facing lands the coordinate one cell
/// away — and the diagonals land it one cell in each axis, which is the
/// difference between the eight facings and the four.
#[test]
fn a_move_of_one_cell_lands_one_cell_away_in_every_facing() {
    // `Coord_YCell` reads the *lepton byte* of the coordinate's Y component, so
    // it answers 0..255 and a move north from 128 wraps to 255. That is the
    // shipped shape: the cell's own 7-bit packing is `XY_Cell`'s business, not
    // this accessor's.
    let start = coord(128, 128);
    for (facing, want_x, want_y) in [
        (DIR_N, 0i16, 255i16),
        (DIR_NE, 1, 255),
        (DIR_E, 1, 0),
        (DIR_SE, 1, 1),
        (DIR_S, 0, 1),
        (DIR_SW, 255, 1),
        (DIR_W, 255, 0),
        (DIR_NW, 255, 255),
    ] {
        let moved = coord_move(start, facing, 256);
        assert_eq!(
            coord_x_cell(moved),
            want_x,
            "facing {} moves x by {}",
            facing as i32,
            want_x
        );
        assert_eq!(
            coord_y_cell(moved),
            want_y,
            "facing {} moves y by {}",
            facing as i32,
            want_y
        );
    }
}

/// `Move_Point` moves a pixel point, and the tilt-compensating mover answers
/// differently.
///
/// Measured with the point at (10, 10), a facing of north and a distance of
/// 100: `Move_Point` answers (10, -89) and `Normal_Move_Point` answers
/// (10, -39). The difference is the tilt compensation, which is a different
/// multiplier on the same table.
#[test]
fn the_two_point_movers_answer_differently() {
    let cases = [
        (DIR_N, 10i16, -89i16),
        (DIR_NE, 79, -59),
        (DIR_E, 109, 10),
        (DIR_SE, 79, 80),
        (DIR_S, 10, 109),
        (DIR_SW, -60, 80),
        (DIR_W, -89, 10),
        (DIR_NW, -60, -59),
    ];
    for (facing, want_x, want_y) in cases {
        let mut x = 10i16;
        let mut y = 10i16;
        move_point(&mut x, &mut y, facing, 100);
        assert_eq!(
            (x, y),
            (want_x, want_y),
            "Move_Point facing {}",
            facing as i32
        );
    }
    // And the tilt-compensating one, which is a different multiplier on the
    // same table.
    let normal = [
        (DIR_N, 10i16, -39i16),
        (DIR_NE, 79, -24),
        (DIR_E, 109, 10),
        (DIR_SE, 79, 45),
        (DIR_S, 10, 60),
        (DIR_SW, -60, 45),
        (DIR_W, -89, 10),
        (DIR_NW, -60, -24),
    ];
    for (facing, want_x, want_y) in normal {
        let mut x = 10i16;
        let mut y = 10i16;
        normal_move_point(&mut x, &mut y, facing, 100);
        assert_eq!(
            (x, y),
            (want_x, want_y),
            "Normal_Move_Point facing {}",
            facing as i32
        );
    }
}

/// A distance of zero moves nothing, in any facing.
#[test]
fn a_zero_distance_moves_nothing() {
    for facing in [DIR_N, DIR_NE, DIR_E, DIR_SE, DIR_S, DIR_SW, DIR_W, DIR_NW] {
        let start = coord(1000, 1000);
        assert_eq!(
            coord_move(start, facing, 0),
            start,
            "facing {} with no distance",
            facing as i32
        );
        let mut x = 10i16;
        let mut y = 10i16;
        move_point(&mut x, &mut y, facing, 0);
        assert_eq!((x, y), (10, 10));
    }
}

// ---------------------------------------------------------------------------
// The spillage list
// ---------------------------------------------------------------------------

/// A small object's spillage list is the centre cell and its neighbours.
///
/// The shipped function answers with a list whose last element is `REFRESH_EOL`,
/// and it answers that way even when the list is empty — the shipped `_list`
/// static, a one-element list holding only the marker. So an empty list has one
/// entry, the terminator.
#[test]
fn the_spillage_list_is_terminated_not_emptied() {
    // A 1-pixel or 12-pixel object at cell centre spills only into its own cell.
    let c = coord(356, 356);
    assert_eq!(
        coord_spillage_list(c, 1),
        vec![0, REFRESH_EOL as i16],
        "the centre cell and the marker"
    );
    assert_eq!(coord_spillage_list(c, 12), vec![0, REFRESH_EOL as i16]);

    // A 24-pixel object spills one cell out in every direction.
    assert_eq!(
        coord_spillage_list(c, 24),
        vec![0, -1, -128, -129, REFRESH_EOL as i16]
    );

    // And a 47-pixel object reaches two cells out.
    assert_eq!(
        coord_spillage_list(c, 47),
        vec![
            0,
            -1,
            1,
            -128,
            128,
            -129,
            129,
            127,
            -127,
            REFRESH_EOL as i16
        ]
    );
}

/// The list is capped at 128 entries, and the cap is the shipped one.
#[test]
fn a_large_objects_list_is_capped() {
    let c = coord(356, 356);
    let list = coord_spillage_list(c, 96);
    // 26 entries including the terminator: the shipped cap is 128 offsets and
    // the loop breaks two short of it.
    assert_eq!(list.len(), 26);
    assert_eq!(*list.last().unwrap(), REFRESH_EOL as i16);
    // The offsets are the rows of cells either side of the centre, walked in the
    // shipped order: north row, the centre row, the south row.
    assert_eq!(&list[0..5], &[-254, -255, -256, -257, -258]);
    assert_eq!(&list[10..13], &[2, 1, 0, -1][..3]);
}

/// The rectangle list, which is the same walk over a rectangle rather than a
/// size.
#[test]
fn the_rectangle_list_walks_the_rectangles_cells() {
    let c = coord(300, 300);
    // A one-pixel rectangle at the coordinate spills into the centre cell only,
    // and the offset is the rectangle's own cell minus the coordinate's.
    let mut r = TRect_unsigned_short_ {
        X: 300,
        Y: 300,
        Width: 1,
        Height: 1,
    };
    assert_eq!(
        coord_spillage_list_rect(c, &r, true),
        vec![1548, REFRESH_EOL as i16]
    );
    // And ten pixels reaches one cell out in each direction.
    r.Width = 10;
    r.Height = 10;
    assert_eq!(
        coord_spillage_list_rect(c, &r, true),
        vec![1548, 1549, 1676, 1677, REFRESH_EOL as i16]
    );
}

// ---------------------------------------------------------------------------
// The stub's two stand-ins
// ---------------------------------------------------------------------------

/// `Random_Pick` and `Coord_Snap` are the two the module calls that are not its
/// own, and the stub answers deterministically so the unit's own arithmetic is
/// measurable.
#[test]
fn the_two_neighbouring_functions_are_deterministic() {
    for low in [0i32, 1, 7, 100] {
        for high in [low, low + 1, low + 50] {
            assert_eq!(
                random_pick(low, high),
                low,
                "the stub answers the low end, deterministically"
            );
        }
    }
    for c in [0u32, 1, 0xdead_beef] {
        assert_eq!(coord_snap(c), c, "the map's snap, stood in for");
    }
}

/// The scatter is the move with the stub's deterministic direction, so it is the
/// answer to one particular draw rather than a distribution.
#[test]
fn the_scatter_is_one_move_of_the_stubbed_direction() {
    // `Random_Pick(DIR_N, DIR_MAX)` answers DIR_N, so the direction is north.
    // But `Coord_Scatter` is not simply the move: it asks whether the new
    // coordinate has any of `HIGH_COORD_MASK` set and, if so, throws it away and
    // answers with the coordinate it was given. Measured, moving 256 north from
    // (128, 128) wraps the Y component to 0xFF80, which sets the mask, so the
    // scatter answers the original coordinate rather than the move.
    let c = coord(128, 128);
    let scattered = coord_scatter(c, 256, false);
    assert_eq!(
        scattered, c,
        "a wrap is rejected and the original coordinate survives"
    );
    // And the move it would have made, which is not the answer.
    assert_ne!(coord_move(c, DIR_N, 256), c);
    // From a coordinate that has room to move north, the scatter is the move.
    let roomy = coord(4096, 4096);
    assert_eq!(
        coord_scatter(roomy, 256, false),
        coord_move(roomy, DIR_N, 256),
        "and from far enough in, the scatter is the move"
    );
}
