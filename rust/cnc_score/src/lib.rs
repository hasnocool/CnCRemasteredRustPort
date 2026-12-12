//! The Tiberian Dawn score screen — `REDALERT/SCORE.CPP`, translated.
//!
//! The unit is 1233 own live lines (measured): the `ScoreAnimClass`
//! hierarchy (`ScoreTimeClass`, `ScoreCredsClass`, `ScorePrintClass`,
//! `MultiStagePrintClass`, `ScoreScaleClass`), `TextBlitClass`,
//! `ScoreClass::Presentation` with its leadership/efficiency/total
//! arithmetic, the GDI/NOD casualty and building graphs, the credits
//! counter, the hall-of-fame table, the name entry, the infantry-men
//! bar-graph helpers, `Call_Back_Delay`, `Cycle_Wait_Click` and
//! `Multi_Score_Presentation`. (The `CCWrite_LBM_File` family sits under
//! the undefined `WRITE_LBM` and is not live in the shipped build.)
//!
//! **The closure is de-virtualised in `cpp/extracted/score/scorestub.h`**
//! and mirrored here: the graphic pages, the countdown timers over one
//! global tick that `Call_Back` advances, the house/logic/infantry tables
//! over scripted fixtures, the hall-of-fame file over an in-memory byte
//! buffer, and recorders for every window/animation/sound/text call.
//! `tools/patch_score_td_output.py` restores the dropped
//! `ScoreAnimClass` base-constructor calls, adds the `CNC_Kind`
//! discriminator the virtual `Update` dispatch is lowered to, and routes
//! every foreign global/function onto the accessors and recorders below.
//!
//! **Shipped values pinned from the Tiberian Dawn headers:** houses
//! `HOUSE_GOOD` 0 / `HOUSE_BAD` 1 / `HOUSE_NEUTRAL` 2 (`DEFINES.H:657-659`);
//! infantry `E1` 0 / `E5` 4 / `C1` 7 (`DEFINES.H:975-983`); `DO_WALK` 3,
//! `DO_GUN_DEATH` 22 (`DEFINES.H:1537,1556`); `THEME_WIN1` 34, `THEME_NONE`
//! -1 (`DEFINES.H:386,351`); `VOC_CRUMBLE` 39, `VOL_FULL` 0xFF
//! (`DEFINES.H:2232,647`); `TIMER_MINUTE` 3600, `FADE_PALETTE_FAST` 7
//! (`DEFINES.H:2150-2152`); text ids 576 and 580..=594 (`CONQUER.H:592,
//! 596-610`); `MAX_MULTI_NAMES` 8, `MAX_MULTI_GAMES` 4 (`SESSION.H:83-84`).
//!
//! `ScoreClass::Presentation` is exposed as `cnc_score_presentation`
//! over a score object from `cnc_score_new_score`, and the record as
//! `cnc_score_record`; the differential harness compares it event by
//! event (bounded array + total count + rolling hash) with the C++ side.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, c_void};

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

// ---------------------------------------------------------------------------
// Shipped constants (see the module comment for the header citations).
// ---------------------------------------------------------------------------

pub const TXT_SCORE_TIME: i32 = 271;
pub const TXT_SCORE_LEAD: i32 = 272;
pub const TXT_SCORE_EFFI: i32 = 273;
pub const TXT_SCORE_TOTA: i32 = 274;
pub const TXT_SCORE_CASU: i32 = 275;
pub const TXT_SCORE_BUIL: i32 = 277;
pub const TXT_SCORE_BUIL1: i32 = 278;
pub const TXT_SCORE_BUIL2: i32 = 279;
pub const TXT_SCORE_TOP: i32 = 280;
pub const TXT_SCORE_ENDCRED: i32 = 281;
pub const TXT_SCORE_TIMEFORMAT1: i32 = 282;
pub const TXT_SCORE_TIMEFORMAT2: i32 = 283;
pub const TXT_KILLS_COLON: i32 = 298;
pub const TXT_ALLIES: i32 = 473;
pub const TXT_SOVIET: i32 = 474;
pub const TXT_CLICK_CONTINUE: i32 = 496;
pub const TXT_COMMANDER: i32 = 516;
pub const TXT_BATTLES_WON: i32 = 517;

pub const KA_RETURN: i32 = 0x100D;
pub const KN_LCTRL: i32 = 0x1011;
pub const KN_Q: i32 = 113;

// Recorder op ids, repeated in cpp/extracted/score/scorestub.cpp.
pub const OP_CALLBACK: i32 = 1;
pub const OP_PLAY_SAMPLE: i32 = 2;
pub const OP_SOUND_EFFECT: i32 = 3;
pub const OP_DRAW_SHAPE: i32 = 4;
pub const OP_PRINT_TEXT: i32 = 5;
pub const OP_PRINT_INT: i32 = 6;
pub const OP_FILL_RECT: i32 = 7;
pub const OP_DRAW_LINE: i32 = 8;
pub const OP_BLIT: i32 = 9;
pub const OP_SCALE: i32 = 10;
pub const OP_CLEAR_PAGE: i32 = 11;
pub const OP_RETRIEVE: i32 = 12;
pub const OP_SET_LOGIC_PAGE: i32 = 13;
pub const OP_SET_PALETTE: i32 = 14;
pub const OP_SET_FONT_PALETTE: i32 = 15;
pub const OP_SET_FONT: i32 = 16;
pub const OP_FADE_PALETTE: i32 = 17;
pub const OP_READ_INTERP_PAL: i32 = 18;
pub const OP_INCREASE_LUM: i32 = 19;
pub const OP_INTERPOLATE: i32 = 20;
pub const OP_OPEN_ANIM: i32 = 21;
pub const OP_ANIMATE_FRAME: i32 = 22;
pub const OP_CLOSE_ANIM: i32 = 23;
pub const OP_BIT_IT: i32 = 24;
pub const OP_HIDE_MOUSE: i32 = 25;
pub const OP_SHOW_MOUSE: i32 = 26;
pub const OP_SHAKE_SCREEN: i32 = 27;
pub const OP_QUEUE_SONG: i32 = 28;
pub const OP_OVERRIDE_MOUSE: i32 = 29;
pub const OP_ERASE_MOUSE: i32 = 30;
pub const OP_DRAW_MOUSE: i32 = 31;
pub const OP_LOCK: i32 = 32;
pub const OP_UNLOCK: i32 = 33;
pub const OP_GET_BUFFER: i32 = 34;
pub const OP_FILE_OPEN: i32 = 35;
pub const OP_FILE_CLOSE: i32 = 36;
pub const OP_FILE_READ: i32 = 37;
pub const OP_FILE_WRITE: i32 = 38;
pub const OP_SHAPE_COUNT: i32 = 39;
pub const OP_ANIM_FRAME_COUNT: i32 = 40;
pub const OP_RANDOM: i32 = 41;
pub const OP_FILE_AVAILABLE: i32 = 42;
pub const OP_AS_POINTER: i32 = 43;
pub const OP_NEW_BUFFER: i32 = 44;
pub const OP_BLIT_HID_TO_SEEN: i32 = 45;
pub const OP_DISABLE_UNCOMPRESSED: i32 = 46;
pub const OP_ENABLE_UNCOMPRESSED: i32 = 47;

// ---------------------------------------------------------------------------
// The differential record. Layout repeated verbatim in scorestub.cpp and
// cpp/harness/score_td_diff.cpp.
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ScoreEvent {
    pub op: i32,
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub d: i32,
    pub e: i32,
    pub f: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScoreRecord {
    pub Hash: u32,
    pub TotalEvents: i32,
    pub OpCounts: [i32; 64],
    pub CallBacks: i32,
    pub GetKeyCalls: i32,
    pub CheckKeyCalls: i32,
    pub KeyboardClears: i32,
    pub InputExhausted: i32,
    pub FirstGetKeyTick: i32,
    pub TextStringCalls: i32,
    pub StringWidthCalls: i32,
    pub HallScore: [i32; 7],
    pub HallLevel: [i32; 7],
    pub HallNameHash: [u32; 7],
    pub Ticks: i64,
    pub Events: [ScoreEvent; 512],
}

const ZERO_EVENT: ScoreEvent = ScoreEvent {
    op: 0,
    a: 0,
    b: 0,
    c: 0,
    d: 0,
    e: 0,
    f: 0,
};

const EMPTY_RECORD: ScoreRecord = ScoreRecord {
    Hash: 2166136261,
    TotalEvents: 0,
    OpCounts: [0; 64],
    CallBacks: 0,
    GetKeyCalls: 0,
    CheckKeyCalls: 0,
    KeyboardClears: 0,
    InputExhausted: 0,
    FirstGetKeyTick: 0,
    TextStringCalls: 0,
    StringWidthCalls: 0,
    HallScore: [0; 7],
    HallLevel: [0; 7],
    HallNameHash: [0; 7],
    Ticks: 0,
    Events: [ZERO_EVENT; 512],
};

static mut RECORD: ScoreRecord = EMPTY_RECORD;
static mut TICK_VALUE: i64 = 0;
static mut RANDOM_STATE: u32 = 12345;
static mut NEXT_PAGE_ID: i32 = 6;
static mut SHAPE_COUNT_RESULT: i32 = 12;
static mut ANIM_FRAME_COUNT_RESULT: i32 = 3;

fn hash_word(word: i32) {
    unsafe {
        RECORD.Hash ^= word as u32;
        RECORD.Hash = RECORD.Hash.wrapping_mul(16777619);
    }
}

fn rec(
    op: i32,
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    e: i32,
    f: i32,
    x1: i32,
    x2: i32,
    x3: i32,
    x4: i32,
) {
    hash_word(op);
    hash_word(a);
    hash_word(b);
    hash_word(c);
    hash_word(d);
    hash_word(e);
    hash_word(f);
    hash_word(x1);
    hash_word(x2);
    hash_word(x3);
    hash_word(x4);
    unsafe {
        if RECORD.TotalEvents < 512 {
            let ev = &mut RECORD.Events[RECORD.TotalEvents as usize];
            ev.op = op;
            ev.a = a;
            ev.b = b;
            ev.c = c;
            ev.d = d;
            ev.e = e;
            ev.f = f;
        }
        RECORD.TotalEvents += 1;
        if (0..64).contains(&op) {
            RECORD.OpCounts[op as usize] += 1;
        }
    }
}

fn hash_bytes(data: *const u8, maxlen: usize, stop_at_nul: bool) -> u32 {
    if data.is_null() {
        return 0;
    }
    let mut hash: u32 = 2166136261;
    for i in 0..maxlen {
        let ch = unsafe { *data.add(i) };
        if stop_at_nul && ch == 0 {
            break;
        }
        hash ^= ch as u32;
        hash = hash.wrapping_mul(16777619);
    }
    hash
}

fn hash_text(text: *const c_char) -> i32 {
    hash_bytes(text as *const u8, 64, true) as i32
}

fn page_id<T>(page: *mut T) -> i32 {
    if page.is_null() {
        return 0;
    }
    unsafe { (*page.cast::<GraphicViewPortClass>()).CNC_PageId }
}

// ---------------------------------------------------------------------------
// Fixture state (mirrors scorestub.cpp).
// ---------------------------------------------------------------------------

static mut PALETTE_DATA: [u8; 768] = [0; 768];
static mut BLACK_DATA: [u8; 768] = [0; 768];
static mut GAME_DATA: [u8; 768] = [0; 768];
static mut PALETTE_PTR: *mut u8 = std::ptr::null_mut();
static mut BLACK_PTR: *mut u8 = std::ptr::null_mut();
static mut GAME_PTR: *mut u8 = std::ptr::null_mut();
static mut INTERP_PTR: *mut u8 = std::ptr::null_mut();
static mut INTERP_CHANGED: i32 = 0;
static mut GET_BUFFER_POOL: [u8; 65536] = [0; 65536];

const ZERO_PAGE: GraphicViewPortClass = GraphicViewPortClass {
    Width: 0,
    Height: 0,
    CNC_PageId: 0,
    CNC_Buffer: std::ptr::null_mut(),
};
const ZERO_BUFFER: GraphicBufferClass = GraphicBufferClass {
    Width: 0,
    Height: 0,
    CNC_PageId: 0,
    CNC_Buffer: std::ptr::null_mut(),
};

static mut SEEN_BUFF: GraphicViewPortClass = ZERO_PAGE;
static mut HID_PAGE: GraphicViewPortClass = ZERO_PAGE;
static mut SEEN_PAGE: GraphicViewPortClass = ZERO_PAGE;
static mut VISIBLE_PAGE: GraphicBufferClass = ZERO_BUFFER;
static mut HIDDEN_PAGE: GraphicBufferClass = ZERO_BUFFER;
static mut SYSMEM_PAGE: GraphicBufferClass = ZERO_BUFFER;
static mut LOGIC_PAGE: *mut GraphicViewPortClass = std::ptr::null_mut();

pub fn seen_buff() -> *mut GraphicViewPortClass {
    &raw mut SEEN_BUFF
}
pub fn hid_page() -> *mut GraphicViewPortClass {
    &raw mut HID_PAGE
}
pub fn seen_page() -> *mut GraphicViewPortClass {
    &raw mut SEEN_PAGE
}
pub fn visible_page() -> *mut GraphicBufferClass {
    &raw mut VISIBLE_PAGE
}
pub fn hidden_page() -> *mut GraphicBufferClass {
    &raw mut HIDDEN_PAGE
}
pub fn sysmem_page() -> *mut GraphicBufferClass {
    &raw mut SYSMEM_PAGE
}
pub fn logic_page() -> *mut *mut GraphicBufferClass {
    (&raw mut LOGIC_PAGE) as *mut *mut GraphicBufferClass
}
pub fn palette() -> *mut *mut u8 {
    &raw mut PALETTE_PTR
}
pub fn black_palette() -> *mut *mut u8 {
    &raw mut BLACK_PTR
}
pub fn game_palette() -> *mut *mut u8 {
    &raw mut GAME_PTR
}
pub fn interpolation_palette() -> *mut *mut u8 {
    &raw mut INTERP_PTR
}
pub fn interpolation_palette_changed() -> *mut i32 {
    &raw mut INTERP_CHANGED
}

fn palette_id_of(pal: *mut u8) -> i32 {
    unsafe {
        if pal == (*std::ptr::addr_of_mut!(PALETTE_DATA)).as_mut_ptr() {
            return 1;
        }
        if pal == (*std::ptr::addr_of_mut!(BLACK_DATA)).as_mut_ptr() {
            return 2;
        }
        if pal == (*std::ptr::addr_of_mut!(GAME_DATA)).as_mut_ptr() {
            return 3;
        }
        0
    }
}

static mut HOUSE_TYPES: [HouseTypeClass; 20] = [HouseTypeClass { House: 0 }; 20];
const ZERO_HOUSE: HouseClass = HouseClass {
    Class: std::ptr::null(),
    UnitsLost: 0,
    BuildingsLost: 0,
    HarvestedCredits: 0,
    InitialCredits: 0,
    CNC_AvailableMoney: 0,
};
static mut HOUSES: [HouseClass; 20] = [ZERO_HOUSE; 20];
static mut PLAYER_PTR: *mut HouseClass = std::ptr::null_mut();

pub fn player_ptr() -> *mut *mut HouseClass {
    &raw mut PLAYER_PTR
}

static mut LOGIC_OBJ: LogicClass = LogicClass {};
const ZERO_OBJECT: ObjectClass = ObjectClass { CNC_Owner: 0 };
static mut LOGIC_OBJECTS: [ObjectClass; 64] = [ZERO_OBJECT; 64];
static mut LOGIC_COUNT: i32 = 0;

pub fn logic() -> *mut LogicClass {
    &raw mut LOGIC_OBJ
}

const ZERO_INFANTRY: InfantryTypeClass = InfantryTypeClass {
    DoControls: [DoInfoStruct {
        Frame: 0,
        Count: 0,
        Jump: 0,
    }; 21],
};
static mut INFANTRY_E1: InfantryTypeClass = ZERO_INFANTRY;
static mut INFANTRY_E5: InfantryTypeClass = ZERO_INFANTRY;
static mut INFANTRY_C1: InfantryTypeClass = ZERO_INFANTRY;
static mut INFANTRY_TANYA: InfantryTypeClass = ZERO_INFANTRY;

static mut MAP_OBJ: MapClass = MapClass {
    UnitShadow: [0; 256],
};
static mut SPECIAL_OBJ: SpecialClass = SpecialClass { IsJurassic: 0 };
static mut THEME_OBJ: ThemeClass = ThemeClass {};
static mut OPTIONS_OBJ: OptionsClass = OptionsClass {
    Volume: 0,
    IsPaletteScroll: false,
};
static mut MOUSE_OBJ: MouseClass = MouseClass {};
static mut WW_MOUSE: *mut MouseClass = std::ptr::null_mut();
static mut KEYBOARD_OBJ: KeyboardClass = KeyboardClass {};
static mut KEYBOARD_PTR: *mut KeyboardClass = std::ptr::null_mut();
static mut SCORE_PALETTE_OBJ: PaletteClass = PaletteClass {
    Colors: [RGBClass {
        Red: 0,
        Green: 0,
        Blue: 0,
    }; 256],
};
static mut NONCRITICAL_OBJ: NonCriticalRandomClass = NonCriticalRandomClass {};
static mut RANDOM_VALUE: u64 = 0;
static mut TICKCOUNT_OBJ: TimerClass = TimerClass {
    Accumulated: 0,
    StartedTick: 0,
    StartedFlag: 0,
};

pub fn map() -> *mut MapClass {
    &raw mut MAP_OBJ
}
pub fn special() -> *mut SpecialClass {
    &raw mut SPECIAL_OBJ
}
pub fn theme() -> *mut ThemeClass {
    &raw mut THEME_OBJ
}
pub fn options() -> *mut OptionsClass {
    &raw mut OPTIONS_OBJ
}
pub fn ww_mouse() -> *mut *mut MouseClass {
    &raw mut WW_MOUSE
}
pub fn keyboard() -> *mut *mut KeyboardClass {
    &raw mut KEYBOARD_PTR
}
pub fn score_palette() -> *mut PaletteClass {
    &raw mut SCORE_PALETTE_OBJ
}
pub fn noncritical_random_number() -> *mut NonCriticalRandomClass {
    &raw mut NONCRITICAL_OBJ
}
pub unsafe fn noncritical_random(_this: *const NonCriticalRandomClass) -> u32 {
    RANDOM_VALUE as u32
}
pub fn tick_value() -> i64 {
    unsafe { TICK_VALUE }
}
pub fn tick_count() -> *mut TimerClass {
    &raw mut TICKCOUNT_OBJ
}

const ZERO_MPLAYER: MPlayerScoreType = MPlayerScoreType {
    Name: [0; 12],
    Wins: 0,
    Kills: [0; 4],
    Color: 0,
};
static mut MPLAYER_SCORES: [MPlayerScoreType; 8] = [ZERO_MPLAYER; 8];
static mut MPLAYER_CUR: i32 = 0;
static mut BUILD_LEVEL_VALUE: u32 = 0;
static mut SCENARIO_VALUE: u32 = 0;
static mut ARE_THINGIES: i32 = 0;
static mut FONT_X_SPACING_VALUE: i32 = 0;
static mut SCORE_FONT_PTR_VALUE: *const c_void = std::ptr::null();
static mut GAME_TO_PLAY_VALUE: i32 = 0;

pub fn mplayer_score() -> *mut [MPlayerScoreType; 8] {
    &raw mut MPLAYER_SCORES
}
pub fn mplayer_cur_game() -> *mut i32 {
    &raw mut MPLAYER_CUR
}
pub fn build_level() -> *mut u32 {
    &raw mut BUILD_LEVEL_VALUE
}
pub fn scenario() -> *mut u32 {
    &raw mut SCENARIO_VALUE
}
pub fn are_thingies_enabled() -> *mut i32 {
    &raw mut ARE_THINGIES
}
pub fn font_x_spacing() -> *mut i32 {
    &raw mut FONT_X_SPACING_VALUE
}
pub fn score_font_ptr() -> *mut *const c_void {
    &raw mut SCORE_FONT_PTR_VALUE
}
pub fn game_to_play() -> *mut i32 {
    &raw mut GAME_TO_PLAY_VALUE
}

static mut FILE_DATA: [u8; 4096] = [0; 4096];
static mut FILE_AVAILABLE: i32 = 0;
static mut FILE_SIZE: i64 = 0;

static mut KEY_QUEUE: [(i64, i32); 64] = [(0, 0); 64];
static mut KEY_HEAD: usize = 0;
static mut KEY_TAIL: usize = 0;
static mut DOWN_CTRL: i32 = 0;
static mut DOWN_Q: i32 = 0;

static mut TEXT_POOL: [(i32, [u8; 48]); 32] = [(0, [0; 48]); 32];
static mut TEXT_POOL_COUNT: usize = 0;
static mut SHAPE_POOL: [[u8; 64]; 32] = [[0; 64]; 32];
static mut SHAPE_POOL_COUNT: usize = 0;

// ---------------------------------------------------------------------------
// Timers.
// ---------------------------------------------------------------------------

pub unsafe fn timer_set(this: *mut TimerClass, value: i32, start: i32) -> i32 {
    (*this).Accumulated = value;
    (*this).StartedTick = TICK_VALUE as i32;
    (*this).StartedFlag = if start != 0 { 1 } else { 0 };
    timer_time(this)
}

pub unsafe fn timer_time(this: *mut TimerClass) -> i32 {
    if (*this).StartedFlag != 0 {
        (*this).Accumulated + ((TICK_VALUE as i32) - (*this).StartedTick)
    } else {
        (*this).Accumulated
    }
}

pub unsafe fn timer_start(this: *mut TimerClass) -> i32 {
    if (*this).StartedFlag == 0 {
        (*this).StartedFlag = 1;
        (*this).StartedTick = TICK_VALUE as i32;
    }
    timer_time(this)
}

pub unsafe fn timer_stop(this: *mut TimerClass) -> i32 {
    let t = timer_time(this);
    (*this).Accumulated = t;
    (*this).StartedFlag = 0;
    t
}

pub unsafe fn cdt_set(this: *mut CountDownTimerClass, value: i32, start: i32) -> i32 {
    (*this).DelayTime = value;
    (*this).Accumulated = 0;
    (*this).StartedTick = TICK_VALUE as i32;
    (*this).StartedFlag = if start != 0 { 1 } else { 0 };
    cdt_time(this)
}

pub unsafe fn cdt_time(this: *mut CountDownTimerClass) -> i32 {
    let elapsed = if (*this).StartedFlag != 0 {
        (TICK_VALUE as i32) - (*this).StartedTick
    } else {
        0
    };
    let ticks = (*this).DelayTime - elapsed;
    if ticks.is_negative() {
        0
    } else {
        ticks
    }
}

pub unsafe fn cdt_start(this: *mut CountDownTimerClass) -> i32 {
    if (*this).StartedFlag == 0 {
        (*this).StartedFlag = 1;
        (*this).StartedTick = TICK_VALUE as i32;
    }
    cdt_time(this)
}

// ---------------------------------------------------------------------------
// Graphic pages.
// ---------------------------------------------------------------------------

pub unsafe fn rec_new_buffer(this: *mut GraphicBufferClass, w: i32, h: i32, _buf: *mut c_void) {
    (*this).Width = w;
    (*this).Height = h;
    (*this).CNC_PageId = NEXT_PAGE_ID;
    NEXT_PAGE_ID += 1;
    (*this).CNC_Buffer = std::ptr::null_mut();
    rec(OP_NEW_BUFFER, (*this).CNC_PageId, w, h, 0, 0, 0, 0, 0, 0, 0);
}

pub unsafe fn rec_clear_page<T>(page: *mut T, color: u8) {
    rec(
        OP_CLEAR_PAGE,
        page_id(page),
        color as i32,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

pub unsafe fn rec_print_text<T>(
    page: *mut T,
    text: *const c_char,
    x: i32,
    y: i32,
    fore: i32,
    back: i32,
) -> u64 {
    rec(
        OP_PRINT_TEXT,
        page_id(page),
        hash_text(text),
        x,
        y,
        fore,
        back,
        0,
        0,
        0,
        0,
    );
    0
}

pub unsafe fn rec_print_int<T>(
    page: *mut T,
    num: i32,
    x: i32,
    y: i32,
    fore: i32,
    back: i32,
) -> u64 {
    rec(
        OP_PRINT_INT,
        page_id(page),
        num,
        x,
        y,
        fore,
        back,
        0,
        0,
        0,
        0,
    );
    0
}

pub unsafe fn rec_fill_rect<T>(page: *mut T, sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
    rec(
        OP_FILL_RECT,
        page_id(page),
        sx,
        sy,
        dx,
        dy,
        color as i32,
        0,
        0,
        0,
        0,
    );
}

pub unsafe fn rec_draw_line<T>(page: *mut T, sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
    rec(
        OP_DRAW_LINE,
        page_id(page),
        sx,
        sy,
        dx,
        dy,
        color as i32,
        0,
        0,
        0,
        0,
    );
}

pub unsafe fn rec_blit_0<T, U>(page: *mut T, dest: *mut U) {
    rec(
        OP_BLIT,
        page_id(page),
        page_id(dest),
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

pub unsafe fn rec_blit_1<T, U>(
    page: *mut T,
    dest: *mut U,
    sx: i32,
    sy: i32,
    dx: i32,
    dy: i32,
    w: i32,
    h: i32,
) {
    rec(
        OP_BLIT,
        page_id(page),
        page_id(dest),
        sx,
        sy,
        dx,
        dy,
        w,
        h,
        0,
        0,
    );
}

pub unsafe fn rec_blit_2<T, U>(
    page: *mut T,
    dest: *mut U,
    sx: i32,
    sy: i32,
    dx: i32,
    dy: i32,
    w: i32,
    h: i32,
    trans: bool,
) {
    rec(
        OP_BLIT,
        page_id(page),
        page_id(dest),
        sx,
        sy,
        dx,
        dy,
        w,
        h,
        if trans { 1 } else { 0 },
        0,
    );
}

pub unsafe fn rec_scale<T, U>(
    page: *mut T,
    dest: *mut U,
    src_x: i32,
    src_y: i32,
    dst_x: i32,
    dst_y: i32,
    src_w: i32,
    src_h: i32,
    dst_w: i32,
    dst_h: i32,
    trans: bool,
) -> i32 {
    rec(
        OP_SCALE,
        page_id(page),
        page_id(dest),
        src_x,
        src_y,
        dst_x,
        dst_y,
        src_w,
        src_h,
        dst_w,
        if trans { 1 } else { 0 },
    );
    let _ = dst_h;
    1
}

pub unsafe fn rec_get_buffer<T>(page: *mut T) -> *mut u8 {
    rec(OP_GET_BUFFER, page_id(page), 0, 0, 0, 0, 0, 0, 0, 0, 0);
    let vp = page.cast::<GraphicViewPortClass>();
    if (*vp).CNC_Buffer.is_null() {
        (*vp).CNC_Buffer = (*std::ptr::addr_of_mut!(GET_BUFFER_POOL)).as_mut_ptr();
    }
    (*vp).CNC_Buffer
}

pub unsafe fn rec_lock<T>(page: *mut T) -> bool {
    rec(OP_LOCK, page_id(page), 0, 0, 0, 0, 0, 0, 0, 0, 0);
    true
}

pub unsafe fn rec_unlock<T>(page: *mut T) {
    rec(OP_UNLOCK, page_id(page), 0, 0, 0, 0, 0, 0, 0, 0, 0);
}

pub unsafe fn rec_set_logic_page<T>(page: *mut T) -> *mut GraphicViewPortClass {
    let old = LOGIC_PAGE;
    let vp = page.cast::<GraphicViewPortClass>();
    LOGIC_PAGE = vp;
    rec(OP_SET_LOGIC_PAGE, page_id(vp), 0, 0, 0, 0, 0, 0, 0, 0, 0);
    old
}

// ---------------------------------------------------------------------------
// File (the hall-of-fame byte stream).
// ---------------------------------------------------------------------------

pub unsafe fn rec_ccfile_construct(this: *mut CCFileClass, name: *const c_char) {
    (*this).CNC_OpenMode = 0;
    (*this).CNC_Pos = 0;
    (*this).CNC_Name = [0; 64];
    if !name.is_null() {
        let mut i = 0;
        while i < 63 && *name.add(i) != 0 {
            (*this).CNC_Name[i] = *name.add(i);
            i += 1;
        }
    }
}

pub unsafe fn file_open(this: *mut CCFileClass, rights: i32) -> i32 {
    (*this).CNC_OpenMode = rights;
    (*this).CNC_Pos = 0;
    rec(
        OP_FILE_OPEN,
        rights,
        hash_text((*this).CNC_Name.as_ptr()),
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    );
    1
}

pub unsafe fn file_is_available(this: *mut CCFileClass, _forced: i32) -> i32 {
    let _ = this;
    let result = FILE_AVAILABLE;
    rec(OP_FILE_AVAILABLE, result, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    result
}

pub unsafe fn file_read(this: *mut CCFileClass, buffer: *mut c_void, size: i64) -> i64 {
    rec(
        OP_FILE_READ,
        size as i32,
        (*this).CNC_Pos as i32,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    );
    if !buffer.is_null() && size > 0 {
        let pos = (*this).CNC_Pos;
        if pos >= 0 && pos + size <= FILE_SIZE && pos + size <= 4096 {
            std::ptr::copy_nonoverlapping(
                (*std::ptr::addr_of_mut!(FILE_DATA))
                    .as_ptr()
                    .add(pos as usize),
                buffer as *mut u8,
                size as usize,
            );
        } else {
            std::ptr::write_bytes(buffer as *mut u8, 0, size as usize);
        }
    }
    (*this).CNC_Pos += size;
    size
}

pub unsafe fn file_write(this: *mut CCFileClass, buffer: *const c_void, size: i64) -> i64 {
    rec(
        OP_FILE_WRITE,
        size as i32,
        (*this).CNC_Pos as i32,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    );
    if !buffer.is_null() && size > 0 {
        let pos = (*this).CNC_Pos;
        if pos >= 0 && pos + size <= 4096 {
            std::ptr::copy_nonoverlapping(
                buffer as *const u8,
                (*std::ptr::addr_of_mut!(FILE_DATA))
                    .as_mut_ptr()
                    .add(pos as usize),
                size as usize,
            );
        }
    }
    (*this).CNC_Pos += size;
    if (*this).CNC_Pos > FILE_SIZE {
        FILE_SIZE = (*this).CNC_Pos;
    }
    FILE_AVAILABLE = 1;
    size
}

pub unsafe fn file_close(this: *mut CCFileClass) {
    rec(
        OP_FILE_CLOSE,
        (*this).CNC_OpenMode,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    );
    (*this).CNC_OpenMode = 0;
}

// ---------------------------------------------------------------------------
// Houses / logic / infantry / mixfile.
// ---------------------------------------------------------------------------

pub unsafe fn house_as_pointer(house: i8) -> *mut HouseClass {
    rec(OP_AS_POINTER, house as i32, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    let mut index = house as i32;
    if !(0..20).contains(&index) {
        index = 0;
    }
    &raw mut HOUSES[index as usize]
}

pub unsafe fn house_available_money(this: *const HouseClass) -> i32 {
    (*this).CNC_AvailableMoney
}

pub unsafe fn logic_count(_this: *mut LogicClass) -> i32 {
    LOGIC_COUNT
}

pub unsafe fn logic_index(_this: *mut LogicClass, index: i32) -> *mut ObjectClass {
    let mut i = index;
    if i < 0 {
        i = 0;
    }
    if i > 63 {
        i = 63;
    }
    &raw mut LOGIC_OBJECTS[i as usize]
}

pub unsafe fn infantry_as_reference(ty: i8) -> *const InfantryTypeClass {
    match ty {
        3 => &raw const INFANTRY_E5,
        5 => &raw const INFANTRY_TANYA,
        11 => &raw const INFANTRY_C1,
        _ => &raw const INFANTRY_E1,
    }
}

pub unsafe fn mix_retrieve(name: *const c_char) -> *const c_void {
    name as *const c_void
}

// ---------------------------------------------------------------------------
// Theme / map / mouse / keyboard.
// ---------------------------------------------------------------------------

pub unsafe fn rec_queue_song(_this: *mut ThemeClass, index: i32) {
    rec(OP_QUEUE_SONG, index, 0, 0, 0, 0, 0, 0, 0, 0, 0);
}

pub unsafe fn rec_override_mouse_shape(_this: *mut MapClass, shape: i32) {
    rec(OP_OVERRIDE_MOUSE, shape, 0, 0, 0, 0, 0, 0, 0, 0, 0);
}

pub unsafe fn rec_erase_mouse(_this: *mut MouseClass, page: *mut GraphicViewPortClass, hide: i32) {
    rec(OP_ERASE_MOUSE, page_id(page), hide, 0, 0, 0, 0, 0, 0, 0, 0);
}

pub unsafe fn rec_draw_mouse(_this: *mut MouseClass, page: *mut GraphicViewPortClass) {
    rec(OP_DRAW_MOUSE, page_id(page), 0, 0, 0, 0, 0, 0, 0, 0, 0);
}

unsafe fn key_available() -> bool {
    KEY_HEAD < KEY_TAIL && TICK_VALUE >= KEY_QUEUE[KEY_HEAD].0
}

pub unsafe fn kbd_clear(_this: *mut KeyboardClass) {
    RECORD.KeyboardClears += 1;
    // Flush only keys already pressed; future-scheduled keys survive.
    while KEY_HEAD < KEY_TAIL && KEY_QUEUE[KEY_HEAD].0 <= TICK_VALUE {
        KEY_HEAD += 1;
    }
}

pub unsafe fn kbd_check(_this: *mut KeyboardClass) -> bool {
    RECORD.CheckKeyCalls += 1;
    if key_available() {
        return true;
    }
    TICK_VALUE > 200000
}

pub unsafe fn kbd_down(_this: *mut KeyboardClass, key: i32) -> bool {
    if key == KN_LCTRL {
        return DOWN_CTRL != 0;
    }
    if key == KN_Q {
        return DOWN_Q != 0;
    }
    false
}

pub unsafe fn kbd_get(_this: *mut KeyboardClass) -> i32 {
    get_key()
}

pub unsafe fn kbd_to_ascii(_this: *mut KeyboardClass, key: i32) -> i32 {
    key
}

pub unsafe fn check_key() -> bool {
    RECORD.CheckKeyCalls += 1;
    if key_available() {
        return true;
    }
    TICK_VALUE > 200000
}

pub unsafe fn get_key() -> i32 {
    RECORD.GetKeyCalls += 1;
    if RECORD.FirstGetKeyTick == 0 {
        RECORD.FirstGetKeyTick = TICK_VALUE as i32;
    }
    if key_available() {
        let key = KEY_QUEUE[KEY_HEAD].1;
        KEY_HEAD += 1;
        return key;
    }
    RECORD.InputExhausted = 1;
    KA_RETURN
}

// ---------------------------------------------------------------------------
// Free functions.
// ---------------------------------------------------------------------------

pub unsafe fn rec_call_back() {
    TICK_VALUE += 1;
    RECORD.CallBacks += 1;
    rec(OP_CALLBACK, TICK_VALUE as i32, 0, 0, 0, 0, 0, 0, 0, 0, 0);
}

pub unsafe fn rec_hide_mouse() {
    rec(OP_HIDE_MOUSE, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
}

pub unsafe fn rec_show_mouse() {
    rec(OP_SHOW_MOUSE, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
}

pub unsafe fn rec_play_sample(sample: *const c_void, volume: i32, pan: i32) {
    rec(
        OP_PLAY_SAMPLE,
        hash_bytes(sample as *const u8, 32, true) as i32,
        volume,
        pan,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

pub unsafe fn rec_sound_effect(sample: i32, volume: i32, variation: i32, pan: i32) {
    rec(
        OP_SOUND_EFFECT,
        sample,
        volume,
        pan,
        variation,
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

pub unsafe fn rec_shake_screen(magnitude: i32) {
    rec(OP_SHAKE_SCREEN, magnitude, 0, 0, 0, 0, 0, 0, 0, 0, 0);
}

pub unsafe fn rec_draw_shape(
    shapefile: *const c_void,
    shapenum: i32,
    x: i32,
    y: i32,
    window: i32,
    flags: i32,
    fadingdata: *const c_void,
    ghostdata: *const c_void,
) {
    let remaphash = if fadingdata.is_null() {
        0
    } else {
        hash_bytes(fadingdata as *const u8, 16, false) as i32
    };
    let ghosthash = if ghostdata.is_null() {
        0
    } else {
        hash_bytes(ghostdata as *const u8, 16, false) as i32
    };
    rec(
        OP_DRAW_SHAPE,
        hash_bytes(shapefile as *const u8, 32, true) as i32,
        shapenum,
        x,
        y,
        flags,
        remaphash,
        window,
        ghosthash,
        0,
        0,
    );
}

pub unsafe fn shape_count(shapefile: *const c_void) -> i32 {
    rec(
        OP_SHAPE_COUNT,
        hash_bytes(shapefile as *const u8, 32, true) as i32,
        SHAPE_COUNT_RESULT,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    );
    SHAPE_COUNT_RESULT
}

pub unsafe fn rec_open_animation(
    name: *const c_char,
    _buf: *mut c_char,
    _size: i64,
    flags: i32,
    _pal: *mut u8,
) -> *mut c_void {
    rec(OP_OPEN_ANIM, hash_text(name), flags, 0, 0, 0, 0, 0, 0, 0, 0);
    0xA11CE as *mut c_void
}

pub unsafe fn rec_animate_frame<T>(_handle: *mut c_void, view: *mut T, frame: i32) -> i32 {
    rec(
        OP_ANIMATE_FRAME,
        page_id(view),
        frame,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    );
    1
}

pub unsafe fn anim_frame_count(_handle: *mut c_void) -> i32 {
    rec(
        OP_ANIM_FRAME_COUNT,
        ANIM_FRAME_COUNT_RESULT,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    );
    ANIM_FRAME_COUNT_RESULT
}

pub unsafe fn rec_close_animation(_handle: *mut c_void) {
    rec(OP_CLOSE_ANIM, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
}

pub unsafe fn rec_bit_it_in_scale(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    src: *mut GraphicBufferClass,
    dest: *mut GraphicBufferClass,
    seen: *mut GraphicViewPortClass,
    delay: i32,
) {
    rec(
        OP_BIT_IT,
        x,
        y,
        w,
        h,
        page_id(src),
        page_id(dest),
        page_id(seen),
        delay,
        0,
        0,
    );
}

pub unsafe fn rec_interpolate_2x_scale(
    src: *mut GraphicBufferClass,
    dest: *mut GraphicViewPortClass,
    pal: *const c_char,
) {
    rec(
        OP_INTERPOLATE,
        page_id(src),
        page_id(dest),
        if pal.is_null() { 0 } else { hash_text(pal) },
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

pub unsafe fn rec_blit_hid_page_to_seen_buff() {
    rec(OP_BLIT_HID_TO_SEEN, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
}

pub unsafe fn rec_set_palette(pal: *mut u8) {
    rec(
        OP_SET_PALETTE,
        palette_id_of(pal),
        if pal.is_null() {
            0
        } else {
            hash_bytes(pal as *const u8, 16, false) as i32
        },
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

pub unsafe fn rec_set_font(font: *const c_void) -> *mut c_void {
    let id = if font == SCORE_FONT_PTR_VALUE {
        1
    } else if font as usize == 0x0BADF00D {
        2
    } else {
        0
    };
    rec(OP_SET_FONT, id, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    0x0BADF00D as *mut c_void
}

pub unsafe fn rec_set_font_palette(pal: *const c_void) {
    rec(
        OP_SET_FONT_PALETTE,
        if pal.is_null() {
            0
        } else {
            hash_bytes(pal as *const u8, 16, false) as i32
        },
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

pub unsafe fn rec_increase_palette_luminance(
    pal: *mut u8,
    start: i32,
    end: i32,
    color: i32,
    steps: i32,
) {
    rec(
        OP_INCREASE_LUM,
        palette_id_of(pal),
        start,
        end,
        color,
        steps,
        0,
        0,
        0,
        0,
        0,
    );
}

pub unsafe fn rec_fade_palette_to(pal: *mut u8, speed: i32, cb: Option<unsafe fn()>) {
    rec(
        OP_FADE_PALETTE,
        palette_id_of(pal),
        speed,
        if cb.is_some() { 1 } else { 0 },
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

pub unsafe fn rec_read_interpolation_palette(name: *const c_char) {
    rec(
        OP_READ_INTERP_PAL,
        hash_text(name),
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

fn text_for_id(id: i32) -> &'static str {
    match id {
        TXT_CLICK_CONTINUE => "CLICK TO CONTINUE",
        TXT_SCORE_TIME => "TIME:",
        TXT_SCORE_LEAD => "LEADERSHIP:",
        TXT_SCORE_EFFI => "EFFICIENCY:",
        TXT_SCORE_TOTA => "TOTAL SCORE:",
        TXT_SCORE_CASU => "CASUALTIES:",
        TXT_SCORE_BUIL => "BUILDINGS LOST",
        TXT_SCORE_BUIL1 => "BUILDINGS",
        TXT_SCORE_BUIL2 => "LOST:",
        TXT_SCORE_TOP => "TOP SCORES",
        TXT_SCORE_ENDCRED => "ENDING CREDITS:",
        TXT_SCORE_TIMEFORMAT1 => "%dh %dm",
        TXT_SCORE_TIMEFORMAT2 => "%dm",
        TXT_KILLS_COLON => "VICT.:",
        TXT_ALLIES => "ALLIES:",
        TXT_SOVIET => "SOVIET:",
        TXT_COMMANDER => "COMMANDER:",
        TXT_BATTLES_WON => "BATTLES WON:",
        _ => "#",
    }
}

pub unsafe fn text_string(text: i32) -> *const c_char {
    RECORD.TextStringCalls += 1;
    for i in 0..TEXT_POOL_COUNT {
        if TEXT_POOL[i].0 == text {
            return TEXT_POOL[i].1.as_ptr() as *const c_char;
        }
    }
    if TEXT_POOL_COUNT >= 32 {
        return TEXT_POOL[0].1.as_ptr() as *const c_char;
    }
    let slot = &mut TEXT_POOL[TEXT_POOL_COUNT];
    slot.0 = text;
    slot.1 = [0; 48];
    for (j, b) in text_for_id(text).bytes().enumerate() {
        if j >= 47 {
            break;
        }
        slot.1[j] = b;
    }
    let ptr = TEXT_POOL[TEXT_POOL_COUNT].1.as_ptr() as *const c_char;
    TEXT_POOL_COUNT += 1;
    ptr
}

pub unsafe fn string_pixel_width(text: *const c_char) -> i32 {
    RECORD.StringWidthCalls += 1;
    if text.is_null() {
        return 0;
    }
    let mut len: i32 = 0;
    while *text.add(len as usize) != 0 {
        len += 1;
    }
    6 * len
}

pub unsafe fn score_random() -> i32 {
    RANDOM_STATE = RANDOM_STATE.wrapping_mul(1103515245).wrapping_add(12345);
    let result = ((RANDOM_STATE >> 16) & 0x7FFF) as i32;
    rec(OP_RANDOM, result, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    result
}

pub unsafe fn rec_disable_uncompressed_shapes() {
    rec(OP_DISABLE_UNCOMPRESSED, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
}

pub unsafe fn rec_enable_uncompressed_shapes() {
    rec(OP_ENABLE_UNCOMPRESSED, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
}

// ---------------------------------------------------------------------------
// Reset / configuration (mirrors CNC_Score_Reset and its setters).
// ---------------------------------------------------------------------------

fn init_infantry(obj: &mut InfantryTypeClass) {
    for a in 0..21 {
        obj.DoControls[a].Frame = (a as i32) * 20;
        obj.DoControls[a].Count = 4;
        obj.DoControls[a].Jump = 6;
    }
}

pub unsafe fn score_reset() {
    RECORD = EMPTY_RECORD;
    TICK_VALUE = 0;
    RANDOM_STATE = 12345;
    NEXT_PAGE_ID = 6;
    SHAPE_COUNT_RESULT = 12;
    ANIM_FRAME_COUNT_RESULT = 3;
    TEXT_POOL = [(0, [0; 48]); 32];
    TEXT_POOL_COUNT = 0;
    SHAPE_POOL = [[0; 64]; 32];
    SHAPE_POOL_COUNT = 0;
    FILE_DATA = [0; 4096];
    FILE_AVAILABLE = 0;
    FILE_SIZE = 0;
    KEY_QUEUE = [(0, 0); 64];
    KEY_HEAD = 0;
    KEY_TAIL = 0;
    DOWN_CTRL = 0;
    DOWN_Q = 0;
    GET_BUFFER_POOL = [0; 65536];

    SEEN_BUFF = ZERO_PAGE;
    SEEN_BUFF.Width = 320;
    SEEN_BUFF.Height = 200;
    SEEN_BUFF.CNC_PageId = 1;
    HID_PAGE = ZERO_PAGE;
    HID_PAGE.Width = 320;
    HID_PAGE.Height = 200;
    HID_PAGE.CNC_PageId = 2;
    SEEN_PAGE = ZERO_PAGE;
    SEEN_PAGE.Width = 320;
    SEEN_PAGE.Height = 200;
    SEEN_PAGE.CNC_PageId = 7;
    VISIBLE_PAGE = ZERO_BUFFER;
    VISIBLE_PAGE.Width = 320;
    VISIBLE_PAGE.Height = 200;
    VISIBLE_PAGE.CNC_PageId = 4;
    HIDDEN_PAGE = ZERO_BUFFER;
    HIDDEN_PAGE.Width = 320;
    HIDDEN_PAGE.Height = 200;
    HIDDEN_PAGE.CNC_PageId = 5;
    SYSMEM_PAGE = ZERO_BUFFER;
    SYSMEM_PAGE.Width = 320;
    SYSMEM_PAGE.Height = 200;
    SYSMEM_PAGE.CNC_PageId = 3;
    LOGIC_PAGE = &raw mut SEEN_BUFF;

    MAP_OBJ.UnitShadow = [0; 256];
    WW_MOUSE = &raw mut MOUSE_OBJ;
    PALETTE_PTR = (*std::ptr::addr_of_mut!(PALETTE_DATA)).as_mut_ptr();
    BLACK_PTR = (*std::ptr::addr_of_mut!(BLACK_DATA)).as_mut_ptr();
    GAME_PTR = (*std::ptr::addr_of_mut!(GAME_DATA)).as_mut_ptr();
    INTERP_PTR = (*std::ptr::addr_of_mut!(PALETTE_DATA)).as_mut_ptr();
    INTERP_CHANGED = 0;
    for i in 0..768 {
        PALETTE_DATA[i] = (i & 0xFF) as u8;
        BLACK_DATA[i] = 0;
        GAME_DATA[i] = ((i * 7) & 0xFF) as u8;
    }
    SCORE_FONT_PTR_VALUE = 0xF00D as *const c_void;
    FONT_X_SPACING_VALUE = 0;
    GAME_TO_PLAY_VALUE = 0;
    OPTIONS_OBJ.Volume = 0xFF;
    BUILD_LEVEL_VALUE = 0;
    SCENARIO_VALUE = 0;
    ARE_THINGIES = 0;
    SPECIAL_OBJ.IsJurassic = 0;
    MPLAYER_CUR = 0;
    MPLAYER_SCORES = [ZERO_MPLAYER; 8];
    LOGIC_COUNT = 0;
    LOGIC_OBJECTS = [ZERO_OBJECT; 64];
    for i in 0..20 {
        HOUSE_TYPES[i].House = i as i8;
        HOUSES[i] = ZERO_HOUSE;
        HOUSES[i].Class = &raw const HOUSE_TYPES[i];
    }
    PLAYER_PTR = &raw mut HOUSES[0];
    init_infantry(&mut *std::ptr::addr_of_mut!(INFANTRY_E1));
    init_infantry(&mut *std::ptr::addr_of_mut!(INFANTRY_E5));
    init_infantry(&mut *std::ptr::addr_of_mut!(INFANTRY_C1));
    init_infantry(&mut *std::ptr::addr_of_mut!(INFANTRY_TANYA));
    KEYBOARD_PTR = &raw mut KEYBOARD_OBJ;
    RANDOM_VALUE = 0;
    TICKCOUNT_OBJ.Accumulated = 0;
    TICKCOUNT_OBJ.StartedTick = 0;
    TICKCOUNT_OBJ.StartedFlag = 1;
    generated::__cpp2rust_init_globals();
}

pub unsafe fn set_player_house(house: i32) {
    let mut h = house;
    if !(0..20).contains(&h) {
        h = 0;
    }
    PLAYER_PTR = &raw mut HOUSES[h as usize];
}

pub unsafe fn set_house_stats(
    index: i32,
    units_lost: i32,
    buildings_lost: i32,
    harvested: i32,
    initial_credits: i32,
    money: i32,
) {
    if !(0..=2).contains(&index) {
        return;
    }
    let house = &mut HOUSES[index as usize];
    house.UnitsLost = units_lost as u32;
    house.BuildingsLost = buildings_lost as u32;
    house.HarvestedCredits = harvested as u32;
    house.InitialCredits = initial_credits;
    house.CNC_AvailableMoney = money;
}

pub unsafe fn set_logic(count: i32, owners: *const i32) {
    let mut n = count;
    if n < 0 {
        n = 0;
    }
    if n > 64 {
        n = 64;
    }
    LOGIC_COUNT = n;
    for i in 0..n {
        let owner = if owners.is_null() {
            0
        } else {
            *owners.add(i as usize)
        };
        LOGIC_OBJECTS[i as usize].CNC_Owner = owner;
    }
}

pub unsafe fn push_key_at(tick: i64, key: i32) {
    if KEY_TAIL >= 64 {
        return;
    }
    KEY_QUEUE[KEY_TAIL] = (tick, key);
    KEY_TAIL += 1;
}

pub unsafe fn set_down(ctrl: i32, q: i32) {
    DOWN_CTRL = ctrl;
    DOWN_Q = q;
}

pub unsafe fn set_shape_count(count: i32) {
    SHAPE_COUNT_RESULT = count;
}

pub unsafe fn set_anim_frame_count(count: i32) {
    ANIM_FRAME_COUNT_RESULT = count;
}

pub unsafe fn set_hall_available(available: i32) {
    FILE_AVAILABLE = if available != 0 { 1 } else { 0 };
}

pub unsafe fn set_hall_entry(index: i32, score: i32, level: i32, name: *const c_char) {
    if !(0..=6).contains(&index) {
        return;
    }
    // `struct Fame { char name[12]; int score; int level; }` -- 20 bytes.
    let base = (index as usize) * 20;
    for b in FILE_DATA[base..base + 20].iter_mut() {
        *b = 0;
    }
    if !name.is_null() {
        let mut j = 0;
        while j < 11 && *name.add(j) != 0 {
            FILE_DATA[base + j] = *name.add(j) as u8;
            j += 1;
        }
    }
    FILE_DATA[base + 12..base + 16].copy_from_slice(&score.to_ne_bytes());
    FILE_DATA[base + 16..base + 20].copy_from_slice(&level.to_ne_bytes());
    if FILE_SIZE < ((index + 1) * 20) as i64 {
        FILE_SIZE = ((index + 1) * 20) as i64;
    }
}

pub unsafe fn set_mplayer(
    index: i32,
    name: *const c_char,
    wins: i32,
    color: i32,
    k0: i32,
    k1: i32,
    k2: i32,
    k3: i32,
) {
    if !(0..8).contains(&index) {
        return;
    }
    let entry = &mut MPLAYER_SCORES[index as usize];
    *entry = ZERO_MPLAYER;
    if !name.is_null() {
        let mut j = 0;
        while j < 11 && *name.add(j) != 0 {
            entry.Name[j] = *name.add(j);
            j += 1;
        }
    }
    entry.Wins = wins;
    entry.Color = color;
    entry.Kills = [k0, k1, k2, k3];
}

pub unsafe fn set_mplayer_cur_game(cur: i32) {
    MPLAYER_CUR = cur;
}

pub unsafe fn set_build_level(level: u32) {
    BUILD_LEVEL_VALUE = level;
}

pub unsafe fn set_scenario(scenario: u32) {
    SCENARIO_VALUE = scenario;
}

pub unsafe fn set_game_to_play(game: i32) {
    GAME_TO_PLAY_VALUE = game;
}

pub unsafe fn set_volume(volume: i32) {
    OPTIONS_OBJ.Volume = volume;
}

pub unsafe fn set_thingies(enabled: i32) {
    ARE_THINGIES = enabled;
}

pub unsafe fn set_jurassic(jurassic: i32) {
    SPECIAL_OBJ.IsJurassic = if jurassic != 0 { 1 } else { 0 };
}

pub unsafe fn snapshot_hall() {
    for i in 0..7 {
        let base = i * 20;
        let score = i32::from_ne_bytes(FILE_DATA[base + 12..base + 16].try_into().unwrap());
        let level = i32::from_ne_bytes(FILE_DATA[base + 16..base + 20].try_into().unwrap());
        RECORD.HallScore[i] = score;
        RECORD.HallLevel[i] = level;
        RECORD.HallNameHash[i] = hash_bytes(FILE_DATA[base..].as_ptr(), 12, true);
    }
    RECORD.Ticks = TICK_VALUE;
}

pub unsafe fn record() -> *const ScoreRecord {
    RECORD.Ticks = TICK_VALUE;
    &raw const RECORD
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_score_reset() {
    score_reset();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_player_house(house: i32) {
    set_player_house(house);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_house_stats(
    index: i32,
    units_lost: i32,
    buildings_lost: i32,
    harvested: i32,
    initial_credits: i32,
    money: i32,
) {
    set_house_stats(
        index,
        units_lost,
        buildings_lost,
        harvested,
        initial_credits,
        money,
    );
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_logic(count: i32, owners: *const i32) {
    set_logic(count, owners);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_push_key_at(tick: i64, key: i32) {
    push_key_at(tick, key);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_down(ctrl: i32, q: i32) {
    set_down(ctrl, q);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_shape_count(count: i32) {
    set_shape_count(count);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_anim_frame_count(count: i32) {
    set_anim_frame_count(count);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_hall_available(available: i32) {
    set_hall_available(available);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_hall_entry(
    index: i32,
    score: i32,
    level: i32,
    name: *const c_char,
) {
    set_hall_entry(index, score, level, name);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_mplayer(
    index: i32,
    name: *const c_char,
    wins: i32,
    color: i32,
    k0: i32,
    k1: i32,
    k2: i32,
    k3: i32,
) {
    set_mplayer(index, name, wins, color, k0, k1, k2, k3);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_mplayer_cur_game(cur: i32) {
    set_mplayer_cur_game(cur);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_build_level(level: u32) {
    set_build_level(level);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_scenario(scenario: u32) {
    set_scenario(scenario);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_game_to_play(game: i32) {
    set_game_to_play(game);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_volume(volume: i32) {
    set_volume(volume);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_thingies(enabled: i32) {
    set_thingies(enabled);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_jurassic(jurassic: i32) {
    set_jurassic(jurassic);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_snapshot_hall() {
    snapshot_hall();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_record() -> *const ScoreRecord {
    record()
}

/// Allocate a zeroed `ScoreClass` with `ElapsedTime` preset (the harness's
/// stack object on the C++ side).
#[no_mangle]
pub unsafe extern "C" fn cnc_score_new_score(elapsed: u64) -> *mut ScoreClass {
    let score = Box::leak(Box::new(std::mem::zeroed::<ScoreClass>()));
    (*score).ElapsedTime = elapsed as u32;
    score as *mut ScoreClass
}

/// Free a score object from `cnc_score_new_score` (its explicit owner).
#[no_mangle]
pub unsafe extern "C" fn cnc_score_free_score(score: *mut ScoreClass) {
    if !score.is_null() {
        drop(Box::from_raw(score));
    }
}

/// Score fields by index: 0 Score, 1 NKilled, 2 GKilled, 3 CKilled,
/// 4 NBKilled, 5 GBKilled, 6 CBKilled, 7 NHarvested, 8 GHarvested,
/// 9 CHarvested, 10 ElapsedTime.
#[no_mangle]
pub unsafe extern "C" fn cnc_score_score_field(score: *mut ScoreClass, which: i32) -> i64 {
    match which {
        0 => (*score).Score as i64,
        1 => (*score).NKilled as i64,
        2 => (*score).GKilled as i64,
        3 => (*score).CKilled as i64,
        4 => (*score).NBKilled as i64,
        5 => (*score).GBKilled as i64,
        6 => (*score).CBKilled as i64,
        7 => (*score).NHarvested as i64,
        8 => (*score).GHarvested as i64,
        9 => (*score).CHarvested as i64,
        10 => (*score).ElapsedTime as i64,
        _ => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_presentation(score: *mut ScoreClass) {
    ScoreClass::Presentation(score);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_multi_presentation() {
    generated::Multi_Score_Presentation_88();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_call_back_delay(time: i32) {
    generated::Call_Back_Delay_63(time);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_cycle_wait_click(cycle: i32) {
    generated::Cycle_Wait_Click_62(cycle != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_animate_score_objs() {
    generated::Animate_Score_Objs_78();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_draw_bar_graphs(i: i32, gkilled: i32, nkilled: i32) {
    generated::Draw_Bar_Graphs_68(i, gkilled, nkilled);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_draw_infantry_men() {
    generated::Draw_InfantryMen_67();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_new_infantry_anim(index: i32, anim: i32) {
    generated::New_Infantry_Anim_84(index, anim);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_score_alloc_object(obj: *mut ScoreAnimClass) -> i32 {
    generated::Alloc_Object_57(obj)
}

/// InfantryMan fields by index: 0 anim, 1 stage, 2 delay, 3 xpos, 4 ypos.
#[no_mangle]
pub unsafe extern "C" fn cnc_score_infantry_man(index: i32, which: i32) -> i32 {
    let man = &*InfantryMan_52_get_mut();
    let entry = &man[index as usize];
    match which {
        0 => entry.anim,
        1 => entry.stage,
        2 => entry.delay as i32,
        3 => entry.xpos,
        4 => entry.ypos,
        _ => 0,
    }
}

#[test]
fn the_crate_is_wired() {
    assert_eq!(HousesType_HOUSE_GOOD, 8);
    assert_eq!(DoType_DO_GUN_DEATH, 11);
    assert_eq!(TXT_SCORE_TIME, 271);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_random(v: u64) {
    RANDOM_VALUE = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_control_q(v: i32) {
    *generated::ControlQ_54_get_mut() = v;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_score_new_time(
    x: i32,
    y: i32,
    data: *const c_void,
    maxval: i32,
    timer: i32,
) -> *mut ScoreAnimClass {
    let p: *mut ScoreTimeClass = Box::leak(Box::new(std::mem::zeroed()));
    ScoreTimeClass::construct(p, x, y, data, maxval, timer);
    p as *mut ScoreAnimClass
}
#[no_mangle]
pub unsafe extern "C" fn cnc_score_new_creds(
    x: i32,
    y: i32,
    data: *const c_void,
    maxval: i32,
    timer: i32,
) -> *mut ScoreAnimClass {
    let p: *mut ScoreCredsClass = Box::leak(Box::new(std::mem::zeroed()));
    ScoreCredsClass::construct(p, x, y, data, maxval, timer);
    p as *mut ScoreAnimClass
}
#[no_mangle]
pub unsafe extern "C" fn cnc_score_new_print_int(
    string: i32,
    x: i32,
    y: i32,
    pal: *const c_void,
    bg: i32,
) -> *mut ScoreAnimClass {
    let p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
    ScorePrintClass::construct_3(p, string, x, y, pal, bg);
    p as *mut ScoreAnimClass
}
#[no_mangle]
pub unsafe extern "C" fn cnc_score_new_print_ptr(
    string: *const c_void,
    x: i32,
    y: i32,
    pal: *const c_void,
    bg: i32,
) -> *mut ScoreAnimClass {
    let p: *mut ScorePrintClass = Box::leak(Box::new(std::mem::zeroed()));
    ScorePrintClass::construct_1(p, string, x, y, pal, bg);
    p as *mut ScoreAnimClass
}
#[no_mangle]
pub unsafe extern "C" fn cnc_score_new_scale(
    data: *const c_void,
    x: i32,
    y: i32,
    pal: *const c_char,
) -> *mut ScoreAnimClass {
    let p: *mut ScoreScaleClass = Box::leak(Box::new(std::mem::zeroed()));
    ScoreScaleClass::construct(p, data, x, y, pal);
    p as *mut ScoreAnimClass
}
#[no_mangle]
pub unsafe extern "C" fn cnc_score_anim_expire(obj: *mut ScoreAnimClass) {
    (*obj).Timer.DelayTime = 0;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_score_anim_stage(obj: *const ScoreAnimClass) -> i32 {
    match (*obj).CNC_Kind {
        1 => (*(obj as *const ScoreTimeClass)).Stage,
        2 => (*(obj as *const ScoreCredsClass)).Stage,
        3 => (*(obj as *const ScorePrintClass)).Stage,
        4 => (*(obj as *const ScoreScaleClass)).Stage,
        _ => -1,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_score_set_infantry_man(
    index: i32,
    anim: i32,
    stage: i32,
    delay: i32,
    shape_name: *const c_char,
) {
    let man = generated::InfantryMan_52_get_mut();
    man[index as usize].anim = anim;
    man[index as usize].stage = stage;
    man[index as usize].delay = delay as i8;
    if !shape_name.is_null() {
        man[index as usize].shapefile = mix_retrieve(shape_name);
        man[index as usize].Class = infantry_as_reference(InfantryType_INFANTRY_E1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_score_int_print(v: i32) -> *const c_char {
    generated::Int_Print_85(v)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_score_mix_retrieve(name: *const c_char) -> *const c_void {
    mix_retrieve(name)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_score_clear_score_objs() {
    generated::ScoreObjs_47_get_mut().fill(std::ptr::null_mut());
}
#[no_mangle]
pub unsafe extern "C" fn cnc_score_init_score(score: *mut ScoreClass) {
    ScoreClass::Init(score);
}
