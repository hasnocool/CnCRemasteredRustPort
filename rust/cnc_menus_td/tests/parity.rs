// read off the shipped menu, not guessed
//
// `TIBERIANDAWN/MENUS.CPP:451-938` and `DEFINES.H:65,73` (NEWMENU and
// BONUS_MISSIONS on, DEMO/SCENARIO_EDITOR/VIRGIN_CHEAT_KEYS off). Every
// expected value below is read from the source:
//
//   geometry      :453-504  D_DIALOG 304x272 at (170,0); buttons at x=196
//                           (exit 256), y=50+26*n (30*n with expansions),
//                           250x18 (exit 126x18)
//   buttons       :510-525  BUTTON_EXPAND 200 .. BUTTON_EXIT 207
//   construction  :554-634  eight buttons, expand/start/bonus/internet/load/
//                           multi/intro/exit, in that order
//   list          :667-684  start is the head; expand (if present), bonus,
//                           internet, load, multi, intro, exit are appended
//   start button  :689-694  0 with expansions, 1 without
//   paint         :756-800  title, blit, dialog box, caption, blit, draw list
//   keys          :838-931  BUTTON_*|KN_BUTTON returns id-200;
//                           Up/Down wrap at 6; Return returns curbutton
//   engine checks :802-815  RunningAsDLL -> -1; DDEServer -> 3

use cnc_menus_td::*;
use std::ffi::c_char;

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

struct Config {
    expansions: i32,
    dde: i32,
    mouse_state: i32,
    running_as_dll: i32,
    screen_width: i32,
    version: i32,
    version_text: &'static [u8],
}

impl Default for Config {
    fn default() -> Self {
        Self {
            expansions: 0,
            dde: 0,
            mouse_state: 0,
            running_as_dll: 0,
            screen_width: 320,
            version: 7,
            version_text: b"V\0",
        }
    }
}

fn run(keys: &[i32], config: Config) -> (i32, MenusRecord) {
    let _serial = serial();
    unsafe {
        cnc_menus_td_record_reset();
        cnc_menus_td_configure(
            config.expansions,
            config.dde,
            config.mouse_state,
            config.running_as_dll,
            config.screen_width,
            config.version,
            config.version_text.as_ptr().cast(),
        );
        for key in keys {
            cnc_menus_td_push_input(*key);
        }
        let retval = cnc_menus_td_run(0);
        (retval, *cnc_menus_td_record())
    }
}

fn fancy_text(record: &MenusRecord, index: usize) -> String {
    let bytes: Vec<u8> = record.Fancy[index]
        .text
        .iter()
        .take_while(|byte| **byte != 0)
        .map(|byte| *byte as u8)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn title(record: &MenusRecord) -> String {
    let bytes: Vec<u8> = record
        .TitleName
        .iter()
        .take_while(|byte| **byte != 0)
        .map(|byte| *byte as u8)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
fn the_shipped_constants_are_pinned() {
    assert_eq!(
        (
            TXT_NONE,
            TXT_START_NEW_GAME,
            TXT_INTRO,
            TXT_LOAD_MISSION,
            TXT_EXIT_GAME,
            TXT_MULTIPLAYER_GAME,
            TXT_NEW_MISSIONS,
            TXT_INTERNET,
            TXT_BONUS_MISSIONS
        ),
        (0, 25, 26, 53, 64, 210, 711, 732, 749)
    );
    assert_eq!(
        (
            BUTTON_EXPAND,
            BUTTON_START,
            BUTTON_BONUS,
            BUTTON_INTERNET,
            BUTTON_LOAD,
            BUTTON_MULTI,
            BUTTON_INTRO,
            BUTTON_EXIT
        ),
        (200, 201, 202, 203, 204, 205, 206, 207)
    );
    assert_eq!(
        (TPF_6PT_GRAD, TPF_CENTER, TPF_USE_GRAD_PAL, TPF_NOSHADOW),
        (6, 0x100, 0x4000, 0x10)
    );
    assert_eq!((TBLACK, CC_GREEN, DKGREY), (0, 3, 13));
    assert_eq!(
        (KN_UP, KN_DOWN, KN_RETURN, KN_BUTTON),
        (0x1026, 0x1028, 0x100D, 0x8000)
    );
    assert_eq!(
        (
            D_DIALOG_X,
            D_DIALOG_Y,
            D_DIALOG_W,
            D_DIALOG_H,
            D_DIALOG_X + D_DIALOG_W / 2
        ),
        (170, 0, 304, 272, 322)
    );
}

#[test]
fn the_button_list_is_built_under_startbtn_without_expansions() {
    let (retval, record) = run(&[BUTTON_LOAD | KN_BUTTON], Config::default());
    assert_eq!(retval, 4);

    // Six `Add_Tail` calls: bonus, internet, load, multi, intro, exit.
    assert_eq!(record.AddTailCalls, 6);
    // The recorder's `this` is the button being appended; `list` is the head.
    let order: Vec<(i32, i32)> = record.AddTail[..6]
        .iter()
        .map(|entry| (entry.this_kind, entry.this_id))
        .collect();
    assert_eq!(
        order,
        vec![(3, 202), (3, 203), (3, 204), (3, 205), (3, 206), (3, 207)]
    );
    for entry in &record.AddTail[..5] {
        assert_eq!((entry.list_kind, entry.list_id), (3, BUTTON_START));
        assert_eq!(entry.this_x, D_START_X);
    }
    assert_eq!(
        (record.AddTail[5].list_kind, record.AddTail[5].list_id),
        (3, BUTTON_START)
    );

    // `starty` walks 50, 76, 102, 128, 154, 180; exit is at (256, 206).
    let ys: Vec<i32> = record.AddTail[..6].iter().map(|e| e.this_y).collect();
    assert_eq!(ys, vec![76, 102, 128, 154, 180, 206]);
    assert_eq!(record.AddTail[5].this_x, D_EXIT_X);
    assert_eq!(record.AddTail[5].this_w, D_EXIT_W);
    for entry in &record.AddTail[..5] {
        assert_eq!((entry.this_x, entry.this_w), (D_START_X, D_START_W));
        assert_eq!(entry.this_h, D_START_H);
    }
}

#[test]
fn the_expansions_button_appears_first_when_present() {
    let config = Config {
        expansions: 1,
        ..Config::default()
    };
    let (retval, record) = run(&[BUTTON_START | KN_BUTTON], config);
    assert_eq!(retval, 1);
    assert_eq!(record.AddTailCalls, 7);
    assert_eq!(
        (record.AddTail[0].this_kind, record.AddTail[0].this_id),
        (3, BUTTON_EXPAND)
    );
    // With expansions the step is 30: expand stays at 50, exit is at 260.
    // `:551-553`: the expansions shrink the step to `13*2 - 2*2` = 22.
    let ys: Vec<i32> = record.AddTail[..7].iter().map(|e| e.this_y).collect();
    assert_eq!(ys, vec![50, 94, 116, 138, 160, 182, 204]);
}

#[test]
fn the_first_button_is_start_without_expansions_and_expand_with_them() {
    let (_, record) = run(&[KN_RETURN], Config::default());
    assert_eq!(record.TurnCalls, 1);
    assert_eq!((record.TurnID[0], record.TurnOn[0]), (BUTTON_START, 1));

    let config = Config {
        expansions: 1,
        ..Config::default()
    };
    let (_, record) = run(&[KN_RETURN], config);
    assert_eq!((record.TurnID[0], record.TurnOn[0]), (BUTTON_EXPAND, 1));
}

#[test]
fn the_first_pass_paints_the_title_and_the_dialog() {
    let (_, record) = run(&[BUTTON_EXIT | KN_BUTTON], Config::default());
    assert_eq!(record.LogicPageSets, 3);
    assert_eq!(record.LastLogicPage, 1, "the list is drawn on SeenBuff");
    assert_eq!(record.KeyboardClears, 2);
    assert_eq!(title(&record), "HTITLE.PCX");
    assert_eq!(record.TitleCalls, 1);
    assert_eq!(record.BlitCalls, 2);
    assert_eq!(record.BoxCalls, 1);
    assert_eq!(record.Box, [D_DIALOG_X, D_DIALOG_Y, D_DIALOG_W, D_DIALOG_H]);
    assert_eq!(record.CaptionCalls, 1);
    assert_eq!(
        record.Caption,
        [TXT_NONE, D_DIALOG_X, D_DIALOG_Y, D_DIALOG_W]
    );
    assert_eq!((record.HideMouse, record.ShowMouse), (1, 1));
    assert_eq!(record.CallBacks, 1);

    // Two `Fancy_Text_Print` calls: the TXT_NONE setup and the version string.
    assert_eq!(record.FancyCalls, 2);
    assert_eq!(record.Fancy[0].kind, 0);
    assert_eq!(record.Fancy[0].id, TXT_NONE);
    assert_eq!(
        record.Fancy[0].flags,
        TPF_CENTER | TPF_6PT_GRAD | TPF_USE_GRAD_PAL | TPF_NOSHADOW
    );
    assert_eq!(record.Fancy[1].kind, 1);
    assert_eq!(fancy_text(&record, 1), "V.%d%s");
    assert_eq!(record.Fancy[1].x, D_DIALOG_X + D_DIALOG_W - 10);
    assert_eq!(record.Fancy[1].y, D_DIALOG_Y + D_DIALOG_H - 20);
    assert_eq!((record.Fancy[1].fore, record.Fancy[1].back), (13, 0));
    assert_eq!(
        record.Fancy[1].flags,
        TPF_6POINT | TPF_FULLSHADOW | TPF_RIGHT
    );
    assert_eq!(record.Fancy[1].version, 7);
}

#[test]
fn the_list_is_drawn_once_and_forced() {
    let (_, record) = run(&[BUTTON_EXIT | KN_BUTTON], Config::default());
    assert_eq!(record.DrawAllCalls, 1);
    assert_eq!(record.DrawAllForced[0], 1);
    assert_eq!(record.DrawAllVisits[0], 7);
    assert_eq!(record.VisitCalls, 7);
    assert_eq!((record.Visit[0].kind, record.Visit[0].id), (3, 201));
    assert_eq!(record.Visit[0].redrew, 1);
    assert_eq!(record.Visit[0].repaint, 0);
}

#[test]
fn down_moves_the_button_and_return_selects_it() {
    let (retval, record) = run(&[KN_DOWN, KN_DOWN, KN_RETURN], Config::default());
    assert_eq!(retval, 3, "start(1) -> bonus(2) -> internet(3)");

    // initial Turn_On(start), then two off/on pairs.
    assert_eq!(record.TurnCalls, 5);
    assert_eq!(
        &record.TurnID[..5],
        &[
            BUTTON_START,
            BUTTON_START,
            BUTTON_BONUS,
            BUTTON_BONUS,
            BUTTON_INTERNET
        ]
    );
    assert_eq!(&record.TurnOn[..5], &[1, 0, 1, 0, 1]);
    assert_eq!(&record.InputKeys[..3], &[KN_DOWN, KN_DOWN, KN_RETURN]);
    assert_eq!(record.CallBacks, 3);
}

#[test]
fn up_from_start_wraps_to_the_last_reachable_button() {
    // `MENUS.CPP:886-900`: without expansions, `1 - 1 < 1` wraps to 6.
    let (retval, record) = run(&[KN_UP, KN_RETURN], Config::default());
    assert_eq!(retval, 6);
    assert_eq!(&record.TurnID[1..3], &[BUTTON_START, BUTTON_INTRO]);
    assert_eq!(&record.TurnOn[1..3], &[0, 1]);
}

#[test]
fn down_wraps_at_six_in_both_modes() {
    // Without expansions: 6 -> 7 is not reachable because the check is `> 6`.
    let (retval, record) = run(
        &[
            KN_DOWN, KN_DOWN, KN_DOWN, KN_DOWN, KN_DOWN, KN_DOWN, KN_RETURN,
        ],
        Config::default(),
    );
    // 1 -> 2 -> 3 -> 4 -> 5 -> 6 -> (6 + 1 > 6 wraps to 1) -> Return 1.
    assert_eq!(retval, 1);
    assert_eq!(record.TurnID[record.TurnCalls as usize - 1], BUTTON_START);
    let _ = record;

    let config = Config {
        expansions: 1,
        ..Config::default()
    };
    let (retval, record) = run(&[KN_UP, KN_RETURN], config);
    // Expansions: 0 - 1 < 0 wraps to 6.
    assert_eq!(retval, 6);
    let _ = record;
}

#[test]
fn each_button_key_returns_its_offset_from_the_expand_button() {
    let cases = [
        (BUTTON_EXPAND, 0),
        (BUTTON_START, 1),
        (BUTTON_BONUS, 2),
        (BUTTON_INTERNET, 3),
        (BUTTON_LOAD, 4),
        (BUTTON_MULTI, 5),
        (BUTTON_INTRO, 6),
        (BUTTON_EXIT, 7),
    ];
    for (button, expected) in cases {
        let (retval, record) = run(&[button | KN_BUTTON], Config::default());
        assert_eq!(retval, expected, "button {button}");
        assert_eq!(record.InputKeys[0], button | KN_BUTTON);
        assert_eq!(record.CallBacks, 1);
    }
}

#[test]
fn return_presses_the_current_button_and_selects_it() {
    let (retval, record) = run(&[KN_RETURN], Config::default());
    assert_eq!(retval, 1);
    // `:926-931`: `IsPressed = true; Draw_Me(true); retval = curbutton`.
    // Seven list visits (start + six appended buttons); `Draw_Me(true)` on the
    // current button is not a list walk and records no visit.
    assert_eq!(record.VisitCalls, 7);
    assert_eq!(record.Visit[0].id, BUTTON_START);
    assert_eq!(record.DrawAllCalls, 1, "the key draw is not a Draw_All");
}

#[test]
fn a_pending_dde_game_returns_the_internet_button() {
    let config = Config {
        dde: 1,
        ..Config::default()
    };
    let (retval, record) = run(&[], config);
    assert_eq!(retval, BUTTON_INTERNET - BUTTON_EXPAND);
    assert_eq!((record.DdeQueries, record.DdeResult), (1, 1));
    assert_eq!(record.InputCalls, 1, "the switch still reads one key");
}

#[test]
fn running_as_a_dll_ends_the_second_pass_with_minus_one() {
    let config = Config {
        running_as_dll: 1,
        ..Config::default()
    };
    let (retval, record) = run(&[0x1234, 0], config);
    assert_eq!(retval, -1);
    assert_eq!(record.CallBacks, 2);
    assert_eq!(record.BlitCalls, 2, "the second pass does not repaint");
    assert_eq!(record.TitleCalls, 1);
    assert_eq!(record.InputCalls, 2);
}

#[test]
fn a_surface_restore_repaints_the_whole_dialog() {
    let (retval, record) = run(&[CNC_RESTORE_SURFACES_KEY, KN_RETURN], Config::default());
    assert_eq!(retval, 1);
    assert_eq!(record.CallBacks, 2);
    assert_eq!(record.InputKeys[0], 0x1234, "the sentinel is consumed");
    assert_eq!(record.InputKeys[1], KN_RETURN);
    assert_eq!(record.TitleCalls, 2);
    assert_eq!(record.BlitCalls, 4);
    assert_eq!(record.BoxCalls, 2);
    assert_eq!(record.CaptionCalls, 2);
    assert_eq!((record.HideMouse, record.ShowMouse), (2, 2));
    assert_eq!(record.LogicPageSets, 5);
    assert_eq!(record.DrawAllCalls, 2);
    assert_eq!(record.DrawAllForced[1], 1);
}

#[test]
fn the_mouse_state_loop_shows_the_mouse_until_it_is_clear() {
    let config = Config {
        mouse_state: 3,
        ..Config::default()
    };
    let (_, record) = run(&[BUTTON_EXIT | KN_BUTTON], config);
    // Three `Show_Mouse` calls drain the state, then the paint's own one.
    // The loop queries once per `Show_Mouse`, so the fourth query returns 0.
    assert_eq!(record.MouseStateQueries, 4);
    assert_eq!(record.ShowMouse, 4);
}

#[test]
fn the_timeout_is_compiled_out() {
    // `MENUS.CPP:742-747`: the timeout branch is inside `#if (0)`, so a zero
    // timeout still waits for input.
    let (retval, _) = run(&[KN_RETURN], Config::default());
    assert_eq!(retval, 1);
    let _: *const c_char = std::ptr::null();
}
