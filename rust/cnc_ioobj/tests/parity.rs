//! Parity pins for the IOOBJ pointer coding (`REDALERT/IOOBJ.CPP`),
//! read off the shipped source. The C++ differential harness
//! (`cpp/harness/ioobj_diff.cpp`) runs the same linked structures on
//! both sides and compares snapshots after Code and after Decode.

use cnc_ioobj::*;
use std::ffi::c_void;

fn snap(kind: u32, ptr: *mut c_void) -> Vec<i64> {
    let mut buf = [0i64; 80];
    let n = unsafe { cnc_ioobj_snapshot(kind, ptr, buf.as_mut_ptr(), buf.len() as i32) };
    buf[..n as usize].to_vec()
}

fn new(kind: u32, id: i32) -> *mut c_void {
    unsafe { cnc_ioobj_new(kind, id) }
}

#[test]
fn object_next_codes_and_restores() {
    let a = new(KIND_OBJECT, 10);
    let b = new(KIND_OBJECT, 11);
    unsafe { cnc_ioobj_set_next(a, b) };
    assert_eq!(snap(KIND_OBJECT, a), vec![10, 11]);
    unsafe { cnc_ioobj_code(KIND_OBJECT, a) };
    assert_eq!(snap(KIND_OBJECT, a), vec![10, 0x0B]); // coded: raw id
    unsafe { cnc_ioobj_decode(KIND_OBJECT, a) };
    assert_eq!(snap(KIND_OBJECT, a), vec![10, 11]);

    let lone = new(KIND_OBJECT, 12);
    unsafe {
        cnc_ioobj_code(KIND_OBJECT, lone);
        cnc_ioobj_decode(KIND_OBJECT, lone);
    }
    assert_eq!(snap(KIND_OBJECT, lone), vec![12, 0]);
}

#[test]
fn foot_member_active_inactive_none() {
    let f = new(KIND_FOOT, 20);
    let m = new(KIND_FOOT, 21);
    unsafe {
        cnc_ioobj_set_foot_member(f, m);
        cnc_ioobj_set_foot_active(m, 1);
        cnc_ioobj_code(KIND_FOOT, f);
    }
    // Member coded to its target id; Techno chain coded too (nulls stay).
    assert_eq!(snap(KIND_FOOT, f)[4], 21);
    unsafe { cnc_ioobj_decode(KIND_FOOT, f) };
    assert_eq!(snap(KIND_FOOT, f)[4], 21);

    // Inactive member codes to TARGET_NONE and decode leaves it null.
    unsafe { cnc_ioobj_set_foot_active(m, 0) };
    unsafe { cnc_ioobj_code(KIND_FOOT, f) };
    assert_eq!(snap(KIND_FOOT, f)[4], 0);
    unsafe { cnc_ioobj_decode(KIND_FOOT, f) };
    assert_eq!(snap(KIND_FOOT, f)[4], 0);

    // Null member likewise.
    let g = new(KIND_FOOT, 22);
    unsafe {
        cnc_ioobj_code(KIND_FOOT, g);
        cnc_ioobj_decode(KIND_FOOT, g);
    }
    assert_eq!(snap(KIND_FOOT, g)[4], 0);
}

#[test]
fn techno_cargo_and_radio_chain() {
    let t = new(KIND_TECHNO, 30);
    let hold = new(KIND_FOOT, 31);
    let radio = new(KIND_RADIO, 32);
    let next = new(KIND_OBJECT, 33);
    unsafe {
        cnc_ioobj_set_cargo_hold(t, hold);
        cnc_ioobj_set_radio(t, radio);
        cnc_ioobj_set_next(t, next);
        cnc_ioobj_code(KIND_TECHNO, t);
    }
    assert_eq!(snap(KIND_TECHNO, t), vec![30, 33, 32, 31]);
    unsafe { cnc_ioobj_decode(KIND_TECHNO, t) };
    assert_eq!(snap(KIND_TECHNO, t), vec![30, 33, 32, 31]);
}

#[test]
fn bullet_payback_and_next() {
    let b = new(KIND_BULLET, 40);
    let p = new(KIND_TECHNO, 41);
    let n = new(KIND_OBJECT, 42);
    unsafe {
        cnc_ioobj_set_payback(b, p);
        cnc_ioobj_set_next(b, n);
        cnc_ioobj_code(KIND_BULLET, b);
    }
    assert_eq!(snap(KIND_BULLET, b), vec![40, 42, 41]);
    unsafe { cnc_ioobj_decode(KIND_BULLET, b) };
    assert_eq!(snap(KIND_BULLET, b), vec![40, 42, 41]);
}

#[test]
fn team_and_teamtype() {
    let team = new(KIND_TEAM, 0);
    let f = new(KIND_FOOT, 50);
    unsafe {
        cnc_ioobj_set_team_member(team, f);
        cnc_ioobj_code(KIND_TEAM, team);
    }
    assert_eq!(snap(KIND_TEAM, team), vec![50]);
    unsafe { cnc_ioobj_decode(KIND_TEAM, team) };
    assert_eq!(snap(KIND_TEAM, team), vec![50]);

    let tt = new(KIND_TEAMTYPE, 0);
    let ty1 = unsafe { cnc_ioobj_new_technotype(60) };
    let ty2 = unsafe { cnc_ioobj_new_technotype(61) };
    unsafe {
        cnc_ioobj_set_teamtype_count(tt, 2);
        cnc_ioobj_set_teamtype_member(tt, 0, ty1, 3);
        cnc_ioobj_set_teamtype_member(tt, 1, ty2, 5);
        cnc_ioobj_code(KIND_TEAMTYPE, tt);
    }
    assert_eq!(
        snap(KIND_TEAMTYPE, tt),
        vec![2, 60, 3, 61, 5, 0, 0, 0, 0, 0, 0]
    );
    unsafe { cnc_ioobj_decode(KIND_TEAMTYPE, tt) };
    assert_eq!(
        snap(KIND_TEAMTYPE, tt),
        vec![2, 60, 3, 61, 5, 0, 0, 0, 0, 0, 0]
    );
}

#[test]
fn triggertype_factory_house_score() {
    let trig = new(KIND_TRIGGERTYPE, 0);
    unsafe {
        cnc_ioobj_code(KIND_TRIGGERTYPE, trig);
        cnc_ioobj_decode(KIND_TRIGGERTYPE, trig);
    }
    assert_eq!(snap(KIND_TRIGGERTYPE, trig), vec![1, 1, 1, 1]);

    let house = unsafe { cnc_ioobj_new_house_registered(3) };
    let htype = unsafe { cnc_ioobj_new_housetype(3) };
    unsafe { cnc_ioobj_set_house_class(house, htype) };
    unsafe { cnc_ioobj_set_house_fields(house, 7, 2, 12345) };

    let fac = new(KIND_FACTORY, 0);
    let obj = new(KIND_TECHNO, 70);
    unsafe {
        cnc_ioobj_set_factory_object(fac, obj);
        cnc_ioobj_set_factory_house(fac, house);
        cnc_ioobj_code(KIND_FACTORY, fac);
    }
    // House coded to its type's house index (3), punned as a pointer.
    assert_eq!(snap(KIND_FACTORY, fac), vec![70, 3]);
    unsafe { cnc_ioobj_decode(KIND_FACTORY, fac) };
    assert_eq!(snap(KIND_FACTORY, fac), vec![70, 3]);

    // House decode re-runs Init_Data with its recorded fields.
    unsafe { cnc_ioobj_decode(KIND_HOUSE, house) };
    assert_eq!(snap(KIND_HOUSE, house), vec![7, 2, 12345, 1, 3]);

    let score = new(KIND_SCORE, 0);
    unsafe {
        cnc_ioobj_code(KIND_SCORE, score);
        cnc_ioobj_decode(KIND_SCORE, score);
    }
    assert_eq!(snap(KIND_SCORE, score), vec![1, 1]);
}

#[test]
fn layer_code_decode_and_load_save() {
    let layer = new(KIND_LAYER, 0);
    let a = new(KIND_OBJECT, 80);
    let b = new(KIND_FOOT, 81);
    unsafe {
        cnc_ioobj_layer_add(layer, a);
        cnc_ioobj_layer_add(layer, b);
        cnc_ioobj_code(KIND_LAYER, layer);
    }
    assert_eq!(snap(KIND_LAYER, layer), vec![2, 80, 81]);
    unsafe { cnc_ioobj_decode(KIND_LAYER, layer) };
    assert_eq!(snap(KIND_LAYER, layer), vec![2, 80, 81]);

    // Save writes count + raw pointers; Load reads them back.
    let pipe = unsafe { cnc_ioobj_pipe_new(64) };
    assert_eq!(unsafe { cnc_ioobj_layer_save(layer, pipe) }, 1);
    let mut bytes = [0u8; 64];
    let len = unsafe { cnc_ioobj_pipe_copy(pipe, bytes.as_mut_ptr(), 64) };
    assert_eq!(len, 4 + 2 * 8);

    let layer2 = new(KIND_LAYER, 0);
    let straw = unsafe { cnc_ioobj_straw_new(bytes.as_ptr(), len) };
    assert_eq!(unsafe { cnc_ioobj_layer_load(layer2, straw) }, 1);
    assert_eq!(snap(KIND_LAYER, layer2), vec![2, 80, 81]);

    // Truncated stream fails after Clear().
    let straw = unsafe { cnc_ioobj_straw_new(bytes.as_ptr(), 8) };
    assert_eq!(unsafe { cnc_ioobj_layer_load(layer2, straw) }, 0);
    assert_eq!(snap(KIND_LAYER, layer2), vec![0]);
}
