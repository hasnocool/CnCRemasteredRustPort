// read off the shipped function, not guessed
//
// `REDALERT/MOUSE.CPP` and `MOUSE.H`, with the `MouseControl` table read off
// `MOUSE.CPP:342-386` and the `MouseType` values off `DEFINES.H:2590-2636`.
// `MOUSE_NORMAL`'s small frame is 80 and its hotspot `(0,0)`; the table's
// hotspots are the shipped `WD/2` and `HT/2` (`29/2`, `23/2`). Every test
// resets the process-global statics (`startup`, `MouseShapes`, `Timer`) because
// the shipped ones are shared by every mouse object.

use cnc_mouse::{
    base_record, display_record, mouse_control, mouse_shapes, reset_base_record,
    reset_display_record, set_file_available, set_load_null, set_mix_null, set_ticks,
    test_reset_statics, Mouse, MouseControlEntry, MOUSE_AREA_GUARD, MOUSE_CAN_ATTACK,
    MOUSE_CAN_SELECT, MOUSE_CHRONO_DEST, MOUSE_COUNT, MOUSE_DEPLOY, MOUSE_ENTER, MOUSE_NORMAL,
};

/// The statics are process-global, so every test holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn reset() {
    set_ticks(0);
    test_reset_statics();
    set_file_available(false);
    set_load_null(false);
    set_mix_null(false);
    reset_display_record();
    reset_base_record();
}

fn entry(start: i32, count: i32, rate: i32, small: i32, x: i32, y: i32) -> MouseControlEntry {
    MouseControlEntry {
        StartFrame: start,
        FrameCount: count,
        FrameRate: rate,
        SmallFrame: small,
        X: x,
        Y: y,
    }
}

#[test]
fn the_shipped_constants_and_table_are_pinned() {
    let _serial = serial();
    reset();

    assert_eq!(MOUSE_COUNT, 42);
    assert_eq!(MOUSE_NORMAL, 0);
    assert_eq!(MOUSE_ENTER, 19);
    assert_eq!(MOUSE_DEPLOY, 20);
    assert_eq!(MOUSE_AREA_GUARD, 32);
    assert_eq!(MOUSE_CHRONO_DEST, 41);

    assert_eq!(mouse_control(0), entry(0, 1, 0, 80, 0, 0));
    assert_eq!(mouse_control(19), entry(113, 3, 4, 142, 14, 11));
    assert_eq!(mouse_control(20), entry(59, 9, 4, -1, 14, 11));
    assert_eq!(mouse_control(21), entry(15, 6, 4, -1, 14, 11));
    assert_eq!(mouse_control(32), entry(147, 1, 0, 146, 14, 11));
    assert_eq!(mouse_control(41), entry(105, 8, 2, -1, 14, 11));
}

#[test]
fn the_constructor_starts_at_the_normal_pointer() {
    let _serial = serial();
    reset();

    let mouse = Mouse::new();
    assert_eq!(mouse.get_mouse_shape(), MOUSE_NORMAL);
    assert_eq!(mouse.current_shape(), MOUSE_NORMAL);
    assert_eq!(mouse.normal_shape(), MOUSE_NORMAL);
    assert_eq!(mouse.frame(), 0);
    assert!(!mouse.is_small());
    assert!(
        mouse_shapes().is_null(),
        "nothing loads MOUSE.SHP in the constructor"
    );
}

#[test]
fn the_first_override_always_succeeds_and_arms_the_timer() {
    let _serial = serial();
    reset();

    let mut mouse = Mouse::new();
    assert!(mouse.override_mouse_shape(MOUSE_ENTER, false));

    let record = display_record();
    assert_eq!(record.CursorCalls, 1);
    assert_eq!((record.CursorX[0], record.CursorY[0]), (14, 11));
    assert_eq!(
        record.ExtractShape[0], 113,
        "StartFrame + Frame/4 with Frame 0"
    );
    assert_eq!(record.ExtractNull[0], 1, "the shapes pointer is still null");
    assert_eq!(mouse.current_shape(), MOUSE_ENTER);
    assert_eq!(mouse.frame(), 0);
    assert!(!mouse.is_small());

    // startup is now true and MouseShapes is null, so the shipped guard refuses
    // every later change until the shape file loads.
    assert!(!mouse.override_mouse_shape(MOUSE_ENTER, false));
    assert_eq!(display_record().CursorCalls, 1);
    assert!(!mouse.override_mouse_shape(MOUSE_DEPLOY, true));
    assert_eq!(display_record().CursorCalls, 1);
}

#[test]
fn one_time_prefers_the_current_directory_shapes() {
    let _serial = serial();
    reset();
    set_file_available(true);

    let mut mouse = Mouse::new();
    mouse.one_time();

    assert_eq!(base_record().OneTimeCalls, 1);
    let record = display_record();
    assert_eq!(record.LoadCalls, 1);
    assert_eq!(record.LoadAvailable, 1);
    assert_eq!(&record.LoadName, b"MOUSE.SHP\0\0\0\0\0\0\0");
    assert_eq!(record.MixCalls, 0);
    assert!(!mouse_shapes().is_null());
}

#[test]
fn one_time_falls_back_to_the_mix_file() {
    let _serial = serial();
    reset();
    set_file_available(false);

    let mut mouse = Mouse::new();
    mouse.one_time();

    let record = display_record();
    assert_eq!(record.LoadCalls, 0);
    assert_eq!(record.MixCalls, 1);
    assert_eq!(&record.MixName, b"MOUSE.SHP\0\0\0\0\0\0\0");
    assert_eq!(record.MixNull, 0);
    assert!(
        !mouse_shapes().is_null(),
        "the mix lookup supplied the shapes"
    );
}

#[test]
fn a_failed_load_leaves_the_shapes_null() {
    let _serial = serial();
    reset();
    set_file_available(true);
    set_load_null(true);

    let mut mouse = Mouse::new();
    mouse.one_time();
    assert!(mouse_shapes().is_null(), "Load_Alloc_Data failed");

    reset();
    set_file_available(false);
    set_mix_null(true);
    let mut mouse = Mouse::new();
    mouse.one_time();
    assert!(mouse_shapes().is_null(), "MFCD::Retrieve failed");
}

#[test]
fn the_loaded_shapes_allow_a_real_shape_change() {
    let _serial = serial();
    reset();
    set_file_available(true);

    let mut mouse = Mouse::new();
    mouse.one_time();
    assert!(mouse.override_mouse_shape(MOUSE_ENTER, false));
    assert!(mouse.override_mouse_shape(MOUSE_DEPLOY, false));
}

#[test]
fn after_a_change_the_same_shape_is_refused() {
    let _serial = serial();
    reset();
    set_file_available(true);

    let mut mouse = Mouse::new();
    mouse.one_time();
    assert!(mouse.override_mouse_shape(MOUSE_ENTER, false));
    assert!(!mouse.override_mouse_shape(MOUSE_ENTER, false));
    assert!(mouse.override_mouse_shape(MOUSE_DEPLOY, false));

    let record = display_record();
    assert_eq!(record.CursorCalls, 2);
    assert_eq!(record.ExtractShape[0], 113);
    assert_eq!(record.ExtractShape[1], 59);
    assert_eq!((record.CursorX[1], record.CursorY[1]), (14, 11));
}

#[test]
fn set_default_and_revert_track_the_normal_shape() {
    let _serial = serial();
    reset();
    set_file_available(true);

    let mut mouse = Mouse::new();
    mouse.one_time();
    reset_display_record();

    mouse.set_default_mouse(MOUSE_ENTER, false);
    assert_eq!(mouse.normal_shape(), MOUSE_ENTER);
    assert_eq!(mouse.current_shape(), MOUSE_ENTER);

    assert!(mouse.override_mouse_shape(MOUSE_DEPLOY, false));
    assert_eq!(mouse.current_shape(), MOUSE_DEPLOY);
    assert_eq!(mouse.normal_shape(), MOUSE_ENTER);

    mouse.revert_mouse_shape();
    assert_eq!(
        mouse.current_shape(),
        MOUSE_ENTER,
        "revert uses NormalMouseShape"
    );

    let record = display_record();
    assert_eq!(record.CursorCalls, 3);
    assert_eq!(record.ExtractShape[0], 113);
    assert_eq!(record.ExtractShape[1], 59);
    assert_eq!(record.ExtractShape[2], 113);
}

#[test]
fn override_forces_small_off_when_the_entry_has_no_small_frame() {
    let _serial = serial();
    reset();

    let mut mouse = Mouse::new();
    assert!(mouse.override_mouse_shape(MOUSE_DEPLOY, true));
    assert!(!mouse.is_small(), "MOUSE_DEPLOY has SmallFrame -1");
    assert_eq!(
        display_record().ExtractShape[0],
        59,
        "the start frame, not a small one"
    );
}

#[test]
fn mouse_small_picks_the_small_frame_or_the_normal_fallback() {
    let _serial = serial();
    reset();
    set_file_available(true);

    let mut mouse = Mouse::new();
    mouse.one_time();
    mouse.override_mouse_shape(MOUSE_ENTER, false);
    reset_display_record();

    mouse.mouse_small(true);
    let record = display_record();
    assert_eq!(record.CursorCalls, 1);
    assert_eq!((record.CursorX[0], record.CursorY[0]), (14, 11));
    assert_eq!(record.ExtractShape[0], 142, "SmallFrame + Frame/4");

    mouse.mouse_small(true);
    assert_eq!(display_record().CursorCalls, 1, "the flag already matched");

    mouse.mouse_small(false);
    let record = display_record();
    assert_eq!(record.CursorCalls, 2);
    assert_eq!(record.ExtractShape[1], 113, "StartFrame + Frame/4");

    // MOUSE_NORMAL has the small frame 80 and the (0,0) hotspot.
    reset();
    set_file_available(true);
    let mut normal = Mouse::new();
    normal.one_time();
    normal.override_mouse_shape(MOUSE_NORMAL, false);
    reset_display_record();
    normal.mouse_small(true);
    let record = display_record();
    assert_eq!(record.ExtractShape[0], 80);
    assert_eq!((record.CursorX[0], record.CursorY[0]), (0, 0));
}

#[test]
fn mouse_small_without_a_small_frame_uses_the_normal_entry() {
    let _serial = serial();
    reset();
    set_file_available(true);

    let mut mouse = Mouse::new();
    mouse.one_time();
    mouse.override_mouse_shape(MOUSE_DEPLOY, true);
    assert!(!mouse.is_small());
    reset_display_record();

    mouse.mouse_small(true);
    let record = display_record();
    assert_eq!(record.CursorCalls, 1);
    assert_eq!(record.ExtractShape[0], 0, "MOUSE_NORMAL's start frame");
    assert_eq!(
        (record.CursorX[0], record.CursorY[0]),
        (0, 0),
        "MOUSE_NORMAL's hotspot"
    );
    assert!(mouse.is_small());
}

#[test]
fn ai_advances_the_frame_by_start_frame_plus_frame() {
    let _serial = serial();
    reset();
    set_file_available(true);

    let mut mouse = Mouse::new();
    mouse.one_time();
    assert!(mouse.override_mouse_shape(MOUSE_CAN_ATTACK, false));
    reset_display_record();
    reset_base_record();

    // MOUSE_CAN_ATTACK is rate 4: the countdown expires after four ticks.
    let frames = [1, 2, 3, 4, 5, 6];
    let shapes = [22, 23, 24, 25, 26, 27];
    for (step, (frame, shape)) in frames.iter().zip(shapes.iter()).enumerate() {
        set_ticks((step as i64 + 1) * 4);
        assert_eq!(mouse.ai(0x42, 5, 6), 0x42, "AI forwards the key unchanged");
        assert_eq!(mouse.frame(), *frame);
        let record = display_record();
        assert_eq!(
            record.ExtractShape[step], *shape,
            "StartFrame + Frame, not Frame/4"
        );
        assert_eq!((record.CursorX[step], record.CursorY[step]), (14, 11));
    }

    let base = base_record();
    assert_eq!(base.AICalls, 6);
    for i in 0..6 {
        assert_eq!(base.AIInput[i], 0x42);
        assert_eq!((base.AIX[i], base.AIY[i]), (5, 6));
    }
}

#[test]
fn ai_skips_the_pointer_when_small_has_no_small_frame() {
    let _serial = serial();
    reset();

    let mut mouse = Mouse::new();
    mouse.override_mouse_shape(MOUSE_DEPLOY, false);
    mouse.mouse_small(true);
    reset_display_record();
    reset_base_record();

    set_ticks(4);
    assert_eq!(mouse.ai(1, 2, 3), 1);
    assert_eq!(mouse.frame(), 1, "the frame still advances");
    let record = display_record();
    assert_eq!(
        record.ExtractCalls, 0,
        "no small frame, so no shape was fetched"
    );
    assert_eq!(record.CursorCalls, 0);
    assert_eq!(base_record().AICalls, 1);
}

#[test]
fn ai_does_nothing_while_the_frame_rate_is_zero() {
    let _serial = serial();
    reset();

    let mut mouse = Mouse::new();
    mouse.override_mouse_shape(MOUSE_NORMAL, false);
    reset_display_record();
    reset_base_record();

    set_ticks(100);
    assert_eq!(mouse.ai(7, 8, 9), 7);
    assert_eq!(mouse.frame(), 0, "MOUSE_NORMAL's FrameRate is 0");
    assert_eq!(display_record().ExtractCalls, 0);
    assert_eq!(base_record().AICalls, 1);
}

#[test]
fn ai_wraps_the_frame_by_the_entry_frame_count() {
    let _serial = serial();
    reset();
    set_file_available(true);

    let mut mouse = Mouse::new();
    mouse.one_time();
    assert!(mouse.override_mouse_shape(MOUSE_CAN_SELECT, false));
    reset_display_record();

    // MOUSE_CAN_SELECT is start 15, six frames at rate 4, no small frame. The
    // sixth step advances Frame to 6 and modulo-wraps it back to 0.
    for step in 1..=5_i32 {
        set_ticks(i64::from(step) * 4);
        mouse.ai(0, 0, 0);
        assert_eq!(mouse.frame(), step);
        assert_eq!(
            display_record().ExtractShape[(step - 1) as usize],
            15 + step
        );
    }
    set_ticks(24);
    mouse.ai(0, 0, 0);
    assert_eq!(mouse.frame(), 0, "Frame 6 wraps back to 0 at FrameCount 6");
    assert_eq!(display_record().ExtractShape[5], 15, "the wrapped frame");

    // The timer was re-armed at tick 24, so tick 28 advances to frame 1.
    set_ticks(28);
    mouse.ai(0, 0, 0);
    assert_eq!(mouse.frame(), 1);
    assert_eq!(display_record().ExtractShape[6], 16);
}

#[test]
fn init_clear_resets_the_small_flag_and_the_normal_shape() {
    let _serial = serial();
    reset();
    set_file_available(true);

    let mut mouse = Mouse::new();
    mouse.one_time();
    mouse.override_mouse_shape(MOUSE_ENTER, false);
    mouse.mouse_small(true);
    assert!(mouse.is_small());
    mouse.set_default_mouse(MOUSE_DEPLOY, false);
    assert_eq!(mouse.normal_shape(), MOUSE_DEPLOY);

    reset_base_record();
    mouse.init_clear();

    assert_eq!(base_record().InitClearCalls, 1);
    assert!(!mouse.is_small());
    assert_eq!(mouse.normal_shape(), MOUSE_NORMAL);
}
