//! Parity pins for the TD IOOBJ pointer coding
//! (`TIBERIANDAWN/IOOBJ.CPP`), read off the shipped source. The C++
//! differential harness (`cpp/harness/ioobj_td_diff.cpp`) runs the
//! same linked structures on both sides and compares snapshots
//! after Code and after Decode.
//!
//! Snapshot layouts (lib `cnc_ioobj_td_snapshot`):
//! object/mission [Id,Next,Trigger]; radio +Radio; techno
//! +CargoHold,+HouseIdx; foot +Team,+Member,+IsActive; drive/
//! turret/tarcom +Class; unit +TiberiumUnloadRefinery; infantry/
//! aircraft +Class; building techno+[Class,FactoryTag]; bullet
//! [Id,Next,Trigger,Class,Payback]; anim +Object,+VirtualAnim;
//! overlay/smudge/template/terrain object+Class; factory
//! [Object,HouseIdx]; team [Id,Class,HouseIdx,Member]; teamtype
//! [Id,ClassCount,Class0..4]; trigger [Id,Team,House]; house
//! [ClassHouse,ActLike,RemapColor,Credits,InitCalls]; score
//! [StopCalls,StartCalls]; layer [ItemCount,targets...].

use cnc_ioobj_td::*;
use std::ffi::c_void;

/// Tests share the global id/house registries (e.g. RegHouses slots);
/// run them one at a time so a parallel test cannot overwrite another
/// test's registered house between snapshot and decode.
fn serial() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

fn snap(kind: u32, ptr: *mut c_void) -> Vec<i64> {
    let mut buf = [0i64; 80];
    let n = unsafe { cnc_ioobj_td_snapshot(kind, ptr, buf.as_mut_ptr(), buf.len() as i32) };
    buf[..n as usize].to_vec()
}

fn new(kind: u32, id: i32) -> *mut c_void {
    unsafe { cnc_ioobj_td_new(kind, id) }
}

fn setp(kind: u32, ptr: *mut c_void, field: i32, target: *mut c_void) {
    unsafe { cnc_ioobj_td_set_ptr(kind, ptr, field, target) }
}

fn seti(kind: u32, ptr: *mut c_void, field: i32, value: i32) {
    unsafe { cnc_ioobj_td_set_int(kind, ptr, field, value) }
}

fn code(kind: u32, ptr: *mut c_void) {
    unsafe { cnc_ioobj_td_code(kind, ptr) }
}

fn decode(kind: u32, ptr: *mut c_void) {
    unsafe { cnc_ioobj_td_decode(kind, ptr) }
}

fn house_registered(index: i32, class_house: i32) -> *mut c_void {
    let h = unsafe { cnc_ioobj_td_new_house_registered(index) };
    let ht = unsafe { cnc_ioobj_td_new_housetype(class_house) };
    setp(KIND_HOUSE, h, 8, ht);
    h
}

#[test]
fn object_next_trigger_codes_and_restores() {
    let _serial = serial();
    let a = new(KIND_OBJECT, 10);
    let b = new(KIND_OBJECT, 11);
    let t = new(KIND_TRIGGER, 12);
    setp(KIND_OBJECT, a, 1, b); // Next
    setp(KIND_OBJECT, a, 2, t); // Trigger
    assert_eq!(snap(KIND_OBJECT, a), vec![10, 11, 12]);
    code(KIND_OBJECT, a);
    assert_eq!(snap(KIND_OBJECT, a), vec![10, 11, 12]);
    decode(KIND_OBJECT, a);
    assert_eq!(snap(KIND_OBJECT, a), vec![10, 11, 12]);

    let lone = new(KIND_OBJECT, 13);
    code(KIND_OBJECT, lone);
    decode(KIND_OBJECT, lone);
    assert_eq!(snap(KIND_OBJECT, lone), vec![13, 0, 0]);
}

#[test]
fn techno_chain_house_cargo_radio() {
    let _serial = serial();
    let house = house_registered(3, 3);
    let t = new(KIND_TECHNO, 30);
    let hold = new(KIND_INFANTRY, 31);
    let radio = new(KIND_RADIO, 32);
    let next = new(KIND_OBJECT, 33);
    setp(KIND_TECHNO, t, 4, hold); // CargoHold
    setp(KIND_TECHNO, t, 3, radio); // Radio
    setp(KIND_TECHNO, t, 1, next); // Next
    setp(KIND_TECHNO, t, 5, house); // House
    assert_eq!(snap(KIND_TECHNO, t), vec![30, 33, 0, 32, 31, 3]);
    code(KIND_TECHNO, t);
    // House coded to its HousesType value (3) punned as a pointer.
    assert_eq!(snap(KIND_TECHNO, t), vec![30, 33, 0, 32, 31, 3]);
    decode(KIND_TECHNO, t);
    assert_eq!(snap(KIND_TECHNO, t), vec![30, 33, 0, 32, 31, 3]);
}

#[test]
fn foot_team_member() {
    let _serial = serial();
    let f = new(KIND_FOOT, 20);
    let m = new(KIND_INFANTRY, 21);
    let team = new(KIND_TEAM, 22);
    let house = house_registered(1, 1);
    setp(KIND_FOOT, f, 5, house); // House (Techno::Code derefs it)
    setp(KIND_FOOT, f, 7, m); // Member
    setp(KIND_FOOT, f, 6, team); // Team
    seti(KIND_FOOT, m, 16, 1); // IsActive
    let before = snap(KIND_FOOT, f);
    assert_eq!(before, vec![20, 0, 0, 0, 0, 1, 22, 21, 0]);
    code(KIND_FOOT, f);
    assert_eq!(snap(KIND_FOOT, f), before);
    decode(KIND_FOOT, f);
    assert_eq!(snap(KIND_FOOT, f), before);
}

#[test]
fn team_member_decode_kinds() {
    let _serial = serial();
    let team = new(KIND_TEAM, 40);
    let tt = new(KIND_TEAMTYPE, 41);
    let house = house_registered(2, 2);
    setp(KIND_TEAM, team, 8, tt); // Class
    setp(KIND_TEAM, team, 5, house); // House
    for (mkind, mid) in [(KIND_INFANTRY, 50), (KIND_UNIT, 51), (KIND_AIRCRAFT, 52)] {
        let m = new(mkind, mid);
        setp(KIND_TEAM, team, 7, m); // Member
        let before = snap(KIND_TEAM, team);
        assert_eq!(before, vec![40, 41, 2, mid as i64]);
        code(KIND_TEAM, team);
        assert_eq!(snap(KIND_TEAM, team), before);
        decode(KIND_TEAM, team);
        assert_eq!(snap(KIND_TEAM, team), before);
    }
}

#[test]
fn leaf_classes_type_and_bases() {
    let _serial = serial();
    // (kind, typekind, id, type_id) for the Class->Type leaves.
    for (kind, typekind, id, tid) in [
        (KIND_INFANTRY, 5u32, 100, 6),
        (KIND_AIRCRAFT, 1, 101, 7),
        (KIND_ANIM, 2, 102, 8),
        (KIND_OVERLAY, 6, 103, 9),
        (KIND_SMUDGE, 7, 104, 10),
        (KIND_TEMPLATE, 8, 105, 11),
        (KIND_TERRAIN, 9, 106, 12),
        (KIND_DRIVE, 10, 107, 13),
        (KIND_BULLET, 4, 108, 14),
    ] {
        let o = new(kind, id);
        let ty = unsafe { cnc_ioobj_td_new_type(typekind, tid) };
        if matches!(kind, KIND_INFANTRY | KIND_AIRCRAFT | KIND_DRIVE) {
            let house = house_registered(1, 1);
            setp(kind, o, 5, house); // House (Foot/Techno chain derefs it)
        }
        setp(kind, o, 8, ty); // Class
        let before = snap(kind, o);
        code(kind, o);
        assert_eq!(snap(kind, o), before, "kind {kind} coded");
        decode(kind, o);
        assert_eq!(snap(kind, o), before, "kind {kind} decoded");
        let _ = ty;
    }
}

#[test]
fn building_factory_and_unit_refinery() {
    let _serial = serial();
    let fac = new(KIND_FACTORY, 0);
    unsafe { cnc_ioobj_td_factory_pool_set(2, fac) };
    let b = new(KIND_BUILDING, 110);
    let house = house_registered(1, 1);
    setp(KIND_BUILDING, b, 5, house);
    let ty = unsafe { cnc_ioobj_td_new_type(3, 15) };
    setp(KIND_BUILDING, b, 8, ty); // Class
    setp(KIND_BUILDING, b, 9, fac); // Factory
    let before = snap(KIND_BUILDING, b);
    assert_eq!(before[before.len() - 1], 3, "factory tag ID+1");
    code(KIND_BUILDING, b);
    assert_eq!(snap(KIND_BUILDING, b), before);
    decode(KIND_BUILDING, b);
    assert_eq!(snap(KIND_BUILDING, b), before);

    let u = new(KIND_UNIT, 111);
    setp(KIND_UNIT, u, 5, house);
    let uty = unsafe { cnc_ioobj_td_new_type(10, 16) };
    setp(KIND_UNIT, u, 8, uty); // Class (Drive::Code derefs it)
    let b2 = new(KIND_BUILDING, 112);
    setp(KIND_UNIT, u, 13, b2); // TiberiumUnloadRefinery
    let before = snap(KIND_UNIT, u);
    code(KIND_UNIT, u);
    assert_eq!(snap(KIND_UNIT, u), before);
    decode(KIND_UNIT, u);
    assert_eq!(snap(KIND_UNIT, u), before);
}

#[test]
fn teamtype_and_trigger() {
    let _serial = serial();
    let tt = new(KIND_TEAMTYPE, 80);
    let ty1 = unsafe { cnc_ioobj_td_new_type(0, 60) };
    let ty2 = unsafe { cnc_ioobj_td_new_type(0, 61) };
    seti(KIND_TEAMTYPE, tt, 14, 2); // ClassCount
    unsafe {
        cnc_ioobj_td_set_teamtype_class(tt, 0, ty1);
        cnc_ioobj_td_set_teamtype_class(tt, 1, ty2);
    }
    assert_eq!(snap(KIND_TEAMTYPE, tt), vec![80, 2, 60, 61, 0, 0, 0]);
    code(KIND_TEAMTYPE, tt);
    assert_eq!(snap(KIND_TEAMTYPE, tt), vec![80, 2, 60, 61, 0, 0, 0]);
    decode(KIND_TEAMTYPE, tt);
    assert_eq!(snap(KIND_TEAMTYPE, tt), vec![80, 2, 60, 61, 0, 0, 0]);
}

#[test]
fn trigger_team_codes() {
    let _serial = serial();
    let tt = new(KIND_TEAMTYPE, 82);
    let trig = new(KIND_TRIGGER, 83);
    setp(KIND_TRIGGER, trig, 6, tt); // Team
    seti(KIND_TRIGGER, trig, 15, 2); // House
    let before = snap(KIND_TRIGGER, trig);
    assert_eq!(before, vec![83, 82, 2]);
    code(KIND_TRIGGER, trig);
    assert_eq!(snap(KIND_TRIGGER, trig), before);
    decode(KIND_TRIGGER, trig);
    assert_eq!(snap(KIND_TRIGGER, trig), before);
}

#[test]
fn factory_house_score() {
    let _serial = serial();
    let house = house_registered(3, 3);
    seti(KIND_HOUSE, house, 17, 2); // ActLike
    seti(KIND_HOUSE, house, 18, 7); // RemapColor
    seti(KIND_HOUSE, house, 19, 12345); // Credits
    let fac = new(KIND_FACTORY, 0);
    let obj = new(KIND_TECHNO, 70);
    setp(KIND_FACTORY, fac, 11, obj); // Object
    setp(KIND_FACTORY, fac, 5, house); // House
    assert_eq!(snap(KIND_FACTORY, fac), vec![70, 3]);
    code(KIND_FACTORY, fac);
    assert_eq!(snap(KIND_FACTORY, fac), vec![70, 3]);
    decode(KIND_FACTORY, fac);
    assert_eq!(snap(KIND_FACTORY, fac), vec![70, 3]);

    assert_eq!(snap(KIND_HOUSE, house), vec![3, 2, 7, 12345, 0]);
    code(KIND_HOUSE, house);
    assert_eq!(snap(KIND_HOUSE, house), vec![3, 2, 7, 12345, 0]);
    decode(KIND_HOUSE, house);
    assert_eq!(snap(KIND_HOUSE, house), vec![3, 2, 7, 12345, 0]);

    let score = new(KIND_SCORE, 0);
    code(KIND_SCORE, score);
    decode(KIND_SCORE, score);
    assert_eq!(snap(KIND_SCORE, score), vec![0, 0]);
}

#[test]
fn layer_code_decode_and_load_save() {
    let _serial = serial();
    let layer = new(KIND_LAYER, 0);
    let a = new(KIND_OBJECT, 84);
    let b = new(KIND_FOOT, 85);
    unsafe {
        cnc_ioobj_td_layer_add(layer, a);
        cnc_ioobj_td_layer_add(layer, b);
    }
    assert_eq!(snap(KIND_LAYER, layer), vec![2, 84, 85]);
    code(KIND_LAYER, layer);
    assert_eq!(snap(KIND_LAYER, layer), vec![2, 84, 85]);
    decode(KIND_LAYER, layer);
    assert_eq!(snap(KIND_LAYER, layer), vec![2, 84, 85]);

    let file = unsafe { cnc_ioobj_td_file_new_cap(64) };
    assert_eq!(unsafe { cnc_ioobj_td_save(KIND_LAYER, layer, file) }, 1);
    let mut bytes = [0u8; 64];
    let len = unsafe { cnc_ioobj_td_file_copy(file, bytes.as_mut_ptr(), 64) };
    assert_eq!(len, 4 + 2 * 8);

    let layer2 = new(KIND_LAYER, 0);
    let rd = unsafe { cnc_ioobj_td_file_new(bytes.as_ptr(), len) };
    assert_eq!(unsafe { cnc_ioobj_td_load(KIND_LAYER, layer2, rd) }, 1);
    assert_eq!(snap(KIND_LAYER, layer2), vec![2, 84, 85]);

    // Truncated stream fails after Clear().
    let rd2 = unsafe { cnc_ioobj_td_file_new(bytes.as_ptr(), 8) };
    assert_eq!(unsafe { cnc_ioobj_td_load(KIND_LAYER, layer2, rd2) }, 0);
    assert_eq!(snap(KIND_LAYER, layer2), vec![0]);
}

#[test]
fn infantry_load_save_roundtrip() {
    let _serial = serial();
    let inf = new(KIND_INFANTRY, 90);
    let house = house_registered(1, 1);
    setp(KIND_INFANTRY, inf, 5, house);
    let ty = unsafe { cnc_ioobj_td_new_type(5, 6) };
    setp(KIND_INFANTRY, inf, 8, ty);
    seti(KIND_INFANTRY, inf, 0, 90);
    let want = snap(KIND_INFANTRY, inf);
    let file = unsafe { cnc_ioobj_td_file_new_cap(256) };
    assert_eq!(unsafe { cnc_ioobj_td_save(KIND_INFANTRY, inf, file) }, 1);
    let mut bytes = [0u8; 256];
    let len = unsafe { cnc_ioobj_td_file_copy(file, bytes.as_mut_ptr(), 256) };
    assert_eq!(len, 80);
    let inf2 = new(KIND_INFANTRY, 0);
    let rd = unsafe { cnc_ioobj_td_file_new(bytes.as_ptr(), len) };
    assert_eq!(unsafe { cnc_ioobj_td_load(KIND_INFANTRY, inf2, rd) }, 1);
    assert_eq!(snap(KIND_INFANTRY, inf2), want);
}

#[test]
fn trigger_load_registers_house_trigger() {
    let _serial = serial();
    let trig = new(KIND_TRIGGER, 95);
    seti(KIND_TRIGGER, trig, 15, 2); // House = 2
    let file = unsafe { cnc_ioobj_td_file_new_cap(64) };
    assert_eq!(unsafe { cnc_ioobj_td_save(KIND_TRIGGER, trig, file) }, 1);
    let mut bytes = [0u8; 64];
    let len = unsafe { cnc_ioobj_td_file_copy(file, bytes.as_mut_ptr(), 64) };
    assert_eq!(len, 24);
    let trig2 = new(KIND_TRIGGER, 0);
    let rd = unsafe { cnc_ioobj_td_file_new(bytes.as_ptr(), len) };
    assert_eq!(unsafe { cnc_ioobj_td_load(KIND_TRIGGER, trig2, rd) }, 1);
    assert_eq!(unsafe { cnc_ioobj_td_trigger_count(2) }, 1);
    assert_eq!(snap(KIND_TRIGGER, trig2), vec![95, 0, 2]);
}
