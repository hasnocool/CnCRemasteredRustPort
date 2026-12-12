extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type anon_0 = u32;
pub const anon_0_TPF_6PT_GRAD: anon_0 = 6;
pub const anon_0_TPF_NOSHADOW: anon_0 = 16;
pub const anon_0_TPF_CENTER: anon_0 = 256;
pub const anon_0_TPF_MEDIUM_COLOR: anon_0 = 4096;
pub const anon_0_TPF_BRIGHT_COLOR: anon_0 = 8192;
pub const anon_0_TPF_USE_GRAD_PAL: anon_0 = 16384;
pub type anon_1 = u32;
pub const anon_1_LEFTPRESS: anon_1 = 1;
pub const anon_1_LEFTHELD: anon_1 = 2;
pub const anon_1_LEFTRELEASE: anon_1 = 4;
pub const anon_1_RIGHTPRESS: anon_1 = 16;
pub const anon_1_KEYBOARD: anon_1 = 256;
pub type ScenarioPlayerType = libc::c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_SPAIN: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_GREECE: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_USSR: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 6;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type ScenarioDirType = libc::c_char;
pub const ScenarioDirType_SCEN_DIR_NONE: ScenarioDirType = -1;
pub const ScenarioDirType_SCEN_DIR_EAST: ScenarioDirType = 0;
pub const ScenarioDirType_SCEN_DIR_WEST: ScenarioDirType = 1;
pub const ScenarioDirType_SCEN_DIR_COUNT: ScenarioDirType = 2;
pub const ScenarioDirType_SCEN_DIR_FIRST: ScenarioDirType = 0;
pub type ScenarioVarType = libc::c_char;
pub const ScenarioVarType_SCEN_VAR_NONE: ScenarioVarType = -1;
pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;
pub const ScenarioVarType_SCEN_VAR_B: ScenarioVarType = 1;
pub const ScenarioVarType_SCEN_VAR_C: ScenarioVarType = 2;
pub const ScenarioVarType_SCEN_VAR_D: ScenarioVarType = 3;
pub const ScenarioVarType_SCEN_VAR_COUNT: ScenarioVarType = 4;
pub const ScenarioVarType_SCEN_VAR_LOSE: ScenarioVarType = 5;
pub const ScenarioVarType_SCEN_VAR_FIRST: ScenarioVarType = 0;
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
pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
pub const BoxStyleEnum_BOXSTYLE_DIS_DOWN: BoxStyleEnum = 2;
pub const BoxStyleEnum_BOXSTYLE_DIS_RAISED: BoxStyleEnum = 3;
pub const BoxStyleEnum_BOXSTYLE_BOX: BoxStyleEnum = 4;
pub const BoxStyleEnum_BOXSTYLE_BORDER: BoxStyleEnum = 5;
pub const BoxStyleEnum_BOXSTYLE_COUNT: BoxStyleEnum = 6;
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
pub struct RemapControlType {
    pub BrightColor: u8,
    pub Color: u8,
    pub RemapTable: [u8; 256],
    pub FontRemap: [u8; 16],
    pub Shadow: u8,
    pub Background: u8,
    pub Corners: u8,
    pub Highlight: u8,
    pub Box: u8,
    pub Bright: u8,
    pub Underline: u8,
    pub Bar: u8,
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            RemapControlType {
                BrightColor: 0_u8,
                Color: 0_u8,
                RemapTable: [0_u8; 256],
                FontRemap: [0_u8; 16],
                Shadow: 0_u8,
                Background: 0_u8,
                Corners: 0_u8,
                Highlight: 0_u8,
                Box: 0_u8,
                Bright: 0_u8,
                Underline: 0_u8,
                Bar: 0_u8,
            }
        }
    }
}
pub type CNC_Expand_EventKind = u32;
pub const CNC_Expand_EventKind_CNC_EV_FILE_QUERY: CNC_Expand_EventKind = 1;
pub const CNC_Expand_EventKind_CNC_EV_FILE_READ: CNC_Expand_EventKind = 2;
pub const CNC_Expand_EventKind_CNC_EV_GADGET: CNC_Expand_EventKind = 3;
pub const CNC_Expand_EventKind_CNC_EV_LINK: CNC_Expand_EventKind = 4;
pub const CNC_Expand_EventKind_CNC_EV_ITEM: CNC_Expand_EventKind = 5;
pub const CNC_Expand_EventKind_CNC_EV_DRAW_ALL: CNC_Expand_EventKind = 6;
pub const CNC_Expand_EventKind_CNC_EV_VISIT: CNC_Expand_EventKind = 7;
pub const CNC_Expand_EventKind_CNC_EV_PRINT: CNC_Expand_EventKind = 8;
pub const CNC_Expand_EventKind_CNC_EV_FILL: CNC_Expand_EventKind = 9;
pub const CNC_Expand_EventKind_CNC_EV_WINDOW: CNC_Expand_EventKind = 10;
pub const CNC_Expand_EventKind_CNC_EV_INPUT: CNC_Expand_EventKind = 11;
pub const CNC_Expand_EventKind_CNC_EV_TEXT_STRING: CNC_Expand_EventKind = 12;
pub const CNC_Expand_EventKind_CNC_EV_CS_PRESENT: CNC_Expand_EventKind = 13;
pub const CNC_Expand_EventKind_CNC_EV_SCENARIO: CNC_Expand_EventKind = 14;
pub const CNC_Expand_EventKind_CNC_EV_ITEM_NAME: CNC_Expand_EventKind = 15;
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
pub struct CNC_Expand_Event {
    pub Kind: i32,
    pub A: i32,
    pub B: i32,
    pub C: i32,
    pub D: i32,
    pub E: i32,
    pub F: i32,
    pub G: i32,
    pub H: i32,
    pub TextLength: i32,
    pub Text: [libc::c_char; 192],
}
impl Default for CNC_Expand_Event {
    fn default() -> Self {
        unsafe {
            CNC_Expand_Event {
                Kind: 0_i32,
                A: 0_i32,
                B: 0_i32,
                C: 0_i32,
                D: 0_i32,
                E: 0_i32,
                F: 0_i32,
                G: 0_i32,
                H: 0_i32,
                TextLength: 0_i32,
                Text: [(0 as libc::c_char); 192],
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
)]
pub struct CNC_Expand_Record {
    pub Count: i32,
    pub Event: [CNC_Expand_Event; 1024],
}
impl Default for CNC_Expand_Record {
    fn default() -> Self {
        unsafe {
            CNC_Expand_Record {
                Count: 0_i32,
                Event: [<CNC_Expand_Event>::default(); 1024],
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
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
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
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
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
pub struct PaletteClass {}
pub unsafe fn WWGetPrivateProfileString_9(
    mut section: *const libc::c_char,
    mut entry: *const libc::c_char,
    mut def: *const libc::c_char,
    mut retbuffer: *mut libc::c_char,
    mut retlen: i32,
    mut profile: *mut libc::c_char,
) -> *mut libc::c_char {
    if !(retbuffer).is_null() {
        if !(def).is_null() {
            (unsafe { strncpy_10(retbuffer, def, (retlen as usize)) });
        }
        (*retbuffer.offset(((retlen) - (1)) as isize)) = ('\0' as libc::c_char);
    }
    if ((!(!(profile).is_null())) || (!(!(section).is_null()))) || (!(!(entry).is_null())) {
        return (retbuffer);
    }
    let mut ptr: *mut libc::c_char = profile;
    'loop_: while ((*ptr) != 0) {
        if (((*ptr) as i32) == (('[' as libc::c_char) as i32)) {
            let mut name: *mut libc::c_char = ptr.offset((1) as isize);
            let mut close: *mut libc::c_char = name;
            'loop_: while ((*close) != 0) && (((*close) as i32) != ((']' as libc::c_char) as i32)) {
                close.postfix_inc();
            }
            let mut match_: i32 = ((((*close) as i32) == ((']' as libc::c_char) as i32)) as i32);
            if (match_ != 0) {
                let mut i: i32 = 0;
                'loop_: while ((*section.offset((i) as isize)) != 0) {
                    let mut a: libc::c_char = (*name.offset((i) as isize));
                    let mut b: libc::c_char = (*section.offset((i) as isize));
                    if ((a as i32) >= (('A' as libc::c_char) as i32))
                        && ((a as i32) <= (('Z' as libc::c_char) as i32))
                    {
                        a = (((a as i32)
                            + ((('a' as libc::c_char) as i32) - (('A' as libc::c_char) as i32)))
                            as libc::c_char);
                    }
                    if ((b as i32) >= (('A' as libc::c_char) as i32))
                        && ((b as i32) <= (('Z' as libc::c_char) as i32))
                    {
                        b = (((b as i32)
                            + ((('a' as libc::c_char) as i32) - (('A' as libc::c_char) as i32)))
                            as libc::c_char);
                    }
                    if ((a as i32) != (b as i32)) {
                        match_ = 0;
                        break;
                    }
                    i.postfix_inc();
                }
                if (match_ != 0) && ((name.offset((i) as isize)) != (close)) {
                    match_ = 0;
                }
            }
            if (match_ != 0) {
                let mut line: *mut libc::c_char = close.offset((1) as isize);
                'loop_: while ((*line) != 0)
                    && (((*line) as i32) != (('\n' as libc::c_char) as i32))
                {
                    line.postfix_inc();
                }
                if (((*line) as i32) == (('\n' as libc::c_char) as i32)) {
                    line.postfix_inc();
                }
                'loop_: while ((*line) != 0) && (((*line) as i32) != (('[' as libc::c_char) as i32))
                {
                    let mut value: *mut libc::c_char = line;
                    let mut i: i32 = 0;
                    let mut same: i32 = 1;
                    'loop_: while ((*entry.offset((i) as isize)) != 0) {
                        let mut a: libc::c_char = (*line.offset((i) as isize));
                        let mut b: libc::c_char = (*entry.offset((i) as isize));
                        if ((a as i32) >= (('A' as libc::c_char) as i32))
                            && ((a as i32) <= (('Z' as libc::c_char) as i32))
                        {
                            a = (((a as i32)
                                + ((('a' as libc::c_char) as i32) - (('A' as libc::c_char) as i32)))
                                as libc::c_char);
                        }
                        if ((b as i32) >= (('A' as libc::c_char) as i32))
                            && ((b as i32) <= (('Z' as libc::c_char) as i32))
                        {
                            b = (((b as i32)
                                + ((('a' as libc::c_char) as i32) - (('A' as libc::c_char) as i32)))
                                as libc::c_char);
                        }
                        if ((a as i32) != (b as i32)) {
                            same = 0;
                            break;
                        }
                        i.postfix_inc();
                    }
                    if (same != 0)
                        && (((*line.offset((i) as isize)) as i32) == (('=' as libc::c_char) as i32))
                    {
                        value = line.offset((i) as isize).offset((1) as isize);
                        let mut out: i32 = 0;
                        'loop_: while (((*value) != 0)
                            && (((*value) as i32) != (('\r' as libc::c_char) as i32)))
                            && (((*value) as i32) != (('\n' as libc::c_char) as i32))
                        {
                            if ((out) < ((retlen) - (1))) {
                                (*retbuffer.offset((out.postfix_inc()) as isize)) = (*value);
                            }
                            value.postfix_inc();
                        }
                        (*retbuffer.offset((out) as isize)) = ('\0' as libc::c_char);
                        return (retbuffer);
                    }
                    'loop_: while ((*line) != 0)
                        && (((*line) as i32) != (('\n' as libc::c_char) as i32))
                    {
                        line.postfix_inc();
                    }
                    if (((*line) as i32) == (('\n' as libc::c_char) as i32)) {
                        line.postfix_inc();
                    }
                }
                break;
            }
        }
        'loop_: while ((*ptr) != 0) && (((*ptr) as i32) != (('\n' as libc::c_char) as i32)) {
            ptr.postfix_inc();
        }
        if (((*ptr) as i32) == (('\n' as libc::c_char) as i32)) {
            ptr.postfix_inc();
        }
    }
    return std::ptr::null_mut();
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CCFileClass {
    pub Name: [libc::c_char; 64],
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (unsafe { CCFileClass::Set_Name(this, filename) });
    }
    pub unsafe fn Set_Name(this: *mut Self, mut filename: *const libc::c_char) {
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).Name.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 64]>() as usize).wrapping_sub(1_usize);
            strncpy_10(
                ___dest,
                if !(filename).is_null() {
                    filename
                } else {
                    c"".as_ptr()
                },
                ___n,
            )
        });
        (*this).Name
            [((::std::mem::size_of::<[libc::c_char; 64]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as libc::c_char);
    }
    pub unsafe fn Is_Available(this: *mut Self, mut forced: i32) -> i32 {
        return (unsafe { CNC_File_Is_Available_11(((*this).Name.as_mut_ptr()).cast_const()) });
    }
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        return (unsafe {
            CNC_File_Read_12(((*this).Name.as_mut_ptr()).cast_const(), buffer, size)
        });
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (*this).Name[(0) as usize] = ('\0' as libc::c_char);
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
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScenarioClass {
    pub Scenario: i32,
    pub ScenarioName: [libc::c_char; 256],
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Scenario).write(0_i32);
        (&raw mut (*this).ScenarioName).write([(0 as libc::c_char); 256]);
        (*this).Scenario = 0;
        (*this).ScenarioName[(0) as usize] = ('\0' as libc::c_char);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_const_char_ptr_ {
    Items: [*const libc::c_char; 128],
    ActiveCount: i32,
}
impl DynamicVectorClass_const_char_ptr_ {
    pub unsafe fn Add(this: *mut Self, object: *const *const libc::c_char) -> i32 {
        if (((*this).ActiveCount) >= (128)) {
            return ((false) as i32);
        }
        (*this).Items[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return ((true) as i32);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_4(this: *mut Self, mut index: u32) -> *mut *const libc::c_char {
        return &mut ((*this).Items[(index) as usize]);
    }
    pub unsafe fn operator_index_5(
        this: *const Self,
        mut index: u32,
    ) -> *const *const libc::c_char {
        return &((*this).Items[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_const_char_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null(); 128]);
        (&raw mut (*this).ActiveCount).write(0_i32);
        (*this).ActiveCount = 0;
    }
}
impl Default for DynamicVectorClass_const_char_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_const_char_ptr_ =
                    <DynamicVectorClass_const_char_ptr_>::zero_init();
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
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
}
impl GadgetClass {
    pub unsafe fn Get_Next(this: *const Self) -> *mut GadgetClass {
        return (*this).Next;
    }
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ColorScheme_6))
            as *mut RemapControlType);
    }
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_Kind).write(0_u32);
        (*this).X = 0;
        (*this).Y = 0;
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).Flags = 0_u32;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (false as u32);
        (*this).IsDisabled = (false as u32);
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 0_u32;
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = <GadgetClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl GadgetClass {
    pub unsafe fn Add(this: *mut Self, object: *mut GadgetClass) -> *mut GadgetClass {
        let mut ptr: *mut GadgetClass = std::ptr::null_mut();
        ptr = (*object).Next;
        (*object).Next = this;
        (*this).Prev = (object);
        (*this).Next = ptr;
        if !(ptr).is_null() {
            (*ptr).Prev = this;
        }
        (unsafe {
            let _a: i32 = ((*this).CNC_Kind as i32);
            let _b: i32 = ((*object).CNC_Kind as i32);
            let _c: i32 = (*this).X;
            let _d: i32 = (*this).Y;
            let _e: i32 = (*this).Width;
            let _f: i32 = (*this).Height;
            CNC_Expand_Push_15(
                (CNC_Expand_EventKind_CNC_EV_LINK as i32),
                _a,
                _b,
                _c,
                _d,
                _e,
                _f,
                0,
                0,
                std::ptr::null(),
                0,
            )
        });
        return &mut (*(unsafe { GadgetClass::Head_Of_List(this) }));
    }
}
impl GadgetClass {
    pub unsafe fn Head_Of_List(this: *mut Self) -> *mut GadgetClass {
        let mut link: *mut GadgetClass = this;
        'loop_: while !((*link).Prev).is_null() {
            link = (*link).Prev;
        }
        return (link);
    }
}
impl GadgetClass {
    pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        (unsafe {
            CNC_Expand_Push_15(
                (CNC_Expand_EventKind_CNC_EV_DRAW_ALL as i32),
                if forced { 1 } else { 0 },
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                std::ptr::null(),
                0,
            )
        });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            let mut redrew: i32 = (unsafe { (*gadget).Draw_Me((forced as i32)) });
            (unsafe {
                let _a: i32 = (*gadget).X;
                let _b: i32 = (*gadget).Y;
                let _c: i32 = (*gadget).Width;
                let _d: i32 = (*gadget).Height;
                let _f: i32 = ((*gadget).IsToRepaint as i32);
                CNC_Expand_Push_15(
                    (CNC_Expand_EventKind_CNC_EV_VISIT as i32),
                    _a,
                    _b,
                    _c,
                    _d,
                    redrew,
                    _f,
                    0,
                    0,
                    std::ptr::null(),
                    0,
                )
            });
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
}
impl GadgetClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GadgetClass {
    unsafe fn Input(&mut self) -> i32 {
        let key: i32 = (unsafe { CNC_Next_Input_16() });
        (unsafe {
            CNC_Expand_Push_15(
                (CNC_Expand_EventKind_CNC_EV_INPUT as i32),
                (key as i32),
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                std::ptr::null(),
                0,
            )
        });
        return (key);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct ControlClass {
    pub ID: u32,
}
impl ControlClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).ID).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((anon_1_LEFTPRESS as i32) | (anon_1_LEFTRELEASE as i32)) as u32);
        }
        (*this).ID = id;
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 1_u32;
    }
}
impl ControlClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct ToggleClass {
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}
impl ToggleClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
    }
}
impl ToggleClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct TextButtonClass {
    pub String: *const libc::c_char,
    pub PrintFlags: u16,
    pub IsBlackBorder: u32,
    pub TextID: i32,
}
impl TextButtonClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut text: i32,
        mut style: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut blackborder: i32,
    ) {
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u16);
        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));
        (&raw mut (*this).TextID).write(0_i32);
        (*this).PrintFlags = style;
        (unsafe { TextButtonClass::Set_Text(this, text, false) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { String_Pixel_Width_17((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((unsafe { CNC_Expand_Font_Height_18() })
                    + (unsafe { CNC_Expand_Font_Spacing_19() }))
                    + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
        (unsafe {
            let _b: i32 = ((*this).ID as i32);
            let _c: i32 = (*this).X;
            let _d: i32 = (*this).Y;
            let _e: i32 = (*this).Width;
            let _f: i32 = (*this).Height;
            CNC_Expand_Push_15(
                (CNC_Expand_EventKind_CNC_EV_GADGET as i32),
                3,
                _b,
                _c,
                _d,
                _e,
                _f,
                text,
                0,
                std::ptr::null(),
                0,
            )
        });
    }
}
impl TextButtonClass {}
impl TextButtonClass {
    pub unsafe fn Set_Text(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (0)) {
            (*this).TextID = text;
            (*this).String = (unsafe { Text_String_20(text) });
            (unsafe { GadgetClass::Flag_To_Redraw(this) });
            if (resize) && (!((*this).String).is_null()) {
                (*this).Width = ((unsafe { String_Pixel_Width_17((*this).String) }) + (8));
                (*this).Height = (((unsafe { CNC_Expand_Font_Height_18() })
                    + (unsafe { CNC_Expand_Font_Spacing_19() }))
                    + (2));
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct ListClass {
    pub TextFlags: u16,
    pub Tabs: *const i32,
    pub List: DynamicVectorClass_const_char_ptr_,
    pub LineHeight: i32,
    pub LineCount: i32,
    pub IsScrollActive: u32,
    pub SelectedIndex: i32,
    pub CurrentTopIndex: i32,
}
impl ListClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u16,
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
        (&raw mut (*this).TextFlags).write(0_u16);
        (&raw mut (*this).Tabs).write(std::ptr::null());
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).List);
        (&raw mut (*this).LineHeight).write(0_i32);
        (&raw mut (*this).LineCount).write(0_i32);
        (&raw mut (*this).IsScrollActive).write(0_u32);
        (&raw mut (*this).SelectedIndex).write(0_i32);
        (&raw mut (*this).CurrentTopIndex).write(0_i32);
        (*this).TextFlags = flags;
        (*this).IsScrollActive = (false as u32);
        (*this).Tabs = std::ptr::null();
        (*this).SelectedIndex = 0;
        (*this).CurrentTopIndex = 0;
        (*this).LineHeight = (unsafe { CNC_Expand_LineHeight_21() });
        (*this).LineCount = (((h) - (1)) / ((*this).LineHeight));
        (*this).CNC_Kind = 4_u32;
        (unsafe {
            let _b: i32 = ((*this).ID as i32);
            let _c: i32 = (*this).X;
            let _d: i32 = (*this).Y;
            let _e: i32 = (*this).Width;
            let _f: i32 = (*this).Height;
            let _g: i32 = (*this).LineHeight;
            let _h: i32 = (*this).LineCount;
            CNC_Expand_Push_15(
                (CNC_Expand_EventKind_CNC_EV_GADGET as i32),
                4,
                _b,
                _c,
                _d,
                _e,
                _f,
                _g,
                _h,
                std::ptr::null(),
                0,
            )
        });
    }
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) });
    }
}
impl ListClass {}
impl ListClass {
    unsafe fn Add_Item_2(&mut self, text: *const libc::c_char) -> i32 {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass_const_char_ptr_::Add(&raw mut self.List, &text) });
            (unsafe { GadgetClass::Flag_To_Redraw((self as *mut ListClass)) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
}
impl ListClass {
    unsafe fn Add_Item_3(&mut self, text: i32) -> i32 {
        if ((text) != (0)) {
            (unsafe { self.Add_Item_2((unsafe { Text_String_20(text) })) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
}
impl ListClass {
    pub unsafe fn Get_Item(this: *const Self, mut index: i32) -> *const libc::c_char {
        if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) }) == (0))
        {
            return std::ptr::null();
        }
        index = if ((index)
            < ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) })
                - (1)))
        {
            index
        } else {
            ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) }) - (1))
        };
        return (*(unsafe {
            DynamicVectorClass_const_char_ptr_::operator_index_5(
                &raw const (*this).List,
                (index as u32),
            )
        }));
    }
}
impl ListClass {
    pub unsafe fn Current_Item(this: *const Self) -> *const libc::c_char {
        if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const (*this).List) })
            <= ((*this).SelectedIndex))
        {
            return std::ptr::null();
        }
        return (*(unsafe {
            let _index: u32 = ((*this).SelectedIndex as u32);
            DynamicVectorClass_const_char_ptr_::operator_index_5(&raw const (*this).List, _index)
        }));
    }
}
impl ListClass {
    unsafe fn Draw_Entry(&mut self, index: i32, x: i32, y: i32, width: i32, selected: i32) {
        if (((self.TextFlags as i32) & (anon_0_TPF_6PT_GRAD as i32)) != 0) {
            let flags: u16 = self.TextFlags;
            if (selected != 0) {
                flags = (((flags as i32) | (anon_0_TPF_BRIGHT_COLOR as i32)) as u16);
                (unsafe {
                    let _sx: i32 = x;
                    let _sy: i32 = y;
                    let _dx: i32 = (((x) + (width)) - (1));
                    let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_4))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        1_u8,
                    )
                });
            } else {
                if !(((flags as i32) & (anon_0_TPF_USE_GRAD_PAL as i32)) != 0) {
                    flags = (((flags as i32) | (anon_0_TPF_MEDIUM_COLOR as i32)) as u16);
                }
            }
            (unsafe {
                let _text: *const libc::c_char = (*(unsafe {
                    DynamicVectorClass_const_char_ptr_::operator_index_4(
                        &raw mut self.List,
                        (index as u32),
                    )
                }));
                let _tabs: *const i32 = self.Tabs;
                Conquer_Clip_Text_Print_25(
                    _text,
                    (x as u32),
                    (y as u32),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ColorScheme_6))
                        as *mut RemapControlType),
                    0_u32,
                    flags,
                    width,
                    _tabs,
                )
            });
        } else {
            (unsafe {
                let _text: *const libc::c_char = (*(unsafe {
                    DynamicVectorClass_const_char_ptr_::operator_index_4(
                        &raw mut self.List,
                        (index as u32),
                    )
                }));
                let _flag: u16 = self.TextFlags;
                let _tabs: *const i32 = self.Tabs;
                Conquer_Clip_Text_Print_25(
                    _text,
                    (x as u32),
                    (y as u32),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ColorScheme_6))
                        as *mut RemapControlType),
                    0_u32,
                    _flag,
                    width,
                    _tabs,
                )
            });
        }
    }
}
pub unsafe fn Expansion_CS_Present_26() -> bool {
    return (unsafe { Is_Counterstrike_Installed_27() });
}
pub static mut ExpandNames_28: std::cell::LazyCell<[*const libc::c_char; 17]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"SCG20EA".as_ptr(),
            c"SCG21EA".as_ptr(),
            c"SCG22EA".as_ptr(),
            c"SCG23EA".as_ptr(),
            c"SCG24EA".as_ptr(),
            c"SCG26EA".as_ptr(),
            c"SCG27EA".as_ptr(),
            c"SCG28EA".as_ptr(),
            c"SCU31EA".as_ptr(),
            c"SCU32EA".as_ptr(),
            c"SCU33EA".as_ptr(),
            c"SCU34EA".as_ptr(),
            c"SCU35EA".as_ptr(),
            c"SCU36EA".as_ptr(),
            c"SCU37EA".as_ptr(),
            c"SCU38EA".as_ptr(),
            std::ptr::null(),
        ]
    });
pub static mut TestNames2_29: std::cell::LazyCell<[*const libc::c_char; 18]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"SCG01EA".as_ptr(),
            c"SCG02EA".as_ptr(),
            c"SCG03EA".as_ptr(),
            c"SCG04EA".as_ptr(),
            c"SCG05EA".as_ptr(),
            c"SCG06EA".as_ptr(),
            c"SCG07EA".as_ptr(),
            c"SCG08EA".as_ptr(),
            c"SCU01EA".as_ptr(),
            c"SCU02EA".as_ptr(),
            c"SCU03EA".as_ptr(),
            c"SCU04EA".as_ptr(),
            c"SCU05EA".as_ptr(),
            c"SCU06EA".as_ptr(),
            c"SCU07EA".as_ptr(),
            c"SCU08EA".as_ptr(),
            c"SCU09EA".as_ptr(),
            std::ptr::null(),
        ]
    });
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
pub struct EObjectClass {
    pub House: HousesType,
    pub Scenario: i32,
    pub Name: [libc::c_char; 128],
    pub FullName: [libc::c_char; 128],
}
impl Default for EObjectClass {
    fn default() -> Self {
        unsafe {
            EObjectClass {
                House: (0 as libc::c_char),
                Scenario: 0_i32,
                Name: [(0 as libc::c_char); 128],
                FullName: [(0 as libc::c_char); 128],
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct EListClass {}
impl EListClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u16,
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
    }
}
pub unsafe fn Expansion_Dialog_31() -> bool {
    let mut buttons: *mut GadgetClass = std::ptr::null_mut();
    object_unsafe!(
        ok,
        TextButtonClass(
            200_u32,
            37,
            ((((anon_0_TPF_CENTER as i32) | (anon_0_TPF_6PT_GRAD as i32))
                | (anon_0_TPF_NOSHADOW as i32)) as u16),
            ((((640) - (560)) / (2)) + (40)),
            (((((400) - (300)) / (2)) + (300)) - (50)),
            -1_i32,
            -1_i32,
            (false as i32)
        )
    );
    object_unsafe!(
        cancel,
        TextButtonClass(
            201_u32,
            27,
            ((((anon_0_TPF_CENTER as i32) | (anon_0_TPF_6PT_GRAD as i32))
                | (anon_0_TPF_NOSHADOW as i32)) as u16),
            (((((640) - (560)) / (2)) + (560)) - (85)),
            (((((400) - (300)) / (2)) + (300)) - (50)),
            -1_i32,
            -1_i32,
            (false as i32)
        )
    );
    object_unsafe!(
        list,
        EListClass(
            202,
            ((((640) - (560)) / (2)) + (35)),
            ((((400) - (300)) / (2)) + (30)),
            ((560) - (70)),
            ((300) - (85)),
            ((((anon_0_TPF_CENTER as i32) | (anon_0_TPF_6PT_GRAD as i32))
                | (anon_0_TPF_NOSHADOW as i32)) as u16),
            (unsafe { MFCD::Retrieve(c"BTN-UP.SHP".as_ptr(),) }),
            (unsafe { MFCD::Retrieve(c"BTN-DN.SHP".as_ptr(),) })
        )
    );
    buttons = (&mut ok as *mut TextButtonClass);
    (unsafe { GadgetClass::Add(&raw mut cancel, &mut (*buttons)) });
    (unsafe { GadgetClass::Add(&raw mut list, &mut (*buttons)) });
    object_unsafe!(file, CCFileClass);
    let mut buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
    let mut buffer2: [libc::c_char; 128] = [(0 as libc::c_char); 128];
    let mut sbuffer: *mut libc::c_char =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _ShapeBuffer_5));
    {
        let mut index: i32 = 20;
        'loop_: while ((index) < (36)) {
            'for_body: {
                (unsafe {
                    strcpy_32(
                        buffer.as_mut_ptr(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ExpandNames_28))
                            [((index) - (20)) as usize],
                    )
                });
                (unsafe {
                    strcpy_32(
                        buffer2.as_mut_ptr(),
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ExpandNames_28))
                            [((index) - (20)) as usize],
                    )
                });
                if (buffer[(0) as usize] as i64).is_null() {
                    break 'loop_;
                }
                (unsafe { strcat_33(buffer.as_mut_ptr(), c".INI".as_ptr()) });
                (unsafe { strcat_33(buffer2.as_mut_ptr(), c".INI".as_ptr()) });
                (unsafe {
                    ScenarioClass::Set_Scenario_Name(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_13)),
                        (buffer.as_mut_ptr()).cast_const(),
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_13)).Scenario = index;
                (unsafe {
                    CCFileClass::Set_Name(&raw mut file, (buffer.as_mut_ptr()).cast_const())
                });
                if ((unsafe { CCFileClass::Is_Available(&raw mut file, (false as i32)) }) != 0) {
                    let mut obj: *mut EObjectClass =
                        (Box::leak(Box::new(<EObjectClass>::default())) as *mut EObjectClass);
                    'switch: {
                        match { (buffer[(2) as usize] as i32) } {
                            __v if __v == (('G' as libc::c_char) as i32)
                                || __v == (('g' as libc::c_char) as i32) =>
                            {
                                (unsafe {
                                    CCFileClass::Read(
                                        &raw mut file,
                                        (sbuffer as *mut ::libc::c_void),
                                        2000,
                                    )
                                });
                                (*sbuffer.offset((2000) as isize)) = ('\r' as libc::c_char);
                                (*sbuffer.offset(((2000) + (1)) as isize)) = ('\n' as libc::c_char);
                                (*sbuffer.offset(((2000) + (2)) as isize)) = ('\0' as libc::c_char);
                                (unsafe {
                                    let _retbuffer: *mut libc::c_char = buffer.as_mut_ptr();
                                    let _retlen: i32 =
                                        (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                                    WWGetPrivateProfileString_9(
                                        c"Basic".as_ptr(),
                                        c"Name".as_ptr(),
                                        c"x".as_ptr(),
                                        _retbuffer,
                                        _retlen,
                                        sbuffer,
                                    )
                                });
                                (unsafe {
                                    strcpy_32(
                                        (*obj).Name.as_mut_ptr(),
                                        (buffer.as_mut_ptr()).cast_const(),
                                    )
                                });
                                (unsafe {
                                    strcpy_32(
                                        (*obj).FullName.as_mut_ptr(),
                                        (buffer2.as_mut_ptr()).cast_const(),
                                    )
                                });
                                (*obj).House = HousesType_HOUSE_GOOD;
                                (*obj).Scenario = index;
                                (unsafe { list.Add_Object(obj) });
                                break 'switch;
                            }
                            __v if __v == (('U' as libc::c_char) as i32)
                                || __v == (('u' as libc::c_char) as i32) =>
                            {
                                (unsafe {
                                    CCFileClass::Read(
                                        &raw mut file,
                                        (sbuffer as *mut ::libc::c_void),
                                        2000,
                                    )
                                });
                                (*sbuffer.offset((2000) as isize)) = ('\r' as libc::c_char);
                                (*sbuffer.offset(((2000) + (1)) as isize)) = ('\n' as libc::c_char);
                                (*sbuffer.offset(((2000) + (2)) as isize)) = ('\0' as libc::c_char);
                                (unsafe {
                                    let _retbuffer: *mut libc::c_char = buffer.as_mut_ptr();
                                    let _retlen: i32 =
                                        (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                                    WWGetPrivateProfileString_9(
                                        c"Basic".as_ptr(),
                                        c"Name".as_ptr(),
                                        c"x".as_ptr(),
                                        _retbuffer,
                                        _retlen,
                                        sbuffer,
                                    )
                                });
                                (unsafe {
                                    strcpy_32(
                                        (*obj).Name.as_mut_ptr(),
                                        (buffer.as_mut_ptr()).cast_const(),
                                    )
                                });
                                (unsafe {
                                    strcpy_32(
                                        (*obj).FullName.as_mut_ptr(),
                                        (buffer2.as_mut_ptr()).cast_const(),
                                    )
                                });
                                (*obj).House = HousesType_HOUSE_BAD;
                                (*obj).Scenario = index;
                                (unsafe { list.Add_Object(obj) });
                                break 'switch;
                            }
                            _ => {
                                break 'switch;
                            }
                        }
                    };
                }
            }
            index.postfix_inc();
        }
    }
    (unsafe {
        Set_Logic_Page_34(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)))
    });
    let mut recalc: bool = true;
    let mut display: bool = true;
    let mut process: bool = true;
    let mut okval: bool = true;
    'loop_: while process {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_7)).SurfacesRestored != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_7)).SurfacesRestored = 0;
            display = true;
        }
        (unsafe { Call_Back_35() });
        if display {
            display = false;
            (unsafe { Hide_Mouse_36() });
            (unsafe { Load_Title_Page_37(false) });
            (unsafe {
                PaletteClass::Set(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CCPalette_8)),
                    0,
                    None,
                )
            });
            (unsafe { Dialog_Box_38((((640) - (560)) / (2)), (((400) - (300)) / (2)), 560, 300) });
            (unsafe {
                Draw_Caption_39(362, (((640) - (560)) / (2)), (((400) - (300)) / (2)), 560)
            });
            (unsafe { GadgetClass::Draw_All(&raw mut (*buttons), true) });
            (unsafe { Show_Mouse_40() });
        }
        let mut input: i32 = (unsafe { (*buttons).Input() });
        'switch: {
            match { input } {
                __v if __v == ((200) | (32768)) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_14)) =
                        (*(unsafe { list.Current_Object() })).House;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_13)).Scenario =
                        (*(unsafe { list.Current_Object() })).Scenario;
                    (unsafe {
                        strcpy_32(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_13))
                                .ScenarioName
                                .as_mut_ptr(),
                            ((*(unsafe { list.Current_Object() })).FullName.as_mut_ptr())
                                .cast_const(),
                        )
                    });
                    process = false;
                    okval = true;
                    break 'switch;
                }
                __v if __v == 27 || __v == ((201) | (32768)) => {
                    process = false;
                    okval = false;
                    break 'switch;
                }
                __v if __v == (13) => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_14)) =
                        (*(unsafe { list.Current_Object() })).House;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_13)).Scenario =
                        (*(unsafe { list.Current_Object() })).Scenario;
                    (unsafe {
                        strcpy_32(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_13))
                                .ScenarioName
                                .as_mut_ptr(),
                            ((*(unsafe { list.Current_Object() })).FullName.as_mut_ptr())
                                .cast_const(),
                        )
                    });
                    process = false;
                    okval = true;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (unsafe { ListClass::Count(&raw mut list) })) {
            'for_body: {
                {
                    let __p = (unsafe { list.Get_Object(index) });
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            index.postfix_inc();
        }
    }
    return (okval);
}
unsafe impl ControlClass for ListClass {
    unsafe fn Add_Item_2(&mut self, text: *const libc::c_char) -> i32 {
        if !(text).is_null() {
            (unsafe { DynamicVectorClass_const_char_ptr_::Add(&raw mut self.List, &text) });
            (unsafe { GadgetClass::Flag_To_Redraw((self as *mut ListClass)) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
    unsafe fn Add_Item_3(&mut self, text: i32) -> i32 {
        if ((text) != (0)) {
            (unsafe { self.Add_Item_2((unsafe { Text_String_20(text) })) });
        }
        return ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) })
            - (1));
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_4))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_22(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                Draw_Box_23(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_BOX, true)
            });
            if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }) != 0) {
                {
                    let index: i32 = 0;
                    'loop_: while ((index) < (self.LineCount)) {
                        'for_body: {
                            let line: i32 = ((self.CurrentTopIndex) + (index));
                            if ((unsafe {
                                DynamicVectorClass_const_char_ptr_::Count(&raw const self.List)
                            }) > (line))
                            {
                                (unsafe {
                                    let _index: i32 = line;
                                    let _x: i32 = ((self.X) + (1));
                                    let _y: i32 =
                                        (((self.Y) + ((self.LineHeight) * (index))) + (1));
                                    let _width: i32 = ((self.Width) - (2));
                                    let _selected: i32 = (((line) == (self.SelectedIndex)) as i32);
                                    self.Draw_Entry(_index, _x, _y, _width, _selected)
                                });
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_4))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_24() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Draw_Entry(&mut self, index: i32, x: i32, y: i32, width: i32, selected: i32) {
        if (((self.TextFlags as i32) & (anon_0_TPF_6PT_GRAD as i32)) != 0) {
            let flags: u16 = self.TextFlags;
            if (selected != 0) {
                flags = (((flags as i32) | (anon_0_TPF_BRIGHT_COLOR as i32)) as u16);
                (unsafe {
                    let _sx: i32 = x;
                    let _sy: i32 = y;
                    let _dx: i32 = (((x) + (width)) - (1));
                    let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_4))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        1_u8,
                    )
                });
            } else {
                if !(((flags as i32) & (anon_0_TPF_USE_GRAD_PAL as i32)) != 0) {
                    flags = (((flags as i32) | (anon_0_TPF_MEDIUM_COLOR as i32)) as u16);
                }
            }
            (unsafe {
                let _text: *const libc::c_char = (*(unsafe {
                    DynamicVectorClass_const_char_ptr_::operator_index_4(
                        &raw mut self.List,
                        (index as u32),
                    )
                }));
                let _tabs: *const i32 = self.Tabs;
                Conquer_Clip_Text_Print_25(
                    _text,
                    (x as u32),
                    (y as u32),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ColorScheme_6))
                        as *mut RemapControlType),
                    0_u32,
                    flags,
                    width,
                    _tabs,
                )
            });
        } else {
            (unsafe {
                let _text: *const libc::c_char = (*(unsafe {
                    DynamicVectorClass_const_char_ptr_::operator_index_4(
                        &raw mut self.List,
                        (index as u32),
                    )
                }));
                let _flag: u16 = self.TextFlags;
                let _tabs: *const i32 = self.Tabs;
                Conquer_Clip_Text_Print_25(
                    _text,
                    (x as u32),
                    (y as u32),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_ColorScheme_6))
                        as *mut RemapControlType),
                    0_u32,
                    _flag,
                    width,
                    _tabs,
                )
            });
        }
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_4))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_22(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                Draw_Box_23(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_BOX, true)
            });
            if ((unsafe { DynamicVectorClass_const_char_ptr_::Count(&raw const self.List) }) != 0) {
                {
                    let index: i32 = 0;
                    'loop_: while ((index) < (self.LineCount)) {
                        'for_body: {
                            let line: i32 = ((self.CurrentTopIndex) + (index));
                            if ((unsafe {
                                DynamicVectorClass_const_char_ptr_::Count(&raw const self.List)
                            }) > (line))
                            {
                                (unsafe {
                                    let _index: i32 = line;
                                    let _x: i32 = ((self.X) + (1));
                                    let _y: i32 =
                                        (((self.Y) + ((self.LineHeight) * (index))) + (1));
                                    let _width: i32 = ((self.Width) - (2));
                                    let _selected: i32 = (((line) == (self.SelectedIndex)) as i32);
                                    self.Draw_Entry(_index, _x, _y, _width, _selected)
                                });
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_4))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_24() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
unsafe impl ListClass for EListClass {
    unsafe fn Add_Object(&mut self, obj: *mut EObjectClass) -> i32 {
        (unsafe {
            let _a: i32 = (*obj).Scenario;
            let _b: i32 = ((*obj).House as i32);
            let _data: *const ::libc::c_void = ((*obj).Name.as_mut_ptr() as *const ::libc::c_void);
            let _length: i32 =
                (((libc::strlen(((*obj).Name.as_mut_ptr()).cast_const())) as i32) + (1));
            CNC_Expand_Push_15(
                (CNC_Expand_EventKind_CNC_EV_ITEM as i32),
                _a,
                _b,
                0,
                0,
                0,
                0,
                0,
                0,
                _data,
                _length,
            )
        });
        (unsafe {
            let _a: i32 = (*obj).Scenario;
            let _data: *const ::libc::c_void =
                ((*obj).FullName.as_mut_ptr() as *const ::libc::c_void);
            let _length: i32 =
                (((libc::strlen(((*obj).FullName.as_mut_ptr()).cast_const())) as i32) + (1));
            CNC_Expand_Push_15(
                (CNC_Expand_EventKind_CNC_EV_ITEM_NAME as i32),
                _a,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                _data,
                _length,
            )
        });
        return (unsafe { self.Add_Item_2((obj as *const libc::c_char)) });
    }
    unsafe fn Get_Object(&self, index: i32) -> *mut EObjectClass {
        return ((unsafe { ListClass::Get_Item((self as *const EListClass).cast_const(), index) })
            as *mut EObjectClass);
    }
    unsafe fn Current_Object(&mut self) -> *mut EObjectClass {
        return ((unsafe { ListClass::Current_Item((self as *mut EListClass).cast_const()) })
            as *mut EObjectClass);
    }
    unsafe fn Draw_Entry(&mut self, index: i32, x: i32, y: i32, width: i32, selected: i32) {
        let buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        let text: i32 = 0;
        if (((*(unsafe { self.Get_Object(index) })).House as i32) == (HousesType_HOUSE_GOOD as i32))
        {
            text = 473;
        } else {
            text = 474;
        }
        (unsafe {
            sprintf_30(
                buffer.as_mut_ptr(),
                c"%s: %s".as_ptr(),
                Box::new([
                    (unsafe { Text_String_20(text) }).into(),
                    ((*(unsafe { self.Get_Object(index) })).Name.as_mut_ptr()).into(),
                ]),
            )
        });
        let flags: u16 = self.TextFlags;
        if (selected != 0) {
            flags = (((flags as i32) | (anon_0_TPF_BRIGHT_COLOR as i32)) as u16);
            (unsafe {
                let _sx: i32 = x;
                let _sy: i32 = y;
                let _dx: i32 = (((x) + (width)) - (1));
                let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                GraphicViewPortClass::Fill_Rect(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_4))),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    1_u8,
                )
            });
        } else {
            if !(((flags as i32) & (anon_0_TPF_USE_GRAD_PAL as i32)) != 0) {
                flags = (((flags as i32) | (anon_0_TPF_MEDIUM_COLOR as i32)) as u16);
            }
        }
        (unsafe {
            Conquer_Clip_Text_Print_25(
                (buffer.as_mut_ptr()).cast_const(),
                (((x) + (100)) as u32),
                (y as u32),
                scheme,
                0_u32,
                (((flags as i32) & (!((anon_0_TPF_CENTER) as i32))) as u16),
                width,
                self.Tabs,
            )
        });
    }
    unsafe fn Add_Item_6(&mut self, text: *const libc::c_char) -> i32 {
        return (unsafe { self.Add_Item_2(text) });
    }
    unsafe fn Add_Item_7(&mut self, text: i32) -> i32 {
        return (unsafe { self.Add_Item_3(text) });
    }
    unsafe fn Current_Item(&self) -> *const libc::c_char {
        return (unsafe { ListClass::Current_Item((self as *const EListClass).cast_const()) });
    }
    unsafe fn Get_Item(&self, index: i32) -> *const libc::c_char {
        return (unsafe { ListClass::Get_Item((self as *const EListClass).cast_const(), index) });
    }
    unsafe fn Draw_Entry(&mut self, index: i32, x: i32, y: i32, width: i32, selected: i32) {
        let buffer: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        let text: i32 = 0;
        if (((*(unsafe { self.Get_Object(index) })).House as i32) == (HousesType_HOUSE_GOOD as i32))
        {
            text = 473;
        } else {
            text = 474;
        }
        (unsafe {
            sprintf_30(
                buffer.as_mut_ptr(),
                c"%s: %s".as_ptr(),
                Box::new([
                    (unsafe { Text_String_20(text) }).into(),
                    ((*(unsafe { self.Get_Object(index) })).Name.as_mut_ptr()).into(),
                ]),
            )
        });
        let flags: u16 = self.TextFlags;
        if (selected != 0) {
            flags = (((flags as i32) | (anon_0_TPF_BRIGHT_COLOR as i32)) as u16);
            (unsafe {
                let _sx: i32 = x;
                let _sy: i32 = y;
                let _dx: i32 = (((x) + (width)) - (1));
                let _dy: i32 = (((y) + (self.LineHeight)) - (1));
                GraphicViewPortClass::Fill_Rect(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_4))),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    1_u8,
                )
            });
        } else {
            if !(((flags as i32) & (anon_0_TPF_USE_GRAD_PAL as i32)) != 0) {
                flags = (((flags as i32) | (anon_0_TPF_MEDIUM_COLOR as i32)) as u16);
            }
        }
        (unsafe {
            Conquer_Clip_Text_Print_25(
                (buffer.as_mut_ptr()).cast_const(),
                (((x) + (100)) as u32),
                (y as u32),
                scheme,
                0_u32,
                (((flags as i32) & (!((anon_0_TPF_CENTER) as i32))) as u16),
                width,
                self.Tabs,
            )
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ExpandNames_28);
    std::cell::LazyCell::force(&*&raw const TestNames2_29);
}
