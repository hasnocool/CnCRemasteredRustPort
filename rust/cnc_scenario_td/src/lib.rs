//! Scenario flow -- `TIBERIANDAWN/SCENARIO.CPP`, translated.
//!
//! The TD unit is free functions over globals (no ScenarioClass):
//! Start_Scenario, Set_Scenario_Difficulty, Read_Scenario, Fill_In_Data,
//! Clear_Scenario, Do_Win, Do_Lose, Do_Restart, Restate_Mission and
//! Fixup_Scenario, measured at 325 own live lines under the shipped
//! defines. The recorder layout mirrors `scenstub.cpp` field for field;
//! NEWMENU blocks are live as shipped.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;
use std::ffi::{c_char, CStr};

// ---------------------------------------------------------------------------
// Recorder + fixture state (mirror `scenstub.cpp`)
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Record {
    pub DebugString_Calls: i32,
    pub DebugString_Last: [c_char; 128],
    pub PlayMovie_Calls: i32,
    pub PlayMovie_LastName: [c_char; 32],
    pub PlayMovie_LastTheme: i32,
    pub PlayMovie_LastHasTheme: i32,
    pub ThemeQueue_Calls: i32,
    pub ThemeQueue_LastTheme: i32,
    pub OptionsSet_Calls: i32,
    pub ReadScenarioIni_Calls: i32,
    pub ReadScenarioIni_Return: i32,
    pub ReadScenarioIni_LastRoot: [c_char; 64],
    pub SetScenarioName_Calls: i32,
    pub SetScenarioName_LastScenario: u32,
    pub SetScenarioName_LastPlayer: i32,
    pub SetScenarioName_LastDir: i32,
    pub SetScenarioName_LastVar: i32,
    pub AssignHandicap_Calls: i32,
    pub AssignHandicap_LastDiff: i32,
    pub MapSetView_Calls: i32,
    pub MapSetView_Last0: i32,
    pub MapSetView_Last1: i32,
    pub MapSetView_Last2: i32,
    pub MapSetView_Last3: i32,
    pub MapGetTabHeight_Calls: i32,
    pub MapGetTabHeight_Return: i32,
    pub MapSetDefaultMouse_Calls: i32,
    pub MapSetDefaultMouse_Last: i32,
    pub MapFlagRedraw_Calls: i32,
    pub MapFlagRedraw_Last: i32,
    pub MapPlayerNames_Calls: i32,
    pub MapPlayerNames_Last: i32,
    pub MapInitClear_Calls: i32,
    pub MapRender_Calls: i32,
    pub TimerSet_Calls: i32,
    pub TimerSet_LastValue: i32,
    pub TimerTime_Calls: i32,
    pub TimerTime_Return: i32,
    pub Speak_Calls: i32,
    pub Speak_LastVox: i32,
    pub StopSpeaking_Calls: i32,
    pub IsSpeaking_Calls: i32,
    pub IsSpeaking_Return: i32,
    pub CallBack_Calls: i32,
    pub FancyText_Calls: i32,
    pub FancyText_LastText: i32,
    pub FancyText_LastX: i32,
    pub FancyText_LastY: i32,
    pub FancyText_LastFore: u32,
    pub FancyText_LastBack: u32,
    pub FancyText_LastFlags: i32,
    pub SetLogicPage_Calls: i32,
    pub SetLogicPage_IsSeenBuff: i32,
    pub HideMouse_Calls: i32,
    pub ShowMouse_Calls: i32,
    pub GetMouseState_Calls: i32,
    pub GetMouseState_Return: i32,
    pub SetPalette_Calls: i32,
    pub SetPalette_LastNull: i32,
    pub FadePalette_Calls: i32,
    pub FadePalette_LastSpeed: i32,
    pub KeyboardClear_Calls: i32,
    pub MsgBox_Calls: i32,
    pub MsgBox_LastMsg: i32,
    pub MsgBox_LastB1: i32,
    pub MsgBox_LastB2: i32,
    pub MsgBox_LastText: [c_char; 128],
    pub MsgBox_Return: i32,
    pub CCFileCtor_Calls: i32,
    pub CCFileAvail_Calls: i32,
    pub CCFileAvail_Return: i32,
    pub GlyphCalls: i32,
    pub Glyph_Last: [c_char; 128],
    pub ProgEnd_Calls: i32,
    pub ProgEnd_Last: [c_char; 128],
    pub ExitCalls: i32,
    pub Exit_LastCode: i32,
    pub EndingGDI_Calls: i32,
    pub EndingNod_Calls: i32,
    pub MapSelection_Calls: i32,
    pub MultiScore_Calls: i32,
    pub ScoreInit_Calls: i32,
    pub ScorePresentation_Calls: i32,
    pub LogicInit_Calls: i32,
    pub BaseInit_Calls: i32,
    pub BaseNodeDelete_Calls: i32,
    pub BaseNodeDelete_LastIndex: i32,
    pub CurrentObjectClear_Calls: i32,
    pub InvalidateIcons_Calls: i32,
    pub BuildingLimbo_Calls: i32,
    pub BuildingUpdateBuildables_Calls: i32,
    pub InfantryAsRef_Calls: i32,
    pub AircraftAsRef_Calls: i32,
    pub BuildingAsRef_Calls: i32,
    pub UnitAsRef_Calls: i32,
    pub ClassInitCalls: [i32; 16],
}

const fn record_default() -> Record {
    Record {
        DebugString_Calls: 0,
        DebugString_Last: [0; 128],
        PlayMovie_Calls: 0,
        PlayMovie_LastName: [0; 32],
        PlayMovie_LastTheme: 0,
        PlayMovie_LastHasTheme: 0,
        ThemeQueue_Calls: 0,
        ThemeQueue_LastTheme: 0,
        OptionsSet_Calls: 0,
        ReadScenarioIni_Calls: 0,
        ReadScenarioIni_Return: 1,
        ReadScenarioIni_LastRoot: [0; 64],
        SetScenarioName_Calls: 0,
        SetScenarioName_LastScenario: 0,
        SetScenarioName_LastPlayer: 0,
        SetScenarioName_LastDir: 0,
        SetScenarioName_LastVar: 0,
        AssignHandicap_Calls: 0,
        AssignHandicap_LastDiff: 0,
        MapSetView_Calls: 0,
        MapSetView_Last0: 0,
        MapSetView_Last1: 0,
        MapSetView_Last2: 0,
        MapSetView_Last3: 0,
        MapGetTabHeight_Calls: 0,
        MapGetTabHeight_Return: 0,
        MapSetDefaultMouse_Calls: 0,
        MapSetDefaultMouse_Last: 0,
        MapFlagRedraw_Calls: 0,
        MapFlagRedraw_Last: 0,
        MapPlayerNames_Calls: 0,
        MapPlayerNames_Last: 0,
        MapInitClear_Calls: 0,
        MapRender_Calls: 0,
        TimerSet_Calls: 0,
        TimerSet_LastValue: 0,
        TimerTime_Calls: 0,
        TimerTime_Return: 0,
        Speak_Calls: 0,
        Speak_LastVox: 0,
        StopSpeaking_Calls: 0,
        IsSpeaking_Calls: 0,
        IsSpeaking_Return: 0,
        CallBack_Calls: 0,
        FancyText_Calls: 0,
        FancyText_LastText: 0,
        FancyText_LastX: 0,
        FancyText_LastY: 0,
        FancyText_LastFore: 0,
        FancyText_LastBack: 0,
        FancyText_LastFlags: 0,
        SetLogicPage_Calls: 0,
        SetLogicPage_IsSeenBuff: 0,
        HideMouse_Calls: 0,
        ShowMouse_Calls: 0,
        GetMouseState_Calls: 0,
        GetMouseState_Return: 0,
        SetPalette_Calls: 0,
        SetPalette_LastNull: 0,
        FadePalette_Calls: 0,
        FadePalette_LastSpeed: 0,
        KeyboardClear_Calls: 0,
        MsgBox_Calls: 0,
        MsgBox_LastMsg: 0,
        MsgBox_LastB1: 0,
        MsgBox_LastB2: 0,
        MsgBox_LastText: [0; 128],
        MsgBox_Return: 0,
        CCFileCtor_Calls: 0,
        CCFileAvail_Calls: 0,
        CCFileAvail_Return: 0,
        GlyphCalls: 0,
        Glyph_Last: [0; 128],
        ProgEnd_Calls: 0,
        ProgEnd_Last: [0; 128],
        ExitCalls: 0,
        Exit_LastCode: 0,
        EndingGDI_Calls: 0,
        EndingNod_Calls: 0,
        MapSelection_Calls: 0,
        MultiScore_Calls: 0,
        ScoreInit_Calls: 0,
        ScorePresentation_Calls: 0,
        LogicInit_Calls: 0,
        BaseInit_Calls: 0,
        BaseNodeDelete_Calls: 0,
        BaseNodeDelete_LastIndex: 0,
        CurrentObjectClear_Calls: 0,
        InvalidateIcons_Calls: 0,
        BuildingLimbo_Calls: 0,
        BuildingUpdateBuildables_Calls: 0,
        InfantryAsRef_Calls: 0,
        AircraftAsRef_Calls: 0,
        BuildingAsRef_Calls: 0,
        UnitAsRef_Calls: 0,
        ClassInitCalls: [0; 16],
    }
}

static mut RECORD: Record = record_default();
static mut SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {};
static mut VISIBLE_PAGE: GraphicViewPortClass = GraphicViewPortClass {};
static mut PLAYER_HOUSE: HouseClass = HouseClass {
    Class: std::ptr::null(),
    ActLike: 0,
    Credits: 0,
    NukePieces: 0,
};
static mut PLAYER_HOUSE_TYPE: HouseTypeClass = HouseTypeClass { House: 0 };
static mut PLAYER_PTR_VAL: *mut HouseClass = std::ptr::null_mut();
static mut MAP: MapClass = MapClass {
    TacPixelX: 0,
    TacPixelY: 0,
    TacLeptonWidth: 0,
    TacLeptonHeight: 0,
    MapCellWidth: 0,
    MapCellHeight: 0,
};
static mut COUNTDOWN_TIMER: CDTimerClass = CDTimerClass {};
static mut THEME: ThemeClass = ThemeClass {};
static mut OPTIONS: OptionsClass = OptionsClass {};
static mut SCORE: ScoreClass = ScoreClass {};
static mut LOGIC: LogicClass = LogicClass {};
static mut BASE: BaseClass = BaseClass {
    Nodes: BaseNodeListClass {},
};
static mut BUILDINGS_LIST: BuildingListClass = BuildingListClass {};
static mut CURRENT_OBJECT: CurrentObjectClass = CurrentObjectClass {};
static mut SPECIAL: SpecialStub = SpecialStub {
    IsJurassic: 0,
    ModernBalance: 0,
};
static mut SCENARIO_INIT: i32 = 0;
static mut SCENARIO: u32 = 0;
static mut SCEN_PLAYER: ScenarioPlayerType = -1;
static mut SCEN_DIR: ScenarioDirType = -1;
static mut SCEN_VAR: ScenarioVarType = -1;
static mut SCENARIO_NAME: [c_char; 64] = [0; 64];
static mut BRIEFING_TEXT: [c_char; 512] = [0; 512];
static mut INTRO_MOVIE: [c_char; 32] = [0; 32];
static mut BRIEF_MOVIE: [c_char; 32] = [0; 32];
static mut ACTION_MOVIE: [c_char; 32] = [0; 32];
static mut WIN_MOVIE: [c_char; 32] = [0; 32];
static mut LOSE_MOVIE: [c_char; 32] = [0; 32];
static mut TRANSIT_THEME: ThemeType = -1;
static mut WHOM: HousesType = -1;
static mut ARE_THINGIES_ENABLED: bool = false;
static mut GAME_TO_PLAY_VAL: GameType = GameType_GAME_NORMAL;
static mut GAME_ACTIVE: bool = false;
static mut REQUIRED_CD: i32 = -2;
static mut END_COUNT_DOWN: i64 = 0;
static mut CRATE_COUNT: i32 = 0;
static mut CRATE_TIMER: i64 = 0;
static mut CRATE_MAKER: bool = false;
static mut TUTOR_FLAGS: [i32; 2] = [0; 2];
static mut SABOTAGED_TYPE: StructType = -1;
static mut CARRY_OVER_MONEY: i32 = 0;
static mut IN_MAIN_LOOP: bool = false;
static mut INTERP_PAL_CHANGED: bool = false;
static mut INTERP_PALETTE: *mut u8 = std::ptr::null_mut();
static mut PALETTE: *mut u8 = std::ptr::null_mut();
static mut GAME_PALETTE: *mut u8 = std::ptr::null_mut();
static mut PALETTE_BUF: [u8; 768] = [0; 768];
static mut GAME_PALETTE_BUF: [u8; 768] = [0; 768];
static mut MPLAYER_GAME_NAME: [c_char; 64] = [0; 64];
static mut MPLAYER_GAMES_PLAYED: i32 = 0;
static mut MPLAYER_CUR_GAME: i32 = 0;
static mut PLAYBACK_GAME: bool = false;
static mut RUNNING_AS_DLL: bool = false;
static mut PRESERVE_VQA: i32 = 0;
static mut BUILDING_TABLE: [BuildingClass; 16] = [BuildingClass {
    IsInLimbo: 0,
    House: std::ptr::null_mut(),
    Class: std::ptr::null(),
}; 16];
static mut BUILDING_PTRS: [*mut BuildingClass; 16] = [std::ptr::null_mut(); 16];
static mut BUILDING_COUNT: i32 = 0;
static mut BASE_NODE_TABLE: [BaseNodeClass; 16] = [BaseNodeClass { Type: 0 }; 16];
static mut BASE_NODE_PTRS: [*mut BaseNodeClass; 16] = [std::ptr::null_mut(); 16];
static mut BASE_NODE_COUNT: i32 = 0;
static mut INFANTRY_TYPE_TABLE: [InfantryTypeClass; 32] = [InfantryTypeClass {
    IsFraidyCat: false,
    IsAvoidingTiberium: false,
}; 32];
static mut AIRCRAFT_TYPE_TABLE: [AircraftTypeClass; 8] = [AircraftTypeClass { Primary: 0 }; 8];
static mut BUILDING_TYPE_TABLE: [BuildingTypeClass; 64] = [BuildingTypeClass {
    Type: 0,
    MaxStrength: 0,
}; 64];
static mut UNIT_TYPE_TABLE: [UnitTypeClass; 32] = [UnitTypeClass { Pre: 0 }; 32];

fn rec_mut() -> &'static mut Record {
    unsafe { &mut *(&raw mut RECORD) }
}
fn rec_ref() -> &'static Record {
    unsafe { &*(&raw const RECORD) }
}

pub fn record_reset() {
    unsafe {
        (&raw mut RECORD).write(record_default());
        PALETTE = (&raw mut PALETTE_BUF) as *mut u8;
        GAME_PALETTE = (&raw mut GAME_PALETTE_BUF) as *mut u8;
        INTERP_PALETTE = std::ptr::null_mut();
        PLAYER_HOUSE_TYPE.House = HousesType_HOUSE_GOOD;
        PLAYER_HOUSE.Class = &raw const PLAYER_HOUSE_TYPE;
        PLAYER_HOUSE.ActLike = HousesType_HOUSE_GOOD;
        PLAYER_HOUSE.Credits = 0;
        PLAYER_HOUSE.NukePieces = 0;
        PLAYER_PTR_VAL = &raw mut PLAYER_HOUSE;
        SCENARIO_INIT = 0;
        SCENARIO = 0;
        SCEN_PLAYER = -1;
        SCEN_DIR = -1;
        SCEN_VAR = -1;
        SCENARIO_NAME = [0; 64];
        BRIEFING_TEXT = [0; 512];
        INTRO_MOVIE = [0; 32];
        BRIEF_MOVIE = [0; 32];
        ACTION_MOVIE = [0; 32];
        WIN_MOVIE = [0; 32];
        LOSE_MOVIE = [0; 32];
        TRANSIT_THEME = ThemeType_THEME_NONE;
        WHOM = HousesType_HOUSE_NONE;
        ARE_THINGIES_ENABLED = false;
        GAME_TO_PLAY_VAL = GameType_GAME_NORMAL;
        GAME_ACTIVE = false;
        REQUIRED_CD = -2;
        END_COUNT_DOWN = 0;
        CRATE_COUNT = 0;
        CRATE_TIMER = 0;
        CRATE_MAKER = false;
        TUTOR_FLAGS = [0; 2];
        SABOTAGED_TYPE = StructType_STRUCT_NONE;
        CARRY_OVER_MONEY = 0;
        IN_MAIN_LOOP = false;
        INTERP_PAL_CHANGED = false;
        MPLAYER_GAME_NAME = [0; 64];
        MPLAYER_GAMES_PLAYED = 0;
        MPLAYER_CUR_GAME = 0;
        PLAYBACK_GAME = false;
        RUNNING_AS_DLL = false;
        PRESERVE_VQA = 0;
        SPECIAL.IsJurassic = 0;
        SPECIAL.ModernBalance = 0;
        MAP.TacPixelX = 0;
        MAP.TacPixelY = 0;
        MAP.TacLeptonWidth = 0;
        MAP.TacLeptonHeight = 0;
        MAP.MapCellWidth = 0;
        MAP.MapCellHeight = 0;
        BUILDING_COUNT = 0;
        BASE_NODE_COUNT = 0;
        BUILDING_TABLE = [BuildingClass {
            IsInLimbo: 0,
            House: std::ptr::null_mut(),
            Class: std::ptr::null(),
        }; 16];
        BUILDING_PTRS = [std::ptr::null_mut(); 16];
        BASE_NODE_TABLE = [BaseNodeClass { Type: 0 }; 16];
        BASE_NODE_PTRS = [std::ptr::null_mut(); 16];
        INFANTRY_TYPE_TABLE = [InfantryTypeClass {
            IsFraidyCat: false,
            IsAvoidingTiberium: false,
        }; 32];
        AIRCRAFT_TYPE_TABLE = [AircraftTypeClass { Primary: 0 }; 8];
        BUILDING_TYPE_TABLE = [BuildingTypeClass {
            Type: 0,
            MaxStrength: 0,
        }; 64];
        UNIT_TYPE_TABLE = [UnitTypeClass { Pre: 0 }; 32];
    }
}

pub fn record_ptr() -> *const Record {
    &raw const RECORD
}

pub unsafe fn scenario_init_inc() {
    unsafe { SCENARIO_INIT += 1 }
}
pub unsafe fn scenario_init_dec() {
    unsafe { SCENARIO_INIT -= 1 }
}
pub fn get_scenario_init() -> i32 {
    unsafe { *(&raw const SCENARIO_INIT) }
}
pub unsafe fn map_ptr() -> *mut MapClass {
    &raw mut MAP
}
pub unsafe fn seen_buff_ptr() -> *mut GraphicViewPortClass {
    &raw mut SEEN_BUFF
}
pub unsafe fn visible_page_ptr() -> *mut GraphicViewPortClass {
    &raw mut VISIBLE_PAGE
}
pub unsafe fn rec_player_ptr() -> *mut HouseClass {
    unsafe { *(&raw const PLAYER_PTR_VAL) }
}
pub unsafe fn countdown_timer_ptr() -> *mut CDTimerClass {
    &raw mut COUNTDOWN_TIMER
}
pub unsafe fn theme_ptr() -> *mut ThemeClass {
    &raw mut THEME
}
pub unsafe fn options_ptr() -> *mut OptionsClass {
    &raw mut OPTIONS
}
pub unsafe fn score_ptr() -> *mut ScoreClass {
    &raw mut SCORE
}
pub unsafe fn logic_ptr() -> *mut LogicClass {
    &raw mut LOGIC
}
pub unsafe fn base_ptr() -> *mut BaseClass {
    &raw mut BASE
}
pub unsafe fn buildings_ptr() -> *mut BuildingListClass {
    &raw mut BUILDINGS_LIST
}
pub unsafe fn special_ptr() -> *mut SpecialStub {
    &raw mut SPECIAL
}
pub unsafe fn current_object_ptr() -> *mut CurrentObjectClass {
    &raw mut CURRENT_OBJECT
}
pub unsafe fn scenario_ptr() -> *mut u32 {
    &raw mut SCENARIO
}
pub unsafe fn scen_player_ptr() -> *mut ScenarioPlayerType {
    &raw mut SCEN_PLAYER
}
pub unsafe fn scen_dir_ptr() -> *mut ScenarioDirType {
    &raw mut SCEN_DIR
}
pub unsafe fn scen_var_ptr() -> *mut ScenarioVarType {
    &raw mut SCEN_VAR
}
pub unsafe fn scenario_name_ptr() -> *mut [c_char; 64] {
    &raw mut SCENARIO_NAME
}
pub unsafe fn briefing_text_ptr() -> *mut [c_char; 512] {
    &raw mut BRIEFING_TEXT
}
pub unsafe fn intro_movie_ptr() -> *mut [c_char; 32] {
    &raw mut INTRO_MOVIE
}
pub unsafe fn brief_movie_ptr() -> *mut [c_char; 32] {
    &raw mut BRIEF_MOVIE
}
pub unsafe fn action_movie_ptr() -> *mut [c_char; 32] {
    &raw mut ACTION_MOVIE
}
pub unsafe fn win_movie_ptr() -> *mut [c_char; 32] {
    &raw mut WIN_MOVIE
}
pub unsafe fn lose_movie_ptr() -> *mut [c_char; 32] {
    &raw mut LOSE_MOVIE
}
pub unsafe fn transit_theme_ptr() -> *mut ThemeType {
    &raw mut TRANSIT_THEME
}
pub unsafe fn whom_ptr() -> *mut HousesType {
    &raw mut WHOM
}
pub unsafe fn are_thingies_enabled_ptr() -> *mut bool {
    &raw mut ARE_THINGIES_ENABLED
}
pub unsafe fn game_to_play_ptr() -> *mut GameType {
    &raw mut GAME_TO_PLAY_VAL
}
pub unsafe fn game_active_ptr() -> *mut bool {
    &raw mut GAME_ACTIVE
}
pub unsafe fn required_cd_ptr() -> *mut i32 {
    &raw mut REQUIRED_CD
}
pub unsafe fn tutor_flags_ptr() -> *mut [i32; 2] {
    &raw mut TUTOR_FLAGS
}
pub unsafe fn sabotaged_type_ptr() -> *mut StructType {
    &raw mut SABOTAGED_TYPE
}
pub unsafe fn in_main_loop_ptr() -> *mut bool {
    &raw mut IN_MAIN_LOOP
}
pub unsafe fn palette_ptr() -> *mut *mut u8 {
    &raw mut PALETTE
}
pub unsafe fn game_palette_ptr() -> *mut *mut u8 {
    &raw mut GAME_PALETTE
}
pub unsafe fn mplayer_game_name_ptr() -> *mut [c_char; 64] {
    &raw mut MPLAYER_GAME_NAME
}
pub unsafe fn mplayer_games_played_ptr() -> *mut i32 {
    &raw mut MPLAYER_GAMES_PLAYED
}
pub unsafe fn mplayer_cur_game_ptr() -> *mut i32 {
    &raw mut MPLAYER_CUR_GAME
}
pub unsafe fn playback_game_ptr() -> *mut bool {
    &raw mut PLAYBACK_GAME
}
pub unsafe fn running_as_dll_ptr() -> *mut bool {
    &raw mut RUNNING_AS_DLL
}
pub unsafe fn preserve_vqa_screen_ptr() -> *mut i32 {
    &raw mut PRESERVE_VQA
}
pub unsafe fn end_count_down_ptr() -> *mut i64 {
    &raw mut END_COUNT_DOWN
}
pub unsafe fn crate_count_ptr() -> *mut i32 {
    &raw mut CRATE_COUNT
}
pub unsafe fn crate_timer_ptr() -> *mut i64 {
    &raw mut CRATE_TIMER
}
pub unsafe fn crate_maker_ptr() -> *mut bool {
    &raw mut CRATE_MAKER
}
pub unsafe fn carry_over_money_ptr() -> *mut i32 {
    &raw mut CARRY_OVER_MONEY
}
pub unsafe fn interpolation_palette_ptr() -> *mut *mut u8 {
    &raw mut INTERP_PALETTE
}
pub unsafe fn interpolation_palette_changed_ptr() -> *mut bool {
    &raw mut INTERP_PAL_CHANGED
}

// -- recorder hooks -----------------------------------------------------------

fn copy_cstr(dst: &mut [c_char], src: *const c_char) {
    for b in dst.iter_mut() {
        *b = 0;
    }
    if src.is_null() {
        return;
    }
    unsafe {
        let bytes = CStr::from_ptr(src).to_bytes();
        let n = bytes.len().min(dst.len() - 1);
        for i in 0..n {
            dst[i] = bytes[i] as c_char;
        }
    }
}

pub unsafe fn rec_debug_string(text: *const c_char) {
    let r = rec_mut();
    r.DebugString_Calls += 1;
    copy_cstr(&mut r.DebugString_Last, text);
}
pub unsafe fn rec_play_movie(name: *const c_char) {
    let r = rec_mut();
    r.PlayMovie_Calls += 1;
    copy_cstr(&mut r.PlayMovie_LastName, name);
    r.PlayMovie_LastHasTheme = 0;
    r.PlayMovie_LastTheme = -99;
}
pub unsafe fn rec_play_movie_theme(name: *const c_char, theme: ThemeType) {
    let r = rec_mut();
    r.PlayMovie_Calls += 1;
    copy_cstr(&mut r.PlayMovie_LastName, name);
    r.PlayMovie_LastHasTheme = 1;
    r.PlayMovie_LastTheme = theme as i32;
}
pub unsafe fn rec_theme_queue(theme: ThemeType) {
    let r = rec_mut();
    r.ThemeQueue_Calls += 1;
    r.ThemeQueue_LastTheme = theme as i32;
}
pub unsafe fn rec_options_set() {
    rec_mut().OptionsSet_Calls += 1;
}
pub unsafe fn rec_read_scenario_ini(root: *mut c_char) -> bool {
    let r = rec_mut();
    r.ReadScenarioIni_Calls += 1;
    copy_cstr(&mut r.ReadScenarioIni_LastRoot, root.cast_const());
    r.ReadScenarioIni_Return != 0
}
pub unsafe fn rec_set_scenario_name(
    buffer: *mut c_char,
    scenario: u32,
    player: ScenarioPlayerType,
    dir: ScenarioDirType,
    var: ScenarioVarType,
) {
    let r = rec_mut();
    r.SetScenarioName_Calls += 1;
    r.SetScenarioName_LastScenario = scenario;
    r.SetScenarioName_LastPlayer = player as i32;
    r.SetScenarioName_LastDir = dir as i32;
    r.SetScenarioName_LastVar = var as i32;
    unsafe {
        let text = format!("S{}-{}-{}-{}", scenario, player, dir, var);
        let bytes = text.as_bytes();
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), buffer as *mut u8, bytes.len());
        *buffer.add(bytes.len()) = 0;
    }
}
pub unsafe fn rec_assign_handicap(difficulty: DiffType) {
    let r = rec_mut();
    r.AssignHandicap_Calls += 1;
    r.AssignHandicap_LastDiff = difficulty as i32;
}
pub unsafe fn rec_class_init(index: i32) {
    rec_mut().ClassInitCalls[index as usize] += 1;
}
pub unsafe fn rec_score_init() {
    rec_mut().ScoreInit_Calls += 1;
}
pub unsafe fn rec_score_presentation() {
    rec_mut().ScorePresentation_Calls += 1;
}
pub unsafe fn rec_logic_init() {
    rec_mut().LogicInit_Calls += 1;
}
pub unsafe fn rec_map_set_view(x: i32, y: i32, w: i32, h: i32) {
    let r = rec_mut();
    r.MapSetView_Calls += 1;
    r.MapSetView_Last0 = x;
    r.MapSetView_Last1 = y;
    r.MapSetView_Last2 = w;
    r.MapSetView_Last3 = h;
}
pub unsafe fn rec_map_get_tab_height() -> i32 {
    let r = rec_mut();
    r.MapGetTabHeight_Calls += 1;
    r.MapGetTabHeight_Return
}
pub unsafe fn rec_map_set_default_mouse(mouse: MouseType) {
    let r = rec_mut();
    r.MapSetDefaultMouse_Calls += 1;
    r.MapSetDefaultMouse_Last = mouse as i32;
}
pub unsafe fn rec_map_flag_redraw(flag: bool) {
    let r = rec_mut();
    r.MapFlagRedraw_Calls += 1;
    r.MapFlagRedraw_Last = flag as i32;
}
pub unsafe fn rec_map_player_names(flag: i32) {
    let r = rec_mut();
    r.MapPlayerNames_Calls += 1;
    r.MapPlayerNames_Last = flag;
}
pub unsafe fn rec_map_init_clear() {
    rec_mut().MapInitClear_Calls += 1;
}
pub unsafe fn rec_map_render() {
    rec_mut().MapRender_Calls += 1;
}
pub unsafe fn rec_timer_set(duration: i32) {
    let r = rec_mut();
    r.TimerSet_Calls += 1;
    r.TimerSet_LastValue = duration;
}
pub unsafe fn rec_timer_time() -> bool {
    let r = rec_mut();
    r.TimerTime_Calls += 1;
    if r.TimerTime_Return > 0 {
        r.TimerTime_Return -= 1;
        return true;
    }
    false
}
pub unsafe fn rec_speak(vox: i32) {
    let r = rec_mut();
    r.Speak_Calls += 1;
    r.Speak_LastVox = vox;
}
pub unsafe fn rec_stop_speaking() {
    rec_mut().StopSpeaking_Calls += 1;
}
pub unsafe fn rec_is_speaking() -> bool {
    let r = rec_mut();
    r.IsSpeaking_Calls += 1;
    r.IsSpeaking_Return != 0
}
pub unsafe extern "C" fn rec_call_back() {
    rec_mut().CallBack_Calls += 1;
}
pub unsafe fn rec_fancy_text_print(text: i32, x: i32, y: i32, fore: u32, back: u32, flags: i32) {
    let r = rec_mut();
    r.FancyText_Calls += 1;
    r.FancyText_LastText = text;
    r.FancyText_LastX = x;
    r.FancyText_LastY = y;
    r.FancyText_LastFore = fore;
    r.FancyText_LastBack = back;
    r.FancyText_LastFlags = flags;
}
pub unsafe fn rec_set_logic_page(page: *mut GraphicViewPortClass) {
    let r = rec_mut();
    r.SetLogicPage_Calls += 1;
    r.SetLogicPage_IsSeenBuff = (page == seen_buff_ptr()) as i32;
}
pub unsafe fn rec_hide_mouse() {
    rec_mut().HideMouse_Calls += 1;
}
pub unsafe fn rec_show_mouse() {
    rec_mut().ShowMouse_Calls += 1;
}
pub unsafe fn rec_get_mouse_state() -> i32 {
    let r = rec_mut();
    r.GetMouseState_Calls += 1;
    r.GetMouseState_Return
}
pub unsafe fn rec_set_palette(palette: *mut u8) {
    let r = rec_mut();
    r.SetPalette_Calls += 1;
    r.SetPalette_LastNull = palette.is_null() as i32;
}
pub unsafe fn rec_fade_palette_to(
    _palette: *mut u8,
    speed: i32,
    _callback: Option<unsafe extern "C" fn()>,
) {
    let r = rec_mut();
    r.FadePalette_Calls += 1;
    r.FadePalette_LastSpeed = speed;
}
pub unsafe fn rec_keyboard_clear() {
    rec_mut().KeyboardClear_Calls += 1;
}
pub unsafe fn rec_msgbox_process_int(msg: i32, b1: i32, b2: i32) -> i32 {
    let r = rec_mut();
    r.MsgBox_Calls += 1;
    r.MsgBox_LastMsg = msg;
    r.MsgBox_LastB1 = b1;
    r.MsgBox_LastB2 = b2;
    r.MsgBox_LastText = [0; 128];
    r.MsgBox_Return
}
pub unsafe fn rec_msgbox_process_str(msg: *const c_char, b1: i32, b2: i32) -> i32 {
    let r = rec_mut();
    r.MsgBox_Calls += 1;
    r.MsgBox_LastMsg = -99;
    r.MsgBox_LastB1 = b1;
    r.MsgBox_LastB2 = b2;
    copy_cstr(&mut r.MsgBox_LastText, msg);
    r.MsgBox_Return
}
pub unsafe fn rec_ccfile_construct() {
    rec_mut().CCFileCtor_Calls += 1;
}
pub unsafe fn rec_ccfile_avail() -> bool {
    let r = rec_mut();
    r.CCFileAvail_Calls += 1;
    r.CCFileAvail_Return != 0
}
pub unsafe fn rec_glyphx_debug_print(text: *const c_char) {
    let r = rec_mut();
    r.GlyphCalls += 1;
    copy_cstr(&mut r.Glyph_Last, text);
}
pub unsafe fn rec_prog_end(message: *const c_char) {
    let r = rec_mut();
    r.ProgEnd_Calls += 1;
    copy_cstr(&mut r.ProgEnd_Last, message);
}
pub unsafe fn rec_exit(code: i32) {
    let r = rec_mut();
    r.ExitCalls += 1;
    r.Exit_LastCode = code;
}
pub unsafe fn rec_gdi_ending() {
    rec_mut().EndingGDI_Calls += 1;
}
pub unsafe fn rec_nod_ending() {
    rec_mut().EndingNod_Calls += 1;
}
pub unsafe fn rec_map_selection() {
    rec_mut().MapSelection_Calls += 1;
}
pub unsafe fn rec_multi_score_presentation() {
    rec_mut().MultiScore_Calls += 1;
}
pub unsafe fn rec_invalidate_cached_icons() {
    rec_mut().InvalidateIcons_Calls += 1;
}
pub unsafe fn rec_current_object_clear_all() {
    rec_mut().CurrentObjectClear_Calls += 1;
}
pub unsafe fn rec_base_init() {
    rec_mut().BaseInit_Calls += 1;
}
pub unsafe fn rec_base_node_count() -> i32 {
    unsafe { *(&raw const BASE_NODE_COUNT) }
}
pub unsafe fn rec_base_node_delete(index: i32) {
    let r = rec_mut();
    r.BaseNodeDelete_Calls += 1;
    r.BaseNodeDelete_LastIndex = index;
    unsafe {
        if index >= 0 && index < BASE_NODE_COUNT {
            let mut i = index;
            while i + 1 < BASE_NODE_COUNT {
                (*(&raw mut BASE_NODE_PTRS))[i as usize] =
                    (*(&raw const BASE_NODE_PTRS))[(i + 1) as usize];
                i += 1;
            }
            BASE_NODE_COUNT -= 1;
        }
    }
}
pub unsafe fn rec_base_get_node(index: i32) -> *mut BaseNodeClass {
    unsafe {
        if index < 0 || index >= *(&raw const BASE_NODE_COUNT) {
            return std::ptr::null_mut();
        }
        (*(&raw const BASE_NODE_PTRS))[index as usize]
    }
}
pub unsafe fn rec_building_update_buildables() {
    rec_mut().BuildingUpdateBuildables_Calls += 1;
}
pub unsafe fn rec_building_limbo(this: *mut BuildingClass) {
    rec_mut().BuildingLimbo_Calls += 1;
    unsafe { (*this).IsInLimbo = 1 }
}
pub unsafe fn rec_buildings_count() -> i32 {
    unsafe { *(&raw const BUILDING_COUNT) }
}
pub unsafe fn rec_buildings_ptr(index: i32) -> *mut BuildingClass {
    unsafe {
        if index < 0 || index >= *(&raw const BUILDING_COUNT) {
            return std::ptr::null_mut();
        }
        (*(&raw const BUILDING_PTRS))[index as usize]
    }
}
pub unsafe fn rec_building_type_as_reference(type_: StructType) -> *mut BuildingTypeClass {
    rec_mut().BuildingAsRef_Calls += 1;
    let mut index = type_ as i32;
    if index < 0 || index >= 64 {
        index = 0;
    }
    unsafe { &raw mut (*(&raw mut BUILDING_TYPE_TABLE))[index as usize] }
}
pub unsafe fn rec_unit_type_as_reference(type_: UnitType) -> *mut UnitTypeClass {
    rec_mut().UnitAsRef_Calls += 1;
    let mut index = type_ as i32;
    if index < 0 || index >= 32 {
        index = 0;
    }
    unsafe { &raw mut (*(&raw mut UNIT_TYPE_TABLE))[index as usize] }
}
pub unsafe fn rec_aircraft_type_as_reference(type_: AircraftType) -> *mut AircraftTypeClass {
    rec_mut().AircraftAsRef_Calls += 1;
    let mut index = type_ as i32;
    if index < 0 || index >= 8 {
        index = 0;
    }
    unsafe { &raw mut (*(&raw mut AIRCRAFT_TYPE_TABLE))[index as usize] }
}
pub unsafe fn rec_infantry_type_as_reference(type_: InfantryType) -> *mut InfantryTypeClass {
    rec_mut().InfantryAsRef_Calls += 1;
    let mut index = type_ as i32;
    if index < 0 || index >= 32 {
        index = 0;
    }
    unsafe { &raw mut (*(&raw mut INFANTRY_TYPE_TABLE))[index as usize] }
}

// -- fixture setters ----------------------------------------------------------

pub fn set_read_ini_return(value: i32) {
    rec_mut().ReadScenarioIni_Return = value;
}
pub fn set_timer_time_return(value: i32) {
    rec_mut().TimerTime_Return = value;
}
pub fn set_is_speaking_return(value: i32) {
    rec_mut().IsSpeaking_Return = value;
}
pub fn set_mouse_state_return(value: i32) {
    rec_mut().GetMouseState_Return = value;
}
pub fn set_msgbox_return(value: i32) {
    rec_mut().MsgBox_Return = value;
}
pub fn set_ccfile_avail_return(value: i32) {
    rec_mut().CCFileAvail_Return = value;
}
pub fn set_tab_height_return(value: i32) {
    rec_mut().MapGetTabHeight_Return = value;
}
pub fn set_scenario(value: u32) {
    unsafe { SCENARIO = value }
}
pub fn set_scen_player(value: ScenarioPlayerType) {
    unsafe { SCEN_PLAYER = value }
}
pub fn set_scen_dir(value: ScenarioDirType) {
    unsafe { SCEN_DIR = value }
}
pub fn set_scen_var(value: ScenarioVarType) {
    unsafe { SCEN_VAR = value }
}
fn copy_name(dst: &mut [c_char], src: &[u8]) {
    for b in dst.iter_mut() {
        *b = 0;
    }
    let n = src.len().min(dst.len() - 1);
    for i in 0..n {
        dst[i] = src[i] as c_char;
    }
}
pub fn set_scenario_name(text: &[u8]) {
    unsafe { copy_name(&mut SCENARIO_NAME, text) }
}
pub fn set_briefing_text(text: &[u8]) {
    unsafe { copy_name(&mut BRIEFING_TEXT, text) }
}
pub fn set_intro_movie(text: &[u8]) {
    unsafe { copy_name(&mut INTRO_MOVIE, text) }
}
pub fn set_brief_movie(text: &[u8]) {
    unsafe { copy_name(&mut BRIEF_MOVIE, text) }
}
pub fn set_action_movie(text: &[u8]) {
    unsafe { copy_name(&mut ACTION_MOVIE, text) }
}
pub fn set_win_movie(text: &[u8]) {
    unsafe { copy_name(&mut WIN_MOVIE, text) }
}
pub fn set_lose_movie(text: &[u8]) {
    unsafe { copy_name(&mut LOSE_MOVIE, text) }
}
pub fn set_transit_theme(value: ThemeType) {
    unsafe { TRANSIT_THEME = value }
}
pub fn set_whom(value: HousesType) {
    unsafe { WHOM = value }
}
pub fn set_are_thingies_enabled(value: bool) {
    unsafe { ARE_THINGIES_ENABLED = value }
}
pub fn set_game_to_play(value: GameType) {
    unsafe { GAME_TO_PLAY_VAL = value }
}
pub fn set_game_active(value: bool) {
    unsafe { GAME_ACTIVE = value }
}
pub fn set_required_cd(value: i32) {
    unsafe { REQUIRED_CD = value }
}
pub fn set_tutor_flags(a: i64, b: i64) {
    unsafe {
        TUTOR_FLAGS[0] = a as i32;
        TUTOR_FLAGS[1] = b as i32;
    }
}
pub fn set_sabotaged_type(value: StructType) {
    unsafe { SABOTAGED_TYPE = value }
}
pub fn set_in_main_loop(value: bool) {
    unsafe { IN_MAIN_LOOP = value }
}
pub fn set_playback_game(value: bool) {
    unsafe { PLAYBACK_GAME = value }
}
pub fn set_running_as_dll(value: bool) {
    unsafe { RUNNING_AS_DLL = value }
}
pub fn set_mplayer_game_name(text: &[u8]) {
    unsafe { copy_name(&mut MPLAYER_GAME_NAME, text) }
}
pub fn set_mplayer_games_played(value: i32) {
    unsafe { MPLAYER_GAMES_PLAYED = value }
}
pub fn set_mplayer_cur_game(value: i32) {
    unsafe { MPLAYER_CUR_GAME = value }
}
pub fn set_special(jurassic: bool, modern: bool) {
    unsafe {
        SPECIAL.IsJurassic = jurassic as u32;
        SPECIAL.ModernBalance = modern as u32;
    }
}
pub fn set_player_house(value: HousesType) {
    unsafe { PLAYER_HOUSE_TYPE.House = value }
}
pub fn set_player_actlike(value: HousesType) {
    unsafe { PLAYER_HOUSE.ActLike = value }
}
pub fn set_player_credits(value: i32) {
    unsafe { PLAYER_HOUSE.Credits = value }
}
pub fn set_player_nuke_pieces(value: i32) {
    unsafe { PLAYER_HOUSE.NukePieces = value }
}
pub fn set_map_tac(x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        MAP.TacPixelX = x;
        MAP.TacPixelY = y;
        MAP.TacLeptonWidth = w;
        MAP.TacLeptonHeight = h;
    }
}
pub fn set_map_cell_size(w: i32, h: i32) {
    unsafe {
        MAP.MapCellWidth = w;
        MAP.MapCellHeight = h;
    }
}
pub fn register_building(in_limbo: bool, house_is_player: bool, struct_type: StructType) -> i32 {
    unsafe {
        if BUILDING_COUNT >= 16 {
            return -1;
        }
        let id = BUILDING_COUNT;
        let b = &mut (*(&raw mut BUILDING_TABLE))[id as usize];
        b.IsInLimbo = in_limbo as u32;
        b.House = if house_is_player {
            &raw mut PLAYER_HOUSE
        } else {
            std::ptr::null_mut()
        };
        let mut tindex = struct_type as i32;
        if tindex < 0 || tindex >= 64 {
            tindex = 0;
        }
        (*(&raw mut BUILDING_TYPE_TABLE))[tindex as usize].Type = struct_type;
        b.Class = &raw const (*(&raw const BUILDING_TYPE_TABLE))[tindex as usize];
        (*(&raw mut BUILDING_PTRS))[id as usize] =
            &raw mut (*(&raw mut BUILDING_TABLE))[id as usize];
        BUILDING_COUNT += 1;
        id
    }
}
pub fn building_is_in_limbo(id: i32) -> bool {
    unsafe { (*(&raw const BUILDING_TABLE))[id as usize].IsInLimbo != 0 }
}
pub fn register_base_node(struct_type: StructType) -> i32 {
    unsafe {
        if BASE_NODE_COUNT >= 16 {
            return -1;
        }
        let id = BASE_NODE_COUNT;
        (*(&raw mut BASE_NODE_TABLE))[id as usize].Type = struct_type;
        (*(&raw mut BASE_NODE_PTRS))[id as usize] =
            &raw mut (*(&raw mut BASE_NODE_TABLE))[id as usize];
        BASE_NODE_COUNT += 1;
        id
    }
}
pub fn base_node_count() -> i32 {
    unsafe { *(&raw const BASE_NODE_COUNT) }
}
pub fn set_infantry_type(index: usize, fraidy: bool, avoiding: bool) {
    unsafe {
        (*(&raw mut INFANTRY_TYPE_TABLE))[index].IsFraidyCat = fraidy;
        (*(&raw mut INFANTRY_TYPE_TABLE))[index].IsAvoidingTiberium = avoiding;
    }
}
pub fn get_infantry_avoiding(index: usize) -> bool {
    unsafe { (*(&raw const INFANTRY_TYPE_TABLE))[index].IsAvoidingTiberium }
}
pub fn set_aircraft_primary(index: usize, primary: WeaponType) {
    unsafe { (*(&raw mut AIRCRAFT_TYPE_TABLE))[index].Primary = primary }
}
pub fn get_aircraft_primary(index: usize) -> WeaponType {
    unsafe { (*(&raw const AIRCRAFT_TYPE_TABLE))[index].Primary }
}
pub fn set_building_max_strength(index: usize, value: i32) {
    unsafe { (*(&raw mut BUILDING_TYPE_TABLE))[index].MaxStrength = value }
}
pub fn get_building_max_strength(index: usize) -> i32 {
    unsafe { (*(&raw const BUILDING_TYPE_TABLE))[index].MaxStrength }
}
pub fn set_unit_pre(index: usize, value: u64) {
    unsafe { (*(&raw mut UNIT_TYPE_TABLE))[index].Pre = value as u32 }
}
pub fn get_unit_pre(index: usize) -> u64 {
    unsafe { (*(&raw const UNIT_TYPE_TABLE))[index].Pre as u64 }
}
pub fn get_scenario() -> u32 {
    unsafe { *(&raw const SCENARIO) }
}
pub fn get_required_cd() -> i32 {
    unsafe { *(&raw const REQUIRED_CD) }
}
pub fn get_carry_over_money() -> i32 {
    unsafe { *(&raw const CARRY_OVER_MONEY) }
}
pub fn get_mplayer_games_played() -> i32 {
    unsafe { *(&raw const MPLAYER_GAMES_PLAYED) }
}
pub fn get_mplayer_cur_game() -> i32 {
    unsafe { *(&raw const MPLAYER_CUR_GAME) }
}
pub fn get_game_active() -> bool {
    unsafe { *(&raw const GAME_ACTIVE) }
}
pub fn get_sabotaged_type() -> StructType {
    unsafe { *(&raw const SABOTAGED_TYPE) }
}
pub fn get_tutor_flag(index: usize) -> i64 {
    unsafe { (*(&raw const TUTOR_FLAGS))[index] as i64 }
}
pub fn get_player_credits() -> i32 {
    unsafe { (*(&raw const PLAYER_HOUSE)).Credits }
}
pub fn get_player_nuke_pieces() -> i32 {
    unsafe { (*(&raw const PLAYER_HOUSE)).NukePieces }
}

// -- safe wrappers over the free functions ------------------------------------

pub fn start_scenario(root: *mut c_char, briefing: bool) -> bool {
    unsafe { Start_Scenario_51(root, briefing) }
}
pub fn set_scenario_difficulty(difficulty: i32) {
    unsafe { Set_Scenario_Difficulty_58(difficulty) }
}
pub fn read_scenario(root: *mut c_char) -> bool {
    unsafe { Read_Scenario_52(root) }
}
pub fn fill_in_data() {
    unsafe { Fill_In_Data_61() }
}
pub fn clear_scenario() {
    unsafe { Clear_Scenario_59() }
}
pub fn do_win() {
    unsafe { Do_Win_64() }
}
pub fn do_lose() {
    unsafe { Do_Lose_80() }
}
pub fn do_restart() {
    unsafe { Do_Restart_81() }
}
pub fn restate_mission(name: *const c_char, button1: i32, button2: i32) -> bool {
    unsafe { Restate_Mission_83(name, button1, button2) }
}
pub fn fixup_scenario() {
    unsafe { Fixup_Scenario_86() }
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_scenario_td_record_reset() {
    record_reset()
}

#[no_mangle]
pub extern "C" fn cnc_scenario_td_record_get() -> *const Record {
    record_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_start_scenario(root: *mut c_char, briefing: i32) -> u32 {
    start_scenario(root, briefing != 0) as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_scenario_difficulty(difficulty: i32) {
    set_scenario_difficulty(difficulty);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_read_scenario(root: *mut c_char) -> u32 {
    read_scenario(root) as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_fill_in_data() {
    fill_in_data();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_clear_scenario() {
    clear_scenario();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_do_win() {
    do_win();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_do_lose() {
    do_lose();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_do_restart() {
    do_restart();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_restate_mission(
    name: *const c_char,
    button1: i32,
    button2: i32,
) -> u32 {
    restate_mission(name, button1, button2) as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_fixup_scenario() {
    fixup_scenario();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_read_ini_return(value: i32) {
    set_read_ini_return(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_timer_time_return(value: i32) {
    set_timer_time_return(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_is_speaking_return(value: i32) {
    set_is_speaking_return(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_mouse_state_return(value: i32) {
    set_mouse_state_return(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_msgbox_return(value: i32) {
    set_msgbox_return(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_ccfile_avail_return(value: i32) {
    set_ccfile_avail_return(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_tab_height_return(value: i32) {
    set_tab_height_return(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_scenario(value: u32) {
    set_scenario(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_scen_player(value: i8) {
    set_scen_player(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_scen_dir(value: i8) {
    set_scen_dir(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_scen_var(value: i8) {
    set_scen_var(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_scenario_name(text: *const c_char) {
    if text.is_null() {
        set_scenario_name(b"");
    } else {
        set_scenario_name(std::ffi::CStr::from_ptr(text).to_bytes());
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_briefing_text(text: *const c_char) {
    if text.is_null() {
        set_briefing_text(b"");
    } else {
        set_briefing_text(std::ffi::CStr::from_ptr(text).to_bytes());
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_intro_movie(text: *const c_char) {
    if text.is_null() {
        set_intro_movie(b"");
    } else {
        set_intro_movie(std::ffi::CStr::from_ptr(text).to_bytes());
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_brief_movie(text: *const c_char) {
    if text.is_null() {
        set_brief_movie(b"");
    } else {
        set_brief_movie(std::ffi::CStr::from_ptr(text).to_bytes());
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_action_movie(text: *const c_char) {
    if text.is_null() {
        set_action_movie(b"");
    } else {
        set_action_movie(std::ffi::CStr::from_ptr(text).to_bytes());
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_win_movie(text: *const c_char) {
    if text.is_null() {
        set_win_movie(b"");
    } else {
        set_win_movie(std::ffi::CStr::from_ptr(text).to_bytes());
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_lose_movie(text: *const c_char) {
    if text.is_null() {
        set_lose_movie(b"");
    } else {
        set_lose_movie(std::ffi::CStr::from_ptr(text).to_bytes());
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_transit_theme(value: i8) {
    set_transit_theme(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_whom(value: i8) {
    set_whom(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_are_thingies_enabled(value: i32) {
    set_are_thingies_enabled(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_game_to_play(value: u8) {
    set_game_to_play(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_game_active(value: i32) {
    set_game_active(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_required_cd(value: i32) {
    set_required_cd(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_tutor_flags(a: i64, b: i64) {
    set_tutor_flags(a, b);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_sabotaged_type(value: i8) {
    set_sabotaged_type(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_in_main_loop(value: i32) {
    set_in_main_loop(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_playback_game(value: i32) {
    set_playback_game(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_running_as_dll(value: i32) {
    set_running_as_dll(value != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_mplayer_game_name(text: *const c_char) {
    if text.is_null() {
        set_mplayer_game_name(b"");
    } else {
        set_mplayer_game_name(std::ffi::CStr::from_ptr(text).to_bytes());
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_mplayer_games_played(value: i32) {
    set_mplayer_games_played(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_mplayer_cur_game(value: i32) {
    set_mplayer_cur_game(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_special(jurassic: i32, modern: i32) {
    set_special(jurassic != 0, modern != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_player_house(value: i8) {
    set_player_house(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_player_actlike(value: i8) {
    set_player_actlike(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_player_credits(value: i32) {
    set_player_credits(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_player_nuke_pieces(value: i32) {
    set_player_nuke_pieces(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_map_tac(x: i32, y: i32, w: i32, h: i32) {
    set_map_tac(x, y, w, h);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_map_cell_size(w: i32, h: i32) {
    set_map_cell_size(w, h);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_register_building(
    in_limbo: i32,
    house_is_player: i32,
    struct_type: i8,
) -> i32 {
    register_building(in_limbo != 0, house_is_player != 0, struct_type)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_building_is_in_limbo(id: i32) -> i32 {
    building_is_in_limbo(id) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_register_base_node(struct_type: i8) -> i32 {
    register_base_node(struct_type)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_base_node_count() -> i32 {
    base_node_count()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_infantry_type(index: i32, fraidy: i32, avoiding: i32) {
    set_infantry_type(index as usize, fraidy != 0, avoiding != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_get_infantry_avoiding(index: i32) -> i32 {
    get_infantry_avoiding(index as usize) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_aircraft_primary(index: i32, primary: i8) {
    set_aircraft_primary(index as usize, primary);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_get_aircraft_primary(index: i32) -> i8 {
    get_aircraft_primary(index as usize)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_building_max_strength(index: i32, value: i32) {
    set_building_max_strength(index as usize, value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_get_building_max_strength(index: i32) -> i32 {
    get_building_max_strength(index as usize)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_set_unit_pre(index: i32, value: u64) {
    set_unit_pre(index as usize, value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_get_unit_pre(index: i32) -> u64 {
    get_unit_pre(index as usize)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_get_scenario() -> u32 {
    get_scenario()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_get_required_cd() -> i32 {
    get_required_cd()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_get_carry_over_money() -> i32 {
    get_carry_over_money()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_get_mplayer_games_played() -> i32 {
    get_mplayer_games_played()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_get_mplayer_cur_game() -> i32 {
    get_mplayer_cur_game()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_get_game_active() -> i32 {
    get_game_active() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_get_sabotaged_type() -> i8 {
    get_sabotaged_type()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_get_tutor_flag(index: i32) -> i64 {
    get_tutor_flag(index as usize)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_get_player_credits() -> i32 {
    get_player_credits()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_get_player_nuke_pieces() -> i32 {
    get_player_nuke_pieces()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_scenario_name() -> *const c_char {
    unsafe { (*(&raw const SCENARIO_NAME)).as_ptr() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_mplayer_game_name() -> *const c_char {
    unsafe { (*(&raw const MPLAYER_GAME_NAME)).as_ptr() }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_scenario_td_get_scenario_init() -> i32 {
    get_scenario_init()
}
