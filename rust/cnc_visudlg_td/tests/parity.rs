// read off the shipped function, not guessed
//
// `TIBERIANDAWN/VISUDLG.CPP` and `VISUDLG.H`, with the base bodies read off
// `GADGET.CPP`, `LINK.CPP`, `TOGGLE.CPP`, `TEXTBTN.CPP`, `GAUGE.CPP`,
// `SLIDER.CPP` and `OPTIONS.CPP`. The pinned values below are the shipped
// arithmetic, not fixtures: the dialog geometry `Init` resolves, the button
// and slider coordinates `Process` builds, the option store's 0x40/0x80
// conversion, and the bump step of 20 units.

use cnc_visudlg_td::{
    cnc_visudlg_td_init, cnc_visudlg_td_process, cnc_visudlg_td_push_input, cnc_visudlg_td_record,
    cnc_visudlg_td_record_reset, cnc_visudlg_td_set_game_type, cnc_visudlg_td_set_screen,
    VisuDlgEvent, VisuDlgRecord, BUTTON_BRIGHTNESS, BUTTON_COLOR, BUTTON_CONTRAST, BUTTON_OPTIONS,
    BUTTON_RESET, BUTTON_TINT, BUTTON_Y, CC_GREEN, CNC_RESTORE_SURFACES_KEY, KN_BUTTON, KN_DOWN,
    KN_LEFT, KN_RIGHT, KN_UP, OPTION_HEIGHT, OPTION_WIDTH, OPTION_X, OPTION_Y, SLIDER_HEIGHT,
    SLIDER_WIDTH, SLIDER_X, SLIDER_Y, SLIDER_Y_SPACING, TEXT_X, TEXT_Y, TPF_6PT_GRAD,
    TPF_BRIGHT_COLOR, TPF_NOSHADOW, TPF_RIGHT, TPF_USE_GRAD_PAL,
};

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
const KIND_SLIDER_SHAPE: i32 = 15;
const KIND_SLIDER_THUMB: i32 = 16;
const KIND_SLIDER_VALUE: i32 = 17;
const KIND_SLIDER_BUMP: i32 = 18;
const KIND_TEXT_BUTTON: i32 = 19;
const KIND_TOGGLE: i32 = 20;
const KIND_FLAG_TO_REDRAW: i32 = 21;

// The recorder is process-global (the differential needs that), so every test
// that drives the dialog holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn record() -> &'static VisuDlgRecord {
    unsafe { &*cnc_visudlg_td_record() }
}

fn event(kind: i32, nth: usize) -> VisuDlgEvent {
    let record = record();
    let count = (record.EventCount as usize).min(1024);
    let mut seen = 0;
    for index in 0..count {
        if record.Event[index].kind == kind {
            if seen == nth {
                return record.Event[index];
            }
            seen += 1;
        }
    }
    panic!("no event kind {} occurrence {}", kind, nth);
}

fn count_kind(kind: i32) -> usize {
    let record = record();
    let count = (record.EventCount as usize).min(1024);
    (0..count).filter(|&i| record.Event[i].kind == kind).count()
}

fn run(keys: &[i32], game_type: i32, width: i32, height: i32) {
    unsafe {
        cnc_visudlg_td_record_reset();
        cnc_visudlg_td_set_screen(width, height);
        cnc_visudlg_td_set_game_type(game_type);
        for &key in keys {
            cnc_visudlg_td_push_input(key);
        }
        cnc_visudlg_td_process();
    }
}

#[test]
fn the_shipped_constants_are_the_tiberian_dawn_values() {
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
    assert_eq!(BUTTON_BRIGHTNESS, 1);
    assert_eq!(BUTTON_COLOR, 2);
    assert_eq!(BUTTON_CONTRAST, 3);
    assert_eq!(BUTTON_TINT, 4);
    assert_eq!(BUTTON_RESET, 5);
    assert_eq!(BUTTON_OPTIONS, 6);
    assert_eq!(KN_LEFT, 0x1025);
    assert_eq!(KN_UP, 0x1026);
    assert_eq!(KN_RIGHT, 0x1027);
    assert_eq!(KN_DOWN, 0x1028);
    assert_eq!(KN_BUTTON, 0x8000);
    assert_eq!(TPF_6PT_GRAD, 6);
    assert_eq!(TPF_NOSHADOW, 0x10);
    assert_eq!(TPF_RIGHT, 0x200);
    assert_eq!(TPF_BRIGHT_COLOR, 0x2000);
    assert_eq!(TPF_USE_GRAD_PAL, 0x4000);
    assert_eq!(CC_GREEN, 3);
}

#[test]
fn init_resolves_the_shipped_geometry_at_320x200() {
    let _serial = serial();
    let init = unsafe { cnc_visudlg_td_init(320, 200) };
    assert_eq!(init.Factor, 1);
    assert_eq!(init.OptionWidth, 216);
    assert_eq!(init.OptionHeight, 122);
    assert_eq!(init.OptionX, 52);
    assert_eq!(init.OptionY, 39);
    assert_eq!(init.TextX, 80);
    assert_eq!(init.TextY, 69);
    assert_eq!(init.SliderX, 157);
    assert_eq!(init.SliderY, 69);
    assert_eq!(init.SliderWidth, 70);
    assert_eq!(init.SliderHeight, 5);
    assert_eq!(init.SliderYSpacing, 11);
    assert_eq!(init.ButtonX, 115);
    assert_eq!(init.ButtonY, 141);
}

#[test]
fn init_doubles_the_grid_on_a_640x400_display() {
    let _serial = serial();
    let init = unsafe { cnc_visudlg_td_init(640, 400) };
    assert_eq!(init.Factor, 2);
    assert_eq!(init.OptionWidth, 432);
    assert_eq!(init.OptionHeight, 244);
    assert_eq!((init.OptionX, init.OptionY), (104, 78));
    assert_eq!((init.TextX, init.TextY), (160, 138));
    assert_eq!((init.SliderX, init.SliderY), (314, 138));
    assert_eq!((init.SliderWidth, init.SliderHeight), (140, 10));
    assert_eq!(init.SliderYSpacing, 22);
    assert_eq!((init.ButtonX, init.ButtonY), (230, 282));
}

#[test]
fn escape_paints_the_dialog_and_ends() {
    let _serial = serial();
    run(&[0x101B], 0, 320, 200);

    // The first recorded call is `Set_Logic_Page(SeenBuff)`.
    assert_eq!(record().Event[0].kind, KIND_LOGIC_PAGE);
    assert_eq!((record().Event[0].v[0], record().Event[0].v[1]), (320, 200));

    // Both text buttons are measured through the font fixture.
    let options = event(KIND_TEXT_BUTTON, 0);
    assert_eq!(
        (
            options.v[0],
            options.v[1],
            options.v[2],
            options.v[4],
            options.v[5],
            options.v[6]
        ),
        (6, 59, 22, 141, 86, 12)
    );
    let reset = event(KIND_TEXT_BUTTON, 1);
    assert_eq!((reset.v[0], reset.v[1], reset.v[5]), (5, 214, 80));

    // Four sliders at the shipped grid, seeded at 128 with a 20-unit thumb.
    assert_eq!(count_kind(KIND_SLIDER_CREATE), 4);
    let tint = event(KIND_SLIDER_CREATE, 3);
    assert_eq!(
        (tint.v[0], tint.v[1], tint.v[2], tint.v[3], tint.v[4], tint.v[5]),
        (4, 157, 102, 70, 5, 0)
    );
    let seed = event(KIND_SLIDER_VALUE, 0);
    assert_eq!((seed.v[0], seed.v[1], seed.v[2]), (1, 128, 1));
    let thumb = event(KIND_SLIDER_THUMB, 1);
    assert_eq!((thumb.v[0], thumb.v[1], thumb.v[2]), (1, 20, 5));
    let shape = event(KIND_SLIDER_SHAPE, 0);
    assert_eq!(
        (shape.v[0], shape.v[1], shape.v[2], shape.v[3], shape.v[4]),
        (1, 229, 69, 151, 69)
    );

    // The eight-gadget list: reset, four sliders, the dialog, the background.
    assert_eq!(count_kind(KIND_ADD_TAIL), 7);
    let first = event(KIND_ADD_TAIL, 0);
    assert_eq!(
        (first.v[1], first.v[2], first.v[7], first.v[8]),
        (5, 67, 6, 167)
    );
    assert_eq!(count_kind(KIND_DRAW_VISIT), 8);
    let visit = event(KIND_DRAW_VISIT, 0);
    assert_eq!(
        (visit.v[0], visit.v[1], visit.v[2], visit.v[3]),
        (3, 6, 167, 141)
    );
    let slider_visit = event(KIND_DRAW_VISIT, 2);
    assert_eq!((slider_visit.v[0], slider_visit.v[1]), (5, 1));
    let dialog_visit = event(KIND_DRAW_VISIT, 6);
    assert_eq!((dialog_visit.v[2], dialog_visit.v[3]), (52, 39));

    // The four titles, right-justified at SLIDER_X-8, the selected one bright.
    let title = event(KIND_FANCY_TEXT, 0);
    assert_eq!(
        (title.v[0], title.v[1], title.v[2], title.v[3], title.v[4]),
        (72, 149, 69, 3, 0)
    );
    assert_eq!(
        title.v[5],
        (TPF_6PT_GRAD | TPF_RIGHT | TPF_NOSHADOW | TPF_BRIGHT_COLOR) as i32
    );
    let tint_title = event(KIND_FANCY_TEXT, 3);
    assert_eq!(
        (tint_title.v[2], tint_title.v[5]),
        (
            102,
            (TPF_6PT_GRAD | TPF_RIGHT | TPF_NOSHADOW | TPF_USE_GRAD_PAL) as i32
        )
    );

    let box_ = event(KIND_DIALOG_BOX, 0);
    assert_eq!(
        (box_.v[0], box_.v[1], box_.v[2], box_.v[3]),
        (52, 39, 216, 122)
    );
    let caption = event(KIND_CAPTION, 0);
    assert_eq!((caption.v[0], caption.v[3]), (62, 216));

    assert_eq!(count_kind(KIND_CALL_BACK), 1);
    assert_eq!(count_kind(KIND_HIDE_MOUSE), 2);
    assert_eq!(count_kind(KIND_SHOW_MOUSE), 2);
    assert_eq!(count_kind(KIND_OPTION), 4);
    assert_eq!(
        event(KIND_OPTION, 0).v,
        [0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!(event(KIND_OPTION, 2).v[1], 128);
    assert_eq!(event(KIND_INPUT, 0).v[0], 0x101B);
    assert_eq!(count_kind(KIND_CAPTION), 1);
}

#[test]
fn left_and_right_bump_the_brightness_by_the_thumb() {
    let _serial = serial();

    run(&[KN_LEFT, 0x101B], 0, 320, 200);
    let bump = event(KIND_SLIDER_BUMP, 0);
    assert_eq!((bump.v[0], bump.v[1], bump.v[2], bump.v[3]), (1, 1, 1, 108));
    assert_eq!(event(KIND_OPTION, 4).v[1], 118);

    run(&[KN_RIGHT, 0x101B], 0, 320, 200);
    let bump = event(KIND_SLIDER_BUMP, 0);
    assert_eq!((bump.v[1], bump.v[3]), (0, 148));
    assert_eq!(event(KIND_OPTION, 4).v[1], 138);
}

#[test]
fn the_reset_button_restores_every_setting_to_128() {
    let _serial = serial();
    run(
        &[
            KN_LEFT,
            KN_DOWN,
            KN_DOWN,
            KN_DOWN,
            KN_DOWN,
            5 | KN_BUTTON,
            0x101B,
        ],
        0,
        320,
        200,
    );

    // Event 4 is the bump; the reset then writes 128 into all four sliders.
    assert_eq!(event(KIND_SLIDER_VALUE, 4).v[1], 108);
    let values: Vec<i32> = (5..9).map(|i| event(KIND_SLIDER_VALUE, i).v[1]).collect();
    assert_eq!(values, vec![128, 128, 128, 128]);
    assert_eq!(
        event(KIND_SLIDER_VALUE, 5).v[2],
        1,
        "brightness changed back"
    );
    assert_eq!(
        event(KIND_SLIDER_VALUE, 6).v[2],
        0,
        "contrast was already 128"
    );

    // The store writes the four 128 settings.
    let ops: Vec<i32> = (5..9).map(|i| event(KIND_OPTION, i).v[0]).collect();
    assert_eq!(ops, vec![4, 6, 5, 7]);
    for i in 5..9 {
        assert_eq!(event(KIND_OPTION, i).v[1], 128);
    }
}

#[test]
fn each_button_key_stores_the_seeded_slider_value() {
    let _serial = serial();
    for (id, op) in [
        (BUTTON_BRIGHTNESS, 4),
        (BUTTON_COLOR, 5),
        (BUTTON_CONTRAST, 6),
        (BUTTON_TINT, 7),
    ] {
        run(&[id | KN_BUTTON, 0x101B], 0, 320, 200);
        // The four seed reads precede the button's write.
        let writes: Vec<i32> = (0..count_kind(KIND_OPTION))
            .map(|i| event(KIND_OPTION, i).v[0])
            .collect();
        assert_eq!(writes, vec![0, 1, 2, 3, op]);
        assert_eq!(event(KIND_OPTION, 4).v[1], 128);
    }
}

#[test]
fn down_forces_a_second_partial_pass_and_up_wraps_to_reset() {
    let _serial = serial();

    run(&[KN_DOWN, 0x101B], 0, 320, 200);
    assert_eq!(count_kind(KIND_DRAW_ALL), 2);
    assert_eq!(count_kind(KIND_FANCY_TEXT), 8);
    // The second pass highlights the colour title (curbutton 1).
    let second_pass_title = event(KIND_FANCY_TEXT, 5);
    assert_eq!(
        second_pass_title.v[5],
        (TPF_6PT_GRAD | TPF_RIGHT | TPF_NOSHADOW | TPF_BRIGHT_COLOR) as i32
    );

    run(&[KN_UP, 0x101B], 0, 320, 200);
    // Wrapping up from the brightness slider selects the reset button.
    let toggle = event(KIND_TOGGLE, 0);
    assert_eq!((toggle.v[0], toggle.v[1]), (BUTTON_RESET, 1));
    assert_eq!(count_kind(KIND_DRAW_ALL), 2);
}

#[test]
fn a_surface_restore_repaints_the_dialog() {
    let _serial = serial();
    run(&[CNC_RESTORE_SURFACES_KEY, 0x101B], 0, 320, 200);
    assert_eq!(count_kind(KIND_CALL_BACK), 2);
    assert_eq!(count_kind(KIND_DIALOG_BOX), 2);
    assert_eq!(count_kind(KIND_DRAW_ALL), 2);
    assert_eq!(count_kind(KIND_CAPTION), 2);
    assert_eq!(
        event(KIND_INPUT, 0).v[0],
        0x1234,
        "the sentinel is consumed"
    );
    assert_eq!(event(KIND_INPUT, 1).v[0], 0x101B);
}

#[test]
fn a_non_normal_game_uses_main_loop_instead_of_the_callback() {
    let _serial = serial();
    run(&[0x101B], 4, 320, 200);
    assert_eq!(count_kind(KIND_MAIN_LOOP), 1);
    assert_eq!(count_kind(KIND_CALL_BACK), 0);
}

#[test]
fn an_unknown_key_continues_the_loop() {
    let _serial = serial();
    run(&[0x1234, 0x101B], 0, 320, 200);
    assert_eq!(count_kind(KIND_CALL_BACK), 2);
    assert_eq!(count_kind(KIND_INPUT), 2);
    assert_eq!(count_kind(KIND_DRAW_ALL), 1, "no repaint for a bare key");
}

#[test]
fn the_640x400_dialog_builds_the_doubled_grid() {
    let _serial = serial();
    run(&[0x101B], 0, 640, 400);

    let options = event(KIND_TEXT_BUTTON, 0);
    // The text width is not scaled; the grid around it is.
    assert_eq!((options.v[4], options.v[5]), (282, 86));
    let reset = event(KIND_TEXT_BUTTON, 1);
    assert_eq!(reset.v[5], 80);
    let tint = event(KIND_SLIDER_CREATE, 3);
    assert_eq!(
        (tint.v[1], tint.v[2], tint.v[3], tint.v[4]),
        (314, 204, 140, 10)
    );
    let box_ = event(KIND_DIALOG_BOX, 0);
    assert_eq!(
        (box_.v[0], box_.v[1], box_.v[2], box_.v[3]),
        (104, 78, 432, 244)
    );
    // The button x follows the doubled dialog width: 104 + (432-86-30).
    let visit = event(KIND_DRAW_VISIT, 0);
    assert_eq!(visit.v[2], 420);
}

#[test]
fn the_flag_gate_clears_the_repaint_state() {
    let _serial = serial();
    run(&[0x101B], 0, 320, 200);
    // `Draw_All` is forced, so every visit redraws and the recorded repaint
    // flag is already cleared.
    for i in 0..8 {
        let visit = event(KIND_DRAW_VISIT, i);
        assert_eq!(visit.v[6], 1, "visit {}", i);
        assert_eq!(visit.v[7], 0, "visit {}", i);
    }
    assert!(count_kind(KIND_FLAG_TO_REDRAW) > 0);
}
