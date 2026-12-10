// read off the shipped function, not guessed
//
// `TIBERIANDAWN/TEXTBTN.CPP:56-80`, `:96-107`, `:133-153`, `:170-185`,
// `:213-220`, `:239-318` and `:330-373`, with the base bodies read off
// `TIBERIANDAWN/GADGET.CPP:101-117`/`:383-391`/`:668-671` and
// `CONTROL.CPP:70-75`. The display, font and string recorders stand in for
// the screen and the shipped string tables; every computed argument is the
// shipped arithmetic. The Tiberian Dawn values are re-derived from
// `DEFINES.H:1758-1915` and `WWSTD.H:203-219`; they are not Red Alert's
// (`BOXSTYLE_DIS_RAISED` is 4 here, and this game's `Fancy_Text_Print` takes
// the colour index, not a scheme pointer).

use std::ffi::c_char;

use cnc_textbtn_td::*;

/// The recorders are process-global (the differential needs that), so every
/// test that draws holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn bytes(text: &mut Vec<u8>) -> *const c_char {
    text.as_mut_ptr() as *const c_char
}

#[test]
fn the_shipped_style_and_color_values_are_this_games_own() {
    let _serial = serial();
    assert_eq!(anon_0_TPF_8POINT, 0x0002);
    assert_eq!(anon_0_TPF_6PT_GRAD, 0x0006);
    assert_eq!(anon_0_TPF_NOSHADOW, 0x0010);
    assert_eq!(anon_0_TPF_CENTER, 0x0100);
    assert_eq!(anon_0_TPF_MEDIUM_COLOR, 0x1000);
    assert_eq!(anon_0_TPF_BRIGHT_COLOR, 0x2000);
    assert_eq!(anon_0_TPF_USE_GRAD_PAL, 0x4000);

    assert_eq!(BoxStyleEnum_BOXSTYLE_DOWN, 0);
    assert_eq!(BoxStyleEnum_BOXSTYLE_RAISED, 1);
    assert_eq!(BoxStyleEnum_BOXSTYLE_DIS_RAISED, 4);
    assert_eq!(BoxStyleEnum_BOXSTYLE_GREEN_DOWN, 6);
    assert_eq!(BoxStyleEnum_BOXSTYLE_GREEN_RAISED, 7);
    assert_eq!(BoxStyleEnum_BOXSTYLE_GREEN_DIS_RAISED, 9);
    assert_eq!(BoxStyleEnum_BOXSTYLE_COUNT, 12);

    assert_eq!(ColorType_TBLACK, 0);
    assert_eq!(ColorType_GREEN, 3);
    assert_eq!(ColorType_RED, 8);
    assert_eq!(ColorType_BLACK, 12);
    assert_eq!(ColorType_GREY, 13);
    assert_eq!(ColorType_LTGREY, 14);
    assert_eq!(ColorType_WHITE, 15);
}

#[test]
fn the_shipped_constructors_set_the_base_and_the_size() {
    let _serial = serial();
    let mut text = b"Go\0".to_vec();
    let button = unsafe { TextButton::new(9, bytes(&mut text), 0x0102, 10, 20, -1, -1, true) };
    assert_eq!((button.x(), button.y()), (10, 20));
    assert_eq!((button.width(), button.height()), (20, 17));
    assert_eq!(button.id(), 9);
    assert_eq!(
        button.flags(),
        5,
        "ToggleClass passes LEFTPRESS|LEFTRELEASE"
    );
    assert!(button.is_sticky(), "ToggleClass is sticky");
    assert!(button.is_black_border());
    assert_eq!(button.print_flags(), 0x0102);
    assert_eq!(button.string_bytes(), b"Go");
    assert!(
        !button.is_to_repaint(),
        "the char-pointer constructor stores only"
    );

    let fixed = unsafe { TextButton::new(1, bytes(&mut text), 2, 5, 6, 30, 12, false) };
    assert_eq!((fixed.width(), fixed.height()), (30, 12));
}

#[test]
fn the_default_constructor_zeroes_the_layout_and_uses_tpf_8point() {
    let _serial = serial();
    let button = unsafe { TextButton::new_default() };
    assert_eq!(
        (button.x(), button.y(), button.width(), button.height()),
        (0, 0, 0, 0)
    );
    assert_eq!(button.id(), 0);
    assert_eq!(button.flags(), 5);
    assert!(button.is_sticky());
    assert_eq!(button.print_flags(), anon_0_TPF_8POINT as u16);
    assert!(button.string().is_null());
    assert!(!button.is_black_border());
    assert!(!button.is_to_repaint());
}

#[test]
fn the_text_id_constructor_routes_through_text_string_and_flags_redraw() {
    let _serial = serial();
    unsafe { reset_record() };
    let button = unsafe { TextButton::new_text_id(3, 77, 2, 0, 0, -1, -1, false) };
    assert_eq!(button.string_bytes(), b"T77", "the stub's per-id mapping");
    assert_eq!(button.width(), 26, "three bytes, six pixels each, + 8");
    assert!(
        button.is_to_repaint(),
        "Set_Text(char) calls Flag_To_Redraw"
    );
    unsafe {
        assert_eq!(TEXTBTN_RECORD.text_string_calls, 1);
        assert_eq!(TEXTBTN_RECORD.text_string_id, 77);
    }

    unsafe { reset_record() };
    let none = unsafe { TextButton::new_text_id(4, 0, 2, 0, 0, -1, -1, false) };
    assert!(none.string().is_null(), "TXT_NONE is 0");
    assert!(
        !none.is_to_repaint(),
        "TXT_NONE never reaches Set_Text(char)"
    );
    unsafe {
        assert_eq!(TEXTBTN_RECORD.text_string_calls, 0);
    }
}

#[test]
fn an_unforced_unflagged_draw_paints_nothing() {
    let _serial = serial();
    let mut text = b"Go\0".to_vec();
    unsafe {
        reset_record();
        let mut button = TextButton::new(1, bytes(&mut text), 2, 10, 20, 30, 12, false);
        assert!(!button.draw_me(false));
        assert_eq!(TEXTBTN_RECORD.hide_calls, 0);
        assert_eq!(TEXTBTN_RECORD.box_calls, 0);
        assert_eq!(TEXTBTN_RECORD.fancy_calls, 0);
        assert_eq!(TEXTBTN_RECORD.show_calls, 0);
    }
}

#[test]
fn the_repaint_flag_forces_the_next_draw_and_is_consumed() {
    let _serial = serial();
    let mut text = b"Go\0".to_vec();
    unsafe {
        reset_record();
        let mut button = TextButton::new(1, bytes(&mut text), 2, 0, 0, 30, 12, false);
        button.set_to_repaint(true);
        assert!(button.draw_me(false));
        assert!(!button.is_to_repaint());
        assert_eq!(TEXTBTN_RECORD.box_calls, 1);
        assert!(!button.draw_me(false), "the flag was consumed");
        assert_eq!(TEXTBTN_RECORD.box_calls, 1);
    }
}

#[test]
fn the_forced_draw_hides_boxes_and_shows_in_that_order() {
    let _serial = serial();
    let mut text = b"Go\0".to_vec();
    unsafe {
        reset_record();
        let mut button = TextButton::new(1, bytes(&mut text), 1, 10, 20, 30, 12, false);
        assert!(button.draw_me(true));
        let record = &*cnc_textbtn_td_record();
        assert_eq!(record.hide_calls, 1);
        assert_eq!(
            (
                record.hide_x1,
                record.hide_y1,
                record.hide_x2,
                record.hide_y2
            ),
            (10, 20, 40, 32),
            "hide uses X+Width, Y+Height"
        );
        assert_eq!(record.show_calls, 1);
        assert_eq!(record.rect_calls, 0, "no border without IsBlackBorder");
        assert_eq!(record.box_calls, 1);
        assert_eq!(
            (record.box_x, record.box_y, record.box_w, record.box_h),
            (10, 20, 30, 12)
        );
        assert_eq!(record.box_style, BoxStyleEnum_BOXSTYLE_RAISED as i32);
        assert_eq!(record.box_filled, 1, "Draw_Background passes true");
        assert_eq!(record.fancy_calls, 1);
        assert_eq!(record.fancy_fore, ColorType_WHITE as u32);
    }
}

#[test]
fn the_border_is_the_shipped_rect_and_black_colour() {
    let _serial = serial();
    let mut text = b"Go\0".to_vec();
    unsafe {
        reset_record();
        let mut button = TextButton::new(1, bytes(&mut text), 2, 10, 20, 30, 12, true);
        button.draw_background();
        assert_eq!(TEXTBTN_RECORD.rect_calls, 1);
        assert_eq!(
            (
                TEXTBTN_RECORD.rect_x1,
                TEXTBTN_RECORD.rect_y1,
                TEXTBTN_RECORD.rect_x2,
                TEXTBTN_RECORD.rect_y2
            ),
            (9, 19, 42, 34),
            "X-1, Y-1, X+Width+2, Y+Height+2"
        );
        assert_eq!(TEXTBTN_RECORD.rect_color, ColorType_BLACK as i32);
    }
}

#[test]
fn the_plain_background_style_follows_the_disabled_and_pressed_flags() {
    let _serial = serial();
    let mut text = b"Go\0".to_vec();
    unsafe {
        let mut button = TextButton::new(1, bytes(&mut text), 1, 0, 0, 30, 12, false);
        reset_record();
        button.draw_background();
        assert_eq!(TEXTBTN_RECORD.box_style, 1);

        button.set_pressed(true);
        reset_record();
        button.draw_background();
        assert_eq!(TEXTBTN_RECORD.box_style, 0);

        button.set_disabled(true);
        reset_record();
        button.draw_background();
        assert_eq!(
            TEXTBTN_RECORD.box_style, BoxStyleEnum_BOXSTYLE_DIS_RAISED as i32,
            "4, not 3"
        );
    }
}

#[test]
fn the_gradient_background_style_is_the_green_triplet() {
    let _serial = serial();
    let mut text = b"Go\0".to_vec();
    unsafe {
        let mut button = TextButton::new(
            1,
            bytes(&mut text),
            anon_0_TPF_6PT_GRAD as u16,
            0,
            0,
            30,
            12,
            false,
        );
        reset_record();
        button.draw_background();
        assert_eq!(
            TEXTBTN_RECORD.box_style, BoxStyleEnum_BOXSTYLE_GREEN_RAISED as i32,
            "7"
        );

        button.set_pressed(true);
        reset_record();
        button.draw_background();
        assert_eq!(
            TEXTBTN_RECORD.box_style, BoxStyleEnum_BOXSTYLE_GREEN_DOWN as i32,
            "6"
        );

        button.set_disabled(true);
        reset_record();
        button.draw_background();
        assert_eq!(
            TEXTBTN_RECORD.box_style, BoxStyleEnum_BOXSTYLE_GREEN_DIS_RAISED as i32,
            "9"
        );
    }
}

#[test]
fn tpf_8point_shares_a_bit_with_the_gradient_selector() {
    let _serial = serial();
    assert_eq!(
        anon_0_TPF_8POINT & anon_0_TPF_6PT_GRAD,
        0x0002,
        "the shipped selector masks a bitmap, not an equality"
    );
    let mut text = b"Go\0".to_vec();
    unsafe {
        let mut button = TextButton::new(
            1,
            bytes(&mut text),
            anon_0_TPF_8POINT as u16,
            10,
            20,
            30,
            12,
            false,
        );
        reset_record();
        button.draw_background();
        assert_eq!(
            TEXTBTN_RECORD.box_style, BoxStyleEnum_BOXSTYLE_GREEN_RAISED as i32,
            "8-point takes the green branch because 0x0002 & 0x0006"
        );

        reset_record();
        button.draw_text(bytes(&mut text));
        assert_eq!(TEXTBTN_RECORD.fancy_fore, ColorType_GREEN as u32);
        assert_eq!(
            TEXTBTN_RECORD.fancy_flag,
            (0x0002 | 0x4000 | 0x1000 | 0x0100) as u16
        );
    }
}

#[test]
fn the_gradient_text_uses_cc_green_and_the_gradient_palette_bits() {
    let _serial = serial();
    let mut text = b"Go\0".to_vec();
    unsafe {
        let mut button = TextButton::new(
            1,
            bytes(&mut text),
            anon_0_TPF_6PT_GRAD as u16,
            10,
            20,
            30,
            12,
            false,
        );

        reset_record();
        button.draw_text(bytes(&mut text));
        assert_eq!(
            (TEXTBTN_RECORD.fancy_x, TEXTBTN_RECORD.fancy_y),
            (24, 21),
            "X + (Width >> 1) - 1, Y + 1"
        );
        assert_eq!(
            TEXTBTN_RECORD.fancy_fore, ColorType_GREEN as u32,
            "CC_GREEN is GREEN, 3"
        );
        assert_eq!(TEXTBTN_RECORD.fancy_back, ColorType_TBLACK as u32);
        assert_eq!(
            TEXTBTN_RECORD.fancy_flag,
            (0x0006 | 0x4000 | 0x1000 | 0x0100) as u16,
            "style | grad palette | medium colour | center"
        );

        button.set_on(true);
        reset_record();
        button.draw_text(bytes(&mut text));
        assert_eq!(
            TEXTBTN_RECORD.fancy_flag,
            (0x0006 | 0x4000 | 0x2000 | 0x0100) as u16,
            "IsOn selects BRIGHT_COLOR"
        );

        button.set_disabled(true);
        reset_record();
        button.draw_text(bytes(&mut text));
        assert_eq!(
            TEXTBTN_RECORD.fancy_flag,
            (0x0006 | 0x0100) as u16,
            "disabled adds no colour bits"
        );
        assert_eq!(TEXTBTN_RECORD.fancy_fore, ColorType_GREEN as u32);
    }
}

#[test]
fn the_plain_text_colours_are_the_shipped_six_way_selection() {
    let _serial = serial();
    let mut text = b"Go\0".to_vec();
    unsafe {
        let mut button = TextButton::new(1, bytes(&mut text), 1, 10, 20, 30, 12, false);

        reset_record();
        button.draw_text(bytes(&mut text));
        assert_eq!(
            TEXTBTN_RECORD.fancy_fore, ColorType_WHITE as u32,
            "off and unpressed is WHITE, 15"
        );
        assert_eq!(TEXTBTN_RECORD.fancy_flag, (0x0001 | 0x0100) as u16);

        button.set_on(true);
        reset_record();
        button.draw_text(bytes(&mut text));
        assert_eq!(
            TEXTBTN_RECORD.fancy_fore, ColorType_RED as u32,
            "IsOn is RED, 8"
        );

        button.set_on(false);
        button.set_pressed(true);
        reset_record();
        button.draw_text(bytes(&mut text));
        assert_eq!(
            TEXTBTN_RECORD.fancy_fore, ColorType_LTGREY as u32,
            "pressed without NOSHADOW is LTGREY, 14"
        );

        reset_record();
        let mut shaded = TextButton::new(
            1,
            bytes(&mut text),
            (0x0001 | anon_0_TPF_NOSHADOW as i32) as u16,
            10,
            20,
            30,
            12,
            false,
        );
        shaded.set_pressed(true);
        shaded.draw_text(bytes(&mut text));
        assert_eq!(
            TEXTBTN_RECORD.fancy_fore, ColorType_GREY as u32,
            "pressed with NOSHADOW is DKGREY = GREY, 13"
        );

        button.set_disabled(true);
        reset_record();
        button.draw_text(bytes(&mut text));
        assert_eq!(
            TEXTBTN_RECORD.fancy_fore, ColorType_LTGREY as u32,
            "disabled is LTGREY, 14"
        );
    }
}

#[test]
fn draw_text_gates_on_the_stored_string_not_the_argument() {
    let _serial = serial();
    let mut stored = b"Go\0".to_vec();
    let mut other = b"Other\0".to_vec();
    unsafe {
        reset_record();
        let mut empty = TextButton::new_default();
        empty.draw_text(bytes(&mut other));
        assert_eq!(TEXTBTN_RECORD.fancy_calls, 0, "null stored string");

        let mut button = TextButton::new(1, bytes(&mut stored), 2, 0, 0, 30, 12, false);
        let argument = bytes(&mut other);
        reset_record();
        button.draw_text(argument);
        assert_eq!(TEXTBTN_RECORD.fancy_calls, 1);
        assert_eq!(
            TEXTBTN_RECORD.fancy_text, argument,
            "the argument is printed; the stored string only gates"
        );
    }
}

#[test]
fn set_text_stores_and_resizes_exactly_as_shipped() {
    let _serial = serial();
    let mut text = b"abcdef\0".to_vec();
    unsafe {
        let mut button = TextButton::new(1, bytes(&mut text), 2, 0, 0, 30, 12, false);
        button.set_text(bytes(&mut text), true);
        assert_eq!(button.width(), 44, "six bytes, six pixels each, + 8");
        assert_eq!(button.height(), 17, "FontHeight + FontYSpacing + 2");
        assert!(button.is_to_repaint());
        assert_eq!(button.string_bytes(), b"abcdef");

        let mut short = b"x\0".to_vec();
        button.set_text(bytes(&mut short), true);
        assert_eq!(button.width(), 14);
        assert_eq!(button.height(), 17);

        button.set_text(std::ptr::null(), true);
        assert!(button.string().is_null());
        assert_eq!(
            (button.width(), button.height()),
            (14, 17),
            "resize is gated on the stored string, not the argument"
        );
    }
}

#[test]
fn set_text_id_ignores_txt_none_and_otherwise_forwards() {
    let _serial = serial();
    unsafe {
        let mut button = TextButton::new_default();
        reset_record();
        button.set_text_id(0, false);
        assert!(button.string().is_null());
        assert_eq!(TEXTBTN_RECORD.text_string_calls, 0);

        button.set_text_id(123, false);
        assert_eq!(button.string_bytes(), b"T123");
        assert_eq!(TEXTBTN_RECORD.text_string_id, 123);
        assert!(button.is_to_repaint());
        assert_eq!(button.width(), 0, "resize was false");
    }
}

#[test]
fn the_mouse_gate_uses_the_seen_buffer_identity() {
    let _serial = serial();
    let mut text = b"Go\0".to_vec();
    unsafe {
        let mut button = TextButton::new(1, bytes(&mut text), 2, 10, 20, 30, 12, false);
        reset_record();
        textbtn_set_logic_page_raw(0);
        assert!(button.draw_me(true));
        assert_eq!(TEXTBTN_RECORD.hide_calls, 0);
        assert_eq!(TEXTBTN_RECORD.show_calls, 0);
        assert_eq!(TEXTBTN_RECORD.box_calls, 1, "the body still draws");

        textbtn_set_logic_page_raw(1);
        reset_record();
        assert!(button.draw_me(true));
        assert_eq!(TEXTBTN_RECORD.hide_calls, 1);
        assert_eq!(TEXTBTN_RECORD.show_calls, 1);
    }
}

#[test]
fn the_font_globals_drive_the_fitted_height() {
    let _serial = serial();
    let mut text = b"Go\0".to_vec();
    unsafe {
        textbtn_set_font(9, 4);
        let button = TextButton::new(1, bytes(&mut text), 2, 0, 0, -1, -1, false);
        assert_eq!(button.height(), 15, "9 + 4 + 2");
        textbtn_set_font(12, 3);
    }
}

#[test]
fn the_style_is_stored_verbatim() {
    let _serial = serial();
    let mut text = b"Go\0".to_vec();
    unsafe {
        let mut button = TextButton::new(1, bytes(&mut text), 0x0102, 0, 0, 30, 12, false);
        button.set_style(0x0201);
        assert_eq!(button.print_flags(), 0x0201);
    }
}
