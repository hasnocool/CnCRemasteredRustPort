//! Parity tests for `REDALERT/CCINI.CPP` (`CCINIClass`).
//!
//! Every expectation is read off the shipped source:
//!
//!   * `Load`/`Save` and the digest (`:130-247`);
//!   * `Get_Lepton`/`Put_Lepton`: `fixed(value, CELL_LEPTON_W)`, 256 leptons
//!     per cell (`:279-283`, `:293-297`);
//!   * `Get_MPHType`/`Put_MPHType`: `_Scale_To_256`, `(int)value * 100 / 256`
//!     (`:331-335`, `:355-359`);
//!   * `Get_Owners`/`Put_Owners`: the `allies`/`soviet` group words and the
//!     `1 << house` bits (`:375-455`);
//!   * the name conversions and their `<none>`/default fallbacks;
//!   * `Get_Buildings`/`Put_Buildings`: the comma list over `STRUCT_COUNT`
//!     (`:1340-1412`);
//!   * `Get_Unique_ID`: the CRC of the digest (`:1422-1436`).

use std::ffi::CStr;

use cnc_ccini::*;

const S: &CStr = unsafe { CStr::from_bytes_with_nul_unchecked(b"Test\0") };
const DATA: &CStr = unsafe { CStr::from_bytes_with_nul_unchecked(b"Data\0") };

fn entry(name: &'static [u8]) -> &'static CStr {
    unsafe { CStr::from_bytes_with_nul_unchecked(name) }
}

fn save(ini: &CcIni, withdigest: bool) -> String {
    let mut sink = SinkPipe::new();
    ini.save(&mut sink, withdigest);
    let bytes = sink.stored().to_vec();
    String::from_utf8(bytes).unwrap()
}

fn get(ini: &CcIni, kind: i32, entry_name: &CStr, def: i64) -> i64 {
    ini.get_int(kind, S, entry_name, def)
}

fn get_in(ini: &CcIni, section: &CStr, kind: i32, entry_name: &CStr, def: i64) -> i64 {
    ini.get_int(kind, section, entry_name, def)
}

#[test]
fn put_all_types_formats_the_shipped_names() {
    let mut ini = CcIni::new();
    assert!(ini.put_int(KIND_BUILDINGS, S, entry(b"Buildings\0"), 0b10101));
    assert!(ini.put_int(KIND_UNIT, S, entry(b"Unit\0"), 1)); // MTANK
    assert!(ini.put_int(KIND_ANIM, S, entry(b"Anim\0"), 1)); // SMOKE_PUFF
    assert!(ini.put_int(KIND_ARMOR, S, entry(b"Armor\0"), 3)); // STEEL
    assert!(ini.put_int(KIND_BULLET, S, entry(b"Bullet\0"), 2)); // TORPEDO
    assert!(ini.put_int(KIND_HOUSE, S, entry(b"House\0"), 2)); // USSR
    assert!(ini.put_int(KIND_LEPTON, S, entry(b"Lepton\0"), 128));
    assert!(ini.put_int(KIND_MPH, S, entry(b"MPH\0"), 100));
    assert!(ini.put_int(KIND_OVERLAY, S, entry(b"Overlay\0"), 1)); // BRICK_WALL
    assert!(ini.put_int(KIND_SOURCE, S, entry(b"Source\0"), 1)); // EAST
    assert!(ini.put_int(KIND_TERRAIN, S, entry(b"Terrain\0"), 1)); // TREE2
    assert!(ini.put_int(KIND_THEATER, S, entry(b"Theater\0"), 0)); // TEMPERATE
    assert!(ini.put_int(KIND_THEME, S, entry(b"Theme\0"), 0)); // BIGF
    assert!(ini.put_int(KIND_VQ, S, entry(b"VQ\0"), 1)); // MIG
    assert!(ini.put_int(KIND_VOC, S, entry(b"Voc\0"), 2)); // ACKNOWL
    assert!(ini.put_int(KIND_WARHEAD, S, entry(b"Warhead\0"), 5)); // TESLA
    assert!(ini.put_int(KIND_WEAPON, S, entry(b"Weapon\0"), 3)); // DRAGON
    assert!(ini.put_int(KIND_OWNERS, S, entry(b"Owners\0"), 0b11));
    assert!(ini.put_int(KIND_CRATE, S, entry(b"Crate\0"), 2)); // CLOAK

    let trigger = unsafe { Trigger_From_Name(b"TRIGGER2\0".as_ptr().cast()) };
    assert!(ini.put_trigger(S, entry(b"Trigger\0"), trigger));

    let text = save(&ini, false);
    assert_eq!(
        text,
        "[Test]\r\n\
         Buildings=GAP,POWER,BARRACKS\r\n\
         Unit=MTANK\r\n\
         Anim=SMOKE_PUFF\r\n\
         Armor=STEEL\r\n\
         Bullet=TORPEDO\r\n\
         House=USSR\r\n\
         Lepton=0.5\r\n\
         MPH=39\r\n\
         Overlay=BRICK_WALL\r\n\
         Source=EAST\r\n\
         Terrain=TREE2\r\n\
         Theater=TEMPERATE\r\n\
         Theme=BIGF\r\n\
         VQ=MIG\r\n\
         Voc=ACKNOWL\r\n\
         Warhead=TESLA\r\n\
         Weapon=DRAGON\r\n\
         Owners=SPAIN,GREECE\r\n\
         Crate=CLOAK\r\n\
         Trigger=TRIGGER2\r\n\r\n"
    );
}

#[test]
fn get_reads_the_typed_values_back() {
    let text = b"[Data]\r\n\
Buildings=GAP,WEAP\r\n\
Unit=HTANK\r\n\
Anim=MOVE_FLASH\r\n\
Armor=CONCRETE\r\n\
Bullet=CANNON\r\n\
House=ENGLAND\r\n\
Lepton=1.5\r\n\
MPH=100\r\n\
Overlay=WOOD_WALL\r\n\
Source=AIR\r\n\
Terrain=CLUMP1\r\n\
Theater=SNOW\r\n\
Theme=FAC1\r\n\
VQ=BATTLE\r\n\
Voc=AFFIRM\r\n\
Warhead=NUKE\r\n\
Weapon=SCUD\r\n\
Owners=allies,soviet\r\n\
Crate=ARMOR\r\n\
Trigger=TRIGGER3\r\n";
    let mut ini = CcIni::new();
    assert_eq!(ini.load(text, false), 1);

    assert_eq!(
        get_in(&ini, DATA, KIND_BUILDINGS, entry(b"Buildings\0"), -1),
        0b11
    );
    assert_eq!(get_in(&ini, DATA, KIND_UNIT, entry(b"Unit\0"), -1), 0); // HTANK
    assert_eq!(get_in(&ini, DATA, KIND_ANIM, entry(b"Anim\0"), -1), 2); // MOVE_FLASH
    assert_eq!(get_in(&ini, DATA, KIND_ARMOR, entry(b"Armor\0"), -1), 4); // CONCRETE
    assert_eq!(get_in(&ini, DATA, KIND_BULLET, entry(b"Bullet\0"), -1), 1); // CANNON
    assert_eq!(get_in(&ini, DATA, KIND_HOUSE, entry(b"House\0"), -1), 3); // ENGLAND
    assert_eq!(get_in(&ini, DATA, KIND_LEPTON, entry(b"Lepton\0"), 0), 384);
    // `MPH=100` -> Get_Int 100 -> _Scale_To_256(100) = 255.
    assert_eq!(get_in(&ini, DATA, KIND_MPH, entry(b"MPH\0"), 0), 255);
    assert_eq!(get_in(&ini, DATA, KIND_OVERLAY, entry(b"Overlay\0"), -1), 2); // WOOD_WALL
    assert_eq!(get_in(&ini, DATA, KIND_SOURCE, entry(b"Source\0"), -1), 4); // AIR
    assert_eq!(get_in(&ini, DATA, KIND_TERRAIN, entry(b"Terrain\0"), -1), 2); // CLUMP1
    assert_eq!(get_in(&ini, DATA, KIND_THEATER, entry(b"Theater\0"), -1), 1); // SNOW
    assert_eq!(get_in(&ini, DATA, KIND_THEME, entry(b"Theme\0"), -1), 2); // FAC1
    assert_eq!(get_in(&ini, DATA, KIND_VQ, entry(b"VQ\0"), -1), 2); // BATTLE
    assert_eq!(get_in(&ini, DATA, KIND_VOC, entry(b"Voc\0"), -1), 3); // AFFIRM
    assert_eq!(get_in(&ini, DATA, KIND_WARHEAD, entry(b"Warhead\0"), -1), 7); // NUKE
    assert_eq!(get_in(&ini, DATA, KIND_WEAPON, entry(b"Weapon\0"), -1), 4); // SCUD
    let allies = (1 << 3) | (1 << 0) | (1 << 1) | (1 << 5) | (1 << 6) | (1 << 7) | (1 << 8);
    let soviet = (1 << 2) | (1 << 4) | (1 << 9);
    assert_eq!(
        get_in(&ini, DATA, KIND_OWNERS, entry(b"Owners\0"), 0),
        allies | soviet
    );
    assert_eq!(get_in(&ini, DATA, KIND_CRATE, entry(b"Crate\0"), -1), 3); // ARMOR

    let trigger = ini.get_trigger(DATA, entry(b"Trigger\0"));
    assert!(!trigger.is_null());
    let name = unsafe { CStr::from_ptr(Trigger_Name(trigger)) };
    assert_eq!(name.to_str().unwrap(), "TRIGGER3");
}

#[test]
fn missing_entries_return_the_defaults() {
    let mut ini = CcIni::new();
    assert_eq!(ini.load(b"[Data]\r\n", false), 1);
    // The shipped getters differ on a miss: the `From_Name(buffer)` forms
    // return the table's NONE (or a valid default name mapped back), while the
    // checked forms return `defvalue`. `MPHType` round-trips through
    // `(int)def * 100 / 256` and `_Scale_To_256`.
    let expected = [
        42, -1, -1, 0, 42, 42, 42, 40, 42, 42, 42, 42, 42, 42, -1, 42, 42, 42, 42,
    ];
    for (kind, want) in expected.iter().enumerate() {
        assert_eq!(
            get(&ini, kind as i32, entry(b"Missing\0"), 42),
            *want,
            "kind {}",
            kind
        );
    }
    assert!(ini.get_trigger(DATA, entry(b"Missing\0")).is_null());
}

#[test]
fn unknown_names_fall_back_to_none_or_default() {
    let mut ini = CcIni::new();
    assert_eq!(
        ini.load(
            b"[Data]\r\nUnit=NOSUCH\r\nArmor=NOSUCH\r\nHouse=NOSUCH\r\n",
            false
        ),
        1
    );
    assert_eq!(get_in(&ini, DATA, KIND_UNIT, entry(b"Unit\0"), 99), -1);
    assert_eq!(get_in(&ini, DATA, KIND_ARMOR, entry(b"Armor\0"), 99), 0); // ARMOR_NONE
    assert_eq!(get_in(&ini, DATA, KIND_HOUSE, entry(b"House\0"), 99), -1);
}

#[test]
fn owners_group_words_round_trip() {
    let mut ini = CcIni::new();
    let allies = (1 << 3) | (1 << 0) | (1 << 1) | (1 << 5) | (1 << 6) | (1 << 7) | (1 << 8);
    let soviet = (1 << 2) | (1 << 4) | (1 << 9);
    assert!(ini.put_int(KIND_OWNERS, S, entry(b"Owners\0"), allies | soviet));
    let text = save(&ini, false);
    assert!(text.contains("Owners=allies,soviet\r\n"));
    let mut back = CcIni::new();
    assert_eq!(back.load(text.as_bytes(), false), 1);
    assert_eq!(
        get(&back, KIND_OWNERS, entry(b"Owners\0"), 0),
        allies | soviet
    );
}

#[test]
fn buildings_round_trip_over_the_type_table() {
    let mut ini = CcIni::new();
    assert!(ini.put_int(KIND_BUILDINGS, S, entry(b"B\0"), 0b11111));
    let text = save(&ini, false);
    assert!(text.contains("B=GAP,WEAP,POWER,REFINERY,BARRACKS\r\n"));
    let mut back = CcIni::new();
    assert_eq!(back.load(text.as_bytes(), false), 1);
    assert_eq!(get(&back, KIND_BUILDINGS, entry(b"B\0"), 0), 0b11111);
    // Bits beyond the table are ignored on write and never set on read.
    assert!(ini.put_int(KIND_BUILDINGS, S, entry(b"C\0"), 1 << 9));
    // No in-range bit means an empty string, and `Put_String` stores no entry.
    assert!(!save(&ini, false).contains("C="));
}

#[test]
fn lepton_and_mph_arithmetic_is_the_shipped_arithmetic() {
    let mut ini = CcIni::new();
    assert!(ini.put_int(KIND_LEPTON, S, entry(b"L\0"), 1)); // 1/256 -> 0.00390625
    assert!(ini.put_int(KIND_MPH, S, entry(b"M\0"), 5));
    let text = save(&ini, false);
    assert!(text.contains("M=1\r\n"));
    let mut back = CcIni::new();
    assert_eq!(back.load(text.as_bytes(), false), 1);
    // 5 -> Put_Int((5 * 100) / 256) = 1 -> _Scale_To_256(1) = 2.
    assert_eq!(get(&back, KIND_MPH, entry(b"M\0"), 0), 2);
}

#[test]
fn digest_round_trip_and_corruption() {
    let mut ini = CcIni::new();
    assert!(ini.put_int(KIND_UNIT, S, entry(b"Unit\0"), 3)); // MCV
    let signed = save(&ini, true);
    assert!(signed.contains("[Digest]\r\n"));

    let mut loaded = CcIni::new();
    assert_eq!(loaded.load(signed.as_bytes(), true), 1);
    assert_eq!(get(&loaded, KIND_UNIT, entry(b"Unit\0"), -1), 3);

    // Change the data the digest was computed over; the stored digest no
    // longer matches.
    let corrupt = signed.replace("Unit=MCV", "Unit=JEEP").into_bytes();
    let mut bad = CcIni::new();
    assert_eq!(bad.load(&corrupt, true), 2);
}

#[test]
fn unique_id_is_stable_and_content_sensitive() {
    let mut a = CcIni::new();
    assert!(a.put_int(KIND_UNIT, S, entry(b"Unit\0"), 1));
    let id_a = a.unique_id();
    assert_eq!(id_a, a.unique_id());

    let mut b = CcIni::new();
    assert!(b.put_int(KIND_UNIT, S, entry(b"Unit\0"), 2));
    assert_ne!(id_a, b.unique_id());
}
