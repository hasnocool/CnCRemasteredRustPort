// read off the shipped functions, not guessed
//
// `TIBERIANDAWN/ENDING.CPP:38-95` (`GDI_Ending`) and `:111-256`
// (`Nod_Ending`). The movie names, the selection rectangle at doubled
// coordinates, the `NODEND%d` filename and the `TIMER_SECOND*3` delay are the
// shipped constants; the closure recorders stand in for the screen, the sound
// card and the keyboard.

use cnc_ending_td::{
    gdi_ending, nod_ending, record, reset_record, script, EventRecord, ENDING_DELAY,
    FADE_PALETTE_MEDIUM, KN_LMOUSE, KN_RLSE_BIT,
};

/// The recorders and the scripted world are process-global (the differential
/// needs that), so every test that runs an ending holds this for its body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn text(record: &EventRecord, i: usize) -> &str {
    let bytes = &record.Text[i];
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    std::str::from_utf8(&bytes[..end]).unwrap_or("")
}

fn events(record: &EventRecord, op: i32) -> Vec<usize> {
    (0..record.Calls as usize)
        .filter(|&i| record.Op[i] == op)
        .collect()
}

fn movies(record: &EventRecord) -> Vec<&str> {
    events(record, 0)
        .into_iter()
        .map(|i| text(record, i))
        .collect()
}

fn add_script(trailer: i32, clock: i32, mouse_x: i32, mouse_y: i32) {
    script(0, trailer, clock, 1, 0, 1, KN_LMOUSE, mouse_x, mouse_y);
}

#[test]
fn the_shipped_constants_are_the_closure_values() {
    assert_eq!(KN_LMOUSE, 0x1001, "VK_LBUTTON | WWKEY_VK_BIT");
    assert_eq!(KN_RLSE_BIT, 0x800, "WWKEY_RLS_BIT");
    assert_eq!(ENDING_DELAY, 180, "TIMER_SECOND*3");
    assert_eq!(FADE_PALETTE_MEDIUM, 15, "TIMER_SECOND/4");
}

#[test]
fn gdi_ending_plays_the_gdi_movies_in_order() {
    let _serial = serial();
    script(0, 0, 2, 1, 0, 1, KN_LMOUSE, 200, 250);
    reset_record();
    gdi_ending();

    let record = record();
    assert_eq!(movies(&record), vec!["GDIFINA", "GDIEND1", "CC2TEASE"]);
    assert_eq!(events(&record, 1).len(), 1, "Score.Presentation");

    let sets = events(&record, 7);
    assert_eq!(sets.len(), 1, "the trailer path is skipped");
    for i in sets {
        assert_eq!(record.A[i][0], ENDING_DELAY, "count.Set(TIMER_SECOND*3)");
        assert_eq!(record.A[i][1], 1, "Set starts the timer");
    }

    let loads = events(&record, 4);
    assert_eq!(loads.len(), 1, "ATTRACT2.CPS");
    assert_eq!(text(&record, loads[0]), "ATTRACT2.CPS");
    assert_eq!(record.A[loads[0]][0], 4, "the four-argument form");
    assert_eq!(record.A[loads[0]][1], 4, "SysMemPage uncompresses");
    assert_eq!(record.A[loads[0]][2], 4, "SysMemPage is the destination");
    assert_eq!(record.A[loads[0]][3], 1, "Palette is the reserved data");

    let scales = events(&record, 5);
    assert_eq!(scales.len(), 1);
    assert_eq!(
        &record.A[scales[0]][2..10],
        &[0, 0, 0, 0, 320, 199, 640, 398],
        "SysMemPage.Scale(SeenBuff, 0,0,0,0, 320,199, 640,398)"
    );

    let fades = events(&record, 3);
    assert_eq!(fades.len(), 3);
    for &i in &fades {
        assert_eq!(record.A[i][1], FADE_PALETTE_MEDIUM as i64);
        assert_eq!(record.A[i][2], 1, "Call_Back is the callback");
    }
    let fade_which: Vec<i64> = fades.iter().map(|&i| record.A[i][0]).collect();
    assert_eq!(fade_which, vec![0, 1, 0], "Black, Palette, Black");
}

#[test]
fn gdi_ending_honours_temple_ioned_and_the_trailer_probe() {
    let _serial = serial();
    script(1, 1, 2, 1, 0, 1, KN_LMOUSE, 200, 250);
    reset_record();
    gdi_ending();

    let record = record();
    assert_eq!(
        movies(&record),
        vec!["GDIFINB", "GDIEND2", "TRAILER", "CC2TEASE"]
    );
    assert_eq!(events(&record, 4).len(), 2, "the trailer path also loads");
    assert_eq!(events(&record, 5).len(), 2);
    assert_eq!(events(&record, 3).len(), 6);
    assert_eq!(events(&record, 7).len(), 2, "both paths wait three seconds");

    let probes = events(&record, 2);
    assert_eq!(probes.len(), 1, "one TRAILER.VQA probe");
    assert_eq!(text(&record, probes[0]), "TRAILER.VQA");
    assert_eq!(record.A[probes[0]][0], 1);
}

#[test]
fn nod_ending_selects_the_fourth_target_and_plays_node4() {
    let _serial = serial();
    add_script(0, 2, 400, 250);
    reset_record();
    nod_ending();

    let record = record();
    assert_eq!(movies(&record), vec!["NODFINAL", "NODEND4", "CC2TEASE"]);

    let prints = events(&record, 30);
    assert_eq!(prints.len(), 1);
    assert_eq!(
        text(&record, prints[0]),
        "Select a target",
        "TXT_SEL_TARGET 675"
    );
    assert_eq!(record.A[prints[0]][0], 0, "xpos 0");
    assert_eq!(record.A[prints[0]][1], 180, "ypos 180");
    assert_eq!(
        record.A[prints[0]][2], 0x2C_ED_ED_00,
        "_tanpal first four bytes"
    );

    let samples = events(&record, 28);
    assert_eq!(samples.len(), 2, "KANEFINL and LOOPIE6M");
    assert_eq!(record.A[samples[0]][0], 1);
    assert_eq!(record.A[samples[1]][0], 2);
    for i in samples {
        assert_eq!(record.A[i][1], 255);
        assert_eq!(record.A[i][2], 128);
    }

    let frees = events(&record, 34);
    assert_eq!(frees.len(), 2);
    assert_eq!(record.A[frees[0]][0], 1);
    assert_eq!(record.A[frees[1]][0], 2);

    assert_eq!(
        record.A[events(&record, 11)[0]][0],
        0,
        "Set_Font(ScoreFontPtr)"
    );
    assert_eq!(
        cnc_ending_td::font_x_spacing(),
        2,
        "the saved spacing is restored"
    );
}

#[test]
fn the_selection_rectangle_matches_the_shipped_split() {
    let cases = [
        (100, 100, "NODEND2"),
        (100, 250, "NODEND3"),
        (400, 250, "NODEND4"),
        (400, 100, "NODEND1"),
    ];
    let _serial = serial();
    for (x, y, expected) in cases {
        add_script(0, 1, x, y);
        reset_record();
        nod_ending();
        let record = record();
        let names = movies(&record);
        assert!(
            names.contains(&expected),
            "mouse ({x}, {y}) should pick {expected}, got {names:?}"
        );
    }
}

#[test]
fn nod_ending_takes_the_trailer_path() {
    let _serial = serial();
    add_script(1, 1, 400, 250);
    reset_record();
    nod_ending();

    let record = record();
    assert_eq!(
        movies(&record),
        vec!["NODFINAL", "NODEND4", "TRAILER", "CC2TEASE"]
    );
    assert_eq!(events(&record, 4).len(), 3, "SATSEL, ATTRACT2 twice");
    assert_eq!(events(&record, 7).len(), 2);
    assert_eq!(record.A[events(&record, 7)[0]][0], ENDING_DELAY);
    assert_eq!(record.A[events(&record, 7)[1]][0], ENDING_DELAY);
}

#[test]
fn the_three_second_loop_calls_back_once_per_tick() {
    let _serial = serial();
    script(0, 0, 3, 1, 0, 1, KN_LMOUSE, 200, 250);
    reset_record();
    gdi_ending();

    let record = record();
    let times = events(&record, 8);
    let calls = events(&record, 9);
    assert_eq!(times.len(), 4, "three ticks plus the zero");
    assert_eq!(calls.len(), 3, "one Call_Back per nonzero tick");
    let values: Vec<i64> = times.iter().map(|&i| record.A[i][0]).collect();
    assert_eq!(values, vec![3, 2, 1, 0]);
}

#[test]
fn preserve_vqa_is_set_for_the_node_end_movie() {
    let _serial = serial();
    add_script(0, 1, 200, 250);
    reset_record();
    nod_ending();
    assert_eq!(cnc_ending_td::preserve_vqa(), 1, "PreserveVQAScreen = 1");
}
