// read off the shipped function, not guessed
//
// `TIBERIANDAWN/SPECIAL.CPP:42-266` and `SPECIAL.H:33-264`, with the gadget
// closure read off `LINK.CPP:280-306`, `TOGGLE.CPP:62-114`,
// `TEXTBTN.CPP:140-158`, `CHECKBOX.CPP:58-67` and `EVENT.CPP:128-134`. The
// display recorders stand in for the screen, the input source is scripted, and
// every pinned value is the shipped one.

use cnc_special_td::{
    cnc_special_td_dialog, cnc_special_td_push_input, cnc_special_td_record,
    cnc_special_td_record_reset, cnc_special_td_set_flags, cnc_special_td_set_game,
    cnc_special_td_set_main_loop, ColorType_GREEN, ColorType_TBLACK,
    GadgetClass_FlagEnum_LEFTPRESS, GadgetClass_FlagEnum_LEFTRELEASE,
    GadgetClass_FlagEnum_RIGHTPRESS, GameEnum_GAME_NORMAL, MouseType_MOUSE_NORMAL, SpecialRecord,
    TextPrintType_TPF_6PT_GRAD, TextPrintType_TPF_NOSHADOW, TextPrintType_TPF_USE_GRAD_PAL,
};

/// The dialog mutates process-global recorders, so every test holds this for
/// its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

const BTN: i32 = 0x8000;
const RESTORE: i32 = 0x5EED;

fn run(flags: [i32; 13], game: i32, main_loop: i32, keys: &[i32]) -> SpecialRecord {
    unsafe {
        cnc_special_td_record_reset();
        cnc_special_td_set_flags(
            flags[0], flags[1], flags[2], flags[3], flags[4], flags[5], flags[6], flags[7],
            flags[8], flags[9], flags[10], flags[11], flags[12],
        );
        cnc_special_td_set_game(game);
        cnc_special_td_set_main_loop(main_loop);
        for key in keys {
            cnc_special_td_push_input(*key);
        }
        cnc_special_td_dialog();
        *cnc_special_td_record()
    }
}

const BASE: [i32; 13] = [1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1];
const OFF: [i32; 13] = [0; 13];

#[test]
fn the_closure_constants_are_the_shipped_values() {
    let _serial = serial();
    assert_eq!(ColorType_TBLACK, 0);
    assert_eq!(ColorType_GREEN, 3);
    assert_eq!(TextPrintType_TPF_6PT_GRAD, 6);
    assert_eq!(TextPrintType_TPF_NOSHADOW, 16);
    assert_eq!(TextPrintType_TPF_USE_GRAD_PAL, 16384);
    assert_eq!(MouseType_MOUSE_NORMAL, 0);
    assert_eq!(GameEnum_GAME_NORMAL, 0);
    assert_eq!(GadgetClass_FlagEnum_LEFTPRESS, 1);
    assert_eq!(GadgetClass_FlagEnum_LEFTRELEASE, 4);
    assert_eq!(GadgetClass_FlagEnum_RIGHTPRESS, 16);
    assert_eq!(cnc_special_td::BoxStyleEnum_BOXSTYLE_GREEN_DOWN, 6);
}

#[test]
fn the_shipped_geometry_is_236_by_162_at_42_19() {
    let _serial = serial();
    let record = run(BASE, 0, 0, &[0x101B]);
    assert_eq!(record.DialogBoxCalls, 1);
    assert_eq!((record.DialogX, record.DialogY), (42, 19));
    assert_eq!((record.DialogW, record.DialogH), (236, 162));
    assert_eq!(record.CaptionCalls, 1);
    assert_eq!(
        (
            record.CaptionID,
            record.CaptionX,
            record.CaptionY,
            record.CaptionW
        ),
        (600, 42, 19, 236)
    );
}

#[test]
fn the_ten_check_boxes_are_at_the_shipped_offsets() {
    let _serial = serial();
    let record = run(BASE, 0, 0, &[0x101B]);
    assert_eq!(record.CheckBoxCalls, 10);
    for i in 0..10 {
        assert_eq!(record.CbxID[i as usize], 100 + i);
        assert_eq!(record.CbxX[i as usize], 49);
        assert_eq!(record.CbxY[i as usize], 39 + i * 10);
        assert_eq!(record.CbxW[i as usize], 7);
        assert_eq!(record.CbxH[i as usize], 7);
    }
}

#[test]
fn the_ten_descriptions_are_printed_in_shipped_order() {
    let _serial = serial();
    let record = run(BASE, 0, 0, &[0x101B]);
    let expected = [676, 601, 602, 603, 604, 606, 678, 609, 610, 654];
    assert_eq!(record.PrintCalls, 10);
    for (i, id) in expected.iter().enumerate() {
        assert_eq!(record.PrintID[i], *id);
        assert_eq!(record.PrintX[i], 59);
        assert_eq!(record.PrintY[i], 39 + (i as i32) * 10);
        assert_eq!(record.PrintFore[i], 3);
        assert_eq!(record.PrintBack[i], 0);
        assert_eq!(record.PrintFlag[i], 16406);
    }
}

#[test]
fn the_seed_pass_turns_each_box_to_its_special_flag() {
    let _serial = serial();
    let record = run(BASE, 0, 0, &[0x101B]);
    assert_eq!(record.ToggleCalls, 10);
    for i in 0..10 {
        assert_eq!(record.ToggleID[i as usize], 100 + i);
        assert_eq!(record.ToggleOn[i as usize], if i % 2 == 0 { 1 } else { 0 });
    }
}

#[test]
fn draw_all_visits_ok_the_ten_boxes_then_cancel() {
    let _serial = serial();
    let record = run(BASE, 0, 0, &[0x101B]);
    assert_eq!(record.DrawAllCalls, 1);
    assert_eq!(record.DrawAllForced[0], 1);
    assert_eq!(record.DrawAllVisits[0], 12);
    assert_eq!(record.VisitCalls, 12);
    assert_eq!(
        (
            record.Visit[0].kind,
            record.Visit[0].id,
            record.Visit[0].x,
            record.Visit[0].y,
            record.Visit[0].w,
            record.Visit[0].h,
        ),
        (3, 200, 47, 166, 20, 12)
    );
    for i in 0..10 {
        let at = 1 + i;
        assert_eq!(record.Visit[at].kind, 5);
        assert_eq!(record.Visit[at].id, 109 - i as i32);
        assert_eq!(record.Visit[at].y, 39 + (9 - i as i32) * 10);
    }
    assert_eq!((record.Visit[11].kind, record.Visit[11].id), (3, 201));
}

#[test]
fn five_checked_boxes_paint_their_diagonals() {
    let _serial = serial();
    let record = run(BASE, 0, 0, &[0x101B]);
    assert_eq!(record.HideMouse, 11, "the dialog plus ten check boxes");
    assert_eq!(record.ShowMouse, 11);
    assert_eq!(record.BoxCalls, 10);
    assert_eq!(record.FillCalls, 10);
    assert_eq!(
        record.LineCalls, 10,
        "five checked boxes draw two lines each"
    );
    for i in 0..10 {
        assert_eq!(record.BoxStyle[i], 6);
        assert_eq!(record.BoxFilled[i], 0);
        assert_eq!(record.FillColor[i], 13);
        assert_eq!(record.LineColor[i], 12);
    }
}

#[test]
fn escape_posts_the_edited_flags() {
    let _serial = serial();
    let record = run(BASE, 0, 0, &[0x101B]);
    assert_eq!(record.InputCalls, 1);
    assert_eq!(record.InputKeys[0], 0x101B);
    assert_eq!(record.CallBacks, 1);
    assert_eq!(record.LogicPageSets, 1);
    assert_eq!(record.MouseShapeCalls, 1);
    assert_eq!(record.MouseShape, 0);
    assert_eq!(record.MouseRevertCalls, 1);
    assert_eq!(record.HiddenClearCalls, 1);
    assert_eq!(record.MapFlagCalls, 1);
    assert_eq!(record.MapFlagComplete, 1);
    assert_eq!(record.MapRenderCalls, 1);
    assert_eq!(record.EventCalls, 1);
    assert_eq!(record.EventSpecial, [1, 0, 1, 0, 1, 0, 1, 0, 0, 1, 1, 0, 1]);
}

#[test]
fn toggling_the_first_setting_flips_it_into_the_event() {
    let _serial = serial();
    let record = run(OFF, 0, 0, &[100 | BTN, 200 | BTN]);
    assert_eq!(record.ToggleCalls, 11);
    assert_eq!(record.ToggleOn[0], 0, "the seed pass turns it off");
    assert_eq!(record.ToggleOn[10], 1, "the click turns it on");
    assert_eq!(record.EventCalls, 1);
    assert_eq!(record.EventSpecial[0], 1);
    assert_eq!(record.EventSpecial[1], 0);
}

#[test]
fn the_cancel_button_posts_nothing() {
    let _serial = serial();
    let record = run(BASE, 0, 0, &[201 | BTN]);
    assert_eq!(record.EventCalls, 0);
    assert_eq!(record.MapRenderCalls, 1);
}

#[test]
fn kn_none_and_unknown_keys_continue_the_loop() {
    let _serial = serial();
    let record = run(BASE, 0, 0, &[0, 0x1234, 0x101B]);
    assert_eq!(record.InputCalls, 3);
    assert_eq!(record.InputKeys[0], 0);
    assert_eq!(record.InputKeys[1], 0x1234);
    assert_eq!(record.EventCalls, 1);
}

#[test]
fn a_surface_restore_forces_a_second_redraw() {
    let _serial = serial();
    let record = run(BASE, 0, 0, &[RESTORE, 0x101B]);
    assert_eq!(record.DrawAllCalls, 2);
    assert_eq!(record.DrawAllForced, [1, 1, 0, 0, 0, 0, 0, 0]);
    assert_eq!(record.VisitCalls, 24);
    assert_eq!(record.EventCalls, 1);
}

#[test]
fn the_non_normal_game_uses_main_loop_instead_of_call_back() {
    let _serial = serial();
    let record = run(BASE, 4, 1, &[]);
    assert_eq!(record.CallBacks, 0);
    assert_eq!(record.MainLoops, 1);
    assert_eq!(
        record.InputCalls, 1,
        "the false process flag still finishes the pass"
    );
    assert_eq!(record.EventCalls, 0, "the empty queue is KN_NONE");
    assert_eq!(record.MapRenderCalls, 1);
}

#[test]
fn every_setting_toggled_posts_thirteen_flags() {
    let _serial = serial();
    let mut keys = Vec::new();
    for id in 100..110 {
        keys.push(id | BTN);
    }
    keys.push(0x101B);
    let record = run(OFF, 0, 0, &keys);
    assert_eq!(record.ToggleCalls, 20);
    assert_eq!(record.EventCalls, 1);
    assert_eq!(
        record.EventSpecial,
        [1, 1, 0, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1],
        "defender advantage and the two growth flags are not table entries"
    );
}
