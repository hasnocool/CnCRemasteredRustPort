//! Parity tests for `cnc_interpal_td`.
//!
//! Every pinned value below is read off the shipped function, not guessed:
//! `TIBERIANDAWN/INTERPAL.CPP`, measured with
//! `tools/measure_units.py --defines shipped TIBERIANDAWN/INTERPAL.CPP` at
//! **70 own live lines**, class set `['CCFileClass', 'GraphicBufferClass',
//! 'GraphicViewPortClass']`.
//!
//! Pins (shipped source, `TIBERIANDAWN/INTERPAL.CPP`):
//!
//! * `SIZE_OF_PALETTE` is 256 -- `FUNCTION.H:394`.
//! * `READ` is 1 and `WRITE` is 2 -- `WWFILE.H:42-43` (the stub carries them).
//! * `Read_Interpolation_Palette` reads `256*256` bytes through
//!   `CCFileClass` only when `Is_Available()`, and clears
//!   `InterpolationPaletteChanged` only on that path
//!   (`INTERPAL.CPP:87-97`). A missing file leaves the table and the flag
//!   alone.
//! * `Write_Interpolation_Palette` writes the table only when the file is
//!   **not** available (`INTERPAL.CPP:115-124`) and never touches the flag.
//! * `Create_Palette_Interpolation_Table` is, live, only
//!   `InterpolationPaletteChanged = FALSE; return;` -- the shipped O(n^3)
//!   matcher sits whole inside `#if (0)` (`INTERPAL.CPP:148-233`, the
//!   assignment at `:234-235`).
//! * `Increase_Palette_Luminance` walks `SIZE_OF_PALETTE*3` bytes step 3,
//!   adds each channel's own percentage (integer division truncates) and
//!   clamps with `MIN (cap,(int)c)` (`INTERPAL.CPP:267-293`).
//! * `Interpolate_2X_Scale` compiles to an empty body (`INTERPAL.CPP:321-454`
//!   under `#if (0)`).
//! * The shipped initial state: `InterpolationPaletteChanged = FALSE`
//!   (`:43`), `CopyType = 0` (`:306`), `InterpolationPalette` null (`:67`).

use cnc_interpal_td::*;
use std::ffi::CString;
use std::sync::{LazyLock, Mutex, MutexGuard};

fn serial() -> MutexGuard<'static, ()> {
    static LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));
    LOCK.lock().unwrap()
}

fn cstr(s: &str) -> CString {
    CString::new(s).unwrap()
}

/// The shipped constants, as the stub and `FUNCTION.H:394` spell them.
#[test]
fn the_shipped_constants_are_the_measured_values() {
    let _guard = serial();
    reset();
    assert_eq!(256, SIZE_OF_PALETTE);
    assert_eq!(768, PALETTE_BYTES);
    assert_eq!(1, READ);
    assert_eq!(2, WRITE);
}

#[test]
fn the_shipped_initial_state_is_pinned() {
    let _guard = serial();
    reset();
    // `INTERPAL.CPP:43` `InterpolationPaletteChanged = FALSE`, `:306`
    // `CopyType = 0`, `:67` `InterpolationPalette` is a null pointer, and the
    // table is the zeroed 256x256 array of `:66`.
    assert!(!interpolation_palette_changed());
    assert_eq!(0, copy_type());
    assert!(interpolation_palette().is_null());
    assert!(table().iter().all(|row| row.iter().all(|&b| b == 0)));
}

#[test]
fn read_fills_the_table_only_when_the_file_exists() {
    let _guard = serial();
    reset();
    // Mark the flag (the compiled-out matcher's caller would have), then
    // read from a file that does not exist: `INTERPAL.CPP:91` gates on
    // `Is_Available()`, so neither the table nor the flag moves
    // (`:95` runs only on that path).
    unsafe { cnc_interpal_td_set_changed(1) };
    let missing = cstr("/tmp/cnc_interpal_td_missing_file.tbl");
    read_interpolation_palette(&missing);
    assert!(interpolation_palette_changed());
    assert!(table().iter().all(|row| row.iter().all(|&b| b == 0)));

    // Now write a table-shaped file by hand and read it back: `:93` reads
    // `256*256` bytes whole, then `:95` clears the flag.
    let path = "/tmp/cnc_interpal_td_read.tbl";
    let pattern = |k: usize| ((k * 7) % 256) as u8;
    let contents: Vec<u8> = (0..256 * 256).map(pattern).collect();
    std::fs::write(path, contents).unwrap();
    read_interpolation_palette(&cstr(path));
    assert!(!interpolation_palette_changed());
    for i in 0..SIZE_OF_PALETTE {
        for j in (0..SIZE_OF_PALETTE).step_by(51) {
            assert_eq!(pattern(i * 256 + j), table()[i][j], "the file landed whole");
        }
    }
}

#[test]
fn write_only_writes_a_missing_file_and_never_touches_the_flag() {
    let _guard = serial();
    reset();
    // `INTERPAL.CPP:119` gates on `!Is_Available()`: writing to an existing
    // file must not change it, and the flag must not move either.
    let existing = "/tmp/cnc_interpal_td_write.tbl";
    std::fs::write(existing, vec![0xAA; 16]).unwrap();
    unsafe { cnc_interpal_td_set_changed(1) };
    write_interpolation_palette(&cstr(existing));
    assert!(
        interpolation_palette_changed(),
        "the write path never touches the flag"
    );
    let bytes = std::fs::read(existing).unwrap();
    assert_eq!(16, bytes.len());
    assert!(
        bytes.iter().all(|&b| b == 0xAA),
        "the existing file is untouched"
    );

    // A table the crate writes is readable on the C++ side of the
    // differential: `:120-123` writes the whole `256*256` through the stub.
    let fresh = "/tmp/cnc_interpal_td_written.tbl";
    let mut table = [[0u8; SIZE_OF_PALETTE]; SIZE_OF_PALETTE];
    for (i, row) in table.iter_mut().enumerate() {
        row[..].copy_from_slice(&[(i as u8); SIZE_OF_PALETTE]);
    }
    unsafe {
        std::ptr::copy_nonoverlapping(
            table.as_ptr().cast::<u8>(),
            cnc_interpal_td_table(),
            256 * 256,
        );
    }
    write_interpolation_palette(&cstr(fresh));
    let bytes = std::fs::read(fresh).unwrap();
    assert_eq!(256 * 256, bytes.len(), "the write is the whole table");
    for i in 0..SIZE_OF_PALETTE {
        assert!(
            bytes[i * 256..(i + 1) * 256].iter().all(|&b| b == i as u8),
            "row {i} is the table's row"
        );
    }
}

#[test]
fn create_table_is_only_the_flag_clear() {
    let _guard = serial();
    reset();
    // `INTERPAL.CPP:142-237`: the live body is only
    // `InterpolationPaletteChanged = FALSE; return;` (`:234-235`) -- the
    // matcher sat inside `#if (0)` (`:148-233`).
    unsafe { cnc_interpal_td_set_changed(1) };
    create_palette_interpolation_table();
    assert!(!interpolation_palette_changed());
}

#[test]
fn increase_palette_luminance_is_the_shipped_channel_arithmetic() {
    let _guard = serial();
    reset();
    // `INTERPAL.CPP:273`: the loop is `for (int i=0 ; i<SIZE_OF_PALETTE*3 ;
    // i+=3)`, so exactly 256 triples. `:279-281`: each channel adds its own
    // percentage -- `red += red*red_percentage/100` -- integer division
    // truncating. `:283-285`: `MIN (cap,(int)c)` clamps. `:287-289` writes
    // the three bytes back.
    let mut palette = [0u8; PALETTE_BYTES];
    palette[0] = 200; // red   entry 0
    palette[1] = 100; // green entry 0
    palette[2] = 50; // blue  entry 0
    increase_palette_luminance(&mut palette, 50, 50, 50, 255);
    assert_eq!(255, palette[0] as u32, "300 clamps at cap 255");
    assert_eq!(150, palette[1] as u32, "green 100 at +50% is 150");
    assert_eq!(75, palette[2] as u32, "blue 50 at +50% is 75");

    let mut palette = [0u8; PALETTE_BYTES];
    palette[0] = 10;
    palette[1] = 200;
    palette[2] = 255;
    increase_palette_luminance(&mut palette, 100, 10, 0, 210);
    assert_eq!(20, palette[0] as u32, "red 10 at +100% is 20");
    assert_eq!(210, palette[1] as u32, "green 220 clamps at cap 210");
    assert_eq!(210, palette[2], "blue 255 at +0% clamps at cap 210");
}

#[test]
fn interpolate_2x_scale_is_the_compiled_out_body() {
    let _guard = serial();
    reset();
    // `INTERPAL.CPP:321-454`: the entire body lives under `#if (0)`, so the
    // call does nothing -- the flag, the table and `CopyType` all stay put.
    unsafe { cnc_interpal_td_set_changed(1) };
    unsafe { cnc_interpal_td_set_copy_type(2) };
    interpolate_2x_scale(Some(&cstr("/tmp/cnc_interpal_td_2x.tbl")));
    assert!(interpolation_palette_changed());
    assert_eq!(2, copy_type());
    interpolate_2x_scale(None);
    assert!(interpolation_palette_changed());
    assert_eq!(2, copy_type());
}
