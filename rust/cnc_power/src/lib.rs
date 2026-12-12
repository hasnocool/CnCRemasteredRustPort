//! `PowerClass` / `PowerButtonClass` — `REDALERT/POWER.CPP`, translated.
//!
//! The sidebar power bar: the null-state constructor initialiser list, the
//! fixed `One_Time` geometry, the `Draw_It` gates, flash remap, filled region
//! and shape draws, the `AI` bounce animation toward the desired heights,
//! `Power_Height`'s diminishing-steps curve, the `Refresh_Cells` sidebar
//! intercept, the power button's help text and `Flash_Power` — 189 own live
//! lines.
//!
//! **The closure is de-virtualised in `cpp/extracted/power/`.** `RadarClass`
//! is flattened to the five qualified base calls and `Flag_To_Redraw`
//! (`POWER.CPP`), `GadgetClass` is the nested `PowerButtonClass`'s base (its
//! constructor, `Action` pass-through and the static colour scheme),
//! `HouseClass` carries `Power`/`Drain`/`Power_Fraction`
//! (`HOUSE.CPP:4669-4680`), `MFCD` is the narrowed `MixFileClass::Retrieve`,
//! and `Map` is the reached `IsSidebarActive`/`FadingRed`/
//! `Override_Mouse_Shape`/`Help_Text` surface of the
//! `MouseClass : HelpClass : TabClass : SidebarClass : PowerClass :
//! RadarClass : DisplayClass` chain. cpp2rust emits no base markers for that
//! shape, so `tools/patch_power_output.py` flattens the button's field
//! prefix, restores its shipped constructor state, consumes the lowered
//! extern globals and routes the stub-defined recorders.
//!
//! **Shipped values, read off the Red Alert headers:**
//!
//! * `POWER_STEP_LEVEL` 100, `POWER_STEP_FACTOR` 5 (`POWER.H`'s enum);
//! * `POWER_X` 240 (`10*ICON_PIXEL_W`, `DISPLAY.H:42`), `POWER_Y` 97,
//!   `POWER_HEIGHT` 80, `POWER_WIDTH` 8, `POWER_LINE_SPACE` 5,
//!   `POWER_LINE_WIDTH` 3, `RESFACTOR` 1 (`WIN32` off, `DEFINES.H:222-226`);
//! * `REFRESH_SIDEBAR` 32766 (`DEFINES.H:280`), `CELL` `short`
//!   (`DEFINES.H:1649`);
//! * `TXT_POWER_OUTPUT` 682, `TXT_POWER_OUTPUT_LOW` 683
//!   (`CONQUER.H:698-699`); the grey scheme's `Color` is 0
//!   (`GADGET.CPP:83-84`, `_GreyScheme = {15}`);
//! * `WINDOW_MAIN` 0, `WINDOW_CUSTOM` 6 (`DEFINES.H:2054-2063`);
//! * `SHAPE_NORMAL` 0, `SHAPE_WIN_REL` 0x10, `SHAPE_FADING` 0x100
//!   (`WIN32LIB/SHAPE.H:66-73`);
//! * `TICKS_PER_SECOND` 15 (`DEFINES.H:3123`);
//! * the nested button's constructor flag set
//!   `LEFTPRESS|LEFTRELEASE|LEFTHELD|LEFTUP|RIGHTPRESS` = 0x1F with the
//!   sticky OR (`POWER.H:64`, `GADGET.CPP:95-113`);
//! * the `_modtable` bounce table `{0,-1,0,1,0,-1,-2,-1,0,1,2,1,0}`
//!   (`POWER.CPP`'s `Draw_It`).
//!
//! The display layer (`LogicPage`'s lock, filled rectangles), the shape
//! lookups, the renderer and the help/mouse recorders are closure inputs,
//! deterministic and recorded, exactly as the differential harness's fixed
//! shims are. The bar's own arithmetic stays verbatim.
//!
//! The record layout is repeated verbatim in
//! `cpp/extracted/power/powerstub.cpp` and `cpp/harness/power_diff.cpp`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, c_void};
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
        pub unsafe fn flash_power_public(&mut self) {
            PowerClass::Flash_Power(self as *mut Self)
        }
        pub unsafe fn set_flash_timer_public(&mut self, value: u32) {
            self.FlashTimer = value;
        }

        /// `PowerClass::PowerClass` (`POWER.CPP:70-85`): the initialiser
        /// list, which cpp2rust drops because it has no body.
        pub unsafe fn construct_public(&mut self) {
            self.set_IsToRedraw(0);
            self.set_IsActive(0);
            self.FlashTimer = 0;
            self.RecordedDrain = -1;
            self.RecordedPower = -1;
            self.DesiredDrainHeight = 0;
            self.DesiredPowerHeight = 0;
            self.DrainHeight = 0;
            self.PowerHeight = 0;
            self.DrainBounce = 0;
            self.PowerBounce = 0;
            self.PowerDir = 0;
            self.DrainDir = 0;
        }

        /// `Init_Clear`/`One_Time`/`AI` resolve the shipped private state;
        /// the parity tests read it back in shipped field order.
        pub fn state(&self) -> [i32; 13] {
            [
                self.get_IsToRedraw() as i32,
                self.get_IsActive() as i32,
                self.FlashTimer as i32,
                self.RecordedDrain,
                self.RecordedPower,
                self.DesiredDrainHeight,
                self.DesiredPowerHeight,
                self.DrainHeight,
                self.PowerHeight,
                self.DrainBounce,
                self.PowerBounce,
                self.PowerDir as i32,
                self.DrainDir as i32,
            ]
        }

        /// The `One_Time` geometry the button carries, in shipped order.
        pub fn button_geometry() -> [i32; 4] {
            unsafe {
                let btn = PowerButton_4_get() as *const PowerClass_PowerButtonClass;
                [(*btn).X, (*btn).Y, (*btn).Width, (*btn).Height]
            }
        }

        /// The two static shape pointers `One_Time` fetched.
        pub fn shapes() -> [*const c_void; 2] {
            unsafe { [*PowerShape_5_get(), *PowerBarShape_6_get()] }
        }
    }

    /// The lowered static button's shipped `Action`, driven by the parity
    /// tests through this pass-through.
    pub unsafe fn power_button_action_public(flags: u32, key: i32) -> i32 {
        let btn = PowerButton_4_get_mut() as *mut PowerClass_PowerButtonClass;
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

pub static mut LOGIC_PAGE: *mut GraphicViewPortClass = null_mut();

pub static mut FADING_RED: [u8; 256] = [0; 256];

pub static mut LOCK_SUCCEEDS: i32 = 1;

pub static mut THE_PLAYER: HouseClass = HouseClass { Power: 0, Drain: 0 };
pub static mut PLAYER_PTR: *mut HouseClass = std::ptr::addr_of_mut!(THE_PLAYER);

pub static mut MAP: MouseClass = MouseClass { IsSidebarActive: 0 };

// The recorder's shape-identity bookkeeping mirrors `powerstub.cpp`'s
// `BarShapePtr`/`MarkerShapePtr`.
static mut SHAPE_SLOT: usize = 0;
static mut SHAPE_BUF: [u8; 256] = [0; 256];
static mut BAR_SHAPE_PTR: *const c_void = null_mut();
static mut MARKER_SHAPE_PTR: *const c_void = null_mut();

/// The class instance the entry points drive.
pub static mut POWER: PowerClass = unsafe { std::mem::zeroed() };

// ---------------------------------------------------------------------------
// The differential record. Layout repeated verbatim in `powerstub.cpp`
// (`CNC_Power_Record`) and `cpp/harness/power_diff.cpp`.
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
    pub DrawFading: [i32; 32],

    pub FillCalls: i32,
    pub FillX1: [i32; 32],
    pub FillY1: [i32; 32],
    pub FillX2: [i32; 32],
    pub FillY2: [i32; 32],
    pub FillColor: [i32; 32],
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

pub unsafe fn rec_mouse_shape(mouse: MouseType, _wwsmall: bool) -> bool {
    if RECORD.MouseShapeCalls < 8 {
        RECORD.MouseShape[RECORD.MouseShapeCalls as usize] = mouse as i32;
    }
    RECORD.MouseShapeCalls += 1;
    true
}

pub unsafe fn rec_help(text: i32, x: i32, y: i32, color: i32, _quick: bool, _cost: i32) {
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

pub unsafe fn rec_lock(locked: i32) -> bool {
    let i = RECORD.LockCalls;
    if i < 32 {
        RECORD.LockResult[i as usize] = locked;
    }
    RECORD.LockCalls += 1;
    locked != 0
}

pub unsafe fn rec_unlock() -> bool {
    RECORD.UnlockCalls += 1;
    true
}

pub unsafe fn fill_rect(x1: i32, y1: i32, x2: i32, y2: i32, color: u8) {
    let i = RECORD.FillCalls;
    if i < 32 {
        RECORD.FillX1[i as usize] = x1;
        RECORD.FillY1[i as usize] = y1;
        RECORD.FillX2[i as usize] = x2;
        RECORD.FillY2[i as usize] = y2;
        RECORD.FillColor[i as usize] = color as i32;
    }
    RECORD.FillCalls += 1;
}

/// The shape identity the lookup handed out, recorded without a display.
pub unsafe fn rec_draw_shape(
    shapefile: *const c_void,
    shapenum: i32,
    x: i32,
    y: i32,
    window: WindowNumberType,
    flags: u16,
    fadingdata: *const c_void,
) {
    let mut which = 0;
    if shapefile == BAR_SHAPE_PTR {
        which = 1;
    } else if shapefile == MARKER_SHAPE_PTR {
        which = 2;
    }
    let mut fading = 0;
    if !fadingdata.is_null()
        && fadingdata == (*std::ptr::addr_of_mut!(FADING_RED)).as_ptr() as *const c_void
    {
        fading = 1;
    }
    let i = RECORD.DrawCalls;
    if i < 32 {
        RECORD.DrawWhich[i as usize] = which;
        RECORD.DrawShapeNum[i as usize] = shapenum;
        RECORD.DrawX[i as usize] = x;
        RECORD.DrawY[i as usize] = y;
        RECORD.DrawWindow[i as usize] = window as i32;
        RECORD.DrawFlags[i as usize] = flags as i32;
        RECORD.DrawFading[i as usize] = fading;
    }
    RECORD.DrawCalls += 1;
}

/// `MFCD::Retrieve`: record the name and hand out a stable shape pointer.
pub unsafe fn mfcd_retrieve(filename: *const c_char) -> *const c_void {
    let name_bytes = std::ffi::CStr::from_ptr(filename).to_bytes();
    let mut name = 2;
    if name_bytes == b"POWER.SHP" {
        name = 0;
    } else if name_bytes == b"POWERBAR.SHP" {
        name = 1;
    }
    rec_retrieve(0, name);
    let shape = (*std::ptr::addr_of_mut!(SHAPE_BUF))
        .as_ptr()
        .add(SHAPE_SLOT) as *const c_void;
    SHAPE_SLOT += 16;
    if name == 0 {
        MARKER_SHAPE_PTR = shape;
    } else if name == 1 {
        BAR_SHAPE_PTR = shape;
    }
    shape
}

/// `GADGET.H:157`'s static accessor; `GADGET.CPP:83-84`'s `_GreyScheme = {15}`
/// has `Color` 0.
pub fn grey_scheme_color() -> i32 {
    0
}

/// `JSHELL.H:135`'s shipped clamp.
pub fn bound(original: i32, min: i32, max: i32) -> i32 {
    if original < min {
        return min;
    }
    if original > max {
        return max;
    }
    original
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

// ---------------------------------------------------------------------------
// The typed C ABI the differential harness (and any embedder) drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_power_record() -> *const CNC_Power_Record {
    std::ptr::addr_of!(RECORD)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_record_reset() {
    RECORD = std::mem::zeroed();
    FADING_RED = [0; 256];
    LOCK_SUCCEEDS = 1;
    SHAPE_SLOT = 0;
    BAR_SHAPE_PTR = null_mut();
    MARKER_SHAPE_PTR = null_mut();
    (*std::ptr::addr_of_mut!(MAP)).IsSidebarActive = 0;
    (*std::ptr::addr_of_mut!(THE_PLAYER)).Power = 0;
    (*std::ptr::addr_of_mut!(THE_PLAYER)).Drain = 0;
    let power = std::ptr::addr_of_mut!(POWER);
    (*power) = std::mem::zeroed();
    (*power).construct_public();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_set_lock(value: i32) {
    LOCK_SUCCEEDS = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_set_flash_timer(value: u32) {
    (*std::ptr::addr_of_mut!(POWER)).set_flash_timer_public(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_set_sidebar(active: i32) {
    (*std::ptr::addr_of_mut!(MAP)).IsSidebarActive = if active != 0 { 1 } else { 0 };
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_set_house(power: i32, drain: i32) {
    (*std::ptr::addr_of_mut!(THE_PLAYER)).Power = power;
    (*std::ptr::addr_of_mut!(THE_PLAYER)).Drain = drain;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_construct() -> *mut PowerClass {
    std::ptr::addr_of_mut!(POWER)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_one_time() {
    (*std::ptr::addr_of_mut!(POWER)).one_time_public()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_init_clear() {
    (*std::ptr::addr_of_mut!(POWER)).init_clear_public()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_draw_it(complete: i32) {
    (*std::ptr::addr_of_mut!(POWER)).draw_it_public(complete != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_ai(input: i32, x: i32, y: i32) {
    (*std::ptr::addr_of_mut!(POWER)).ai_public(input, x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_refresh_cells(cell: i16, cell_list: *const i16) {
    (*std::ptr::addr_of_mut!(POWER)).refresh_cells_public(cell, cell_list)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_power_height(value: i32) -> i32 {
    (*std::ptr::addr_of_mut!(POWER)).power_height_public(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_flash_power() {
    (*std::ptr::addr_of_mut!(POWER)).flash_power_public()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_power_power_button_action(flags: u32, key: i32) -> i32 {
    power_button_action_public(flags, key)
}
