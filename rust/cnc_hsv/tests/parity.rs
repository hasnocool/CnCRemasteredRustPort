use cnc_hsv::{Hsv, Rgb};

/// (hue, saturation, value) -> stored RGB channels, from the original C++
/// `operator RGBClass()`. The stored channels are 6 bits each, so 255 maps to 63.
const CASES: &[(u8, u8, u8, u8, u8, u8)] = &[
    (0, 0, 0, 0, 0, 0),
    (0, 0, 255, 63, 63, 63),
    (0, 255, 255, 63, 0, 0),
    (0, 255, 128, 32, 0, 0),
    (85, 255, 255, 0, 63, 0),
    (170, 255, 255, 0, 0, 63),
    (255, 255, 255, 63, 0, 0),
    (0, 128, 192, 48, 23, 23),
    (43, 255, 64, 15, 16, 0),
    (128, 64, 200, 37, 50, 50),
    (213, 171, 99, 24, 8, 24),
];

#[test]
fn hsv_converts_to_the_original_rgb() {
    for &(h, s, v, r, g, b) in CASES {
        let rgb: Rgb = Hsv::new(h, s, v).to_rgb();
        assert_eq!(
            (rgb.red, rgb.green, rgb.blue),
            (r, g, b),
            "hsv({h},{s},{v})"
        );
    }
}

#[test]
fn value_is_preserved_for_grey() {
    for level in [0u8, 64, 128, 192, 255] {
        let grey = Hsv::new(0, 0, level);
        assert_eq!(grey.value_component(), i32::from(level));
        // Zero saturation means no hue influence, so the RGB is a flat grey.
        let rgb = grey.to_rgb();
        assert_eq!(
            (rgb.red, rgb.green, rgb.blue),
            (level >> 2, level >> 2, level >> 2)
        );
    }
}

#[test]
fn saturated_hues_land_on_the_expected_primaries() {
    // Hue 0/255 is red, 85 is green, 170 is blue, at full saturation and value.
    assert_eq!(
        Hsv::new(0, 255, 255).to_rgb(),
        Rgb {
            red: 63,
            green: 0,
            blue: 0
        }
    );
    assert_eq!(
        Hsv::new(85, 255, 255).to_rgb(),
        Rgb {
            red: 0,
            green: 63,
            blue: 0
        }
    );
    assert_eq!(
        Hsv::new(170, 255, 255).to_rgb(),
        Rgb {
            red: 0,
            green: 0,
            blue: 63
        }
    );
}

#[test]
fn black_is_black_whatever_the_hue() {
    for hue in [0u8, 32, 64, 128, 192, 255] {
        let rgb = Hsv::new(hue, 255, 0).to_rgb();
        assert_eq!(
            rgb,
            Rgb {
                red: 0,
                green: 0,
                blue: 0
            },
            "hue {hue}"
        );
    }
}

#[test]
fn hsv_round_trips_through_its_components() {
    for &(h, s, v, _, _, _) in CASES {
        let value = Hsv::new(h, s, v);
        assert_eq!((value.hue, value.saturation, value.value), (h, s, v));
    }
}

/// `HSVClass::Set` converts to RGB and registers the colour in the current
/// palette that `cnc_palette` owns. The other crates' tests use 0..59, so this
/// uses 60..79.
#[test]
fn set_converts_then_registers_in_the_current_palette() {
    use cnc_palette::current_palette_entry;

    // Hue 0, full saturation, full value converts to pure red (63, 0, 0) in
    // gun values -- the same conversion `to_rgb` is verified against above.
    let red = Hsv::new(0, 255, 255);
    red.set(61);
    assert_eq!(
        current_palette_entry(61),
        cnc_palette::Rgb {
            red: 63,
            green: 0,
            blue: 0
        }
    );

    // What lands in the palette is exactly what `to_rgb` computes.
    let colour = Hsv::new(85, 128, 200);
    colour.set(62);
    let rgb = colour.to_rgb();
    assert_eq!(
        current_palette_entry(62),
        cnc_palette::Rgb {
            red: rgb.red,
            green: rgb.green,
            blue: rgb.blue
        }
    );
}
