// Parity vs shipped TIBERIANDAWN/CONQUER.CPP values.
use cnc_conquer_td::*;
use std::ffi::{c_char, CString};

// Shipped TD KN values (win32lib keyboard.h): letters/digits ASCII,
// arrows/F-keys carry WWKEY_VK_BIT (0x1000).
const KN_NONE: i32 = 0;
const KN_LEFT: i32 = 0x1025;
const KN_RIGHT: i32 = 0x1027;
const KN_UP: i32 = 0x1026;
const KN_DOWN: i32 = 0x1028;
const KN_UPLEFT: i32 = 0x1024;
const KN_UPRIGHT: i32 = 0x1021;
const KN_DOWNLEFT: i32 = 0x1023;
const KN_DOWNRIGHT: i32 = 0x1022;
const KN_ESC: i32 = 0x101B;
const KN_F1: i32 = 0x1070;
const KN_N: i32 = 78;
const KN_1: i32 = 49;
const KN_HOME: i32 = 0x1024;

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
        let m = messages_ptr();
        (*m).InputResult = 0;
        (*m).EditFlag = false;
        (*m).ManageFlag = false;
        (*recordfile_ptr()).Available = false;
        (*options_ptr()).GameSpeed = 0;
        (*map_ptr()).TacticalCoord = 0;
        (*map_ptr()).DesiredTacticalCoord = 0;
    }
    for i in 0..4 {
        views_set(i, 0);
    }
    set_player_ptr(std::ptr::null_mut());
    set_allow_voice(true);
    set_game_to_play(GameType_GAME_NORMAL);
    set_seen_width(320);
    for i in 0..768 {
        unsafe {
            palette_byte_set(0, i, 0);
            palette_byte_set(1, i, 0);
        }
    }
    unsafe { trap_set(RTTIType_RTTI_NONE, 0, std::ptr::null_mut()) };
}
fn mk_house(ht: HousesType) -> *mut HouseClass {
    let h = house_new();
    let t = house_type_new(ht);
    unsafe { house_set_class(h, t) };
    h
}

#[test]
fn kn_facing_and_vk_shipped() {
    let _g = lock();
    reset();
    let cases = [
        (KN_LEFT, FacingType_FACING_W),
        (KN_RIGHT, FacingType_FACING_E),
        (KN_UP, FacingType_FACING_N),
        (KN_DOWN, FacingType_FACING_S),
        (KN_UPLEFT, FacingType_FACING_NW),
        (KN_UPRIGHT, FacingType_FACING_NE),
        (KN_DOWNLEFT, FacingType_FACING_SW),
        (KN_DOWNRIGHT, FacingType_FACING_SE),
        (KN_NONE, FacingType_FACING_NONE),
        (KN_ESC, FacingType_FACING_NONE),
    ];
    for (input, want) in cases {
        assert_eq!(unsafe { KN_To_Facing_262(input) }, want, "input {input}");
    }
    assert_eq!(unsafe { KN_To_VK_73(KN_LEFT) }, 0x25);
    assert_eq!(unsafe { KN_To_VK_73(KN_F1) }, 0x70);
    assert_eq!(unsafe { KN_To_VK_73(KN_N) }, 0x4E);
    assert_eq!(unsafe { KN_To_VK_73(KN_1) }, 0x31);
    assert_eq!(unsafe { KN_To_VK_73(KN_LEFT | 0x800) }, 0);
}

#[test]
fn name_tables_shipped() {
    let _g = lock();
    reset();
    let sources = [
        "North",
        "East",
        "South",
        "West",
        "Shipping",
        "Beach",
        "Air",
        "Visible",
        "EnemyBase",
        "HomeBase",
        "Ocean",
    ];
    for (i, n) in sources.iter().enumerate() {
        let c = cstr(n);
        assert_eq!(
            unsafe { Source_From_Name_259(c.as_ptr()) } as i32,
            i as i32,
            "{n}"
        );
        let back = unsafe { Name_From_Source_260(i as SourceType) };
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(back) }.to_str().unwrap(),
            *n
        );
    }
    assert_eq!(
        unsafe { Source_From_Name_259(std::ptr::null()) },
        SourceType_SOURCE_NONE
    );
    assert_eq!(
        unsafe { Source_From_Name_259(cstr("Bogus").as_ptr()) },
        SourceType_SOURCE_NONE
    );
    for bad in [SourceType_SOURCE_NONE, SourceType_SOURCE_COUNT] {
        let back = unsafe { Name_From_Source_260(bad) };
        assert_eq!(
            unsafe { std::ffi::CStr::from_ptr(back) }.to_str().unwrap(),
            "None"
        );
    }
    assert_eq!(
        unsafe { Theater_From_Name_261(cstr("DESERT").as_ptr()) },
        TheaterType_THEATER_DESERT
    );
    assert_eq!(
        unsafe { Theater_From_Name_261(cstr("JUNGLE").as_ptr()) },
        TheaterType_THEATER_JUNGLE
    );
    assert_eq!(
        unsafe { Theater_From_Name_261(cstr("TEMPERATE").as_ptr()) },
        TheaterType_THEATER_TEMPERATE
    );
    assert_eq!(
        unsafe { Theater_From_Name_261(cstr("winter").as_ptr()) },
        TheaterType_THEATER_WINTER
    );
    assert_eq!(
        unsafe { Theater_From_Name_261(std::ptr::null()) },
        TheaterType_THEATER_NONE
    );
    let lang = unsafe { Language_Name_257(cstr("foo").as_ptr()) };
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(lang) }.to_str().unwrap(),
        "foo.ENG"
    );
    let f1 = unsafe { Fading_Table_Name_289(cstr("base").as_ptr(), TheaterType_THEATER_DESERT) };
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(f1) }.to_str().unwrap(),
        "Dbase.MRF"
    );
    let f2 = unsafe { Fading_Table_Name_289(cstr("base").as_ptr(), TheaterType_THEATER_TEMPERATE) };
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(f2) }.to_str().unwrap(),
        "Tbase.MRF"
    );
    let f3 = unsafe { Fading_Table_Name_289(cstr("base").as_ptr(), TheaterType_THEATER_WINTER) };
    assert_eq!(
        unsafe { std::ffi::CStr::from_ptr(f3) }.to_str().unwrap(),
        "Wbase.MRF"
    );
}

#[test]
fn fetch_techno_type_shipped() {
    let _g = lock();
    reset();
    let cases = [
        (
            RTTIType_RTTI_UNITTYPE,
            UnitType_UNIT_MCV as i32,
            RTTIType_RTTI_UNITTYPE,
        ),
        (
            RTTIType_RTTI_BUILDING,
            StructType_STRUCT_CONST,
            RTTIType_RTTI_BUILDINGTYPE,
        ),
        (
            RTTIType_RTTI_INFANTRYTYPE,
            InfantryType_INFANTRY_E1 as i32,
            RTTIType_RTTI_INFANTRYTYPE,
        ),
        (
            RTTIType_RTTI_AIRCRAFT,
            AircraftType_AIRCRAFT_ORCA as i32,
            RTTIType_RTTI_AIRCRAFTTYPE,
        ),
    ];
    for (t, id, rtti) in cases {
        let p = unsafe { Fetch_Techno_Type_315(t, id) };
        assert!(!p.is_null(), "type {t}");
        assert_eq!(unsafe { (*p).IType }, id);
        assert_eq!(unsafe { (*p).IRTTI }, rtti);
    }
    // TD Fetch has no vessel case: unmatched RTTI returns null.
    assert!(unsafe { Fetch_Techno_Type_315(RTTIType_RTTI_TERRAIN, 0) }.is_null());
    assert!(unsafe { Fetch_Techno_Type_315(RTTIType_RTTI_NONE, 0) }.is_null());
}

#[test]
fn misc_pure_shipped() {
    let _g = lock();
    reset();
    assert_eq!(unsafe { Disk_Space_Available_327() }, 0x7fff_ffffu32);
    assert_eq!(unsafe { Get_CD_Index_318(25, 3) }, -1);
    let mut buf = vec![0u8; 65536];
    buf[5 * 256 + 3] = 77;
    unsafe { Rebuild_Interpolated_Palette_277(buf.as_mut_ptr()) };
    assert_eq!(buf[3 * 256 + 5], 77);
    assert_eq!(
        unsafe { Load_Interpolated_Palettes_281(cstr("nope.vqp").as_ptr(), 0) },
        0
    );
    assert_eq!(unsafe { *PalettesRead_279_get() }, 1);
    let mut nm = *b"nope\0";
    assert!(unsafe { Hires_Retrieve_330(nm.as_mut_ptr() as *mut c_char) }.is_null());
    assert_eq!(unsafe { Get_Resolution_Factor_331() }, 0);
    set_seen_width(640);
    assert_eq!(unsafe { Get_Resolution_Factor_331() }, 1);
    set_seen_width(320);
    assert_eq!(
        unsafe { MixFileHandler_276(std::ptr::null_mut(), 0, std::ptr::null_mut(), 0) },
        0
    );
    assert!(unsafe { Get_Radar_Icon_291(std::ptr::null(), 0, -1, 1) }.is_null());
}

#[test]
fn play_movie_and_draws() {
    let _g = lock();
    reset();
    unsafe {
        Play_Movie_285(cstr("x").as_ptr(), ThemeType_THEME_NONE, true);
        assert_eq!(rec_get(REC_PLAYMOVIE), 0);
        Play_Movie_285(cstr("INTRO").as_ptr(), ThemeType_THEME_NONE, true);
        assert_eq!(rec_get(REC_PLAYMOVIE), 1);
        let dummy = obj_new(0);
        CC_Draw_Shape_303(
            dummy as *mut ObjectClass,
            std::ptr::dangling(),
            3,
            10,
            20,
            WindowNumberType_WINDOW_VIRTUAL,
            0,
            std::ptr::null(),
            std::ptr::null(),
            0x100,
            0,
            0,
        );
        assert_eq!(rec_get(REC_DLLDRAW), 1);
        CC_Draw_Line_309(1, 2, 3, 4, 7, 9, WindowNumberType_WINDOW_VIRTUAL);
        assert_eq!(rec_get(REC_DLLDRAW), 2);
        CC_Texture_Fill_299(std::ptr::dangling(), 3, 0, 0, 10, 10);
        assert_eq!(rec_get(REC_TEXTUREFILL), 0);
        Validate_Error_328(cstr("obj").as_ptr() as *mut c_char);
        assert_eq!(rec_get(REC_GLYPHDEBUG), 2);
        Blit_Hid_Page_To_Seen_Buff_332();
        assert_eq!(rec_get(REC_BLIT), 1);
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
    unsafe { Unselect_All_239() };
    assert_eq!(current_count(), 0);
    assert_eq!(rec_get(REC_UNSELECT), 3);
    reset();
    let objs2: Vec<*mut std::ffi::c_void> = (0..3).map(|_| obj_new(2)).collect();
    for o in &objs2 {
        unsafe { obj_set_selected(*o, true) };
        current_add(*o as *mut ObjectClass);
    }
    unsafe { Unselect_All_Except_288(objs2[1] as *mut ObjectClass) };
    assert_eq!(current_count(), 1);
    assert!(unsafe { obj_get_selected(objs2[1]) });
    assert!(!unsafe { obj_get_selected(objs2[0]) });
    assert!(!unsafe { obj_get_selected(objs2[2]) });
}

#[test]
fn handle_team_shipped() {
    let _g = lock();
    reset();
    let ph = mk_house(HousesType_HOUSE_GOOD);
    set_player_ptr(ph);
    let u = obj_new(2);
    let i = obj_new(3);
    let a = obj_new(4);
    for o in [u, i, a] {
        unsafe {
            obj_set_group(o, 0);
            obj_set_house(o, ph);
        }
    }
    units_set(0, u as *mut UnitClass);
    infantry_set(0, i as *mut InfantryClass);
    aircraft_set(0, a as *mut AircraftClass);
    unsafe { Handle_Team_241(0, 0) };
    for o in [u, i, a] {
        assert!(unsafe { obj_get_selected(o) });
    }
    assert_eq!(rec_get(REC_SELECT), 3);
    assert!(allow_voice());

    reset();
    let ph = mk_house(HousesType_HOUSE_GOOD);
    set_player_ptr(ph);
    let mk = |kind: i32, group: i32, sel: bool| {
        let o = obj_new(kind);
        unsafe {
            obj_set_group(o, group);
            obj_set_house(o, ph);
            obj_set_selected(o, sel);
        }
        o
    };
    let u0 = mk(2, 1, true);
    let u1 = mk(2, 0, false);
    let i0 = mk(3, 1, true);
    let i1 = mk(3, 0, false);
    let a0 = mk(4, 1, true);
    let a1 = mk(4, 0, false);
    units_set(0, u0 as *mut UnitClass);
    units_set(1, u1 as *mut UnitClass);
    infantry_set(0, i0 as *mut InfantryClass);
    infantry_set(1, i1 as *mut InfantryClass);
    aircraft_set(0, a0 as *mut AircraftClass);
    aircraft_set(1, a1 as *mut AircraftClass);
    unsafe { Handle_Team_241(0, 2) };
    assert_eq!(unsafe { obj_get_group(u0) }, 0);
    assert_eq!(unsafe { obj_get_group(u1) }, -1);
    assert_eq!(unsafe { obj_get_group(i1) }, -1);
    assert_eq!(unsafe { obj_get_group(a1) }, -1);
    assert_eq!(unsafe { obj_get_group(a0) }, 0);
}

#[test]
fn handle_view_shipped() {
    let _g = lock();
    reset();
    let tac = unsafe { XY_Coord_87(tac_x(), tac_y()) };
    unsafe { (*map_ptr()).TacticalCoord = tac };
    unsafe { Handle_View_240(2, 1) };
    assert_eq!(views_get(2) as i64, 451);
    unsafe { Handle_View_240(2, 0) };
    assert_eq!(rec_get(REC_SETTACTICAL), 1);
    assert_eq!(rec_get(REC_FLAGREDRAW), 1);
    let before = views_get(2);
    unsafe { Handle_View_240(9, 1) };
    assert_eq!(views_get(2), before);
}
fn tac_x() -> i32 {
    1000
}
fn tac_y() -> i32 {
    2000
}

#[test]
fn keyboard_process_shipped() {
    let _g = lock();
    reset();
    let mut input = KN_NONE;
    unsafe { Keyboard_Process_236(&mut input) };
    assert_eq!(input, KN_NONE);
    let mut input = KN_N;
    unsafe { Keyboard_Process_236(&mut input) };
    assert_eq!(input, KN_N);
    assert_eq!(rec_get(REC_PREVNEXT), 1);

    reset();
    let mut input = KN_HOME;
    unsafe { Keyboard_Process_236(&mut input) };
    assert_eq!(input, KN_HOME);
    assert_eq!(rec_get(REC_CENTERMAP), 1);
    assert_eq!(rec_get(REC_FLAGREDRAW), 1);

    reset();
    let ph = mk_house(HousesType_HOUSE_GOOD);
    set_player_ptr(ph);
    let u = obj_new(2);
    unsafe {
        obj_set_group(u, 0);
        obj_set_house(u, ph);
    }
    units_set(0, u as *mut UnitClass);
    let mut input = KN_1;
    unsafe { Keyboard_Process_236(&mut input) };
    assert_eq!(input, KN_1);
    assert!(unsafe { obj_get_selected(u) });

    reset();
    let mut input = KN_ESC;
    unsafe { Keyboard_Process_236(&mut input) };
    assert_eq!(input, KN_NONE);
    assert_eq!(rec_get(REC_HELPTEXT), 1);
}

#[test]
fn trap_object_shipped() {
    let _g = lock();
    reset();
    let u = obj_new(2);
    let i = obj_new(3);
    let an = obj_new(5);
    unsafe {
        obj_set_coord(u, XY_Coord_87(100, 200) as u64);
        obj_set_coord(i, XY_Coord_87(500, 600) as u64);
        obj_set_coord(an, XY_Coord_87(300, 400) as u64);
    }
    units_set(0, u as *mut UnitClass);
    infantry_set(0, i as *mut InfantryClass);
    anims_set(0, an as *mut AnimClass);
    unsafe {
        trap_set(
            RTTIType_RTTI_UNIT,
            XY_Coord_87(100, 200) as u64,
            std::ptr::null_mut(),
        );
        Trap_Object_267();
        assert_eq!(trap_ptr_unit(), u);
        trap_set(
            RTTIType_RTTI_ANIM,
            XY_Coord_87(300, 400) as u64,
            std::ptr::null_mut(),
        );
        Trap_Object_267();
        assert_eq!(trap_ptr_anim(), an);
        trap_set(
            RTTIType_RTTI_NONE,
            XY_Coord_87(500, 600) as u64,
            std::ptr::null_mut(),
        );
        Trap_Object_267();
        assert_eq!(trap_ptr_infantry(), i);
        let trap_cell = &mut *std::ptr::addr_of_mut!(TrapObjType_133);
        assert_eq!(
            *std::cell::LazyCell::force_mut(trap_cell),
            RTTIType_RTTI_INFANTRY
        );
    }
}

#[test]
fn color_cycle_shipped() {
    let _g = lock();
    reset();
    unsafe {
        for i in 0..768 {
            palette_byte_set(0, i, (i & 0xFF) as u8);
        }
        palette_byte_set(0, 765, 32);
        palette_byte_set(0, 766, 32);
        palette_byte_set(0, 767, 32);
        assert!(Color_Cycle_245());
        assert_eq!(rec_get(REC_PALETTESET), 1);
        assert_eq!(palette_byte_get(0, 767), 252);
        assert_eq!(palette_byte_get(0, 765), 250);
        assert_eq!(palette_byte_get(0, 672), 27);
        assert_eq!(palette_byte_get(0, 675), 160);
    }
}

#[test]
fn force_cd_shipped() {
    let _g = lock();
    reset();
    unsafe {
        assert!(Force_CD_Available_325(1));
        assert_eq!(rec_get(REC_THEMESTOP), 1);
        assert!(Force_CD_Available_325(1));
        assert_eq!(rec_get(REC_THEMESTOP), 1);
        assert!(Force_CD_Available_325(2));
        assert_eq!(rec_get(REC_THEMESTOP), 2);
    }
}

#[test]
fn shake_screen_shipped() {
    let _g = lock();
    reset();
    let h0 = house_table_ptr(HousesType_HOUSE_GOOD as i32);
    let h1 = house_table_ptr(HousesType_HOUSE_BAD as i32);
    unsafe {
        house_set_active(h0, true);
        house_set_human(h0, true);
        house_set_active(h1, true);
        Shake_The_Screen_333(5, HousesType_HOUSE_NONE);
        assert_eq!(house_get_shake(h0), 10);
        assert_eq!(house_get_shake(h1), 0);
        Shake_The_Screen_333(3, HousesType_HOUSE_GOOD);
        assert_eq!(house_get_shake(h0), 16);
    }
}

#[test]
fn main_game_shipped() {
    let _g = lock();
    reset();
    set_init_game_result(1);
    set_select_game_count(0);
    unsafe { Main_Game_221(0, std::ptr::null_mut()) };
    assert_eq!(rec_get(REC_CCDDEBUG), 1);
    assert_eq!(rec_get(REC_FREESCEN), 1);
    assert_eq!(rec_get(REC_UNINITGAME), 1);
    set_init_game_result(0);
    unsafe { Main_Game_221(0, std::ptr::null_mut()) };
    assert_eq!(rec_get(REC_CCDDEBUG), 1);
    set_init_game_result(1);
}
