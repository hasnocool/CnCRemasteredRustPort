// Parity pins read off the shipped unit, not guessed.
//
// `REDALERT/MPLAYER.CPP` (WIN32 shipped build): Select_MPlayer_Game
// :65-439, Clear_Listbox :460-474, Clear_Vector :492-504,
// Computer_Message :522-575 (`#ifdef NEVER` body), Surrender_Dialog
// :692-873, Abort_Dialog :891-1064. The closure is the scripted stub
// in cpp/extracted/mplayer/mplayerstub.cpp, translated with the unit.

use cnc_mplayer::*;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn select_cancel_variants() {
    let _g = lock();
    stub_reset();
    push_keys(&[KN_ESC]);
    assert_eq!(select_mplayer_game(), GAME_NORMAL);
    let r = stub_record();
    assert_eq!(r.ButtonCtorCalls, 4);
    assert_eq!(r.LastDialogW, 380); // 190*RESFACTOR
    assert_eq!(r.LastDialogH, 138); // 78*RESFACTOR - cancel row, IPX inactive
    assert_eq!(r.LastDialogX, 130);
    assert_eq!(r.LastDialogY, 180); // 90*RESFACTOR
    assert_eq!(r.LastCaptionText, 186); // TXT_SELECT_MPLAYER_GAME

    stub_reset();
    set_ipx_active(true);
    push_keys(&[103 | KN_BUTTON]);
    assert_eq!(select_mplayer_game(), GAME_NORMAL);
}

#[test]
fn select_ipx_and_serial_paths() {
    let _g = lock();
    stub_reset();
    set_ipx_active(true);
    push_keys(&[102 | KN_BUTTON]);
    assert_eq!(select_mplayer_game(), GAME_IPX);

    stub_reset();
    set_serial_result(GAME_MODEM);
    push_keys(&[100 | KN_BUTTON]);
    assert_eq!(select_mplayer_game(), GAME_MODEM);
    assert_eq!(stub_record().SerialDialogCalls, 1);

    stub_reset();
    set_serial_result(GAME_NORMAL);
    push_keys(&[100 | KN_BUTTON, KN_ESC]);
    assert_eq!(select_mplayer_game(), GAME_NORMAL);
    assert_eq!(stub_record().DialogBoxCalls, 2);
}

#[test]
fn select_skirmish_keeps_looping() {
    let _g = lock();
    stub_reset();
    set_ipx_active(true);
    push_keys(&[101 | KN_BUTTON, KN_ESC]);
    assert_eq!(select_mplayer_game(), GAME_NORMAL);
    unsafe { assert_eq!((*Session_9_get()).Type, GAME_SKIRMISH) }
}

#[test]
fn select_navigation_and_wrap() {
    let _g = lock();
    stub_reset();
    set_ipx_active(true);
    push_keys(&[KN_DOWN, KN_DOWN, KN_RETURN]);
    assert_eq!(select_mplayer_game(), GAME_IPX);
    assert_eq!(stub_record().LastTurnOnId, 102);

    stub_reset();
    push_keys(&[KN_UP, KN_ESC]);
    assert_eq!(select_mplayer_game(), GAME_NORMAL);
    assert_eq!(stub_record().LastTurnOnId, 103);
}

#[test]
fn select_surfaces_restored_redraws() {
    let _g = lock();
    stub_reset();
    set_surfaces_restored(true);
    push_keys(&[KN_ESC]);
    assert_eq!(select_mplayer_game(), GAME_NORMAL);
    unsafe {
        assert_eq!((*AllSurfaces_8_get()).SurfacesRestored, 0);
        assert_eq!((*VisiblePage_2_get()).BlitCalls, 1);
    }
}

#[test]
fn surrender_dialog_paths() {
    let _g = lock();
    stub_reset();
    set_session_type(GAME_SKIRMISH);
    push_keys(&[100 | KN_BUTTON]);
    assert_eq!(surrender_dialog(42), 1);
    let r = stub_record();
    assert_eq!(r.LastDialogW, 480); // 240*RESFACTOR
    assert_eq!(r.LastDialogX, 80);
    assert_eq!(r.FancyTextStrCalls, 1);
    assert_eq!(r.LastTextStringId, 42);

    stub_reset();
    set_session_type(GAME_SKIRMISH);
    push_keys(&[KN_ESC]);
    assert_eq!(surrender_dialog(42), 0);

    stub_reset();
    set_session_type(GAME_SKIRMISH);
    push_keys(&[KN_RIGHT, KN_RETURN]);
    assert_eq!(surrender_dialog(42), 0);
    assert_eq!(stub_record().LastTurnOnId, 101);

    stub_reset();
    set_session_type(GAME_SKIRMISH);
    push_keys(&[KN_RIGHT, KN_LEFT, KN_RETURN]);
    assert_eq!(surrender_dialog(42), 1);
}

#[test]
fn surrender_main_loop_abort() {
    let _g = lock();
    stub_reset();
    set_session_type(GAME_MODEM);
    set_main_loop_results(&[true]);
    push_keys(&[KN_ESC]);
    assert_eq!(surrender_dialog(42), 0);
    assert_eq!(stub_record().MainLoopCalls, 1);
}

#[test]
fn abort_dialog_paths() {
    let _g = lock();
    stub_reset();
    set_session_type(GAME_SKIRMISH);
    push_keys(&[100 | KN_BUTTON]);
    assert_eq!(abort_dialog(), 1);
    let r = stub_record();
    assert_eq!(r.LastDialogW, 340); // 170*RESFACTOR
    assert_eq!(r.LastDialogX, 150);

    stub_reset();
    set_session_type(GAME_SKIRMISH);
    push_keys(&[KN_RIGHT, KN_RETURN]);
    assert_eq!(abort_dialog(), 0);

    stub_reset();
    set_session_type(GAME_SKIRMISH);
    push_keys(&[KN_ESC]);
    assert_eq!(abort_dialog(), 0);
}

#[test]
fn computer_message_is_empty() {
    let _g = lock();
    stub_reset();
    let before = snapshot_values();
    computer_message();
    assert_eq!(snapshot_values(), before);
}

#[test]
fn clear_listbox_and_vector() {
    let _g = lock();
    stub_reset();
    let list = list_new();
    list_add(list, "one");
    list_add(list, "two");
    list_add(list, "three");
    assert_eq!(list_count(list), 3);
    clear_listbox(list);
    assert_eq!(list_count(list), 0);
    unsafe {
        assert_eq!((*list).RemoveCalls, 3);
        assert_eq!((*list).FlagRedrawCalls, 1);
    }
    list_free(list);

    let vector = vector_new();
    vector_add(vector, "alpha");
    vector_add(vector, "beta");
    assert_eq!(vector_count(vector), 2);
    clear_vector(vector);
    assert_eq!(vector_count(vector), 0);
    vector_free(vector);
}

#[test]
fn shipped_constant_pins() {
    assert_eq!(GAME_NORMAL, 0);
    assert_eq!(GAME_IPX, 3);
    assert_eq!(GAME_SKIRMISH, 5);
    assert_eq!(GAME_GLYPHX_MULTIPLAYER, 8);
    assert_eq!(KN_BUTTON, 0x8000);
    assert_eq!(KN_ESC, 0x1B);
    assert_eq!(TXT_SELECT_MPLAYER_GAME, 186);
    assert_eq!(TXT_MODEM_SERIAL, 187);
    assert_eq!(TXT_NETWORK, 188);
    assert_eq!(TXT_SKIRMISH, 482);
    assert_eq!(TPF_BUTTON, 0x0116);
}
