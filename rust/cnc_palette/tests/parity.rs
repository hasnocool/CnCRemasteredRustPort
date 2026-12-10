//! Reference-value tests for `cnc_palette`.
//!
//! Every expected value is computed by hand from the original C++ in
//! `PALETTEC.CPP` / `RGB.CPP`, not by running the Rust code. The gun scale is
//! 0..63 and `Adjust` is `c + ((dst - c) * ratio) / 256` with C++ truncation
//! toward zero, which for the negative values below means rounding *up* in
//! magnitude (e.g. `-2000 / 256 == -7`).

use cnc_palette::{current_palette_entry, set_index, Palette, Rgb};

/// All 256 entries come from the constructor argument, exactly as
/// `PaletteClass::PaletteClass(RGBClass const &)` fills them.
#[test]
fn construct_fills_every_entry() {
    let palette = Palette::new();
    // `Palette::new` constructs from black.
    assert_eq!(
        palette.get(0),
        Rgb {
            red: 0,
            green: 0,
            blue: 0
        }
    );
    assert_eq!(
        palette.get(255),
        Rgb {
            red: 0,
            green: 0,
            blue: 0
        }
    );
}

/// `operator[]` wraps modulo `COLOR_COUNT`, in both directions.
#[test]
fn indexing_wraps_modulo_256() {
    let mut palette = Palette::new();
    palette.set_entry(
        7,
        &Rgb {
            red: 9,
            green: 18,
            blue: 27,
        },
    );
    assert_eq!(
        palette.get(7 + 256),
        Rgb {
            red: 9,
            green: 18,
            blue: 27
        }
    );
    assert_eq!(
        palette.get(7 + 512),
        Rgb {
            red: 9,
            green: 18,
            blue: 27
        }
    );
}

/// `PaletteClass::Adjust(ratio)` fades toward `BlackColor` with
/// `c + (dst - c) * ratio / 256`, C++ truncation.
#[test]
fn adjust_toward_black() {
    let mut palette = Palette::new();
    for i in 0..256 {
        palette.set_entry(
            i,
            &Rgb {
                red: 20,
                green: 40,
                blue: 60,
            },
        );
    }

    // ratio 128 = exactly half, no rounding: (20,40,60) -> (10,20,30).
    palette.adjust(128);
    assert_eq!(
        palette.get(0),
        Rgb {
            red: 10,
            green: 20,
            blue: 30
        }
    );
    assert_eq!(
        palette.get(255),
        Rgb {
            red: 10,
            green: 20,
            blue: 30
        }
    );
}

/// The truncation case: `-2000 / 256 == -7` in C++, not `-8`.
#[test]
fn adjust_truncates_toward_zero() {
    let mut palette = Palette::new();
    for i in 0..256 {
        palette.set_entry(
            i,
            &Rgb {
                red: 20,
                green: 40,
                blue: 60,
            },
        );
    }
    // red:   20 + (-20*100)/256 = 20 - 7  = 13
    // green: 40 + (-40*100)/256 = 40 - 15 = 25
    // blue:  60 + (-60*100)/256 = 60 - 23 = 37
    palette.adjust(100);
    assert_eq!(
        palette.get(3),
        Rgb {
            red: 13,
            green: 25,
            blue: 37
        }
    );
}

/// `PaletteClass::Adjust(ratio, palette)` fades toward another palette,
/// entry by entry.
#[test]
fn adjust_toward_another_palette() {
    let mut palette = Palette::new();
    let mut other = Palette::new();
    for i in 0..256 {
        palette.set_entry(
            i,
            &Rgb {
                red: 20,
                green: 40,
                blue: 60,
            },
        );
        other.set_entry(
            i,
            &Rgb {
                red: 60,
                green: 40,
                blue: 20,
            },
        );
    }
    // red:   20 + (60-20)*128/256 = 40
    // green: 40 + 0               = 40
    // blue:  60 + (20-60)*128/256 = 40
    palette.adjust_toward(128, &other);
    assert_eq!(
        palette.get(100),
        Rgb {
            red: 40,
            green: 40,
            blue: 40
        }
    );
}

/// `PaletteClass::Partial_Adjust(ratio, lut)` only touches entries the LUT
/// selects (non-zero).
#[test]
fn partial_adjust_touches_only_selected_entries() {
    let mut palette = Palette::new();
    for i in 0..256 {
        palette.set_entry(
            i,
            &Rgb {
                red: 20,
                green: 40,
                blue: 60,
            },
        );
    }
    let mut lut = [0u8; 256];
    lut[5] = 1;
    lut[250] = 0xFF;
    palette.partial_adjust(128, &lut);
    assert_eq!(
        palette.get(5),
        Rgb {
            red: 10,
            green: 20,
            blue: 30
        }
    );
    assert_eq!(
        palette.get(250),
        Rgb {
            red: 10,
            green: 20,
            blue: 30
        }
    );
    // Untouched neighbours keep the original value.
    assert_eq!(
        palette.get(4),
        Rgb {
            red: 20,
            green: 40,
            blue: 60
        }
    );
    assert_eq!(
        palette.get(6),
        Rgb {
            red: 20,
            green: 40,
            blue: 60
        }
    );
}

/// `Closest_Color` scans from index 0 and keeps the first strict minimum,
/// which is why a tie resolves to the lowest index.
#[test]
fn closest_color_matches_the_original_scan() {
    let mut palette = Palette::new();
    palette.set_entry(
        0,
        &Rgb {
            red: 63,
            green: 0,
            blue: 0,
        },
    );
    palette.set_entry(
        1,
        &Rgb {
            red: 0,
            green: 63,
            blue: 0,
        },
    );

    // Entry 0: 62*62+1+1 = 3846; entry 1: 1+62*62+1 = 3846 (tie, not lower);
    // every black entry: 3. First black entry is index 2.
    assert_eq!(
        palette.closest_color(&Rgb {
            red: 1,
            green: 1,
            blue: 1
        }),
        2
    );

    // Entry 0: 9+25+25 = 59 wins outright.
    assert_eq!(
        palette.closest_color(&Rgb {
            red: 60,
            green: 5,
            blue: 5
        }),
        0
    );

    // Entry 1: 1+3364+25 = 3390 beats entry 0's 3846 and black's 3650.
    assert_eq!(
        palette.closest_color(&Rgb {
            red: 5,
            green: 60,
            blue: 5
        }),
        1
    );
}

/// `operator==` / `operator!=` compare the full 256-entry array.
#[test]
fn equality_compares_all_entries() {
    let a = Palette::new();
    let b = Palette::new();
    assert!(a.equals(&b));
    assert!(!a.differs(&b));

    let mut c = Palette::new();
    c.set_entry(
        199,
        &Rgb {
            red: 1,
            green: 2,
            blue: 3,
        },
    );
    assert!(a.differs(&c));
    assert!(!a.equals(&c));
}

/// `Get_Data` exposes the raw 768-byte palette in entry order.
#[test]
fn data_is_seven_hundred_sixty_eight_bytes_in_entry_order() {
    let mut palette = Palette::new();
    palette.set_entry(
        1,
        &Rgb {
            red: 1,
            green: 2,
            blue: 3,
        },
    );
    palette.set_entry(
        255,
        &Rgb {
            red: 60,
            green: 30,
            blue: 15,
        },
    );
    let data = palette.data();
    assert_eq!(data.len(), 768);
    assert_eq!(&data[0..3], &[0, 0, 0]);
    assert_eq!(&data[3..6], &[1, 2, 3]);
    assert_eq!(&data[765..768], &[60, 30, 15]);
}

/// `RGBClass::Set` writes the colour into the current palette at the index
/// wrapped modulo 256, including for a negative index (the original converts
/// to `unsigned` before the `% COLOR_COUNT`).
#[test]
fn rgb_set_writes_the_current_palette() {
    // cnc_rgb's tests use 40..59 and cnc_hsv's use 60..79, so 0..39 is ours.
    set_index(7, 10, 20, 30);
    assert_eq!(
        current_palette_entry(7),
        Rgb {
            red: 10,
            green: 20,
            blue: 30
        }
    );

    // 258 % 256 == 2.
    set_index(258, 1, 2, 3);
    assert_eq!(
        current_palette_entry(2),
        Rgb {
            red: 1,
            green: 2,
            blue: 3
        }
    );

    // -1 becomes 0xFFFFFFFF, and 0xFFFFFFFF % 256 == 255.
    set_index(-1, 63, 31, 15);
    assert_eq!(
        current_palette_entry(255),
        Rgb {
            red: 63,
            green: 31,
            blue: 15
        }
    );

    // The generated `RGBClass::Set` behind `Rgb::set` lands in the same place.
    let colour = Rgb {
        red: 11,
        green: 22,
        blue: 33,
    };
    colour.set(33);
    assert_eq!(current_palette_entry(33), colour);
}
