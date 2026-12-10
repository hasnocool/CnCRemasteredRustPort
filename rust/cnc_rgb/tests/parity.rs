use cnc_rgb::{Hsv, Rgb};

/// The original stores 6 bits per channel (`>> 2`) and widens back with
/// `(c << 2) | (c >> 6)`, so 255 becomes 252: the low two bits are lost on the
/// way in and never recovered. These values come from the original C++
/// `RGBClass`, not from an assumption about 6-to-8 bit expansion.
const CASES: &[(u8, u8, u8, u8, i32)] = &[
    // (input r, input g, input b, stored red, red component)
    (255, 255, 255, 63, 252),
    (0, 0, 0, 0, 0),
    (192, 0, 0, 48, 192),
    (168, 0, 0, 42, 168),
];

#[test]
fn components_are_stored_in_six_bits() {
    let white = Rgb::new(255, 255, 255);
    assert_eq!((white.red, white.green, white.blue), (63, 63, 63));
    let black = Rgb::new(0, 0, 0);
    assert_eq!((black.red, black.green, black.blue), (0, 0, 0));
}

#[test]
fn components_widen_by_a_plain_shift() {
    // `(c << 2) | (c >> 6)`, and `c >> 6` is zero for every 6-bit value, so the
    // read side is effectively `c << 2`. That is what the original does.
    for &(r, g, b, stored, comps) in CASES {
        let value = Rgb::new(r, g, b);
        assert_eq!(value.red, stored, "input {r}");
        assert_eq!(value.red_component(), comps, "input {r}");
    }
}

#[test]
fn difference_matches_the_original() {
    // From the original C++ RGBClass::Difference.
    let white = Rgb::new(255, 255, 255);
    let black = Rgb::new(0, 0, 0);
    let red = Rgb::new(255, 0, 0);
    assert_eq!(white.difference(&black), 11907);
    assert_eq!(black.difference(&white), 11907);
    assert_eq!(white.difference(&red), 7938);
    assert_eq!(black.difference(&black), 0);
}

#[test]
fn hsv_of_grey_has_zero_saturation() {
    for level in [0u8, 64, 128, 192, 255] {
        let hsv: Hsv = Rgb::new(level, level, level).to_hsv();
        assert_eq!(hsv.saturation, 0, "level {level}");
        // Value is the widened channel, so 255 reads back as 252.
        let expected = Rgb::new(level, level, level).red_component() as u8;
        assert_eq!(hsv.value, expected, "level {level}");
    }
}

#[test]
fn hsv_of_saturated_red() {
    for level in [16u8, 96, 160, 255] {
        let hsv = Rgb::new(level, 0, 0).to_hsv();
        assert_eq!((hsv.hue, hsv.saturation), (255, 255), "level {level}");
        assert_eq!(hsv.value, Rgb::new(level, 0, 0).red_component() as u8);
    }
}

/// `RGBClass::Set` registers the colour in the current palette that
/// `cnc_palette` owns. The palette test uses indices 0..39, so this uses
/// 40..59.
#[test]
fn set_registers_the_colour_in_the_current_palette() {
    use cnc_palette::current_palette_entry;

    // Rgb::new(255, 0, 0) stores the 6-bit gun triple (63, 0, 0).
    let red = Rgb::new(255, 0, 0);
    red.set(41);
    assert_eq!(
        current_palette_entry(41),
        cnc_palette::Rgb {
            red: 63,
            green: 0,
            blue: 0
        },
        "the gun values, not the 8-bit inputs, land in the palette"
    );

    // The index wraps modulo 256: 297 - 256 = 41.
    let white = Rgb::new(255, 255, 255);
    white.set(297);
    assert_eq!(
        current_palette_entry(41),
        cnc_palette::Rgb {
            red: 63,
            green: 63,
            blue: 63
        }
    );
}
