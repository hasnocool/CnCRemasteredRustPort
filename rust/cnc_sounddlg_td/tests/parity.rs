#![allow(static_mut_refs)]
// read off the shipped function, not guessed
//
// `TIBERIANDAWN/SOUNDDLG.CPP` and `SOUNDDLG.H`, with the closure arithmetic
// read off `GADGET.CPP`, `LINK.CPP`, `CONTROL.CPP`, `TOGGLE.CPP`,
// `TEXTBTN.CPP`, `SHAPEBTN.CPP`, `GAUGE.CPP`, `SLIDER.CPP`, `LIST.CPP`,
// `OPTIONS.CPP` and `THEME.H`. Every pinned value below is shipped: the ids
// 605-612 (`SOUNDDLG.H:86-93`), the factor-scaled geometry `Init` resolves
// (`SOUNDDLG.CPP:48-86`), the slider state transitions (`SLIDER.CPP`), the
// theme formatting (`SOUNDDLG.CPP:242-263`), the tab stops 55/72/90 scaled by
// the same factor (`:265-269`), the four titles and their flags (`:302-319`),
// the input switch (`:332-421`) and the save/cleanup epilogue (`:425-443`).
//
// Every `run` ends its key sequence with a terminating key (or a
// `Main_Loop` that returns non-zero) because the shipped loop only exits on
// `KN_ESC`/`BUTTON_OPTIONS`/a non-zero `Main_Loop`.

use cnc_sounddlg_td::{
    cnc_sounddlg_td_draw_entry, cnc_sounddlg_td_process, cnc_sounddlg_td_push_input,
    cnc_sounddlg_td_record, cnc_sounddlg_td_record_reset, next_input, CNC_Sounddlg_AddTail,
    GraphicViewPortClass, MusicListClass, OptionsClass, ThemeClass, ThemeType_THEME_COUNT,
    ThemeType_THEME_NONE, ALL_SURFACES, FONT_HEIGHT, FONT_Y_SPACING, GAME_TO_PLAY, OPTIONS,
    SEEN_BUFF, SOUND_CONTROLS, THEME,
};
use std::ptr::{addr_of, addr_of_mut};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Drive `Draw_Entry` on a locally built list (the extern entry always uses
/// its own stub-flagged list, so the non-grad branch uses this).
#[allow(non_snake_case)]
fn ListClassDrawEntry(
    list: &mut MusicListClass,
    index: i32,
    x: i32,
    y: i32,
    width: i32,
    selected: i32,
) {
    unsafe { list.draw_entry_public(index, x, y, width, selected) }
}

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn record() -> &'static cnc_sounddlg_td::CNC_Sounddlg_Record {
    unsafe { &*cnc_sounddlg_td_record() }
}

/// Reset + drive one full `Process` run with the scripted key sequence.
/// The caller holds the serial guard.
#[allow(clippy::self_named_constructors)]
#[allow(clippy::too_many_arguments)]
fn run(
    keys: &[i32],
    game_type: i32,
    main_loop_result: i32,
    width: i32,
    height: i32,
    score_volume: i32,
    volume: i32,
    shuffle: i32,
    repeat: i32,
    theme_score: i32,
) -> &'static cnc_sounddlg_td::CNC_Sounddlg_Record {
    unsafe {
        cnc_sounddlg_td_record_reset(
            game_type,
            main_loop_result,
            width,
            height,
            score_volume,
            volume,
            shuffle,
            repeat,
            theme_score,
        );
        for key in keys {
            cnc_sounddlg_td_push_input(*key);
        }
        cnc_sounddlg_td_process();
    }
    record()
}

const KN_ESC: i32 = 0x101B;
const KN_SPACE: i32 = 32;
const KN_BUTTON: i32 = 0x8000;
const BUTTON_STOP: i32 = 605;
const BUTTON_PLAY: i32 = 606;
const BUTTON_SHUFFLE: i32 = 607;
const BUTTON_REPEAT: i32 = 608;
const BUTTON_OPTIONS: i32 = 609;
const SLIDER_MUSIC: i32 = 610;
const SLIDER_SOUND: i32 = 611;
const BUTTON_LISTBOX: i32 = 612;

fn fancy(text: i32) -> cnc_sounddlg_td::CNC_Sounddlg_Fancy {
    let r = record();
    for &entry in r.Fancy.iter().take((r.FancyCalls as usize).min(16)) {
        if entry.text == text {
            return entry;
        }
    }
    panic!("no fancy text {}", text);
}

fn add_tail(nth: usize) -> CNC_Sounddlg_AddTail {
    let r = record();
    assert!(nth < r.AddTailCalls as usize);
    r.AddTail[nth]
}

// ---------------------------------------------------------------------
// The `Init` geometry (SOUNDDLG.CPP:48-86).
// ---------------------------------------------------------------------

#[test]
fn init_factor1_geometry() {
    let _g = serial();
    unsafe {
        cnc_sounddlg_td_record_reset(0, 0, 320, 200, 96, 96, 0, 0, 3);
        let factor = cnc_sounddlg_td::SoundControlsClass::Init(addr_of_mut!(SOUND_CONTROLS));
        assert_eq!(factor, 1);
    }
    let g = unsafe { (&*addr_of!(cnc_sounddlg_td::SOUND_CONTROLS)).geometry() };
    assert_eq!(g[0], 292); // OPTION_WIDTH (SOUNDDLG.H:40)
    assert_eq!(g[1], 146); // OPTION_HEIGHT (:43)
    assert_eq!(g[2], (320 - 292) / 2); // OPTION_X (:45)
    assert_eq!(g[3], (200 - 146) / 2); // OPTION_Y (:46)
    assert_eq!(g[4], 1); // LISTBOX_X (TD SOUNDDLG.H:49)
    assert_eq!(g[5], 54); // LISTBOX_Y
    assert_eq!(g[6], 290); // LISTBOX_W
    assert_eq!(g[7], 73); // LISTBOX_H
    assert_eq!(g[8], 85); // BUTTON_WIDTH (:57)
    assert_eq!(g[9], 292 - (85 + 7)); // BUTTON_X (:58)
    assert_eq!(g[10], 130); // BUTTON_Y
    assert_eq!(g[11], 5); // STOP_X (:61)
    assert_eq!(g[12], 129); // STOP_Y
    assert_eq!(g[13], 23); // PLAY_X (:64)
    assert_eq!(g[14], 129); // PLAY_Y
    assert_eq!(g[15], 25); // ONOFF_WIDTH (:68)
    assert_eq!(g[16], 91); // non-GERMAN SHUFFLE_X (:74)
    assert_eq!(g[17], 130); // SHUFFLE_Y
    assert_eq!(g[18], 166); // non-FRENCH REPEAT_X (:81)
    assert_eq!(g[19], 130); // REPEAT_Y
    assert_eq!(g[20], 147); // MSLIDER_X (:84-87)
    assert_eq!(g[21], 28); // MSLIDER_Y
    assert_eq!(g[22], 108); // MSLIDER_W
    assert_eq!(g[23], 5); // MSLIDER_HEIGHT
    assert_eq!(g[24], 147); // FXSLIDER_X (:88-91)
    assert_eq!(g[25], 40); // FXSLIDER_Y
    assert_eq!(g[26], 108); // FXSLIDER_W
    assert_eq!(g[27], 5); // FXSLIDER_HEIGHT
}

#[test]
fn init_factor2_doubles() {
    let _g = serial();
    unsafe {
        cnc_sounddlg_td_record_reset(0, 0, 640, 400, 96, 96, 0, 0, 3);
        let factor = cnc_sounddlg_td::SoundControlsClass::Init(addr_of_mut!(SOUND_CONTROLS));
        assert_eq!(factor, 2);
    }
    let g = unsafe { (&*addr_of!(cnc_sounddlg_td::SOUND_CONTROLS)).geometry() };
    assert_eq!(g[0], 584); // Option_Width
    assert_eq!(g[1], 292); // Option_Height
    assert_eq!(g[2], (640 - 584) / 2); // Option_X
    assert_eq!(g[3], (400 - 292) / 2); // Option_Y
    assert_eq!(g[22], 216); // MSlider_W
    assert_eq!(g[23], 10); // MSlider_Height
    assert_eq!(g[8], 170); // Button_Width
    assert_eq!(g[9], 584 - (170 + 14)); // Button_X
    assert_eq!(g[10], 260); // Button_Y
}

// ---------------------------------------------------------------------
// The eleven-gadget list (SOUNDDLG.CPP:88-216): construction order, kinds
// and the Add_Tail sequence.
// ---------------------------------------------------------------------

#[test]
fn eleven_gadget_tails_in_shipped_order() {
    let _g = serial();
    let r = run(&[KN_ESC], 0, 0, 320, 200, 96, 96, 0, 0, 3);
    assert_eq!(r.AddTailCalls, 9);
    // `listbox.Add_Tail(*optionsbtn)` first; kinds are the stub's flattened
    // marker fields: 7 list, 6 shape button, 3 text button, 5 slider,
    // 0 plain gadget, 1 control.
    let expect = [
        (7, 0, 609),              // listbox -> optionsbtn
        (6, BUTTON_STOP, 609),    // stopbtn
        (6, BUTTON_PLAY, 609),    // playbtn
        (3, BUTTON_SHUFFLE, 609), // shufflebtn
        (3, BUTTON_REPEAT, 609),  // repeatbtn
        (5, SLIDER_MUSIC, 609),   // music
        (5, SLIDER_SOUND, 609),   // sound
        (0, 0, 609),              // area
        (1, BUTTON_OPTIONS, 609), // ctrl
    ];
    for (nth, want) in expect.iter().enumerate() {
        let t = add_tail(nth);
        assert_eq!((t.this_kind, t.this_id, t.list_id), *want, "tail {}", nth);
    }
    // The Draw_All visit walks the root plus the nine gadgets.
    assert_eq!(r.DrawAllCalls, 1);
    assert_eq!(r.DrawAllVisits[0], 10);
    assert_eq!(r.VisitCalls, 10);
    // The visit geometry at factor 1, in walk order: the root, then the
    // nine tails. Shapes get the fixture extents; the text buttons the
    // measured -1 height 12 (FontHeight 8 + FontYSpacing 2 + 2).
    let v = |i: usize| {
        let e = &r.Visit[i];
        (e.kind, e.id, e.x, e.y, e.w, e.h)
    };
    assert_eq!(v(0), (3, 609, 214, 157, 85, 12)); // returnto at Option+Button
    assert_eq!(v(1), (7, 0, 15, 81, 290, 73)); // listbox at Option+Listbox
    assert_eq!(v(2), (6, BUTTON_STOP, 19, 156, 20, 10)); // stop fixture 20x10
    assert_eq!(v(3), (6, BUTTON_PLAY, 37, 156, 22, 11)); // play fixture 22x11
    assert_eq!(v(4), (3, BUTTON_SHUFFLE, 105, 157, 25, 12));
    assert_eq!(v(5), (3, BUTTON_REPEAT, 180, 157, 25, 12));
    assert_eq!(v(6), (5, SLIDER_MUSIC, 161, 55, 108, 5));
    assert_eq!(v(7), (5, SLIDER_SOUND, 161, 67, 108, 5));
    assert_eq!(v(8), (0, 0, 14, 27, 292, 146)); // area = the dialog rect
    assert_eq!(v(9), (1, 609, 0, 0, 320, 200)); // ctrl = the screen
}

// ---------------------------------------------------------------------
// The slider state arithmetic (SLIDER.CPP): constructor thumb, then
// Set_Thumb_Size(16) and Set_Value(volume).
// ---------------------------------------------------------------------

#[test]
fn slider_seed_transitions() {
    let _g = serial();
    let r = run(&[KN_ESC], 0, 0, 320, 200, 96, 96, 0, 0, 3);
    // Record order: both constructors' Set_Thumb_Size(1) [op 2] run during
    // construction (music first, then sound), then Process seeds music
    // (max 255, thumb 16, value 96) and sound the same way -- 8 records;
    // the GaugeClass constructor's own Set_* do not record.
    assert_eq!(r.SliderCalls, 8);
    let rec = |i: usize| {
        let s = &r.Slider[i];
        (s.id, s.op, s.max, s.thumb, s.thumb_size, s.thumb_start)
    };
    assert_eq!(rec(0), (SLIDER_MUSIC, 2, 255, 1, 4, 0)); // ctor thumb 1: MAX(..,4) floor
    assert_eq!(rec(1), (SLIDER_SOUND, 2, 255, 1, 4, 0));
    assert_eq!(rec(2), (SLIDER_MUSIC, 1, 255, 1, 4, 0)); // Set_Maximum(255)
    assert_eq!(rec(3), (SLIDER_MUSIC, 2, 255, 16, 7, 0)); // (16<<8)/255 -> 7 px
    assert_eq!(rec(4), (SLIDER_MUSIC, 3, 255, 16, 7, 41)); // value 96 -> 41 px
    assert_eq!(rec(5), (SLIDER_SOUND, 1, 255, 1, 4, 0));
    assert_eq!(rec(6), (SLIDER_SOUND, 2, 255, 16, 7, 0));
    assert_eq!(rec(7), (SLIDER_SOUND, 3, 255, 16, 7, 41));
}

// ---------------------------------------------------------------------
// The theme loop (SOUNDDLG.CPP:242-263) over the 37-theme catalogue.
// ---------------------------------------------------------------------

#[test]
fn theme_loop_three_allowed_entries() {
    let _g = serial();
    let r = run(&[KN_ESC], 0, 0, 320, 200, 96, 96, 0, 0, 3);
    // Themes 0, 2 and 3 are allowed in the fixture table.
    assert_eq!(r.AddItemCalls, 3);
    let items: Vec<(i32, i32)> = r
        .AddItem
        .iter()
        .take(3)
        .map(|a| (a.count, a.index))
        .collect();
    assert_eq!(items, vec![(1, 0), (2, 1), (3, 2)]);
    // The current score is theme 3, so selecting it after the add is the
    // shipped `Set_Selected_Index(Count()-1)`.
    assert_eq!(r.SetSelectedCalls, 1);
    assert_eq!((r.SetSelectedIndex[0], r.SetSelectedCount[0]), (2, 3));
    // Tabs: 55, 72, 90 at factor 1 (SOUNDDLG.CPP:265-269).
    assert_eq!(r.SetTabsCalls, 1);
    assert_eq!(r.SetTabs[0], [55, 72, 90]);
}

#[test]
fn tabs_are_initialized_once() {
    // The shipped `static int _tabs[]` initializes on the FIRST `Process`
    // execution (`SOUNDDLG.CPP:265-269`): later runs -- including a factor-2
    // run -- reuse the array the first run wrote. Every other parity test
    // runs `Process` at factor 1 first, so the array always holds 55/72/90
    // by the time this runs; the guard serializes the order.
    let _g = serial();
    let r = run(&[KN_ESC], 0, 0, 640, 400, 96, 96, 0, 0, 3);
    assert_eq!(r.SetTabs[0], [55, 72, 90]);
}

// ---------------------------------------------------------------------
// The redraw pass (SOUNDDLG.CPP:296-324).
// ---------------------------------------------------------------------

#[test]
fn redraw_pass_window_and_titles() {
    let _g = serial();
    let r = run(&[KN_ESC], 0, 0, 320, 200, 96, 96, 0, 0, 3);
    assert_eq!(r.HideMouse, 1);
    assert_eq!(r.ShowMouse, 1);
    assert_eq!(r.LogicPageSets, 1);
    assert_eq!(r.BoxCalls, 1);
    assert_eq!((r.BoxX, r.BoxY, r.BoxW, r.BoxH), (14, 27, 292, 146));
    assert_eq!(r.CaptionCalls, 1);
    assert_eq!(
        (r.CaptionID, r.CaptionX, r.CaptionY, r.CaptionW),
        (60, 14, 27, 292)
    );
    // The four titles: MSlider/FXSlider/Shuffle/Repeat, green on black with
    // TPF_6PT_GRAD|TPF_USE_GRAD_PAL|TPF_NOSHADOW|TPF_RIGHT
    // = 6|0x4000|0x10|0x200 = 16918 (SOUNDDLG.CPP:302-319).
    let flags = 6 | 0x4000 | 0x10 | 0x200;
    let f = |t: i32| {
        let e = fancy(t);
        (e.text, e.x, e.y, e.fore, e.back, e.flag)
    };
    assert_eq!(f(187), (187, 14 + 147 - 5, 27 + 28 - 2, 3, 0, flags));
    assert_eq!(f(188), (188, 14 + 147 - 5, 27 + 40 - 2, 3, 0, flags));
    assert_eq!(f(185), (185, 14 + 91 - 5, 27 + 130 + 1, 3, 0, flags));
    assert_eq!(f(186), (186, 14 + 166 - 5, 27 + 130 + 1, 3, 0, flags));
    // Plus the four TXT_NONE measurements: the list-box line height and the
    // three text buttons' -1 heights (TEXTBTN.CPP:158-166).
    assert_eq!(r.FancyCalls, 8);
}

// ---------------------------------------------------------------------
// The input switch (SOUNDDLG.CPP:332-421).
// ---------------------------------------------------------------------

#[test]
fn escape_ends_the_dialog() {
    let _g = serial();
    let r = run(&[KN_ESC], 0, 0, 320, 200, 96, 96, 0, 0, 3);
    assert_eq!(r.InputCalls, 1);
    assert_eq!(r.InputKeys[0], KN_ESC);
    // No slider/toggle/theme traffic on the escape path.
    assert_eq!(r.ScoreVolCalls, 0);
    assert_eq!(r.SoundVolCalls, 0);
    assert_eq!(r.ThemeQueueCalls, 0);
    // The epilogue still saves and frees the three entries.
    assert_eq!(r.SaveCalls, 1);
    assert_eq!(r.RemoveCalls, 3);
    assert_eq!(r.RemoveCount, [2, 1, 0, 0]);
}

#[test]
fn options_button_id_ends_the_dialog() {
    let _g = serial();
    let r = run(
        &[BUTTON_OPTIONS | KN_BUTTON],
        0,
        0,
        320,
        200,
        96,
        96,
        0,
        0,
        3,
    );
    assert_eq!(r.InputKeys[0], BUTTON_OPTIONS | KN_BUTTON);
    assert_eq!(r.SaveCalls, 1);
}

#[test]
fn music_slider_moves_score_volume() {
    let _g = serial();
    let r = run(
        &[SLIDER_MUSIC | KN_BUTTON, KN_ESC],
        0,
        0,
        320,
        200,
        96,
        96,
        0,
        0,
        3,
    );
    assert_eq!(r.InputKeys[0], SLIDER_MUSIC | KN_BUTTON);
    // `Set_Score_Volume(Get_Value())` records the setter's clamped value.
    assert_eq!(r.ScoreVolCalls, 1);
    assert_eq!(r.ScoreVolValue[0], 96);
    assert_eq!(r.SoundVolCalls, 0);
    assert_eq!(r.InputCalls, 2);
    assert_eq!(r.InputKeys[1], KN_ESC);
}

#[test]
fn sound_slider_moves_volume_with_bleep() {
    let _g = serial();
    let r = run(
        &[SLIDER_SOUND | KN_BUTTON, KN_ESC],
        0,
        0,
        320,
        200,
        96,
        96,
        0,
        0,
        3,
    );
    // The audio layer is the closure's recorder, not the record: the
    // `Set_Sound_Volume(..., true)` feedback bleep is the VOC_BLEEPY3 call
    // (DEFINES.H: VOC_BLEEPY3 118).
    assert_eq!(r.SoundEffectCalls, 1);
    assert_eq!(r.SoundEffectVoc[0], 118);
}

#[test]
fn listbox_press_is_ignored() {
    let _g = serial();
    let r = run(
        &[BUTTON_LISTBOX | KN_BUTTON, KN_ESC],
        0,
        0,
        320,
        200,
        96,
        96,
        0,
        0,
        3,
    );
    assert_eq!(r.InputKeys[0], BUTTON_LISTBOX | KN_BUTTON);
    assert_eq!(r.ThemeQueueCalls, 0);
}

#[test]
fn stop_queues_the_quiet_song() {
    let _g = serial();
    let r = run(
        &[BUTTON_STOP | KN_BUTTON, KN_ESC],
        0,
        0,
        320,
        200,
        96,
        96,
        0,
        0,
        3,
    );
    // TD queues THEME_NONE (-1) on stop (SOUNDDLG.CPP:390-394).
    assert_eq!(r.ThemeQueueCalls, 1);
    assert_eq!(r.ThemeQueueSong[0], ThemeType_THEME_NONE as i32);
    assert_eq!(r.ThemeStopCalls, 0);
}

#[test]
fn play_queues_the_selected_theme() {
    let _g = serial();
    let r = run(&[KN_SPACE, KN_ESC], 0, 0, 320, 200, 96, 96, 0, 0, 3);
    // The selection is theme 3; the shipped cast reads the item's first
    // byte -- the `%c` the format wrote -- and queues theme 3.
    assert_eq!(r.ThemeQueueCalls, 1);
    assert_eq!(r.ThemeQueueSong[0], 3);
}

#[test]
fn shuffle_press_updates_the_label_and_option() {
    let _g = serial();
    let r = run(
        &[BUTTON_SHUFFLE | KN_BUTTON, KN_ESC],
        0,
        0,
        320,
        200,
        96,
        96,
        1,
        1,
        3,
    );
    // The press re-prints the label (`Set_Text`) and stores the current
    // `IsOn` (`Set_Shuffle`); both toggles seed on (shuffle 1 and repeat 1).
    assert_eq!(r.TurnOnCalls, 2);
    assert_eq!(r.TurnOffCalls, 0);
    assert_eq!(r.TurnOnID[0], BUTTON_SHUFFLE);
    assert_eq!(r.TurnOnID[1], BUTTON_REPEAT);
    unsafe {
        assert_eq!((&*addr_of!(OPTIONS)).IsScoreShuffle, 1);
    }
}

#[test]
fn repeat_press_updates_the_label_and_option() {
    let _g = serial();
    let r = run(
        &[BUTTON_REPEAT | KN_BUTTON, KN_ESC],
        0,
        0,
        320,
        200,
        96,
        96,
        1,
        1,
        3,
    );
    assert_eq!(r.TurnOnCalls, 2);
    assert_eq!(r.TurnOnID[1], BUTTON_REPEAT);
    unsafe {
        assert_eq!((&*addr_of!(OPTIONS)).IsScoreRepeat, 1);
    }
}

// ---------------------------------------------------------------------
// The epilogue (SOUNDDLG.CPP:425-443).
// ---------------------------------------------------------------------

#[test]
fn zero_score_volume_stops_the_theme() {
    let _g = serial();
    let r = run(
        &[SLIDER_MUSIC | KN_BUTTON, KN_ESC],
        0,
        0,
        320,
        200,
        0,
        96,
        0,
        0,
        3,
    );
    // ScoreVolume 0 -> the slider seeds 0, `Set_Value(0)` keeps it; the
    // epilogue's `if (!Options.ScoreVolume) Theme.Stop()` fires.
    assert_eq!(r.ScoreVolCalls, 1);
    assert_eq!(r.ScoreVolValue[0], 0);
    assert_eq!(r.ThemeStopCalls, 1);
    assert_eq!(r.SaveCalls, 1);
}

// ---------------------------------------------------------------------
// The multiplayer branch routes through Main_Loop (SOUNDDLG.CPP:283-291).
// ---------------------------------------------------------------------

#[test]
fn main_loop_terminates_a_nonnormal_game() {
    let _g = serial();
    let r = run(&[], 1, 1, 320, 200, 96, 96, 0, 0, 3);
    assert_eq!(r.MainLoopCalls, 1);
    assert_eq!(r.CallBacks, 0);
    assert_eq!(r.BoxCalls, 1);
    assert_eq!(r.SaveCalls, 1);
}

#[test]
fn normal_game_calls_the_callback() {
    let _g = serial();
    let r = run(&[KN_ESC], 0, 0, 320, 200, 96, 96, 0, 0, 3);
    assert_eq!(r.CallBacks, 1);
    assert_eq!(r.MainLoopCalls, 0);
}

// ---------------------------------------------------------------------
// The surface-restore branch (SOUNDDLG.CPP:293-299): the sentinel key sets
// SurfacesRestored and is swallowed by the scripted source.
// ---------------------------------------------------------------------

#[test]
fn surface_restore_forces_a_second_paint() {
    let _g = serial();
    let r = run(&[0x5EED, KN_ESC], 0, 0, 320, 200, 96, 96, 0, 0, 3);
    // The sentinel never reaches `Process`: the source swaps it for 0x1234,
    // the switch's default case ignores it, the next pass repaints and the
    // ESC ends the dialog.
    assert_eq!(r.InputKeys[0], 0x1234);
    assert_eq!(r.InputKeys[1], KN_ESC);
    assert_eq!(r.BoxCalls, 2);
    assert_eq!(r.DrawAllCalls, 2);
    assert_eq!(r.HideMouse, 2);
    assert_eq!(r.ShowMouse, 2);
    unsafe {
        assert_eq!((&*addr_of!(ALL_SURFACES)).SurfacesRestored, 0);
    }
}

// ---------------------------------------------------------------------
// `Draw_Entry` (SOUNDDLG.CPP:427-448): the selected fill, the medium-color
// flag and the two text colors.
// ---------------------------------------------------------------------

fn fnv1a(text: &[u8]) -> i32 {
    let mut hash: u32 = 2166136261;
    for b in text {
        hash ^= *b as u32;
        hash = hash.wrapping_mul(16777619);
    }
    hash as i32
}

#[test]
fn draw_entry_selected_fills_and_brightens() {
    let _g = serial();
    unsafe {
        cnc_sounddlg_td_record_reset(0, 0, 320, 200, 96, 96, 0, 0, 3);
        let mut list: MusicListClass = std::mem::zeroed();
        MusicListClass::construct(&mut list, 0, 10, 20, 290, 73);
        let text = b"\x03Track 1\t1:40\tAlpha\0";
        list.add_item_public(text.as_ptr() as *const _);
        // LineHeight = FontHeight + FontYSpacing - 1 = 9 (LIST.CPP).
        assert_eq!(FONT_HEIGHT, 8);
        assert_eq!(FONT_Y_SPACING, 2);
        cnc_sounddlg_td_draw_entry(0, 10, 20, 290, 1);
        assert_eq!(record().FillRectCalls, 1);
        let f = record().Fill[0];
        // `Fill_Rect(x, y, x + width - 1, y + LineHeight - 1, CC_GREEN_SHADOW)`
        assert_eq!(
            (f.sx, f.sy, f.dx, f.dy, f.color),
            (10, 20, 10 + 290 - 1, 20 + 9 - 1, 140)
        );
        // The text is printed past the leading `%c` byte.
        assert_eq!(record().ClipPrintCalls, 1);
        let c = record().Clip[0];
        assert_eq!(c.hash, fnv1a(b"Track 1\t1:40\tAlpha"));
        // BRIGHT_COLOR (0x2000) joins the 6PT_GRAD|NOSHADOW flags (6|16).
        assert_eq!(c.flag, 6 | 16 | 0x2000);
        assert_eq!((c.x, c.y, c.fore, c.back, c.width), (10, 20, 3, 0, 290));
        cnc_sounddlg_td_draw_entry(0, 10, 20, 290, 0);
        // The unselected 6PT_GRAD path adds TPF_MEDIUM_COLOR (0x1000).
        let c = record().Clip[1];
        assert_eq!(c.flag, 6 | 16 | 0x1000);
        assert_eq!(record().FillRectCalls, 1);
    }
}

#[test]
fn draw_entry_nongrad_uses_blue_white() {
    let _g = serial();
    unsafe {
        cnc_sounddlg_td_record_reset(0, 0, 320, 200, 96, 96, 0, 0, 3);
        // TPF_6PT_GRAD is 6; clearing it takes the shipped else branch.
        let mut plain: MusicListClass = std::mem::zeroed();
        MusicListClass::construct(&mut plain, 0, 10, 20, 290, 73);
        plain.TextFlags = 0;
        let text = b"\x03Track 1\t1:40\tAlpha\0";
        plain.add_item_public(text.as_ptr() as *const _);
        // A non-grad `Draw_Entry` on the locally built list.
        ListClassDrawEntry(&mut plain, 0, 10, 20, 290, 0);
        let c = record().Clip[0];
        // `(selected ? BLUE : WHITE)` -- BLUE 11, WHITE 15 (WWSTD.H).
        assert_eq!(c.fore, 15);
        ListClassDrawEntry(&mut plain, 0, 10, 20, 290, 1);
        let c = record().Clip[1];
        assert_eq!(c.fore, 11);
        assert_eq!(record().FillRectCalls, 0); // the else branch never fills
    }
}

// ---------------------------------------------------------------------
// The statics' shipped defaults and the reset ABI.
// ---------------------------------------------------------------------

#[test]
fn reset_sets_the_closure_state() {
    let _g = serial();
    unsafe {
        cnc_sounddlg_td_record_reset(2, 1, 640, 400, 12, 34, 1, 1, 5);
        assert_eq!(GAME_TO_PLAY, 2);
        let seen: &GraphicViewPortClass = &*addr_of!(SEEN_BUFF);
        assert_eq!((seen.Width, seen.Height), (640, 400));
        let options: &OptionsClass = &*addr_of!(OPTIONS);
        assert_eq!(options.ScoreVolume, 12);
        assert_eq!(options.Volume, 34);
        assert_eq!(options.IsScoreShuffle, 1);
        assert_eq!(options.IsScoreRepeat, 1);
        let theme: &ThemeClass = &*addr_of!(THEME);
        assert_eq!(theme.Score, 5);
        assert_eq!(ThemeType_THEME_COUNT, 37);
    }
}

#[test]
fn input_queue_wraps_at_sixteen() {
    let _g = serial();
    unsafe {
        cnc_sounddlg_td_record_reset(0, 0, 320, 200, 96, 96, 0, 0, 3);
        for i in 0..20 {
            cnc_sounddlg_td_push_input(1000 + i);
        }
        let mut first = -1;
        let mut last = -1;
        for _ in 0..20 {
            let key = next_input();
            if first < 0 {
                first = key;
            }
            last = key;
        }
        // The 16-slot ring: keys 16..19 overwrote slots 0..3, so the first
        // drained key is 1016 and the last is 1019.
        assert_eq!(first, 1016);
        assert_eq!(last, 1019);
        // Drained: the scripted source returns KN_NONE.
        assert_eq!(next_input(), 0);
    }
}
