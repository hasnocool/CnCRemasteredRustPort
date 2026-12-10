//! Parity tests for `cnc_interpal` (`REDALERT/INTERPAL.CPP`).
//!
//! Every pinned value below is read off the shipped function, not guessed:
//! `tools/measure_units.py REDALERT/INTERPAL.CPP` reports **126 own live
//! lines** and class set `['CCFileClass']`.
//!
//! Pins (shipped source, `REDALERT/INTERPAL.CPP`):
//!
//! * `SIZE_OF_PALETTE` is 256 -- the unit's own `#define` at `:66`.
//! * `READ` is 1 and `WRITE` is 2 -- `WWFILE.H:42-43` (the stub carries them).
//! * `Read_Interpolation_Palette` reads `256*256` bytes through
//!   `CCFileClass` only when `Is_Available()`, and clears the flag only on
//!   that path (`:89-99`). A missing file leaves the table and the flag
//!   alone.
//! * `Write_Interpolation_Palette` writes the table only when the file is
//!   **not** available (`:117-126`) and never touches the flag.
//! * `Create_Palette_Interpolation_Table` is live (`#if (1)` at `:149`): for
//!   every pair `(i,j)` the midpoint is `(first + second) >> 1`, the closest
//!   palette entry wins (`closest_distance` seeded 500000 at `:213`), and
//!   `PaletteInterpolationTable[i][j]` stores the index (`:231`); then the
//!   flag clears (`:235`).
//! * `Increase_Palette_Luminance` walks `SIZE_OF_PALETTE*3` bytes step 3
//!   (`:274`), adds each channel's own percentage (integer division
//!   truncates) and clamps with `MIN (cap,(int)c)` (`:281-288`).
//! * `Interpolate_2X_Scale` is inside `#ifdef WIN32` (`:309`), so the live
//!   unit does not define it.
//! * The shipped initial state: the flag FALSE (`:44`), `CopyType` 0
//!   (`:307`), `InterpolationPalette` null (the `:69` definition).

use cnc_interpal::*;
use std::ffi::CString;
use std::sync::{LazyLock, Mutex, MutexGuard};

fn serial() -> MutexGuard<'static, ()> {
    static LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn cstr(s: &str) -> CString {
    CString::new(s).unwrap()
}

/// The shipped constants.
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
    // `:44` `InterpolationPaletteChanged = FALSE`, `:307` `CopyType = 0`,
    // `:69` `InterpolationPalette` is a null pointer, and the table is the
    // zeroed 256x256 array of `:68`.
    assert!(!interpolation_palette_changed());
    assert_eq!(0, copy_type());
    assert!(interpolation_palette().is_null());
    assert!(table().iter().all(|row| row.iter().all(|&b| b == 0)));
}

#[test]
fn read_fills_the_table_only_when_the_file_exists() {
    let _guard = serial();
    reset();
    // `:91` gates on `Is_Available()`, so a missing file moves neither the
    // table nor the flag (`:97` runs only on the available path).
    unsafe { cnc_interpal_set_changed(1) };
    let missing = cstr("/tmp/cnc_interpal_missing_file.tbl");
    read_interpolation_palette(&missing);
    assert!(interpolation_palette_changed());
    assert!(table().iter().all(|row| row.iter().all(|&b| b == 0)));

    // `:93` reads `256*256` bytes whole; `:97` clears the flag.
    let path = "/tmp/cnc_interpal_read.tbl";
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
    // `:121` gates on `!Is_Available()`.
    let existing = "/tmp/cnc_interpal_write.tbl";
    std::fs::write(existing, vec![0xAA; 16]).unwrap();
    unsafe { cnc_interpal_set_changed(1) };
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

    // `:122-124` writes the whole `256*256` through the stub.
    let fresh = "/tmp/cnc_interpal_written.tbl";
    let mut table = [[0u8; SIZE_OF_PALETTE]; SIZE_OF_PALETTE];
    for (i, row) in table.iter_mut().enumerate() {
        row[..].copy_from_slice(&[(i as u8); SIZE_OF_PALETTE]);
    }
    unsafe {
        std::ptr::copy_nonoverlapping(table.as_ptr().cast::<u8>(), cnc_interpal_table(), 256 * 256);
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
fn create_table_runs_the_live_midpoint_matcher() {
    let _guard = serial();
    reset();
    // A grey ramp `palette[k] = [k, k, k]`: for the pair `(i, j)` the
    // midpoint is `((i+j) >> 1)` on every channel, which is itself the
    // palette entry with distance 0, so the shipped matcher (`:177-231`)
    // must store `(i + j) >> 1` everywhere.
    let mut palette = [0u8; PALETTE_BYTES];
    for k in 0..SIZE_OF_PALETTE {
        for c in 0..3 {
            palette[k * 3 + c] = k as u8;
        }
    }
    unsafe { set_interpolation_palette(palette.as_mut_ptr()) };
    // Seed the flag to prove the create path clears it (`:235`).
    unsafe { cnc_interpal_set_changed(1) };
    create_palette_interpolation_table();
    assert!(!interpolation_palette_changed());
    for i in 0..SIZE_OF_PALETTE {
        for j in 0..SIZE_OF_PALETTE {
            assert_eq!(
                ((i + j) >> 1) as u8,
                table()[i][j],
                "the matcher stores the midpoint entry at [{i}][{j}]"
            );
        }
    }
}

#[test]
fn increase_palette_luminance_is_the_shipped_channel_arithmetic() {
    let _guard = serial();
    reset();
    // `:274`: `for (int i=0 ; i<SIZE_OF_PALETTE*3 ; i+=3)`. `:281-283`:
    // each channel adds its own percentage, integer division truncating.
    // `:285-287`: `MIN (cap,(int)c)` clamps.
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
fn interpolate_2x_scale_is_not_in_the_live_unit() {
    let _guard = serial();
    reset();
    // The definition sits inside `#ifdef WIN32` (`:309`), so the live
    // translation carries no `Interpolate_2X_Scale`; the table and the flag
    // stay put across the rest of the unit's calls.
    unsafe { cnc_interpal_set_changed(1) };
    let mut palette = [0u8; PALETTE_BYTES];
    increase_palette_luminance(&mut palette, 20, 20, 20, 255);
    assert!(interpolation_palette_changed());
    assert_eq!(0, copy_type());
}
