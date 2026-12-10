// read off the shipped function, not guessed
//
// `REDALERT/DIAL8.CPP` / `DIAL8.H`, with the base constructor read off
// `CONTROL.CPP:71-76` + `GADGET.CPP:109-117`, the action off
// `CONTROL.CPP:122-142` + `GADGET.CPP:391-403`, and the redraw gate off
// `GADGET.CPP:435-443`. The painted arguments are pinned to the shipped
// `FaceX/FaceY`/`FacePoint`/`FaceLine` arithmetic; the display, mouse and
// facing recorders stand in for the screen and the cursor.

use cnc_dial8::{
    draw_record, reset_draw_record, set_desired_facing8, set_logic_page_is_seen_buff, set_mouse,
    set_scheme, Dial8, BOXSTYLE_DOWN, BOXSTYLE_RAISED, KN_BUTTON, LEFTHELD, LEFTPRESS, LEFTRELEASE,
};

/// The recorders are process-global (the differential needs that), so every
/// test that draws or faces holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn fresh(dir: u8) -> Dial8 {
    Dial8::new(5, 100, 50, 40, 20, dir)
}

#[test]
fn the_constructor_is_the_shipped_geometry() {
    let _serial = serial();
    let dial = fresh(0);
    assert_eq!(
        (dial.x(), dial.y(), dial.width(), dial.height()),
        (100, 50, 40, 20)
    );
    assert_eq!(dial.id(), 5);
    assert_eq!(dial.flags(), 7, "LEFTPRESS|LEFTHELD|LEFTRELEASE");
    assert!(dial.is_sticky(), "the dial passes sticky = true");
    assert!(!dial.is_to_repaint());
    assert_eq!((dial.face_x(), dial.face_y()), (120, 60));
}

#[test]
fn the_face_decorations_and_hand_are_the_shipped_offsets() {
    let _serial = serial();
    let dial = fresh(0);
    assert_eq!(
        dial.face_point(0),
        [120, 52],
        "north at 8/10 of the y-radius"
    );
    assert_eq!(dial.face_point(1), [131, 55], "north-east at 7/10 both");
    assert_eq!(
        dial.face_point(2),
        [136, 60],
        "east at 8/10 of the x-radius"
    );
    assert_eq!(
        dial.face_point(6),
        [104, 60],
        "west at -8/10 of the x-radius"
    );
    assert_eq!(dial.face_line(0), [120, 54], "hand north at 6/10");
    assert_eq!(
        dial.face_line(1),
        [128, 56],
        "hand north-east at 7/10 of 6/10"
    );
    assert_eq!(
        dial.face_line(2),
        [132, 60],
        "hand east at 6/10 of the x-radius"
    );
}

#[test]
fn dir_facing_is_the_shipped_three_bit_rotation() {
    let _serial = serial();
    let cases = [
        (0u8, 0i8),
        (15, 0),
        (16, 1),
        (31, 1),
        (32, 1),
        (48, 2),
        (64, 2),
        (96, 3),
        (128, 4),
        (160, 5),
        (192, 6),
        (224, 7),
        (240, 0),
        (255, 0),
    ];
    for (dir, facing) in cases {
        let dial = fresh(dir);
        assert_eq!(dial.facing(), facing, "Dir_Facing({dir})");
        assert_eq!(dial.old_facing(), facing, "OldFacing starts at Facing");
        assert_eq!(dial.direction(), dir);
    }
}

#[test]
fn set_direction_redraws_and_updates_both_facings() {
    let _serial = serial();
    let mut dial = fresh(0);
    dial.set_direction(64);
    assert_eq!(dial.direction(), 64);
    assert_eq!(dial.facing(), 2);
    assert_eq!(dial.old_facing(), 2);
    assert!(dial.is_to_repaint(), "Set_Direction calls Flag_To_Redraw");
}

#[test]
fn a_forced_draw_paints_the_frame_eight_decorations_and_two_lines() {
    let _serial = serial();
    reset_draw_record();
    set_logic_page_is_seen_buff(true);
    set_scheme(9, 15);
    let mut dial = fresh(0);
    assert!(dial.draw_me(true));

    let r = draw_record();
    assert_eq!((r.HideMouse, r.ShowMouse), (1, 1));
    assert_eq!(r.BoxCalls, 9, "one frame and eight decorations");
    assert_eq!(
        (r.BoxX[0], r.BoxY[0], r.BoxW[0], r.BoxH[0]),
        (100, 50, 40, 20)
    );
    assert_eq!(r.BoxStyle[0], BOXSTYLE_DOWN as i32);
    assert_eq!(r.BoxFilled[0], 1);
    for i in 0..8 {
        assert_eq!(r.BoxX[i + 1], dial.face_point(i)[0] - 1);
        assert_eq!(r.BoxY[i + 1], dial.face_point(i)[1] - 1);
        assert_eq!((r.BoxW[i + 1], r.BoxH[i + 1]), (3, 3));
        assert_eq!(r.BoxStyle[i + 1], BOXSTYLE_RAISED as i32);
        assert_eq!(r.BoxFilled[i + 1], 0);
    }
    assert_eq!(r.LineCalls, 2);
    assert_eq!(
        (r.LineX1[0], r.LineY1[0], r.LineX2[0], r.LineY2[0]),
        (121, 61, 121, 55)
    );
    assert_eq!(
        r.LineColor[0], 9,
        "the shadow line takes the scheme's Shadow"
    );
    assert_eq!(
        (r.LineX1[1], r.LineY1[1], r.LineX2[1], r.LineY2[1]),
        (120, 60, 120, 54)
    );
    assert_eq!(
        r.LineColor[1], 15,
        "the hand line takes the scheme's Highlight"
    );
    assert!(!dial.is_to_repaint(), "the forced draw clears the flag");
}

#[test]
fn the_two_line_colours_follow_the_scheme_pointer() {
    let _serial = serial();
    reset_draw_record();
    set_logic_page_is_seen_buff(true);
    let mut dial = fresh(0);

    set_scheme(3, 7);
    assert!(dial.draw_me(true));
    let r = draw_record();
    assert_eq!(r.LineColor[0], 3);
    assert_eq!(r.LineColor[1], 7);

    reset_draw_record();
    set_scheme(200, 1);
    assert!(dial.draw_me(true));
    let r = draw_record();
    assert_eq!(r.LineColor[0], 200);
    assert_eq!(r.LineColor[1], 1);
}

#[test]
fn an_off_page_forced_draw_paints_without_hiding_the_mouse() {
    let _serial = serial();
    reset_draw_record();
    set_logic_page_is_seen_buff(false);
    let mut dial = fresh(0);
    assert!(dial.draw_me(true));
    let r = draw_record();
    assert_eq!((r.HideMouse, r.ShowMouse), (0, 0));
    assert_eq!(r.BoxCalls, 9);
    assert_eq!(r.LineCalls, 2);
}

#[test]
fn an_unforced_unflagged_draw_paints_nothing() {
    let _serial = serial();
    reset_draw_record();
    let mut dial = fresh(0);
    assert!(!dial.draw_me(false));
    let r = draw_record();
    assert_eq!(r.BoxCalls, 0);
    assert_eq!(r.LineCalls, 0);
    assert_eq!((r.HideMouse, r.ShowMouse), (0, 0));
}

#[test]
fn the_repaint_flag_forces_one_draw_and_is_cleared() {
    let _serial = serial();
    reset_draw_record();
    let mut dial = fresh(0);
    dial.set_to_repaint(true);
    assert!(dial.draw_me(false));
    assert!(!dial.is_to_repaint());
    assert_eq!(draw_record().BoxCalls, 9);

    assert!(!dial.draw_me(false), "the flag was consumed");
    assert_eq!(draw_record().BoxCalls, 9);
}

#[test]
fn a_moved_press_takes_the_button_key_and_flags_a_redraw() {
    let _serial = serial();
    Dial8::reset_is_sel();
    let mut dial = fresh(0);
    set_desired_facing8(96);
    set_mouse(7, 9);
    reset_draw_record();
    dial.set_to_repaint(false);

    let mut key = -1;
    assert!(dial.action(LEFTPRESS, &mut key));
    assert_eq!(dial.direction(), 96);
    assert_eq!(dial.facing(), 3);
    assert_eq!(dial.old_facing(), 3);
    assert_eq!(key, KN_BUTTON | 5);
    assert!(dial.is_to_repaint());

    let r = draw_record();
    assert_eq!(r.DesiredCalls, 1);
    assert_eq!(
        (
            r.DesiredX1[0],
            r.DesiredY1[0],
            r.DesiredX2[0],
            r.DesiredY2[0]
        ),
        (120, 60, 7, 9),
        "Desired_Facing8(FaceX, FaceY, Get_Mouse_X(), Get_Mouse_Y())"
    );
}

#[test]
fn an_unmoved_press_kills_the_event() {
    let _serial = serial();
    Dial8::reset_is_sel();
    let mut dial = fresh(0);
    set_desired_facing8(10); // Dir_Facing(10) = 0, the current facing
    reset_draw_record();
    dial.set_to_repaint(false);

    let mut key = -1;
    assert!(dial.action(LEFTPRESS, &mut key));
    assert_eq!(dial.direction(), 10, "Direction is still updated");
    assert_eq!(dial.facing(), 0);
    assert_eq!(key, 0, "KN_NONE");
    assert!(
        !dial.is_to_repaint(),
        "ControlClass::Action(0) sets nothing"
    );
}

#[test]
fn a_held_press_only_tracks_after_a_press_selected_the_dial() {
    let _serial = serial();
    Dial8::reset_is_sel();
    let mut dial = fresh(0);
    set_desired_facing8(32);
    set_mouse(1, 2);
    reset_draw_record();

    let mut key = -1;
    assert!(
        !dial.action(LEFTHELD, &mut key),
        "LEFTHELD without a selection does nothing"
    );
    assert_eq!(dial.direction(), 0);
    assert_eq!(draw_record().DesiredCalls, 0);

    assert!(dial.action(LEFTPRESS, &mut key));
    set_desired_facing8(64);
    assert!(dial.action(LEFTHELD, &mut key));
    assert_eq!(dial.direction(), 64);
    assert_eq!(dial.facing(), 2);
    assert_eq!(key, KN_BUTTON | 5);
}

#[test]
fn a_release_kills_the_event_and_clears_the_selection() {
    let _serial = serial();
    Dial8::reset_is_sel();
    let mut dial = fresh(0);
    let mut key = -1;
    assert!(!dial.action(LEFTRELEASE, &mut key));
    assert_eq!(key, 0, "KN_NONE");
    assert!(!dial.is_to_repaint());
}

#[test]
fn sticky_processing_holds_and_releases_the_dial() {
    let _serial = serial();
    Dial8::reset_stuck();
    Dial8::reset_is_sel();
    let mut dial = fresh(0);
    set_desired_facing8(96);

    let mut key = -1;
    assert!(!dial.is_stuck());
    dial.action(LEFTPRESS, &mut key);
    assert!(dial.is_stuck(), "a sticky press takes the input focus");
    dial.action(LEFTRELEASE, &mut key);
    assert!(!dial.is_stuck(), "the release clears it");
}

#[test]
fn a_peer_is_notified_after_the_key_is_rewritten() {
    let _serial = serial();
    Dial8::reset_is_sel();
    let mut dial = fresh(0);
    let mut peer = Dial8::new(77, 300, 400, 10, 10, 0);
    dial.set_peer(&mut peer as *mut Dial8);
    set_desired_facing8(96);
    reset_draw_record();

    let mut key = -1;
    assert!(dial.action(LEFTPRESS, &mut key));
    assert_eq!(key, KN_BUTTON | 5);
    let r = draw_record();
    assert_eq!(r.PeerCalls, 1);
    assert_eq!(r.PeerFlags[0], LEFTPRESS as i32);
    assert_eq!(
        r.PeerKey[0],
        KN_BUTTON | 5,
        "ControlClass::Action rewrites the key before the peer notification"
    );
    assert_eq!(r.PeerFromID[0], 5);
}

#[test]
fn a_peer_redraw_gate_clears_the_peers_flag_first() {
    let _serial = serial();
    let mut dial = fresh(0);
    let mut peer = Dial8::new(77, 300, 400, 10, 10, 0);
    dial.set_peer(&mut peer as *mut Dial8);
    peer.set_to_repaint(true);
    reset_draw_record();
    set_logic_page_is_seen_buff(false);

    assert!(dial.draw_me(true));
    assert!(
        !peer.is_to_repaint(),
        "ControlClass::Draw_Me asks the peer first"
    );
    assert_eq!(draw_record().BoxCalls, 9);
}
