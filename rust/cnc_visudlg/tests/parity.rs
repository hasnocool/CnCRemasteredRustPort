// read off the shipped function, not guessed
//
// `REDALERT/VISUDLG.CPP:56-413` and `VISUDLG.H:39-70`, with the gadget,
// options and key constants read off `DEFINES.H`, `CONQUER.H`, `KEY.H`,
// `GADGET.H`, `OPTIONS.CPP` and `FIXED.CPP` (the exact lines are named in
// `src/lib.rs` and `visudlgstub.h`). Every expected number below comes from
// those shipped sources, not from a run of this translation:
//
//   OPTION_X = (320-216)/2 = 52;  OPTION_Y = (200-122)/2 = 39;
//   TEXT_X = 80, TEXT_Y = 69, SLIDER_X = 157, SLIDER_Y = 69,
//   SLIDER_WIDTH = 70, SLIDER_HEIGHT = 5, SLIDER_Y_SPACING = 11,
//   BUTTON_Y = 141;  RESFACTOR = 1.
//
// optionsbtn.X = 52 + (216 - 60 - 17) = 191 and resetbtn.X = 52 + 17 = 69.
// The options store starts at fixed::_1_2, so the shipped
// `Get_Brightness() * 256` arithmetic seeds each slider at 128 with a
// 20-unit thumb, and the measured button geometry is 60x12 and 80x12.

use cnc_visudlg::{
    cnc_visudlg_process, cnc_visudlg_push_input, cnc_visudlg_record, cnc_visudlg_record_reset,
    cnc_visudlg_set_session_type, VisuDlgEvent, VisuDlgRecord, BUTTON_BRIGHTNESS, BUTTON_OPTIONS,
    BUTTON_RESET, BUTTON_Y, KN_BUTTON, KN_DOWN, KN_ESC, KN_LEFT, KN_RETURN, KN_RIGHT, KN_UP,
    OPTION_HEIGHT, OPTION_WIDTH, OPTION_X, OPTION_Y, SLIDER_HEIGHT, SLIDER_WIDTH, SLIDER_X,
    SLIDER_Y, SLIDER_Y_SPACING, TBLACK, TEXT_X, TEXT_Y, TPF_BRIGHT_COLOR, TPF_RIGHT, TPF_TEXT,
    TXT_BRIGHTNESS, TXT_COLOR, TXT_CONTRAST, TXT_OK, TXT_RESET_MENU, TXT_TINT, TXT_VISUAL_CONTROLS,
};

/// The recorder and the options store are process-global (the differential
/// needs that), so every test holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

const GAME_NORMAL: i32 = 0;
const GAME_INTERNET: i32 = 4;

/// Run the shipped `Process` with the scripted key sequence.
fn run(keys: &[i32]) -> VisuDlgRecord {
    run_as(keys, GAME_NORMAL)
}

fn run_as(keys: &[i32], game_type: i32) -> VisuDlgRecord {
    unsafe {
        cnc_visudlg_record_reset();
        cnc_visudlg_set_session_type(game_type);
        for key in keys {
            cnc_visudlg_push_input(*key);
        }
        cnc_visudlg_process();
        *cnc_visudlg_record()
    }
}

fn events<'a>(record: &'a VisuDlgRecord, kind: i32) -> Vec<&'a VisuDlgEvent> {
    record
        .Event
        .iter()
        .take(record.EventCount.max(0) as usize)
        .filter(|event| event.kind == kind)
        .collect()
}

// The record kinds, matching `visudlgstub.cpp` and `cpp/harness/visudlg_diff.cpp`.
const KIND_LOGIC_PAGE: i32 = 1;
const KIND_CALL_BACK: i32 = 2;
const KIND_MAIN_LOOP: i32 = 3;
const KIND_HIDE_MOUSE: i32 = 4;
const KIND_SHOW_MOUSE: i32 = 5;
const KIND_DIALOG_BOX: i32 = 6;
const KIND_CAPTION: i32 = 7;
const KIND_FANCY_TEXT: i32 = 8;
const KIND_INPUT: i32 = 9;
const KIND_ADD_TAIL: i32 = 10;
const KIND_DRAW_ALL: i32 = 11;
const KIND_DRAW_VISIT: i32 = 12;
const KIND_OPTION: i32 = 13;
const KIND_SLIDER_CREATE: i32 = 14;
const KIND_SLIDER_THUMB: i32 = 15;
const KIND_SLIDER_VALUE: i32 = 16;
const KIND_SLIDER_BUMP: i32 = 17;
const KIND_TEXT_BUTTON: i32 = 18;
const KIND_TOGGLE: i32 = 19;
const KIND_FLAG_TO_REDRAW: i32 = 20;

#[test]
fn the_dialog_geometry_is_the_shipped_enum() {
    let _serial = serial();
    assert_eq!(OPTION_WIDTH, 216);
    assert_eq!(OPTION_HEIGHT, 122);
    assert_eq!(OPTION_X, 52);
    assert_eq!(OPTION_Y, 39);
    assert_eq!(TEXT_X, 80);
    assert_eq!(TEXT_Y, 69);
    assert_eq!(SLIDER_X, 157);
    assert_eq!(SLIDER_Y, 69);
    assert_eq!(SLIDER_WIDTH, 70);
    assert_eq!(SLIDER_HEIGHT, 5);
    assert_eq!(SLIDER_Y_SPACING, 11);
    assert_eq!(BUTTON_Y, 141);
    assert_eq!(TXT_OK, 23);
    assert_eq!(TXT_VISUAL_CONTROLS, 44);
    assert_eq!(TXT_RESET_MENU, 158);
}

#[test]
fn the_window_and_logic_page_are_set_before_the_buttons() {
    let _serial = serial();
    let record = run(&[KN_ESC]);
    assert_eq!(events(&record, KIND_LOGIC_PAGE).len(), 1);
    assert!(record.Event[0].kind == KIND_LOGIC_PAGE);
    assert_eq!(events(&record, KIND_CALL_BACK).len(), 1);
}

#[test]
fn the_text_buttons_are_the_shipped_ids_texts_and_widths() {
    let _serial = serial();
    let record = run(&[KN_ESC]);
    let buttons = events(&record, KIND_TEXT_BUTTON);
    assert_eq!(buttons.len(), 2);

    assert_eq!(buttons[0].v[0], BUTTON_OPTIONS);
    assert_eq!(buttons[0].v[1], TXT_OK);
    assert_eq!(buttons[0].v[2], 0x0116);
    assert_eq!(buttons[0].v[3], 0);
    assert_eq!(buttons[0].v[4], BUTTON_Y);
    assert_eq!(buttons[0].v[5], 60);
    assert_eq!(buttons[0].v[6], 12);

    assert_eq!(buttons[1].v[0], BUTTON_RESET);
    assert_eq!(buttons[1].v[1], TXT_RESET_MENU);
    assert_eq!(buttons[1].v[5], 80);
    assert_eq!(buttons[1].v[6], 12);
}

#[test]
fn the_four_sliders_are_the_shipped_vertical_steps() {
    let _serial = serial();
    let record = run(&[KN_ESC]);
    let sliders = events(&record, KIND_SLIDER_CREATE);
    assert_eq!(sliders.len(), 4);
    for (index, slider) in sliders.iter().enumerate() {
        assert_eq!(slider.v[0], BUTTON_BRIGHTNESS + index as i32);
        assert_eq!(slider.v[1], SLIDER_X);
        assert_eq!(slider.v[2], SLIDER_Y + SLIDER_Y_SPACING * index as i32);
        assert_eq!(slider.v[3], SLIDER_WIDTH);
        assert_eq!(slider.v[4], SLIDER_HEIGHT);
        assert_eq!(slider.v[5], 1, "all four sliders belong to a list");
    }
}

#[test]
fn the_tail_links_the_eight_gadgets_after_the_options_button() {
    let _serial = serial();
    let record = run(&[KN_ESC]);
    let tails = events(&record, KIND_ADD_TAIL);
    assert_eq!(tails.len(), 7);

    // reset, brightness, color, contrast, tint, dialog, background
    let ids = [BUTTON_RESET, BUTTON_BRIGHTNESS, 2, 3, 4, 0, 6];
    for (index, tail) in tails.iter().enumerate() {
        assert_eq!(tail.v[1], ids[index]);
        assert_eq!(tail.v[7], BUTTON_OPTIONS, "the list is the options button");
    }
    // The options button was centred before the first link.
    assert_eq!(tails[0].v[8], 191);
    assert_eq!(tails[0].v[2], 69, "resetbtn.X = OPTION_X + 17");
    assert_eq!(tails[1].v[2], SLIDER_X);
}

#[test]
fn the_first_draw_forces_all_eight_gadgets() {
    let _serial = serial();
    let record = run(&[KN_ESC]);
    let draws = events(&record, KIND_DRAW_ALL);
    assert_eq!(draws.len(), 1);
    assert_eq!(draws[0].v[0], 1, "the first display pass is forced");

    let visits = events(&record, KIND_DRAW_VISIT);
    assert_eq!(visits.len(), 8);
    let expected = [
        (3, BUTTON_OPTIONS, 191, 141, 60, 12),
        (3, BUTTON_RESET, 69, 141, 80, 12),
        (5, BUTTON_BRIGHTNESS, 157, 69, 70, 5),
        (5, 2, 157, 80, 70, 5),
        (5, 3, 157, 91, 70, 5),
        (5, 4, 157, 102, 70, 5),
        (0, 0, 52, 39, 216, 122),
        (1, BUTTON_OPTIONS, 0, 0, 320, 200),
    ];
    for (index, visit) in visits.iter().enumerate() {
        assert_eq!(
            (visit.v[0], visit.v[1], visit.v[2], visit.v[3], visit.v[4], visit.v[5]),
            expected[index]
        );
        assert_eq!(visit.v[6], 1, "a forced pass redraws every gadget");
    }
}

#[test]
fn the_titles_are_printed_at_the_shipped_positions() {
    let _serial = serial();
    let record = run(&[KN_ESC]);
    let titles = events(&record, KIND_FANCY_TEXT);
    assert_eq!(titles.len(), 4);
    let ids = [TXT_BRIGHTNESS, TXT_COLOR, TXT_CONTRAST, TXT_TINT];
    for (index, title) in titles.iter().enumerate() {
        assert_eq!(title.v[0], ids[index]);
        assert_eq!(title.v[1], SLIDER_X - 8);
        assert_eq!(title.v[2], TEXT_Y + SLIDER_Y_SPACING * index as i32);
        assert_eq!(title.v[3], TBLACK as i32);
        let bright = if index == 0 {
            TPF_BRIGHT_COLOR
        } else {
            TPF_TEXT
        };
        assert_eq!(title.v[4], (TPF_TEXT | TPF_RIGHT | bright) as i32);
    }
}

#[test]
fn the_window_paint_is_recorded_once() {
    let _serial = serial();
    let record = run(&[KN_ESC]);
    let boxes = events(&record, KIND_DIALOG_BOX);
    assert_eq!(boxes.len(), 1);
    assert_eq!(
        (boxes[0].v[0], boxes[0].v[1], boxes[0].v[2], boxes[0].v[3]),
        (OPTION_X, OPTION_Y, OPTION_WIDTH, OPTION_HEIGHT)
    );

    let captions = events(&record, KIND_CAPTION);
    assert_eq!(captions.len(), 1);
    assert_eq!(
        (
            captions[0].v[0],
            captions[0].v[1],
            captions[0].v[2],
            captions[0].v[3]
        ),
        (TXT_VISUAL_CONTROLS, OPTION_X, OPTION_Y, OPTION_WIDTH)
    );

    // One hide/show per display pass and one per partial pass.
    assert_eq!(events(&record, KIND_HIDE_MOUSE).len(), 2);
    assert_eq!(events(&record, KIND_SHOW_MOUSE).len(), 2);
}

#[test]
fn the_sliders_start_at_the_shipped_half_value() {
    let _serial = serial();
    let record = run(&[KN_ESC]);
    let values = events(&record, KIND_SLIDER_VALUE);
    assert_eq!(values.len(), 4);
    for (index, value) in values.iter().enumerate() {
        assert_eq!(value.v[0], BUTTON_BRIGHTNESS + index as i32);
        assert_eq!(value.v[1], 128, "fixed::_1_2 * 256");
        assert_eq!(value.v[2], 1);
    }

    // `Get_Brightness`/`Get_Contrast` are `(x - _1_4) / _1_2` -> 32769;
    // `Get_Saturation`/`Get_Tint` return the stored `_1_2` -> 32768.
    let options = events(&record, KIND_OPTION);
    let gets: Vec<_> = options.iter().filter(|e| e.v[0] < 4).collect();
    assert_eq!(gets.len(), 4);
    let raw = [32769, 32768, 32769, 32768];
    for (get, expected) in gets.into_iter().zip(raw) {
        assert_eq!(get.v[1], expected);
    }
}

#[test]
fn escape_ends_without_changing_the_options() {
    let _serial = serial();
    let record = run(&[KN_ESC]);
    let inputs = events(&record, KIND_INPUT);
    assert_eq!(inputs.len(), 1);
    assert_eq!(inputs[0].v[0], KN_ESC);
    let sets: Vec<_> = events(&record, KIND_OPTION)
        .into_iter()
        .filter(|e| e.v[0] >= 4)
        .collect();
    assert!(sets.is_empty(), "ESC only closes the dialog");
}

#[test]
fn the_options_button_key_ends_like_escape() {
    let _serial = serial();
    let record = run(&[(BUTTON_OPTIONS | KN_BUTTON)]);
    assert_eq!(
        events(&record, KIND_INPUT)[0].v[0],
        BUTTON_OPTIONS | KN_BUTTON
    );
    assert_eq!(events(&record, KIND_OPTION).len(), 4, "only the four reads");
}

#[test]
fn left_bumps_the_brightness_down_to_108() {
    let _serial = serial();
    let record = run(&[KN_LEFT, KN_ESC]);
    let bumps = events(&record, KIND_SLIDER_BUMP);
    assert_eq!(bumps.len(), 1);
    assert_eq!(
        (bumps[0].v[0], bumps[0].v[1], bumps[0].v[2], bumps[0].v[3]),
        (BUTTON_BRIGHTNESS, 1, 1, 108)
    );

    let sets: Vec<_> = events(&record, KIND_OPTION)
        .into_iter()
        .filter(|e| e.v[0] == 4)
        .collect();
    assert_eq!(sets.len(), 1, "the arrow key stores the bumped slider");
    assert_eq!(
        sets[0].v[1], 30208,
        "fixed(_1_4) + fixed(_1_2) * fixed(108,256)"
    );
}

#[test]
fn right_bumps_the_brightness_up_to_148() {
    let _serial = serial();
    let record = run(&[KN_RIGHT, KN_ESC]);
    let bumps = events(&record, KIND_SLIDER_BUMP);
    assert_eq!(bumps.len(), 1);
    assert_eq!(bumps[0].v[3], 148);
    let sets: Vec<_> = events(&record, KIND_OPTION)
        .into_iter()
        .filter(|e| e.v[0] == 4)
        .collect();
    assert_eq!(sets[0].v[1], 35328);
}

#[test]
fn down_moves_the_selection_and_repaints_the_partial_pass() {
    let _serial = serial();
    let record = run(&[KN_DOWN, KN_ESC]);
    assert_eq!(events(&record, KIND_DRAW_ALL).len(), 2);
    assert_eq!(events(&record, KIND_FANCY_TEXT).len(), 8);
    // The second pass's first title is no longer the bright one.
    let titles = events(&record, KIND_FANCY_TEXT);
    assert_eq!(
        titles[0].v[4],
        (TPF_TEXT | TPF_RIGHT | TPF_BRIGHT_COLOR) as i32
    );
    assert_eq!(titles[4].v[4], (TPF_TEXT | TPF_RIGHT | TPF_TEXT) as i32);
}

#[test]
fn up_wraps_to_the_reset_button_and_toggles_it() {
    let _serial = serial();
    let record = run(&[KN_UP, KN_ESC]);
    let toggles = events(&record, KIND_TOGGLE);
    assert_eq!(toggles.len(), 1);
    assert_eq!((toggles[0].v[0], toggles[0].v[1]), (BUTTON_RESET, 1));
}

#[test]
fn the_reset_button_restores_the_half_values() {
    let _serial = serial();
    let record = run(&[KN_DOWN, KN_DOWN, (BUTTON_RESET | KN_BUTTON), KN_ESC]);
    // KN_DOWN moves the selection but does not touch the slider values.
    let values = events(&record, KIND_SLIDER_VALUE);
    assert_eq!(values.len(), 8);
    for value in &values[4..] {
        assert_eq!((value.v[1], value.v[2]), (128, 0), "already at _1_2");
    }
    let sets: Vec<_> = events(&record, KIND_OPTION)
        .into_iter()
        .filter(|e| e.v[0] >= 4)
        .collect();
    assert_eq!(sets.len(), 4, "reset stores all four settings");
    for set in sets {
        assert_eq!(set.v[1], 32768, "fixed::_1_2 raw bits");
    }
}

#[test]
fn the_main_loop_path_replaces_the_callback() {
    let _serial = serial();
    let record = run_as(&[KN_ESC], GAME_INTERNET);
    assert_eq!(events(&record, KIND_CALL_BACK).len(), 0);
    assert_eq!(events(&record, KIND_MAIN_LOOP).len(), 1);
}

#[test]
fn an_unhandled_key_continues_the_loop() {
    let _serial = serial();
    let record = run(&[0x1234, KN_ESC]);
    let inputs = events(&record, KIND_INPUT);
    assert_eq!(inputs.len(), 2);
    assert_eq!(inputs[0].v[0], 0x1234);
    assert_eq!(inputs[1].v[0], KN_ESC);
    assert_eq!(events(&record, KIND_CALL_BACK).len(), 2);
}

#[test]
fn return_on_the_options_button_ends_the_dialog() {
    let _serial = serial();
    let mut keys = vec![KN_DOWN; 4];
    keys.push(KN_RIGHT);
    keys.push(KN_RETURN);
    let record = run(&keys);
    // Four downs reach the reset button (curbutton 4), right moves to the
    // options button (5), and return selects it and ends the dialog.
    assert_eq!(events(&record, KIND_INPUT).len(), 6);
    assert_eq!(events(&record, KIND_OPTION).len(), 4);
}
