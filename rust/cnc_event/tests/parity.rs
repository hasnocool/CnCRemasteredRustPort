//! Parity pins for `EventClass` (`REDALERT/EVENT.CPP` / `EVENT.H`), read
//! off the shipped source. The C++ differential harness
//! (`cpp/harness/event_diff.cpp`) compares the same values against the
//! extraction, including both static tables entry by entry.

use cnc_event::{
    event_length, event_name, set_frame, set_player_id, Event, EventClass_EventType_ALLY,
    EventClass_EventType_ANIMATION, EventClass_EventType_ARCHIVE, EventClass_EventType_GAMESPEED,
    EventClass_EventType_IDLE, EventClass_EventType_LAST_EVENT, EventClass_EventType_MEGAMISSION,
    EventClass_EventType_MEGAMISSION_F, EventClass_EventType_PLACE, EventClass_EventType_PRODUCE,
    EventClass_EventType_REPAIR, EventClass_EventType_SELLCELL, EventClass_EventType_SPECIAL,
    EventClass_EventType_SPECIAL_PLACE,
};

fn composite(exponent: i32, mantissa: i32) -> i32 {
    (exponent << 24) | (mantissa & 0xFF_FFFF)
}

fn serial() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn default_is_empty() {
    let _guard = serial();
    let e = Event::new_empty();
    assert_eq!(e.event_type(), 0); // EMPTY
}

#[test]
fn constructors_stamp_id_type_frame() {
    let _guard = serial();
    set_player_id(7);
    set_frame(12345);
    let e = Event::new_type(EventClass_EventType_IDLE);
    assert_eq!(
        (e.event_type(), e.id(), e.frame()),
        (EventClass_EventType_IDLE, 7, 12345)
    );
    assert_eq!(e.is_executed(), 0);
}

#[test]
fn id_and_frame_bitfields_truncate() {
    let _guard = serial();
    set_player_id(63);
    set_frame(-1);
    let e = Event::new_type(EventClass_EventType_IDLE);
    assert_eq!(e.id(), 31); // 5 bits
    assert_eq!(e.frame(), 0x03FF_FFFF); // 26 bits

    set_player_id(32);
    set_frame(0x0400_0000);
    let e2 = Event::new_type(EventClass_EventType_IDLE);
    assert_eq!((e2.id(), e2.frame()), (0, 0));
}

#[test]
fn general_and_sellcell_payloads() {
    let _guard = serial();
    set_player_id(1);
    set_frame(0);
    let g = Event::new_general(EventClass_EventType_GAMESPEED, -12345);
    assert_eq!(g.general_value(), -12345);

    let s = Event::new_sellcell(EventClass_EventType_SELLCELL, 4660);
    assert_eq!(s.sellcell_cell(), 4660);
}

#[test]
fn target_whom_keeps_composite() {
    let _guard = serial();
    // RTTI_CELL = 9, mantissa 4660.
    let comp = composite(9, 4660);
    let e = Event::new_target(EventClass_EventType_REPAIR, comp);
    assert_eq!(e.target_whom(), comp);
}

#[test]
fn navcom_and_megamission_fields() {
    let _guard = serial();
    let (src, dst) = (composite(28, 42), composite(9, 777));
    let n = Event::new_navcom(EventClass_EventType_ARCHIVE, src, dst);
    assert_eq!(n.navcom(), (src, dst));

    let (tgt, dst2) = (composite(5, 2), composite(9, 3));
    let m = Event::new_megamission(src, 2, tgt, dst2);
    assert_eq!(m.event_type(), EventClass_EventType_MEGAMISSION);
    assert_eq!(m.megamission(), (src, 2, tgt, dst2));

    let f = Event::new_megamission_f(src, 2, tgt, dst2, 2, 40);
    assert_eq!(f.event_type(), EventClass_EventType_MEGAMISSION_F);
    assert_eq!(f.megamission_f(), (src, 2, tgt, dst2, 2, 40));
}

#[test]
fn anim_specific_place_special_payloads() {
    let _guard = serial();
    let a = Event::new_anim(1, 1, 0xDEAD_BEEF, -7);
    assert_eq!(a.event_type(), EventClass_EventType_ANIMATION);
    assert_eq!(a.anim(), (1, 1, 0xDEAD_BEEF, -7));

    let s = Event::new_specific(EventClass_EventType_PRODUCE, 13, 77);
    assert_eq!(s.specific(), (13, 77));

    let p = Event::new_place(EventClass_EventType_PLACE, 5, 999);
    assert_eq!(p.place(), (5, 999));

    let sp = Event::new_special_place(EventClass_EventType_SPECIAL_PLACE, 55, 66);
    assert_eq!(sp.special_place(), (55, 66));
}

#[test]
fn special_flags_round_trip() {
    let _guard = serial();
    let mut padding = [0u8; 128];
    for (i, b) in padding.iter_mut().enumerate() {
        *b = (i as u8).wrapping_mul(3).wrapping_add(1);
    }
    let e = Event::new_special(0x1555, padding);
    assert_eq!(e.event_type(), EventClass_EventType_SPECIAL);
    assert_eq!(e.special_bits(), 0x1555);
    assert_eq!(e.special_padding(), padding);
}

#[test]
fn variable_keeps_pointer_and_size() {
    let _guard = serial();
    let mut payload = [0u8; 64];
    let e = Event::new_variable(
        28, // ADDPLAYER
        payload.as_mut_ptr() as *mut _,
        777,
    );
    let (ptr, size) = e.variable();
    assert_eq!(ptr, payload.as_mut_ptr() as *mut _);
    assert_eq!(size, 777);
}

#[test]
fn static_tables() {
    let _guard = serial();
    assert_eq!(EventClass_EventType_LAST_EVENT, 31);
    // size_of the used union arm (`EVENT.CPP:60-96`); host `long` is 8
    // bytes here, so FRAMEINFO/ADDPLAYER follow the host ABI on both
    // sides and are compared by the harness rather than pinned here.
    assert_eq!(event_length(0), 0); // EMPTY
    assert_eq!(event_length(EventClass_EventType_ALLY as usize), 4); // General.Value
    assert_eq!(event_length(EventClass_EventType_MEGAMISSION as usize), 16);
    assert_eq!(
        event_length(EventClass_EventType_MEGAMISSION_F as usize),
        20
    );
    assert_eq!(event_length(EventClass_EventType_SPECIAL as usize), 132);
    assert_eq!(event_name(0), "EMPTY");
    assert_eq!(event_name(EventClass_EventType_ALLY as usize), "ALLY");
    assert_eq!(
        event_name(EventClass_EventType_SPECIAL_PLACE as usize),
        "SPECIAL_PLACE"
    );
    assert_eq!(event_name(30), "PROCESS_TIME");
}
