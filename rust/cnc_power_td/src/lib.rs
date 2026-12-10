//! `PowerClass` / `PowerButtonClass` — `TIBERIANDAWN/POWER.CPP`, translated.
//!
//! The sidebar power bar: the null-state constructor, the resolution-derived
//! geometry of `One_Time`, the `Draw_It` clip windows and shape draws, the
//! `AI` bounce animation toward the desired heights, `Power_Height`'s
//! diminishing-steps curve, the `Refresh_Cells` sidebar intercept and the
//! power button's help text — 187 own live lines.
//!
//! **The closure is de-virtualised in `cpp/extracted/power_td/`.** `RadarClass`
//! is flattened to the five qualified base calls (`POWER.CPP`),
//! `DisplayClass::Flag_To_Redraw` is reached through the chain, `GadgetClass`
//! is the nested `PowerButtonClass`'s base (its constructor and the `Action`
//! pass-through), `HouseClass` carries `Power`/`Drain`/`Power_Fraction`
//! (`HOUSE.CPP:4669-4680`), and `Map` is the reached
//! `IsSidebarActive`/`RadWidth`/`RadY`/`RadHeight` surface of the
//! `MouseClass : HelpClass : TabClass : SidebarClass : PowerClass :
//! RadarClass : DisplayClass` chain. cpp2rust emits no base markers for that
//! shape, so `tools/patch_power_td_output.py` flattens the button's field
//! prefix, restores its shipped constructor state, consumes the lowered
//! globals and routes the stub-defined recorders.
//!
//! **Shipped values, read off the Tiberian Dawn headers:**
//!
//! * `POWER_STEP_LEVEL` 100, `POWER_STEP_FACTOR` 6 (`POWER.H`'s enum);
//! * `REFRESH_SIDEBAR` 32766 (`DEFINES.H:280`), `CELL` `short`
//!   (`DEFINES.H:1649`);
//! * `TXT_POWER_OUTPUT` 682, `TXT_POWER_OUTPUT_LOW` 683
//!   (`CONQUER.H:698-699`), `CC_GREEN` 3 (`DEFINES.H:2810`);
//! * `WINDOW_MAIN` 0, `WINDOW_CUSTOM` 6, `WINDOWX` 0 … `WINDOWHEIGHT` 3
//!   (`DEFINES.H:2054-2063` / `WIN32LIB/WW_WIN.H:61-64`); `WindowList` is
//!   `int [8][8]` (`WW_WIN.H:72`);
//! * `SHAPE_NORMAL` 0, `SHAPE_WIN_REL` 0x10 (`WIN32LIB/SHAPE.H:66-71`);
//! * the nested button's constructor flag set
//!   `LEFTPRESS|LEFTRELEASE|LEFTHELD|LEFTUP|RIGHTPRESS`
//!   = 0x1F with the sticky OR (`POWER.H:64`, `GADGET.CPP:95-113`);
//! * the `_modtable` bounce table `{0,-1,0,1,0,-1,-2,-1,0,1,2,1,0}`
//!   (`POWER.CPP`'s `Draw_It`).
//!
//! The display layer (`SeenBuff`'s width/height, `LogicPage`'s lock), the
//! shape lookups, the renderer, the clip window and the help/mouse recorders
//! are closure inputs, deterministic and recorded, exactly as the
//! differential harness's fixed shims are. The bar's own arithmetic — the
//! geometry, the bounce animation, `Power_Height`'s curve and the color
//! rule — stays verbatim.
//!
//! The record layout is repeated verbatim in
//! `cpp/extracted/power_td/powerstub.cpp` and
//! `cpp/harness/power_td_diff.cpp`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::c_void;
use std::ptr::null_mut;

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

    impl PowerClass {
        /// The translated members are private to the module; the parity
        /// tests drive them through these pass-throughs.
        pub unsafe fn one_time_public(&mut self) {
            self.One_Time()
        }
        pub unsafe fn init_clear_public(&mut self) {
            self.Init_Clear()
        }
        pub unsafe fn draw_it_public(&mut self, complete: bool) {
            self.Draw_It(complete)
        }
        pub unsafe fn ai_public(&mut self, input: i32, x: i32, y: i32) {
            let mut inp: i32 = input;
            self.AI(&mut inp, x, y)
        }
        pub unsafe fn refresh_cells_public(&mut self, cell: i16, list: *const i16) {
            self.Refresh_Cells(cell, list)
        }
        pub unsafe fn power_height_public(&mut self, value: i32) -> i32 {
            PowerClass::Power_Height(self as *mut Self, value)
        }

        /// `PowerClass::PowerClass` (`POWER.CPP:60-72`): the null state.
        pub unsafe fn construct_public(&mut self) {
            self.IsToRedraw = 0;
            self.RecordedDrain = -1;
            self.RecordedPower = -1;
            self.DesiredDrainHeight = 0;
            self.DesiredPowerHeight = 0;
            self.DrainHeight = 0;
            self.PowerHeight = 0;
            self.PowerBounce = 0;
            self.DrainBounce = 0;
            self.DrainDir = 0;
            self.PowerDir = 0;
        }

        /// `Init_Clear`/`One_Time`/`AI` resolve the shipped private state;
        /// the parity tests read it back in shipped field order.
        pub fn state(&self) -> [i32; 12] {
            [
                self.IsToRedraw as i32,
                self.RecordedDrain,
                self.RecordedPower,
                self.DesiredDrainHeight,
                self.DesiredPowerHeight,
                self.DrainHeight,
                self.PowerHeight,
                self.DrainBounce,
                self.PowerBounce,
                self.DrainDir as i32,
                self.PowerDir as i32,
                self.PowHeight,
            ]
        }

        /// The `One_Time` geometry, in shipped field order.
        pub fn geometry(&self) -> [i32; 6] {
            [
                self.PowX,
                self.PowY,
                self.PowWidth,
                self.PowHeight,
                self.PowLineSpace,
                self.PowLineWidth,
            ]
        }
    }

    /// The lowered static button's shipped `Action`, driven by the parity
    /// tests through this pass-through.
    pub unsafe fn power_button_action_public(flags: u32, key: i32) -> i32 {
        let btn = PowerButton_5_get() as *const PowerClass_PowerButtonClass
            as *mut PowerClass_PowerButtonClass;
        let mut key_value: i32 = key;
        (*btn).Action(flags, &mut key_value)
    }
}

pub use generated::*;

// ---------------------------------------------------------------------------
// Closure state. The types come from the translation; the values are the
// shipped defaults or the deterministic closure shims (mirrored one for one
// in `powerstub.cpp`).
// ---------------------------------------------------------------------------

pub static mut SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {};

pub static mut LOGIC_PAGE: *mut GraphicViewPortClass = null_mut();

pub static mut WINDOW_LIST: [[i32; 8]; 8] = [[0; 8]; 8];

pub static mut THE_PLAYER: HouseClass = HouseClass { Power: 0, Drain: 0 };
pub static mut PLAYER_PTR: *mut HouseClass = std::ptr::addr_of_mut!(THE_PLAYER);

pub static mut MAP: MouseClass = MouseClass {
    IsSidebarActive: 0,
    RadWidth: 0,
    RadY: 0,
    RadHeight: 0,
};

// The power bar's own statics (`POWER.CPP:37-41`), lowered to OnceLocks by
// the translation; the recorder's shape-identity bookkeeping mirrors
// `powerstub.cpp`'s `MixShapePtr`/`HiresShapePtr`.
static mut SCREEN_WIDTH: i32 = 320;
static mut SCREEN_HEIGHT: i32 = 200;
static mut LOCK_SUCCEEDS: i32 = 1;
static mut SHAPE_SLOT: usize = 0;
static mut SHAPE_BUF: [u8; 256] = [0; 256];
static mut MIX_SHAPE_PTR: *const c_void = null_mut();
static mut HIRES_SHAPE_PTR: *const c_void = null_mut();

/// The dialog's class instance the entry point drives.
pub static mut POWER: PowerClass = unsafe { std::mem::zeroed() };

// ---------------------------------------------------------------------------
// The differential record. Layout repeated verbatim in `powerstub.cpp`
// (`CNC_Power_Record`) and `cpp/harness/power_td_diff.cpp`.
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_Power_Record {
    pub BaseCalls: i32,
    pub BaseKind: [i32; 64],
    pub BaseA: [i32; 64],
    pub BaseB: [i32; 64],
    pub BaseC: [i32; 64],
    pub BaseCell: [i32; 64],

    pub RedrawCalls: i32,
    pub RedrawComplete: [i32; 32],

    pub MouseShapeCalls: i32,
    pub MouseShape: [i32; 8],

    pub HelpCalls: i32,
    pub HelpText: [i32; 16],
    pub HelpX: [i32; 16],
    pub HelpY: [i32; 16],
    pub HelpColor: [i32; 16],

    pub ActionCalls: i32,
    pub ActionFlags: [i32; 16],
    pub ActionKey: [i32; 16],
    pub ActionRet: [i32; 16],

    pub RetrieveCalls: i32,
    pub RetrieveWhich: [i32; 16],
    pub RetrieveName: [i32; 16],

    pub LockCalls: i32,
    pub LockResult: [i32; 32],

    pub UnlockCalls: i32,

    pub DrawCalls: i32,
    pub DrawWhich: [i32; 32],
    pub DrawShapeNum: [i32; 32],
    pub DrawX: [i32; 32],
    pub DrawY: [i32; 32],
    pub DrawWindow: [i32; 32],
    pub DrawFlags: [i32; 32],
}

pub static mut RECORD: CNC_Power_Record = unsafe { std::mem::zeroed() };

// ---------------------------------------------------------------------------
// The closure recorders, one for one with the C++ TU.
// ---------------------------------------------------------------------------

pub unsafe fn rec_base(kind: i32, complete: i32, x: i32, y: i32, cell: i32) {
    let i = RECORD.BaseCalls;
    if i < 64 {
        RECORD.BaseKind[i as usize] = kind;
        RECORD.BaseA[i as usize] = complete;
        RECORD.BaseB[i as usize] = x;
        RECORD.BaseC[i as usize] = y;
        RECORD.BaseCell[i as usize] = cell;
    }
    RECORD.BaseCalls += 1;
}

pub unsafe fn rec_redraw(complete: i32) {
    let i = RECORD.RedrawCalls;
    if i < 32 {
        RECORD.RedrawComplete[i as usize] = complete;
    }
    RECORD.RedrawCalls += 1;
}

pub unsafe fn rec_mouse_shape(mouse: i32) -> bool {
    if RECORD.MouseShapeCalls < 8 {
        RECORD.MouseShape[RECORD.MouseShapeCalls as usize] = mouse;
    }
    RECORD.MouseShapeCalls += 1;
    true
}

pub unsafe fn rec_help(text: i32, x: i32, y: i32, color: i32) {
    let i = RECORD.HelpCalls;
    if i < 16 {
        RECORD.HelpText[i as usize] = text;
        RECORD.HelpX[i as usize] = x;
        RECORD.HelpY[i as usize] = y;
        RECORD.HelpColor[i as usize] = color;
    }
    RECORD.HelpCalls += 1;
}

pub unsafe fn rec_action(flags: u32, key: i32) -> i32 {
    let i = RECORD.ActionCalls;
    if i < 16 {
        RECORD.ActionFlags[i as usize] = flags as i32;
        RECORD.ActionKey[i as usize] = key;
        RECORD.ActionRet[i as usize] = if flags != 0 { 1 } else { 0 };
    }
    RECORD.ActionCalls += 1;
    if flags != 0 {
        1
    } else {
        0
    }
}

pub unsafe fn rec_retrieve(which: i32, name: i32) {
    let i = RECORD.RetrieveCalls;
    if i < 16 {
        RECORD.RetrieveWhich[i as usize] = which;
        RECORD.RetrieveName[i as usize] = name;
    }
    RECORD.RetrieveCalls += 1;
}

pub unsafe fn rec_lock(locked: i32) {
    let i = RECORD.LockCalls;
    if i < 32 {
        RECORD.LockResult[i as usize] = locked;
    }
    RECORD.LockCalls += 1;
}

pub unsafe fn rec_unlock() {
    RECORD.UnlockCalls += 1;
}

pub unsafe fn rec_draw(which: i32, shapenum: i32, x: i32, y: i32, window: i32, flags: i32) {
    let i = RECORD.DrawCalls;
    if i < 32 {
        RECORD.DrawWhich[i as usize] = which;
        RECORD.DrawShapeNum[i as usize] = shapenum;
        RECORD.DrawX[i as usize] = x;
        RECORD.DrawY[i as usize] = y;
        RECORD.DrawWindow[i as usize] = window;
        RECORD.DrawFlags[i as usize] = flags;
    }
    RECORD.DrawCalls += 1;
}

// --- the shape fixtures and lookups ----------------------------------------

pub unsafe fn mix_retrieve(filename: *const std::ffi::c_char) -> *const c_void {
    let name = std::ffi::CStr::from_ptr(filename).to_bytes();
    let mut code = 2;
    if name == b"POWER.SHP" {
        code = 0;
    } else if name == b"HPOWER.SHP" {
        code = 1;
    }
    rec_retrieve(0, code);
    MIX_SHAPE_PTR = (*std::ptr::addr_of_mut!(SHAPE_BUF))
        .as_ptr()
        .add(SHAPE_SLOT) as *const c_void;
    SHAPE_SLOT += 16;
    MIX_SHAPE_PTR
}

pub unsafe fn hires_retrieve(_name: *const std::ffi::c_char) -> *const c_void {
    rec_retrieve(1, 2);
    HIRES_SHAPE_PTR = (*std::ptr::addr_of_mut!(SHAPE_BUF))
        .as_ptr()
        .add(SHAPE_SLOT) as *const c_void;
    SHAPE_SLOT += 16;
    HIRES_SHAPE_PTR
}

/// `CC_Draw_Shape` (`FUNCTION.H:360`), recorded with the shape identity the
/// two lookups handed out — the same pointer-compare `powerstub.cpp` does.
pub unsafe fn rec_draw_shape(
    shapefile: *const c_void,
    shapenum: i32,
    x: i32,
    y: i32,
    window: u8,
    flags: u16,
) {
    let mut which = 0;
    if shapefile == HIRES_SHAPE_PTR {
        which = 2;
    } else if shapefile == MIX_SHAPE_PTR {
        which = 1;
    }
    rec_draw(which, shapenum, x, y, window as i32, flags as i32);
}

/// `JSHELL.H:135`'s shipped clamp.
pub unsafe fn bound(original: i32, min: i32, max: i32) -> i32 {
    if original < min {
        return min;
    }
    if original > max {
        return max;
    }
    original
}

/// `CONQUER.CPP:4205-4207`, verbatim over the SeenBuff shim.
pub unsafe fn get_resolution_factor() -> i32 {
    if SCREEN_WIDTH == 320 {
        0
    } else {
        1
    }
}

/// `HOUSE.CPP:4669-4680`, the shipped branches.
pub unsafe fn power_fraction() -> i32 {
    let house = &*PLAYER_PTR;
    if house.Power != 0 {
        if house.Drain != 0 {
            (house.Power << 8) / house.Drain
        } else {
            0x0100
        }
    } else {
        0
    }
}

// The narrowed display surface: `GraphicViewPortClass` is empty in the
// translation; the members the unit reaches are these inherent methods
// (`GBUFFER.H:229` / `JSHELL.H`), recorded one for one with `powerstub.cpp`.

impl GraphicViewPortClass {
    pub unsafe fn Get_Width(_this: *mut Self) -> i32 {
        SCREEN_WIDTH
    }
    pub unsafe fn Get_Height(_this: *mut Self) -> i32 {
        SCREEN_HEIGHT
    }
    pub unsafe fn Lock(_this: *mut Self) -> bool {
        rec_lock(LOCK_SUCCEEDS);
        LOCK_SUCCEEDS != 0
    }
    pub unsafe fn Unlock(_this: *mut Self) -> bool {
        rec_unlock();
        true
    }
}

// ---------------------------------------------------------------------------
// The typed C ABI the differential harness (and any embedder) drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_power_td_record() -> *const CNC_Power_Record {
    std::ptr::addr_of!(RECORD)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_td_record_reset() {
    RECORD = std::mem::zeroed();
    WINDOW_LIST = [[0; 8]; 8];
    SCREEN_WIDTH = 320;
    SCREEN_HEIGHT = 200;
    LOCK_SUCCEEDS = 1;
    SHAPE_SLOT = 0;
    MIX_SHAPE_PTR = null_mut();
    HIRES_SHAPE_PTR = null_mut();
    (*std::ptr::addr_of_mut!(MAP)).IsSidebarActive = 0;
    (*std::ptr::addr_of_mut!(MAP)).RadWidth = 0;
    (*std::ptr::addr_of_mut!(MAP)).RadY = 0;
    (*std::ptr::addr_of_mut!(MAP)).RadHeight = 0;
    (*std::ptr::addr_of_mut!(THE_PLAYER)).Power = 0;
    (*std::ptr::addr_of_mut!(THE_PLAYER)).Drain = 0;
    let power = std::ptr::addr_of_mut!(POWER);
    (*power) = std::mem::zeroed();
    (*power).construct_public();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_td_set_screen(width: i32, height: i32) {
    SCREEN_WIDTH = width;
    SCREEN_HEIGHT = height;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_td_set_lock(value: i32) {
    LOCK_SUCCEEDS = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_td_set_sidebar(active: i32) {
    (*std::ptr::addr_of_mut!(MAP)).IsSidebarActive = if active != 0 { 1 } else { 0 };
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_td_set_map(radwidth: i32, rady: i32, radheight: i32) {
    (*std::ptr::addr_of_mut!(MAP)).RadWidth = radwidth;
    (*std::ptr::addr_of_mut!(MAP)).RadY = rady;
    (*std::ptr::addr_of_mut!(MAP)).RadHeight = radheight;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_td_set_house(power: i32, drain: i32) {
    (*std::ptr::addr_of_mut!(THE_PLAYER)).Power = power;
    (*std::ptr::addr_of_mut!(THE_PLAYER)).Drain = drain;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_td_window_get() -> *const i32 {
    std::ptr::addr_of!(WINDOW_LIST).cast()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_td_construct() -> *mut PowerClass {
    std::ptr::addr_of_mut!(POWER)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_td_one_time() {
    (*std::ptr::addr_of_mut!(POWER)).one_time_public()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_td_init_clear() {
    (*std::ptr::addr_of_mut!(POWER)).init_clear_public()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_td_draw_it(complete: i32) {
    (*std::ptr::addr_of_mut!(POWER)).draw_it_public(complete != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_td_ai(input: i32, x: i32, y: i32) {
    (*std::ptr::addr_of_mut!(POWER)).ai_public(input, x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_td_refresh_cells(cell: i16, cell_list: *const i16) {
    (*std::ptr::addr_of_mut!(POWER)).refresh_cells_public(cell, cell_list)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_td_power_height(value: i32) -> i32 {
    (*std::ptr::addr_of_mut!(POWER)).power_height_public(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_td_power_button_action(flags: u32, key: i32) -> i32 {
    power_button_action_public(flags, key)
}
