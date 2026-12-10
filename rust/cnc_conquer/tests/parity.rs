// Parity vs shipped REDALERT/CONQUER.CPP values.
use cnc_conquer::*;
use std::ffi::{c_char, CString};

fn cstr(s: &str) -> CString {
    CString::new(s).unwrap()
}
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
fn reset() {
    init();
    rec_reset();
    heap_clear_all();
    current_clear();
    outlist_clear();
    unsafe {
        let s = session_ptr();
        (*s).Play = false;
        (*s).Record = false;
        (*s).Type = GameType_GAME_NORMAL;
        (*s).MaxPlayers = 0;
        (*s).ObiWan = false;
        (*s).Messages.InputResult = 0;
        (*s).Messages.EditFlag = false;
        let o = options_ptr();
        (*o).IsPaletteScroll = false;
        (*o).GameSpeed = 0;
    }
    for i in 0..36 {
        options_set_key(i, KeyNumType_KN_NONE);
    }
    unsafe {
        (*map_ptr()).TacticalCoord = 0;
        (*map_ptr()).DesiredTacticalCoord = 0;
        for i in 0..4 {
            (*scen_ptr()).Views[i] = 0;
        }
        for i in 0..256 {
            palette_set_rgb(0, i, 0, 0, 0);
            palette_set_rgb(1, i, 0, 0, 0);
        }
    }
    set_player_ptr(std::ptr::null_mut());
    set_allow_voice(true);
    for h in 0..20 {
        for t in 0..10 {
            teamform_set(h, t, 0, 0);
        }
    }
}
fn mk_house(ht: HousesType, pc: bool) -> *mut HouseClass {
    let h = house_new();
    let t = house_type_new(ht);
    unsafe {
        house_set_class(h, t);
        house_set_player_control(h, pc);
    }
    h
}

#[test]
fn kn_to_facing_shipped() {
    let _g = lock();
    reset();
    let cases = [
        (KeyNumType_KN_LEFT, FacingType_FACING_W),
        (KeyNumType_KN_RIGHT, FacingType_FACING_E),
        (KeyNumType_KN_UP, FacingType_FACING_N),
        (KeyNumType_KN_DOWN, FacingType_FACING_S),
        (KeyNumType_KN_UPLEFT, FacingType_FACING_NW),
        (KeyNumType_KN_UPRIGHT, FacingType_FACING_NE),
        (KeyNumType_KN_DOWNLEFT, FacingType_FACING_SW),
        (KeyNumType_KN_DOWNRIGHT, FacingType_FACING_SE),
        (KeyNumType_KN_NONE, FacingType_FACING_NONE),
        (KeyNumType_KN_ESC, FacingType_FACING_NONE),
    ];
    for (input, want) in cases {
        assert_eq!(
            unsafe { KN_To_Facing_183(input as i32) },
            want,
            "input {input}"
        );
    }
    assert_eq!(
        unsafe { KN_To_Facing_183((KeyNumType_KN_LEFT | KeyNumType_KN_ALT_BIT) as i32) },
        FacingType_FACING_W
    );
    assert_eq!(
        unsafe {
            KN_To_Facing_183(
                (KeyNumType_KN_UP | KeyNumType_KN_SHIFT_BIT | KeyNumType_KN_CTRL_BIT) as i32,
            )
        },
        FacingType_FACING_N
    );
}

#[test]
fn name_tables_shipped() {
    let _g = lock();
    reset();
    let sources = ["North", "East", "South", "West", "Air"];
    for (i, n) in sources.iter().enumerate() {
        let c = cstr(n);
        assert_eq!(
            unsafe { Source_From_Name_180(c.as_ptr()) } as i32,
            i as i32,
            "{n}"
        );
        let back = unsafe { Name_From_Source_181(i as SourceType) };
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(back) }.to_str().unwrap(),
            *n
        );
    }
    assert_eq!(
        unsafe { Source_From_Name_180(cstr("north").as_ptr()) },
        SourceType_SOURCE_NORTH
    );
    assert_eq!(
        unsafe { Source_From_Name_180(std::ptr::null()) },
        SourceType_SOURCE_NONE
    );
    assert_eq!(
        unsafe { Source_From_Name_180(cstr("Bogus").as_ptr()) },
        SourceType_SOURCE_NONE
    );
    for bad in [SourceType_SOURCE_NONE, SourceType_SOURCE_COUNT] {
        let back = unsafe { Name_From_Source_181(bad) };
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(back) }.to_str().unwrap(),
            "None"
        );
    }
    assert_eq!(
        unsafe { Theater_From_Name_182(cstr("TEMPERATE").as_ptr()) },
        TheaterType_THEATER_TEMPERATE
    );
    assert_eq!(
        unsafe { Theater_From_Name_182(cstr("snow").as_ptr()) },
        TheaterType_THEATER_SNOW
    );
    assert_eq!(
        unsafe { Theater_From_Name_182(cstr("INTERIOR").as_ptr()) },
        TheaterType_THEATER_INTERIOR
    );
    assert_eq!(
        unsafe { Theater_From_Name_182(std::ptr::null()) },
        TheaterType_THEATER_NONE
    );
    assert_eq!(
        unsafe { Theater_From_Name_182(cstr("Bogus").as_ptr()) },
        TheaterType_THEATER_NONE
    );
    let lang = unsafe { Language_Name_178(cstr("foo").as_ptr()) };
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(lang) }.to_str().unwrap(),
        "foo.ENG"
    );
    assert!(unsafe { Language_Name_178(std::ptr::null()) }.is_null());
    let f1 = unsafe { Fading_Table_Name_205(cstr("base").as_ptr(), TheaterType_THEATER_TEMPERATE) };
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(f1) }.to_str().unwrap(),
        "Tbase.MRF"
    );
    let f2 = unsafe { Fading_Table_Name_205(cstr("base").as_ptr(), TheaterType_THEATER_SNOW) };
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(f2) }.to_str().unwrap(),
        "Sbase.MRF"
    );
    let f3 = unsafe { Fading_Table_Name_205(cstr("base").as_ptr(), TheaterType_THEATER_INTERIOR) };
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(f3) }.to_str().unwrap(),
        "Ibase.MRF"
    );
}

#[test]
fn crate_and_owner_shipped() {
    let _g = lock();
    reset();
    assert_eq!(
        unsafe { Crate_From_Name_242(cstr("Money").as_ptr()) },
        CrateType_CRATE_MONEY
    );
    assert_eq!(
        unsafe { Crate_From_Name_242(cstr("ChronalVortex").as_ptr()) },
        CrateType_CRATE_VORTEX
    );
    assert_eq!(
        unsafe { Crate_From_Name_242(std::ptr::null()) },
        CrateType_CRATE_MONEY
    );
    assert_eq!(
        unsafe { Crate_From_Name_242(cstr("Bogus").as_ptr()) },
        CrateType_CRATE_MONEY
    );
    let soviet = (1i64 << HousesType_HOUSE_USSR)
        | (1i64 << HousesType_HOUSE_UKRAINE)
        | (1i64 << HousesType_HOUSE_BAD);
    assert_eq!(
        unsafe { Owner_From_Name_243(cstr("soviet").as_ptr()) },
        soviet as i32
    );
    let allies = (1i64 << HousesType_HOUSE_ENGLAND)
        | (1i64 << HousesType_HOUSE_SPAIN)
        | (1i64 << HousesType_HOUSE_GREECE)
        | (1i64 << HousesType_HOUSE_GERMANY)
        | (1i64 << HousesType_HOUSE_FRANCE)
        | (1i64 << HousesType_HOUSE_TURKEY)
        | (1i64 << HousesType_HOUSE_GOOD);
    assert_eq!(
        unsafe { Owner_From_Name_243(cstr("allies").as_ptr()) },
        allies as i32
    );
    assert_eq!(
        unsafe { Owner_From_Name_243(cstr("allied").as_ptr()) },
        allies as i32
    );
    assert_eq!(
        unsafe { Owner_From_Name_243(cstr("Spain").as_ptr()) },
        1 << HousesType_HOUSE_SPAIN
    );
    assert_eq!(
        unsafe { Owner_From_Name_243(cstr("USSR").as_ptr()) },
        1 << HousesType_HOUSE_USSR
    );
    assert_eq!(unsafe { Owner_From_Name_243(cstr("Multi1").as_ptr()) }, 0);
    assert_eq!(unsafe { Owner_From_Name_243(cstr("Bogus").as_ptr()) }, 0);
}

#[test]
fn fetch_techno_type_shipped() {
    let _g = lock();
    reset();
    let cases = [
        (
            RTTIType_RTTI_UNITTYPE,
            UnitType_UNIT_MCV,
            RTTIType_RTTI_UNITTYPE,
        ),
        (
            RTTIType_RTTI_BUILDING,
            StructType_STRUCT_CONST,
            RTTIType_RTTI_BUILDINGTYPE,
        ),
        (
            RTTIType_RTTI_INFANTRYTYPE,
            InfantryType_INFANTRY_E1,
            RTTIType_RTTI_INFANTRYTYPE,
        ),
        (
            RTTIType_RTTI_VESSEL,
            VesselType_VESSEL_SS,
            RTTIType_RTTI_VESSELTYPE,
        ),
        (
            RTTIType_RTTI_AIRCRAFT,
            AircraftType_AIRCRAFT_MIG,
            RTTIType_RTTI_AIRCRAFTTYPE,
        ),
    ];
    for (t, id, rtti) in cases {
        let p = unsafe { Fetch_Techno_Type_227(t, id as i32) };
        assert!(!p.is_null(), "type {t}");
        assert_eq!(unsafe { (*p).IType }, id as i32);
        assert_eq!(unsafe { (*p).IRTTI }, rtti);
    }
    assert!(unsafe { Fetch_Techno_Type_227(RTTIType_RTTI_NONE, 0) }.is_null());
    assert!(unsafe { Fetch_Techno_Type_227(RTTIType_RTTI_HOUSE, 0) }.is_null());
}

#[test]
fn misc_pure_shipped() {
    let _g = lock();
    reset();
    assert_eq!(unsafe { Disk_Space_Available_239() }, 0x7fff_ffffu64);
    let key = unsafe { Game_Registry_Key_246() };
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(key) }.to_str().unwrap(),
        "SOFTWARE\\Westwood\\Red Alert Windows 95 Edition"
    );
    assert!(unsafe { Is_Counterstrike_Installed_248() });
    let src: [i16; 4] = [1, 2, 32767, 9];
    let mut dst: [i16; 4] = [0, 0, 0, 0];
    unsafe { List_Copy_245(src.as_ptr(), 4, dst.as_mut_ptr()) };
    assert_eq!(dst, [1, 2, 32767, 0]);
    unsafe { List_Copy_245(src.as_ptr(), 4, std::ptr::null_mut()) };
    let mut buf = vec![0u8; 65536];
    buf[5 * 256 + 3] = 77;
    unsafe { Rebuild_Interpolated_Palette_194(buf.as_mut_ptr()) };
    assert_eq!(buf[3 * 256 + 5], 77);
    assert_eq!(
        unsafe { Load_Interpolated_Palettes_198(cstr("nope.vqp").as_ptr(), 0) },
        0
    );
    assert_eq!(unsafe { *PalettesRead_196_get() }, 0);
    let mut nm = *b"nope\0";
    assert!(unsafe { Hires_Load_241(nm.as_mut_ptr() as *mut c_char) }.is_null());
    assert_eq!(unsafe { Get_CD_Index_232(25, 3) }, -1);
    assert!(unsafe { Get_Radar_Icon_207(std::ptr::null(), 0, -1, 1) }.is_null());
    let r = unsafe { Shape_Dimensions_226(std::ptr::null(), 0) };
    assert_eq!((r.X, r.Y, r.Width, r.Height), (0, 0, 0, 0));
}

#[test]
fn play_movie_and_cc_draw() {
    let _g = lock();
    reset();
    unsafe {
        Play_Movie_200(cstr("x").as_ptr(), ThemeType_THEME_NONE, true, true);
        assert_eq!(rec_get(REC_PLAYMOVIE), 0);
        Play_Movie_200(cstr("INTRO").as_ptr(), ThemeType_THEME_NONE, true, true);
        assert_eq!(rec_get(REC_PLAYMOVIE), 1);
        Play_Movie_202(VQType_VQ_REDINTRO, ThemeType_THEME_NONE, true, true);
        assert_eq!(rec_get(REC_PLAYMOVIE), 2);
        let dummy = obj_new(0);
        CC_Draw_Shape_215(
            dummy as *const ObjectClass,
            std::ptr::dangling(),
            3,
            10,
            20,
            WindowNumberType_WINDOW_VIRTUAL,
            0,
            std::ptr::null(),
            std::ptr::null(),
            DirType_DIR_N,
            0x100,
            0,
            0,
        );
        assert_eq!(rec_get(REC_DLLDRAW), 1);
    }
}

#[test]
fn unselect_all_shipped() {
    let _g = lock();
    reset();
    let objs: Vec<*mut std::ffi::c_void> = (0..3).map(|_| obj_new(2)).collect();
    for o in &objs {
        unsafe { obj_set_selected(*o, true) };
        current_add(*o as *mut ObjectClass);
    }
    unsafe { Unselect_All_159() };
    assert_eq!(current_count(), 0);
    assert_eq!(rec_get(REC_UNSELECT), 3);
    for o in &objs {
        assert!(!unsafe { obj_get_selected(*o) });
    }
    // Except: middle object survives.
    reset();
    let objs2: Vec<*mut std::ffi::c_void> = (0..3).map(|_| obj_new(2)).collect();
    for o in &objs2 {
        unsafe { obj_set_selected(*o, true) };
        current_add(*o as *mut ObjectClass);
    }
    unsafe { Unselect_All_Except_204(objs2[1] as *mut ObjectClass) };
    assert_eq!(current_count(), 1);
    assert!(!unsafe { obj_get_selected(objs2[0]) });
    assert!(unsafe { obj_get_selected(objs2[1]) });
    assert!(!unsafe { obj_get_selected(objs2[2]) });
}

#[test]
fn handle_team_shipped() {
    let _g = lock();
    reset();
    let ph = mk_house(HousesType_HOUSE_SPAIN, true);
    set_player_ptr(ph);
    // Action 0 selects group-0 members across all heaps.
    let u = obj_new(2);
    let v = obj_new(3);
    let i = obj_new(4);
    let a = obj_new(5);
    for o in [u, v, i, a] {
        unsafe {
            obj_set_group(o, 0);
            obj_set_house(o, ph);
        }
    }
    units_set(0, u as *mut UnitClass);
    vessels_set(0, v as *mut VesselClass);
    infantry_set(0, i as *mut InfantryClass);
    aircraft_set(0, a as *mut AircraftClass);
    unsafe { Handle_Team_162(0, 0) };
    for o in [u, v, i, a] {
        assert!(unsafe { obj_get_selected(o) });
    }
    assert_eq!(rec_get(REC_SELECT), 4);
    assert!(allow_voice());

    // Action 2 assigns team, clears unselected (vessels to -1 shipped quirk).
    reset();
    let ph = mk_house(HousesType_HOUSE_SPAIN, true);
    set_player_ptr(ph);
    unsafe {
        techno_set_speeds(
            unit_type_ptr(UnitType_UNIT_HTANK as i32) as *mut std::ffi::c_void,
            SpeedType_SPEED_WHEEL,
            MPHType_MPH_FAST,
        );
        techno_set_speeds(
            unit_type_ptr(UnitType_UNIT_MTANK as i32) as *mut std::ffi::c_void,
            SpeedType_SPEED_TRACK,
            MPHType_MPH_VERY_FAST,
        );
        techno_set_speeds(
            vessel_type_ptr(VesselType_VESSEL_SS as i32) as *mut std::ffi::c_void,
            SpeedType_SPEED_FLOAT,
            MPHType_MPH_ROCKET,
        );
        techno_set_speeds(
            infantry_type_ptr(InfantryType_INFANTRY_E1 as i32) as *mut std::ffi::c_void,
            SpeedType_SPEED_FOOT,
            MPHType_MPH_MEDIUM,
        );
    }
    teamform_set(
        HousesType_HOUSE_SPAIN as i32,
        0,
        MPHType_MPH_LIGHT_SPEED,
        SpeedType_SPEED_NONE,
    );
    let coord = unsafe { XY_Coord_25(300, 400) };
    let mk = |kind: i32, group: i32, cls: *mut std::ffi::c_void, sel: bool| {
        let o = obj_new(kind);
        unsafe {
            obj_set_group(o, group);
            obj_set_house(o, ph);
            if !cls.is_null() {
                obj_set_class(o, cls as *mut TechnoTypeClass);
            }
            obj_set_coord(o, coord);
            obj_set_selected(o, sel);
        }
        o
    };
    let u0 = mk(
        2,
        1,
        unit_type_ptr(UnitType_UNIT_HTANK as i32) as *mut std::ffi::c_void,
        true,
    );
    let u1 = mk(
        2,
        1,
        unit_type_ptr(UnitType_UNIT_MTANK as i32) as *mut std::ffi::c_void,
        true,
    );
    let u2 = mk(
        2,
        0,
        unit_type_ptr(UnitType_UNIT_HTANK as i32) as *mut std::ffi::c_void,
        false,
    );
    let v0 = mk(
        3,
        1,
        vessel_type_ptr(VesselType_VESSEL_SS as i32) as *mut std::ffi::c_void,
        true,
    );
    let v1 = mk(
        3,
        0,
        vessel_type_ptr(VesselType_VESSEL_SS as i32) as *mut std::ffi::c_void,
        false,
    );
    let i0 = mk(
        4,
        1,
        infantry_type_ptr(InfantryType_INFANTRY_E1 as i32) as *mut std::ffi::c_void,
        true,
    );
    let i1 = mk(
        4,
        0,
        infantry_type_ptr(InfantryType_INFANTRY_E1 as i32) as *mut std::ffi::c_void,
        false,
    );
    let a0 = mk(5, 1, std::ptr::null_mut(), true);
    units_set(0, u0 as *mut UnitClass);
    units_set(1, u1 as *mut UnitClass);
    units_set(2, u2 as *mut UnitClass);
    vessels_set(0, v0 as *mut VesselClass);
    vessels_set(1, v1 as *mut VesselClass);
    infantry_set(0, i0 as *mut InfantryClass);
    infantry_set(1, i1 as *mut InfantryClass);
    aircraft_set(0, a0 as *mut AircraftClass);
    unsafe { Handle_Team_162(0, 2) };
    assert_eq!(unsafe { obj_get_group(u0) }, 0);
    assert_eq!(unsafe { obj_get_group(u2) }, 0xFF);
    assert_eq!(unsafe { obj_get_group(v1) }, -1);
    assert_eq!(unsafe { obj_get_group(i1) }, 0xFF);
    assert_eq!(
        teamform_get_maxspeed(HousesType_HOUSE_SPAIN as i32, 0),
        MPHType_MPH_MEDIUM as i32
    );
    assert_eq!(
        teamform_get_speed(HousesType_HOUSE_SPAIN as i32, 0),
        SpeedType_SPEED_WHEEL as i32
    );
    assert_eq!(unsafe { obj_get_xform(u0) }, i32::MIN);
    assert_eq!(unsafe { obj_get_xform(i0) }, i32::MIN);
    assert_eq!(unsafe { obj_get_xform(v0) }, 0);
    assert_eq!(rec_get(REC_MARK), 5);
}

#[test]
fn handle_view_shipped() {
    let _g = lock();
    reset();
    let tac = unsafe { XY_Coord_25(1000, 2000) };
    unsafe { (*map_ptr()).TacticalCoord = tac };
    unsafe { Handle_View_163(2, 1) };
    let expect = unsafe { Coord_Cell_26(tac) } as i64 + (128 * 4 * 2) + (5 * 2);
    assert_eq!(unsafe { (*scen_ptr()).Views[2] } as i64, expect);
    unsafe { Handle_View_163(2, 0) };
    assert_eq!(rec_get(REC_SETTACTICAL), 1);
    assert_eq!(rec_get(REC_FLAGREDRAW), 1);
    let before = unsafe { (*scen_ptr()).Views[2] };
    unsafe { Handle_View_163(9, 1) };
    assert_eq!(unsafe { (*scen_ptr()).Views[2] }, before);
}

#[test]
fn keyboard_process_shipped() {
    let _g = lock();
    reset();
    let mut input = KeyNumType_KN_NONE;
    unsafe { Keyboard_Process_157(&mut input) };
    assert_eq!(input, KeyNumType_KN_NONE);
    options_set_key(0, KeyNumType_KN_ESC);
    let mut input = KeyNumType_KN_ESC;
    unsafe { Keyboard_Process_157(&mut input) };
    assert_eq!(input, KeyNumType_KN_NONE);
    assert_eq!(rec_get(REC_PREVNEXT), 1);

    reset();
    options_set_key(5, KeyNumType_KN_HOME);
    options_set_key(7, KeyNumType_KN_ESC);
    let mut input = KeyNumType_KN_HOME;
    unsafe { Keyboard_Process_157(&mut input) };
    assert_eq!(input, KeyNumType_KN_ESC);

    reset();
    let ph = mk_house(HousesType_HOUSE_SPAIN, true);
    set_player_ptr(ph);
    let u = obj_new(2);
    unsafe {
        obj_set_group(u, 0);
        obj_set_house(u, ph);
    }
    units_set(0, u as *mut UnitClass);
    let mut input = KeyNumType_KN_1;
    unsafe { Keyboard_Process_157(&mut input) };
    assert_eq!(input, KeyNumType_KN_NONE);
    assert!(unsafe { obj_get_selected(u) });
}

#[test]
fn color_cycle_shipped() {
    let _g = lock();
    reset();
    unsafe {
        (*options_ptr()).IsPaletteScroll = true;
        palette_set_rgb(0, 15, 255, 255, 255);
        for i in (6 * 16)..(6 * 16 + 7) {
            let v = (i * 10) & 0xFF;
            palette_set_rgb(1, i, v, v, v);
        }
        Color_Cycle_167();
        assert_eq!(rec_get(REC_PALETTESET), 1);
        assert_eq!(palette_get_rgb(1, 255), 235 | (235 << 8) | (235 << 16));
        assert_eq!(palette_get_rgb(1, 6 * 16 + 7), 235 | (73 << 8) | (73 << 16));
        assert_eq!(palette_get_rgb(1, 6 * 16), 252 | (252 << 8) | (252 << 16));
        assert_eq!(
            palette_get_rgb(1, 6 * 16 + 1),
            192 | (192 << 8) | (192 << 16)
        );
    }
}

#[test]
fn force_cd_shipped() {
    let _g = lock();
    reset();
    unsafe {
        assert!(Force_CD_Available_237(1));
        assert_eq!(rec_get(REC_THEMESTOP), 1);
        assert!(Force_CD_Available_237(1));
        assert_eq!(rec_get(REC_THEMESTOP), 1);
        assert!(Force_CD_Available_237(1000));
        assert_eq!(rec_get(REC_THEMESTOP), 2);
        assert!(Force_CD_Available_237(2));
        assert_eq!(rec_get(REC_THEMESTOP), 3);
    }
}

#[test]
fn shake_screen_shipped() {
    let _g = lock();
    reset();
    let h0 = house_table_ptr(HousesType_HOUSE_SPAIN as i32);
    let h1 = house_table_ptr(HousesType_HOUSE_GREECE as i32);
    let h2 = house_table_ptr(HousesType_HOUSE_USSR as i32);
    unsafe {
        house_set_active(h0, true);
        house_set_human(h0, true);
        house_set_active(h1, true);
        house_set_human(h2, true);
        Shake_The_Screen_244(5, HousesType_HOUSE_NONE);
        assert_eq!(house_get_shake(h0), 10);
        assert_eq!(house_get_shake(h1), 0);
        assert_eq!(house_get_shake(h2), 0);
        Shake_The_Screen_244(3, HousesType_HOUSE_SPAIN);
        assert_eq!(house_get_shake(h0), 16);
    }
}

#[test]
fn main_game_and_toggle() {
    let _g = lock();
    reset();
    set_init_game_result(1);
    set_select_game_count(0);
    unsafe { Main_Game_145(0, std::ptr::null_mut()) };
    set_init_game_result(0);
    unsafe { Main_Game_145(0, std::ptr::null_mut()) };
    set_init_game_result(1);
    unsafe { Toggle_Formation_160() };
    assert_eq!(rec_get(REC_SELECT), 0);
}
