//! `REDALERT/MENUS.CPP`, checked against the shipped source.
//!
//! Every expectation is read off the shipped function and is also compared
//! against the C++ extraction by `cpp/harness/menus_diff.cpp`.
//!
//! The menu state is process-wide (the `MenuList`/`WindowList` tables, the
//! scripted keyboard and the recorder), so the tests serialise on one mutex
//! and call `reset()` first.

use cnc_menus::*;
use std::ffi::{c_char, CString};
use std::sync::Mutex;

static MENUS: Mutex<()> = Mutex::new(());

const ITEMSHIGH: i32 = 3;
const MSELECTED: i32 = 4;
const NORMCOL: i32 = 5;
const HILITE: i32 = 6;
const MENUX: i32 = 0;
const MENUY: i32 = 1;
const ITEMWIDTH: i32 = 2;

const KN_RETURN: i32 = 0x100D;
const KN_ESC: i32 = 0x101B;
const KN_DOWN: i32 = 0x1028;
const KN_LMB: i32 = 0x8000;

fn texts(items: &[&str]) -> (Vec<CString>, Vec<*const c_char>) {
    let owned: Vec<CString> = items.iter().map(|s| CString::new(*s).unwrap()).collect();
    let ptrs = owned.iter().map(|s| s.as_ptr()).collect();
    (owned, ptrs)
}

fn lock() -> std::sync::MutexGuard<'static, ()> {
    MENUS.lock().unwrap_or_else(|e| e.into_inner())
}

/// `Select_To_Entry` (`MENUS.CPP:71-98`): an all-ones field is the identity,
/// otherwise the selection counts the set bits from `index`.
#[test]
fn select_to_entry_walks_the_bitfield() {
    let _g = lock();
    reset();
    unsafe {
        assert_eq!(select_to_entry(3, 0xFFFF_FFFF, 0), 3);
        // Bits 1 and 3 set: consuming the one bit then scanning to the next.
        assert_eq!(select_to_entry(1, 0b1010, 0), 3);
        assert_eq!(select_to_entry(2, 0b101010, 0), 5);
        // select 0 skips to the first set bit.
        assert_eq!(select_to_entry(0, 0b1010, 0), 1);
        // index shifts the bit numbering.
        assert_eq!(select_to_entry(1, 0b1010, 1), 2);
    }
}

/// `Coordinates_In_Region` (`MENUS.CPP:127-130`) is inclusive on both edges.
#[test]
fn coordinates_are_inclusive() {
    let _g = lock();
    reset();
    unsafe {
        assert!(coordinates_in_region(10, 10, 10, 10, 20, 20));
        assert!(coordinates_in_region(20, 20, 10, 10, 20, 20));
        assert!(!coordinates_in_region(9, 10, 10, 10, 20, 20));
        assert!(!coordinates_in_region(10, 21, 10, 10, 20, 20));
    }
}

/// `Flash_Line` (`MENUS.CPP:103-117`) blinks three times: hide, highlight,
/// normal, show, twice per pass.
#[test]
fn flash_line_blinks_three_times() {
    let _g = lock();
    reset();
    unsafe {
        let text = CString::new("Hi").unwrap();
        flash_line(text.as_ptr(), 10, 20, 1, 2, 0);
        let r = record();
        assert_eq!(r.HideMouse, 3);
        assert_eq!(r.ShowMouse, 3);
        assert_eq!(r.Delays, 6);
        assert_eq!(r.PlainCalls, 6);
        assert_eq!(r.Plain[0].ch, b'H' as i32);
        assert_eq!(r.Plain[0].fore, 2); // hfgc first
        assert_eq!(r.Plain[1].fore, 1); // then nfgc
        assert_eq!((r.Plain[0].x, r.Plain[0].y), (10, 20));
    }
}

fn fill_menu() {
    set_origin(0, 0);
    set_fonts(8, 8, 2);
    set_menu_entry(0, MENUX, 5);
    set_menu_entry(0, MENUY, 10);
    set_menu_entry(0, ITEMWIDTH, 10);
    set_menu_entry(0, ITEMSHIGH, 3);
    set_menu_entry(0, MSELECTED, 1);
    set_menu_entry(0, NORMCOL, 3);
    set_menu_entry(0, HILITE, 7);
}

/// `Setup_Menu` (`MENUS.CPP:173-199`): one clear print, then one per entry
/// with the highlight colour on the selected row, and `Keyboard->Clear`.
#[test]
fn setup_menu_draws_the_entries() {
    let _g = lock();
    reset();
    fill_menu();
    let (_owned, ptrs) = texts(&["Alpha", "Beta", "Gamma"]);
    unsafe { setup_menu(0, ptrs.as_ptr() as *mut *const c_char, 0xFF, 0, 4) };
    let r = record();
    assert_eq!(r.PlainCalls, 4);
    assert_eq!(r.KeyboardClears, 1);
    assert_eq!(r.Plain[0].ch, 0);
    assert_eq!(r.Plain[1].ch, b'A' as i32);
    assert_eq!(r.Plain[1].fore, 3); // norm
    assert_eq!(r.Plain[2].ch, b'B' as i32);
    assert_eq!(r.Plain[2].fore, 7); // selected / hilite
    assert_eq!(r.Plain[3].ch, b'G' as i32);
    assert_eq!(r.Plain[3].fore, 3);
    // drawy = 10 + lp*FontHeight + lp*skip.
    assert_eq!(r.Plain[1].y, 10);
    assert_eq!(r.Plain[2].y, 22);
    assert_eq!(r.Plain[3].y, 34);
}

/// `Check_Menu` with `KN_DOWN` (`MENUS.CPP:271-275`): the selection advances
/// and the two changed rows are redrawn.
#[test]
fn check_menu_down_advances_the_selection() {
    let _g = lock();
    reset();
    fill_menu();
    let (_owned, ptrs) = texts(&["Alpha", "Beta", "Gamma"]);
    unsafe { setup_menu(0, ptrs.as_ptr() as *mut *const c_char, 0xFF, 0, 0) };
    push_input(KN_DOWN);
    let got = unsafe {
        check_menu(
            0,
            ptrs.as_ptr() as *mut *const c_char,
            std::ptr::null_mut(),
            0xFF,
            0,
        )
    };
    assert_eq!(got, -1);
    assert_eq!(menu_entry(0, MSELECTED), 2);
    let r = record();
    assert_eq!(r.KeyboardChecks, 1);
    assert_eq!(r.KeyboardGets, 1);
    // Two redraw prints (old row norm, new row lit).
    assert_eq!(r.PlainCalls, 6);
    assert_eq!(r.Plain[4].ch, b'B' as i32);
    assert_eq!(r.Plain[4].fore, 3);
    assert_eq!(r.Plain[5].ch, b'G' as i32);
    assert_eq!(r.Plain[5].fore, 7);
}

/// `Check_Menu` with `KN_RETURN` (`MENUS.CPP:291-294`): the row is selected,
/// flashed, and its entry index returned.
#[test]
fn check_menu_return_selects_and_flashes() {
    let _g = lock();
    reset();
    fill_menu();
    let (_owned, ptrs) = texts(&["Alpha", "Beta", "Gamma"]);
    unsafe { setup_menu(0, ptrs.as_ptr() as *mut *const c_char, 0xFF, 0, 0) };
    push_input(KN_RETURN);
    let got = unsafe {
        check_menu(
            0,
            ptrs.as_ptr() as *mut *const c_char,
            std::ptr::null_mut(),
            0xFF,
            0,
        )
    };
    assert_eq!(got, 1);
    assert_eq!(menu_entry(0, MSELECTED), 1);
    let r = record();
    // Setup's one hide/show plus the wrapper Check_Menu puts around the flash,
    // plus Flash_Line's own three.
    assert_eq!(r.HideMouse, 5);
    assert_eq!(r.ShowMouse, 5);
    assert_eq!(r.Delays, 6);
    assert_eq!(r.PlainCalls, 10); // 4 from setup + 6 from the flash
    assert_eq!(r.Plain[4].ch, b'B' as i32);
}

/// The mouse hover path (`MENUS.CPP:263-267`): `newitem = (y - my1)/menuskip`.
#[test]
fn check_menu_mouse_hover_picks_the_row() {
    let _g = lock();
    reset();
    set_origin(0, 0);
    set_fonts(8, 8, 2);
    set_menu_entry(0, MENUX, 1);
    set_menu_entry(0, MENUY, 1);
    set_menu_entry(0, ITEMWIDTH, 10);
    set_menu_entry(0, ITEMSHIGH, 3);
    set_menu_entry(0, MSELECTED, 0);
    set_menu_entry(0, NORMCOL, 3);
    set_menu_entry(0, HILITE, 7);
    let (_owned, ptrs) = texts(&["Alpha", "Beta", "Gamma"]);
    unsafe { setup_menu(0, ptrs.as_ptr() as *mut *const c_char, 0xFF, 0, 0) };
    set_mouse(40, 17); // my1 = 1, menuskip = 8 -> row 2
    let got = unsafe {
        check_menu(
            0,
            ptrs.as_ptr() as *mut *const c_char,
            std::ptr::null_mut(),
            0xFF,
            0,
        )
    };
    assert_eq!(got, -1);
    assert_eq!(menu_entry(0, MSELECTED), 2);
}

/// The letter shortcut (`MENUS.CPP:300-310`): a first-letter match selects the
/// row and flashes it.
#[test]
fn check_menu_letter_selects() {
    let _g = lock();
    reset();
    fill_menu();
    let (_owned, ptrs) = texts(&["Alpha", "Beta", "Gamma"]);
    unsafe { setup_menu(0, ptrs.as_ptr() as *mut *const c_char, 0xFF, 0, 0) };
    push_input(b'B' as i32);
    let got = unsafe {
        check_menu(
            0,
            ptrs.as_ptr() as *mut *const c_char,
            std::ptr::null_mut(),
            0xFF,
            0,
        )
    };
    assert_eq!(got, 1);
    assert_eq!(menu_entry(0, MSELECTED), 1);
    assert_eq!(unknown_key(), b'B' as i32);
    assert_eq!(record().KeyboardAscii, b'B' as i32);
}

/// `Do_Menu` (`MENUS.CPP:374-458`) sizes the menu from its longest entry and
/// bails on ESC.
#[test]
fn do_menu_sizes_and_escapes() {
    let _g = lock();
    reset();
    let (_owned, mut ptrs) = texts(&["Alpha", "Beta"]);
    ptrs.push(std::ptr::null());
    push_input(KN_ESC);
    let got = unsafe { do_menu(ptrs.as_ptr() as *mut *const c_char) };
    assert_eq!(got, -1);
    assert_eq!(menu_entry(0, ITEMSHIGH), 2);
    // longest = 30 px + 7 = 37 -> 37 >> 3 = 4.
    assert_eq!(menu_entry(0, ITEMWIDTH), 4);
    assert_eq!(window_entry(2, 2), 48); // (4+2)*8
    assert_eq!(window_entry(2, 0), 136); // (19 - (37>>4))*8
    assert_eq!(window_entry(2, 1), 154); // 174 - 2*(8+2)
    assert_eq!(window_entry(2, 3), 21); // 2*8+5
    let r = record();
    assert_eq!(r.ChangeWindowCalls, 2);
    assert_eq!(r.ChangeWindow[0], 2);
    assert_eq!(r.ChangeWindow[1], 0);
    assert_eq!(r.CallBacks, 1);
    assert_eq!(r.HideMouse, 2); // Setup's hide + Do_Menu's after the loop
    assert_eq!(r.ShowMouse, 2); // Setup's show + Do_Menu's before the box
    assert_eq!(r.BlitCalls, 1);
    assert_eq!(r.MapFlagCalls, 1);
    assert_eq!(r.KeyboardClears, 4);
}

/// `Main_Menu` (`MENUS.CPP:460-1020`) builds seven buttons, starts on START,
/// and returns `(input & 0x7FFF) - BUTTON_EXPAND` on EXIT.
#[test]
fn main_menu_exit_returns_six() {
    let _g = lock();
    reset();
    push_input(106 | KN_LMB);
    let got = unsafe { main_menu(0) };
    assert_eq!(got, 6);
    let r = record();
    assert_eq!(r.ForceCDCalls, 1);
    assert_eq!(r.ForceCDArg, -1);
    assert_eq!(r.TextCalls, 7);
    assert_eq!(&r.TextID[..7], &[362, 17, 479, 35, 154, 18, 46]);
    assert_eq!(r.AddTailCalls, 5); // expansions off: no expand button
    assert_eq!(r.ToggleCalls, 1);
    assert_eq!((r.Toggle[0].on, r.Toggle[0].id), (1, 101));
    assert_eq!(r.FancyCalls, 2);
    assert_eq!(r.ThemeCalls, 1);
    assert_eq!(r.ThemeSong[0], 21); // THEME_INTRO
    assert_eq!(r.ScoreVolumeSets, 2);
    assert_eq!(r.ScoreVolumeValue, 0); // restored to oldvolume
    assert_eq!(r.CryptCalls, 1);
    assert_eq!(r.LogicPageSets, 3);
    assert_eq!(r.CallBacks, 1);
    assert_eq!(r.LoadTitle, 1);
    assert_eq!(r.PaletteSets, 1);
    assert_eq!(r.BlitCalls, 1);
    // `Main_Menu` has no `Map.Flag_To_Redraw`; only `Do_Menu` does.
    assert_eq!(r.MapFlagCalls, 0);
    assert_eq!(r.InputCalls, 1);
    assert_eq!(r.InputKeys[0], 106 | KN_LMB);
}

/// With the expansion present the menu starts on the expansion button and a
/// `KN_DOWN` moves the highlight to START before EXIT is taken.
#[test]
fn main_menu_expansion_and_down() {
    let _g = lock();
    reset();
    set_expansions(true);
    push_input(KN_DOWN);
    push_input(106 | KN_LMB);
    let got = unsafe { main_menu(0) };
    assert_eq!(got, 6);
    let r = record();
    assert_eq!(r.AddTailCalls, 6);
    assert_eq!(r.ToggleCalls, 3);
    assert_eq!((r.Toggle[0].on, r.Toggle[0].id), (1, 100)); // expand on
    assert_eq!((r.Toggle[1].on, r.Toggle[1].id), (0, 100)); // expand off
    assert_eq!((r.Toggle[2].on, r.Toggle[2].id), (1, 101)); // start on
    assert_eq!(r.CallBacks, 2);
    // The second pass has `display == false`, so no title load or blit.
    assert_eq!(r.LoadTitle, 1);
    assert_eq!(r.BlitCalls, 1);
}
