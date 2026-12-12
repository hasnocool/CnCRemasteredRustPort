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
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub static mut TPF_6POINT_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut TPF_NOSHADOW_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 16 });
pub static mut UNIT_HARVESTER_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 10 });
pub static mut UNIT_MCV_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 16 });
pub type RTTIType = u32;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 5;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BUILDING: RTTIType = 7;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 8;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 9;
pub const RTTIType_RTTI_ABSTRACTTYPE: RTTIType = 10;
pub const RTTIType_RTTI_ANIM: RTTIType = 11;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 12;
pub const RTTIType_RTTI_BULLET: RTTIType = 13;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_TEAM: RTTIType = 19;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 20;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 21;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 22;
pub const RTTIType_RTTI_OBJECT: RTTIType = 23;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 24;
pub const RTTIType_RTTI_COUNT: RTTIType = 25;
pub type SpecialWeaponType = u32;
pub const SpecialWeaponType_SPC_NONE: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ION_CANNON: SpecialWeaponType = 1;
pub const SpecialWeaponType_SPC_NUCLEAR_BOMB: SpecialWeaponType = 2;
pub const SpecialWeaponType_SPC_AIR_STRIKE: SpecialWeaponType = 3;
pub const SpecialWeaponType_SPC_COUNT: SpecialWeaponType = 4;
pub const SpecialWeaponType_SPC_FIRST: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ANY: SpecialWeaponType = 1;
pub unsafe fn operator_inc_4(n: *mut SpecialWeaponType) -> *mut SpecialWeaponType {
    (*n) = ((((*n) as i32) + (1)) as SpecialWeaponType);
    return n;
}
pub unsafe fn operator_post_inc_5(n: *mut SpecialWeaponType, mut _a1: i32) -> SpecialWeaponType {
    let mut o: SpecialWeaponType = (*n);
    (unsafe {
        let _n: *mut SpecialWeaponType = n;
        operator_inc_4(_n)
    });
    return o;
}
pub type HousesType = i32;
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
pub type TheaterType = i32;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_TAB: KeyNumType = 9;
pub const KeyNumType_KN_UP: KeyNumType = 256;
pub const KeyNumType_KN_DOWN: KeyNumType = 257;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
pub type MouseType = u32;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub const MouseType_MOUSE_DUMMY: MouseType = 1;
pub type WindowNumberType = u32;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_PARTIAL: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 7;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 8;
pub type WindowIndexType = u32;
pub const WindowIndexType_WINDOWX: WindowIndexType = 0;
pub const WindowIndexType_WINDOWY: WindowIndexType = 1;
pub const WindowIndexType_WINDOWWIDTH: WindowIndexType = 2;
pub const WindowIndexType_WINDOWHEIGHT: WindowIndexType = 3;
pub const WindowIndexType_WINDOWFCOL: WindowIndexType = 4;
pub const WindowIndexType_WINDOWBCOL: WindowIndexType = 5;
pub const WindowIndexType_WINDOWCURSORX: WindowIndexType = 6;
pub const WindowIndexType_WINDOWCURSORY: WindowIndexType = 7;
pub static mut SHAPE_NORMAL_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SHAPE_WIN_REL_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 16 });
pub static mut SHAPE_CENTER_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub static mut SHAPE_FADING_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 256 });
pub static mut SHAPE_GHOST_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 4096 });
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 5;
pub type BenchType = u32;
pub const BenchType_BENCH_NONE: BenchType = 0;
pub const BenchType_BENCH_SIDEBAR: BenchType = 1;
pub type PipEnum = u32;
pub const PipEnum_PIP_EMPTY: PipEnum = 0;
pub const PipEnum_PIP_FULL: PipEnum = 1;
pub const PipEnum_PIP_PRIMARY: PipEnum = 2;
pub const PipEnum_PIP_READY: PipEnum = 3;
pub const PipEnum_PIP_HOLDING: PipEnum = 4;
pub type VoxType = i32;
pub const VoxType_VOX_NONE: VoxType = -1;
pub const VoxType_VOX_ACCOMPLISHED: VoxType = 0;
pub const VoxType_VOX_FAIL: VoxType = 1;
pub const VoxType_VOX_NO_FACTORY: VoxType = 2;
pub const VoxType_VOX_CONSTRUCTION: VoxType = 3;
pub const VoxType_VOX_UNIT_READY: VoxType = 4;
pub const VoxType_VOX_NEW_CONSTRUCT: VoxType = 5;
pub const VoxType_VOX_DEPLOY: VoxType = 6;
pub const VoxType_VOX_DEAD_GDI: VoxType = 7;
pub const VoxType_VOX_DEAD_NOD: VoxType = 8;
pub const VoxType_VOX_DEAD_CIV: VoxType = 9;
pub const VoxType_VOX_NO_CASH: VoxType = 10;
pub const VoxType_VOX_CONTROL_EXIT: VoxType = 11;
pub const VoxType_VOX_REINFORCEMENTS: VoxType = 12;
pub const VoxType_VOX_CANCELED: VoxType = 13;
pub const VoxType_VOX_BUILDING: VoxType = 14;
pub const VoxType_VOX_LOW_POWER: VoxType = 15;
pub const VoxType_VOX_NO_POWER: VoxType = 16;
pub const VoxType_VOX_NEED_MO_MONEY: VoxType = 17;
pub const VoxType_VOX_BASE_UNDER_ATTACK: VoxType = 18;
pub const VoxType_VOX_INCOMING_MISSILE: VoxType = 19;
pub const VoxType_VOX_ENEMY_PLANES: VoxType = 20;
pub const VoxType_VOX_INCOMING_NUKE: VoxType = 21;
pub const VoxType_VOX_UNABLE_TO_BUILD: VoxType = 22;
pub const VoxType_VOX_PRIMARY_SELECTED: VoxType = 23;
pub const VoxType_VOX_NOD_CAPTURED: VoxType = 24;
pub const VoxType_VOX_GDI_CAPTURED: VoxType = 25;
pub const VoxType_VOX_ION_CHARGING: VoxType = 26;
pub const VoxType_VOX_ION_READY: VoxType = 27;
pub const VoxType_VOX_NUKE_AVAILABLE: VoxType = 28;
pub const VoxType_VOX_NUKE_LAUNCHED: VoxType = 29;
pub const VoxType_VOX_UNIT_LOST: VoxType = 30;
pub const VoxType_VOX_STRUCTURE_LOST: VoxType = 31;
pub const VoxType_VOX_NEED_HARVESTER: VoxType = 32;
pub const VoxType_VOX_SELECT_TARGET: VoxType = 33;
pub const VoxType_VOX_AIRSTRIKE_READY: VoxType = 34;
pub const VoxType_VOX_NOT_READY: VoxType = 35;
pub const VoxType_VOX_TRANSPORT_SIGHTED: VoxType = 36;
pub const VoxType_VOX_TRANSPORT_LOADED: VoxType = 37;
pub const VoxType_VOX_PREPARE: VoxType = 38;
pub const VoxType_VOX_NEED_MO_CAPACITY: VoxType = 39;
pub const VoxType_VOX_SUSPENDED: VoxType = 40;
pub const VoxType_VOX_REPAIRING: VoxType = 41;
pub const VoxType_VOX_ENEMY_STRUCTURE: VoxType = 42;
pub const VoxType_VOX_GDI_STRUCTURE: VoxType = 43;
pub const VoxType_VOX_NOD_STRUCTURE: VoxType = 44;
pub const VoxType_VOX_ENEMY_UNIT: VoxType = 45;
pub const VoxType_VOX_COUNT: VoxType = 46;
pub const VoxType_VOX_FIRST: VoxType = 0;
pub type VocType = i32;
pub const VocType_VOC_NONE: VocType = -1;
pub const VocType_VOC_SCOLD: VocType = 72;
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
pub struct TLucentType {
    pub SourceColor: u8,
    pub DestColor: u8,
    pub Fading: u8,
    pub reserved: u8,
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
pub struct TheaterDataType {
    pub Name: *const libc::c_char,
    pub Dir: *const libc::c_char,
    pub Suffix: *const libc::c_char,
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
pub struct FileClass {}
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
pub struct MixFileClass {}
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
pub struct CCFileClass {}
impl CCFileClass {
    pub unsafe fn construct(this: *mut Self, mut name: *const libc::c_char) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingTypeClass {
    pub IsWall: bool,
}
impl DefaultConstructibleUnsafe for BuildingTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsWall).write(false);
    }
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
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
pub struct SessionStub {
    pub Type: i32,
    pub Play: i32,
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
pub struct Straw {}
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
pub struct Pipe {}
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
pub struct NoInitClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct StageClass {
    pub Stage: i32,
    pub Timer: i32,
    pub Rate: i32,
}
impl StageClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Stage).write(0_i32);
        (&raw mut (*this).Timer).write(0);
        (&raw mut (*this).Rate).write(0);
    }
    pub unsafe fn Fetch_Stage(this: *const Self) -> i32 {
        return ((*this).Stage);
    }
    pub unsafe fn Fetch_Rate(this: *const Self) -> i32 {
        return ((*this).Rate);
    }
    pub unsafe fn Set_Stage(this: *mut Self, mut stage: i32) {
        (*this).Stage = stage;
    }
    pub unsafe fn Set_Rate(this: *mut Self, mut rate: i32) {
        (*this).Timer = rate;
        (*this).Rate = rate;
    }
    pub unsafe fn About_To_Change(this: *const Self) -> bool {
        return ((((*this).Timer) == (0)) && (((*this).Rate) != (0)));
    }
    pub unsafe fn Graphic_Logic(this: *mut Self) -> bool {
        if (unsafe { StageClass::About_To_Change((this).cast_const()) }) {
            (*this).Stage.postfix_inc();
            (*this).Timer = (*this).Rate;
            return (true);
        }
        return (false);
    }
}
impl DefaultConstructibleUnsafe for StageClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Stage).write(0);
        (&raw mut (*this).Timer).write(0);
        (&raw mut (*this).Rate).write(0);
    }
}
impl Default for StageClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: StageClass = <StageClass>::zero_init();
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
pub struct RemapControlType {
    pub Color: i32,
}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTHELD: GadgetClass_FlagEnum = 2;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_LEFTUP: GadgetClass_FlagEnum = 8;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
pub const GadgetClass_FlagEnum_RIGHTHELD: GadgetClass_FlagEnum = 32;
pub const GadgetClass_FlagEnum_RIGHTRELEASE: GadgetClass_FlagEnum = 64;
pub const GadgetClass_FlagEnum_RIGHTUP: GadgetClass_FlagEnum = 128;
pub const GadgetClass_FlagEnum_KEYBOARD: GadgetClass_FlagEnum = 256;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign, move_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
}
impl GadgetClass {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((1) | (4)) as u32);
        }
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (*this).X = {
            (*this).Y = {
                (*this).Width = {
                    (*this).Height = 0;
                    (*this).Height
                };
                (*this).Width
            };
            (*this).Y
        };
        (*this).Flags = 0_u32;
        (*this).IsToRepaint = {
            (*this).IsSticky = {
                (*this).IsDisabled = 0_u32;
                (*this).IsDisabled
            };
            (*this).IsSticky
        };
    }
}
impl GadgetClass {}
impl GadgetClass {}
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
    unsafe fn Zap(&mut self) {
        self.IsToRepaint = (false as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Gadget_Zap_Count_29)).postfix_inc();
    }
}
impl GadgetClass {
    unsafe fn Flag_To_Redraw(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Gadget_Flag_Redraw_Count_30))
            .postfix_inc();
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct ControlClass {
    pub ID: u32,
}
impl ControlClass {
    pub unsafe fn construct_2(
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
        (*this).ID = id;
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).ID).write(0_u32);
        (*this).ID = 0_u32;
    }
}
impl ControlClass {}
impl ControlClass {}
impl ControlClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Control_Action_Count_31))
            .postfix_inc();
        return (1);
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
impl ToggleClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = (true as u32);
        (unsafe { (*this).Flag_To_Redraw() });
    }
}
impl ToggleClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (unsafe { (*this).Flag_To_Redraw() });
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct ShapeButtonClass {
    pub ShapeData: *const ::libc::c_void,
    pub ReflectButtonState: u32,
}
impl ShapeButtonClass {
    pub unsafe fn construct_1(this: *mut Self, mut id: u32, mut x: i32, mut y: i32) {
        (&raw mut (*this).ShapeData).write(std::ptr::null());
        (&raw mut (*this).ReflectButtonState).write(0_u32);
    }
}
impl DefaultConstructibleUnsafe for ShapeButtonClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ShapeData).write(std::ptr::null());
        (&raw mut (*this).ReflectButtonState).write(0_u32);
    }
}
impl Default for ShapeButtonClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ShapeButtonClass = <ShapeButtonClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl ShapeButtonClass {}
impl ShapeButtonClass {
    pub unsafe fn Set_Shape(this: *mut Self, mut data: *const ::libc::c_void) {
        (*this).ShapeData = data;
    }
}
impl ShapeButtonClass {
    pub unsafe fn Enable(this: *mut Self) {
        (*this).IsDisabled = (false as u32);
    }
}
impl ShapeButtonClass {
    pub unsafe fn Disable(this: *mut Self) {
        (*this).IsDisabled = (true as u32);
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
pub struct BuildingClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoClass {
    pub Type: RTTIType,
}
impl TechnoClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).Type);
    }
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (true);
    }
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(RTTIType_RTTI_NONE);
    }
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = <TechnoClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FactoryClass {
    pub Changed: bool,
    pub Blocked: bool,
    pub Completed: bool,
    pub Building: bool,
    pub ObjectRTTI: i32,
    pub SpecialItem: bool,
    pub AbandonCount: i32,
    pub Stage: i32,
    pub Obj: TechnoClass,
}
impl FactoryClass {
    pub unsafe fn Has_Changed(this: *const Self) -> bool {
        return ((*this).Changed);
    }
    pub unsafe fn Is_Blocked(this: *const Self) -> bool {
        return ((*this).Blocked);
    }
    pub unsafe fn Has_Completed(this: *const Self) -> bool {
        return ((*this).Completed);
    }
    pub unsafe fn Is_Building(this: *const Self) -> bool {
        return ((*this).Building);
    }
    pub unsafe fn Completion(this: *const Self) -> i32 {
        return ((*this).Stage);
    }
    pub unsafe fn Get_Special_Item(this: *const Self) -> bool {
        return ((*this).SpecialItem);
    }
}
impl DefaultConstructibleUnsafe for FactoryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Changed).write(false);
        (&raw mut (*this).Blocked).write(false);
        (&raw mut (*this).Completed).write(false);
        (&raw mut (*this).Building).write(false);
        (&raw mut (*this).ObjectRTTI).write(-1_i32);
        (&raw mut (*this).SpecialItem).write(false);
        (&raw mut (*this).AbandonCount).write(0);
        (&raw mut (*this).Stage).write(0);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Obj);
    }
}
impl Default for FactoryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryClass = <FactoryClass>::zero_init();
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
pub struct FactoryListClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectTypeClass {
    pub CameoData: *const ::libc::c_void,
    pub Cost: i32,
}
impl ObjectTypeClass {
    pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const ::libc::c_void {
        return ((*this).CameoData);
    }
    pub unsafe fn Full_Name(this: *const Self) -> *const libc::c_char {
        return (c"StubType").as_ptr();
    }
    pub unsafe fn Cost_Of(this: *const Self) -> i32 {
        return ((*this).Cost);
    }
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).CameoData).write(std::ptr::null());
        (&raw mut (*this).Cost).write(100);
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectTypeClass = <ObjectTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoTypeClass {
    pub Remap: i32,
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Remap).write(0);
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SuperWeaponStubClass {
    pub Present: bool,
    pub Ready: bool,
    pub Stage: i32,
    pub ImpatientCount: i32,
}
impl SuperWeaponStubClass {
    pub unsafe fn Is_Present(this: *const Self) -> bool {
        return ((*this).Present);
    }
    pub unsafe fn Is_Ready(this: *const Self) -> bool {
        return ((*this).Ready);
    }
    pub unsafe fn Anim_Stage(this: *const Self) -> i32 {
        return ((*this).Stage);
    }
    pub unsafe fn Impatient_Click(this: *mut Self) {
        (*this).ImpatientCount.postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for SuperWeaponStubClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Present).write(false);
        (&raw mut (*this).Ready).write(false);
        (&raw mut (*this).Stage).write(0);
        (&raw mut (*this).ImpatientCount).write(0);
    }
}
impl Default for SuperWeaponStubClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SuperWeaponStubClass = <SuperWeaponStubClass>::zero_init();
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
pub struct HouseTypeStub {
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub Class: *mut HouseTypeStub,
    pub SuperWeapon: [SuperWeaponStubClass; 4],
    pub IonCannon: SuperWeaponStubClass,
    pub NukeStrike: SuperWeaponStubClass,
    pub AirStrike: SuperWeaponStubClass,
    pub InfantryFactory: i32,
    pub UnitFactory: i32,
    pub BuildingFactory: i32,
    pub AircraftFactory: i32,
    pub ActLike: i32,
    pub BScan: bool,
    pub CostBias: i32,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).SuperWeapon).write(std::array::from_fn::<_, 4, _>(|_| {
            let mut __v: SuperWeaponStubClass = <SuperWeaponStubClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).IonCannon);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).NukeStrike);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).AirStrike);
        (&raw mut (*this).InfantryFactory).write(-1_i32);
        (&raw mut (*this).UnitFactory).write(-1_i32);
        (&raw mut (*this).BuildingFactory).write(-1_i32);
        (&raw mut (*this).AircraftFactory).write(-1_i32);
        (&raw mut (*this).ActLike).write(0);
        (&raw mut (*this).BScan).write(false);
        (&raw mut (*this).CostBias).write(1);
    }
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = <HouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type EventClass_EventEnum = u32;
pub const EventClass_EventEnum_PLACE: EventClass_EventEnum = 10;
pub const EventClass_EventEnum_PRODUCE: EventClass_EventEnum = 11;
pub const EventClass_EventEnum_SUSPEND: EventClass_EventEnum = 12;
pub const EventClass_EventEnum_ABANDON: EventClass_EventEnum = 13;
pub const EventClass_EventEnum_SPECIAL_PLACE: EventClass_EventEnum = 14;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct EventClass {
    pub Type: i32,
    pub ID: i32,
    pub Param: i32,
}
impl EventClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: i32, mut id: i32, mut param: i32) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Param).write(param);
    }
}
impl DefaultConstructibleUnsafe for EventClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0);
        (&raw mut (*this).ID).write(0);
        (&raw mut (*this).Param).write(0);
    }
}
impl Default for EventClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventClass = <EventClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct EventListClass {
    pub Count: i32,
    pub Last: EventClass,
}
impl DefaultConstructibleUnsafe for EventListClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Count).write(0);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Last);
    }
}
impl Default for EventListClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: EventListClass = <EventListClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return ((*this).Width);
    }
    pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return ((*this).Height);
    }
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Width).write(320);
        (&raw mut (*this).Height).write(200);
    }
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PaletteClass {
    pub data: [u8; 768],
}
impl PaletteClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut i: i32) -> *mut u8 {
        return &mut ((*this).data[(i) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut i: i32) -> *const u8 {
        return &((*this).data[(i) as usize]);
    }
}
impl DefaultConstructibleUnsafe for PaletteClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).data).write([0_u8; 768]);
        {
            let mut __tmp_0 = { ((*this).data.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 768]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = <PaletteClass>::zero_init();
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct PowerClass {
    pub IsRadarActive: bool,
    pub IsRepairMode: bool,
    pub IsSellMode: bool,
}
impl PowerClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsRadarActive).write(false);
        (&raw mut (*this).IsRepairMode).write(false);
        (&raw mut (*this).IsSellMode).write(false);
    }
}
impl DefaultConstructibleUnsafe for PowerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsRadarActive).write(false);
        (&raw mut (*this).IsRepairMode).write(false);
        (&raw mut (*this).IsSellMode).write(false);
    }
}
impl Default for PowerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PowerClass = <PowerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type SidebarClass_SideBarClassEnums = u32;
pub const SidebarClass_SideBarClassEnums_BUTTON_ACTIVATOR: SidebarClass_SideBarClassEnums = 100;
pub const SidebarClass_SideBarClassEnums_SIDEBARWIDTH: SidebarClass_SideBarClassEnums = 80;
pub const SidebarClass_SideBarClassEnums_COLUMNS: SidebarClass_SideBarClassEnums = 2;
pub type SidebarClass_StripClass_SideBarGeneralEnums = u32;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_UP:
    SidebarClass_StripClass_SideBarGeneralEnums = 200;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_DOWN:
    SidebarClass_StripClass_SideBarGeneralEnums = 210;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_SELECT:
    SidebarClass_StripClass_SideBarGeneralEnums = 220;
pub const SidebarClass_StripClass_SideBarGeneralEnums_MAX_BUILDABLES:
    SidebarClass_StripClass_SideBarGeneralEnums = 30;
pub const SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT:
    SidebarClass_StripClass_SideBarGeneralEnums = 24;
pub const SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_WIDTH:
    SidebarClass_StripClass_SideBarGeneralEnums = 32;
pub const SidebarClass_StripClass_SideBarGeneralEnums_STRIP_WIDTH:
    SidebarClass_StripClass_SideBarGeneralEnums = 35;
pub const SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE:
    SidebarClass_StripClass_SideBarGeneralEnums = 4;
pub const SidebarClass_StripClass_SideBarGeneralEnums_SCROLL_RATE:
    SidebarClass_StripClass_SideBarGeneralEnums = 8;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_SPACING_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 4;
pub const SidebarClass_StripClass_SideBarGeneralEnums_UP_X_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 2;
pub const SidebarClass_StripClass_SideBarGeneralEnums_UP_Y_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 97;
pub const SidebarClass_StripClass_SideBarGeneralEnums_DOWN_X_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 18;
pub const SidebarClass_StripClass_SideBarGeneralEnums_DOWN_Y_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 97;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_WIDTH:
    SidebarClass_StripClass_SideBarGeneralEnums = 16;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_HEIGHT:
    SidebarClass_StripClass_SideBarGeneralEnums = 12;
pub const SidebarClass_StripClass_SideBarGeneralEnums_TEXT_X_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 18;
pub const SidebarClass_StripClass_SideBarGeneralEnums_TEXT_Y_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 15;
pub const SidebarClass_StripClass_SideBarGeneralEnums_TEXT_COLOR:
    SidebarClass_StripClass_SideBarGeneralEnums = 255;
pub type SidebarClass_StripClass_SideBarStipShapeEnums = u32;
pub const SidebarClass_StripClass_SideBarStipShapeEnums_SB_BLANK:
    SidebarClass_StripClass_SideBarStipShapeEnums = 0;
pub const SidebarClass_StripClass_SideBarStipShapeEnums_SB_FRAME:
    SidebarClass_StripClass_SideBarStipShapeEnums = 1;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
    Default,
)]
struct SidebarClass_StripClass_SelectClass {
    pub Strip: *mut SidebarClass_StripClass,
    pub Index: i32,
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
pub struct SidebarClass_StripClass_BuildType {
    pub BuildableID: i32,
    pub BuildableType: RTTIType,
    pub Factory: i32,
    pub BuildableViaCapture: bool,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct SidebarClass_StripClass {
    pub ObjectWidth: i32,
    pub ObjectHeight: i32,
    pub StripWidth: i32,
    pub LeftEdgeOffset: i32,
    pub ButtonSpacingOffset: i32,
    pub X: i32,
    pub Y: i32,
    pub ID: i32,
    pub IsToRedraw: u32,
    pub IsBuilding: u32,
    pub IsScrollingDown: u32,
    pub IsScrolling: u32,
    pub Flasher: i32,
    pub TopIndex: i32,
    pub Scroller: i32,
    pub Slid: i32,
    pub BuildableCount: i32,
    pub Buildables: [SidebarClass_StripClass_BuildType; 30],
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct SidebarClass_SBGadgetClass {}
impl DefaultConstructibleUnsafe for SidebarClass_SBGadgetClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for SidebarClass_SBGadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SidebarClass_SBGadgetClass = <SidebarClass_SBGadgetClass>::zero_init();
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
    CopyableUnsafe,
    Default,
)]
pub struct SidebarClass {
    pub SideX: i32,
    pub SideY: i32,
    pub SideBarWidth: i32,
    pub SideWidth: i32,
    pub SideHeight: i32,
    pub TopHeight: i32,
    pub MaxVisible: i32,
    pub ButtonOneWidth: i32,
    pub ButtonTwoWidth: i32,
    pub ButtonThreeWidth: i32,
    pub ButtonHeight: i32,
    pub Column: [SidebarClass_StripClass; 2],
    pub IsSidebarActive: u32,
    pub IsToRedraw: u32,
    IsRepairActive: u32,
    IsUpgradeActive: u32,
    IsDemolishActive: u32,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct DisplayStubClass {
    pub RadY: i32,
    pub RadHeight: i32,
    pub TabHeight: i32,
    pub RadarButton: ShapeButtonClass,
    pub PowerButton: ShapeButtonClass,
    pub FadingLight: *const ::libc::c_void,
    pub IsTargettingMode: i32,
    pub PendingObjectPtr: *mut TechnoClass,
    pub PendingObject: i32,
    pub PendingHouse: HousesType,
}
impl DisplayStubClass {
    pub unsafe fn Get_Tab_Height(this: *const Self) -> i32 {
        return ((*this).TabHeight);
    }
}
impl DefaultConstructibleUnsafe for DisplayStubClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RadY).write(0);
        (&raw mut (*this).RadHeight).write(0);
        (&raw mut (*this).TabHeight).write(0);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).RadarButton);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).PowerButton);
        (&raw mut (*this).FadingLight).write(std::ptr::null());
        (&raw mut (*this).IsTargettingMode).write(-1_i32);
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).PendingObject).write(0);
        (&raw mut (*this).PendingHouse).write(HousesType_HOUSE_NONE);
    }
}
impl Default for DisplayStubClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DisplayStubClass = <DisplayStubClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut Debug_Map_11: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ScenarioInit_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut RunningAsDLL_13: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SidebarRedraws_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WindowList_15: std::cell::LazyCell<[[i32; 9]; 9]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 9]; 9] });
pub static mut LastTheater_16: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
pub static mut TacticalCoord_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SpecialWeaponFile_18: std::cell::LazyCell<[*const libc::c_char; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"ION".as_ptr(),
            c"ATOM".as_ptr(),
            c"BOMB".as_ptr(),
            c"".as_ptr(),
        ]
    });
pub static mut Session_28: std::cell::LazyCell<SessionStub> =
    std::cell::LazyCell::new(|| unsafe { SessionStub { Type: 0, Play: 0 } });
pub static mut PlayerPtr_19: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut PowWidth_20: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut GameToPlay_21: std::cell::LazyCell<GameType> =
    std::cell::LazyCell::new(|| unsafe { GameType_GAME_NORMAL });
pub static mut PlaybackGame_22: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Font6Ptr_23: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { (15728640_u32 as *const ::libc::c_void) });
pub static mut FontXSpacing_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut IsTheaterShape_25: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Theaters_26: std::cell::LazyCell<[TheaterDataType; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            TheaterDataType {
                Name: c"DESERT".as_ptr(),
                Dir: c"DESERT".as_ptr(),
                Suffix: c"DES".as_ptr(),
            },
            TheaterDataType {
                Name: c"JUNGLE".as_ptr(),
                Dir: c"JUNGLE".as_ptr(),
                Suffix: c"JUN".as_ptr(),
            },
            TheaterDataType {
                Name: c"TEMPERATE".as_ptr(),
                Dir: c"TEMPERAT".as_ptr(),
                Suffix: c"TEM".as_ptr(),
            },
            TheaterDataType {
                Name: c"WINTER".as_ptr(),
                Dir: c"WINTER".as_ptr(),
                Suffix: c"WIN".as_ptr(),
            },
        ]
    });
pub static mut StubResolutionFactor_56: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubCurrentFont_57: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { (15728640_u32 as *const ::libc::c_void) });
pub static mut StubBuildingIsWall_58: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubFadingName_59: std::cell::LazyCell<[libc::c_char; 256]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 256] });
pub static mut StubHiresCounter_60: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 1048576_u32 });
pub static mut StubMixCounter_61: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 2097152_u32 });
pub static mut SpecialWeaponHelp_27: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0, 231, 232, 233] });
pub static mut SpeakCount_62: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SpeakLast_63: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut SoundCount_64: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SoundLast_65: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut ManualPlaceCount_66: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SetDefaultMouseCount_67: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SetDefaultMouseLast_68: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut SetDefaultMouseLastHide_69: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UnselectAllCount_70: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CoordCellCount_71: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CoordCellLast_72: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ZoomedFlag_73: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SpyNextFlag_74: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SpyingFlag_75: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PlayerNamesFlag_76: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PlayerNamesCount_77: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PlayerNamesLast_78: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ZoomModeCount_79: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ZoomModeLast_80: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BStartCount_81: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BEndCount_82: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BenchLast_83: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut IsZoomableFlag_84: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerOneTimeCount_85: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerInitClearCount_86: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerInitIOCount_87: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerInitTheaterCount_88: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerInitTheaterLast_89: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -99_i32 });
pub static mut PowerDrawItCount_90: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerDrawItLast_91: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerAICount_92: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerRefreshCount_93: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FlagRedrawCount_94: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FlagRedrawLast_95: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut AddButtonCount_96: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut AddButtonLast_97: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut RemoveButtonCount_98: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RemoveButtonLast_99: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut ViewDimsCount_100: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ViewDimsLastX_101: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ViewDimsLastY_102: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ViewDimsLastW_103: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ViewDimsLastH_104: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HelpTextCount_105: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HelpTextLastText_106: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -99_i32 });
pub static mut HelpTextLastX_107: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HelpTextLastY_108: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HelpTextLastColor_109: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HelpTextLastTry_110: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HelpTextLastStrSum_111: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HelpTextLastStrLen_112: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RepairModeCount_113: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RepairModeLast_114: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SellModeCount_115: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SellModeLast_116: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_Gadget_Zap_Count_29: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_Gadget_Flag_Redraw_Count_30: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_Control_Action_Count_31: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_Shape_Draw_Count_32: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_Shape_Last_Data_33: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut OverrideMouseCount_117: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut OverrideMouseLast_118: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut OverrideMouseLastHide_119: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SetCostCount_120: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SetCostLast_121: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SetCursorCount_122: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SetCursorLast_123: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawCount_124: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawLastShape_125: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut DrawLastNum_126: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawLastX_127: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawLastY_128: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawLastWindow_129: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawLastFlags_130: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawLastHasRemap_131: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawLastHasTrans_132: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MFCDNames_133: std::cell::LazyCell<[[libc::c_char; 32]; 64]> =
    std::cell::LazyCell::new(|| unsafe { [[(0 as libc::c_char); 32]; 64] });
pub static mut MFCDSlotCount_134: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MFCDCount_135: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MFCDLastLen_136: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MFCDLastChecksum_137: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TranslucentCount_138: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TranslucentLastCount_139: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TranslucentLastDestNonnull_140: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TranslucentLastCycleSum_141: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FadingCount_142: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FadingLastColor_143: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FadingLastFrac_144: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LockCount_145: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UnlockCount_146: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LockResult_147: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut StubTech_148: std::cell::LazyCell<TechnoTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut StubTechPresent_149: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubTechCanBuild_150: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubFactory_151: std::cell::LazyCell<FactoryClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: FactoryClass = <FactoryClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut StubFactoryPresent_152: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubHackPrevented_153: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubBuilder_154: std::cell::LazyCell<BuildingClass> =
    std::cell::LazyCell::new(|| unsafe { <BuildingClass>::default() });
pub static mut StubBuilderPresent_155: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FactoryPool_156: std::cell::LazyCell<[FactoryClass; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: FactoryClass = <FactoryClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut StubScheme_157: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { RemapControlType { Color: 7 } });
pub static mut PipShapes_35: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { (152109056_u32 as *const ::libc::c_void) });
pub static mut Factories_34: std::cell::LazyCell<FactoryListClass> =
    std::cell::LazyCell::new(|| unsafe { <FactoryListClass>::default() });
pub static mut OutList_36: std::cell::LazyCell<EventListClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: EventListClass = <EventListClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuff_38: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPage_37: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_38))
            as *mut GraphicViewPortClass)
    });
pub static mut OtherPage_158: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut OriginalPalette_39: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut GamePalette_40: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Map_55: std::cell::LazyCell<DisplayStubClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DisplayStubClass = <DisplayStubClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub unsafe fn Speak_159(mut vox: VoxType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakLast_63)) = (vox as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakCount_62)).postfix_inc();
}
pub unsafe fn Sound_Effect_160(mut voc: VocType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundLast_65)) = (voc as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundCount_64)).postfix_inc();
}
pub unsafe fn Set_Default_Mouse_161(mut mouse: MouseType, mut hide: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseLast_68)) = (mouse as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseLastHide_69)) =
        if hide { 1 } else { 0 };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseCount_67)).postfix_inc();
}
pub unsafe fn Unselect_All_162() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnselectAllCount_70)).postfix_inc();
}
pub unsafe fn Coord_Cell_163(mut coord: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CoordCellLast_72)) = coord;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CoordCellCount_71)).postfix_inc();
    return (coord);
}
pub unsafe fn Is_Zoomed_164() -> bool {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomedFlag_73)) != (0));
}
pub unsafe fn Spy_Next_House_165() -> bool {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpyNextFlag_74)) != (0));
}
pub unsafe fn Spying_On_House_166() -> bool {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpyingFlag_75)) != (0));
}
pub unsafe fn Is_Player_Names_167() -> bool {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesFlag_76)) != (0));
}
pub unsafe fn Player_Names_168(mut on: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesLast_78)) = on;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesCount_77)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesFlag_76)) = on;
}
pub unsafe fn Zoom_Mode_169(mut cell: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomModeLast_80)) = (cell as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomModeCount_79)).postfix_inc();
}
pub unsafe fn BStart_170(mut bench: BenchType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BenchLast_83)) = (bench as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BStartCount_81)).postfix_inc();
}
pub unsafe fn BEnd_171(mut bench: BenchType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BenchLast_83)) = (bench as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BEndCount_82)).postfix_inc();
}
pub unsafe fn _makepath_172(
    mut fullname: *mut libc::c_char,
    mut drive: *const libc::c_char,
    mut dir: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    let mut p: *mut libc::c_char = fullname;
    if !(drive).is_null() {
        (unsafe { strcpy_173(p, drive) });
        p = (p).wrapping_add(libc::strlen((p).cast_const()) as usize);
    }
    if !(dir).is_null() {
        (unsafe { strcpy_173(p, dir) });
        p = (p).wrapping_add(libc::strlen((p).cast_const()) as usize);
    }
    if !(name).is_null() {
        (unsafe { strcpy_173(p, name) });
        p = (p).wrapping_add(libc::strlen((p).cast_const()) as usize);
    }
    if !(ext).is_null() {
        (unsafe { strcpy_173(p, ext) });
    }
}
pub static mut StubIOBuffer_174: std::cell::LazyCell<[u8; 16384]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 16384] });
pub static mut StubIOLen_175: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut buf: *mut ::libc::c_void, mut len: i32) -> i32 {
        let mut n: i32 = len;
        if ((n) > (*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOLen_175))) {
            n = (*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOLen_175));
        }
        if ((n) > (0)) && (!(buf).is_null()) {
            {
                let mut __tmp_1 = { (n as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOBuffer_174))
                            .as_mut_ptr() as *const ::libc::c_void),
                        buf,
                        __tmp_1,
                    )
                }
                buf
            };
        }
        return (n);
    }
}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut buf: *const ::libc::c_void, mut len: i32) {
        let mut n: i32 = len;
        if ((n) > (::std::mem::size_of::<[u8; 16384]>() as i32)) {
            n = (::std::mem::size_of::<[u8; 16384]>() as i32);
        }
        if ((n) > (0)) && (!(buf).is_null()) {
            {
                let mut __tmp_2 = { (n as usize) };
                if __tmp_2 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        buf,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOBuffer_174))
                            .as_mut_ptr() as *mut ::libc::c_void),
                        __tmp_2,
                    )
                }
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOBuffer_174)).as_mut_ptr()
                    as *mut ::libc::c_void)
            };
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOLen_175)) = n;
    }
}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubScheme_157))
            as *mut RemapControlType);
    }
}
impl FactoryClass {
    pub unsafe fn Get_Object(this: *mut Self) -> *mut TechnoClass {
        if (((*this).ObjectRTTI) < (0)) {
            return std::ptr::null_mut();
        }
        (*this).Obj.Type = (((*this).ObjectRTTI) as RTTIType);
        return (&mut (*this).Obj as *mut TechnoClass);
    }
}
impl FactoryClass {
    pub unsafe fn Abandon(this: *mut Self) {
        (*this).AbandonCount.postfix_inc();
    }
}
impl TechnoClass {
    pub unsafe fn Who_Can_Build_Me(
        this: *mut Self,
        mut a: bool,
        mut b: bool,
    ) -> *mut BuildingClass {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubBuilderPresent_155)) != 0) {
            return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubBuilder_154))
                as *mut BuildingClass);
        }
        return std::ptr::null_mut();
    }
}
impl FactoryListClass {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut id: i32) -> *mut FactoryClass {
        if ((id) < (0)) || ((id) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FactoryPool_156))
            [(id) as usize] as *mut FactoryClass);
    }
}
impl TechnoTypeClass {
    pub unsafe fn Who_Can_Build_Me(
        this: *const Self,
        mut a: bool,
        mut b: bool,
        mut house: HousesType,
    ) -> *mut ::libc::c_void {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechCanBuild_150)) != 0) {
            return ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTech_148))
                as *mut TechnoTypeClass) as *mut ::libc::c_void);
        }
        return std::ptr::null_mut();
    }
}
pub unsafe fn Fetch_Techno_Type_176(mut type_: RTTIType, mut id: i32) -> *const TechnoTypeClass {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechPresent_149)) != 0) {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTech_148))
            as *mut TechnoTypeClass)
            .cast_const();
    }
    return std::ptr::null();
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        let mut idx: i32 = (house as i32);
        if ((idx) < (0)) || ((idx) >= (16)) {
            return std::ptr::null_mut();
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut init_179))[(idx) as usize] != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut types_178))[(idx) as usize].House =
                house;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut houses_177))[(idx) as usize].Class =
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut types_178))[(idx) as usize]
                    as *mut HouseTypeStub);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut init_179))[(idx) as usize] = 1;
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut houses_177))[(idx) as usize]
            as *mut HouseClass);
    }
}
static mut houses_177: std::cell::LazyCell<[HouseClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
static mut types_178: std::cell::LazyCell<[HouseTypeStub; 16]> =
    std::cell::LazyCell::new(|| unsafe { [<HouseTypeStub>::default(); 16] });
static mut init_179: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
impl HouseClass {
    pub unsafe fn Remap_Table(this: *mut Self, mut a: bool, mut remap: i32) -> *mut ::libc::c_void {
        return ((((65536) + (remap)) as u32) as *mut ::libc::c_void);
    }
}
impl HouseClass {
    pub unsafe fn Fetch_Factory(this: *mut Self, mut type_: RTTIType) -> *mut FactoryClass {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubFactoryPresent_152)) != 0) {
            return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubFactory_151))
                as *mut FactoryClass);
        }
        return std::ptr::null_mut();
    }
}
impl HouseClass {
    pub unsafe fn Is_Hack_Prevented(this: *mut Self, mut type_: RTTIType, mut id: i32) -> bool {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubHackPrevented_153)) != (0));
    }
}
impl HouseClass {
    pub unsafe fn Manual_Place(
        this: *mut Self,
        mut builder: *mut BuildingClass,
        mut pending: *mut BuildingClass,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ManualPlaceCount_66)).postfix_inc();
    }
}
impl EventListClass {
    pub unsafe fn Add(this: *mut Self, ev: *const EventClass) {
        (*this).Last = (*ev);
        (*this).Count.postfix_inc();
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Lock(this: *mut Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LockCount_145)).postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut LockResult_147)) != (0));
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Unlock(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UnlockCount_146)).postfix_inc();
    }
}
pub unsafe fn Build_Translucent_Table_180(
    palette: *const PaletteClass,
    mut control: *const TLucentType,
    mut count: i32,
    mut buffer: *mut ::libc::c_void,
) -> *mut ::libc::c_void {
    let mut sum: i32 = 0;
    {
        let mut i: i32 = ((32) * (3));
        'loop_: while ((i) < (((32) + (7)) * (3))) {
            'for_body: {
                sum += ((*palette).data[(i) as usize] as i32);
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastCycleSum_141)) = sum;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastCount_139)) = count;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastDestNonnull_140)) =
        if !((buffer).is_null()) { 1 } else { 0 };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentCount_138)).postfix_inc();
    return (buffer);
}
pub unsafe fn Conquer_Build_Fading_Table_181(
    palette: *const PaletteClass,
    mut dest: *mut ::libc::c_void,
    mut color: i32,
    mut frac: i32,
) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingLastColor_143)) = color;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingLastFrac_144)) = frac;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingCount_142)).postfix_inc();
    return (dest);
}
impl MFCD {
    pub unsafe fn Retrieve(mut name: *const libc::c_char) -> *const ::libc::c_void {
        let mut len: i32 = if !(name).is_null() {
            ((libc::strlen(name)) as i32)
        } else {
            0
        };
        let mut sum: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (len)) {
                'for_body: {
                    sum += (((*name.offset((i) as isize)) as u8) as i32);
                }
                i.postfix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDLastLen_136)) = len;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDLastChecksum_137)) = sum;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDCount_135)).postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDSlotCount_134)))
            {
                'for_body: {
                    if ((libc::strcmp(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDNames_133))
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const(),
                        if !(name).is_null() {
                            name
                        } else {
                            c"".as_ptr()
                        },
                    )) == (0))
                    {
                        return ((((131072) + ((i) * (16))) as u32) as *const ::libc::c_void);
                    }
                }
                i.postfix_inc();
            }
        }
        let mut slot: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDSlotCount_134));
        if ((slot) < (64)) {
            (unsafe {
                strncpy_182(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDNames_133))
                        [(slot) as usize]
                        .as_mut_ptr(),
                    if !(name).is_null() {
                        name
                    } else {
                        c"".as_ptr()
                    },
                    31_usize,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDNames_133))[(slot) as usize]
                [(31) as usize] = ('\0' as libc::c_char);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDSlotCount_134)).postfix_inc();
        }
        return ((((131072) + ((slot) * (16))) as u32) as *const ::libc::c_void);
    }
}
pub unsafe fn Record_Draw_183(
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut remapper: *const ::libc::c_void,
    mut translucent: *const ::libc::c_void,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastShape_125)) =
        (shapefile as u32).clone();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastNum_126)) = shapenum;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastX_127)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastY_128)) = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastWindow_129)) = (window as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastFlags_130)) = (flags as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastHasRemap_131)) =
        if !((remapper).is_null()) { 1 } else { 0 };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastHasTrans_132)) =
        if !((translucent).is_null()) { 1 } else { 0 };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawCount_124)).postfix_inc();
}
pub unsafe fn CC_Draw_Shape_184(
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut fadingdata: *const ::libc::c_void,
    mut ghostdata: *const ::libc::c_void,
    mut rotation: i32,
) {
    (unsafe {
        Record_Draw_183(
            shapefile, shapenum, x, y, window, flags, fadingdata, ghostdata,
        )
    });
}
impl PowerClass {}
impl PowerClass {
    unsafe fn One_Time(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerOneTimeCount_85)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Init_Clear(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitClearCount_86)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Init_IO(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitIOCount_87)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Init_Theater(&mut self, theater: TheaterType) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitTheaterLast_89)) =
            (theater as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitTheaterCount_88)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Draw_It(&mut self, complete: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerDrawItLast_91)) =
            if complete { 1 } else { 0 };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerDrawItCount_90)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerAICount_92)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Refresh_Cells(&mut self, cell: i32, list: *const i16) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerRefreshCount_93)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Flag_To_Redraw(&mut self, complete: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FlagRedrawLast_95)) =
            if complete { 1 } else { 0 };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FlagRedrawCount_94)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Add_A_Button(&mut self, gadget: *mut GadgetClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AddButtonLast_97)) = ((gadget) as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AddButtonCount_96)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Remove_A_Button(&mut self, gadget: *mut GadgetClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RemoveButtonLast_99)) = ((gadget) as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RemoveButtonCount_98)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Set_View_Dimensions(&mut self, x: i32, y: i32, width: i32, height: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastX_101)) = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastY_102)) = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastW_103)) = width;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastH_104)) = height;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsCount_100)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Help_Text_14(&mut self, text: i32, x: i32, y: i32, color: i32, try_you: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastText_106)) = text;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastX_107)) = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastY_108)) = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastColor_109)) = color;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastTry_110)) =
            if try_you { 1 } else { 0 };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextCount_105)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Help_Text_15(
        &mut self,
        text: *const libc::c_char,
        x: i32,
        y: i32,
        color: i32,
        try_you: bool,
    ) {
        let sum: i32 = 0;
        let len: i32 = if !(text).is_null() {
            ((libc::strlen(text)) as i32)
        } else {
            0
        };
        {
            let i: i32 = 0;
            'loop_: while ((i) < (len)) {
                'for_body: {
                    sum += (((*text.offset((i) as isize)) as u8) as i32);
                }
                i.postfix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastStrSum_111)) = sum;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastStrLen_112)) = len;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastText_106)) = -77_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastX_107)) = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastY_108)) = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastColor_109)) = color;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastTry_110)) =
            if try_you { 1 } else { 0 };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextCount_105)).postfix_inc();
    }
}
impl PowerClass {
    pub unsafe fn Repair_Mode_Control(this: *mut Self, mut control: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RepairModeLast_114)) = control;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RepairModeCount_113)).postfix_inc();
    }
}
impl PowerClass {
    pub unsafe fn Sell_Mode_Control(this: *mut Self, mut control: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SellModeLast_116)) = control;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SellModeCount_115)).postfix_inc();
    }
}
impl PowerClass {
    pub unsafe fn Is_Zoomable(this: *mut Self) -> bool {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut IsZoomableFlag_84)) != (0));
    }
}
impl DisplayStubClass {
    pub unsafe fn Override_Mouse_Shape(this: *mut Self, mut mouse: MouseType, mut hide: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseLast_118)) = (mouse as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseLastHide_119)) =
            if hide { 1 } else { 0 };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseCount_117)).postfix_inc();
    }
}
impl DisplayStubClass {
    pub unsafe fn Set_Cursor_Shape(this: *mut Self, mut shape: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCursorLast_123)) = shape;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCursorCount_122)).postfix_inc();
    }
}
impl DisplayStubClass {
    pub unsafe fn Set_Cost(this: *mut Self, mut cost: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCostLast_121)) = cost;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCostCount_120)).postfix_inc();
    }
}
pub unsafe fn Hires_Retrieve_185(mut name: *const libc::c_char) -> *const ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubHiresCounter_60)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubHiresCounter_60)).wrapping_add(256_u32);
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubHiresCounter_60))
        as *const ::libc::c_void);
}
pub unsafe fn Set_Font_186(mut font: *const ::libc::c_void) -> *mut ::libc::c_void {
    let mut old: *const ::libc::c_void =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubCurrentFont_57));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubCurrentFont_57)) = font;
    return (old as *mut ::libc::c_void);
}
pub unsafe fn Get_Resolution_Factor_187() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubResolutionFactor_56));
}
pub unsafe fn Get_Build_Frame_Height_188(mut shapefile: *const ::libc::c_void) -> i32 {
    return (24);
}
pub unsafe fn Fading_Table_Name_189(
    mut base: *const libc::c_char,
    mut theater: TheaterType,
) -> *const libc::c_char {
    (unsafe {
        libc::snprintf(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubFadingName_59)).as_mut_ptr()
                as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 256]>() as usize,
            c"%s%s".as_ptr() as *const libc::c_char,
            (base),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_26))
                [(theater as i32) as usize]
                .Suffix),
        )
    });
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubFadingName_59)).as_mut_ptr())
        .cast_const();
}
pub unsafe fn Fancy_Text_Print_190(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut fore: u32,
    mut back: u32,
    mut flags: i32,
) {
}
pub unsafe fn Text_String_191(mut text: i32) -> *const libc::c_char {
    return (c"StubText").as_ptr();
}
pub unsafe fn String_Pixel_Width_192(mut text: *const libc::c_char) -> i32 {
    return (40);
}
impl MixFileClass {
    pub unsafe fn Retrieve(mut name: *const libc::c_char) -> *const ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMixCounter_61)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMixCounter_61))
                .wrapping_add(256_u32);
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubMixCounter_61))
            as *const ::libc::c_void);
    }
}
impl CCFileClass {}
impl CCFileClass {
    pub unsafe fn Write(this: *mut Self, mut buf: *const ::libc::c_void, mut len: i32) -> bool {
        return (true);
    }
}
impl CCFileClass {
    pub unsafe fn Read(this: *mut Self, mut buf: *mut ::libc::c_void, mut len: i32) -> bool {
        return (true);
    }
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut BuildingTypeClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ref_193)).IsWall =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubBuildingIsWall_58)) != (0));
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ref_193));
    }
}
static mut ref_193: std::cell::LazyCell<BuildingTypeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
impl GraphicViewPortClass {
    pub unsafe fn Draw_Line(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
    }
}
impl PowerClass {
    unsafe fn Help_Text_16(
        &mut self,
        text: *const libc::c_char,
        x: i32,
        y: i32,
        color: i32,
        try_you: bool,
        cost: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCostLast_121)) = cost;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCostCount_120)).postfix_inc();
        (unsafe { self.Help_Text_15(text, x, y, color, try_you) });
    }
}
pub unsafe fn Stub_Set_Seen_Size_194(mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_38)).Width = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_38)).Height = h;
}
pub unsafe fn Stub_Set_Resolution_Factor_195(mut v: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubResolutionFactor_56)) = v;
}
pub unsafe fn Stub_Set_PowWidth_196(mut v: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowWidth_20)) = v;
}
pub unsafe fn Stub_Set_GameToPlay_197(mut v: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21)) = ((v) as GameType);
}
pub unsafe fn Stub_Set_PlaybackGame_198(mut v: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_22)) = v;
}
pub unsafe fn Stub_Set_Building_IsWall_199(mut v: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubBuildingIsWall_58)) = v;
}
pub unsafe fn Stub_Set_Tech_Present_200(mut present: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechPresent_149)) = present;
}
pub unsafe fn Stub_Set_Tech_Can_Build_201(mut can: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechCanBuild_150)) = can;
}
pub unsafe fn Stub_Set_Tech_Remap_202(mut remap: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTech_148)).Remap = remap;
}
pub unsafe fn Stub_Set_Tech_Cost_203(mut cost: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTech_148)).Cost = cost;
}
pub unsafe fn Stub_Set_Tech_Cameo_204(mut cameo: *const ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTech_148)).CameoData = cameo;
}
pub unsafe fn Stub_Set_Factory_Present_205(mut present: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubFactoryPresent_152)) = present;
}
pub unsafe fn Stub_Set_Hack_Prevented_206(mut prevented: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubHackPrevented_153)) = prevented;
}
pub unsafe fn Stub_Set_Builder_Present_207(mut present: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubBuilderPresent_155)) = present;
}
pub unsafe fn Stub_Set_Lock_Result_208(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LockResult_147)) = result;
}
pub unsafe fn Stub_Set_Is_Zoomable_209(mut v: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsZoomableFlag_84)) = v;
}
pub unsafe fn Stub_Set_Zoom_Flags_210(
    mut zoomed: i32,
    mut spy_next: i32,
    mut spying: i32,
    mut player_names: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomedFlag_73)) = zoomed;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpyNextFlag_74)) = spy_next;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpyingFlag_75)) = spying;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesFlag_76)) = player_names;
}
pub unsafe fn Stub_Reset_Recorders_211() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakCount_62)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakLast_63)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundCount_64)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundLast_65)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ManualPlaceCount_66)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseCount_67)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseLast_68)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseLastHide_69)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnselectAllCount_70)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CoordCellCount_71)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CoordCellLast_72)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesCount_77)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesLast_78)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomModeCount_79)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomModeLast_80)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BStartCount_81)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BEndCount_82)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BenchLast_83)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerOneTimeCount_85)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitClearCount_86)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitIOCount_87)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitTheaterCount_88)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitTheaterLast_89)) = -99_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerDrawItCount_90)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerDrawItLast_91)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerAICount_92)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerRefreshCount_93)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FlagRedrawCount_94)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FlagRedrawLast_95)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AddButtonCount_96)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AddButtonLast_97)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RemoveButtonCount_98)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RemoveButtonLast_99)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsCount_100)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastX_101)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastY_102)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastW_103)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastH_104)) = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastH_104))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastW_103))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastY_102))
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextCount_105)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastText_106)) = -99_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastX_107)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastY_108)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastColor_109)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastTry_110)) = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastTry_110))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastColor_109))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastY_108))
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastStrSum_111)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastStrLen_112)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RepairModeCount_113)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RepairModeLast_114)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SellModeCount_115)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SellModeLast_116)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Gadget_Zap_Count_29)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Gadget_Flag_Redraw_Count_30)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Control_Action_Count_31)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Shape_Draw_Count_32)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Shape_Last_Data_33)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseCount_117)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseLast_118)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseLastHide_119)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCostCount_120)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCostLast_121)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCursorCount_122)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCursorLast_123)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawCount_124)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastShape_125)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastNum_126)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastX_127)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastY_128)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastWindow_129)) = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastFlags_130)) = {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastHasRemap_131)) = {
                            (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut DrawLastHasTrans_132,
                            )) = 0;
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastHasTrans_132))
                        };
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastHasRemap_131))
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastFlags_130))
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastWindow_129))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastY_128))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastX_127))
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDSlotCount_134)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDCount_135)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDLastLen_136)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDLastChecksum_137)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentCount_138)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastCount_139)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastDestNonnull_140)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastCycleSum_141)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingCount_142)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingLastColor_143)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingLastFrac_144)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LockCount_145)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnlockCount_146)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LockResult_147)) = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsZoomableFlag_84)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomedFlag_73)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SpyNextFlag_74)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpyingFlag_75)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesFlag_76)) = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesFlag_76))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpyingFlag_75))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SpyNextFlag_74))
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubFactoryPresent_152)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubHackPrevented_153)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubBuilderPresent_155)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechPresent_149)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechCanBuild_150)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_36)).Count = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_36)).Last = {
        let mut __v: EventClass = <EventClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FactoryPool_156))[(i) as usize] = {
                    let mut __v: FactoryClass = <FactoryClass>::zero_init();
                    DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                    __v
                };
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubFactory_151)) = {
        let mut __v: FactoryClass = <FactoryClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubResolutionFactor_56)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubBuildingIsWall_58)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowWidth_20)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21)) = GameType_GAME_NORMAL;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_22)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_38)).Width = 320;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_38)).Height = 200;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_25)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubHiresCounter_60)) = 1048576_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubMixCounter_61)) = 2097152_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_37)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_38))
            as *mut GraphicViewPortClass);
}
pub unsafe fn Stub_Speak_Count_212() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakCount_62));
}
pub unsafe fn Stub_Speak_Last_213() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakLast_63));
}
pub unsafe fn Stub_Sound_Count_214() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundCount_64));
}
pub unsafe fn Stub_Sound_Last_215() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundLast_65));
}
pub unsafe fn Stub_Event_Count_216() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_36)).Count);
}
pub unsafe fn Stub_Event_Last_Type_217() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_36))
        .Last
        .Type);
}
pub unsafe fn Stub_Event_Last_ID_218() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_36))
        .Last
        .ID);
}
pub unsafe fn Stub_Event_Last_Param_219() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_36))
        .Last
        .Param);
}
pub unsafe fn Stub_Manual_Place_Count_220() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ManualPlaceCount_66));
}
pub unsafe fn Stub_Power_One_Time_Count_221() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerOneTimeCount_85));
}
pub unsafe fn Stub_Power_Init_Clear_Count_222() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitClearCount_86));
}
pub unsafe fn Stub_Power_Init_IO_Count_223() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitIOCount_87));
}
pub unsafe fn Stub_Power_Init_Theater_Count_224() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitTheaterCount_88));
}
pub unsafe fn Stub_Power_Init_Theater_Last_225() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitTheaterLast_89));
}
pub unsafe fn Stub_Power_Draw_It_Count_226() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerDrawItCount_90));
}
pub unsafe fn Stub_Power_Draw_It_Last_227() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerDrawItLast_91));
}
pub unsafe fn Stub_Power_AI_Count_228() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerAICount_92));
}
pub unsafe fn Stub_Power_Refresh_Count_229() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerRefreshCount_93));
}
pub unsafe fn Stub_Flag_Redraw_Count_230() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FlagRedrawCount_94));
}
pub unsafe fn Stub_Flag_Redraw_Last_231() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FlagRedrawLast_95));
}
pub unsafe fn Stub_Add_Button_Count_232() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut AddButtonCount_96));
}
pub unsafe fn Stub_Add_Button_Last_233() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut AddButtonLast_97));
}
pub unsafe fn Stub_Remove_Button_Count_234() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RemoveButtonCount_98));
}
pub unsafe fn Stub_Remove_Button_Last_235() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RemoveButtonLast_99));
}
pub unsafe fn Stub_View_Dims_Count_236() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsCount_100));
}
pub unsafe fn Stub_View_Dims_Last_X_237() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastX_101));
}
pub unsafe fn Stub_View_Dims_Last_Y_238() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastY_102));
}
pub unsafe fn Stub_View_Dims_Last_W_239() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastW_103));
}
pub unsafe fn Stub_View_Dims_Last_H_240() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastH_104));
}
pub unsafe fn Stub_Help_Text_Count_241() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextCount_105));
}
pub unsafe fn Stub_Help_Text_Last_Text_242() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastText_106));
}
pub unsafe fn Stub_Help_Text_Last_X_243() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastX_107));
}
pub unsafe fn Stub_Help_Text_Last_Y_244() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastY_108));
}
pub unsafe fn Stub_Help_Text_Last_Color_245() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastColor_109));
}
pub unsafe fn Stub_Help_Text_Last_Try_246() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastTry_110));
}
pub unsafe fn Stub_Help_Text_Last_Str_Sum_247() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastStrSum_111));
}
pub unsafe fn Stub_Help_Text_Last_Str_Len_248() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastStrLen_112));
}
pub unsafe fn Stub_Repair_Mode_Count_249() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RepairModeCount_113));
}
pub unsafe fn Stub_Repair_Mode_Last_250() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RepairModeLast_114));
}
pub unsafe fn Stub_Sell_Mode_Count_251() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SellModeCount_115));
}
pub unsafe fn Stub_Sell_Mode_Last_252() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SellModeLast_116));
}
pub unsafe fn Stub_Set_Default_Mouse_Count_253() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseCount_67));
}
pub unsafe fn Stub_Set_Default_Mouse_Last_254() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseLast_68));
}
pub unsafe fn Stub_Set_Default_Mouse_Last_Hide_255() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseLastHide_69));
}
pub unsafe fn Stub_Unselect_All_Count_256() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut UnselectAllCount_70));
}
pub unsafe fn Stub_Coord_Cell_Count_257() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CoordCellCount_71));
}
pub unsafe fn Stub_Coord_Cell_Last_258() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CoordCellLast_72));
}
pub unsafe fn Stub_Player_Names_Count_259() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesCount_77));
}
pub unsafe fn Stub_Player_Names_Last_260() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesLast_78));
}
pub unsafe fn Stub_Zoom_Mode_Count_261() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomModeCount_79));
}
pub unsafe fn Stub_Zoom_Mode_Last_262() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomModeLast_80));
}
pub unsafe fn Stub_BStart_Count_263() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BStartCount_81));
}
pub unsafe fn Stub_BEnd_Count_264() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BEndCount_82));
}
pub unsafe fn Stub_Bench_Last_265() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BenchLast_83));
}
pub unsafe fn Stub_Draw_Count_266() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawCount_124));
}
pub unsafe fn Stub_Draw_Last_Shape_267() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastShape_125));
}
pub unsafe fn Stub_Draw_Last_Num_268() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastNum_126));
}
pub unsafe fn Stub_Draw_Last_X_269() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastX_127));
}
pub unsafe fn Stub_Draw_Last_Y_270() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastY_128));
}
pub unsafe fn Stub_Draw_Last_Window_271() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastWindow_129));
}
pub unsafe fn Stub_Draw_Last_Flags_272() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastFlags_130));
}
pub unsafe fn Stub_Draw_Last_Has_Remap_273() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastHasRemap_131));
}
pub unsafe fn Stub_Draw_Last_Has_Trans_274() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastHasTrans_132));
}
pub unsafe fn Stub_MFCD_Count_275() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDCount_135));
}
pub unsafe fn Stub_MFCD_Last_Len_276() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDLastLen_136));
}
pub unsafe fn Stub_MFCD_Last_Checksum_277() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDLastChecksum_137));
}
pub unsafe fn Stub_Translucent_Count_278() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentCount_138));
}
pub unsafe fn Stub_Translucent_Last_Count_279() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastCount_139));
}
pub unsafe fn Stub_Translucent_Last_Dest_Nonnull_280() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastDestNonnull_140));
}
pub unsafe fn Stub_Translucent_Last_Cycle_Sum_281() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastCycleSum_141));
}
pub unsafe fn Stub_Fading_Count_282() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingCount_142));
}
pub unsafe fn Stub_Fading_Last_Color_283() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingLastColor_143));
}
pub unsafe fn Stub_Fading_Last_Frac_284() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingLastFrac_144));
}
pub unsafe fn Stub_Lock_Count_285() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LockCount_145));
}
pub unsafe fn Stub_Unlock_Count_286() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut UnlockCount_146));
}
pub unsafe fn Stub_Override_Mouse_Count_287() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseCount_117));
}
pub unsafe fn Stub_Override_Mouse_Last_288() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseLast_118));
}
pub unsafe fn Stub_Override_Mouse_Last_Hide_289() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseLastHide_119));
}
pub unsafe fn Stub_Set_Cost_Count_290() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCostCount_120));
}
pub unsafe fn Stub_Set_Cost_Last_291() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCostLast_121));
}
pub unsafe fn Stub_Set_Cursor_Count_292() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCursorCount_122));
}
pub unsafe fn Stub_Set_Cursor_Last_293() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCursorLast_123));
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl DefaultConstructibleUnsafe for SidebarClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SideX).write(0_i32);
        (&raw mut (*this).SideY).write(0_i32);
        (&raw mut (*this).SideBarWidth).write(0_i32);
        (&raw mut (*this).SideWidth).write(0_i32);
        (&raw mut (*this).SideHeight).write(0_i32);
        (&raw mut (*this).TopHeight).write(0_i32);
        (&raw mut (*this).MaxVisible).write(0_i32);
        (&raw mut (*this).ButtonOneWidth).write(0_i32);
        (&raw mut (*this).ButtonTwoWidth).write(0_i32);
        (&raw mut (*this).ButtonThreeWidth).write(0_i32);
        (&raw mut (*this).ButtonHeight).write(0_i32);
        (&raw mut (*this).Column).write(std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: SidebarClass_StripClass = <SidebarClass_StripClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).IsSidebarActive).write(0_u32);
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).IsRepairActive).write(0_u32);
        (&raw mut (*this).IsUpgradeActive).write(0_u32);
        (&raw mut (*this).IsDemolishActive).write(0_u32);
        (*this).IsSidebarActive = (false as u32);
        (*this).IsRepairActive = (false as u32);
        (*this).IsUpgradeActive = (false as u32);
        (*this).IsDemolishActive = (false as u32);
        (*this).IsToRedraw = (true as u32);
    }
}
pub static mut ClockTranslucentTable_54: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut LastTheater_50: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
pub type ButtonNumberType = u32;
pub const ButtonNumberType_BUTTON_RADAR: ButtonNumberType = 100;
pub const ButtonNumberType_BUTTON_REPAIR: ButtonNumberType = 101;
pub const ButtonNumberType_BUTTON_DEMOLISH: ButtonNumberType = 102;
pub const ButtonNumberType_BUTTON_UPGRADE: ButtonNumberType = 103;
pub const ButtonNumberType_BUTTON_SELECT: ButtonNumberType = 104;
pub const ButtonNumberType_BUTTON_ZOOM: ButtonNumberType = 105;
pub static mut Background_44: std::cell::LazyCell<SidebarClass_SBGadgetClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SidebarClass_SBGadgetClass = <SidebarClass_SBGadgetClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Repair_41: std::cell::LazyCell<ShapeButtonClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: ShapeButtonClass = <ShapeButtonClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Upgrade_42: std::cell::LazyCell<ShapeButtonClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: ShapeButtonClass = <ShapeButtonClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Zoom_43: std::cell::LazyCell<ShapeButtonClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: ShapeButtonClass = <ShapeButtonClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut UpButton_51: std::cell::LazyCell<[ShapeButtonClass; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: ShapeButtonClass = <ShapeButtonClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut DownButton_52: std::cell::LazyCell<[ShapeButtonClass; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: ShapeButtonClass = <ShapeButtonClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut SelectButton_53: std::cell::LazyCell<[[SidebarClass_StripClass_SelectClass; 4]; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: SidebarClass_StripClass_SelectClass =
                <SidebarClass_StripClass_SelectClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut LogoShapes_47: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut ClockShapes_48: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut SpecialShapes_49: std::cell::LazyCell<[*const ::libc::c_void; 3]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null(); 3] });
pub static mut SidebarShape1_45: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut SidebarShape2_46: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
impl SidebarClass {
    unsafe fn Which_Column(this: *mut Self, mut type_: RTTIType) -> i32 {
        if ((type_ as i32) == (RTTIType_RTTI_BUILDINGTYPE as i32))
            || ((type_ as i32) == (RTTIType_RTTI_BUILDING as i32))
        {
            return (0);
        }
        return (1);
    }
}
impl SidebarClass {
    pub unsafe fn Factory_Link(
        this: *mut Self,
        mut factory: i32,
        mut type_: RTTIType,
        mut id: i32,
    ) -> bool {
        return (unsafe {
            let _type_: RTTIType = type_;
            SidebarClass_StripClass::Factory_Link(
                &raw mut (*this).Column
                    [(unsafe { SidebarClass::Which_Column(this, type_) }) as usize],
                factory,
                _type_,
                id,
            )
        });
    }
}
impl SidebarClass {
    unsafe fn Activate_Repair(this: *mut Self, mut control: i32) -> bool {
        let mut old: bool = ((*this).IsRepairActive != 0);
        if ((control) == (-1_i32)) {
            control = if ((*this).IsRepairActive != 0) { 0 } else { 1 };
        }
        'switch: {
            match { control } {
                __v if __v == 1 => {
                    (*this).IsRepairActive = (true as u32);
                    break 'switch;
                }
                _ => {
                    (*this).IsRepairActive = (false as u32);
                    break 'switch;
                }
            }
        };
        if ((old as u32) != ((*this).IsRepairActive)) {
            (unsafe { (*this).Flag_To_Redraw(false) });
            (*this).IsToRedraw = (true as u32);
            if !((*this).IsRepairActive != 0) {
                (unsafe { (*this).Help_Text_14(0, -1_i32, -1_i32, 0, false) });
                (unsafe { Set_Default_Mouse_161(MouseType_MOUSE_NORMAL, false) });
            }
        }
        return (old);
    }
}
impl SidebarClass {
    unsafe fn Activate_Upgrade(this: *mut Self, mut control: i32) -> bool {
        let mut old: bool = ((*this).IsUpgradeActive != 0);
        if ((control) == (-1_i32)) {
            control = if ((*this).IsUpgradeActive != 0) { 0 } else { 1 };
        }
        'switch: {
            match { control } {
                __v if __v == 1 => {
                    (*this).IsUpgradeActive = (true as u32);
                    break 'switch;
                }
                _ => {
                    (*this).IsUpgradeActive = (false as u32);
                    break 'switch;
                }
            }
        };
        if ((old as u32) != ((*this).IsUpgradeActive)) {
            (unsafe { (*this).Flag_To_Redraw(false) });
            (*this).IsToRedraw = (true as u32);
            if !((*this).IsUpgradeActive != 0) {
                (unsafe { Set_Default_Mouse_161(MouseType_MOUSE_NORMAL, false) });
            }
        }
        return (old);
    }
}
impl SidebarClass {
    unsafe fn Activate_Demolish(this: *mut Self, mut control: i32) -> bool {
        let mut old: bool = ((*this).IsDemolishActive != 0);
        if ((control) == (-1_i32)) {
            control = if ((*this).IsDemolishActive != 0) {
                0
            } else {
                1
            };
        }
        'switch: {
            match { control } {
                __v if __v == 1 => {
                    (*this).IsDemolishActive = (true as u32);
                    break 'switch;
                }
                _ => {
                    (*this).IsDemolishActive = (false as u32);
                    break 'switch;
                }
            }
        };
        if ((old as u32) != ((*this).IsDemolishActive)) {
            (unsafe { (*this).Flag_To_Redraw(false) });
            (*this).IsToRedraw = (true as u32);
            if !((*this).IsDemolishActive != 0) {
                (unsafe { Set_Default_Mouse_161(MouseType_MOUSE_NORMAL, false) });
            }
        }
        return (old);
    }
}
impl SidebarClass {
    pub unsafe fn Add(
        this: *mut Self,
        mut type_: RTTIType,
        mut id: i32,
        mut via_capture: bool,
    ) -> bool {
        let mut column: i32 = 0_i32;
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_11)) {
            column = (unsafe { SidebarClass::Which_Column(this, type_) });
            if (unsafe {
                SidebarClass_StripClass::Add(
                    &raw mut (*this).Column[(column) as usize],
                    type_,
                    id,
                    via_capture,
                )
            }) {
                (unsafe { SidebarClass::Activate(this, 1) });
                (*this).IsToRedraw = (true as u32);
                (unsafe { (*this).Flag_To_Redraw(false) });
                return (true);
            }
            return (false);
        }
        return (false);
    }
}
impl SidebarClass {
    unsafe fn Scroll(this: *mut Self, mut up: bool, mut column: i32) -> bool {
        if (unsafe {
            SidebarClass_StripClass::Scroll(&raw mut (*this).Column[(column) as usize], up)
        }) {
            (*this).IsToRedraw = (true as u32);
            (unsafe { (*this).Flag_To_Redraw(false) });
            return (true);
        }
        return (false);
    }
}
impl SidebarClass {
    pub unsafe fn Recalc(this: *mut Self) {
        let mut redraw: bool = false;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21)) as i32)
            == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            return;
        }
        redraw = ((redraw as i32)
            | ((unsafe { SidebarClass_StripClass::Recalc(&raw mut (*this).Column[(0) as usize]) })
                as i32))
            != 0;
        redraw = ((redraw as i32)
            | ((unsafe { SidebarClass_StripClass::Recalc(&raw mut (*this).Column[(1) as usize]) })
                as i32))
            != 0;
        if redraw {
            (*this).IsToRedraw = (true as u32);
            (unsafe { (*this).Flag_To_Redraw(false) });
        }
    }
}
impl SidebarClass {
    pub unsafe fn Activate(this: *mut Self, mut control: i32) -> bool {
        if ((control) < (100)) {
            return ((*this).IsSidebarActive != 0);
        }
        let mut old: bool = ((*this).IsSidebarActive != 0);
        let mut sidex: i32 = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_38)),
            )
        }) - ((*this).SideBarWidth));
        let mut sidey: i32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).RadY)
            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).RadHeight));
        let mut topheight: i32 = 13;
        let mut sidewidth: i32 = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_38)),
            )
        }) - (sidex));
        let mut sideheight: i32 = ((unsafe {
            GraphicViewPortClass::Get_Height(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_38)),
            )
        }) - (sidey));
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlaybackGame_22)) != 0) {
            return (old);
        }
        'switch: {
            match { control } {
                __v if __v == -1_i32 => {
                    (*this).IsSidebarActive =
                        ((((*this).IsSidebarActive) == (false as u32)) as u32);
                    break 'switch;
                }
                __v if __v == 1 => {
                    (*this).IsSidebarActive = (true as u32);
                    break 'switch;
                }
                _ => {
                    (*this).IsSidebarActive = (false as u32);
                    break 'switch;
                }
            }
        };
        if (((*this).IsSidebarActive) != (old as u32)) {
            if ((*this).IsSidebarActive != 0) {
                (unsafe {
                    (*this).Set_View_Dimensions(
                        0,
                        (unsafe {
                            DisplayStubClass::Get_Tab_Height(
                                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)),
                            )
                        }),
                        ((unsafe {
                            GraphicViewPortClass::Get_Width(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SeenBuff_38,
                                )),
                            )
                        }) - (sidewidth)),
                        -1_i32,
                    )
                });
                (*this).IsToRedraw = (true as u32);
                (unsafe { (*this).Help_Text_14(0, -1_i32, -1_i32, 0, false) });
                (unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)),
                    )
                });
                (unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)),
                    )
                });
                (unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_43)).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_43)),
                    )
                });
                (unsafe {
                    SidebarClass_StripClass::Activate(&raw mut (*this).Column[(0) as usize])
                });
                (unsafe {
                    SidebarClass_StripClass::Activate(&raw mut (*this).Column[(1) as usize])
                });
                (unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Background_44)).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Background_44)),
                    )
                });
                (unsafe {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                        .RadarButton
                        .Zap()
                });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).RadarButton,
                    )
                });
                (unsafe {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                        .PowerButton
                        .Zap()
                });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).PowerButton,
                    )
                });
            } else {
                (unsafe { (*this).Help_Text_14(0, -1_i32, -1_i32, 0, false) });
                (unsafe {
                    (*this).Set_View_Dimensions(
                        0,
                        (unsafe {
                            DisplayStubClass::Get_Tab_Height(
                                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)),
                            )
                        }),
                        -1_i32,
                        -1_i32,
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)),
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)),
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_43)),
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Background_44)),
                    )
                });
                (unsafe {
                    SidebarClass_StripClass::Deactivate(&raw mut (*this).Column[(0) as usize])
                });
                (unsafe {
                    SidebarClass_StripClass::Deactivate(&raw mut (*this).Column[(1) as usize])
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).RadarButton,
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).PowerButton,
                    )
                });
            }
            (unsafe { (*this).Flag_To_Redraw(true) });
        }
        return (old);
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn One_Time(this: *mut Self, mut _a0: i32) {
        let mut factor: i32 = (unsafe { Get_Resolution_Factor_187() });
        (*this).ObjectWidth =
            ((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_WIDTH as i32) << (factor));
        (*this).ObjectHeight =
            ((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32) << (factor));
        (*this).StripWidth =
            ((SidebarClass_StripClass_SideBarGeneralEnums_STRIP_WIDTH as i32) << (factor));
        (*this).LeftEdgeOffset = ((((*this).StripWidth) - ((*this).ObjectWidth)) >> (1));
        (*this).ButtonSpacingOffset = ((((*this).StripWidth)
            - (((SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_WIDTH as i32) << (factor))
                << (1)))
            / (3));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogoShapes_47)) =
            (unsafe { Hires_Retrieve_185(c"STRIP.SHP".as_ptr()) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ClockShapes_48)) =
            (unsafe { Hires_Retrieve_185(c"CLOCK.SHP".as_ptr()) });
        let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
        let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
        {
            let mut lp: i32 = 0;
            'loop_: while ((lp) < (3)) {
                'for_body: {
                    if ((unsafe { Get_Resolution_Factor_187() }) != 0) {
                        (unsafe {
                            sprintf_295(
                                buffer.as_mut_ptr(),
                                c"%sICNH".as_ptr(),
                                Box::new([((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut _file_294,
                                ))[(lp) as usize])
                                    .into()]),
                            )
                        });
                    } else {
                        (unsafe {
                            sprintf_295(
                                buffer.as_mut_ptr(),
                                c"%sICON".as_ptr(),
                                Box::new([((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut _file_294,
                                ))[(lp) as usize])
                                    .into()]),
                            )
                        });
                    }
                    (unsafe {
                        _makepath_172(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (buffer.as_mut_ptr()).cast_const(),
                            c".SHP".as_ptr(),
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialShapes_49))
                        [(lp) as usize] =
                        (unsafe { MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                }
                lp.postfix_inc();
            }
        }
    }
}
static mut _file_294: std::cell::LazyCell<[*mut libc::c_char; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"ION".as_ptr()).cast_mut(),
            (c"ATOM".as_ptr()).cast_mut(),
            (c"BOMB".as_ptr()).cast_mut(),
        ]
    });
impl SidebarClass_StripClass {
    pub unsafe fn Get_Special_Cameo(this: *mut Self, mut type_: i32) -> *const ::libc::c_void {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialShapes_49))
            [(type_) as usize]);
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn Init_Clear(this: *mut Self) {
        (*this).IsScrollingDown = (false as u32);
        (*this).IsScrolling = (false as u32);
        (*this).IsBuilding = (false as u32);
        (*this).Flasher = -1_i32;
        (*this).TopIndex = 0;
        (*this).Slid = 0;
        (*this).BuildableCount = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (SidebarClass_StripClass_SideBarGeneralEnums_MAX_BUILDABLES as i32))
            {
                'for_body: {
                    (*this).Buildables[(index) as usize].BuildableID = 0;
                    (*this).Buildables[(index) as usize].BuildableType = RTTIType_RTTI_NONE;
                    (*this).Buildables[(index) as usize].Factory = -1_i32;
                    (*this).Buildables[(index) as usize].BuildableViaCapture = false;
                }
                index.postfix_inc();
            }
        }
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn Init_IO(this: *mut Self, mut id: i32) {
        (*this).ID = id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_51))[((*this).ID) as usize]
            .IsSticky = (true as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_51))[((*this).ID) as usize].ID =
            (((SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_UP as i32) + (id)) as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_51))[((*this).ID) as usize].X =
            ((((*this).X) + ((*this).ButtonSpacingOffset)) + (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_51))[((*this).ID) as usize].Y =
            ((((*this).Y)
                + ((SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32)
                    * ((*this).ObjectHeight)))
                - (1));
        (unsafe {
            ShapeButtonClass::Set_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_51))
                    [((*this).ID) as usize],
                (unsafe { Hires_Retrieve_185(c"STRIPUP.SHP".as_ptr()) }),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_52))[((*this).ID) as usize]
            .IsSticky = (true as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_52))[((*this).ID) as usize].ID =
            (((SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_DOWN as i32) + (id)) as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_52))[((*this).ID) as usize].X =
            (((((*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_51))
                [((*this).ID) as usize]
                .X)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_51))
                    [((*this).ID) as usize]
                    .Width))
                + ((*this).ButtonSpacingOffset))
                - (2));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_52))[((*this).ID) as usize].Y =
            ((((*this).Y)
                + ((SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32)
                    * ((*this).ObjectHeight)))
                - (1));
        (unsafe {
            ShapeButtonClass::Set_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_52))
                    [((*this).ID) as usize],
                (unsafe { Hires_Retrieve_185(c"STRIPDN.SHP".as_ptr()) }),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
            {
                'for_body: {
                    let g: *mut SidebarClass_StripClass_SelectClass =
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SelectButton_53))
                            [((*this).ID) as usize][(index) as usize];
                    (*g).ID = (SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_SELECT as u32);
                    (*g).X = (*this).X;
                    (*g).Y = (((*this).Y) + (((*this).ObjectHeight) * (index)));
                    (*g).Width = (*this).ObjectWidth;
                    (*g).Height = (*this).ObjectHeight;
                    (unsafe {
                        SidebarClass_StripClass_SelectClass::Set_Owner(
                            &raw mut (*g),
                            &mut (*this),
                            index,
                        )
                    });
                }
                index.postfix_inc();
            }
        }
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn Init_Theater(this: *mut Self, mut theater: TheaterType) {
        let mut factor: i32 = (unsafe { Get_Resolution_Factor_187() });
        let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
        let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
        let mut cameo_ptr: *const ::libc::c_void = std::ptr::null();
        {
            let mut lp: i32 = 0;
            'loop_: while ((lp) < (3)) {
                'for_body: {
                    if ((unsafe { Get_Resolution_Factor_187() }) != 0) {
                        (unsafe {
                            sprintf_295(
                                buffer.as_mut_ptr(),
                                c"%sICNH".as_ptr(),
                                Box::new([((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut _file_296,
                                ))[(lp) as usize])
                                    .into()]),
                            )
                        });
                    } else {
                        (unsafe {
                            sprintf_295(
                                buffer.as_mut_ptr(),
                                c"%sICON".as_ptr(),
                                Box::new([((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut _file_296,
                                ))[(lp) as usize])
                                    .into()]),
                            )
                        });
                    }
                    (unsafe {
                        _makepath_172(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (buffer.as_mut_ptr()).cast_const(),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_26))
                                [(theater) as usize]
                                .Suffix,
                        )
                    });
                    cameo_ptr =
                        (unsafe { MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    if !(cameo_ptr).is_null() {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialShapes_49))
                            [(lp) as usize] = cameo_ptr;
                    }
                }
                lp.postfix_inc();
            }
        }
        {
            let mut __tmp_0: CCFileClass = <CCFileClass>::zero_init();
            (unsafe {
                let _buf: *mut ::libc::c_void =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut ClockTranslucentTable_54))
                        .as_mut_ptr() as *mut ::libc::c_void);
                let _len: i32 = (::std::mem::size_of::<[libc::c_char; 512]>() as i32);
                CCFileClass::Read(
                    &mut (*{
                        CCFileClass::construct(
                            &raw mut __tmp_0,
                            (unsafe { Fading_Table_Name_189(c"CLOCK".as_ptr(), theater) }),
                        );
                        &mut __tmp_0
                    }),
                    _buf,
                    _len,
                )
            })
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_50)) = theater;
    }
}
static mut _file_296: std::cell::LazyCell<[*mut libc::c_char; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"ION".as_ptr()).cast_mut(),
            (c"ATOM".as_ptr()).cast_mut(),
            (c"BOMB".as_ptr()).cast_mut(),
        ]
    });
impl SidebarClass_StripClass {
    pub unsafe fn Activate(this: *mut Self) {
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_51))[((*this).ID) as usize]
                .Zap()
        });
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).Add_A_Button(
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_51))
                    [((*this).ID) as usize],
            )
        });
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_52))[((*this).ID) as usize]
                .Zap()
        });
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).Add_A_Button(
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_52))
                    [((*this).ID) as usize],
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
            {
                'for_body: {
                    (unsafe {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SelectButton_53))
                            [((*this).ID) as usize][(index) as usize]
                            .Zap()
                    });
                    (unsafe {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).Add_A_Button(
                            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SelectButton_53))
                                [((*this).ID) as usize][(index) as usize],
                        )
                    });
                }
                index.postfix_inc();
            }
        }
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn Deactivate(this: *mut Self) {
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).Remove_A_Button(
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_51))
                    [((*this).ID) as usize],
            )
        });
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).Remove_A_Button(
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_52))
                    [((*this).ID) as usize],
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
            {
                'for_body: {
                    (unsafe {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).Remove_A_Button(
                            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SelectButton_53))
                                [((*this).ID) as usize][(index) as usize],
                        )
                    });
                }
                index.postfix_inc();
            }
        }
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn Add(
        this: *mut Self,
        mut type_: RTTIType,
        mut id: i32,
        mut via_capture: bool,
    ) -> bool {
        if (((*this).BuildableCount)
            <= (SidebarClass_StripClass_SideBarGeneralEnums_MAX_BUILDABLES as i32))
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).BuildableCount)) {
                    'for_body: {
                        if (((*this).Buildables[(index) as usize].BuildableType as i32)
                            == (type_ as i32))
                            && (((*this).Buildables[(index) as usize].BuildableID) == (id))
                        {
                            return (false);
                        }
                    }
                    index.postfix_inc();
                }
            }
            if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_12)))
                && ((type_ as i32) != (RTTIType_RTTI_SPECIAL as i32))
            {
                (unsafe { Speak_159(VoxType_VOX_NEW_CONSTRUCT) });
            }
            (*this).Buildables[((*this).BuildableCount) as usize].BuildableType = type_;
            (*this).Buildables[((*this).BuildableCount) as usize].BuildableID = id;
            (*this).Buildables[((*this).BuildableCount) as usize].BuildableViaCapture = via_capture;
            (*this).BuildableCount.postfix_inc();
            (*this).IsToRedraw = (true as u32);
            return (true);
        }
        return (false);
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn Scroll(this: *mut Self, mut up: bool) -> bool {
        if up {
            (*this).Scroller.postfix_dec();
        } else {
            (*this).Scroller.postfix_inc();
        }
        return (true);
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRedraw = (true as u32);
        (unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).Flag_To_Redraw(false) });
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn AI(this: *mut Self, input: *mut KeyNumType, mut _a1: i32, mut _a2: i32) -> bool {
        let mut redraw: bool = false;
        if (((*input) as u32)
            == (((*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_51))
                [((*this).ID) as usize]
                .ID)
                | (KeyNumType_KN_BUTTON as u32)))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_51))[((*this).ID) as usize]
                .IsPressed = (false as u32);
            (unsafe { SidebarClass_StripClass::Scroll(this, true) });
        }
        if (((*input) as u32)
            == (((*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_52))
                [((*this).ID) as usize]
                .ID)
                | (KeyNumType_KN_BUTTON as u32)))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_52))
                [((*this).ID) as usize]
                .IsPressed = (false as u32);
            (unsafe { SidebarClass_StripClass::Scroll(this, false) });
        }
        if (!((*this).IsScrolling != 0)) && ((*this).Scroller != 0) {
            if (((*this).BuildableCount)
                <= (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
            {
                (*this).Scroller = 0;
            } else {
                if (((*this).Scroller) < (0)) {
                    if !((*this).TopIndex != 0) {
                        (*this).Scroller = 0;
                    } else {
                        (*this).Scroller.postfix_inc();
                        (*this).IsScrollingDown = (false as u32);
                        (*this).IsScrolling = (true as u32);
                        (*this).TopIndex.postfix_dec();
                        (*this).Slid = 0;
                    }
                } else {
                    if ((((*this).TopIndex)
                        + (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
                        >= ((*this).BuildableCount))
                    {
                        (*this).Scroller = 0;
                    } else {
                        (*this).Scroller.postfix_dec();
                        (*this).Slid = (*this).ObjectHeight;
                        (*this).IsScrollingDown = (true as u32);
                        (*this).IsScrolling = (true as u32);
                    }
                }
            }
        }
        if ((*this).IsScrolling != 0) {
            if ((*this).IsScrollingDown != 0) {
                (*this).Slid -= (SidebarClass_StripClass_SideBarGeneralEnums_SCROLL_RATE as i32);
                if (((*this).Slid) <= (0)) {
                    (*this).IsScrolling = (false as u32);
                    (*this).Slid = 0;
                    (*this).TopIndex.postfix_inc();
                }
            } else {
                (*this).Slid += (SidebarClass_StripClass_SideBarGeneralEnums_SCROLL_RATE as i32);
                if (((*this).Slid) >= ((*this).ObjectHeight)) {
                    (*this).IsScrolling = (false as u32);
                    (*this).Slid = 0;
                }
            }
            redraw = true;
        }
        if (((*this).Flasher) != (-1_i32)) {
            if (unsafe { StageClass::Graphic_Logic(this) }) {
                redraw = true;
                if ((unsafe { StageClass::Fetch_Stage(this) }) >= (7)) {
                    (unsafe { StageClass::Set_Rate(this, 0) });
                    (unsafe { StageClass::Set_Stage(this, 0) });
                    (*this).Flasher = -1_i32;
                }
            }
        }
        if ((*this).IsBuilding != 0) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*this).BuildableCount)) {
                    'for_body: {
                        let mut factoryid: i32 = (*this).Buildables[(index) as usize].Factory;
                        if ((factoryid) != (-1_i32)) {
                            let mut factory: *mut FactoryClass = (unsafe {
                                FactoryListClass::Raw_Ptr(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Factories_34,
                                    )),
                                    factoryid,
                                )
                            });
                            if (!(factory).is_null())
                                && ((unsafe {
                                    FactoryClass::Has_Changed(&raw const (*(factory).cast_const()))
                                }) || (unsafe {
                                    FactoryClass::Is_Blocked(&raw const (*(factory).cast_const()))
                                }))
                            {
                                redraw = true;
                                if (unsafe {
                                    FactoryClass::Has_Completed(
                                        &raw const (*(factory).cast_const()),
                                    )
                                }) {
                                    let mut pending: *mut TechnoClass =
                                        (unsafe { FactoryClass::Get_Object(&raw mut (*factory)) });
                                    if !(pending).is_null() {
                                        switch!(match ((unsafe {
                                            TechnoClass::What_Am_I(
                                                &raw const (*(pending).cast_const()),
                                            )
                                        })
                                            as i32)
                                        {
                                            __v if __v == (RTTIType_RTTI_UNIT as i32)
                                                || __v == (RTTIType_RTTI_AIRCRAFT as i32) =>
                                            {
                                                (unsafe {
                                                    let mut _ev: EventClass =
                                                        <EventClass>::zero_init();
                                                    EventClass::construct_1(
                                                        &raw mut _ev,
                                                        (EventClass_EventEnum_PLACE as i32),
                                                        ((unsafe {
                                                            TechnoClass::What_Am_I(
                                                                &raw const (*(pending)
                                                                    .cast_const()),
                                                            )
                                                        })
                                                            as i32),
                                                        -1_i32,
                                                    );
                                                    EventListClass::Add(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut OutList_36,
                                                        )),
                                                        &mut _ev,
                                                    )
                                                });
                                            }
                                            __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                                                if !(unsafe {
                                                    FactoryClass::Is_Blocked(
                                                        &raw const (*(factory).cast_const()),
                                                    )
                                                }) {
                                                    (unsafe {
                                                        Speak_159(VoxType_VOX_CONSTRUCTION)
                                                    });
                                                }
                                                break;
                                            }
                                            __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                                                (unsafe {
                                                    let mut _ev: EventClass =
                                                        <EventClass>::zero_init();
                                                    EventClass::construct_1(
                                                        &raw mut _ev,
                                                        (EventClass_EventEnum_PLACE as i32),
                                                        ((unsafe {
                                                            TechnoClass::What_Am_I(
                                                                &raw const (*(pending)
                                                                    .cast_const()),
                                                            )
                                                        })
                                                            as i32),
                                                        -1_i32,
                                                    );
                                                    EventListClass::Add(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut OutList_36,
                                                        )),
                                                        &mut _ev,
                                                    )
                                                });
                                                if !(unsafe {
                                                    FactoryClass::Is_Blocked(
                                                        &raw const (*(factory).cast_const()),
                                                    )
                                                }) {
                                                    (unsafe { Speak_159(VoxType_VOX_UNIT_READY) });
                                                }
                                                break;
                                            }
                                            _ => {}
                                        });
                                    }
                                }
                            }
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        if redraw {
            (unsafe { SidebarClass_StripClass::Flag_To_Redraw(this) });
        }
        return (redraw);
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn Draw_It(this: *mut Self, mut complete: bool) {
        if ((*this).IsToRedraw != 0) || (complete) {
            (*this).IsToRedraw = (false as u32);
            if (((*this).BuildableCount)
                < (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
            {
                (unsafe {
                    let _shapenum: i32 = (*this).ID;
                    let _x: i32 = (((*this).X) + (3));
                    let _y: i32 = (((*this).Y) - (1));
                    CC_Draw_Shape_184(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogoShapes_47)),
                        _shapenum,
                        _x,
                        _y,
                        WindowNumberType_WINDOW_MAIN,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_WIN_REL_7))
                            | (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_NORMAL_6))),
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    )
                });
            }
            (unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_51))[((*this).ID) as usize]
                    .Draw_Me((true as i32))
            });
            (unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_52))
                    [((*this).ID) as usize]
                    .Draw_Me((true as i32))
            });
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < ((SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32)
                        + (if ((*this).IsScrolling != 0) { 1 } else { 0 })))
                {
                    'for_body: {
                        let mut production: bool = false;
                        let mut completed: bool = false;
                        let mut stage: i32 = 0_i32;
                        let mut darken: bool = false;
                        let mut shapefile: *const ::libc::c_void = std::ptr::null();
                        let mut shapenum: i32 = 0;
                        let mut remapper: *const ::libc::c_void = std::ptr::null();
                        let mut factory: *mut FactoryClass = std::ptr::null_mut();
                        let mut index: i32 = ((i) + ((*this).TopIndex));
                        let mut x: i32 = (*this).X;
                        let mut y: i32 = (((*this).Y) + ((i) * ((*this).ObjectHeight)));
                        y.postfix_dec();
                        if ((*this).IsScrolling != 0) {
                            y -= (((*this).ObjectHeight) - ((*this).Slid));
                        }
                        if ((index) < ((*this).BuildableCount)) {
                            let mut obj: *const ObjectTypeClass = std::ptr::null();
                            let mut spc: i32 = 0;
                            if (((*this).Buildables[(index) as usize].BuildableType as i32)
                                != (RTTIType_RTTI_SPECIAL as i32))
                            {
                                obj = (unsafe {
                                    let _type_: RTTIType =
                                        (*this).Buildables[(index) as usize].BuildableType;
                                    let _id: i32 = (*this).Buildables[(index) as usize].BuildableID;
                                    Fetch_Techno_Type_176(_type_, _id)
                                });
                                if !(obj).is_null() {
                                    let mut isbusy: bool = false;
                                    'switch: {
                                        match {
                                            ((*this).Buildables[(index) as usize].BuildableType
                                                as i32)
                                        } {
                                            __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                                                isbusy = (((*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_19,
                                                )))
                                                .InfantryFactory)
                                                    != (-1_i32));
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                                                isbusy = (((*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_19,
                                                )))
                                                .BuildingFactory)
                                                    != (-1_i32));
                                                if !((*(unsafe {
                                                    BuildingTypeClass::As_Reference(
                                                        ((*this).Buildables[(index) as usize]
                                                            .BuildableID
                                                            as i32),
                                                    )
                                                }))
                                                .IsWall)
                                                {
                                                    remapper = ( ( unsafe { HouseClass :: Remap_Table ( &raw mut ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_19)) ) , false , ( false as i32 ) , ) } ) ) .cast_const() ;
                                                }
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                                                isbusy = (((*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_19,
                                                )))
                                                .UnitFactory)
                                                    != (-1_i32));
                                                'switch: {
                                                    match { ( * this ) . Buildables [ ( index ) as usize ] . BuildableID  } { __v if __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut UNIT_MCV_3)) || __v == (*std::cell::LazyCell::force_mut(&mut *&raw mut UNIT_HARVESTER_2))  => { remapper = ( ( unsafe { HouseClass :: Remap_Table ( &raw mut ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_19)) ) , false , ( false as i32 ) , ) } ) ) .cast_const() ;
break 'switch ;
}, _ => { remapper = ( ( unsafe { HouseClass :: Remap_Table ( &raw mut ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_19)) ) , false , ( true as i32 ) , ) } ) ) .cast_const() ;
break 'switch ;
}, }
                                                };
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                                                isbusy = (((*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_19,
                                                )))
                                                .AircraftFactory)
                                                    != (-1_i32));
                                                remapper = ( ( unsafe { HouseClass :: Remap_Table ( &raw mut ( * (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_19)) ) , false , ( true as i32 ) , ) } ) ) .cast_const() ;
                                                break 'switch;
                                            }
                                            _ => {}
                                        }
                                    };
                                    shapefile = (unsafe {
                                        ObjectTypeClass::Get_Cameo_Data(&raw const (*obj))
                                    });
                                    shapenum = 0;
                                    if (((*this).Buildables[(index) as usize].Factory) != (-1_i32))
                                    {
                                        factory = (unsafe {
                                            FactoryListClass::Raw_Ptr(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Factories_34,
                                                )),
                                                (*this).Buildables[(index) as usize].Factory,
                                            )
                                        });
                                        production = true;
                                        completed = (unsafe {
                                            FactoryClass::Has_Completed(
                                                &raw const (*(factory).cast_const()),
                                            )
                                        });
                                        stage = (unsafe {
                                            FactoryClass::Completion(
                                                &raw const (*(factory).cast_const()),
                                            )
                                        });
                                        darken = false;
                                    } else {
                                        production = false;
                                        darken = isbusy;
                                    }
                                }
                            } else {
                                spc = (*this).Buildables[(index) as usize].BuildableID;
                                shapefile = (unsafe {
                                    SidebarClass_StripClass::Get_Special_Cameo(this, ((spc) - (1)))
                                });
                                shapenum = 0;
                                'switch: {
                                    match { spc } {
                                        __v if __v == (SpecialWeaponType_SPC_ION_CANNON as i32) => {
                                            production = true;
                                            completed = (unsafe {
                                                SuperWeaponStubClass::Is_Ready(
                                                    &raw const (*(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_19,
                                                    )))
                                                    .IonCannon,
                                                )
                                            });
                                            stage = (unsafe {
                                                SuperWeaponStubClass::Anim_Stage(
                                                    &raw const (*(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_19,
                                                    )))
                                                    .IonCannon,
                                                )
                                            });
                                            darken = false;
                                            break 'switch;
                                        }
                                        __v if __v == (SpecialWeaponType_SPC_AIR_STRIKE as i32) => {
                                            production = true;
                                            completed = (unsafe {
                                                SuperWeaponStubClass::Is_Ready(
                                                    &raw const (*(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_19,
                                                    )))
                                                    .AirStrike,
                                                )
                                            });
                                            stage = (unsafe {
                                                SuperWeaponStubClass::Anim_Stage(
                                                    &raw const (*(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_19,
                                                    )))
                                                    .AirStrike,
                                                )
                                            });
                                            darken = false;
                                            break 'switch;
                                        }
                                        __v if __v
                                            == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32) =>
                                        {
                                            production = true;
                                            completed = (unsafe {
                                                SuperWeaponStubClass::Is_Ready(
                                                    &raw const (*(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_19,
                                                    )))
                                                    .NukeStrike,
                                                )
                                            });
                                            stage = (unsafe {
                                                SuperWeaponStubClass::Anim_Stage(
                                                    &raw const (*(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_19,
                                                    )))
                                                    .NukeStrike,
                                                )
                                            });
                                            darken = false;
                                            break 'switch;
                                        }
                                        _ => {}
                                    }
                                };
                            }
                            if (!(obj).is_null()) || (spc != 0) {
                                if (((*this).Flasher) == (index))
                                    && (((unsafe { StageClass::Fetch_Stage(this) }) & (1)) != 0)
                                {
                                    remapper =
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                                            .FadingLight;
                                }
                            } else {
                                shapefile =
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogoShapes_47));
                                shapenum =
                                    (SidebarClass_StripClass_SideBarStipShapeEnums_SB_BLANK as i32);
                            }
                        } else {
                            shapefile =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut LogoShapes_47));
                            shapenum =
                                (SidebarClass_StripClass_SideBarStipShapeEnums_SB_BLANK as i32);
                            production = false;
                        }
                        remapper = std::ptr::null();
                        if ((shapenum)
                            != (SidebarClass_StripClass_SideBarStipShapeEnums_SB_BLANK as i32))
                            || ((shapefile)
                                != (*std::cell::LazyCell::force_mut(&mut *&raw mut LogoShapes_47)))
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_25)) =
                                true;
                            (unsafe {
                                let _x: i32 = (((x)
                                    - (((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut WindowList_15,
                                    ))
                                        [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                        [(WindowIndexType_WINDOWX) as usize])
                                        * (8)))
                                    + ((*this).LeftEdgeOffset));
                                let _y: i32 = ((y)
                                    - ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut WindowList_15,
                                    ))
                                        [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                        [(WindowIndexType_WINDOWY) as usize]));
                                let _flags: i32 = (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SHAPE_NORMAL_6,
                                )) | (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SHAPE_WIN_REL_7,
                                ))) | (if !(remapper).is_null() {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_FADING_9))
                                } else {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_NORMAL_6))
                                }));
                                let _fadingdata: *const ::libc::c_void = remapper;
                                CC_Draw_Shape_184(
                                    shapefile,
                                    shapenum,
                                    _x,
                                    _y,
                                    WindowNumberType_WINDOW_SIDEBAR,
                                    _flags,
                                    _fadingdata,
                                    std::ptr::null(),
                                    0,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_25)) =
                                false;
                            if darken {
                                (unsafe {
                                    let _x: i32 = (((x)
                                        - (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut WindowList_15,
                                        ))
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWX) as usize])
                                            * (8)))
                                        + ((*this).LeftEdgeOffset));
                                    let _y: i32 = ((y)
                                        - ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut WindowList_15,
                                        ))
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWY) as usize]));
                                    CC_Draw_Shape_184(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ClockShapes_48,
                                        )),
                                        0,
                                        _x,
                                        _y,
                                        WindowNumberType_WINDOW_SIDEBAR,
                                        (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SHAPE_NORMAL_6,
                                        )) | (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SHAPE_WIN_REL_7,
                                        ))) | (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SHAPE_GHOST_10,
                                        ))),
                                        std::ptr::null(),
                                        ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ClockTranslucentTable_54,
                                        ))
                                        .as_mut_ptr()
                                            as *const ::libc::c_void),
                                        0,
                                    )
                                });
                            }
                        }
                        if production {
                            if completed {
                                (unsafe {
                                    let _shapefile: *const ::libc::c_void =
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PipShapes_35,
                                        ));
                                    let _x: i32 = ((((x)
                                        - (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut WindowList_15,
                                        ))
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWX) as usize])
                                            * (8)))
                                        + ((*this).LeftEdgeOffset))
                                        + (((*this).ObjectWidth) >> (1)));
                                    let _y: i32 = (((((y)
                                        - ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut WindowList_15,
                                        ))
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWY) as usize]))
                                        + ((*this).ObjectHeight))
                                        - (unsafe {
                                            Get_Build_Frame_Height_188(
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PipShapes_35,
                                                )),
                                            )
                                        }))
                                        - (8));
                                    CC_Draw_Shape_184(
                                        _shapefile,
                                        (PipEnum_PIP_READY as i32),
                                        _x,
                                        _y,
                                        WindowNumberType_WINDOW_SIDEBAR,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SHAPE_CENTER_8,
                                        )),
                                        std::ptr::null(),
                                        std::ptr::null(),
                                        0,
                                    )
                                });
                            } else {
                                (unsafe {
                                    let _x: i32 = (((x)
                                        - (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut WindowList_15,
                                        ))
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWX) as usize])
                                            * (8)))
                                        + ((*this).LeftEdgeOffset));
                                    let _y: i32 = ((y)
                                        - ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut WindowList_15,
                                        ))
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWY) as usize]));
                                    CC_Draw_Shape_184(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ClockShapes_48,
                                        )),
                                        ((stage) + (1)),
                                        _x,
                                        _y,
                                        WindowNumberType_WINDOW_SIDEBAR,
                                        (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SHAPE_NORMAL_6,
                                        )) | (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SHAPE_WIN_REL_7,
                                        ))) | (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SHAPE_GHOST_10,
                                        ))),
                                        std::ptr::null(),
                                        ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ClockTranslucentTable_54,
                                        ))
                                        .as_mut_ptr()
                                            as *const ::libc::c_void),
                                        0,
                                    )
                                });
                                if (!(factory).is_null())
                                    && (!(unsafe {
                                        FactoryClass::Is_Building(
                                            &raw const (*(factory).cast_const()),
                                        )
                                    }))
                                {
                                    (unsafe {
                                        let _shapefile: *const ::libc::c_void =
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PipShapes_35,
                                            ));
                                        let _x: i32 = ((((x)
                                            - (((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut WindowList_15,
                                            ))
                                                [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                                [(WindowIndexType_WINDOWX) as usize])
                                                * (8)))
                                            + ((*this).LeftEdgeOffset))
                                            + (((*this).ObjectWidth) >> (1)));
                                        let _y: i32 = (((((y)
                                            - ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut WindowList_15,
                                            ))
                                                [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                                [(WindowIndexType_WINDOWY) as usize]))
                                            + ((*this).ObjectHeight))
                                            - (unsafe {
                                                Get_Build_Frame_Height_188(
                                                    (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PipShapes_35,
                                                    )),
                                                )
                                            }))
                                            - (8));
                                        CC_Draw_Shape_184(
                                            _shapefile,
                                            (PipEnum_PIP_HOLDING as i32),
                                            _x,
                                            _y,
                                            WindowNumberType_WINDOW_SIDEBAR,
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut SHAPE_CENTER_8,
                                            )),
                                            std::ptr::null(),
                                            std::ptr::null(),
                                            0,
                                        )
                                    });
                                }
                            }
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn Recalc(this: *mut Self) -> bool {
        let mut ok: i32 = 0_i32;
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_11))
            || (!((*this).BuildableCount != 0))
        {
            return (false);
        }
        let mut redraw: bool = false;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).BuildableCount)) {
                'for_body: {
                    let mut tech: *const TechnoTypeClass = (unsafe {
                        let _type_: RTTIType = (*this).Buildables[(index) as usize].BuildableType;
                        let _id: i32 = (*this).Buildables[(index) as usize].BuildableID;
                        Fetch_Techno_Type_176(_type_, _id)
                    });
                    if !(tech).is_null() {
                        ok = ((!((unsafe {
                            TechnoTypeClass::Who_Can_Build_Me(
                                &raw const (*tech),
                                true,
                                false,
                                (*(*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_19,
                                )))
                                .Class)
                                    .House,
                            )
                        })
                        .is_null())) as i32);
                    } else {
                        'switch: {
                            match { (*this).Buildables[(index) as usize].BuildableID } {
                                __v if __v == (SpecialWeaponType_SPC_ION_CANNON as i32) => {
                                    ok = ((unsafe {
                                        SuperWeaponStubClass::Is_Present(
                                            &raw const (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_19,
                                            )))
                                            .IonCannon,
                                        )
                                    }) as i32);
                                    break 'switch;
                                }
                                __v if __v == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32) => {
                                    ok = ((unsafe {
                                        SuperWeaponStubClass::Is_Present(
                                            &raw const (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_19,
                                            )))
                                            .NukeStrike,
                                        )
                                    }) as i32);
                                    break 'switch;
                                }
                                __v if __v == (SpecialWeaponType_SPC_AIR_STRIKE as i32) => {
                                    ok = ((unsafe {
                                        SuperWeaponStubClass::Is_Present(
                                            &raw const (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_19,
                                            )))
                                            .AirStrike,
                                        )
                                    }) as i32);
                                    break 'switch;
                                }
                                _ => {
                                    ok = (false as i32);
                                    break 'switch;
                                }
                            }
                        };
                    }
                    if !(ok != 0) {
                        if (((*this).BuildableCount) > (1))
                            && ((index) < (((*this).BuildableCount) - (1)))
                        {
                            {
                                let mut __tmp_1 = {
                                    ((&mut (*this).Buildables[(index) as usize]
                                        as *mut SidebarClass_StripClass_BuildType)
                                        as *mut ::libc::c_void)
                                };
                                let mut __tmp_2 = {
                                    ((&mut (*this).Buildables[((index) + (1)) as usize]
                                        as *mut SidebarClass_StripClass_BuildType)
                                        as *const ::libc::c_void)
                                };
                                let mut __tmp_3 = {
                                    (::std::mem::size_of::<SidebarClass_StripClass_BuildType>()
                                        as usize)
                                        .wrapping_mul(
                                            (((((*this).BuildableCount) - (index)) - (1)) as usize),
                                        )
                                };
                                if __tmp_3 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_2, __tmp_1, __tmp_3)
                                }
                                __tmp_1
                            };
                        }
                        (*this).TopIndex = 0;
                        (*this).IsToRedraw = (true as u32);
                        redraw = true;
                        (*this).BuildableCount.postfix_dec();
                        index.postfix_dec();
                    }
                }
                index.postfix_inc();
            }
        }
        return (redraw);
    }
}
impl SidebarClass_StripClass_SelectClass {
    pub unsafe fn Set_Owner(this: *mut Self, strip: *mut SidebarClass_StripClass, mut index: i32) {
        let mut factor: i32 = (unsafe { Get_Resolution_Factor_187() });
        (*this).Strip = (strip);
        (*this).Index = index;
        (*this).X = (*strip).X;
        (*this).Y = (((*strip).Y)
            + ((index)
                * ((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32)
                    << (factor))));
    }
}
impl SidebarClass_SBGadgetClass {
    unsafe fn Action(&mut self, _a0: u32, _a1: *mut KeyNumType) -> i32 {
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                .Help_Text_14(0, -1_i32, -1_i32, 0, false)
        });
        (unsafe {
            DisplayStubClass::Override_Mouse_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)),
                MouseType_MOUSE_NORMAL,
                false,
            )
        });
        return ((true) as i32);
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn Factory_Link(
        this: *mut Self,
        mut factory: i32,
        mut type_: RTTIType,
        mut id: i32,
    ) -> bool {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).BuildableCount)) {
                'for_body: {
                    if (((*this).Buildables[(index) as usize].BuildableType as i32)
                        == (type_ as i32))
                        && (((*this).Buildables[(index) as usize].BuildableID) == (id))
                    {
                        (*this).Buildables[(index) as usize].Factory = factory;
                        (*this).IsBuilding = (true as u32);
                        (unsafe { SidebarClass_StripClass::Flag_To_Redraw(this) });
                        return (true);
                    }
                }
                index.postfix_inc();
            }
        }
        return (false);
    }
}
impl SidebarClass {
    pub unsafe fn Abandon_Production(
        this: *mut Self,
        mut type_: RTTIType,
        mut factory: i32,
    ) -> bool {
        return (unsafe {
            SidebarClass_StripClass::Abandon_Production(
                &raw mut (*this).Column
                    [(unsafe { SidebarClass::Which_Column(this, type_) }) as usize],
                factory,
            )
        });
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn Abandon_Production(this: *mut Self, mut factory: i32) -> bool {
        let mut noprod: bool = true;
        let mut abandon: bool = false;
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).BuildableCount)) {
                'for_body: {
                    if (((*this).Buildables[(index) as usize].Factory) == (factory)) {
                        (unsafe {
                            FactoryClass::Abandon(
                                &raw mut (*(unsafe {
                                    FactoryListClass::Raw_Ptr(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Factories_34,
                                        )),
                                        factory,
                                    )
                                })),
                            )
                        });
                        (*this).Buildables[(index) as usize].Factory = -1_i32;
                        abandon = true;
                    } else {
                        if (((*this).Buildables[(index) as usize].Factory) != (-1_i32)) {
                            noprod = false;
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if abandon {
            (unsafe { SidebarClass_StripClass::Flag_To_Redraw(this) });
        }
        if noprod {
            (*this).IsBuilding = (false as u32);
        }
        return (abandon);
    }
}
impl DefaultConstructibleUnsafe for SidebarClass_StripClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("SidebarClass_StripClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for SidebarClass_StripClass_SelectClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("SidebarClass_StripClass_SelectClass::default_constructor is never defined")
    }
}
unsafe impl ControlClass for SidebarClass_StripClass_SelectClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        let index: i32 = (((*self.Strip).TopIndex) + (self.Index));
        let otype: RTTIType = (*self.Strip).Buildables[(index) as usize].BuildableType;
        let oid: i32 = (*self.Strip).Buildables[(index) as usize].BuildableID;
        let fnumber: i32 = (*self.Strip).Buildables[(index) as usize].Factory;
        let factory: *mut FactoryClass = std::ptr::null_mut();
        let choice: *const ObjectTypeClass = std::ptr::null();
        let spc: i32 = 0;
        let genfactory: i32 = -1_i32;
        'switch: {
            match { (otype as i32) } {
                __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                    genfactory = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_19)))
                        .InfantryFactory;
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                    genfactory = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_19)))
                        .UnitFactory;
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                    genfactory = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_19)))
                        .AircraftFactory;
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                    genfactory = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_19)))
                        .BuildingFactory;
                    break 'switch;
                }
                _ => {
                    genfactory = -1_i32;
                    break 'switch;
                }
            }
        };
        (unsafe {
            DisplayStubClass::Override_Mouse_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)),
                MouseType_MOUSE_NORMAL,
                false,
            )
        });
        if ((index) < ((*self.Strip).BuildableCount)) {
            if ((otype as i32) != (RTTIType_RTTI_SPECIAL as i32)) {
                choice = (unsafe { Fetch_Techno_Type_176(otype, oid) });
            } else {
                spc = oid;
            }
            if ((fnumber) != (-1_i32)) {
                factory = (unsafe {
                    FactoryListClass::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_34)),
                        fnumber,
                    )
                });
            }
        } else {
            (unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                    .Help_Text_14(0, -1_i32, -1_i32, 0, false)
            });
        }
        if (spc != 0) {
            if (((flags) & (GadgetClass_FlagEnum_LEFTUP as u32)) != 0) {
                'switch: {
                    match { spc } {
                        __v if __v == (SpecialWeaponType_SPC_ION_CANNON as i32) => {
                            (unsafe {
                                let _x: i32 = self.X;
                                let _y: i32 = self.Y;
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                                    .Help_Text_14(231, _x, _y, 3, true)
                            });
                            break 'switch;
                        }
                        __v if __v == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32) => {
                            (unsafe {
                                let _x: i32 = self.X;
                                let _y: i32 = self.Y;
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                                    .Help_Text_14(232, _x, _y, 3, true)
                            });
                            break 'switch;
                        }
                        __v if __v == (SpecialWeaponType_SPC_AIR_STRIKE as i32) => {
                            (unsafe {
                                let _x: i32 = self.X;
                                let _y: i32 = self.Y;
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                                    .Help_Text_14(233, _x, _y, 3, true)
                            });
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                flags &= (!(GadgetClass_FlagEnum_LEFTUP as i32) as u32);
            }
            if (((flags) & (GadgetClass_FlagEnum_RIGHTPRESS as u32)) != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).IsTargettingMode =
                    (false as i32);
            }
            if (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
                'switch: {
                    match { spc } {
                        __v if __v == (SpecialWeaponType_SPC_ION_CANNON as i32) => {
                            if (unsafe {
                                SuperWeaponStubClass::Is_Ready(
                                    &raw const (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_19,
                                    )))
                                    .IonCannon,
                                )
                            }) {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                                    .IsTargettingMode = spc;
                                (unsafe { Unselect_All_162() });
                                (unsafe { Speak_159(VoxType_VOX_SELECT_TARGET) });
                            } else {
                                (unsafe {
                                    SuperWeaponStubClass::Impatient_Click(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_19,
                                        )))
                                        .IonCannon,
                                    )
                                });
                            }
                            break 'switch;
                        }
                        __v if __v == (SpecialWeaponType_SPC_AIR_STRIKE as i32) => {
                            if (unsafe {
                                SuperWeaponStubClass::Is_Ready(
                                    &raw const (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_19,
                                    )))
                                    .AirStrike,
                                )
                            }) {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                                    .IsTargettingMode = spc;
                                (unsafe { Unselect_All_162() });
                                (unsafe { Speak_159(VoxType_VOX_SELECT_TARGET) });
                            } else {
                                (unsafe {
                                    SuperWeaponStubClass::Impatient_Click(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_19,
                                        )))
                                        .AirStrike,
                                    )
                                });
                            }
                            break 'switch;
                        }
                        __v if __v == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32) => {
                            if (unsafe {
                                SuperWeaponStubClass::Is_Ready(
                                    &raw const (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_19,
                                    )))
                                    .NukeStrike,
                                )
                            }) {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                                    .IsTargettingMode = spc;
                                (unsafe { Unselect_All_162() });
                                (unsafe { Speak_159(VoxType_VOX_SELECT_TARGET) });
                            } else {
                                (unsafe {
                                    SuperWeaponStubClass::Impatient_Click(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_19,
                                        )))
                                        .NukeStrike,
                                    )
                                });
                            }
                            break 'switch;
                        }
                        _ => {}
                    }
                };
            }
        } else {
            if !(choice).is_null() {
                if (((flags) & (GadgetClass_FlagEnum_LEFTUP as u32)) != 0) {
                    (unsafe {
                        let _text: *const libc::c_char =
                            (unsafe { ObjectTypeClass::Full_Name(&raw const (*choice)) });
                        let _x: i32 = self.X;
                        let _y: i32 = self.Y;
                        let _cost: i32 =
                            ((unsafe { ObjectTypeClass::Cost_Of(&raw const (*choice)) })
                                * ((*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_19,
                                )))
                                .CostBias));
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                            .Help_Text_16(_text, _x, _y, 3, true, _cost)
                    });
                    flags &= (!(GadgetClass_FlagEnum_LEFTUP as i32) as u32);
                }
                if (((flags) & (GadgetClass_FlagEnum_RIGHTPRESS as u32)) != 0) {
                    if !(factory).is_null() {
                        if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                            .PendingObjectPtr)
                            .is_null())
                            && (unsafe {
                                TechnoClass::Is_Techno(
                                    &raw const (*((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_55,
                                    ))
                                    .PendingObjectPtr)
                                        .cast_const()),
                                )
                            })
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                                .PendingObjectPtr = std::ptr::null_mut();
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                                .PendingObject = 0;
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).PendingHouse =
                                HousesType_HOUSE_NONE;
                            (unsafe {
                                DisplayStubClass::Set_Cursor_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_55,
                                    )),
                                    0,
                                )
                            });
                        }
                        if !(unsafe {
                            FactoryClass::Is_Building(&raw const (*(factory).cast_const()))
                        }) {
                            (unsafe { Speak_159(VoxType_VOX_CANCELED) });
                            (unsafe {
                                let mut _ev: EventClass = <EventClass>::zero_init();
                                EventClass::construct_1(
                                    &raw mut _ev,
                                    (EventClass_EventEnum_ABANDON as i32),
                                    (otype as i32),
                                    oid,
                                );
                                EventListClass::Add(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_36,
                                    )),
                                    &mut _ev,
                                )
                            });
                        } else {
                            (unsafe { Speak_159(VoxType_VOX_SUSPENDED) });
                            (unsafe {
                                let mut _ev: EventClass = <EventClass>::zero_init();
                                EventClass::construct_1(
                                    &raw mut _ev,
                                    (EventClass_EventEnum_SUSPEND as i32),
                                    (otype as i32),
                                    oid,
                                );
                                EventListClass::Add(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_36,
                                    )),
                                    &mut _ev,
                                )
                            });
                        }
                    }
                }
                if (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
                    if ((fnumber) == (-1_i32)) && ((genfactory) != (-1_i32)) {
                        (unsafe { Speak_159(VoxType_VOX_NO_FACTORY) });
                        (unsafe { self.Action(flags, key) });
                        return ((true) as i32);
                    }
                    if !(factory).is_null() {
                        if (unsafe {
                            FactoryClass::Is_Building(&raw const (*(factory).cast_const()))
                        }) {
                            (unsafe { Speak_159(VoxType_VOX_NO_FACTORY) });
                        } else {
                            if (unsafe {
                                FactoryClass::Has_Completed(&raw const (*(factory).cast_const()))
                            }) {
                                let pending: *mut TechnoClass =
                                    (unsafe { FactoryClass::Get_Object(&raw mut (*factory)) });
                                if (!(!(pending).is_null()))
                                    && (unsafe {
                                        FactoryClass::Get_Special_Item(
                                            &raw const (*(factory).cast_const()),
                                        )
                                    })
                                {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55))
                                        .IsTargettingMode = (true as i32);
                                } else {
                                    let builder: *mut BuildingClass = (unsafe {
                                        TechnoClass::Who_Can_Build_Me(
                                            &raw mut (*pending),
                                            false,
                                            false,
                                        )
                                    });
                                    if !(!(builder).is_null()) {
                                        (unsafe {
                                            let mut _ev: EventClass = <EventClass>::zero_init();
                                            EventClass::construct_1(
                                                &raw mut _ev,
                                                (EventClass_EventEnum_ABANDON as i32),
                                                (otype as i32),
                                                oid,
                                            );
                                            EventListClass::Add(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut OutList_36,
                                                )),
                                                &mut _ev,
                                            )
                                        });
                                        (unsafe { Speak_159(VoxType_VOX_NO_FACTORY) });
                                    } else {
                                        if (((unsafe {
                                            TechnoClass::What_Am_I(
                                                &raw const (*(pending).cast_const()),
                                            )
                                        }) as i32)
                                            == (RTTIType_RTTI_BUILDING as i32))
                                        {
                                            (unsafe {
                                                HouseClass::Manual_Place(
                                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut PlayerPtr_19,
                                                    ))),
                                                    builder,
                                                    (pending as *mut BuildingClass),
                                                )
                                            });
                                        } else {
                                            (unsafe {
                                                let mut _ev: EventClass = <EventClass>::zero_init();
                                                EventClass::construct_1(
                                                    &raw mut _ev,
                                                    (EventClass_EventEnum_PLACE as i32),
                                                    (otype as i32),
                                                    -1_i32,
                                                );
                                                EventListClass::Add(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut OutList_36,
                                                    )),
                                                    &mut _ev,
                                                )
                                            });
                                        }
                                    }
                                }
                            } else {
                                (unsafe { Speak_159(VoxType_VOX_BUILDING) });
                                (unsafe {
                                    let mut _ev: EventClass = <EventClass>::zero_init();
                                    EventClass::construct_1(
                                        &raw mut _ev,
                                        (EventClass_EventEnum_PRODUCE as i32),
                                        ((*self.Strip).Buildables[(index) as usize].BuildableType
                                            as i32),
                                        (*self.Strip).Buildables[(index) as usize].BuildableID,
                                    );
                                    EventListClass::Add(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut OutList_36,
                                        )),
                                        &mut _ev,
                                    )
                                });
                            }
                        }
                    } else {
                        (unsafe { Speak_159(VoxType_VOX_BUILDING) });
                        (unsafe {
                            let mut _ev: EventClass = <EventClass>::zero_init();
                            EventClass::construct_1(
                                &raw mut _ev,
                                (EventClass_EventEnum_PRODUCE as i32),
                                ((*self.Strip).Buildables[(index) as usize].BuildableType as i32),
                                (*self.Strip).Buildables[(index) as usize].BuildableID,
                            );
                            EventListClass::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut OutList_36,
                                )),
                                &mut _ev,
                            )
                        });
                    }
                }
            } else {
                flags = 0_u32;
            }
        }
        (unsafe { self.Action(flags, key) });
        return ((true) as i32);
    }
}
unsafe impl GadgetClass for ControlClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        return (unsafe { self.Draw_Me(forced) });
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Control_Action_Count_31))
            .postfix_inc();
        return (1);
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        return (unsafe { self.Draw_Me(forced) });
    }
}
unsafe impl GadgetClass for SidebarClass_SBGadgetClass {}
unsafe impl PowerClass for SidebarClass {
    unsafe fn One_Time(&mut self) {
        (unsafe { self.One_Time() });
        let factor: i32 = if ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_38)),
            )
        }) == (320))
        {
            1
        } else {
            2
        };
        self.SideBarWidth = ((SidebarClass_SideBarClassEnums_SIDEBARWIDTH as i32) * (factor));
        self.SideX = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_38)),
            )
        }) - (self.SideBarWidth));
        self.SideY = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).RadY)
            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_55)).RadHeight))
            + (1));
        self.SideWidth = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_38)),
            )
        }) - (self.SideX));
        self.SideHeight = ((unsafe {
            GraphicViewPortClass::Get_Height(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_38)),
            )
        }) - (self.SideY));
        self.MaxVisible = 4;
        self.ButtonHeight = ((9) * (factor));
        self.TopHeight = ((self.ButtonHeight) + ((4) * (factor)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Background_44)).X =
            ((self.SideX) + ((8) * (factor)));
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Background_44)).Y = self.SideY;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Background_44)).Width =
                ((self.SideWidth) - (1))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Background_44)).Height =
            ((self.SideHeight) - (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_15))
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWX) as usize] =
            (((self.SideX) + (*std::cell::LazyCell::force_mut(&mut *&raw mut PowWidth_20))) >> (3));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_15))
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWY) as usize] =
            (((self.SideY) + (1)) + (self.TopHeight));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_15))
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWWIDTH) as usize] =
            ((self.SideWidth) >> (3));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_15))
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWHEIGHT) as usize] =
            (((self.MaxVisible)
                * ((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32) * (factor)))
                - (1));
        let width: i32 = (((self.SideWidth)
            - (*std::cell::LazyCell::force_mut(&mut *&raw mut PowWidth_20)))
            - ((((SidebarClass_StripClass_SideBarGeneralEnums_STRIP_WIDTH) as i32) * (factor))
                << (1)));
        let spacing: i32 = ((width) / (3));
        self.Column[(0) as usize].X = (((self.SideX)
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut PowWidth_20)))
            + (spacing));
        self.Column[(0) as usize].Y = (((self.SideY) + (self.TopHeight)) + (1));
        self.Column[(1) as usize].X = ((((self.Column[(0) as usize].X)
            + ((SidebarClass_StripClass_SideBarGeneralEnums_STRIP_WIDTH as i32) * (factor)))
            + (spacing))
            - (1));
        self.Column[(1) as usize].Y = (((self.SideY) + (self.TopHeight)) + (1));
        (unsafe { SidebarClass_StripClass::One_Time(&raw mut self.Column[(0) as usize], 0) });
        (unsafe { SidebarClass_StripClass::One_Time(&raw mut self.Column[(1) as usize], 1) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarShape1_45)) =
            (unsafe { Hires_Retrieve_185(c"SIDE1.SHP".as_ptr()) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarShape2_46)) =
            (unsafe { Hires_Retrieve_185(c"SIDE2.SHP".as_ptr()) });
    }
    unsafe fn Init_Clear(&mut self) {
        (unsafe { self.Init_Clear() });
        self.IsToRedraw = (true as u32);
        self.IsRepairActive = (false as u32);
        self.IsUpgradeActive = (false as u32);
        self.IsDemolishActive = (false as u32);
        (unsafe { SidebarClass_StripClass::Init_Clear(&raw mut self.Column[(0) as usize]) });
        (unsafe { SidebarClass_StripClass::Init_Clear(&raw mut self.Column[(1) as usize]) });
        (unsafe { SidebarClass::Activate((self as *mut SidebarClass), (false as i32)) });
    }
    unsafe fn Init_IO(&mut self) {
        let oldfont: *mut ::libc::c_void = std::ptr::null_mut();
        let oldx: i32 = 0_i32;
        (unsafe { self.Init_IO() });
        let buttonspacing: i32 = (((self.SideBarWidth)
            - (((self.ButtonOneWidth) + (self.ButtonTwoWidth)) + (self.ButtonThreeWidth)))
            / (4));
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_11)) {
            oldfont = (unsafe {
                Set_Font_186((*std::cell::LazyCell::force_mut(&mut *&raw mut Font6Ptr_23)))
            });
            oldx = (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_24));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_24)) = -1_i32;
            (unsafe {
                Fancy_Text_Print_190(
                    0,
                    0,
                    0,
                    0_u32,
                    0_u32,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut TPF_6POINT_0))
                        | (*std::cell::LazyCell::force_mut(&mut *&raw mut TPF_NOSHADOW_1))),
                )
            });
            let maxwidth: i32 =
                ((unsafe { String_Pixel_Width_192((unsafe { Text_String_191(10) })) }) + (8));
            maxwidth = ((if ((maxwidth as u32)
                > (((unsafe { String_Pixel_Width_192((unsafe { Text_String_191(5) })) }) + (8))
                    as u32))
            {
                (maxwidth as u32)
            } else {
                (((unsafe { String_Pixel_Width_192((unsafe { Text_String_191(5) })) }) + (8))
                    as u32)
            }) as i32);
            maxwidth = ((if ((maxwidth as u32)
                > (((unsafe { String_Pixel_Width_192((unsafe { Text_String_191(612) })) }) + (8))
                    as u32))
            {
                (maxwidth as u32)
            } else {
                (((unsafe { String_Pixel_Width_192((unsafe { Text_String_191(612) })) }) + (8))
                    as u32)
            }) as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)).Width = maxwidth;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)).Width = maxwidth;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_43)).Width = maxwidth;
            let buttonspacing: i32 = (((self.SideBarWidth)
                - ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)).Width)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)).Width))
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_43)).Width)))
                / (4));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)).IsSticky = (true as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)).ID =
                (ButtonNumberType_BUTTON_REPAIR as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)).X = 484;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)).Y = 160;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)).IsPressed = (false as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)).IsToggleType =
                (true as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)).ReflectButtonState =
                (true as u32);
            (unsafe {
                ShapeButtonClass::Set_Shape(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)),
                    (unsafe { Hires_Retrieve_185(c"REPAIR.SHP".as_ptr()) }),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)).IsSticky = (true as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)).ID =
                (ButtonNumberType_BUTTON_UPGRADE as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)).X = ((480) + (57));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)).Y = 160;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)).IsPressed = (false as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)).IsToggleType =
                (true as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)).ReflectButtonState =
                (true as u32);
            (unsafe {
                ShapeButtonClass::Set_Shape(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)),
                    (unsafe { Hires_Retrieve_185(c"SELL.SHP".as_ptr()) }),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_43)).IsSticky = (true as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_43)).ID =
                (ButtonNumberType_BUTTON_ZOOM as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_43)).X = ((480) + (110));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_43)).Y = 160;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_43)).IsPressed = (false as u32);
            (unsafe {
                ShapeButtonClass::Set_Shape(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_43)),
                    (unsafe { Hires_Retrieve_185(c"MAP.SHP".as_ptr()) }),
                )
            });
            if (self.IsRadarActive)
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21)) as i32)
                    != (GameType_GAME_NORMAL as i32))
            {
                (unsafe {
                    ShapeButtonClass::Enable(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_43)),
                    )
                });
            } else {
                (unsafe {
                    ShapeButtonClass::Disable(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_43)),
                    )
                });
            }
            (unsafe { Set_Font_186((oldfont).cast_const()) });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_24)) = oldx;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FontXSpacing_24)) = -1_i32;
            (unsafe { SidebarClass_StripClass::Init_IO(&raw mut self.Column[(0) as usize], 0) });
            (unsafe { SidebarClass_StripClass::Init_IO(&raw mut self.Column[(1) as usize], 1) });
            if (self.IsSidebarActive != 0) {
                self.IsSidebarActive = (false as u32);
                (unsafe { SidebarClass::Activate((self as *mut SidebarClass), 1) });
            }
        }
    }
    unsafe fn Init_Theater(&mut self, theater: TheaterType) {
        (unsafe { self.Init_Theater(theater) });
        (unsafe {
            SidebarClass_StripClass::Init_Theater(&raw mut self.Column[(0) as usize], theater)
        });
        (unsafe {
            SidebarClass_StripClass::Init_Theater(&raw mut self.Column[(1) as usize], theater)
        });
    }
    unsafe fn Refresh_Cells(&mut self, cell: i32, list: *const i16) {
        if (((*list) as i32) == (32766)) {
            self.IsToRedraw = (true as u32);
            self.Column[(0) as usize].IsToRedraw = (true as u32);
            self.Column[(1) as usize].IsToRedraw = (true as u32);
            (unsafe { self.Flag_To_Redraw(false) });
        }
        (unsafe { self.Refresh_Cells(cell, list) });
    }
    unsafe fn Draw_It(&mut self, complete: bool) {
        (unsafe { self.Draw_It(complete) });
        if ((self.IsSidebarActive != 0) && ((self.IsToRedraw != 0) || (complete)))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_11)))
        {
            self.IsToRedraw = (false as u32);
            if (unsafe {
                GraphicViewPortClass::Lock(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_37))),
                )
            }) {
                (unsafe {
                    GraphicViewPortClass::Draw_Line(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_37))),
                        self.SideX,
                        157,
                        ((unsafe {
                            GraphicViewPortClass::Get_Width(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SeenBuff_38,
                                )),
                            )
                        }) - (1)),
                        157,
                        0,
                    )
                });
                (unsafe {
                    CC_Draw_Shape_184(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarShape1_45)),
                        0,
                        self.SideX,
                        158,
                        WindowNumberType_WINDOW_MAIN,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_WIN_REL_7)),
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    )
                });
                (unsafe {
                    CC_Draw_Shape_184(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarShape2_46)),
                        0,
                        self.SideX,
                        ((158) + (118)),
                        WindowNumberType_WINDOW_MAIN,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_WIN_REL_7)),
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    )
                });
                (unsafe {
                    GraphicViewPortClass::Unlock(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_37))),
                    )
                });
            }
        }
        if (self.IsSidebarActive != 0) {
            (unsafe {
                SidebarClass_StripClass::Draw_It(&raw mut self.Column[(0) as usize], complete)
            });
            (unsafe {
                SidebarClass_StripClass::Draw_It(&raw mut self.Column[(1) as usize], complete)
            });
            (unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)).Draw_Me((true as i32))
            });
            (unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)).Draw_Me((true as i32))
            });
            (unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_43)).Draw_Me((true as i32))
            });
        }
        self.IsToRedraw = (false as u32);
    }
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        let redraw: bool = false;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21)) as i32)
            == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            (unsafe { self.AI(input, x, y) });
            return;
        }
        if (((*input) as i32) == (KeyNumType_KN_TAB as i32)) {
            (unsafe { SidebarClass::Activate((self as *mut SidebarClass), -1_i32) });
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_11)) {
            (unsafe {
                SidebarClass_StripClass::AI(&raw mut self.Column[(0) as usize], input, x, y)
            });
            (unsafe {
                SidebarClass_StripClass::AI(&raw mut self.Column[(1) as usize], input, x, y)
            });
        }
        if (self.IsSidebarActive != 0)
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_11)))
        {
            if (((*input) as i32) == (KeyNumType_KN_DOWN as i32)) {
                redraw = ((redraw as i32)
                    | ((unsafe {
                        SidebarClass_StripClass::Scroll(&raw mut self.Column[(0) as usize], false)
                    }) as i32))
                    != 0;
                redraw = ((redraw as i32)
                    | ((unsafe {
                        SidebarClass_StripClass::Scroll(&raw mut self.Column[(1) as usize], false)
                    }) as i32))
                    != 0;
                (*input) = KeyNumType_KN_NONE;
            }
            if (((*input) as i32) == (KeyNumType_KN_UP as i32)) {
                redraw = ((redraw as i32)
                    | ((unsafe {
                        SidebarClass_StripClass::Scroll(&raw mut self.Column[(0) as usize], true)
                    }) as i32))
                    != 0;
                redraw = ((redraw as i32)
                    | ((unsafe {
                        SidebarClass_StripClass::Scroll(&raw mut self.Column[(1) as usize], true)
                    }) as i32))
                    != 0;
                (*input) = KeyNumType_KN_NONE;
            }
        }
        if (self.IsSidebarActive != 0) {
            if (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_19))).BScan {
                (unsafe {
                    SidebarClass::Activate_Repair((self as *mut SidebarClass), (true as i32))
                });
            } else {
                (unsafe {
                    SidebarClass::Activate_Repair((self as *mut SidebarClass), (false as i32))
                });
            }
            if (((*input) as i32)
                == ((ButtonNumberType_BUTTON_REPAIR as i32) | (KeyNumType_KN_BUTTON as i32)))
            {
                (unsafe { PowerClass::Repair_Mode_Control((self as *mut SidebarClass), -1_i32) });
            }
            if (((*input) as i32)
                == ((ButtonNumberType_BUTTON_ZOOM as i32) | (KeyNumType_KN_BUTTON as i32)))
            {
                if self.IsRadarActive {
                    if (unsafe { Is_Zoomed_164() })
                        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21))
                            as i32)
                            == (GameType_GAME_NORMAL as i32))
                    {
                        (unsafe {
                            Zoom_Mode_169(
                                (unsafe {
                                    Coord_Cell_163(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut TacticalCoord_17,
                                        )),
                                    )
                                }),
                            )
                        });
                    } else {
                        if !(unsafe { Is_Player_Names_167() }) {
                            (unsafe { Player_Names_168(1) });
                        } else {
                            (unsafe { Player_Names_168(0) });
                            (unsafe {
                                Zoom_Mode_169(
                                    (unsafe {
                                        Coord_Cell_163(
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut TacticalCoord_17,
                                            )),
                                        )
                                    }),
                                )
                            });
                        }
                    }
                } else {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_21)) as i32)
                        != (GameType_GAME_NORMAL as i32))
                    {
                        (unsafe {
                            Player_Names_168(
                                ((((unsafe { Is_Player_Names_167() }) as i32) == (0)) as i32),
                            )
                        });
                    }
                }
            }
            if (((*input) as i32)
                == ((ButtonNumberType_BUTTON_UPGRADE as i32) | (KeyNumType_KN_BUTTON as i32)))
            {
                (unsafe { PowerClass::Sell_Mode_Control((self as *mut SidebarClass), -1_i32) });
            }
            if redraw {
                (unsafe {
                    SidebarClass_StripClass::Flag_To_Redraw(&raw mut self.Column[(0) as usize])
                });
                (unsafe {
                    SidebarClass_StripClass::Flag_To_Redraw(&raw mut self.Column[(1) as usize])
                });
                (unsafe { self.Flag_To_Redraw(false) });
            }
        }
        if (!(self.IsRepairMode))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)).IsOn != 0)
        {
            (unsafe {
                ToggleClass::Turn_Off(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_41)),
                )
            });
        }
        if (!(self.IsSellMode))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)).IsOn != 0)
        {
            (unsafe {
                ToggleClass::Turn_Off(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_42)),
                )
            });
        }
        (unsafe { self.AI(input, x, y) });
    }
}
unsafe impl ToggleClass for ShapeButtonClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Shape_Draw_Count_32)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Shape_Last_Data_33)) =
            (self.ShapeData as u32).clone();
        return (unsafe { self.Draw_Me(forced) });
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Shape_Draw_Count_32)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Shape_Last_Data_33)) =
            (self.ShapeData as u32).clone();
        return (unsafe { self.Draw_Me(forced) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const TPF_6POINT_0);
    std::cell::LazyCell::force(&*&raw const TPF_NOSHADOW_1);
    std::cell::LazyCell::force(&*&raw const UNIT_HARVESTER_2);
    std::cell::LazyCell::force(&*&raw const UNIT_MCV_3);
    std::cell::LazyCell::force(&*&raw const SHAPE_NORMAL_6);
    std::cell::LazyCell::force(&*&raw const SHAPE_WIN_REL_7);
    std::cell::LazyCell::force(&*&raw const SHAPE_CENTER_8);
    std::cell::LazyCell::force(&*&raw const SHAPE_FADING_9);
    std::cell::LazyCell::force(&*&raw const SHAPE_GHOST_10);
    std::cell::LazyCell::force(&*&raw const Debug_Map_11);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_12);
    std::cell::LazyCell::force(&*&raw const RunningAsDLL_13);
    std::cell::LazyCell::force(&*&raw const SidebarRedraws_14);
    std::cell::LazyCell::force(&*&raw const WindowList_15);
    std::cell::LazyCell::force(&*&raw const LastTheater_16);
    std::cell::LazyCell::force(&*&raw const TacticalCoord_17);
    std::cell::LazyCell::force(&*&raw const SpecialWeaponFile_18);
    std::cell::LazyCell::force(&*&raw const Session_28);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_19);
    std::cell::LazyCell::force(&*&raw const PowWidth_20);
    std::cell::LazyCell::force(&*&raw const GameToPlay_21);
    std::cell::LazyCell::force(&*&raw const PlaybackGame_22);
    std::cell::LazyCell::force(&*&raw const Font6Ptr_23);
    std::cell::LazyCell::force(&*&raw const FontXSpacing_24);
    std::cell::LazyCell::force(&*&raw const IsTheaterShape_25);
    std::cell::LazyCell::force(&*&raw const Theaters_26);
    std::cell::LazyCell::force(&*&raw const StubResolutionFactor_56);
    std::cell::LazyCell::force(&*&raw const StubCurrentFont_57);
    std::cell::LazyCell::force(&*&raw const StubBuildingIsWall_58);
    std::cell::LazyCell::force(&*&raw const StubFadingName_59);
    std::cell::LazyCell::force(&*&raw const StubHiresCounter_60);
    std::cell::LazyCell::force(&*&raw const StubMixCounter_61);
    std::cell::LazyCell::force(&*&raw const SpecialWeaponHelp_27);
    std::cell::LazyCell::force(&*&raw const SpeakCount_62);
    std::cell::LazyCell::force(&*&raw const SpeakLast_63);
    std::cell::LazyCell::force(&*&raw const SoundCount_64);
    std::cell::LazyCell::force(&*&raw const SoundLast_65);
    std::cell::LazyCell::force(&*&raw const ManualPlaceCount_66);
    std::cell::LazyCell::force(&*&raw const SetDefaultMouseCount_67);
    std::cell::LazyCell::force(&*&raw const SetDefaultMouseLast_68);
    std::cell::LazyCell::force(&*&raw const SetDefaultMouseLastHide_69);
    std::cell::LazyCell::force(&*&raw const UnselectAllCount_70);
    std::cell::LazyCell::force(&*&raw const CoordCellCount_71);
    std::cell::LazyCell::force(&*&raw const CoordCellLast_72);
    std::cell::LazyCell::force(&*&raw const ZoomedFlag_73);
    std::cell::LazyCell::force(&*&raw const SpyNextFlag_74);
    std::cell::LazyCell::force(&*&raw const SpyingFlag_75);
    std::cell::LazyCell::force(&*&raw const PlayerNamesFlag_76);
    std::cell::LazyCell::force(&*&raw const PlayerNamesCount_77);
    std::cell::LazyCell::force(&*&raw const PlayerNamesLast_78);
    std::cell::LazyCell::force(&*&raw const ZoomModeCount_79);
    std::cell::LazyCell::force(&*&raw const ZoomModeLast_80);
    std::cell::LazyCell::force(&*&raw const BStartCount_81);
    std::cell::LazyCell::force(&*&raw const BEndCount_82);
    std::cell::LazyCell::force(&*&raw const BenchLast_83);
    std::cell::LazyCell::force(&*&raw const IsZoomableFlag_84);
    std::cell::LazyCell::force(&*&raw const PowerOneTimeCount_85);
    std::cell::LazyCell::force(&*&raw const PowerInitClearCount_86);
    std::cell::LazyCell::force(&*&raw const PowerInitIOCount_87);
    std::cell::LazyCell::force(&*&raw const PowerInitTheaterCount_88);
    std::cell::LazyCell::force(&*&raw const PowerInitTheaterLast_89);
    std::cell::LazyCell::force(&*&raw const PowerDrawItCount_90);
    std::cell::LazyCell::force(&*&raw const PowerDrawItLast_91);
    std::cell::LazyCell::force(&*&raw const PowerAICount_92);
    std::cell::LazyCell::force(&*&raw const PowerRefreshCount_93);
    std::cell::LazyCell::force(&*&raw const FlagRedrawCount_94);
    std::cell::LazyCell::force(&*&raw const FlagRedrawLast_95);
    std::cell::LazyCell::force(&*&raw const AddButtonCount_96);
    std::cell::LazyCell::force(&*&raw const AddButtonLast_97);
    std::cell::LazyCell::force(&*&raw const RemoveButtonCount_98);
    std::cell::LazyCell::force(&*&raw const RemoveButtonLast_99);
    std::cell::LazyCell::force(&*&raw const ViewDimsCount_100);
    std::cell::LazyCell::force(&*&raw const ViewDimsLastX_101);
    std::cell::LazyCell::force(&*&raw const ViewDimsLastY_102);
    std::cell::LazyCell::force(&*&raw const ViewDimsLastW_103);
    std::cell::LazyCell::force(&*&raw const ViewDimsLastH_104);
    std::cell::LazyCell::force(&*&raw const HelpTextCount_105);
    std::cell::LazyCell::force(&*&raw const HelpTextLastText_106);
    std::cell::LazyCell::force(&*&raw const HelpTextLastX_107);
    std::cell::LazyCell::force(&*&raw const HelpTextLastY_108);
    std::cell::LazyCell::force(&*&raw const HelpTextLastColor_109);
    std::cell::LazyCell::force(&*&raw const HelpTextLastTry_110);
    std::cell::LazyCell::force(&*&raw const HelpTextLastStrSum_111);
    std::cell::LazyCell::force(&*&raw const HelpTextLastStrLen_112);
    std::cell::LazyCell::force(&*&raw const RepairModeCount_113);
    std::cell::LazyCell::force(&*&raw const RepairModeLast_114);
    std::cell::LazyCell::force(&*&raw const SellModeCount_115);
    std::cell::LazyCell::force(&*&raw const SellModeLast_116);
    std::cell::LazyCell::force(&*&raw const Stub_Gadget_Zap_Count_29);
    std::cell::LazyCell::force(&*&raw const Stub_Gadget_Flag_Redraw_Count_30);
    std::cell::LazyCell::force(&*&raw const Stub_Control_Action_Count_31);
    std::cell::LazyCell::force(&*&raw const Stub_Shape_Draw_Count_32);
    std::cell::LazyCell::force(&*&raw const Stub_Shape_Last_Data_33);
    std::cell::LazyCell::force(&*&raw const OverrideMouseCount_117);
    std::cell::LazyCell::force(&*&raw const OverrideMouseLast_118);
    std::cell::LazyCell::force(&*&raw const OverrideMouseLastHide_119);
    std::cell::LazyCell::force(&*&raw const SetCostCount_120);
    std::cell::LazyCell::force(&*&raw const SetCostLast_121);
    std::cell::LazyCell::force(&*&raw const SetCursorCount_122);
    std::cell::LazyCell::force(&*&raw const SetCursorLast_123);
    std::cell::LazyCell::force(&*&raw const DrawCount_124);
    std::cell::LazyCell::force(&*&raw const DrawLastShape_125);
    std::cell::LazyCell::force(&*&raw const DrawLastNum_126);
    std::cell::LazyCell::force(&*&raw const DrawLastX_127);
    std::cell::LazyCell::force(&*&raw const DrawLastY_128);
    std::cell::LazyCell::force(&*&raw const DrawLastWindow_129);
    std::cell::LazyCell::force(&*&raw const DrawLastFlags_130);
    std::cell::LazyCell::force(&*&raw const DrawLastHasRemap_131);
    std::cell::LazyCell::force(&*&raw const DrawLastHasTrans_132);
    std::cell::LazyCell::force(&*&raw const MFCDNames_133);
    std::cell::LazyCell::force(&*&raw const MFCDSlotCount_134);
    std::cell::LazyCell::force(&*&raw const MFCDCount_135);
    std::cell::LazyCell::force(&*&raw const MFCDLastLen_136);
    std::cell::LazyCell::force(&*&raw const MFCDLastChecksum_137);
    std::cell::LazyCell::force(&*&raw const TranslucentCount_138);
    std::cell::LazyCell::force(&*&raw const TranslucentLastCount_139);
    std::cell::LazyCell::force(&*&raw const TranslucentLastDestNonnull_140);
    std::cell::LazyCell::force(&*&raw const TranslucentLastCycleSum_141);
    std::cell::LazyCell::force(&*&raw const FadingCount_142);
    std::cell::LazyCell::force(&*&raw const FadingLastColor_143);
    std::cell::LazyCell::force(&*&raw const FadingLastFrac_144);
    std::cell::LazyCell::force(&*&raw const LockCount_145);
    std::cell::LazyCell::force(&*&raw const UnlockCount_146);
    std::cell::LazyCell::force(&*&raw const LockResult_147);
    std::cell::LazyCell::force(&*&raw const StubTech_148);
    std::cell::LazyCell::force(&*&raw const StubTechPresent_149);
    std::cell::LazyCell::force(&*&raw const StubTechCanBuild_150);
    std::cell::LazyCell::force(&*&raw const StubFactory_151);
    std::cell::LazyCell::force(&*&raw const StubFactoryPresent_152);
    std::cell::LazyCell::force(&*&raw const StubHackPrevented_153);
    std::cell::LazyCell::force(&*&raw const StubBuilder_154);
    std::cell::LazyCell::force(&*&raw const StubBuilderPresent_155);
    std::cell::LazyCell::force(&*&raw const FactoryPool_156);
    std::cell::LazyCell::force(&*&raw const StubScheme_157);
    std::cell::LazyCell::force(&*&raw const PipShapes_35);
    std::cell::LazyCell::force(&*&raw const Factories_34);
    std::cell::LazyCell::force(&*&raw const OutList_36);
    std::cell::LazyCell::force(&*&raw const SeenBuff_38);
    std::cell::LazyCell::force(&*&raw const LogicPage_37);
    std::cell::LazyCell::force(&*&raw const OtherPage_158);
    std::cell::LazyCell::force(&*&raw const OriginalPalette_39);
    std::cell::LazyCell::force(&*&raw const GamePalette_40);
    std::cell::LazyCell::force(&*&raw const Map_55);
    std::cell::LazyCell::force(&*&raw const StubIOBuffer_174);
    std::cell::LazyCell::force(&*&raw const StubIOLen_175);
    std::cell::LazyCell::force(&*&raw const ClockTranslucentTable_54);
    std::cell::LazyCell::force(&*&raw const LastTheater_50);
    std::cell::LazyCell::force(&*&raw const Background_44);
    std::cell::LazyCell::force(&*&raw const Repair_41);
    std::cell::LazyCell::force(&*&raw const Upgrade_42);
    std::cell::LazyCell::force(&*&raw const Zoom_43);
    std::cell::LazyCell::force(&*&raw const UpButton_51);
    std::cell::LazyCell::force(&*&raw const DownButton_52);
    std::cell::LazyCell::force(&*&raw const SelectButton_53);
    std::cell::LazyCell::force(&*&raw const LogoShapes_47);
    std::cell::LazyCell::force(&*&raw const ClockShapes_48);
    std::cell::LazyCell::force(&*&raw const SpecialShapes_49);
    std::cell::LazyCell::force(&*&raw const SidebarShape1_45);
    std::cell::LazyCell::force(&*&raw const SidebarShape2_46);
}
