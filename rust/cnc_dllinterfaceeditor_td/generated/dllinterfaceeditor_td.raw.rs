extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type HousesType = libc::c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_JP: HousesType = 3;
pub const HousesType_HOUSE_MULTI1: HousesType = 4;
pub const HousesType_HOUSE_MULTI2: HousesType = 5;
pub const HousesType_HOUSE_MULTI3: HousesType = 6;
pub const HousesType_HOUSE_MULTI4: HousesType = 7;
pub const HousesType_HOUSE_MULTI5: HousesType = 8;
pub const HousesType_HOUSE_MULTI6: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type ScenarioPlayerEnum = libc::c_char;
pub const ScenarioPlayerEnum_SCEN_PLAYER_NONE: ScenarioPlayerEnum = -1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_GDI: ScenarioPlayerEnum = 0;
pub const ScenarioPlayerEnum_SCEN_PLAYER_NOD: ScenarioPlayerEnum = 1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_JP: ScenarioPlayerEnum = 2;
pub const ScenarioPlayerEnum_SCEN_PLAYER_2PLAYER: ScenarioPlayerEnum = 3;
pub const ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER: ScenarioPlayerEnum = 4;
pub const ScenarioPlayerEnum_SCEN_PLAYER_COUNT: ScenarioPlayerEnum = 5;
pub const ScenarioPlayerEnum_SCEN_PLAYER_FIRST: ScenarioPlayerEnum = 0;
pub type ScenarioDirEnum = libc::c_char;
pub const ScenarioDirEnum_SCEN_DIR_NONE: ScenarioDirEnum = -1;
pub const ScenarioDirEnum_SCEN_DIR_EAST: ScenarioDirEnum = 0;
pub const ScenarioDirEnum_SCEN_DIR_WEST: ScenarioDirEnum = 1;
pub const ScenarioDirEnum_SCEN_DIR_COUNT: ScenarioDirEnum = 2;
pub const ScenarioDirEnum_SCEN_DIR_FIRST: ScenarioDirEnum = 0;
pub type ScenarioVarEnum = libc::c_char;
pub const ScenarioVarEnum_SCEN_VAR_NONE: ScenarioVarEnum = -1;
pub const ScenarioVarEnum_SCEN_VAR_A: ScenarioVarEnum = 0;
pub const ScenarioVarEnum_SCEN_VAR_B: ScenarioVarEnum = 1;
pub const ScenarioVarEnum_SCEN_VAR_C: ScenarioVarEnum = 2;
pub const ScenarioVarEnum_SCEN_VAR_D: ScenarioVarEnum = 3;
pub const ScenarioVarEnum_SCEN_VAR_COUNT: ScenarioVarEnum = 4;
pub const ScenarioVarEnum_SCEN_VAR_LOSE: ScenarioVarEnum = 5;
pub const ScenarioVarEnum_SCEN_VAR_FIRST: ScenarioVarEnum = 0;
pub type GameEnum = u8;
pub const GameEnum_GAME_NORMAL: GameEnum = 0;
pub const GameEnum_GAME_MODEM: GameEnum = 1;
pub const GameEnum_GAME_NULL_MODEM: GameEnum = 2;
pub const GameEnum_GAME_IPX: GameEnum = 3;
pub const GameEnum_GAME_INTERNET: GameEnum = 4;
pub const GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 5;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 7;
pub type WindowListIndex = u32;
pub const WindowListIndex_WINDOWX: WindowListIndex = 0;
pub const WindowListIndex_WINDOWY: WindowListIndex = 1;
pub const WindowListIndex_WINDOWWIDTH: WindowListIndex = 2;
pub const WindowListIndex_WINDOWHEIGHT: WindowListIndex = 3;
pub const WindowListIndex_WINDOWFCOL: WindowListIndex = 4;
pub const WindowListIndex_WINDOWBCOL: WindowListIndex = 5;
pub const WindowListIndex_WINDOWCURSORX: WindowListIndex = 6;
pub const WindowListIndex_WINDOWCURSORY: WindowListIndex = 7;
pub type MemoryFlagType = u32;
pub const MemoryFlagType_MEM_NORMAL: MemoryFlagType = 0;
pub const MemoryFlagType_MEM_NEW: MemoryFlagType = 1;
pub const MemoryFlagType_MEM_CLEAR: MemoryFlagType = 2;
pub const MemoryFlagType_MEM_REAL: MemoryFlagType = 4;
pub const MemoryFlagType_MEM_TEMP: MemoryFlagType = 8;
pub const MemoryFlagType_MEM_LOCK: MemoryFlagType = 16;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct tagSAFEARRAYBOUND {
    pub lLbound: i32,
    pub cElements: u32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct tagSAFEARRAY {
    pub vt: u16,
    pub dims: u32,
    pub cElements: u32,
    pub data: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CCFileClass {
    pub Filename: *const libc::c_char,
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Filename).write(std::ptr::null());
        (*this).Filename = filename;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileCtorCount_24)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileLastName_25))[(0) as usize] =
            (0 as libc::c_char);
        if !(filename).is_null() {
            (unsafe {
                let ___dest: *mut libc::c_char =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileLastName_25))
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize);
                strncpy_26(___dest, filename, ___n)
            });
        }
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Filename).write(std::ptr::null());
        (*this).Filename = std::ptr::null();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileCtorCount_24)).postfix_inc();
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(*const libc::c_char , construct, value)]
pub struct MixFileClass {
    pub Filename: *const libc::c_char,
}
impl MixFileClass {
    pub unsafe fn construct(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Filename).write(std::ptr::null());
        (*this).Filename = filename;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MixFileCtorCount_37)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MixFileLastCtor_38))[(0) as usize] =
            (0 as libc::c_char);
        if !(filename).is_null() {
            (unsafe {
                let ___dest: *mut libc::c_char =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MixFileLastCtor_38))
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[libc::c_char; 64]>() as usize).wrapping_sub(1_usize);
                strncpy_26(___dest, filename, ___n)
            });
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub TType: i32,
    pub Stub_HasTemplateInfo: bool,
    pub Stub_TemplateName: [libc::c_char; 16],
    pub Stub_TemplateIcon: i32,
    pub Stub_ImageData: *mut ::libc::c_void,
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TType).write(0_i32);
        (&raw mut (*this).Stub_HasTemplateInfo).write(false);
        (&raw mut (*this).Stub_TemplateName).write([(0 as libc::c_char); 16]);
        (&raw mut (*this).Stub_TemplateIcon).write(0_i32);
        (&raw mut (*this).Stub_ImageData).write(std::ptr::null_mut());
        (*this).TType = 255;
        (*this).Stub_HasTemplateInfo = false;
        (*this).Stub_TemplateName[(0) as usize] = (0 as libc::c_char);
        (*this).Stub_TemplateIcon = 0;
        (*this).Stub_ImageData = std::ptr::null_mut();
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = <CellClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TemplateTypeClass {
    pub Stub_ImageData: *mut ::libc::c_void,
    pub Stub_OccupyList: *const i16,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub Theater: i32,
    pub Cells: *mut CellClass,
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MapCellX).write(0_i32);
        (&raw mut (*this).MapCellY).write(0_i32);
        (&raw mut (*this).MapCellWidth).write(0_i32);
        (&raw mut (*this).MapCellHeight).write(0_i32);
        (&raw mut (*this).Theater).write(0_i32);
        (&raw mut (*this).Cells).write(std::ptr::null_mut());
        (*this).MapCellX = 0;
        (*this).MapCellY = 0;
        (*this).MapCellWidth = 0;
        (*this).MapCellHeight = 0;
        (*this).Theater = 0;
        (*this).Cells = std::ptr::null_mut();
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = <MapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Buffer: *mut u8,
}
impl GraphicBufferClass {
    pub unsafe fn construct(this: *mut Self, mut width: i32, mut height: i32) {
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (*this).Width = width;
        (*this).Height = height;
        (*this).Buffer = ((libcc2rs::calloc_unsafe(
            ((if (((width) * (height)) > (0)) {
                ((width) * (height))
            } else {
                1
            }) as usize),
            1_usize,
        )) as *mut u8);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct GraphicViewPortClass {
    pub Buffer: *mut GraphicBufferClass,
    pub XPos: i32,
    pub YPos: i32,
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut buffer: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
    ) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).XPos).write(0_i32);
        (&raw mut (*this).YPos).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (*this).Buffer = buffer;
        (*this).XPos = x;
        (*this).YPos = y;
        (*this).Width = width;
        (*this).Height = height;
    }
}
pub static mut WindowList_0: std::cell::LazyCell<[[i32; 8]; 16]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 8]; 16] });
pub static mut BlackPalette_1: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut GamePalette_2: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut OriginalPalette_3: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut WhitePalette_4: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ScenPlayer_5: std::cell::LazyCell<ScenarioPlayerEnum> =
    std::cell::LazyCell::new(|| unsafe { ScenarioPlayerEnum_SCEN_PLAYER_NONE });
pub static mut GameToPlay_6: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| unsafe { GameEnum_GAME_NORMAL });
pub static mut Scenario_7: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut ScenDir_8: std::cell::LazyCell<ScenarioDirEnum> =
    std::cell::LazyCell::new(|| unsafe { ScenarioDirEnum_SCEN_DIR_NONE });
pub static mut ScenarioName_9: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut ScenarioCRC_10: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut BuildLevel_11: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut IntroMovie_12: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut ActionMovie_13: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut BriefMovie_14: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut WinMovie_15: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut LoseMovie_16: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut MovieThemeName_17: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub unsafe fn XY_Cell_73(mut x: i32, mut y: i32) -> i16 {
    return ((((y) << (6)) | (x)) as i16);
}
pub unsafe fn Cell_X_74(mut cell: i16) -> i32 {
    return (((cell as u32) & (63_u32)) as i32);
}
pub unsafe fn Cell_Y_75(mut cell: i16) -> i32 {
    return (((cell as u32) >> (6)) as i32);
}
pub unsafe fn editor_stricmp_76(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while true {
        let mut ca: u8 = ((*a) as u8);
        let mut cb: u8 = ((*b) as u8);
        if ((ca as i32) >= (('A' as libc::c_char) as i32))
            && ((ca as i32) <= (('Z' as libc::c_char) as i32))
        {
            ca = ((((ca as i32) - (('A' as libc::c_char) as i32)) + (('a' as libc::c_char) as i32))
                as u8);
        }
        if ((cb as i32) >= (('A' as libc::c_char) as i32))
            && ((cb as i32) <= (('Z' as libc::c_char) as i32))
        {
            cb = ((((cb as i32) - (('A' as libc::c_char) as i32)) + (('a' as libc::c_char) as i32))
                as u8);
        }
        if ((ca as i32) != (cb as i32)) {
            return ((ca as i32) - (cb as i32));
        }
        if ((ca as i32) == (0)) {
            return 0;
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn editor_strnlen_77(mut s: *const libc::c_char, mut maxlen: usize) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while ((n) < (maxlen)) && (((*s.offset((n) as isize)) as i32) != (0)) {
        n.postfix_inc();
    }
    return n;
}
pub unsafe fn operator_new_arr_78(mut size: usize, mut flags: i32) -> *mut ::libc::c_void {
    let mut p: *mut ::libc::c_void = libcc2rs::malloc_unsafe(size);
    if (((flags) & (MemoryFlagType_MEM_CLEAR as i32)) != 0) {
        {
            let byte_0 = p as *mut u8;
            for offset in 0..size {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            p
        };
    }
    return p;
}
pub static mut Stub_SafeArrayCreateCount_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SafeArrayLastVT_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SafeArrayLastElements_20: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut Stub_SafeArrayAccessCount_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SafeArrayUnaccessCount_22: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SafeArrayFailAccess_23: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn SafeArrayCreate_79(
    mut vt: u16,
    mut dims: u32,
    mut bounds: *mut tagSAFEARRAYBOUND,
) -> *mut tagSAFEARRAY {
    let mut arr: *mut tagSAFEARRAY =
        ((libcc2rs::malloc_unsafe(::std::mem::size_of::<tagSAFEARRAY>())) as *mut tagSAFEARRAY);
    let mut elems: u32 = if (((dims) > (0_u32)) && (!(bounds).is_null())) {
        (*bounds.offset((0) as isize)).cElements
    } else {
        0_u32
    };
    let mut elemsize: u32 = (if ((vt as i32) == (3)) {
        ::std::mem::size_of::<i32>()
    } else {
        1_usize
    } as u32);
    (*arr).vt = vt;
    (*arr).dims = dims;
    (*arr).cElements = elems;
    (*arr).data = libcc2rs::calloc_unsafe(
        (if ((elems) > (0_u32)) { elems } else { 1_u32 } as usize),
        (elemsize as usize),
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayCreateCount_18)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayLastVT_19)) = (vt as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayLastElements_20)) = elems;
    return arr;
}
pub unsafe fn SafeArrayAccessData_80(
    mut psa: *mut tagSAFEARRAY,
    mut ppvData: *mut *mut ::libc::c_void,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayAccessCount_21)).postfix_inc();
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayFailAccess_23)) != 0) {
        return -1_i32;
    }
    (*ppvData) = (*psa).data;
    return 0;
}
pub unsafe fn SafeArrayUnaccessData_81(mut psa: *mut tagSAFEARRAY) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayUnaccessCount_22)).postfix_inc();
    return 0;
}
pub static mut Stub_CCFileCtorCount_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_CCFileLastName_25: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut Stub_CCFileAvailable_27: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_CCFileIsAvailableCount_28: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ClearSearchDrivesCount_29: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ResetRawPathCount_30: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SetSearchDrivesCount_31: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SetSearchDrivesLast_32: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut Stub_FileReadData_33: std::cell::LazyCell<[libc::c_char; 4096]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 4096] });
pub static mut Stub_FileReadLen_34: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_FileReadCount_35: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_FileReadLastSize_36: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl CCFileClass {}
impl CCFileClass {
    pub unsafe fn Is_Available(this: *mut Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileIsAvailableCount_28))
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileAvailable_27)) != (0));
    }
}
impl CCFileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FileReadCount_35)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FileReadLastSize_36)) = size;
        let mut n: i32 =
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FileReadLen_34)) < (size)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FileReadLen_34))
            } else {
                size
            };
        if ((n) > (0)) && (!(buffer).is_null()) {
            {
                let mut __tmp_0 = { (n as usize) };
                if __tmp_0 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FileReadData_33))
                            .as_mut_ptr() as *const ::libc::c_void),
                        buffer,
                        __tmp_0,
                    )
                }
                buffer
            };
        }
        return n;
    }
}
pub unsafe fn Stub_SetFileReadData_82(mut data: *const libc::c_char, mut len: i32) {
    let mut n: i32 = if ((len) < (::std::mem::size_of::<[libc::c_char; 4096]>() as i32)) {
        len
    } else {
        (::std::mem::size_of::<[libc::c_char; 4096]>() as i32)
    };
    if ((n) > (0)) && (!(data).is_null()) {
        {
            let mut __tmp_1 = { (data as *const ::libc::c_void) };
            let mut __tmp_2 = { (n as usize) };
            if __tmp_2 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_1,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FileReadData_33))
                        .as_mut_ptr() as *mut ::libc::c_void),
                    __tmp_2,
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FileReadData_33)).as_mut_ptr()
                as *mut ::libc::c_void)
        };
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FileReadLen_34)) = n;
}
impl CCFileClass {
    pub unsafe fn Clear_Search_Drives() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ClearSearchDrivesCount_29))
            .postfix_inc();
    }
}
impl CCFileClass {
    pub unsafe fn Reset_Raw_Path() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ResetRawPathCount_30)).postfix_inc();
    }
}
impl CCFileClass {
    pub unsafe fn Set_Search_Drives(mut path: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetSearchDrivesCount_31))
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetSearchDrivesLast_32))
            [(0) as usize] = (0 as libc::c_char);
        if !(path).is_null() {
            (unsafe {
                let ___dest: *mut libc::c_char =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetSearchDrivesLast_32))
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize);
                strncpy_26(___dest, (path).cast_const(), ___n)
            });
        }
    }
}
pub static mut TheaterData_39: std::cell::LazyCell<*mut MixFileClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut LowTheaterData_40: std::cell::LazyCell<*mut MixFileClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut TheaterIcons_41: std::cell::LazyCell<*mut MixFileClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Stub_MixFileCtorCount_37: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_MixFileCacheCount_42: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_MixFileFreeCount_43: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_MixFileLastCtor_38: std::cell::LazyCell<[libc::c_char; 64]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 64] });
pub static mut Stub_MixFileFreeLog_44: std::cell::LazyCell<[libc::c_char; 4096]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 4096] });
impl MixFileClass {}
impl MixFileClass {
    pub unsafe fn Free(mut filename: *const libc::c_char) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MixFileFreeCount_43)).postfix_inc();
        let mut used: usize = libc::strlen(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MixFileFreeLog_44)).as_mut_ptr())
                .cast_const(),
        );
        if (!(filename).is_null())
            && ((((used).wrapping_add(libc::strlen(filename))).wrapping_add(2_usize))
                < (::std::mem::size_of::<[libc::c_char; 4096]>()))
        {
            (unsafe {
                strcat_83(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MixFileFreeLog_44))
                        .as_mut_ptr(),
                    filename,
                )
            });
            (unsafe {
                strcat_83(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MixFileFreeLog_44))
                        .as_mut_ptr(),
                    c";".as_ptr(),
                )
            });
        }
        return true;
    }
}
impl MixFileClass {
    pub unsafe fn Cache(mut filename: *const libc::c_char) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MixFileCacheCount_42)).postfix_inc();
        return true;
    }
}
impl CellClass {
    pub unsafe fn Get_Template_Info(
        this: *mut Self,
        mut template_name: *mut libc::c_char,
        icon: *mut i32,
        image_data: *mut *mut ::libc::c_void,
    ) -> bool {
        if !((*this).Stub_HasTemplateInfo) {
            return false;
        }
        (unsafe {
            strcpy_84(
                template_name,
                ((*this).Stub_TemplateName.as_mut_ptr()).cast_const(),
            )
        });
        (*icon) = (*this).Stub_TemplateIcon;
        (*image_data) = (*this).Stub_ImageData;
        return true;
    }
}
pub static mut Stub_TemplateInstance_45: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe { <TemplateTypeClass>::default() });
pub static mut Stub_TemplateRefCount_46: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_TemplateLastIndex_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl TemplateTypeClass {
    pub unsafe fn As_Reference(mut index: i32) -> *const TemplateTypeClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TemplateRefCount_46)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TemplateLastIndex_47)) = index;
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TemplateInstance_45));
    }
}
impl TemplateTypeClass {
    pub unsafe fn Get_Image_Data(this: *const Self) -> *mut ::libc::c_void {
        return (*this).Stub_ImageData;
    }
}
impl TemplateTypeClass {
    pub unsafe fn Occupy_List(this: *const Self) -> *const i16 {
        return (*this).Stub_OccupyList;
    }
}
pub static mut Map_48: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Stub_MapOneTimeEditorCount_49: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_MapInitClearCount_50: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_MapReadINICount_51: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_MapReadINIChecksum_52: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut Stub_MapReadBinaryCount_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_MapReadBinaryOK_54: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_MapReadBinaryCRC_55: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut Stub_MapReadBinaryLastRoot_56: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
impl MapClass {
    pub unsafe fn One_Time_Editor(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapOneTimeEditorCount_49))
            .postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Init_Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapInitClearCount_50)).postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Read_INI(this: *mut Self, mut ini: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapReadINICount_51)).postfix_inc();
        let mut sum: u32 = 0_u32;
        if !(ini).is_null() {
            {
                let mut i: i32 = 0;
                'loop_: while ((i as i64) < (131072_i64))
                    && (((*ini.offset((i) as isize)) as i32) != (0))
                {
                    'for_body: {
                        sum = (sum).wrapping_add((((*ini.offset((i) as isize)) as u8) as u32));
                    }
                    i.postfix_inc();
                }
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapReadINIChecksum_52)) = sum;
    }
}
impl MapClass {
    pub unsafe fn Read_Binary(
        this: *mut Self,
        mut root: *const libc::c_char,
        mut crc: *mut u32,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapReadBinaryCount_53)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapReadBinaryLastRoot_56))
            [(0) as usize] = (0 as libc::c_char);
        if !(root).is_null() {
            (unsafe {
                let ___dest: *mut libc::c_char =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapReadBinaryLastRoot_56))
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize);
                strncpy_26(___dest, root, ___n)
            });
        }
        if !(crc).is_null() {
            (*crc) = (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapReadBinaryCRC_55));
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapReadBinaryOK_54)) != (0));
    }
}
impl MapClass {
    pub unsafe fn Ensure_Cells(this: *mut Self) -> *mut CellClass {
        if !(!((*this).Cells).is_null()) {
            (*this).Cells =
                ((libcc2rs::calloc_unsafe(16384_usize, ::std::mem::size_of::<CellClass>()))
                    as *mut CellClass);
        }
        return (*this).Cells;
    }
}
impl MapClass {
    pub unsafe fn operator_index_6(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut (*(unsafe { MapClass::Ensure_Cells(this) }).offset((cell as u16) as isize));
    }
}
impl MapClass {
    pub unsafe fn operator_index_7(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut (*(unsafe { MapClass::Ensure_Cells(this) }).offset((cell) as isize));
    }
}
pub static mut Stub_SetScenarioNameCount_57: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SetScenarioNameLastScenario_58: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SetScenarioNameLastPlayer_59: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SetScenarioNameLastDir_60: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SetScenarioNameLastVar_61: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ScenarioNameScript_62: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub unsafe fn Set_Scenario_Name_85(
    mut name: *mut libc::c_char,
    mut scenario: i32,
    mut player: ScenarioPlayerEnum,
    mut dir: ScenarioDirEnum,
    mut var: ScenarioVarEnum,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetScenarioNameCount_57)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetScenarioNameLastScenario_58)) =
        scenario;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetScenarioNameLastPlayer_59)) =
        (player as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetScenarioNameLastDir_60)) = (dir as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetScenarioNameLastVar_61)) = (var as i32);
    if !(name).is_null() {
        (unsafe {
            strncpy_26(
                name,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ScenarioNameScript_62))
                    .as_mut_ptr())
                .cast_const(),
                ((((256) + (256)) - (1)) as usize),
            )
        });
        (*name.offset((((256) + (256)) - (1)) as isize)) = (0 as libc::c_char);
    }
}
pub static mut Stub_SetPaletteCount_63: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SetPaletteLast_64: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn Set_Palette_86(mut palette: *mut u8) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetPaletteCount_63)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetPaletteLast_64)) =
        (palette as *mut ::libc::c_void);
}
pub static mut Stub_SetShapeBufferCount_65: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SetShapeBufferLastSize_66: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Set_Shape_Buffer_87(mut buffer: *mut u8, mut size: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetShapeBufferCount_65)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetShapeBufferLastSize_66)) = size;
}
pub static mut Stub_ReadMoviesCount_67: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ReadMoviesOK_68: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ReadMoviesLastRoot_69: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut Stub_ReadMoviesLastFresh_70: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Read_Movies_From_Scenario_Ini_88(
    mut root: *mut libc::c_char,
    mut fresh: bool,
) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ReadMoviesCount_67)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ReadMoviesLastRoot_69))[(0) as usize] =
        (0 as libc::c_char);
    if !(root).is_null() {
        (unsafe {
            let ___dest: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ReadMoviesLastRoot_69))
                    .as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize);
            strncpy_26(___dest, (root).cast_const(), ___n)
        });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ReadMoviesLastFresh_70)) =
        if fresh { 1 } else { 0 };
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ReadMoviesOK_68)) != (0));
}
pub static mut Stub_DrawStampCount_71: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_DrawStampLastIcon_72: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl GraphicBufferClass {}
impl GraphicBufferClass {
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut ::libc::c_void {
        return ((*this).Buffer as *mut ::libc::c_void);
    }
}
impl GraphicViewPortClass {}
impl GraphicViewPortClass {
    pub unsafe fn Draw_Stamp(
        this: *mut Self,
        mut icondata: *mut ::libc::c_void,
        mut icon: i32,
        mut x: i32,
        mut y: i32,
        mut remap: *mut ::libc::c_void,
        mut window: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawStampCount_71)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawStampLastIcon_72)) = icon;
        if (!((*this).Buffer).is_null()) && (!((*(*this).Buffer).Buffer).is_null()) {
            let mut total: i32 = (((*(*this).Buffer).Width) * ((*(*this).Buffer).Height));
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (total)) {
                    'for_body: {
                        (*(*(*this).Buffer).Buffer.offset((i) as isize)) =
                            (((((((icon) * (7)) + ((i) * (3))) + (x)) + (y)) & (255)) as u8);
                    }
                    i.postfix_inc();
                }
            }
        }
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return (*this).Width;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return (*this).Height;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_XAdd(this: *const Self) -> i32 {
        return if !((*this).Buffer).is_null() {
            (((*(*this).Buffer).Width) - ((*this).Width))
        } else {
            0
        };
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_XPos(this: *const Self) -> i32 {
        return (*this).XPos;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_YPos(this: *const Self) -> i32 {
        return (*this).YPos;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Graphic_Buffer(this: *const Self) -> *mut GraphicBufferClass {
        return (*this).Buffer;
    }
}
pub unsafe fn Stub_SetPaletteByte_89(mut index: u32, mut value: u8) {
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_2)).is_null()) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_2)) =
            ((libcc2rs::calloc_unsafe(768_usize, 1_usize)) as *mut u8);
    }
    if ((index) < (768_u32)) {
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_2))
            .offset((index) as isize)) = value;
    }
}
pub unsafe fn Stub_ZeroPalette_90() {
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_2)).is_null()) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_2)) =
            ((libcc2rs::calloc_unsafe(768_usize, 1_usize)) as *mut u8);
    }
    {
        let mut __tmp_3 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_2)) as *mut ::libc::c_void)
        };
        let byte_0 = __tmp_3 as *mut u8;
        for offset in 0..768_usize {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        __tmp_3
    };
}
pub unsafe fn Stub_ResetRecorders_91() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayCreateCount_18)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayLastVT_19)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayLastElements_20)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayAccessCount_21)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayUnaccessCount_22)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileCtorCount_24)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileLastName_25))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileIsAvailableCount_28)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ClearSearchDrivesCount_29)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ResetRawPathCount_30)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetSearchDrivesCount_31)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetSearchDrivesLast_32))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FileReadCount_35)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_FileReadLastSize_36)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MixFileCtorCount_37)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MixFileCacheCount_42)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MixFileFreeCount_43)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MixFileLastCtor_38))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MixFileFreeLog_44))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TemplateRefCount_46)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TemplateLastIndex_47)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapOneTimeEditorCount_49)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapInitClearCount_50)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapReadINICount_51)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapReadINIChecksum_52)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapReadBinaryCount_53)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapReadBinaryLastRoot_56))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetScenarioNameCount_57)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetPaletteCount_63)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetPaletteLast_64)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetShapeBufferCount_65)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetShapeBufferLastSize_66)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ReadMoviesCount_67)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ReadMoviesLastRoot_69))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ReadMoviesLastFresh_70)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawStampCount_71)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawStampLastIcon_72)) = 0;
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub static mut EditorMapINIBuffer_92: std::cell::LazyCell<[libc::c_char; 131072]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 131072] });
pub static mut EditorMapInitialized_93: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut EDITOR_COMMMAND_SUCCESS_94: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut EDITOR_COMMMAND_FAILURE_95: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut MixFileNames_96: std::cell::LazyCell<[*const libc::c_char; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"GENERAL.MIX".as_ptr(),
            c"SC-000.MIX".as_ptr(),
            c"SC-001.MIX".as_ptr(),
            c"DESERT.MIX".as_ptr(),
            c"TEMPERAT.MIX".as_ptr(),
            c"WINTER.MIX".as_ptr(),
        ]
    });
pub unsafe fn CNC_Editor_Startup_97() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_1)) =
        Box::leak((0..768_usize).map(|_| 0_u8).collect::<Box<[u8]>>());
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_2)) =
        Box::leak((0..768_usize).map(|_| 0_u8).collect::<Box<[u8]>>());
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_3)) =
        Box::leak((0..768_usize).map(|_| 0_u8).collect::<Box<[u8]>>());
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WhitePalette_4)) =
        Box::leak((0..768_usize).map(|_| 0_u8).collect::<Box<[u8]>>());
    {
        let mut __tmp_0 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WhitePalette_4))
                as *mut ::libc::c_void)
        };
        let byte_0 = __tmp_0 as *mut u8;
        for offset in 0..768_usize {
            *byte_0.offset(offset as isize) = 63 as u8;
        }
        __tmp_0
    };
    (unsafe { Set_Palette_86((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_2))) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterData_39)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterIcons_41)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LowTheaterData_40)) = std::ptr::null_mut();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_94));
}
pub unsafe fn CNC_Editor_Cleanup_98() -> i32 {
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_1)).is_null() {
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut BlackPalette_1));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<u8>(),
                )))
            }
        };
    }
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_2)).is_null() {
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_2));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<u8>(),
                )))
            }
        };
    }
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_3)).is_null() {
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_3));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<u8>(),
                )))
            }
        };
    }
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut WhitePalette_4)).is_null() {
        {
            let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut WhitePalette_4));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<u8>(),
                )))
            }
        };
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_94));
}
pub unsafe fn CNC_Editor_Load_Mix_Files_99() {
    let mut count: i32 = (((::std::mem::size_of::<[*const libc::c_char; 6]>() as usize)
        .wrapping_div((::std::mem::size_of::<*const libc::c_char>() as usize)))
        as i32);
    {
        let mut i: i32 = ((count) - (1));
        'loop_: while ((i) >= (0)) {
            'for_body: {
                (unsafe {
                    MixFileClass::Free(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MixFileNames_96))
                            [(i) as usize],
                    )
                });
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                {
                    let __p: *mut MixFileClass = Box::leak(Box::new(<MixFileClass>::zero_init()));
                    MixFileClass::construct(
                        __p,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MixFileNames_96))
                            [(i) as usize],
                    );
                    __p
                };
                (unsafe {
                    MixFileClass::Cache(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MixFileNames_96))
                            [(i) as usize],
                    )
                });
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn CNC_Editor_Setup_Content_Directory_100(
    mut cncdata_directory: *mut libc::c_char,
    mut cd_directory: *mut libc::c_char,
) {
    let mut content_directory: [libc::c_char; 260] = [(0 as libc::c_char); 260];
    (unsafe {
        sprintf_101(
            content_directory.as_mut_ptr(),
            c"%s\\TIBERIAN_DAWN\\%s\\".as_ptr(),
            Box::new([(cncdata_directory).into(), (cd_directory).into()]),
        )
    });
    if ((libc::strlen((content_directory.as_mut_ptr()).cast_const())) != (0_usize)) {
        (unsafe { CCFileClass::Clear_Search_Drives() });
        (unsafe { CCFileClass::Reset_Raw_Path() });
        let mut dll_dir: *mut libc::c_char =
            libcc2rs::strdup_unsafe((content_directory.as_mut_ptr()).cast_const());
        (unsafe { CCFileClass::Set_Search_Drives(dll_dir) });
        libcc2rs::free_unsafe((dll_dir as *mut ::libc::c_void));
    }
}
pub unsafe fn CNC_Editor_Setup_Content_Directory_102(
    mut cncdata_directory: *mut libc::c_char,
    mut CD_index: i32,
) {
    let mut cd_name: [libc::c_char; 260] = [(0 as libc::c_char); 260];
    (unsafe {
        sprintf_101(
            cd_name.as_mut_ptr(),
            c"CD%i".as_ptr(),
            Box::new([(CD_index).into()]),
        )
    });
    (unsafe { CNC_Editor_Setup_Content_Directory_100(cncdata_directory, cd_name.as_mut_ptr()) });
}
pub unsafe fn CNC_Editor_Load_Map_103(
    mut cncdata_directory: *mut libc::c_char,
    mut house_name: *mut libc::c_char,
    mut scenario_index: i32,
    mut east_west: *mut libc::c_char,
    mut variant: *mut libc::c_char,
) -> i32 {
    (unsafe { CNC_Editor_Clear_Map_104() });
    let mut CD: i32 = 1;
    if ((unsafe { editor_stricmp_76((house_name).cast_const(), c"GDI".as_ptr()) }) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_5)) =
            ScenarioPlayerEnum_SCEN_PLAYER_GDI;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_6)) = GameEnum_GAME_NORMAL;
        if ((scenario_index) == (30)) || ((scenario_index) == (90)) {
            CD = 5;
        } else if ((scenario_index) >= (60)) && ((scenario_index) <= (72)) {
            CD = 4;
        } else if ((scenario_index) >= (20)) && ((scenario_index) < (60)) {
            CD = 3;
        }
    }
    if ((unsafe { editor_stricmp_76((house_name).cast_const(), c"NOD".as_ptr()) }) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_5)) =
            ScenarioPlayerEnum_SCEN_PLAYER_NOD;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_6)) = GameEnum_GAME_NORMAL;
        CD = 2;
        if ((scenario_index) == (81)) || ((scenario_index) == (22)) {
            CD = 5;
            if ((scenario_index) == (81)) {
                scenario_index = 21;
            }
        } else if ((scenario_index) >= (60)) && ((scenario_index) <= (61)) {
            CD = 4;
        } else if ((scenario_index) >= (20)) && ((scenario_index) < (60)) {
            CD = 3;
        }
    }
    if ((unsafe { editor_stricmp_76((house_name).cast_const(), c"MULTI".as_ptr()) }) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_5)) =
            ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_6)) =
            GameEnum_GAME_GLYPHX_MULTIPLAYER;
    }
    if ((unsafe { editor_stricmp_76((house_name).cast_const(), c"JUR".as_ptr()) }) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_5)) =
            ScenarioPlayerEnum_SCEN_PLAYER_JP;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_6)) = GameEnum_GAME_NORMAL;
    }
    'switch: {
        match { CD } {
            __v if __v == 4 => {
                (unsafe {
                    CNC_Editor_Setup_Content_Directory_100(
                        cncdata_directory,
                        (c"CONSOLE_1".as_ptr()).cast_mut(),
                    )
                });
                break 'switch;
            }
            __v if __v == 5 => {
                (unsafe {
                    CNC_Editor_Setup_Content_Directory_100(
                        cncdata_directory,
                        (c"CONSOLE_2".as_ptr()).cast_mut(),
                    )
                });
                break 'switch;
            }
            _ => {
                (unsafe { CNC_Editor_Setup_Content_Directory_102(cncdata_directory, CD) });
                break 'switch;
            }
        }
    };
    (unsafe { CNC_Editor_Load_Mix_Files_99() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_7)) = (scenario_index as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_11)) = 7;
    if ((unsafe { editor_stricmp_76((east_west).cast_const(), c"w".as_ptr()) }) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_8)) = ScenarioDirEnum_SCEN_DIR_WEST;
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_8)) = ScenarioDirEnum_SCEN_DIR_EAST;
    }
    let mut variant_enum: ScenarioVarEnum = (0 as libc::c_char);
    if ((unsafe { editor_stricmp_76((variant).cast_const(), c"b".as_ptr()) }) == (0)) {
        variant_enum = ScenarioVarEnum_SCEN_VAR_B;
    } else if ((unsafe { editor_stricmp_76((variant).cast_const(), c"c".as_ptr()) }) == (0)) {
        variant_enum = ScenarioVarEnum_SCEN_VAR_C;
    } else if ((unsafe { editor_stricmp_76((variant).cast_const(), c"d".as_ptr()) }) == (0)) {
        variant_enum = ScenarioVarEnum_SCEN_VAR_D;
    } else {
        variant_enum = ScenarioVarEnum_SCEN_VAR_A;
    }
    (unsafe {
        Set_Scenario_Name_85(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_9)).as_mut_ptr(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_7)) as i32),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_5)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_8)),
            variant_enum,
        )
    });
    let mut fname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    (unsafe {
        sprintf_101(
            fname.as_mut_ptr(),
            c"%s.INI".as_ptr(),
            Box::new([
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_9)).as_mut_ptr())
                    .into(),
            ]),
        )
    });
    object_unsafe!(
        file,
        CCFileClass::construct_1((fname.as_mut_ptr()).cast_const())
    );
    if !(unsafe { CCFileClass::Is_Available(&raw mut file) }) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_95));
    } else {
        {
            let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut EditorMapINIBuffer_92))
                .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
            for offset in 0..131072_usize {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut EditorMapINIBuffer_92)).as_mut_ptr()
                as *mut ::libc::c_void)
        };
        (unsafe {
            CCFileClass::Read(
                &raw mut file,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut EditorMapINIBuffer_92))
                    .as_mut_ptr() as *mut ::libc::c_void),
                (((131072_i64) - (1_i64)) as i32),
            )
        });
    }
    (unsafe {
        MapClass::One_Time_Editor(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)))
    });
    (unsafe {
        MapClass::Read_INI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut EditorMapINIBuffer_92)).as_mut_ptr(),
        )
    });
    if (unsafe {
        MapClass::Read_Binary(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_9)).as_mut_ptr())
                .cast_const(),
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioCRC_10)) as *mut u32),
        )
    }) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut EditorMapInitialized_93)) = true;
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_94));
    } else {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_95));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn CNC_Editor_Load_Map_By_Scenario_Name_105(
    mut cncdata_directory: *mut libc::c_char,
    mut scenario_name: *mut libc::c_char,
) -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_95));
}
pub unsafe fn CNC_Editor_Clear_Map_104() -> i32 {
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut EditorMapInitialized_93)) {
        (unsafe {
            MapClass::Init_Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)))
        });
        let mut count: i32 = (((::std::mem::size_of::<[*const libc::c_char; 6]>() as usize)
            .wrapping_div((::std::mem::size_of::<*const libc::c_char>() as usize)))
            as i32);
        {
            let mut i: i32 = ((count) - (1));
            'loop_: while ((i) >= (0)) {
                'for_body: {
                    (unsafe {
                        MixFileClass::Free(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MixFileNames_96))
                                [(i) as usize],
                        )
                    });
                }
                i.prefix_dec();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut EditorMapInitialized_93)) = false;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterData_39)) = std::ptr::null_mut();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterIcons_41)) = std::ptr::null_mut();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_94));
    } else {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_95));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn CNC_Editor_Get_Map_Stats_106(
    map_width: *mut i32,
    map_height: *mut i32,
    theater: *mut i32,
) -> i32 {
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut EditorMapInitialized_93)) {
        (*map_width) =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)).MapCellWidth) + (1));
        (*map_height) =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)).MapCellHeight) + (1));
        (*theater) = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)).Theater;
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_94));
    }
    (*map_width) = -1_i32;
    (*map_height) = -1_i32;
    (*theater) = -1_i32;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_95));
}
pub unsafe fn CNC_Editor_Get_Cell_Data_By_Index_107(
    mut cell_index: i32,
    mut cell_name: *mut libc::c_char,
    mut cell_name_size: u32,
    template_type: *mut i32,
    template_icon_index: *mut i32,
) -> i32 {
    let mut cellptr: *mut CellClass = (&mut (*(unsafe {
        MapClass::operator_index_7(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)),
            cell_index,
        )
    })) as *mut CellClass);
    (*cell_name.offset((0) as isize)) = (0 as libc::c_char);
    let mut icon: i32 = 0;
    let mut image_data: *mut ::libc::c_void = std::ptr::null_mut();
    let mut template_name: [libc::c_char; 10] = [(0 as libc::c_char); 10];
    if (unsafe {
        CellClass::Get_Template_Info(
            &raw mut (*cellptr),
            template_name.as_mut_ptr(),
            &mut icon,
            &mut image_data,
        )
    }) {
        (unsafe {
            libc::snprintf(
                cell_name as *mut libc::c_char,
                (cell_name_size as usize) as usize,
                c"%s-%04d".as_ptr() as *const libc::c_char,
                (template_name.as_mut_ptr()),
                (icon),
            )
        });
        (*template_type) = (*cellptr).TType;
        (*template_icon_index) = icon;
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_94));
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_95));
}
pub unsafe fn CNC_Editor_Get_Cell_Data_108(
    mut x: i32,
    mut y: i32,
    mut cell_name: *mut libc::c_char,
    mut cell_name_size: u32,
    template_type: *mut i32,
    template_icon_index: *mut i32,
) -> i32 {
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut EditorMapInitialized_93)) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_95));
    }
    let mut map_cell_x: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)).MapCellX;
    let mut map_cell_y: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)).MapCellY;
    let mut map_cell_width: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)).MapCellWidth;
    let mut map_cell_height: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)).MapCellHeight;
    if ((map_cell_x) > (0)) {
        map_cell_x.postfix_dec();
        map_cell_width.postfix_inc();
    }
    if ((map_cell_width) < (128)) {
        map_cell_width.postfix_inc();
    }
    if ((map_cell_y) > (0)) {
        map_cell_y.postfix_dec();
        map_cell_height.postfix_inc();
    }
    if ((map_cell_height) < (128)) {
        map_cell_height.postfix_inc();
    }
    let mut cell: i16 = (unsafe { XY_Cell_73(((map_cell_x) + (x)), ((map_cell_y) + (y))) });
    return (unsafe {
        CNC_Editor_Get_Cell_Data_By_Index_107(
            (cell as i32),
            cell_name,
            cell_name_size,
            template_type,
            template_icon_index,
        )
    });
}
pub unsafe fn CNC_Editor_Get_Cell_Texture_Buffer_109(
    mut x: i32,
    mut y: i32,
    out_width: *mut i32,
    out_height: *mut i32,
    out_texture_array: *mut *mut tagSAFEARRAY,
) -> i32 {
    let mut map_cell_x: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)).MapCellX;
    let mut map_cell_y: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)).MapCellY;
    let mut map_cell_width: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)).MapCellWidth;
    let mut map_cell_height: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)).MapCellHeight;
    if ((map_cell_x) > (0)) {
        map_cell_x.postfix_dec();
        map_cell_width.postfix_inc();
    }
    if ((map_cell_width) < (128)) {
        map_cell_width.postfix_inc();
    }
    if ((map_cell_y) > (0)) {
        map_cell_y.postfix_dec();
        map_cell_height.postfix_inc();
    }
    if ((map_cell_height) < (128)) {
        map_cell_height.postfix_inc();
    }
    let mut cell: i16 = (unsafe { XY_Cell_73(((map_cell_x) + (x)), ((map_cell_y) + (y))) });
    let mut cellptr: *mut CellClass = (&mut (*(unsafe {
        MapClass::operator_index_6(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_48)),
            cell,
        )
    })) as *mut CellClass);
    let mut cell_name: [libc::c_char; 260] = [(0 as libc::c_char); 260];
    let mut icon: i32 = 0;
    let mut image_data: *mut ::libc::c_void = std::ptr::null_mut();
    if (unsafe {
        CellClass::Get_Template_Info(
            &raw mut (*cellptr),
            cell_name.as_mut_ptr(),
            &mut icon,
            &mut image_data,
        )
    }) {
        object_unsafe!(temp_gbuffer, GraphicBufferClass(24, 24));
        object_unsafe!(
            temp_viewport,
            GraphicViewPortClass((&mut temp_gbuffer as *mut GraphicBufferClass), 0, 0, 24, 24)
        );
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))
            [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowListIndex_WINDOWX) as usize] = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))
            [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowListIndex_WINDOWY) as usize] = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))
            [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowListIndex_WINDOWWIDTH) as usize] =
            24;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_0))
            [(WindowNumberType_WINDOW_CUSTOM) as usize][(WindowListIndex_WINDOWHEIGHT) as usize] =
            24;
        (unsafe {
            GraphicViewPortClass::Draw_Stamp(
                &raw mut temp_viewport,
                image_data,
                icon,
                0,
                0,
                std::ptr::null_mut(),
                (WindowNumberType_WINDOW_CUSTOM as i32),
            )
        });
        (*out_width) = (unsafe { GraphicViewPortClass::Get_Width(&raw const temp_viewport) });
        (*out_height) = (unsafe { GraphicViewPortClass::Get_Height(&raw const temp_viewport) });
        let COLOR_SIZE: i32 = 3;
        let mut Bound: tagSAFEARRAYBOUND = <tagSAFEARRAYBOUND>::default();
        Bound.lLbound = 0;
        Bound.cElements = ((((*out_width) * (*out_height)) * (COLOR_SIZE)) as u32);
        (*out_texture_array) =
            (unsafe { SafeArrayCreate_79(17_u16, 1_u32, (&mut Bound as *mut tagSAFEARRAYBOUND)) });
        let mut out_buffer: *mut u8 = std::ptr::null_mut();
        let mut hr: i32 = (unsafe {
            SafeArrayAccessData_80(
                (*out_texture_array),
                ((&mut out_buffer as *mut *mut u8) as *mut *mut ::libc::c_void),
            )
        });
        if ((hr) >= (0)) {
            let mut Graphic_Buffer: *mut GraphicBufferClass =
                (unsafe { GraphicViewPortClass::Get_Graphic_Buffer(&raw const temp_viewport) });
            let mut VP_Scan_Line: i32 =
                ((unsafe { GraphicViewPortClass::Get_Width(&raw const temp_viewport) })
                    + (unsafe { GraphicViewPortClass::Get_XAdd(&raw const temp_viewport) }));
            let mut start_ptr: *mut libc::c_char = std::ptr::null_mut();
            start_ptr = ((unsafe { GraphicBufferClass::Get_Buffer(&raw mut (*Graphic_Buffer)) })
                as *mut libc::c_char);
            start_ptr = (start_ptr).wrapping_add(
                (((unsafe { GraphicViewPortClass::Get_YPos(&raw const temp_viewport) })
                    * (VP_Scan_Line))
                    + (unsafe { GraphicViewPortClass::Get_XPos(&raw const temp_viewport) }))
                    as usize,
            );
            {
                let mut y: i32 = 0;
                'loop_: while ((y) < (*out_height)) {
                    'for_body: {
                        let mut scanline_ptr: *mut u8 =
                            (start_ptr as *mut u8).offset(((y) * (VP_Scan_Line)) as isize);
                        let mut out_buffer_y_ptr: *mut u8 =
                            out_buffer.offset((((y) * (*out_width)) * (COLOR_SIZE)) as isize);
                        {
                            let mut x: i32 = 0;
                            'loop_: while ((x) < (*out_width)) {
                                'for_body: {
                                    let mut pallete_index_ptr: *mut u8 =
                                        scanline_ptr.offset((x) as isize);
                                    let mut out_buffer_ptr: *mut u8 =
                                        out_buffer_y_ptr.offset(((x) * (COLOR_SIZE)) as isize);
                                    let mut red_palette_index: i32 =
                                        (((*pallete_index_ptr) as i32) * (COLOR_SIZE));
                                    (*out_buffer_ptr.offset((0) as isize)) =
                                        ((((*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GamePalette_2,
                                        ))
                                        .offset((red_palette_index) as isize))
                                            as i32)
                                            << (2)) as u8);
                                    (*out_buffer_ptr.offset((1) as isize)) =
                                        ((((*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GamePalette_2,
                                        ))
                                        .offset(((red_palette_index) + (1)) as isize))
                                            as i32)
                                            << (2)) as u8);
                                    (*out_buffer_ptr.offset((2) as isize)) =
                                        ((((*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut GamePalette_2,
                                        ))
                                        .offset(((red_palette_index) + (2)) as isize))
                                            as i32)
                                            << (2)) as u8);
                                }
                                x.prefix_inc();
                            }
                        }
                    }
                    y.prefix_inc();
                }
            }
            (unsafe { SafeArrayUnaccessData_81((*out_texture_array)) });
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_94));
        }
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_95));
}
pub unsafe fn CNC_Editor_Get_Template_Data_110(
    mut template_type_index: i32,
    template_points: *mut *mut tagSAFEARRAY,
) -> i32 {
    if ((template_type_index) >= (216)) || ((template_type_index) == (255)) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_95));
    }
    let template_type: *const TemplateTypeClass =
        (unsafe { TemplateTypeClass::As_Reference((template_type_index as i32)) });
    if (unsafe { TemplateTypeClass::Get_Image_Data(&raw const (*template_type)) }).is_null() {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_95));
    }
    let mut occupy_list: *const i16 =
        (unsafe { TemplateTypeClass::Occupy_List(&raw const (*template_type)) });
    let mut counter: *const i16 = occupy_list;
    'loop_: while (!(counter).is_null()) && (((*counter) as i32) != (32767)) {
        counter.postfix_inc();
    }
    let mut occupy_list_size: i32 = ((((counter as usize - occupy_list as usize)
        / ::std::mem::size_of::<i16>()) as i64) as i32);
    let mut bounds: tagSAFEARRAYBOUND = <tagSAFEARRAYBOUND>::default();
    bounds.lLbound = 0;
    bounds.cElements = (((occupy_list_size) * (2)) as u32);
    (*template_points) =
        (unsafe { SafeArrayCreate_79(3_u16, 1_u32, (&mut bounds as *mut tagSAFEARRAYBOUND)) });
    let mut pData: *mut i32 = std::ptr::null_mut();
    let mut hr: i32 = (unsafe {
        SafeArrayAccessData_80(
            (*template_points),
            ((&mut pData as *mut *mut i32) as *mut *mut ::libc::c_void),
        )
    });
    if ((hr) >= (0)) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (occupy_list_size)) {
                'for_body: {
                    let mut cell: i16 = (*occupy_list.offset((i) as isize));
                    let mut x: i32 = (unsafe { Cell_X_74(cell) });
                    let mut y: i32 = (unsafe { Cell_Y_75(cell) });
                    (*pData.offset(((i) * (2)) as isize)) = x;
                    (*pData.offset((((i) * (2)) + (1)) as isize)) = y;
                }
                i.postfix_inc();
            }
        }
        (unsafe { SafeArrayUnaccessData_81((*template_points)) });
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_94));
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_95));
}
pub unsafe fn CNC_Editor_Get_Scenario_Names_111(
    mut cncdata_directory: *mut libc::c_char,
    mut CD: i32,
) -> i32 {
    let mut read_buffer: [u8; 131072] = [0_u8; 131072];
    (unsafe { Set_Shape_Buffer_87(read_buffer.as_mut_ptr(), 131072_i32) });
    let mut team_ids: [libc::c_char; 26] = [
        ('a' as libc::c_char),
        ('b' as libc::c_char),
        ('c' as libc::c_char),
        ('d' as libc::c_char),
        ('e' as libc::c_char),
        ('f' as libc::c_char),
        ('g' as libc::c_char),
        ('h' as libc::c_char),
        ('i' as libc::c_char),
        ('j' as libc::c_char),
        ('k' as libc::c_char),
        ('l' as libc::c_char),
        ('m' as libc::c_char),
        ('n' as libc::c_char),
        ('o' as libc::c_char),
        ('p' as libc::c_char),
        ('q' as libc::c_char),
        ('r' as libc::c_char),
        ('s' as libc::c_char),
        ('t' as libc::c_char),
        ('u' as libc::c_char),
        ('v' as libc::c_char),
        ('w' as libc::c_char),
        ('x' as libc::c_char),
        ('y' as libc::c_char),
        ('z' as libc::c_char),
    ];
    let team_count: i32 = (((::std::mem::size_of::<[libc::c_char; 26]>() as usize)
        .wrapping_div((::std::mem::size_of::<libc::c_char>() as usize)))
        as i32);
    let mut direction_ids: [libc::c_char; 2] = [('e' as libc::c_char), ('w' as libc::c_char)];
    let direction_count: i32 = (((::std::mem::size_of::<[libc::c_char; 2]>() as usize)
        .wrapping_div((::std::mem::size_of::<libc::c_char>() as usize)))
        as i32);
    let mut variant_ids: [libc::c_char; 4] = [
        ('a' as libc::c_char),
        ('b' as libc::c_char),
        ('c' as libc::c_char),
        ('d' as libc::c_char),
    ];
    let variant_count: i32 = (((::std::mem::size_of::<[libc::c_char; 4]>() as usize)
        .wrapping_div((::std::mem::size_of::<libc::c_char>() as usize)))
        as i32);
    let min_scenario_index: i32 = 1;
    let max_scenario_index: i32 = 99;
    let mut scenario_name: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    let mut file_name: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    (unsafe { CNC_Editor_Setup_Content_Directory_102(cncdata_directory, CD) });
    (unsafe { CNC_Editor_Load_Mix_Files_99() });
    let mut output_file_name: [libc::c_char; 256] = [(0 as libc::c_char); 256];
    (unsafe {
        libc::snprintf(
            output_file_name.as_mut_ptr() as *mut libc::c_char,
            256_usize as usize,
            c"d:\\TD_Disk%d_Names.txt".as_ptr() as *const libc::c_char,
            (CD),
        )
    });
    let mut names_file: *mut ::libc::FILE =
        libc::fopen((output_file_name.as_mut_ptr()).cast_const(), c"w+".as_ptr());
    {
        let mut team_index: i32 = 0;
        'loop_: while ((team_index) < (team_count)) {
            'for_body: {
                {
                    let mut scenario_index: i32 = min_scenario_index;
                    'loop_: while ((scenario_index) <= (max_scenario_index)) {
                        'for_body: {
                            {
                                let mut direction_index: i32 = 0;
                                'loop_: while ((direction_index) < (direction_count)) {
                                    'for_body: {
                                        {
                                            let mut variant_index: i32 = 0;
                                            'loop_: while ((variant_index) < (variant_count)) {
                                                'for_body: {
                                                    (unsafe {
                                                        sprintf_101(
                                                            scenario_name.as_mut_ptr(),
                                                            c"sc%c%.2d%c%c".as_ptr(),
                                                            Box::new([
                                                                (team_ids[(team_index) as usize]
                                                                    as i32)
                                                                    .into(),
                                                                (scenario_index).into(),
                                                                (direction_ids
                                                                    [(direction_index) as usize]
                                                                    as i32)
                                                                    .into(),
                                                                (variant_ids
                                                                    [(variant_index) as usize]
                                                                    as i32)
                                                                    .into(),
                                                            ]),
                                                        )
                                                    });
                                                    (unsafe {
                                                        sprintf_101(
                                                            file_name.as_mut_ptr(),
                                                            c"%s.INI".as_ptr(),
                                                            Box::new([(scenario_name
                                                                .as_mut_ptr())
                                                            .into()]),
                                                        )
                                                    });
                                                    object_unsafe!(
                                                        file,
                                                        CCFileClass::construct_1(
                                                            (file_name.as_mut_ptr()).cast_const()
                                                        )
                                                    );
                                                    if (unsafe {
                                                        CCFileClass::Is_Available(&raw mut file)
                                                    }) {
                                                        if (unsafe {
                                                            Read_Movies_From_Scenario_Ini_88(
                                                                scenario_name.as_mut_ptr(),
                                                                false,
                                                            )
                                                        }) {
                                                            (unsafe {
                                                                libc:: fprintf ( names_file as *mut ::libc::FILE , c"------------------%s-------------- %s \n" .as_ptr() as *const libc::c_char , ( scenario_name .as_mut_ptr() ) , ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MovieThemeName_17)) .as_mut_ptr() ) , )
                                                            });
                                                            if ((unsafe {
                                                                editor_stricmp_76 ( c"x" .as_ptr() , ( (*std::cell::LazyCell::force_mut(&mut *&raw mut IntroMovie_12)) .as_mut_ptr() ) .cast_const() , )
                                                            }) != (0))
                                                            {
                                                                (unsafe {
                                                                    libc:: fprintf ( names_file as *mut ::libc::FILE , c"<IntroMovieName network=\"client\">%s</IntroMovieName>\n" .as_ptr() as *const libc::c_char , ( (*std::cell::LazyCell::force_mut(&mut *&raw mut IntroMovie_12)) .as_mut_ptr() ) , )
                                                                });
                                                            }
                                                            if ((unsafe {
                                                                editor_stricmp_76 ( c"x" .as_ptr() , ( (*std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_14)) .as_mut_ptr() ) .cast_const() , )
                                                            }) != (0))
                                                            {
                                                                (unsafe {
                                                                    libc:: fprintf ( names_file as *mut ::libc::FILE , c"<BriefMovieName network=\"client\">%s</BriefMovieName>\n" .as_ptr() as *const libc::c_char , ( (*std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_14)) .as_mut_ptr() ) , )
                                                                });
                                                            }
                                                            if ((unsafe {
                                                                editor_stricmp_76 ( c"x" .as_ptr() , ( (*std::cell::LazyCell::force_mut(&mut *&raw mut ActionMovie_13)) .as_mut_ptr() ) .cast_const() , )
                                                            }) != (0))
                                                            {
                                                                (unsafe {
                                                                    libc:: fprintf ( names_file as *mut ::libc::FILE , c"<ActionMovieName network=\"client\">%s</ActionMovieName>\n" .as_ptr() as *const libc::c_char , ( (*std::cell::LazyCell::force_mut(&mut *&raw mut ActionMovie_13)) .as_mut_ptr() ) , )
                                                                });
                                                            }
                                                            if ((unsafe {
                                                                editor_stricmp_76 ( c"x" .as_ptr() , ( (*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_15)) .as_mut_ptr() ) .cast_const() , )
                                                            }) != (0))
                                                            {
                                                                (unsafe {
                                                                    libc:: fprintf ( names_file as *mut ::libc::FILE , c"<WinMovieName network=\"client\">%s</WinMovieName>\n" .as_ptr() as *const libc::c_char , ( (*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_15)) .as_mut_ptr() ) , )
                                                                });
                                                            }
                                                        }
                                                        (unsafe {
                                                            libc::fprintf(
                                                                names_file as *mut ::libc::FILE,
                                                                c"\n".as_ptr()
                                                                    as *const libc::c_char,
                                                            )
                                                        });
                                                    }
                                                }
                                                variant_index.postfix_inc();
                                            }
                                        }
                                    }
                                    direction_index.postfix_inc();
                                }
                            }
                        }
                        scenario_index.prefix_inc();
                    }
                }
            }
            team_index.postfix_inc();
        }
    }
    libc::fclose(names_file);
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_94));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const WindowList_0);
    std::cell::LazyCell::force(&*&raw const BlackPalette_1);
    std::cell::LazyCell::force(&*&raw const GamePalette_2);
    std::cell::LazyCell::force(&*&raw const OriginalPalette_3);
    std::cell::LazyCell::force(&*&raw const WhitePalette_4);
    std::cell::LazyCell::force(&*&raw const ScenPlayer_5);
    std::cell::LazyCell::force(&*&raw const GameToPlay_6);
    std::cell::LazyCell::force(&*&raw const Scenario_7);
    std::cell::LazyCell::force(&*&raw const ScenDir_8);
    std::cell::LazyCell::force(&*&raw const ScenarioName_9);
    std::cell::LazyCell::force(&*&raw const ScenarioCRC_10);
    std::cell::LazyCell::force(&*&raw const BuildLevel_11);
    std::cell::LazyCell::force(&*&raw const IntroMovie_12);
    std::cell::LazyCell::force(&*&raw const ActionMovie_13);
    std::cell::LazyCell::force(&*&raw const BriefMovie_14);
    std::cell::LazyCell::force(&*&raw const WinMovie_15);
    std::cell::LazyCell::force(&*&raw const LoseMovie_16);
    std::cell::LazyCell::force(&*&raw const MovieThemeName_17);
    std::cell::LazyCell::force(&*&raw const Stub_SafeArrayCreateCount_18);
    std::cell::LazyCell::force(&*&raw const Stub_SafeArrayLastVT_19);
    std::cell::LazyCell::force(&*&raw const Stub_SafeArrayLastElements_20);
    std::cell::LazyCell::force(&*&raw const Stub_SafeArrayAccessCount_21);
    std::cell::LazyCell::force(&*&raw const Stub_SafeArrayUnaccessCount_22);
    std::cell::LazyCell::force(&*&raw const Stub_SafeArrayFailAccess_23);
    std::cell::LazyCell::force(&*&raw const Stub_CCFileCtorCount_24);
    std::cell::LazyCell::force(&*&raw const Stub_CCFileLastName_25);
    std::cell::LazyCell::force(&*&raw const Stub_CCFileAvailable_27);
    std::cell::LazyCell::force(&*&raw const Stub_CCFileIsAvailableCount_28);
    std::cell::LazyCell::force(&*&raw const Stub_ClearSearchDrivesCount_29);
    std::cell::LazyCell::force(&*&raw const Stub_ResetRawPathCount_30);
    std::cell::LazyCell::force(&*&raw const Stub_SetSearchDrivesCount_31);
    std::cell::LazyCell::force(&*&raw const Stub_SetSearchDrivesLast_32);
    std::cell::LazyCell::force(&*&raw const Stub_FileReadData_33);
    std::cell::LazyCell::force(&*&raw const Stub_FileReadLen_34);
    std::cell::LazyCell::force(&*&raw const Stub_FileReadCount_35);
    std::cell::LazyCell::force(&*&raw const Stub_FileReadLastSize_36);
    std::cell::LazyCell::force(&*&raw const TheaterData_39);
    std::cell::LazyCell::force(&*&raw const LowTheaterData_40);
    std::cell::LazyCell::force(&*&raw const TheaterIcons_41);
    std::cell::LazyCell::force(&*&raw const Stub_MixFileCtorCount_37);
    std::cell::LazyCell::force(&*&raw const Stub_MixFileCacheCount_42);
    std::cell::LazyCell::force(&*&raw const Stub_MixFileFreeCount_43);
    std::cell::LazyCell::force(&*&raw const Stub_MixFileLastCtor_38);
    std::cell::LazyCell::force(&*&raw const Stub_MixFileFreeLog_44);
    std::cell::LazyCell::force(&*&raw const Stub_TemplateInstance_45);
    std::cell::LazyCell::force(&*&raw const Stub_TemplateRefCount_46);
    std::cell::LazyCell::force(&*&raw const Stub_TemplateLastIndex_47);
    std::cell::LazyCell::force(&*&raw const Map_48);
    std::cell::LazyCell::force(&*&raw const Stub_MapOneTimeEditorCount_49);
    std::cell::LazyCell::force(&*&raw const Stub_MapInitClearCount_50);
    std::cell::LazyCell::force(&*&raw const Stub_MapReadINICount_51);
    std::cell::LazyCell::force(&*&raw const Stub_MapReadINIChecksum_52);
    std::cell::LazyCell::force(&*&raw const Stub_MapReadBinaryCount_53);
    std::cell::LazyCell::force(&*&raw const Stub_MapReadBinaryOK_54);
    std::cell::LazyCell::force(&*&raw const Stub_MapReadBinaryCRC_55);
    std::cell::LazyCell::force(&*&raw const Stub_MapReadBinaryLastRoot_56);
    std::cell::LazyCell::force(&*&raw const Stub_SetScenarioNameCount_57);
    std::cell::LazyCell::force(&*&raw const Stub_SetScenarioNameLastScenario_58);
    std::cell::LazyCell::force(&*&raw const Stub_SetScenarioNameLastPlayer_59);
    std::cell::LazyCell::force(&*&raw const Stub_SetScenarioNameLastDir_60);
    std::cell::LazyCell::force(&*&raw const Stub_SetScenarioNameLastVar_61);
    std::cell::LazyCell::force(&*&raw const Stub_ScenarioNameScript_62);
    std::cell::LazyCell::force(&*&raw const Stub_SetPaletteCount_63);
    std::cell::LazyCell::force(&*&raw const Stub_SetPaletteLast_64);
    std::cell::LazyCell::force(&*&raw const Stub_SetShapeBufferCount_65);
    std::cell::LazyCell::force(&*&raw const Stub_SetShapeBufferLastSize_66);
    std::cell::LazyCell::force(&*&raw const Stub_ReadMoviesCount_67);
    std::cell::LazyCell::force(&*&raw const Stub_ReadMoviesOK_68);
    std::cell::LazyCell::force(&*&raw const Stub_ReadMoviesLastRoot_69);
    std::cell::LazyCell::force(&*&raw const Stub_ReadMoviesLastFresh_70);
    std::cell::LazyCell::force(&*&raw const Stub_DrawStampCount_71);
    std::cell::LazyCell::force(&*&raw const Stub_DrawStampLastIcon_72);
    std::cell::LazyCell::force(&*&raw const EditorMapINIBuffer_92);
    std::cell::LazyCell::force(&*&raw const EditorMapInitialized_93);
    std::cell::LazyCell::force(&*&raw const EDITOR_COMMMAND_SUCCESS_94);
    std::cell::LazyCell::force(&*&raw const EDITOR_COMMMAND_FAILURE_95);
    std::cell::LazyCell::force(&*&raw const MixFileNames_96);
}
