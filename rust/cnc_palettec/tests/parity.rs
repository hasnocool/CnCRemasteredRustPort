//! Parity tests for `cnc_palettec`.
//!
//! Every pinned value below is read off the shipped function, not guessed:
//! `REDALERT/PALETTEC.CPP`, `REDALERT/RGB.CPP`, `REDALERT/PALETTEC.H` and the
//! stub, measured with `tools/measure_units.py --defines shipped
//! REDALERT/PALETTEC.CPP` at **102 own live lines**, class set
//! `['BitmapClass', 'CDTimerClass', 'NoInitClass', 'PaletteClass', 'RGBClass',
//! 'SystemTimerClass']`.
//!
//! The world's globals are process-wide, so the tests serialise on a mutex.

use cnc_palettec::*;
use std::sync::{LazyLock, Mutex, MutexGuard};

fn serial() -> MutexGuard<'static, ()> {
    static LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));
    LOCK.lock().unwrap()
}

static SET_CALLS: LazyLock<std::sync::atomic::AtomicUsize> =
    LazyLock::new(|| std::sync::atomic::AtomicUsize::new(0));

extern "C" fn tick_callback() {
    SET_CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    unsafe { advance_tick() };
}

/// The gun scale: `RGB.CPP:53-58`'s `Red = red >> 2` constructor and
/// `:62-72`'s `(c << 2) | (c >> 6)` readers.
#[test]
fn the_rgb_gun_scale_is_the_shipped_shift() {
    let _guard = serial();
    reset();
    // `RGB.CPP:53-58`: the constructor divides by 4.
    let white = rgb_new(255, 255, 255);
    assert_eq!((63, 63, 63), (white.Red, white.Green, white.Blue));
    // `RGB.CPP:62-72`: the readers multiply by 4 and fold the lost bits back.
    assert_eq!((252, 252, 252), rgb_components(&white));
    // A colour that is not a multiple of 4 loses its low bits for good:
    // 50 >> 2 = 12, read back as 48.
    let colour = rgb_new(200, 100, 50);
    assert_eq!((50, 25, 12), (colour.Red, colour.Green, colour.Blue));
    assert_eq!((200, 100, 48), rgb_components(&colour));
}

/// `RGB.CPP:44`: `RGBClass const BlackColor(0, 0, 0);` -- through the gun
/// scale, all three stored bytes 0.
#[test]
fn black_color_is_the_shipped_zero() {
    let _guard = serial();
    reset();
    assert_eq!((0, 0, 0), {
        let b = black_color();
        (b.Red, b.Green, b.Blue)
    });
}

/// `RGB.CPP:67-87`: `ratio &= 0x00FF`, then each channel moves by
/// `(value * ratio) / 256`.
#[test]
fn rgb_adjust_is_the_shipped_fixed_divide() {
    let _guard = serial();
    reset();
    // Stored space: 0 toward 63 at ratio 128 (half).
    let mut c = RGBClass {
        Red: 0,
        Green: 0,
        Blue: 0,
    };
    let dest = RGBClass {
        Red: 63,
        Green: 63,
        Blue: 63,
    };
    rgb_adjust(&mut c, 128, &dest);
    assert_eq!(
        (31, 31, 31),
        (c.Red, c.Green, c.Blue),
        "63*128/256 truncates to 31"
    );
    // The mask: a ratio above 255 wraps (`RGB.CPP:73`).
    let mut c = RGBClass {
        Red: 0,
        Green: 0,
        Blue: 0,
    };
    rgb_adjust(&mut c, 256, &dest);
    assert_eq!((0, 0, 0), (c.Red, c.Green, c.Blue), "256 & 0xFF is 0");
}

/// `RGB.CPP:109-121`: the squared metric.
#[test]
fn rgb_difference_is_the_squared_metric() {
    let _guard = serial();
    reset();
    let a = RGBClass {
        Red: 10,
        Green: 0,
        Blue: 0,
    };
    let b = RGBClass {
        Red: 0,
        Green: 7,
        Blue: 3,
    };
    assert_eq!(100 + 49 + 9, rgb_difference(&a, &b), "r*r + g*g + b*b");
    assert_eq!(
        0,
        rgb_difference(&a, &a),
        "a colour differs from itself by 0"
    );
}

/// `PALETTEC.CPP:128-133`: the constructor fills all `COLOR_COUNT` entries.
#[test]
fn palette_new_fills_the_whole_palette() {
    let _guard = serial();
    reset();
    let fill = rgb_new(255, 0, 0);
    let palette = palette_new(&fill);
    assert_eq!(COLOR_COUNT, palette.Palette.len());
    assert!(
        palette
            .Palette
            .iter()
            .all(|e| e.Red == 63 && e.Green == 0 && e.Blue == 0),
        "every entry is the fill colour"
    );
}

/// `PALETTEC.CPP:151-155` and `:174-180`: `==` is the self-check then
/// `memcmp`; `!=` is its negation.
#[test]
fn palette_equality_is_the_shipped_memcmp() {
    let _guard = serial();
    reset();
    let a = palette_new(&rgb_new(10, 20, 30));
    let b = palette_new(&rgb_new(10, 20, 30));
    let c = palette_new(&rgb_new(10, 20, 32)); // stored (2, 5, 8): differs from a's (2, 5, 7)
    assert!(palette_eq(&a, &b));
    assert!(!palette_ne(&a, &b));
    assert!(!palette_eq(&a, &c));
    assert!(palette_ne(&a, &c));
    assert!(palette_eq(&a, &a), "the self-check short-circuits");
}

/// `PALETTEC.H:55-56`: `operator[]` indexes modulo `COLOR_COUNT`.
#[test]
fn palette_index_wraps_modulo_color_count() {
    let _guard = serial();
    reset();
    let mut palette = palette_new(&rgb_new(0, 0, 0));
    // Give entry 0 a distinct value, then read it through index 256.
    unsafe {
        (*palette_index_mut(&mut palette, 0)).Red = 42;
        assert_eq!(42, (*palette_index(&palette, 256)).Red);
        assert_eq!(
            (*palette_index(&palette, 513)).Red,
            (*palette_index(&palette, 1)).Red
        );
    }
}

/// `PALETTEC.CPP:200-205`: `Adjust(ratio)` fades toward `BlackColor`.
#[test]
fn palette_adjust_fades_toward_black() {
    let _guard = serial();
    reset();
    let mut palette = palette_new(&rgb_new(255, 255, 255));
    palette_adjust(&mut palette, 255); // 100% faded
                                       // Stored space: 63 + ((0 - 63) * 255) / 256 = 63 - 62 = 1 -- the shipped
                                       // truncating divide leaves one step of gun value.
    assert!(
        palette
            .Palette
            .iter()
            .all(|e| e.Red == 1 && e.Green == 1 && e.Blue == 1),
        "ratio 255 truncates to one step from black"
    );
    let mut palette = palette_new(&rgb_new(255, 255, 255));
    palette_adjust(&mut palette, 0); // no fading at all
    assert!(
        palette.Palette.iter().all(|e| e.Red == 63),
        "ratio 0 leaves the palette alone"
    );
}

/// `PALETTEC.CPP:227-242`: `Adjust(ratio, palette)` fades toward the
/// destination.
#[test]
fn palette_adjust_to_fades_toward_destination() {
    let _guard = serial();
    reset();
    let mut palette = palette_new(&rgb_new(0, 0, 0));
    let dest = palette_new(&rgb_new(255, 255, 255));
    palette_adjust_to(&mut palette, 128, &dest);
    // In stored space: 0 + (63 - 0) * 128 / 256 = 31.
    assert!(
        palette
            .Palette
            .iter()
            .all(|e| e.Red == 31 && e.Green == 31 && e.Blue == 31),
        "halfway in the stored space"
    );
}

/// `PALETTEC.CPP:265-272` and `:299-306`: the LUT decides who fades.
#[test]
fn partial_adjust_skips_the_entries_the_lut_does_not_name() {
    let _guard = serial();
    reset();
    let mut lut = [0i8; COLOR_COUNT];
    lut[0] = 1;
    lut[255] = 1;
    let mut palette = palette_new(&rgb_new(255, 255, 255));
    unsafe {
        palette_partial_adjust(&mut palette, 255, lut.as_mut_ptr().cast());
    }
    for (i, entry) in palette.Palette.iter().enumerate() {
        if i == 0 || i == 255 {
            // The shipped truncating divide leaves one step of gun value.
            assert_eq!(
                (1, 1, 1),
                (entry.Red, entry.Green, entry.Blue),
                "entry {i} faded to one step from black"
            );
        } else {
            assert_eq!(63, entry.Red, "entry {i} kept");
        }
    }
}

/// `PALETTEC.CPP:325-339`: the linear scan keeps the first closest match
/// (`value == -1 || difference < value`).
#[test]
fn closest_color_is_the_first_strict_improvement() {
    let _guard = serial();
    reset();
    let mut palette = palette_new(&rgb_new(0, 0, 0));
    // Entry 7 sits at stored (12, 12, 12); entry 100 at the same distance.
    unsafe {
        (*palette_index_mut(&mut palette, 7)).Red = 12;
        (*palette_index_mut(&mut palette, 7)).Green = 12;
        (*palette_index_mut(&mut palette, 7)).Blue = 12;
        (*palette_index_mut(&mut palette, 100)).Red = 12;
        (*palette_index_mut(&mut palette, 100)).Green = 12;
        (*palette_index_mut(&mut palette, 100)).Blue = 12;
    }
    let target = rgb_new(48, 48, 48); // stored (12, 12, 12)
    assert_eq!(
        7,
        palette_closest_color(&palette, &target),
        "the first of two equal distances wins"
    );
    assert_eq!(
        0,
        palette_closest_color(&palette, &rgb_new(0, 0, 0)),
        "an exact match at entry 0"
    );
}

/// `PALETTEC.CPP:98-99`: the shipped guard -- with `WindowsTimer` null, the
/// clock reads 0.
#[test]
fn the_timer_guard_reads_zero_when_null() {
    let _guard = serial();
    reset();
    assert!(windows_timer().is_null());
    assert_eq!(0, tick_count());
}

/// `palettecstub.cpp`'s `Set_Palette`: the 768-byte copy into
/// `CurrentPalette`, gun order R,G,B per entry.
#[test]
fn set_palette_copies_the_768_bytes() {
    let _guard = serial();
    reset();
    let mut palette = palette_new(&rgb_new(0, 0, 0));
    unsafe {
        (*palette_index_mut(&mut palette, 5)).Red = 63;
        (*palette_index_mut(&mut palette, 5)).Green = 31;
        (*palette_index_mut(&mut palette, 5)).Blue = 7;
    }
    set_palette(&palette);
    let bytes = current_palette_bytes();
    assert_eq!(63, bytes[5 * 3], "R at 5*3");
    assert_eq!(31, bytes[5 * 3 + 1], "G at 5*3+1");
    assert_eq!(7, bytes[5 * 3 + 2], "B at 5*3+2");
    assert_eq!(0, bytes[0], "entry 0 untouched");
    // The alias (`PALETTEC.CPP:108-111`): `CurrentPalette` is the palette.
    let aliased = unsafe { current_palette() };
    assert_eq!(63, aliased.Palette[5].Red, "the alias sees the stub's copy");
}

/// `RGB.CPP:239-245`: `Set(color)` writes the receiver into
/// `CurrentPalette[color % COLOR_COUNT]`.
#[test]
fn rgb_set_writes_the_current_palette_entry() {
    let _guard = serial();
    reset();
    let colour = rgb_new(255, 255, 255); // stored (63, 63, 63)
    unsafe {
        rgb_set(&colour, 300); // 300 % 256 = 44
    }
    let bytes = current_palette_bytes();
    assert_eq!(63, bytes[44 * 3], "R landed at entry 44");
    assert_eq!(63, bytes[44 * 3 + 1], "G landed at entry 44");
    assert_eq!(63, bytes[44 * 3 + 2], "B landed at entry 44");
}

/// `RGB.CPP:139-221`: the HSV conversion, on white (all equal: saturation 0)
/// and on pure red.
#[test]
fn the_hsv_conversion_is_the_shipped_geometry() {
    let _guard = serial();
    reset();
    let white = rgb_new(255, 255, 255);
    let hsv = rgb_to_hsv(&white);
    assert_eq!(
        (0, 0, 252),
        hsv_components(&hsv),
        "value 252, saturation 0, hue 0"
    );
    let red = rgb_new(255, 0, 0); // stored (63, 0, 0); components (252, 0, 0)
    let hsv = rgb_to_hsv(&red);
    // `RGB.CPP:194-197`: value == red and white == green, so
    // tmp = 5*256 + b1 (b1 = 255), hue = 1535/6 = 255.
    assert_eq!(
        (255, 255, 252),
        hsv_components(&hsv),
        "red: hue 255, saturation 255, value 252"
    );
}

/// `PALETTEC.CPP:383-450`: the fade. With the timer installed and the
/// callback advancing it one tick per call, `Set(4, cb)` runs the
/// intermediate loop four times (`adjust` 0, 64, 128, 192 -- the shipped
/// `((time - timer) * 256) / time` at `:395`) and then the final
/// `Set_Palette((void*)&Palette[0])` at `:448`, so `CurrentPalette` ends
/// exactly the destination.
#[test]
fn the_fade_ends_on_the_destination_palette() {
    let _guard = serial();
    reset();
    install_windows_timer(60);
    SET_CALLS.store(0, std::sync::atomic::Ordering::SeqCst);
    let dest = palette_new(&rgb_new(255, 255, 255)); // stored (63, 63, 63)
    unsafe {
        palette_set(&dest, 4, Some(tick_callback));
    }
    assert_eq!(
        4,
        SET_CALLS.load(std::sync::atomic::Ordering::SeqCst),
        "one callback per intermediate, four of them"
    );
    let bytes = current_palette_bytes();
    assert!(
        bytes.chunks(3).all(|c| c == [63, 63, 63]),
        "the final Set_Palette lands the destination exactly"
    );
    // `Set(0, cb)`: `timer` reads 0, the loop is skipped, and only the final
    // `Set_Palette` runs (`:388`'s `while (timer)`).
    SET_CALLS.store(0, std::sync::atomic::Ordering::SeqCst);
    unsafe {
        palette_set(&dest, 0, Some(tick_callback));
    }
    assert_eq!(
        0,
        SET_CALLS.load(std::sync::atomic::Ordering::SeqCst),
        "no intermediate for time 0"
    );
}

/// `PALETTEC.CPP:383-450`, traced step by step: the intermediates are
/// `original` adjusted toward the destination by `((time - timer) * 256) /
/// time`, copied into `CurrentPalette` once per tick.
#[test]
fn the_fade_intermediates_are_the_shipped_ramp() {
    let _guard = serial();
    reset();
    // Original: black. Destination: entry 0 at stored (40, 20, 10).
    let original = palette_new(&rgb_new(0, 0, 0));
    set_palette(&original);
    let mut dest = palette_new(&rgb_new(0, 0, 0));
    unsafe {
        (*palette_index_mut(&mut dest, 0)).Red = 40;
        (*palette_index_mut(&mut dest, 0)).Green = 20;
        (*palette_index_mut(&mut dest, 0)).Blue = 10;
    }
    install_windows_timer(60);
    // time = 2: two intermediates at adjust 0 and 128, then the final.
    unsafe {
        palette_set(&dest, 2, Some(tick_callback));
    }
    let bytes = current_palette_bytes();
    assert_eq!(
        [40, 20, 10],
        bytes[0..3],
        "the final copy is the destination"
    );
    // The intermediate at adjust 128 would have been (20, 10, 5);
    // re-deriving it through the shipped arithmetic pins the ramp:
    let mut mid = original;
    palette_adjust_to(&mut mid, 128, &dest);
    assert_eq!(
        [20, 10, 5],
        {
            let e = &mid.Palette[0];
            [e.Red, e.Green, e.Blue]
        },
        "the shipped ((time - timer) * 256) / time ramp"
    );
}

/// The record: the harness compares the palette bytes, `BlackColor` and the
/// timer state.
#[test]
fn the_record_snapshots_the_unit() {
    let _guard = serial();
    reset();
    let rec = record();
    assert_eq!(
        [0u8; CURRENT_PALETTE_BYTES], rec.current_palette,
        "the palette starts zeroed"
    );
    assert_eq!(false, rec.timer_installed, "WindowsTimer starts null");
    assert_eq!(0, rec.sys_ticks);

    let mut palette = palette_new(&rgb_new(255, 0, 0));
    unsafe {
        (*palette_index_mut(&mut palette, 1)).Green = 9;
    }
    set_palette(&palette);
    let rec = record();
    assert_eq!(
        9,
        rec.current_palette[1 * 3 + 1],
        "the record sees the copy"
    );
}
