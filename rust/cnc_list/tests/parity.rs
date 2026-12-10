//! Parity pins for `cnc_list` against the shipped `REDALERT/LIST.CPP`
//! arithmetic (see `cpp/harness/list_diff.cpp` for the full differential).

use cnc_list::*;
use std::ffi::{c_char, CString};
use std::sync::Mutex;
static LOCK: Mutex<()> = Mutex::new(());

static UP: u8 = 0;
static DOWN: u8 = 0;

fn text(s: &str) -> *const c_char {
    Box::leak(CString::new(s).unwrap().into_boxed_c_str()).as_ptr()
}

#[test]
fn constructor_geometry_and_line_count() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        cnc_list_font_set(11, 2);
        cnc_list_frame_set(12, 9);
        let l = cnc_list_create(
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
        assert_eq!(cnc_list_get_line_height(l), 12);
        assert_eq!(cnc_list_get_line_count(l), 4);
        assert_eq!(cnc_list_get_up_x(l), 98);
        assert_eq!(cnc_list_get_down_y(l), 60);
        assert_eq!(cnc_list_get_scroll_y(l), 29);
        assert_eq!(cnc_list_get_scroll_height(l), 31);
        assert_eq!(cnc_list_get_id(l), 7);
        assert_eq!(cnc_list_get_flags(l), LEFTPRESS | LEFTRELEASE | KEYBOARD);
        cnc_list_destroy(l);
    }
}

#[test]
fn add_activates_scroll_bar_and_narrows() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        cnc_list_font_set(10, 1);
        cnc_list_frame_set(12, 9);
        let l = cnc_list_create(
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
            assert_eq!(cnc_list_add_item_text(l, text(s)), i as i32);
        }
        assert_eq!(cnc_list_get_is_scroll_active(l), 1);
        assert_eq!(cnc_list_get_width(l), 88);
        assert_eq!(cnc_list_get_scroll_maximum(l), 5);
        assert_eq!(cnc_list_get_scroll_thumb(l), 4);
        assert_eq!(cnc_list_add_item_text(l, std::ptr::null()), 4);
        assert_eq!(cnc_list_add_item_int(l, 0), 4);
        cnc_list_destroy(l);
    }
}

#[test]
fn selection_and_view_bounds() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        cnc_list_font_set(10, 1);
        cnc_list_frame_set(12, 9);
        let l = cnc_list_create(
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
            cnc_list_add_item_text(l, text(s));
        }
        // Step returns the old index; a negative step target below zero is
        // kept by the shipped body (-4 < Count), index >= Count forces 0.
        cnc_list_set_selected_index_int(l, 5);
        assert_eq!(cnc_list_step_selected_index(l, -9), 5);
        assert_eq!(cnc_list_get_selected_index(l), -4);
        cnc_list_set_selected_index_int(l, 99);
        assert_eq!(cnc_list_get_selected_index(l), 0);
        // View bounds to max(0, 6-4) = 2.
        assert_eq!(cnc_list_set_view_index(l, 99), 1);
        assert_eq!(cnc_list_get_current_top_index(l), 2);
        cnc_list_destroy(l);
    }
}

#[test]
fn draw_entry_flags_and_fill() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        cnc_list_font_set(10, 1);
        cnc_list_frame_set(12, 9);
        cnc_list_scheme_set(77);
        cnc_list_record_reset();
        let l = cnc_list_create(
            1,
            0,
            0,
            100,
            41,
            0,
            &UP as *const u8 as *const _,
            &DOWN as *const u8 as *const _,
        );
        cnc_list_add_item_text(l, text("hello"));
        cnc_list_draw_entry(l, 0, 1, 1, 98, 1);
        let rec = &*cnc_list_record_get();
        assert_eq!(rec.FillColor, 77);
        assert_eq!(rec.PrintFlag as u32 & TPF_BRIGHT_COLOR, TPF_BRIGHT_COLOR);
        cnc_list_draw_entry(l, 0, 1, 1, 98, 0);
        let rec = &*cnc_list_record_get();
        assert_eq!(rec.PrintFlag as u32 & TPF_MEDIUM_COLOR, TPF_MEDIUM_COLOR);
        cnc_list_destroy(l);
    }
}
