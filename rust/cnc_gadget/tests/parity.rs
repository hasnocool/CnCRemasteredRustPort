//! Parity tests for the Red Alert `GadgetClass` translation.
//!
//! Every expectation is read off `REDALERT/GADGET.CPP` and the shipped
//! `KEYBOARD.H` values (the non-`WIN32` spellings this extraction compiles):
//!
//! * constructor field order, the sticky mask `LEFTPRESS|LEFTRELEASE` = 5
//!   (`GADGET.CPP:101-117`, `GADGET.H:100-108`);
//! * the click test's `flags &= Flags` and the strict `< Width`/`< Height`
//!   region (`GADGET.CPP:308-325`);
//! * `Action` clears nothing when the event mask is zero (`:351-365`);
//! * `Draw_Me` clears `IsToRepaint` and answers true only when forced or
//!   flagged (`:383-391`);
//! * `Enable`/`Disable` set the processing bit and clear focus (`:186-206`);
//! * `Set_Focus` flags the previous holder to redraw before clearing it
//!   (`:691-711`), `Clear_Focus` drops `KEYBOARD` (`:730-737`);
//! * the `LINK.CPP` list wiring (`:338-355`, `:390-411`);
//! * the `Input` event mapping: `KN_LMOUSE` 0x01, `KN_RMOUSE` 0x02,
//!   `KN_RLSE_BIT` 0x800, mask 0xFF (`GADGET.CPP:466-497`), the queued
//!   click position for the two button keys (`:505-513`), the focused and
//!   stuck routes (`:551-596`).

use cnc_gadget::{
    clear_last_list, focused, input_flags, push_key, reset_input, reset_record, set_focused,
    set_mouse, set_mouse_queue, set_stuck, stuck, Gadget, KEYBOARD, KN_LMOUSE, KN_RLSE_BIT,
    KN_RMOUSE, LEFT_PRESS, LEFT_RELEASE, RIGHT_PRESS, RIGHT_RELEASE, STICKY_FLAGS,
};

fn serial() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_input();
    reset_record();
    clear_last_list();
    set_stuck(0);
    set_focused(0);
    guard
}

fn gadget(x: i32, y: i32, w: i32, h: i32, flags: u32, sticky: bool) -> Gadget {
    Gadget::new(x, y, w, h, flags, sticky)
}

#[test]
fn the_constructor_pins_the_shipped_fields() {
    let _guard = serial();
    let g = gadget(10, 20, 30, 40, 0x11, false);
    assert_eq!((g.x(), g.y(), g.width(), g.height()), (10, 20, 30, 40));
    assert_eq!(g.flags(), 0x11);
    assert!(!g.is_to_repaint());
    assert!(!g.is_sticky());
    assert!(!g.is_disabled());
}

#[test]
fn a_sticky_gadget_adds_the_press_and_release_bits() {
    let _guard = serial();
    let g = gadget(0, 0, 1, 1, LEFT_PRESS, true);
    assert!(g.is_sticky());
    assert_eq!(g.flags(), LEFT_PRESS | STICKY_FLAGS);
    assert_eq!(STICKY_FLAGS, LEFT_PRESS | LEFT_RELEASE);
}

#[test]
fn the_click_test_masks_the_event_flags_and_tests_the_region() {
    let _guard = serial();
    let mut g = gadget(10, 20, 30, 40, LEFT_PRESS, false);
    let mut key = 0;

    // `flags &= Flags` leaves LEFTPRESS; the point is inside.
    assert!(g.clicked_on(&mut key, LEFT_PRESS | RIGHT_PRESS, 10, 20));
    assert!(g.is_to_repaint());

    // The region test is strict: `mousex - X == Width` is outside.
    let mut g = gadget(10, 20, 30, 40, LEFT_PRESS, false);
    assert!(!g.clicked_on(&mut key, LEFT_PRESS, 40, 20));
    assert!(!g.is_to_repaint());

    // No qualifying event bit means the click is ignored even inside.
    assert!(!g.clicked_on(&mut key, 0, 15, 25));
}

#[test]
fn the_keyboard_bit_bypasses_the_region_test() {
    let _guard = serial();
    let mut g = gadget(0, 0, 1, 1, KEYBOARD, false);
    let mut key = 0;
    assert!(g.clicked_on(&mut key, KEYBOARD, 5000, 5000));
    assert!(g.is_to_repaint());
}

#[test]
fn the_base_action_only_reacts_to_a_qualifying_event() {
    let _guard = serial();
    let mut g = gadget(0, 0, 1, 1, LEFT_PRESS, false);
    let mut key = 0;
    assert!(!g.action(0, &mut key));
    assert!(!g.is_to_repaint());
    assert!(g.action(LEFT_PRESS, &mut key));
    assert!(g.is_to_repaint());
}

#[test]
fn draw_me_clears_the_repaint_gate() {
    let _guard = serial();
    let mut g = gadget(0, 0, 1, 1, 0, false);
    assert!(!g.draw_me(false));
    assert!(g.draw_me(true));
    g.flag_to_redraw();
    assert!(g.draw_me(false));
    assert!(!g.draw_me(false));
}

#[test]
fn enable_and_disable_toggle_the_processing_bit() {
    let _guard = serial();
    let mut g = gadget(0, 0, 1, 1, 0, false);
    g.disable();
    assert!(g.is_disabled());
    assert!(g.is_to_repaint());
    g.set_to_repaint(false);
    g.enable();
    assert!(!g.is_disabled());
    assert!(g.is_to_repaint());
}

#[test]
fn focus_is_exclusive_and_clears_the_keyboard_bit() {
    let _guard = serial();
    let mut first = gadget(0, 0, 1, 1, 0, false);
    let mut second = gadget(0, 0, 1, 1, 0, false);

    first.set_focus();
    assert!(first.has_focus());
    assert_eq!(first.flags() & KEYBOARD, KEYBOARD);
    assert_eq!(focused(), first.address());

    // The previous holder is flagged to redraw before its focus is cleared.
    second.set_focus();
    assert!(!first.has_focus());
    assert_eq!(first.flags() & KEYBOARD, 0);
    assert!(first.is_to_repaint());
    assert!(second.has_focus());
    assert_eq!(focused(), second.address());

    second.clear_focus();
    assert!(!second.has_focus());
    assert_eq!(second.flags() & KEYBOARD, 0);
    assert_eq!(focused(), 0);
}

#[test]
fn the_list_is_doubly_linked() {
    let _guard = serial();
    let mut a = gadget(0, 0, 1, 1, 0, false);
    let mut b = gadget(0, 0, 1, 1, 0, false);
    let mut c = gadget(0, 0, 1, 1, 0, false);
    a.append(&mut b);
    a.append(&mut c);

    assert_eq!(a.next() as usize, b.address());
    assert_eq!(b.prev() as usize, a.address());
    assert_eq!(b.next() as usize, c.address());
    assert_eq!(c.prev() as usize, b.address());
    assert_eq!(c.next() as usize, 0);
}

#[test]
fn is_list_to_redraw_walks_the_chain() {
    let _guard = serial();
    let mut a = gadget(0, 0, 1, 1, 0, false);
    let mut b = gadget(0, 0, 1, 1, 0, false);
    let mut c = gadget(0, 0, 1, 1, 0, false);
    a.append(&mut b);
    a.append(&mut c);

    assert!(!a.is_list_to_redraw());
    b.set_to_repaint(true);
    assert!(a.is_list_to_redraw());
    b.set_to_repaint(false);
    c.set_to_repaint(true);
    assert!(a.is_list_to_redraw());
}

#[test]
fn draw_all_clears_every_repaint() {
    let _guard = serial();
    let mut a = gadget(0, 0, 1, 1, 0, false);
    let mut b = gadget(0, 0, 1, 1, 0, false);
    a.append(&mut b);
    a.set_to_repaint(true);
    b.set_to_repaint(true);

    a.draw_all(true);
    assert!(!a.is_to_repaint());
    assert!(!b.is_to_repaint());
}

#[test]
fn remove_relinks_the_neighbours() {
    let _guard = serial();
    let mut a = gadget(0, 0, 1, 1, 0, false);
    let mut b = gadget(0, 0, 1, 1, 0, false);
    let mut c = gadget(0, 0, 1, 1, 0, false);
    a.append(&mut b);
    a.append(&mut c);

    // `LinkClass::Remove` answers the new head, and the removed node's two
    // pointers are zapped (`LINK.CPP:395-410`).
    assert_eq!(b.remove() as usize, a.address());
    assert_eq!(a.next() as usize, c.address());
    assert_eq!(c.prev() as usize, a.address());
    assert_eq!(b.next() as usize, 0);
    assert_eq!(b.prev() as usize, 0);
}

#[test]
fn input_maps_the_mouse_key_and_the_queued_click_position() {
    let _guard = serial();
    // Sticky so the press is observable: the shipped loop's post-action
    // `Draw_Me(false)` consumes the repaint the action just set
    // (`GADGET.CPP:588-592`).
    let mut a = gadget(10, 20, 30, 40, LEFT_PRESS, true);
    push_key(KN_LMOUSE);
    set_mouse_queue(15, 25);
    set_mouse(999, 999);

    assert_eq!(a.input(), KN_LMOUSE);
    assert_eq!(stuck(), a.address());
    assert_eq!(cnc_gadget::last_list(), a.address());
    assert_eq!(cnc_gadget::record().Key, KN_LMOUSE);
}

#[test]
fn input_ignores_a_click_outside_the_region() {
    let _guard = serial();
    let mut a = gadget(10, 20, 30, 40, LEFT_PRESS, true);
    push_key(KN_LMOUSE);
    set_mouse_queue(100, 100);

    assert_eq!(a.input(), KN_LMOUSE);
    assert_eq!(stuck(), 0);
}

#[test]
fn input_clears_the_focus_when_the_list_changes() {
    let _guard = serial();
    let mut a = gadget(0, 0, 1, 1, 0, false);
    let mut b = gadget(10, 10, 5, 5, 0, false);
    a.append(&mut b);

    // `Input` clears `StuckOn` and `Focused` the first time a list is seen
    // (`GADGET.CPP:439-445`).
    b.set_focus();
    assert_eq!(a.input(), 0);
    assert_eq!(focused(), 0);

    // On the same list the focus survives the pass, and a keyboard key takes
    // the focused route (`:551-562`).
    b.set_focus();
    push_key(0x41);
    assert_eq!(a.input(), 0x41);
    assert_eq!(focused(), b.address());
}

#[test]
fn sticky_processing_sticks_on_press_and_releases() {
    let _guard = serial();
    let mut a = gadget(10, 20, 30, 40, LEFT_PRESS, true);
    push_key(KN_LMOUSE);
    set_mouse_queue(15, 25);

    assert_eq!(a.input(), KN_LMOUSE);
    assert_eq!(stuck(), a.address());

    // The release is processed through the stuck route, even though the
    // pointer is outside the region.
    push_key(KN_LMOUSE | KN_RLSE_BIT);
    set_mouse_queue(999, 999);
    set_mouse(999, 999);
    assert_eq!(a.input(), KN_LMOUSE | KN_RLSE_BIT);
    assert_eq!(stuck(), 0);
}

#[test]
fn the_event_flags_match_the_shipped_mapping() {
    let _guard = serial();

    // Read off `GADGET.CPP:468-499`.
    assert_eq!(input_flags(KN_LMOUSE), LEFT_PRESS);
    assert_eq!(input_flags(KN_RMOUSE), RIGHT_PRESS);
    assert_eq!(input_flags(KN_LMOUSE | KN_RLSE_BIT), LEFT_RELEASE);
    assert_eq!(input_flags(KN_RMOUSE | KN_RLSE_BIT), RIGHT_RELEASE);
    assert_eq!(input_flags(0x41), KEYBOARD);

    // The no-key held/up bits are added from `Keyboard::Down`
    // (`GADGET.CPP:539-549`); the differential harness compares that pass.
}

#[test]
fn flag_list_to_redraw_forces_the_next_pass() {
    let _guard = serial();
    let mut a = gadget(0, 0, 1, 1, 0, false);
    assert_eq!(a.input(), 0);
    assert_eq!(cnc_gadget::last_list(), a.address());

    a.flag_list_to_redraw();
    assert_eq!(cnc_gadget::last_list(), 0);
    assert_eq!(a.input(), 0);
    assert_eq!(cnc_gadget::last_list(), a.address());
}

#[test]
fn extract_gadget_rejects_zero_and_the_base_id() {
    let _guard = serial();
    let mut a = gadget(0, 0, 1, 1, 0, false);
    let mut b = gadget(0, 0, 1, 1, 0, false);
    a.append(&mut b);

    // `id` zero is not a legal ID (`GADGET.CPP:626-628`), and a plain gadget
    // answers zero from `Get_ID` (`GADGET.H:134`).
    assert!(a.extract_gadget(0).is_null());
    assert!(a.extract_gadget(7).is_null());
}

#[test]
fn the_input_key_mask_is_the_shipped_0xff() {
    assert_eq!(cnc_gadget::INPUT_KEY_MASK, 0x00FF);
    assert_eq!(KN_LMOUSE, 0x01);
    assert_eq!(KN_RMOUSE, 0x02);
    assert_eq!(KN_RLSE_BIT, 0x0800);
    assert_eq!(cnc_gadget::KN_BUTTON, 0x8000);
}

#[test]
fn set_position_moves_the_upper_left_corner() {
    let _guard = serial();
    let mut g = gadget(10, 20, 30, 40, 0, false);
    g.set_position(7, 9);
    assert_eq!((g.x(), g.y(), g.width(), g.height()), (7, 9, 30, 40));
}

#[test]
fn the_grey_scheme_starts_with_color_fifteen() {
    assert_eq!(cnc_gadget::scheme_bright(), 15);
}
