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
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_JP: HousesType = 11;
pub const HousesType_HOUSE_MULTI1: HousesType = 12;
pub const HousesType_HOUSE_MULTI2: HousesType = 13;
pub const HousesType_HOUSE_MULTI3: HousesType = 14;
pub const HousesType_HOUSE_MULTI4: HousesType = 15;
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type ScenarioPlayerEnum = libc::c_char;
pub const ScenarioPlayerEnum_SCEN_PLAYER_NONE: ScenarioPlayerEnum = -1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_SPAIN: ScenarioPlayerEnum = 0;
pub const ScenarioPlayerEnum_SCEN_PLAYER_GREECE: ScenarioPlayerEnum = 1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_USSR: ScenarioPlayerEnum = 2;
pub const ScenarioPlayerEnum_SCEN_PLAYER_JP: ScenarioPlayerEnum = 3;
pub const ScenarioPlayerEnum_SCEN_PLAYER_2PLAYER: ScenarioPlayerEnum = 4;
pub const ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER: ScenarioPlayerEnum = 5;
pub const ScenarioPlayerEnum_SCEN_PLAYER_COUNT: ScenarioPlayerEnum = 6;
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
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_PARTIAL: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 7;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 8;
pub type WindowListIndex = u32;
pub const WindowListIndex_WINDOWX: WindowListIndex = 0;
pub const WindowListIndex_WINDOWY: WindowListIndex = 1;
pub const WindowListIndex_WINDOWWIDTH: WindowListIndex = 2;
pub const WindowListIndex_WINDOWHEIGHT: WindowListIndex = 3;
pub const WindowListIndex_WINDOWFCOL: WindowListIndex = 4;
pub const WindowListIndex_WINDOWBCOL: WindowListIndex = 5;
pub const WindowListIndex_WINDOWCURSORX: WindowListIndex = 6;
pub const WindowListIndex_WINDOWCURSORY: WindowListIndex = 7;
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileCtorCount_12)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileLastName_13))[(0) as usize] =
            (0 as libc::c_char);
        if !(filename).is_null() {
            (unsafe {
                let ___dest: *mut libc::c_char =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileLastName_13))
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize);
                strncpy_14(___dest, filename, ___n)
            });
        }
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Filename).write(std::ptr::null());
        (*this).Filename = std::ptr::null();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileCtorCount_12)).postfix_inc();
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CCINIClass {}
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
pub struct MFCD {
    pub Filename: *const libc::c_char,
}
impl MFCD {
    pub unsafe fn construct(
        this: *mut Self,
        mut filename: *const libc::c_char,
        mut key: *const u32,
    ) {
        (&raw mut (*this).Filename).write(std::ptr::null());
        (*this).Filename = filename;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MFCDCtorCount_29)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MFCDLastCtor_30))[(0) as usize] =
            (0 as libc::c_char);
        if !(filename).is_null() {
            (unsafe {
                let ___dest: *mut libc::c_char =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MFCDLastCtor_30))
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[libc::c_char; 64]>() as usize).wrapping_sub(1_usize);
                strncpy_14(___dest, filename, ___n)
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
        (*this).TType = 65535;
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
    pub Cells: *mut CellClass,
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MapCellX).write(0_i32);
        (&raw mut (*this).MapCellY).write(0_i32);
        (&raw mut (*this).MapCellWidth).write(0_i32);
        (&raw mut (*this).MapCellHeight).write(0_i32);
        (&raw mut (*this).Cells).write(std::ptr::null_mut());
        (*this).MapCellX = 0;
        (*this).MapCellY = 0;
        (*this).MapCellWidth = 0;
        (*this).MapCellHeight = 0;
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScenarioClass {
    pub Scenario: i32,
    pub Theater: i32,
    pub ScenarioName: [libc::c_char; 512],
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Scenario).write(0_i32);
        (&raw mut (*this).Theater).write(0_i32);
        (&raw mut (*this).ScenarioName).write([(0 as libc::c_char); 512]);
        (*this).Scenario = 0;
        (*this).Theater = 0;
        (*this).ScenarioName[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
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
pub struct RGBClass {
    pub Red: u8,
    pub Green: u8,
    pub Blue: u8,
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
)]
pub struct PaletteClass {
    pub Colors: [RGBClass; 256],
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            PaletteClass {
                Colors: [<RGBClass>::default(); 256],
            }
        }
    }
}
pub static mut WindowList_0: std::cell::LazyCell<[[i32; 8]; 16]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 8]; 16] });
pub static mut FastKey_1: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut RunningFromEditor_2: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Whom_3: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { HousesType_HOUSE_NONE });
pub static mut BuildLevel_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut NewINIFormat_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn XY_Cell_54(mut x: i32, mut y: i32) -> i16 {
    return (((((y) & (127)) << (7)) | ((x) & (127))) as i16);
}
pub unsafe fn Cell_X_55(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (127));
}
pub unsafe fn Cell_Y_56(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (7)) & (127));
}
pub unsafe fn editor_stricmp_57(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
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
pub unsafe fn editor_strnlen_58(mut s: *const libc::c_char, mut maxlen: usize) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while ((n) < (maxlen)) && (((*s.offset((n) as isize)) as i32) != (0)) {
        n.postfix_inc();
    }
    return n;
}
pub static mut Stub_SafeArrayCreateCount_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SafeArrayLastVT_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SafeArrayLastElements_8: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut Stub_SafeArrayAccessCount_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SafeArrayUnaccessCount_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SafeArrayFailAccess_11: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn SafeArrayCreate_59(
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayCreateCount_6)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayLastVT_7)) = (vt as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayLastElements_8)) = elems;
    return arr;
}
pub unsafe fn SafeArrayAccessData_60(
    mut psa: *mut tagSAFEARRAY,
    mut ppvData: *mut *mut ::libc::c_void,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayAccessCount_9)).postfix_inc();
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayFailAccess_11)) != 0) {
        return -1_i32;
    }
    (*ppvData) = (*psa).data;
    return 0;
}
pub unsafe fn SafeArrayUnaccessData_61(mut psa: *mut tagSAFEARRAY) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayUnaccessCount_10)).postfix_inc();
    return 0;
}
pub static mut Stub_CCFileCtorCount_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_CCFileLastName_13: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut Stub_CCFileAvailable_15: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_CCFileIsAvailableCount_16: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ClearSearchDrivesCount_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ResetRawPathCount_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SetSearchDrivesCount_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_SetSearchDrivesLast_20: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
impl CCFileClass {}
impl CCFileClass {
    pub unsafe fn Is_Available(this: *mut Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileIsAvailableCount_16))
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileAvailable_15)) != (0));
    }
}
impl CCFileClass {
    pub unsafe fn Clear_Search_Drives() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ClearSearchDrivesCount_17))
            .postfix_inc();
    }
}
impl CCFileClass {
    pub unsafe fn Reset_Raw_Path() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ResetRawPathCount_18)).postfix_inc();
    }
}
impl CCFileClass {
    pub unsafe fn Set_Search_Drives(mut path: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetSearchDrivesCount_19))
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetSearchDrivesLast_20))
            [(0) as usize] = (0 as libc::c_char);
        if !(path).is_null() {
            (unsafe {
                let ___dest: *mut libc::c_char =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetSearchDrivesLast_20))
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize);
                strncpy_14(___dest, (path).cast_const(), ___n)
            });
        }
    }
}
pub static mut Stub_INILoadResult_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut Stub_INIGetIntValue_22: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -999_i32 });
pub static mut Stub_INILoadCount_23: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_INIGetIntCount_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_INILoadLastFile_25: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut Stub_INIGetIntLastSection_26: std::cell::LazyCell<[libc::c_char; 64]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 64] });
pub static mut Stub_INIGetIntLastKey_27: std::cell::LazyCell<[libc::c_char; 64]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 64] });
pub static mut Stub_INIGetIntLastDef_28: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl CCINIClass {
    pub unsafe fn Load(this: *mut Self, file: *mut CCFileClass, mut system: bool) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INILoadCount_23)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INILoadLastFile_25))[(0) as usize] =
            (0 as libc::c_char);
        if !((*file).Filename).is_null() {
            (unsafe {
                let ___dest: *mut libc::c_char =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INILoadLastFile_25))
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize);
                strncpy_14(___dest, (*file).Filename, ___n)
            });
        }
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INILoadResult_21));
    }
}
impl CCINIClass {
    pub unsafe fn Get_Int(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut key: *const libc::c_char,
        mut def: i32,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INIGetIntCount_24)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INIGetIntLastSection_26))
            [(0) as usize] = (0 as libc::c_char);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INIGetIntLastKey_27))[(0) as usize] =
            (0 as libc::c_char);
        if !(section).is_null() {
            (unsafe {
                let ___dest: *mut libc::c_char =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INIGetIntLastSection_26))
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[libc::c_char; 64]>() as usize).wrapping_sub(1_usize);
                strncpy_14(___dest, section, ___n)
            });
        }
        if !(key).is_null() {
            (unsafe {
                let ___dest: *mut libc::c_char =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INIGetIntLastKey_27))
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[libc::c_char; 64]>() as usize).wrapping_sub(1_usize);
                strncpy_14(___dest, key, ___n)
            });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INIGetIntLastDef_28)) = def;
        return if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INIGetIntValue_22))
            == (-999_i32))
        {
            def
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INIGetIntValue_22))
        };
    }
}
pub static mut Stub_MFCDCtorCount_29: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_MFCDCacheCount_31: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_MFCDFreeCount_32: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_MFCDLastCtor_30: std::cell::LazyCell<[libc::c_char; 64]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 64] });
pub static mut Stub_MFCDFreeLog_33: std::cell::LazyCell<[libc::c_char; 4096]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 4096] });
impl MFCD {}
impl MFCD {
    pub unsafe fn Cache(this: *mut Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MFCDCacheCount_31)).postfix_inc();
        return true;
    }
}
impl MFCD {
    pub unsafe fn Free(mut filename: *const libc::c_char) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MFCDFreeCount_32)).postfix_inc();
        let mut used: usize = libc::strlen(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MFCDFreeLog_33)).as_mut_ptr())
                .cast_const(),
        );
        if (!(filename).is_null())
            && ((((used).wrapping_add(libc::strlen(filename))).wrapping_add(2_usize))
                < (::std::mem::size_of::<[libc::c_char; 4096]>()))
        {
            (unsafe {
                strcat_62(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MFCDFreeLog_33))
                        .as_mut_ptr(),
                    filename,
                )
            });
            (unsafe {
                strcat_62(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MFCDFreeLog_33))
                        .as_mut_ptr(),
                    c";".as_ptr(),
                )
            });
        }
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
            strcpy_63(
                template_name,
                ((*this).Stub_TemplateName.as_mut_ptr()).cast_const(),
            )
        });
        (*icon) = (*this).Stub_TemplateIcon;
        (*image_data) = (*this).Stub_ImageData;
        return true;
    }
}
pub static mut Stub_TemplateInstance_34: std::cell::LazyCell<TemplateTypeClass> =
    std::cell::LazyCell::new(|| unsafe { <TemplateTypeClass>::default() });
pub static mut Stub_TemplateRefCount_35: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_TemplateLastIndex_36: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl TemplateTypeClass {
    pub unsafe fn As_Reference(mut index: i32) -> *const TemplateTypeClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TemplateRefCount_35)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TemplateLastIndex_36)) = index;
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TemplateInstance_34));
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
pub static mut Map_37: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Stub_MapOneTimeCount_38: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_MapInitClearCount_39: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_MapReadINICount_40: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
impl MapClass {
    pub unsafe fn One_Time(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapOneTimeCount_38)).postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Init_Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapInitClearCount_39)).postfix_inc();
    }
}
impl MapClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapReadINICount_40)).postfix_inc();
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
    pub unsafe fn operator_index_5(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut (*(unsafe { MapClass::Ensure_Cells(this) }).offset((cell as u16) as isize));
    }
}
impl MapClass {
    pub unsafe fn operator_index_6(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut (*(unsafe { MapClass::Ensure_Cells(this) }).offset((cell) as isize));
    }
}
pub static mut Scen_41: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Stub_ScenSetNameCount_42: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ScenSetNameLastScenario_43: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ScenSetNameLastPlayer_44: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ScenSetNameLastDir_45: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ScenSetNameLastVar_46: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_ScenNameScript_47: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
impl ScenarioClass {
    pub unsafe fn Set_Scenario_Name(
        this: *mut Self,
        mut scenario: i32,
        mut player: ScenarioPlayerEnum,
        mut dir: ScenarioDirEnum,
        mut var: ScenarioVarEnum,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ScenSetNameCount_42)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ScenSetNameLastScenario_43)) =
            scenario;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ScenSetNameLastPlayer_44)) =
            (player as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ScenSetNameLastDir_45)) = (dir as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ScenSetNameLastVar_46)) = (var as i32);
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).ScenarioName.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize);
            strncpy_14(
                ___dest,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ScenNameScript_47))
                    .as_mut_ptr())
                .cast_const(),
                ___n,
            )
        });
        (*this).ScenarioName
            [((::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize))] =
            (0 as libc::c_char);
    }
}
pub static mut Stub_DrawStampCount_48: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_DrawStampLastIcon_49: std::cell::LazyCell<i32> =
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawStampCount_48)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawStampLastIcon_49)) = icon;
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
pub static mut GamePalette_50: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe { <PaletteClass>::default() });
impl RGBClass {
    pub unsafe fn Red_Component(this: *const Self) -> i32 {
        return ((((*this).Red as i32) << (2)) | (((*this).Red as i32) >> (6)));
    }
}
impl RGBClass {
    pub unsafe fn Green_Component(this: *const Self) -> i32 {
        return ((((*this).Green as i32) << (2)) | (((*this).Green as i32) >> (6)));
    }
}
impl RGBClass {
    pub unsafe fn Blue_Component(this: *const Self) -> i32 {
        return ((((*this).Blue as i32) << (2)) | (((*this).Blue as i32) >> (6)));
    }
}
impl PaletteClass {
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut RGBClass {
        return &mut (*this).Colors[(index) as usize];
    }
}
pub static mut Stub_DLLStartupCount_51: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_DLLStartupLast_52: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut Stub_DLLStartupResult_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn DLL_Startup_64(mut command_line: *const libc::c_char) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DLLStartupCount_51)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DLLStartupLast_52))[(0) as usize] =
        (0 as libc::c_char);
    if !(command_line).is_null() {
        (unsafe {
            let ___dest: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DLLStartupLast_52))
                    .as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize);
            strncpy_14(___dest, command_line, ___n)
        });
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DLLStartupResult_53));
}
pub unsafe fn Stub_ResetRecorders_65() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayCreateCount_6)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayLastVT_7)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayLastElements_8)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayAccessCount_9)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SafeArrayUnaccessCount_10)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileCtorCount_12)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileLastName_13))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_CCFileIsAvailableCount_16)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ClearSearchDrivesCount_17)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ResetRawPathCount_18)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetSearchDrivesCount_19)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_SetSearchDrivesLast_20))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INILoadCount_23)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INIGetIntCount_24)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INILoadLastFile_25))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INIGetIntLastSection_26))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INIGetIntLastKey_27))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_INIGetIntLastDef_28)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MFCDCtorCount_29)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MFCDCacheCount_31)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MFCDFreeCount_32)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MFCDLastCtor_30))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MFCDFreeLog_33))[(0) as usize] =
        (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TemplateRefCount_35)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_TemplateLastIndex_36)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapOneTimeCount_38)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapInitClearCount_39)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_MapReadINICount_40)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_ScenSetNameCount_42)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawStampCount_48)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DrawStampLastIcon_49)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DLLStartupCount_51)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_DLLStartupLast_52))[(0) as usize] =
        (0 as libc::c_char);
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
pub static mut EditorMapINIBuffer_66: std::cell::LazyCell<[libc::c_char; 131072]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 131072] });
pub static mut EditorMapInitialized_67: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut EDITOR_COMMMAND_SUCCESS_68: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut EDITOR_COMMMAND_FAILURE_69: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut CD1Path_70: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"\\RED_ALERT\\CD1\\".as_ptr() });
pub static mut CD2Path_71: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"\\RED_ALERT\\COUNTERSTRIKE\\".as_ptr() });
pub static mut CD3Path_72: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"\\RED_ALERT\\AFTERMATH\\".as_ptr() });
pub static mut RedAlertINI_73: std::cell::LazyCell<[libc::c_char; 260]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 260] });
pub unsafe fn CNC_Editor_Startup_74() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningFromEditor_2)) = true;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_69));
}
pub unsafe fn CNC_Editor_Cleanup_75() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_68));
}
pub unsafe fn CNC_Editor_Load_Mix_Files_76() {
    let mut MixFileNames: [*const libc::c_char; 15] = [
        c"MAIN.MIX".as_ptr(),
        c"REDALERT.MIX".as_ptr(),
        c"EXPAND2.MIX".as_ptr(),
        c"EXPAND.MIX".as_ptr(),
        c"HIRES1.MIX".as_ptr(),
        c"GENERAL.MIX".as_ptr(),
        c"LOCAL.MIX".as_ptr(),
        c"HIRES.MIX".as_ptr(),
        c"NCHIRES.MIX".as_ptr(),
        c"CONQUER.MIX".as_ptr(),
        c"RUSSIAN.MIX".as_ptr(),
        c"ALLIES.MIX".as_ptr(),
        c"SNOW.MIX".as_ptr(),
        c"TEMPERAT.MIX".as_ptr(),
        c"INTERIOR.MIX".as_ptr(),
    ];
    let mut count: i32 = (((::std::mem::size_of::<[*const libc::c_char; 15]>() as usize)
        .wrapping_div((::std::mem::size_of::<*const libc::c_char>() as usize)))
        as i32);
    {
        let mut i: i32 = ((count) - (1));
        'loop_: while ((i) >= (0)) {
            'for_body: {
                (unsafe { MFCD::Free(MixFileNames[(i) as usize]) });
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                let mut file: *mut MFCD = {
                    let __p: *mut MFCD = Box::leak(Box::new(<MFCD>::zero_init()));
                    MFCD::construct(
                        __p,
                        MixFileNames[(i) as usize],
                        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_1))
                            as *mut u32)
                            .cast_const(),
                    );
                    __p
                };
                (unsafe { MFCD::Cache(&raw mut (*file)) });
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn CNC_Editor_Setup_Content_Directory_77(
    mut cncdata_directory: *mut libc::c_char,
    mut CD: i32,
    content_directory: *mut [libc::c_char; 260],
) {
    'switch: {
        match { CD } {
            __v if __v == 2 => {
                (unsafe {
                    sprintf_78(
                        (*content_directory).as_mut_ptr(),
                        c"%s%s".as_ptr(),
                        Box::new([
                            (cncdata_directory).into(),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut CD2Path_71)).into(),
                        ]),
                    )
                });
                break 'switch;
            }
            __v if __v == 3 => {
                (unsafe {
                    sprintf_78(
                        (*content_directory).as_mut_ptr(),
                        c"%s%s".as_ptr(),
                        Box::new([
                            (cncdata_directory).into(),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut CD3Path_72)).into(),
                        ]),
                    )
                });
                break 'switch;
            }
            _ => {
                (unsafe {
                    sprintf_78(
                        (*content_directory).as_mut_ptr(),
                        c"%s%s".as_ptr(),
                        Box::new([
                            (cncdata_directory).into(),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut CD1Path_70)).into(),
                        ]),
                    )
                });
                break 'switch;
            }
        }
    };
    (unsafe {
        sprintf_78(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut RedAlertINI_73)).as_mut_ptr(),
            c"%sREDALERT.INI".as_ptr(),
            Box::new([((*content_directory).as_mut_ptr()).into()]),
        )
    });
    if ((libc::strlen(((*content_directory).as_mut_ptr()).cast_const())) != (0_usize)) {
        (unsafe { CCFileClass::Clear_Search_Drives() });
        (unsafe { CCFileClass::Reset_Raw_Path() });
        let mut dll_dir: *mut libc::c_char =
            libcc2rs::strdup_unsafe(((*content_directory).as_mut_ptr()).cast_const());
        (unsafe { CCFileClass::Set_Search_Drives(dll_dir) });
        libcc2rs::free_unsafe((dll_dir as *mut ::libc::c_void));
    }
}
pub unsafe fn CNC_Editor_Load_Map_79(
    mut cncdata_directory: *mut libc::c_char,
    mut house_name: *mut libc::c_char,
    mut scenario_index: i32,
    mut east_west: *mut libc::c_char,
    mut variant: *mut libc::c_char,
) -> i32 {
    (unsafe { CNC_Editor_Clear_Map_80() });
    let mut scen_player: ScenarioPlayerEnum = (0 as libc::c_char);
    let mut CD: i32 = 1;
    if ((unsafe { editor_stricmp_57((house_name).cast_const(), c"SPAIN".as_ptr()) }) == (0)) {
        scen_player = ScenarioPlayerEnum_SCEN_PLAYER_SPAIN;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_3)) = HousesType_HOUSE_GOOD;
        if ((scenario_index) >= (40)) {
            CD = 3;
        } else if ((scenario_index) >= (15)) {
            CD = 2;
        }
    }
    if ((unsafe { editor_stricmp_57((house_name).cast_const(), c"GREECE".as_ptr()) }) == (0))
        || ((unsafe { editor_stricmp_57((house_name).cast_const(), c"ALLY".as_ptr()) }) == (0))
    {
        scen_player = ScenarioPlayerEnum_SCEN_PLAYER_GREECE;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_3)) = HousesType_HOUSE_GOOD;
        if ((scenario_index) >= (40)) {
            CD = 3;
        } else if ((scenario_index) >= (15)) {
            CD = 2;
        }
    }
    if ((unsafe { editor_stricmp_57((house_name).cast_const(), c"USSR".as_ptr()) }) == (0)) {
        scen_player = ScenarioPlayerEnum_SCEN_PLAYER_USSR;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_3)) = HousesType_HOUSE_BAD;
        if ((scenario_index) >= (40)) {
            CD = 3;
        } else if ((scenario_index) >= (15)) {
            CD = 2;
        }
    }
    if ((unsafe { editor_stricmp_57((house_name).cast_const(), c"MULTI".as_ptr()) }) == (0)) {
        scen_player = ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_3)) = HousesType_HOUSE_MULTI1;
        if ((scenario_index) >= (25)) {
            CD = 3;
        }
    }
    if ((unsafe { editor_stricmp_57((house_name).cast_const(), c"JAPAN".as_ptr()) }) == (0)) {
        scen_player = ScenarioPlayerEnum_SCEN_PLAYER_JP;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_3)) = HousesType_HOUSE_JP;
    }
    let mut content_directory: [libc::c_char; 260] = [(0 as libc::c_char); 260];
    (unsafe {
        CNC_Editor_Setup_Content_Directory_77(cncdata_directory, CD, &mut content_directory)
    });
    let mut command_line: [libc::c_char; 260] = [(0 as libc::c_char); 260];
    (unsafe {
        sprintf_78(
            command_line.as_mut_ptr(),
            c"-CD%s".as_ptr(),
            Box::new([(content_directory.as_mut_ptr()).into()]),
        )
    });
    (unsafe { DLL_Startup_64((command_line.as_mut_ptr()).cast_const()) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_41)).Scenario = scenario_index;
    let mut scen_dir: ScenarioDirEnum = (0 as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_4)) = 7;
    if ((unsafe { editor_stricmp_57((east_west).cast_const(), c"w".as_ptr()) }) == (0)) {
        scen_dir = ScenarioDirEnum_SCEN_DIR_WEST;
    } else {
        scen_dir = ScenarioDirEnum_SCEN_DIR_EAST;
    }
    let mut variant_enum: ScenarioVarEnum = (0 as libc::c_char);
    if ((unsafe { editor_stricmp_57((variant).cast_const(), c"b".as_ptr()) }) == (0)) {
        variant_enum = ScenarioVarEnum_SCEN_VAR_B;
    } else if ((unsafe { editor_stricmp_57((variant).cast_const(), c"c".as_ptr()) }) == (0)) {
        variant_enum = ScenarioVarEnum_SCEN_VAR_C;
    } else if ((unsafe { editor_stricmp_57((variant).cast_const(), c"d".as_ptr()) }) == (0)) {
        variant_enum = ScenarioVarEnum_SCEN_VAR_D;
    } else {
        variant_enum = ScenarioVarEnum_SCEN_VAR_A;
    }
    (unsafe {
        let _scenario: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_41)).Scenario;
        ScenarioClass::Set_Scenario_Name(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_41)),
            _scenario,
            scen_player,
            scen_dir,
            variant_enum,
        )
    });
    return (unsafe { LoadScenario_81() });
}
pub unsafe fn CNC_Editor_Load_Map_By_Scenario_Name_82(
    mut cncdata_directory: *mut libc::c_char,
    mut scenario_name: *mut libc::c_char,
) -> i32 {
    let mut CD: i32 = 3;
    if ((unsafe { editor_strnlen_58((scenario_name).cast_const(), 260_usize) }) >= (3_usize))
        && ((((*scenario_name.offset((2) as isize)) as i32) == (('a' as libc::c_char) as i32))
            || (((*scenario_name.offset((2) as isize)) as i32) == (('A' as libc::c_char) as i32)))
    {
        CD = 2;
    }
    (unsafe { CNC_Editor_Clear_Map_80() });
    let mut content_directory: [libc::c_char; 260] = [(0 as libc::c_char); 260];
    (unsafe {
        CNC_Editor_Setup_Content_Directory_77(cncdata_directory, CD, &mut content_directory)
    });
    let mut command_line: [libc::c_char; 260] = [(0 as libc::c_char); 260];
    (unsafe {
        sprintf_78(
            command_line.as_mut_ptr(),
            c"-CD%s".as_ptr(),
            Box::new([(content_directory.as_mut_ptr()).into()]),
        )
    });
    (unsafe { DLL_Startup_64((command_line.as_mut_ptr()).cast_const()) });
    (unsafe {
        libc::snprintf(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_41))
                .ScenarioName
                .as_mut_ptr() as *mut libc::c_char,
            (((256) + (256)) as usize) as usize,
            c"%s.ini".as_ptr() as *const libc::c_char,
            (scenario_name),
        )
    });
    return (unsafe { LoadScenario_81() });
}
pub unsafe fn LoadScenario_81() -> i32 {
    object_unsafe!(
        file,
        CCFileClass::construct_1(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_41))
                .ScenarioName
                .as_mut_ptr())
            .cast_const()
        )
    );
    if !(unsafe { CCFileClass::Is_Available(&raw mut file) }) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_69));
    }
    let mut ini: CCINIClass = <CCINIClass>::default();
    let mut result: i32 = (unsafe { CCINIClass::Load(&raw mut ini, &mut file, true) });
    if ((result) == (0)) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_69));
    }
    if ((result) == (2)) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_41)).ScenarioName[(2) as usize]
            as i32)
            != (('M' as libc::c_char) as i32))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_41)).Scenario) >= (25))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_69));
        }
    }
    let BASIC: *const libc::c_char = c"Basic".as_ptr();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut NewINIFormat_5)) =
        (unsafe { CCINIClass::Get_Int(&raw mut ini, BASIC, c"NewINIFormat".as_ptr(), 0) });
    (unsafe {
        MapClass::One_Time(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_37)))
    });
    (unsafe {
        MapClass::Read_INI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_37)),
            &mut ini,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut EditorMapInitialized_67)) = true;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_68));
}
pub unsafe fn CNC_Editor_Clear_Map_80() -> i32 {
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut EditorMapInitialized_67)) {
        (unsafe {
            MapClass::Init_Clear(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_37)))
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut EditorMapInitialized_67)) = false;
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_68));
    } else {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_69));
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_69));
}
pub unsafe fn CNC_Editor_Get_Map_Stats_83(
    map_width: *mut i32,
    map_height: *mut i32,
    theater: *mut i32,
) -> i32 {
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut EditorMapInitialized_67)) {
        (*map_width) =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_37)).MapCellWidth) + (1));
        (*map_height) =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_37)).MapCellHeight) + (1));
        (*theater) = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_41)).Theater;
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_68));
    }
    (*map_width) = -1_i32;
    (*map_height) = -1_i32;
    (*theater) = -1_i32;
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_69));
}
pub unsafe fn CNC_Editor_Get_Cell_Data_By_Index_84(
    mut cell_index: i32,
    mut cell_name: *mut libc::c_char,
    mut cell_name_size: u32,
    template_type: *mut i32,
    template_icon_index: *mut i32,
) -> i32 {
    let mut index: i16 = (cell_index as i16);
    let mut cellptr: *mut CellClass = (&mut (*(unsafe {
        MapClass::operator_index_5(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_37)),
            index,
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
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_68));
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_69));
}
pub unsafe fn CNC_Editor_Get_Cell_Data_85(
    mut x: i32,
    mut y: i32,
    mut cell_name: *mut libc::c_char,
    mut cell_name_size: u32,
    template_type: *mut i32,
    template_icon_index: *mut i32,
) -> i32 {
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut EditorMapInitialized_67)) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_69));
    }
    let mut map_cell_x: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_37)).MapCellX;
    let mut map_cell_y: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_37)).MapCellY;
    let mut map_cell_width: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_37)).MapCellWidth;
    let mut map_cell_height: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_37)).MapCellHeight;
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
    let mut cell: i16 = (unsafe { XY_Cell_54(((map_cell_x) + (x)), ((map_cell_y) + (y))) });
    return (unsafe {
        CNC_Editor_Get_Cell_Data_By_Index_84(
            (cell as i32),
            cell_name,
            cell_name_size,
            template_type,
            template_icon_index,
        )
    });
}
pub unsafe fn CNC_Editor_Get_Cell_Texture_Buffer_86(
    mut x: i32,
    mut y: i32,
    out_width: *mut i32,
    out_height: *mut i32,
    out_texture_array: *mut *mut tagSAFEARRAY,
) -> i32 {
    let mut map_cell_x: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_37)).MapCellX;
    let mut map_cell_y: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_37)).MapCellY;
    let mut map_cell_width: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_37)).MapCellWidth;
    let mut map_cell_height: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_37)).MapCellHeight;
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
    let mut cell: i16 = (unsafe { XY_Cell_54(((map_cell_x) + (x)), ((map_cell_y) + (y))) });
    let mut cellptr: *mut CellClass = (&mut (*(unsafe {
        MapClass::operator_index_5(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_37)),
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
            (unsafe { SafeArrayCreate_59(17_u16, 1_u32, (&mut Bound as *mut tagSAFEARRAYBOUND)) });
        let mut out_buffer: *mut u8 = std::ptr::null_mut();
        let mut hr: i32 = (unsafe {
            SafeArrayAccessData_60(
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
                                    let mut palette_index: i32 = ((*pallete_index_ptr) as i32);
                                    (*out_buffer_ptr.offset((0) as isize)) = ((unsafe {
                                        RGBClass::Red_Component(
                                            &raw const (*(unsafe {
                                                PaletteClass::operator_index(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut GamePalette_50,
                                                    )),
                                                    palette_index,
                                                )
                                            })),
                                        )
                                    })
                                        as u8);
                                    (*out_buffer_ptr.offset((1) as isize)) = ((unsafe {
                                        RGBClass::Green_Component(
                                            &raw const (*(unsafe {
                                                PaletteClass::operator_index(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut GamePalette_50,
                                                    )),
                                                    palette_index,
                                                )
                                            })),
                                        )
                                    })
                                        as u8);
                                    (*out_buffer_ptr.offset((2) as isize)) = ((unsafe {
                                        RGBClass::Blue_Component(
                                            &raw const (*(unsafe {
                                                PaletteClass::operator_index(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut GamePalette_50,
                                                    )),
                                                    palette_index,
                                                )
                                            })),
                                        )
                                    })
                                        as u8);
                                }
                                x.prefix_inc();
                            }
                        }
                    }
                    y.prefix_inc();
                }
            }
            (unsafe { SafeArrayUnaccessData_61((*out_texture_array)) });
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_68));
        }
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_69));
}
pub unsafe fn CNC_Editor_Get_Template_Data_87(
    mut template_type_index: i32,
    template_points: *mut *mut tagSAFEARRAY,
) -> i32 {
    if ((template_type_index) >= (401)) || ((template_type_index) == (65535)) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_69));
    }
    let template_type: *const TemplateTypeClass =
        (unsafe { TemplateTypeClass::As_Reference((template_type_index as i32)) });
    if (unsafe { TemplateTypeClass::Get_Image_Data(&raw const (*template_type)) }).is_null() {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_69));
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
        (unsafe { SafeArrayCreate_59(3_u16, 1_u32, (&mut bounds as *mut tagSAFEARRAYBOUND)) });
    let mut pData: *mut i32 = std::ptr::null_mut();
    let mut hr: i32 = (unsafe {
        SafeArrayAccessData_60(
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
                    let mut x: i32 = (unsafe { Cell_X_55(cell) });
                    let mut y: i32 = (unsafe { Cell_Y_56(cell) });
                    (*pData.offset(((i) * (2)) as isize)) = x;
                    (*pData.offset((((i) * (2)) + (1)) as isize)) = y;
                }
                i.postfix_inc();
            }
        }
        (unsafe { SafeArrayUnaccessData_61((*template_points)) });
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_68));
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_FAILURE_69));
}
pub unsafe fn CNC_Editor_Get_Scenario_Names_88(mut cncdata_directory: *mut libc::c_char) -> i32 {
    let mut content_directory: [libc::c_char; 260] = [(0 as libc::c_char); 260];
    (unsafe {
        CNC_Editor_Setup_Content_Directory_77(
            cncdata_directory,
            (false as i32),
            &mut content_directory,
        )
    });
    let mut command_line: [libc::c_char; 260] = [(0 as libc::c_char); 260];
    (unsafe {
        sprintf_78(
            command_line.as_mut_ptr(),
            c"-CD%s".as_ptr(),
            Box::new([(content_directory.as_mut_ptr()).into()]),
        )
    });
    (unsafe { DLL_Startup_64((command_line.as_mut_ptr()).cast_const()) });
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
    let mut variant_ids: [libc::c_char; 26] = [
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
    let variant_count: i32 = (((::std::mem::size_of::<[libc::c_char; 26]>() as usize)
        .wrapping_div((::std::mem::size_of::<libc::c_char>() as usize)))
        as i32);
    let min_scenario_index: i32 = 1;
    let max_scenario_index: i32 = 99;
    let mut scenario_name: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    let mut file_name: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    let mut names_file: *mut ::libc::FILE =
        libc::fopen(c"d:\\RA_Disk2.txt".as_ptr(), c"w+".as_ptr());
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
                                                        sprintf_78(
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
                                                        sprintf_78(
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
                                                        (unsafe {
                                                            libc::fprintf(
                                                                names_file as *mut ::libc::FILE,
                                                                c"%s\n".as_ptr()
                                                                    as *const libc::c_char,
                                                                (scenario_name.as_mut_ptr()),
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
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EDITOR_COMMMAND_SUCCESS_68));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const WindowList_0);
    std::cell::LazyCell::force(&*&raw const FastKey_1);
    std::cell::LazyCell::force(&*&raw const RunningFromEditor_2);
    std::cell::LazyCell::force(&*&raw const Whom_3);
    std::cell::LazyCell::force(&*&raw const BuildLevel_4);
    std::cell::LazyCell::force(&*&raw const NewINIFormat_5);
    std::cell::LazyCell::force(&*&raw const Stub_SafeArrayCreateCount_6);
    std::cell::LazyCell::force(&*&raw const Stub_SafeArrayLastVT_7);
    std::cell::LazyCell::force(&*&raw const Stub_SafeArrayLastElements_8);
    std::cell::LazyCell::force(&*&raw const Stub_SafeArrayAccessCount_9);
    std::cell::LazyCell::force(&*&raw const Stub_SafeArrayUnaccessCount_10);
    std::cell::LazyCell::force(&*&raw const Stub_SafeArrayFailAccess_11);
    std::cell::LazyCell::force(&*&raw const Stub_CCFileCtorCount_12);
    std::cell::LazyCell::force(&*&raw const Stub_CCFileLastName_13);
    std::cell::LazyCell::force(&*&raw const Stub_CCFileAvailable_15);
    std::cell::LazyCell::force(&*&raw const Stub_CCFileIsAvailableCount_16);
    std::cell::LazyCell::force(&*&raw const Stub_ClearSearchDrivesCount_17);
    std::cell::LazyCell::force(&*&raw const Stub_ResetRawPathCount_18);
    std::cell::LazyCell::force(&*&raw const Stub_SetSearchDrivesCount_19);
    std::cell::LazyCell::force(&*&raw const Stub_SetSearchDrivesLast_20);
    std::cell::LazyCell::force(&*&raw const Stub_INILoadResult_21);
    std::cell::LazyCell::force(&*&raw const Stub_INIGetIntValue_22);
    std::cell::LazyCell::force(&*&raw const Stub_INILoadCount_23);
    std::cell::LazyCell::force(&*&raw const Stub_INIGetIntCount_24);
    std::cell::LazyCell::force(&*&raw const Stub_INILoadLastFile_25);
    std::cell::LazyCell::force(&*&raw const Stub_INIGetIntLastSection_26);
    std::cell::LazyCell::force(&*&raw const Stub_INIGetIntLastKey_27);
    std::cell::LazyCell::force(&*&raw const Stub_INIGetIntLastDef_28);
    std::cell::LazyCell::force(&*&raw const Stub_MFCDCtorCount_29);
    std::cell::LazyCell::force(&*&raw const Stub_MFCDCacheCount_31);
    std::cell::LazyCell::force(&*&raw const Stub_MFCDFreeCount_32);
    std::cell::LazyCell::force(&*&raw const Stub_MFCDLastCtor_30);
    std::cell::LazyCell::force(&*&raw const Stub_MFCDFreeLog_33);
    std::cell::LazyCell::force(&*&raw const Stub_TemplateInstance_34);
    std::cell::LazyCell::force(&*&raw const Stub_TemplateRefCount_35);
    std::cell::LazyCell::force(&*&raw const Stub_TemplateLastIndex_36);
    std::cell::LazyCell::force(&*&raw const Map_37);
    std::cell::LazyCell::force(&*&raw const Stub_MapOneTimeCount_38);
    std::cell::LazyCell::force(&*&raw const Stub_MapInitClearCount_39);
    std::cell::LazyCell::force(&*&raw const Stub_MapReadINICount_40);
    std::cell::LazyCell::force(&*&raw const Scen_41);
    std::cell::LazyCell::force(&*&raw const Stub_ScenSetNameCount_42);
    std::cell::LazyCell::force(&*&raw const Stub_ScenSetNameLastScenario_43);
    std::cell::LazyCell::force(&*&raw const Stub_ScenSetNameLastPlayer_44);
    std::cell::LazyCell::force(&*&raw const Stub_ScenSetNameLastDir_45);
    std::cell::LazyCell::force(&*&raw const Stub_ScenSetNameLastVar_46);
    std::cell::LazyCell::force(&*&raw const Stub_ScenNameScript_47);
    std::cell::LazyCell::force(&*&raw const Stub_DrawStampCount_48);
    std::cell::LazyCell::force(&*&raw const Stub_DrawStampLastIcon_49);
    std::cell::LazyCell::force(&*&raw const GamePalette_50);
    std::cell::LazyCell::force(&*&raw const Stub_DLLStartupCount_51);
    std::cell::LazyCell::force(&*&raw const Stub_DLLStartupLast_52);
    std::cell::LazyCell::force(&*&raw const Stub_DLLStartupResult_53);
    std::cell::LazyCell::force(&*&raw const EditorMapINIBuffer_66);
    std::cell::LazyCell::force(&*&raw const EditorMapInitialized_67);
    std::cell::LazyCell::force(&*&raw const EDITOR_COMMMAND_SUCCESS_68);
    std::cell::LazyCell::force(&*&raw const EDITOR_COMMMAND_FAILURE_69);
    std::cell::LazyCell::force(&*&raw const CD1Path_70);
    std::cell::LazyCell::force(&*&raw const CD2Path_71);
    std::cell::LazyCell::force(&*&raw const CD3Path_72);
    std::cell::LazyCell::force(&*&raw const RedAlertINI_73);
}
