// Parity vs shipped TIBERIANDAWN/MPLAYER.CPP values.
use cnc_mplayer_td::*;
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
fn reset() {
    stub_reset();
    file_clear();
    unsafe {
        SeenBuff_4_get_mut().Width = 320;
        SeenBuff_4_get_mut().Height = 200;
    }
}
fn lcg_next(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(1103515245).wrapping_add(12345);
    (*state >> 16) & 0x7FFF
}
fn find_seed(first_want: u64, range: u64) -> u64 {
    for seed in 0..100000u64 {
        let mut st = seed;
        if lcg_next(&mut st) % 4 == first_want && (range == 99 || lcg_next(&mut st) % 3 == range) {
            return seed;
        }
    }
    panic!("no seed found");
}
#[test]
fn shipped_constants() {
    let _g = lock();
    reset();
    assert_eq!(GAME_NORMAL, 0);
    assert_eq!(GAME_IPX, 3);
    assert_eq!(GAME_GLYPHX_MULTIPLAYER, 5);
    assert_eq!(TXT_SURRENDER, 659);
    assert_eq!(TXT_FROM_COMPUTER, 613);
    assert_eq!(TXT_COMP_MSG1, 614);
    assert_eq!(TXT_CANCEL, 27);
    assert_eq!(TXT_OK, 37);
    assert_eq!(KN_RETURN, 0x100D);
    assert_eq!(KN_ESC, 0x101B);
    assert_eq!(KN_BUTTON, 0x8000);
    assert_eq!(HousesType_HOUSE_GOOD, 0);
    assert_eq!(HousesType_HOUSE_MULTI1, 4);
    assert_eq!(unsafe { *MPlayerMax_22_get() }, 6);
}
#[test]
fn select_and_settings_are_empty() {
    let _g = lock();
    reset();
    assert_eq!(select_mplayer_game(), GAME_NORMAL);
    read_multiplayer_settings();
    write_multiplayer_settings();
    let r = stub_record();
    assert_eq!(r.DialogBoxCalls, 0);
    assert_eq!(r.InputCalls, 0);
    assert_eq!(r.FileReadCalls, 0);
}
#[test]
fn scenario_descriptions_roundtrip() {
    let _g = lock();
    reset();
    file_put("SCEN000.INI", b"[Basic]\nName=Alpha Base\n");
    file_put("SCEN002.INI", b"[Basic]\nName=Beta Strike\n");
    read_scenario_descriptions();
    assert_eq!(filenum_count(), 2);
    assert_eq!(scenarios_count(), 2);
    assert_eq!(description_at(0), "Alpha Base");
    assert_eq!(description_at(1), "Beta Strike");
    let r = stub_record();
    assert_eq!(r.SetScenarioNameCalls, 102);
    assert_eq!(r.LastScenarioNum, 2);
    assert_eq!(r.FileAvailableCalls, 100);
    assert_eq!(r.FileReadCalls, 2);
    free_scenario_descriptions();
    assert_eq!(scenarios_count(), 0);
    assert_eq!(filenum_count(), 0);
}
#[test]
fn computer_message_garbled_echo() {
    let _g = lock();
    reset();
    // MULTI1 is human (skipped); MULTI2 is the computer, remap 4 -> CC_GREEN (3).
    set_house(HousesType_HOUSE_MULTI1 as i32, true, false, 0);
    set_house(HousesType_HOUSE_MULTI1 as i32 + 1, false, false, 4);
    set_last_message("hello brave world!");
    // Seed where IRandom(0,3)==2 and IRandom(0,2)==1 (garble the echo).
    let seed = find_seed(2, 1);
    set_random(seed);
    computer_message();
    let r = stub_record();
    assert_eq!(r.AddMessageCalls, 1);
    assert_eq!(r.LastMessageColor, 3);
    assert_eq!(r.LastMessageFlags, 0x4046);
    assert_eq!(r.LastMessageDuration, 600);
    let txt = String::from_utf8_lossy(&fixed_bytes_pub(&r.LastMessageText)).into_owned();
    assert!(txt.starts_with("TXT613 "), "garbled text: {txt}");
    let body = &txt["TXT613 ".len()..];
    assert!(body.ends_with('!'), "punct kept: {body}");
    let mut words: Vec<&str> = body.trim_end_matches('!').split(' ').collect();
    words.sort();
    assert_eq!(words, vec!["brave", "hello", "world"]);
}
#[test]
fn computer_message_canned() {
    let _g = lock();
    reset();
    set_house(HousesType_HOUSE_MULTI1 as i32, false, false, 0);
    set_last_message("ignored");
    // Seed where first IRandom(0,3) != 2 (canned branch).
    let seed = find_seed(0, 99);
    set_random(seed);
    computer_message();
    let r = stub_record();
    assert_eq!(r.AddMessageCalls, 1);
    assert_eq!(r.LastMessageColor, 5); // TColors[0] = YELLOW
    let txt = String::from_utf8_lossy(&fixed_bytes_pub(&r.LastMessageText)).into_owned();
    let parts: Vec<&str> = txt.split(' ').collect();
    assert_eq!(parts.len(), 2, "canned text: {txt}");
    assert_eq!(
        parts[0], parts[1],
        "static Text_String buffer aliasing: {txt}"
    );
    assert!(parts[0].starts_with("TXT61"), "canned text: {txt}");
}
#[test]
fn computer_message_no_computer_house() {
    let _g = lock();
    reset();
    for h in 0..6 {
        set_house(HousesType_HOUSE_MULTI1 as i32 + h, true, false, 0);
    }
    computer_message();
    assert_eq!(stub_record().AddMessageCalls, 0);
}
#[test]
fn surrender_ok_and_esc() {
    let _g = lock();
    reset();
    push_key(100 | KN_BUTTON);
    assert_eq!(surrender_dialog(), 1);
    let r = stub_record();
    assert_eq!(r.DialogBoxCalls, 1);
    assert_eq!(r.LastDialogW, 170);
    assert_eq!(r.LastDialogH, 53);
    reset();
    push_key(KN_ESC);
    assert_eq!(surrender_dialog(), 0);
}
fn fixed_bytes_pub(buf: &[std::ffi::c_char; 160]) -> Vec<u8> {
    let mut out = Vec::new();
    for &c in buf.iter() {
        if c == 0 {
            break;
        }
        out.push(c as u8);
    }
    out
}
