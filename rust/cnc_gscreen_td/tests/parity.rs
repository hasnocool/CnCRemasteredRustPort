// read off the shipped function, not guessed
//
// `TIBERIANDAWN/GSCREEN.CPP` and `GSCREEN.H`, with the constants read off the
// Tiberian Dawn `DEFINES.H`, `WIN32LIB/KEYBOARD.H` and `GADGET.H` (named in
// `src/lib.rs`). Every expected number below comes from those shipped sources:
//
//   `One_Time` allocates the shadow page at 320x200 and clears it and the
//   hidden page (`GSCREEN.CPP:108-123`);
//   `Init_Clear` clears both again and sets `IsToRedraw` (`:157-169`);
//   `Init_IO` resets `Buttons` (`:193-198`);
//   `Flag_To_Redraw(false)` only sets `IsToUpdate`, `true` sets both
//   (`:223-231`);
//   `Input` reads the keyboard statics, tests the button list's redraw flag,
//   swaps the logic page to `HidPage` (id 1) and restores it, then dispatches
//   via `AI` (`:250-302`);
//   `Add_A_Button` unlinks first, then links at the tail or starts the list
//   (`:317-362`); `Remove_A_Button` returns the new head (`:377-382`);
//   `Render` sets the logic page, calls `Draw_It(IsToRedraw)`, `Draw_All(false)`,
//   the message width `Lepton_To_Cell(TacLeptonWidth)*24` and the draw, then
//   clears both flags (`:404-444`);
//   `Blit_Display` blits only when the seen width is not 320 (`:496-521`).

use cnc_gscreen_td::{
    cnc_gscreen_td_add_button, cnc_gscreen_td_blit_display, cnc_gscreen_td_create,
    cnc_gscreen_td_destroy, cnc_gscreen_td_destroy_gadget, cnc_gscreen_td_flag_to_redraw,
    cnc_gscreen_td_flags, cnc_gscreen_td_init, cnc_gscreen_td_init_clear, cnc_gscreen_td_init_io,
    cnc_gscreen_td_init_theater, cnc_gscreen_td_input, cnc_gscreen_td_make_gadget,
    cnc_gscreen_td_one_time, cnc_gscreen_td_push_input, cnc_gscreen_td_push_key,
    cnc_gscreen_td_record, cnc_gscreen_td_record_reset, cnc_gscreen_td_remove_button,
    cnc_gscreen_td_render, cnc_gscreen_td_set_seen_width, ICON_PIXEL_W, KN_BUTTON, KN_NONE,
    LEFTPRESS, LEFTRELEASE, RIGHTPRESS, THEATER_NONE,
};

/// The recorder and the input queues are process-global (the differential
/// needs that), so every test holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn fresh() -> *mut cnc_gscreen_td::GScreenClass {
    unsafe {
        cnc_gscreen_td_record_reset();
        cnc_gscreen_td_create()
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
        cnc_gscreen_td_one_time(page);
        let r = *cnc_gscreen_td_record();
        assert_eq!(r.NewShadowCalls, 1);
        assert_eq!(r.ShadowW, 320);
        assert_eq!(r.ShadowH, 200);
        assert_eq!(r.ShadowClears, 1);
        assert_eq!(r.HiddenClears, 1);
        cnc_gscreen_td_destroy(page);
    }
}

#[test]
fn the_constructor_sets_both_redraw_flags() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        // Bit 0 IsToUpdate, bit 1 IsToRedraw (`GSCREEN.CPP:91-95`).
        assert_eq!(cnc_gscreen_td_flags(page), 3);
        cnc_gscreen_td_destroy(page);
    }
}

#[test]
fn init_clears_and_resets_the_button_list() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_td_one_time(page);
        cnc_gscreen_td_record_reset();
        let gadget = cnc_gscreen_td_make_gadget(7, 1, 0, 0, 0, 0);
        cnc_gscreen_td_add_button(page, gadget);
        cnc_gscreen_td_record_reset();

        cnc_gscreen_td_init(page, THEATER_NONE);
        let r = *cnc_gscreen_td_record();
        assert_eq!(r.ShadowClears, 1);
        assert_eq!(r.HiddenClears, 1);
        assert_eq!(
            cnc_gscreen_td_flags(page) & 2,
            2,
            "Init_Clear sets IsToRedraw"
        );
        cnc_gscreen_td_destroy_gadget(gadget);
        cnc_gscreen_td_destroy(page);
    }
}

#[test]
fn flag_to_redraw_only_completes_when_asked() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        // Start from the constructor's both-set state and clear the update bit
        // by rendering with nothing to draw.
        cnc_gscreen_td_record_reset();
        cnc_gscreen_td_render(page);
        assert_eq!(cnc_gscreen_td_flags(page), 0);

        cnc_gscreen_td_flag_to_redraw(page, false);
        assert_eq!(cnc_gscreen_td_flags(page), 1, "only IsToUpdate");
        cnc_gscreen_td_flag_to_redraw(page, true);
        assert_eq!(cnc_gscreen_td_flags(page), 3, "both flags");
        cnc_gscreen_td_destroy(page);
    }
}

#[test]
fn input_without_buttons_consumes_the_keyboard_once() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_td_one_time(page);
        cnc_gscreen_td_record_reset();
        cnc_gscreen_td_push_key(0x100D);

        let mut key = 0;
        let mut x = 0;
        let mut y = 0;
        cnc_gscreen_td_input(page, &mut key, &mut x, &mut y);

        let r = *cnc_gscreen_td_record();
        assert_eq!(key, 0x100D);
        assert_eq!((x, y), (10, 20));
        assert_eq!(r.KeyCheckCalls, 1);
        assert_eq!(r.KeyCheckResult[0], 0x100D);
        assert_eq!(r.KeyGetCalls, 1);
        assert_eq!(r.KeyGetResult[0], 0x100D);
        assert_eq!(r.AICalls, 1);
        assert_eq!(r.AIKeys[0], 0x100D);
        assert_eq!(r.MouseXCalls, 1);
        assert_eq!(r.MouseYCalls, 1);
        cnc_gscreen_td_destroy(page);
    }
}

#[test]
fn input_with_buttons_swaps_the_logic_page_and_dispatches() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_td_one_time(page);
        let gadget = cnc_gscreen_td_make_gadget(7, 1, 3, 4, 5, 6);
        cnc_gscreen_td_add_button(page, gadget);
        cnc_gscreen_td_record_reset();
        cnc_gscreen_td_push_input(100 | KN_BUTTON);

        let mut key = 0;
        let mut x = 0;
        let mut y = 0;
        cnc_gscreen_td_input(page, &mut key, &mut x, &mut y);

        let r = *cnc_gscreen_td_record();
        assert_eq!(key, 100 | KN_BUTTON);
        assert_eq!(r.IsListCalls, 1);
        assert_eq!(r.IsListResult[0], 0);
        assert_eq!(r.SetLogicCalls, 2);
        assert_eq!(r.SetLogicPages[0], 1, "the logic page moves to HidPage");
        assert_eq!(r.SetLogicPages[1], 0, "and back to the seen buffer");
        assert_eq!(r.InputCalls, 1);
        assert_eq!(r.InputKeys[0], 100 | KN_BUTTON);
        assert_eq!(r.AICalls, 1);
        cnc_gscreen_td_destroy_gadget(gadget);
        cnc_gscreen_td_destroy(page);
    }
}

#[test]
fn add_a_button_unlinks_then_links_at_the_tail() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_td_one_time(page);
        let first = cnc_gscreen_td_make_gadget(7, 1, 0, 0, 0, 0);
        let second = cnc_gscreen_td_make_gadget(8, 1, 0, 0, 0, 0);

        cnc_gscreen_td_add_button(page, first);
        let r = *cnc_gscreen_td_record();
        assert_eq!(r.RemoveCalls, 1, "the unlink happens even for a lone node");
        assert_eq!(r.AddTailCalls, 0, "the first node starts the list");

        cnc_gscreen_td_add_button(page, second);
        let r = *cnc_gscreen_td_record();
        assert_eq!(r.AddTailCalls, 1);
        assert_eq!(r.AddTailThisID[0], 8);
        assert_eq!(r.AddTailListID[0], 7);

        cnc_gscreen_td_destroy_gadget(first);
        cnc_gscreen_td_destroy_gadget(second);
        cnc_gscreen_td_destroy(page);
    }
}

#[test]
fn remove_a_button_returns_the_new_head() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_td_one_time(page);
        let gadget = cnc_gscreen_td_make_gadget(7, 1, 0, 0, 0, 0);
        cnc_gscreen_td_add_button(page, gadget);
        cnc_gscreen_td_record_reset();

        cnc_gscreen_td_remove_button(page, gadget);
        let r = *cnc_gscreen_td_record();
        assert_eq!(r.RemoveCalls, 1);
        assert_eq!(r.RemoveID[0], 7);

        // The list is empty again: an input now takes the no-button path.
        cnc_gscreen_td_record_reset();
        cnc_gscreen_td_push_key(0x101B);
        let mut key = 0;
        let mut x = 0;
        let mut y = 0;
        cnc_gscreen_td_input(page, &mut key, &mut x, &mut y);
        let r = *cnc_gscreen_td_record();
        assert_eq!(r.IsListCalls, 0, "there is no list to inspect");
        assert_eq!(r.InputCalls, 0, "the gadget dispatcher is not reached");
        assert_eq!(key, 0x101B);
        cnc_gscreen_td_destroy_gadget(gadget);
        cnc_gscreen_td_destroy(page);
    }
}

#[test]
fn render_draws_once_and_clears_both_flags() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_td_one_time(page);
        cnc_gscreen_td_record_reset();

        cnc_gscreen_td_render(page);
        let r = *cnc_gscreen_td_record();
        assert_eq!(r.SetLogicCalls, 2);
        assert_eq!(r.SetLogicPages[0], 1);
        assert_eq!(r.SetLogicPages[1], 0);
        assert_eq!(r.DrawItCalls, 1);
        assert_eq!(
            r.DrawItForced[0], 1,
            "the constructor asked for a full redraw"
        );
        assert_eq!(r.MsgWidthCalls, 1);
        assert_eq!(r.MsgWidth, 0, "Lepton_To_Cell(24) is 0");
        assert_eq!(r.MsgDrawCalls, 1);
        assert_eq!(cnc_gscreen_td_flags(page), 0);

        cnc_gscreen_td_render(page);
        let r = *cnc_gscreen_td_record();
        assert_eq!(r.SetLogicCalls, 2, "a clean render does nothing");
        cnc_gscreen_td_destroy(page);
    }
}

#[test]
fn render_draws_the_button_list() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_td_one_time(page);
        let gadget = cnc_gscreen_td_make_gadget(7, 1, 0, 0, 0, 0);
        cnc_gscreen_td_add_button(page, gadget);
        cnc_gscreen_td_record_reset();

        cnc_gscreen_td_render(page);
        let r = *cnc_gscreen_td_record();
        assert_eq!(r.DrawAllCalls, 1);
        assert_eq!(r.DrawAllForced[0], 0, "Render passes false");
        assert_eq!(r.VisitCalls, 1);
        cnc_gscreen_td_destroy_gadget(gadget);
        cnc_gscreen_td_destroy(page);
    }
}

#[test]
fn blit_display_only_blits_off_the_320_wide_screen() {
    let _serial = serial();
    unsafe {
        let page = fresh();
        cnc_gscreen_td_one_time(page);
        cnc_gscreen_td_record_reset();

        cnc_gscreen_td_blit_display();
        assert_eq!((*cnc_gscreen_td_record()).BlitCalls, 0);

        cnc_gscreen_td_set_seen_width(640);
        cnc_gscreen_td_blit_display();
        let r = *cnc_gscreen_td_record();
        assert_eq!(r.BlitCalls, 1);
        assert_eq!(r.BlitSrc, 1, "HidPage");
        assert_eq!(r.BlitDst, 0, "SeenBuff");
        assert_eq!(r.MouseDrawCalls, 1);
        assert_eq!(r.MouseEraseCalls, 1);
        cnc_gscreen_td_destroy(page);
    }
}
