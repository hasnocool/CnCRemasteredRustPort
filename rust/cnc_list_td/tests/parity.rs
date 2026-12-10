//! Parity pins for `cnc_list_td` against the shipped `TIBERIANDAWN/LIST.CPP`
//! arithmetic (see `cpp/harness/list_td_diff.cpp` for the full differential).

use cnc_list_td::*;
use std::ffi::{c_char, CString};
use std::sync::Mutex;
static LOCK: Mutex<()> = Mutex::new(());

static UP: u8 = 0;
static DOWN: u8 = 0;

fn text(s: &str) -> *const c_char {
    Box::leak(CString::new(s).unwrap().into_boxed_c_str()).as_ptr()
}

#[test]
fn constructor_geometry_line_count_and_fancy_call() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        cnc_list_td_font_set(11, 2);
        cnc_list_td_frame_set(12, 9);
        cnc_list_td_record_reset();
        let l = cnc_list_td_create(
            7,
            10,
            20,
            100,
            49,
            0x0123,
            &UP as *const u8 as *const _,
            &DOWN as *const u8 as *const _,
        );
        // LineHeight = 11 + 2 - 1 = 12; LineCount = (49-1)/12 = 4.
        assert_eq!(cnc_list_td_get_line_height(l), 12);
        assert_eq!(cnc_list_td_get_line_count(l), 4);
        assert_eq!(cnc_list_td_get_up_x(l), 98);
        assert_eq!(cnc_list_td_get_down_y(l), 60);
        assert_eq!(cnc_list_td_get_scroll_y(l), 29);
        assert_eq!(cnc_list_td_get_scroll_height(l), 31);
        assert_eq!(cnc_list_td_get_id(l), 7);
        assert_eq!(cnc_list_td_get_flags(l), LEFTPRESS | LEFTRELEASE | KEYBOARD);
        // The TD constructor calls Fancy_Text_Print(TXT_NONE, 0, 0, TBLACK,
        // TBLACK, TextFlags) live (the RA copy has it commented out).
        let rec = &*cnc_list_td_record_get();
        assert_eq!(rec.FancyCalls, 1);
        assert_eq!(rec.FancyTextArg, 0);
        assert_eq!(rec.FancyFore, 0);
        assert_eq!(rec.FancyFlag, 0x0123);
        cnc_list_td_destroy(l);
    }
}

#[test]
fn add_activates_scroll_bar_and_narrows() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        cnc_list_td_font_set(10, 1);
        cnc_list_td_frame_set(12, 9);
        let l = cnc_list_td_create(
            1,
            0,
            0,
            100,
            41,
            0,
            &UP as *const u8 as *const _,
            &DOWN as *const u8 as *const _,
        );
        // LineHeight 10, LineCount 4: fifth item activates the bar.
        for (i, s) in ["a", "b", "c", "d", "e"].iter().enumerate() {
            assert_eq!(cnc_list_td_add_item_text(l, text(s)), i as i32);
        }
        assert_eq!(cnc_list_td_get_is_scroll_active(l), 1);
        assert_eq!(cnc_list_td_get_width(l), 88);
        assert_eq!(cnc_list_td_get_scroll_maximum(l), 5);
        assert_eq!(cnc_list_td_get_scroll_thumb(l), 4);
        assert_eq!(cnc_list_td_add_item_text(l, std::ptr::null()), 4);
        assert_eq!(cnc_list_td_add_item_int(l, 0), 4);
        cnc_list_td_destroy(l);
    }
}

#[test]
fn selection_keeps_old_out_of_range_and_view_goes_negative() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        cnc_list_td_font_set(10, 1);
        cnc_list_td_frame_set(12, 9);
        let l = cnc_list_td_create(
            1,
            0,
            0,
            100,
            41,
            0,
            &UP as *const u8 as *const _,
            &DOWN as *const u8 as *const _,
        );
        for s in ["a", "b", "c", "d", "e", "f"] {
            cnc_list_td_add_item_text(l, text(s));
        }
        // Step returns the old index; a negative step target below zero is
        // kept by the shipped body (-4 < Count).
        cnc_list_td_set_selected_index_int(l, 5);
        assert_eq!(cnc_list_td_step_selected_index(l, -9), 5);
        assert_eq!(cnc_list_td_get_selected_index(l), -4);
        // TD Set_Selected_Index(int) has no else branch: out of range keeps
        // the old selection (the RA copy forces 0).
        cnc_list_td_set_selected_index_int(l, 99);
        assert_eq!(cnc_list_td_get_selected_index(l), -4);
        // View bounds to [0, Count-LineCount] = [0, 2] here.
        assert_eq!(cnc_list_td_set_view_index(l, 99), 1);
        assert_eq!(cnc_list_td_get_current_top_index(l), 2);
        cnc_list_td_destroy(l);

        // Short list: Count 1 < LineCount 4, Bound(0, 0, -3) = -3.
        let small = cnc_list_td_create(
            2,
            0,
            0,
            100,
            41,
            0,
            &UP as *const u8 as *const _,
            &DOWN as *const u8 as *const _,
        );
        cnc_list_td_add_item_text(small, text("only"));
        assert_eq!(cnc_list_td_set_view_index(small, 0), 1);
        assert_eq!(cnc_list_td_get_current_top_index(small), -3);
        cnc_list_td_destroy(small);
    }
}

#[test]
fn draw_entry_gradient_and_plain_colours() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        cnc_list_td_font_set(10, 1);
        cnc_list_td_frame_set(12, 9);
        // Gradient branch: 0x0123 & TPF_6PT_GRAD (0x0006) != 0.
        let l = cnc_list_td_create(
            1,
            0,
            0,
            100,
            41,
            0x0123,
            &UP as *const u8 as *const _,
            &DOWN as *const u8 as *const _,
        );
        cnc_list_td_add_item_text(l, text("hello"));
        cnc_list_td_record_reset();
        cnc_list_td_draw_entry(l, 0, 1, 1, 98, 1);
        let rec = &*cnc_list_td_record_get();
        assert_eq!(rec.FillColor, 140); // CC_GREEN_SHADOW
        assert_eq!(rec.PrintForeShadow, 3); // CC_GREEN fore colour
        assert_eq!(rec.PrintFlag as u32 & TPF_BRIGHT_COLOR, TPF_BRIGHT_COLOR);
        cnc_list_td_draw_entry(l, 0, 1, 1, 98, 0);
        let rec = &*cnc_list_td_record_get();
        assert_eq!(rec.PrintFlag as u32 & TPF_MEDIUM_COLOR, TPF_MEDIUM_COLOR);
        cnc_list_td_destroy(l);

        // Plain branch: flags 0, BLUE selected / WHITE unselected, no fill.
        let plain = cnc_list_td_create(
            1,
            0,
            0,
            100,
            41,
            0,
            &UP as *const u8 as *const _,
            &DOWN as *const u8 as *const _,
        );
        cnc_list_td_add_item_text(plain, text("hello"));
        cnc_list_td_record_reset();
        cnc_list_td_draw_entry(plain, 0, 1, 1, 98, 1);
        let rec = &*cnc_list_td_record_get();
        assert_eq!(rec.PrintForeShadow, BLUE);
        assert_eq!(rec.FillCalls, 0);
        assert_eq!(rec.PrintFlag, 0);
        cnc_list_td_draw_entry(plain, 0, 1, 1, 98, 0);
        let rec = &*cnc_list_td_record_get();
        assert_eq!(rec.PrintForeShadow, WHITE);
        cnc_list_td_destroy(plain);
    }
}
