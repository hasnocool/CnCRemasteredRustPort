// read off the shipped function, not guessed
//
// `REDALERT/GSCREEN.CPP` and `GSCREEN.H`, with the constants read off the Red
// Alert `DEFINES.H`, `WIN32LIB/KEYBOARD.H`, `GADGET.H` and `DISPLAY.H` (named
// in `src/lib.rs`). Every expected number below comes from those shipped
// sources:
//
//   `One_Time` allocates the shadow page at 320x200 and clears it and
//   `HidPage` (`GSCREEN.CPP:106-116`);
//   `Init_Clear` clears both again and sets `IsToRedraw`;
//   `Flag_To_Redraw(false)` only sets `IsToUpdate`, `true` sets both;
//   `Render` brackets with BStart/BEnd, swaps to `HidPage` (1), copies
//   `SeenPage` (2) into the shadow page only on a full redraw, calls
//   `Draw_It(IsToRedraw)`, `Draw_All(false)`, the message width
//   `Lepton_To_Cell(TacLeptonWidth)*24` and the draw, then restores the page;
//   `Input` reads the keyboard statics and the scripted gadget dispatcher;
//   `Add_A_Button` unlinks first, then links at the tail or starts the list;
//   `Blit_Display` always calls `Shadow_Blit` (`:463-482`).

use cnc_gscreen::{
    cnc_gscreen_add_button, cnc_gscreen_blit_display, cnc_gscreen_create, cnc_gscreen_destroy,
    cnc_gscreen_destroy_gadget, cnc_gscreen_flag_to_redraw, cnc_gscreen_flags, cnc_gscreen_init,
    cnc_gscreen_input, cnc_gscreen_make_gadget, cnc_gscreen_one_time, cnc_gscreen_push_input,
    cnc_gscreen_push_key, cnc_gscreen_record, cnc_gscreen_record_reset, cnc_gscreen_remove_button,
    cnc_gscreen_render, cnc_gscreen_set_seen_width, ICON_PIXEL_W, KN_BUTTON, KN_NONE, LEFTPRESS,
    LEFTRELEASE, RIGHTPRESS, THEATER_NONE,
};

/// The recorder and the input queues are process-global (the differential
/// needs that), so every test holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn fresh() -> *mut cnc_gscreen::GScreenClass {
    unsafe {
        cnc_gscreen_record_reset();
        cnc_gscreen_create()
    }
}

#[test]
fn the_shipped_constants_are_pinned() {
    assert_eq!(THEATER_NONE, -1);
    assert_eq!(KN_NONE, 0);
    assert_eq!(KN_BUTTON, 0x8000);
    assert_eq!(LEFTPRESS, 0x0001);
    assert_eq!(LEFTRELEASE, 0x0004);
    assert_eq!(RIGHTPRESS, 0x0010);
    assert_eq!(ICON_PIXEL_W, 24);
}

#[test]
fn one_time_allocates_and_clears_the_shadow_page() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_one_time(page);
        let r = *cnc_gscreen_record();
        assert_eq!(r.NewShadowCalls, 1);
        assert_eq!((r.ShadowW, r.ShadowH), (320, 200));
        assert_eq!(r.ShadowClears, 1);
        assert_eq!(r.HidClears, 1);
        cnc_gscreen_destroy(page);
    }
}

#[test]
fn the_constructor_sets_both_redraw_flags() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        assert_eq!(cnc_gscreen_flags(page), 3);
        cnc_gscreen_destroy(page);
    }
}

#[test]
fn init_clears_and_resets_the_button_list() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_one_time(page);
        let gadget = cnc_gscreen_make_gadget(7, 1, 0, 0, 0, 0);
        cnc_gscreen_add_button(page, gadget);
        cnc_gscreen_record_reset();

        cnc_gscreen_init(page, THEATER_NONE);
        let r = *cnc_gscreen_record();
        assert_eq!(r.ShadowClears, 1);
        assert_eq!(r.HidClears, 1);
        assert_eq!(cnc_gscreen_flags(page) & 2, 2);
        cnc_gscreen_destroy_gadget(gadget);
        cnc_gscreen_destroy(page);
    }
}

#[test]
fn render_shadow_blits_and_clears_the_flags() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_one_time(page);
        cnc_gscreen_record_reset();

        cnc_gscreen_render(page);
        let r = *cnc_gscreen_record();
        assert_eq!(r.BStartCalls, 1);
        assert_eq!(r.BEndCalls, 1);
        assert_eq!(r.HideMouseCalls, 1, "the full redraw hides the mouse");
        assert_eq!(r.ToBufferCalls, 1, "SeenPage is copied to the shadow page");
        assert_eq!(r.ShowMouseCalls, 1);
        assert_eq!(r.DrawItCalls, 1);
        assert_eq!(
            r.DrawItForced[0], 1,
            "the constructor asked for a full redraw"
        );
        assert_eq!(r.SetLogicCalls, 2);
        assert_eq!(r.SetLogicPages[0], 1);
        assert_eq!(r.SetLogicPages[1], 0);
        assert_eq!(r.MsgWidthCalls, 1);
        assert_eq!(r.MsgWidth, 0, "Lepton_To_Cell(24) is 0");
        assert_eq!(r.MsgDrawCalls, 1);
        assert_eq!(cnc_gscreen_flags(page), 0);

        cnc_gscreen_render(page);
        assert_eq!(
            (*cnc_gscreen_record()).BStartCalls,
            1,
            "a clean render does nothing"
        );

        cnc_gscreen_flag_to_redraw(page, true);
        cnc_gscreen_render(page);
        let r = *cnc_gscreen_record();
        assert_eq!(r.DrawItCalls, 2);
        assert_eq!(r.DrawItForced[1], 1);
        cnc_gscreen_destroy(page);
    }
}

#[test]
fn input_without_buttons_consumes_the_keyboard_once() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_one_time(page);
        cnc_gscreen_record_reset();
        cnc_gscreen_push_key(0x100D);

        let mut key = 0;
        let mut x = 0;
        let mut y = 0;
        cnc_gscreen_input(page, &mut key, &mut x, &mut y);

        let r = *cnc_gscreen_record();
        assert_eq!(key, 0x100D);
        assert_eq!((x, y), (10, 20));
        assert_eq!(r.KeyCheckCalls, 1);
        assert_eq!(r.KeyGetCalls, 1);
        assert_eq!(r.KeyGetResult[0], 0x100D);
        assert_eq!(r.AICalls, 1);
        assert_eq!(r.AIKeys[0], 0x100D);
        cnc_gscreen_destroy(page);
    }
}

#[test]
fn input_with_buttons_swaps_the_logic_page_and_dispatches() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_one_time(page);
        let gadget = cnc_gscreen_make_gadget(7, 1, 0, 0, 0, 0);
        cnc_gscreen_add_button(page, gadget);
        cnc_gscreen_record_reset();
        cnc_gscreen_push_input(100 | KN_BUTTON);

        let mut key = 0;
        let mut x = 0;
        let mut y = 0;
        cnc_gscreen_input(page, &mut key, &mut x, &mut y);

        let r = *cnc_gscreen_record();
        assert_eq!(key, 100 | KN_BUTTON);
        assert_eq!(r.IsListCalls, 1);
        assert_eq!(r.SetLogicCalls, 2);
        assert_eq!(r.SetLogicPages[0], 1);
        assert_eq!(r.SetLogicPages[1], 0);
        assert_eq!(r.InputCalls, 1);
        assert_eq!(r.InputKeys[0], 100 | KN_BUTTON);
        assert_eq!(r.AICalls, 1);
        cnc_gscreen_destroy_gadget(gadget);
        cnc_gscreen_destroy(page);
    }
}

#[test]
fn add_a_button_unlinks_then_links_at_the_tail() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_one_time(page);
        let first = cnc_gscreen_make_gadget(7, 1, 0, 0, 0, 0);
        let second = cnc_gscreen_make_gadget(8, 1, 0, 0, 0, 0);

        cnc_gscreen_add_button(page, first);
        let r = *cnc_gscreen_record();
        assert_eq!(r.RemoveCalls, 1);
        assert_eq!(r.AddTailCalls, 0, "the first node starts the list");

        cnc_gscreen_add_button(page, second);
        let r = *cnc_gscreen_record();
        assert_eq!(r.AddTailCalls, 1);
        assert_eq!(r.AddTailThisID[0], 8);
        assert_eq!(r.AddTailListID[0], 7);

        cnc_gscreen_destroy_gadget(first);
        cnc_gscreen_destroy_gadget(second);
        cnc_gscreen_destroy(page);
    }
}

#[test]
fn remove_a_button_returns_the_new_head() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_one_time(page);
        let gadget = cnc_gscreen_make_gadget(7, 1, 0, 0, 0, 0);
        cnc_gscreen_add_button(page, gadget);
        cnc_gscreen_record_reset();

        cnc_gscreen_remove_button(page, gadget);
        let r = *cnc_gscreen_record();
        assert_eq!(r.RemoveCalls, 1);
        assert_eq!(r.RemoveID[0], 7);

        cnc_gscreen_record_reset();
        cnc_gscreen_push_key(0x101B);
        let mut key = 0;
        let mut x = 0;
        let mut y = 0;
        cnc_gscreen_input(page, &mut key, &mut x, &mut y);
        let r = *cnc_gscreen_record();
        assert_eq!(r.IsListCalls, 0, "there is no list to inspect");
        assert_eq!(r.InputCalls, 0);
        assert_eq!(key, 0x101B);
        cnc_gscreen_destroy_gadget(gadget);
        cnc_gscreen_destroy(page);
    }
}

#[test]
fn render_draws_the_button_list() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_one_time(page);
        let gadget = cnc_gscreen_make_gadget(7, 1, 0, 0, 0, 0);
        cnc_gscreen_add_button(page, gadget);
        cnc_gscreen_record_reset();

        cnc_gscreen_render(page);
        let r = *cnc_gscreen_record();
        assert_eq!(r.DrawAllCalls, 1);
        assert_eq!(r.DrawAllForced[0], 0, "Render passes false");
        assert_eq!(r.VisitCalls, 1);
        cnc_gscreen_destroy_gadget(gadget);
        cnc_gscreen_destroy(page);
    }
}

#[test]
fn blit_display_always_shadow_blits() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_one_time(page);
        cnc_gscreen_record_reset();
        cnc_gscreen_blit_display(page);
        let r = *cnc_gscreen_record();
        assert_eq!(r.ShadowBlitCalls, 1);
        assert_eq!(r.BStartCalls, 1);
        assert_eq!(r.BEndCalls, 1);
        cnc_gscreen_set_seen_width(640);
        cnc_gscreen_destroy(page);
    }
}
