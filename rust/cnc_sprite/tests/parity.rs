//! `GraphicBufferClass::Scale_Rotate` from `REDALERT/SPRITE.CPP`, checked
//! against the shipped source.
//!
//! The expectations are read off the shipped file, not guessed:
//!
//! * the two tables are the file's own 256 entries (`SPRITE.CPP:63-86` and
//!   `:89-116`), scaled by 256;
//! * the destination bytes are the shipped function's output for the same
//!   source, centre, scale and angle, captured by running the extraction's
//!   `Scale_Rotate` (the differential harness compares the same buffers against
//!   the Rust side for 636 checks);
//! * a source pixel of zero is transparent: the shipped write is guarded by
//!   `if (pixel)` (`SPRITE.CPP:255`, `:270`), so the destination keeps its
//!   previous byte.

use cnc_sprite::{cosine, scale_rotate, sine, TABLE_ENTRIES};

/// The 8x8 destination both pinned cases use, filled with the sentinel the
/// shipped writes leave alone.
fn sentinel() -> Vec<u8> {
    vec![0xA5; 64]
}

fn assert_buffer(got: &[u8], want: &[u8]) {
    assert_eq!(got.len(), want.len());
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert_eq!(g, w, "byte {i}: got {g:#04X}, want {w:#04X}");
    }
}

/// `SPRITE.CPP:63-86`: the fixed-point sine, 256 entries.
#[test]
fn the_sine_table_is_the_shipped_fixed_point_table() {
    assert_eq!(TABLE_ENTRIES, 256);
    for (angle, value) in [
        (0u8, 0i32),
        (16, 97),
        (32, 180),
        (45, 228),
        (64, 255),
        (90, 205),
        (128, 0),
        (180, -244),
        (200, -251),
        (255, -7),
    ] {
        assert_eq!(sine(angle), value, "sine[{angle}]");
    }
}

/// `SPRITE.CPP:89-116`: the fixed-point cosine, 256 entries.
#[test]
fn the_cosine_table_is_the_shipped_fixed_point_table() {
    for (angle, value) in [
        (0u8, 256i32),
        (16, 236),
        (32, 181),
        (45, 115),
        (64, 0),
        (90, -152),
        (128, -255),
        (180, -74),
        (200, 49),
        (255, 255),
    ] {
        assert_eq!(cosine(angle), value, "cosine[{angle}]");
    }
}

/// A 3x3 source with a zero in every row, at scale 1.0 and angle 0, written
/// into an 8x8 buffer. The expected bytes are the shipped `Scale_Rotate`'s.
#[test]
fn a_zero_rotation_writes_the_shipped_bytes() {
    let src = [1u8, 2, 0, 3, 0, 4, 0, 5, 6];
    let mut dst = sentinel();
    scale_rotate(&mut dst, 8, &src, 3, 3, 4, 4, 0x100, 0);
    #[rustfmt::skip]
    let want = [
        0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5,
        0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5,
        0xA5, 0xA5, 0xA5, 0x03, 0x01, 0x01, 0xA5, 0xA5,
        0xA5, 0xA5, 0xA5, 0x03, 0x01, 0x01, 0xA5, 0xA5,
        0xA5, 0xA5, 0xA5, 0xA5, 0x02, 0x02, 0xA5, 0xA5,
        0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5,
        0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5,
        0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5,
    ];
    assert_buffer(&dst, &want);
}

/// The same source at angle 64: the rotation branch, read off the shipped
/// function.
#[test]
fn a_quarter_turn_writes_the_shipped_bytes() {
    let src = [1u8, 2, 0, 3, 0, 4, 0, 5, 6];
    let mut dst = sentinel();
    scale_rotate(&mut dst, 8, &src, 3, 3, 4, 4, 0x100, 64);
    #[rustfmt::skip]
    let want = [
        0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5,
        0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5,
        0xA5, 0xA5, 0x01, 0x01, 0x02, 0xA5, 0xA5, 0xA5,
        0xA5, 0xA5, 0x01, 0x01, 0x02, 0xA5, 0xA5, 0xA5,
        0xA5, 0xA5, 0x03, 0x03, 0xA5, 0xA5, 0xA5, 0xA5,
        0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5,
        0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5,
        0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5, 0xA5,
    ];
    assert_buffer(&dst, &want);
}

/// A source pixel of zero is transparent (`SPRITE.CPP:255`): the destination
/// keeps its sentinel even where the interpolation visits it.
#[test]
fn a_zero_source_pixel_leaves_the_destination_untouched() {
    let src = [0u8; 9];
    let mut dst = sentinel();
    scale_rotate(&mut dst, 8, &src, 3, 3, 4, 4, 0x100, 0);
    assert_buffer(&dst, &sentinel());
}
