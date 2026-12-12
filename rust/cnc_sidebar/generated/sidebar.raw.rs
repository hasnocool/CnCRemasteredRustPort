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
pub type RTTIType = u32;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 1;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 2;
pub const RTTIType_RTTI_ANIM: RTTIType = 3;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 4;
pub const RTTIType_RTTI_BUILDING: RTTIType = 5;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BULLET: RTTIType = 7;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 8;
pub const RTTIType_RTTI_CELL: RTTIType = 9;
pub const RTTIType_RTTI_FACTORY: RTTIType = 10;
pub const RTTIType_RTTI_HOUSE: RTTIType = 11;
pub const RTTIType_RTTI_HOUSETYPE: RTTIType = 12;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 13;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 19;
pub const RTTIType_RTTI_TEAM: RTTIType = 20;
pub const RTTIType_RTTI_TEAMTYPE: RTTIType = 21;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 22;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 23;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 24;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 25;
pub const RTTIType_RTTI_TRIGGER: RTTIType = 26;
pub const RTTIType_RTTI_TRIGGERTYPE: RTTIType = 27;
pub const RTTIType_RTTI_UNIT: RTTIType = 28;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 29;
pub const RTTIType_RTTI_VESSEL: RTTIType = 30;
pub const RTTIType_RTTI_VESSELTYPE: RTTIType = 31;
pub const RTTIType_RTTI_COUNT: RTTIType = 32;
pub type SpecialWeaponType = i32;
pub const SpecialWeaponType_SPC_NONE: SpecialWeaponType = -1;
pub const SpecialWeaponType_SPC_SONAR_PULSE: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_NUCLEAR_BOMB: SpecialWeaponType = 1;
pub const SpecialWeaponType_SPC_CHRONOSPHERE: SpecialWeaponType = 2;
pub const SpecialWeaponType_SPC_PARA_BOMB: SpecialWeaponType = 3;
pub const SpecialWeaponType_SPC_PARA_INFANTRY: SpecialWeaponType = 4;
pub const SpecialWeaponType_SPC_SPY_MISSION: SpecialWeaponType = 5;
pub const SpecialWeaponType_SPC_IRON_CURTAIN: SpecialWeaponType = 6;
pub const SpecialWeaponType_SPC_GPS: SpecialWeaponType = 7;
pub const SpecialWeaponType_SPC_COUNT: SpecialWeaponType = 8;
pub const SpecialWeaponType_SPC_FIRST: SpecialWeaponType = 0;
pub const SpecialWeaponType_SPC_ANY: SpecialWeaponType = 1;
pub unsafe fn operator_inc_0(n: *mut SpecialWeaponType) -> *mut SpecialWeaponType {
    (*n) = ((((*n) as i32) + (1)) as SpecialWeaponType);
    return n;
}
pub unsafe fn operator_post_inc_1(n: *mut SpecialWeaponType, mut _a1: i32) -> SpecialWeaponType {
    let mut o: SpecialWeaponType = (*n);
    (unsafe {
        let _n: *mut SpecialWeaponType = n;
        operator_inc_0(_n)
    });
    return o;
}
pub type HousesType = i32;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_BAD: HousesType = 8;
pub const HousesType_HOUSE_GOOD: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub type TheaterType = i32;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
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
pub static mut SHAPE_NORMAL_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SHAPE_WIN_REL_3: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 16 });
pub static mut SHAPE_CENTER_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub static mut SHAPE_FADING_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 256 });
pub static mut SHAPE_GHOST_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 4096 });
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_SKIRMISH: GameType = 5;
pub const GameType_GAME_TEN: GameType = 6;
pub const GameType_GAME_MPATH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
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
pub const VoxType_VOX_STRUCTURE_DESTROYED: VoxType = 7;
pub const VoxType_VOX_INSUFFICIENT_POWER: VoxType = 8;
pub const VoxType_VOX_NO_CASH: VoxType = 9;
pub const VoxType_VOX_CONTROL_EXIT: VoxType = 10;
pub const VoxType_VOX_REINFORCEMENTS: VoxType = 11;
pub const VoxType_VOX_CANCELED: VoxType = 12;
pub const VoxType_VOX_BUILDING: VoxType = 13;
pub const VoxType_VOX_LOW_POWER: VoxType = 14;
pub const VoxType_VOX_NEED_MO_MONEY: VoxType = 15;
pub const VoxType_VOX_BASE_UNDER_ATTACK: VoxType = 16;
pub const VoxType_VOX_UNABLE_TO_BUILD: VoxType = 17;
pub const VoxType_VOX_PRIMARY_SELECTED: VoxType = 18;
pub const VoxType_VOX_MADTANK_DEPLOYED: VoxType = 19;
pub const VoxType_VOX_none3: VoxType = 20;
pub const VoxType_VOX_none4: VoxType = 21;
pub const VoxType_VOX_UNIT_LOST: VoxType = 22;
pub const VoxType_VOX_SELECT_TARGET: VoxType = 23;
pub const VoxType_VOX_PREPARE: VoxType = 24;
pub const VoxType_VOX_NEED_MO_CAPACITY: VoxType = 25;
pub const VoxType_VOX_SUSPENDED: VoxType = 26;
pub const VoxType_VOX_REPAIRING: VoxType = 27;
pub const VoxType_VOX_none5: VoxType = 28;
pub const VoxType_VOX_none6: VoxType = 29;
pub const VoxType_VOX_AIRCRAFT_LOST: VoxType = 30;
pub const VoxType_VOX_none7: VoxType = 31;
pub const VoxType_VOX_ALLIED_FORCES_APPROACHING: VoxType = 32;
pub const VoxType_VOX_ALLIED_APPROACHING: VoxType = 33;
pub const VoxType_VOX_none8: VoxType = 34;
pub const VoxType_VOX_none9: VoxType = 35;
pub const VoxType_VOX_BUILDING_INFILTRATED: VoxType = 36;
pub const VoxType_VOX_CHRONO_CHARGING: VoxType = 37;
pub const VoxType_VOX_none10: VoxType = 38;
pub const VoxType_VOX_none11: VoxType = 39;
pub const VoxType_VOX_none12: VoxType = 40;
pub const VoxType_VOX_none13: VoxType = 41;
pub const VoxType_VOX_none14: VoxType = 42;
pub const VoxType_VOX_none15: VoxType = 43;
pub const VoxType_VOX_none16: VoxType = 44;
pub const VoxType_VOX_none17: VoxType = 45;
pub const VoxType_VOX_none18: VoxType = 46;
pub const VoxType_VOX_none19: VoxType = 47;
pub const VoxType_VOX_none20: VoxType = 48;
pub const VoxType_VOX_TRAINING: VoxType = 52;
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Gadget_Zap_Count_18)).postfix_inc();
    }
}
impl GadgetClass {
    unsafe fn Flag_To_Redraw(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Gadget_Flag_Redraw_Count_19))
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Control_Action_Count_20))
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
    pub SuperWeapon: [SuperWeaponStubClass; 8],
    pub ActLike: i32,
    pub BScan: bool,
    pub CostBias: i32,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).SuperWeapon).write(std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: SuperWeaponStubClass = <SuperWeaponStubClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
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
pub struct GraphicViewPortClass {}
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
pub struct InitClass {}
pub type SidebarClass_SideBarClassEnums = u32;
pub const SidebarClass_SideBarClassEnums_BUTTON_ACTIVATOR: SidebarClass_SideBarClassEnums = 100;
pub const SidebarClass_SideBarClassEnums_SIDE_X: SidebarClass_SideBarClassEnums = 240;
pub const SidebarClass_SideBarClassEnums_SIDE_Y: SidebarClass_SideBarClassEnums = 77;
pub const SidebarClass_SideBarClassEnums_SIDE_WIDTH: SidebarClass_SideBarClassEnums = 80;
pub const SidebarClass_SideBarClassEnums_SIDE_HEIGHT: SidebarClass_SideBarClassEnums = 123;
pub const SidebarClass_SideBarClassEnums_TOP_HEIGHT: SidebarClass_SideBarClassEnums = 13;
pub const SidebarClass_SideBarClassEnums_COLUMN_ONE_X: SidebarClass_SideBarClassEnums = 248;
pub const SidebarClass_SideBarClassEnums_COLUMN_ONE_Y: SidebarClass_SideBarClassEnums = 90;
pub const SidebarClass_SideBarClassEnums_COLUMN_TWO_X: SidebarClass_SideBarClassEnums = 283;
pub const SidebarClass_SideBarClassEnums_COLUMN_TWO_Y: SidebarClass_SideBarClassEnums = 90;
pub const SidebarClass_SideBarClassEnums_BUTTON_ONE_WIDTH: SidebarClass_SideBarClassEnums = 32;
pub const SidebarClass_SideBarClassEnums_BUTTON_TWO_WIDTH: SidebarClass_SideBarClassEnums = 20;
pub const SidebarClass_SideBarClassEnums_BUTTON_THREE_WIDTH: SidebarClass_SideBarClassEnums = 20;
pub const SidebarClass_SideBarClassEnums_BUTTON_HEIGHT: SidebarClass_SideBarClassEnums = 9;
pub const SidebarClass_SideBarClassEnums_BUTTON_ONE_X: SidebarClass_SideBarClassEnums = 242;
pub const SidebarClass_SideBarClassEnums_BUTTON_ONE_Y: SidebarClass_SideBarClassEnums = 79;
pub const SidebarClass_SideBarClassEnums_BUTTON_TWO_X: SidebarClass_SideBarClassEnums = 276;
pub const SidebarClass_SideBarClassEnums_BUTTON_TWO_Y: SidebarClass_SideBarClassEnums = 79;
pub const SidebarClass_SideBarClassEnums_BUTTON_THREE_X: SidebarClass_SideBarClassEnums = 298;
pub const SidebarClass_SideBarClassEnums_BUTTON_THREE_Y: SidebarClass_SideBarClassEnums = 79;
pub const SidebarClass_SideBarClassEnums_COLUMNS: SidebarClass_SideBarClassEnums = 2;
pub type SidebarClass_StripClass_SideBarGeneralEnums = u32;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_UP:
    SidebarClass_StripClass_SideBarGeneralEnums = 200;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_DOWN:
    SidebarClass_StripClass_SideBarGeneralEnums = 210;
pub const SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_SELECT:
    SidebarClass_StripClass_SideBarGeneralEnums = 220;
pub const SidebarClass_StripClass_SideBarGeneralEnums_MAX_BUILDABLES:
    SidebarClass_StripClass_SideBarGeneralEnums = 75;
pub const SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT:
    SidebarClass_StripClass_SideBarGeneralEnums = 24;
pub const SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_WIDTH:
    SidebarClass_StripClass_SideBarGeneralEnums = 32;
pub const SidebarClass_StripClass_SideBarGeneralEnums_STRIP_WIDTH:
    SidebarClass_StripClass_SideBarGeneralEnums = 35;
pub const SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE:
    SidebarClass_StripClass_SideBarGeneralEnums = 4;
pub const SidebarClass_StripClass_SideBarGeneralEnums_SCROLL_RATE:
    SidebarClass_StripClass_SideBarGeneralEnums = 12;
pub const SidebarClass_StripClass_SideBarGeneralEnums_UP_X_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 2;
pub const SidebarClass_StripClass_SideBarGeneralEnums_UP_Y_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 97;
pub const SidebarClass_StripClass_SideBarGeneralEnums_DOWN_X_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 18;
pub const SidebarClass_StripClass_SideBarGeneralEnums_DOWN_Y_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 97;
pub const SidebarClass_StripClass_SideBarGeneralEnums_SBUTTON_WIDTH:
    SidebarClass_StripClass_SideBarGeneralEnums = 16;
pub const SidebarClass_StripClass_SideBarGeneralEnums_SBUTTON_HEIGHT:
    SidebarClass_StripClass_SideBarGeneralEnums = 12;
pub const SidebarClass_StripClass_SideBarGeneralEnums_LEFT_EDGE_OFFSET:
    SidebarClass_StripClass_SideBarGeneralEnums = 2;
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
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
    Default,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
struct SidebarClass_StripClass_SelectClass {
    pub Strip: *mut SidebarClass_StripClass,
    pub Index: i32,
}
impl SidebarClass_StripClass_SelectClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Strip).write(std::ptr::null_mut());
        (&raw mut (*this).Index).write(0_i32);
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
pub struct SidebarClass_StripClass_BuildType {
    pub BuildableID: i32,
    pub BuildableType: RTTIType,
    pub Factory: i32,
    pub BuildableViaCapture: bool,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct SidebarClass_StripClass {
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
    pub LastSlid: i32,
    pub BuildableCount: i32,
    pub Buildables: [SidebarClass_StripClass_BuildType; 75],
}
impl SidebarClass_StripClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).IsBuilding).write(0_u32);
        (&raw mut (*this).IsScrollingDown).write(0_u32);
        (&raw mut (*this).IsScrolling).write(0_u32);
        (&raw mut (*this).Flasher).write(0_i32);
        (&raw mut (*this).TopIndex).write(0_i32);
        (&raw mut (*this).Scroller).write(0_i32);
        (&raw mut (*this).Slid).write(0_i32);
        (&raw mut (*this).LastSlid).write(0_i32);
        (&raw mut (*this).BuildableCount).write(0_i32);
        (&raw mut (*this).Buildables).write([<SidebarClass_StripClass_BuildType>::default(); 75]);
    }
}
impl DefaultConstructibleUnsafe for SidebarClass_StripClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).IsBuilding).write(0_u32);
        (&raw mut (*this).IsScrollingDown).write(0_u32);
        (&raw mut (*this).IsScrolling).write(0_u32);
        (&raw mut (*this).Flasher).write(0_i32);
        (&raw mut (*this).TopIndex).write(0_i32);
        (&raw mut (*this).Scroller).write(0_i32);
        (&raw mut (*this).Slid).write(0_i32);
        (&raw mut (*this).LastSlid).write(0_i32);
        (&raw mut (*this).BuildableCount).write(0_i32);
        (&raw mut (*this).Buildables).write([<SidebarClass_StripClass_BuildType>::default(); 75]);
    }
}
impl Default for SidebarClass_StripClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SidebarClass_StripClass = <SidebarClass_StripClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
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
    pub Column: [SidebarClass_StripClass; 2],
    pub IsSidebarActive: u32,
    pub IsToRedraw: u32,
    IsRepairActive: u32,
    IsUpgradeActive: u32,
    IsDemolishActive: u32,
}
impl SidebarClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct DisplayStubClass {
    pub RadarButton: ShapeButtonClass,
    pub PowerButton: ShapeButtonClass,
    pub FadingLight: *const ::libc::c_void,
    pub IsTargettingMode: i32,
    pub PendingObjectPtr: *mut TechnoClass,
    pub PendingObject: i32,
    pub PendingHouse: HousesType,
}
impl DefaultConstructibleUnsafe for DisplayStubClass {
    unsafe fn default_constructor(this: *mut Self) {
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
pub static mut Debug_Map_7: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ScenarioInit_8: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut RunningAsDLL_9: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SidebarRedraws_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WindowList_11: std::cell::LazyCell<[[i32; 9]; 9]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 9]; 9] });
pub static mut LastTheater_12: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
pub static mut TacticalCoord_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SpecialWeaponFile_14: std::cell::LazyCell<[*const libc::c_char; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"SONR".as_ptr(),
            c"ATOM".as_ptr(),
            c"WARP".as_ptr(),
            c"PBMB".as_ptr(),
            c"PINF".as_ptr(),
            c"CAM".as_ptr(),
            c"INFX".as_ptr(),
            c"GPSS".as_ptr(),
        ]
    });
pub static mut Session_17: std::cell::LazyCell<SessionStub> =
    std::cell::LazyCell::new(|| unsafe { SessionStub { Type: 0, Play: 0 } });
pub static mut PlayerPtr_15: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut SpecialWeaponHelp_16: std::cell::LazyCell<[i32; 8]> =
    std::cell::LazyCell::new(|| unsafe { [100, 101, 102, 103, 104, 105, 106, 107] });
pub static mut SpeakCount_45: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SpeakLast_46: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut SoundCount_47: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SoundLast_48: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut ManualPlaceCount_49: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SetDefaultMouseCount_50: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SetDefaultMouseLast_51: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut SetDefaultMouseLastHide_52: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UnselectAllCount_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CoordCellCount_54: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CoordCellLast_55: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ZoomedFlag_56: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SpyNextFlag_57: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SpyingFlag_58: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PlayerNamesFlag_59: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PlayerNamesCount_60: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PlayerNamesLast_61: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ZoomModeCount_62: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ZoomModeLast_63: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BStartCount_64: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BEndCount_65: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BenchLast_66: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut IsZoomableFlag_67: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerOneTimeCount_68: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerInitClearCount_69: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerInitIOCount_70: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerInitTheaterCount_71: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerInitTheaterLast_72: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -99_i32 });
pub static mut PowerDrawItCount_73: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerDrawItLast_74: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerAICount_75: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PowerRefreshCount_76: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FlagRedrawCount_77: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FlagRedrawLast_78: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut AddButtonCount_79: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut AddButtonLast_80: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut RemoveButtonCount_81: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RemoveButtonLast_82: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut ViewDimsCount_83: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ViewDimsLastX_84: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ViewDimsLastY_85: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ViewDimsLastW_86: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ViewDimsLastH_87: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HelpTextCount_88: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HelpTextLastText_89: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -99_i32 });
pub static mut HelpTextLastX_90: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HelpTextLastY_91: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HelpTextLastColor_92: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HelpTextLastTry_93: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HelpTextLastStrSum_94: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut HelpTextLastStrLen_95: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RepairModeCount_96: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RepairModeLast_97: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SellModeCount_98: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SellModeLast_99: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_Gadget_Zap_Count_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_Gadget_Flag_Redraw_Count_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_Control_Action_Count_20: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_Shape_Draw_Count_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Stub_Shape_Last_Data_22: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut OverrideMouseCount_100: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut OverrideMouseLast_101: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut OverrideMouseLastHide_102: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SetCostCount_103: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SetCostLast_104: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SetCursorCount_105: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SetCursorLast_106: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawCount_107: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawLastShape_108: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut DrawLastNum_109: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawLastX_110: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawLastY_111: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawLastWindow_112: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawLastFlags_113: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawLastHasRemap_114: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DrawLastHasTrans_115: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MFCDNames_116: std::cell::LazyCell<[[libc::c_char; 32]; 64]> =
    std::cell::LazyCell::new(|| unsafe { [[(0 as libc::c_char); 32]; 64] });
pub static mut MFCDSlotCount_117: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MFCDCount_118: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MFCDLastLen_119: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MFCDLastChecksum_120: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TranslucentCount_121: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TranslucentLastCount_122: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TranslucentLastDestNonnull_123: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TranslucentLastCycleSum_124: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FadingCount_125: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FadingLastColor_126: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FadingLastFrac_127: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LockCount_128: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UnlockCount_129: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LockResult_130: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut StubTech_131: std::cell::LazyCell<TechnoTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut StubTechPresent_132: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubTechCanBuild_133: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubFactory_134: std::cell::LazyCell<FactoryClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: FactoryClass = <FactoryClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut StubFactoryPresent_135: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubHackPrevented_136: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubBuilder_137: std::cell::LazyCell<BuildingClass> =
    std::cell::LazyCell::new(|| unsafe { <BuildingClass>::default() });
pub static mut StubBuilderPresent_138: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FactoryPool_139: std::cell::LazyCell<[FactoryClass; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: FactoryClass = <FactoryClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut StubScheme_140: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { RemapControlType { Color: 7 } });
pub static mut PipShapes_24: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { (152109056_u32 as *const ::libc::c_void) });
pub static mut Factories_23: std::cell::LazyCell<FactoryListClass> =
    std::cell::LazyCell::new(|| unsafe { <FactoryListClass>::default() });
pub static mut OutList_25: std::cell::LazyCell<EventListClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: EventListClass = <EventListClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuff_27: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut LogicPage_26: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_27))
            as *mut GraphicViewPortClass)
    });
pub static mut OtherPage_141: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut OriginalPalette_28: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut GamePalette_29: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Map_44: std::cell::LazyCell<DisplayStubClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DisplayStubClass = <DisplayStubClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub unsafe fn Speak_142(mut vox: VoxType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakLast_46)) = (vox as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakCount_45)).postfix_inc();
}
pub unsafe fn Sound_Effect_143(mut voc: VocType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundLast_48)) = (voc as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundCount_47)).postfix_inc();
}
pub unsafe fn Set_Default_Mouse_144(mut mouse: MouseType, mut hide: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseLast_51)) = (mouse as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseLastHide_52)) =
        if hide { 1 } else { 0 };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseCount_50)).postfix_inc();
}
pub unsafe fn Unselect_All_145() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnselectAllCount_53)).postfix_inc();
}
pub unsafe fn Coord_Cell_146(mut coord: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CoordCellLast_55)) = coord;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CoordCellCount_54)).postfix_inc();
    return (coord);
}
pub unsafe fn Is_Zoomed_147() -> bool {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomedFlag_56)) != (0));
}
pub unsafe fn Spy_Next_House_148() -> bool {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpyNextFlag_57)) != (0));
}
pub unsafe fn Spying_On_House_149() -> bool {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpyingFlag_58)) != (0));
}
pub unsafe fn Is_Player_Names_150() -> bool {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesFlag_59)) != (0));
}
pub unsafe fn Player_Names_151(mut on: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesLast_61)) = on;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesCount_60)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesFlag_59)) = on;
}
pub unsafe fn Zoom_Mode_152(mut cell: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomModeLast_63)) = (cell as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomModeCount_62)).postfix_inc();
}
pub unsafe fn BStart_153(mut bench: BenchType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BenchLast_66)) = (bench as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BStartCount_64)).postfix_inc();
}
pub unsafe fn BEnd_154(mut bench: BenchType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BenchLast_66)) = (bench as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BEndCount_65)).postfix_inc();
}
pub unsafe fn _makepath_155(
    mut fullname: *mut libc::c_char,
    mut drive: *const libc::c_char,
    mut dir: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    let mut p: *mut libc::c_char = fullname;
    if !(drive).is_null() {
        (unsafe { strcpy_156(p, drive) });
        p = (p).wrapping_add(libc::strlen((p).cast_const()) as usize);
    }
    if !(dir).is_null() {
        (unsafe { strcpy_156(p, dir) });
        p = (p).wrapping_add(libc::strlen((p).cast_const()) as usize);
    }
    if !(name).is_null() {
        (unsafe { strcpy_156(p, name) });
        p = (p).wrapping_add(libc::strlen((p).cast_const()) as usize);
    }
    if !(ext).is_null() {
        (unsafe { strcpy_156(p, ext) });
    }
}
pub static mut StubIOBuffer_157: std::cell::LazyCell<[u8; 16384]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 16384] });
pub static mut StubIOLen_158: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut buf: *mut ::libc::c_void, mut len: i32) -> i32 {
        let mut n: i32 = len;
        if ((n) > (*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOLen_158))) {
            n = (*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOLen_158));
        }
        if ((n) > (0)) && (!(buf).is_null()) {
            {
                let mut __tmp_1 = { (n as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOBuffer_157))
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
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOBuffer_157))
                            .as_mut_ptr() as *mut ::libc::c_void),
                        __tmp_2,
                    )
                }
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOBuffer_157)).as_mut_ptr()
                    as *mut ::libc::c_void)
            };
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOLen_158)) = n;
    }
}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubScheme_140))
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubBuilderPresent_138)) != 0) {
            return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubBuilder_137))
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
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FactoryPool_139))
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechCanBuild_133)) != 0) {
            return ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTech_131))
                as *mut TechnoTypeClass) as *mut ::libc::c_void);
        }
        return std::ptr::null_mut();
    }
}
pub unsafe fn Fetch_Techno_Type_159(mut type_: RTTIType, mut id: i32) -> *const TechnoTypeClass {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechPresent_132)) != 0) {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTech_131))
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
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut init_162))[(idx) as usize] != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut types_161))[(idx) as usize].House =
                house;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut houses_160))[(idx) as usize].Class =
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut types_161))[(idx) as usize]
                    as *mut HouseTypeStub);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut init_162))[(idx) as usize] = 1;
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut houses_160))[(idx) as usize]
            as *mut HouseClass);
    }
}
static mut houses_160: std::cell::LazyCell<[HouseClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
static mut types_161: std::cell::LazyCell<[HouseTypeStub; 16]> =
    std::cell::LazyCell::new(|| unsafe { [<HouseTypeStub>::default(); 16] });
static mut init_162: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
impl HouseClass {
    pub unsafe fn Remap_Table(this: *mut Self, mut a: bool, mut remap: i32) -> *mut ::libc::c_void {
        return ((((65536) + (remap)) as u32) as *mut ::libc::c_void);
    }
}
impl HouseClass {
    pub unsafe fn Fetch_Factory(this: *mut Self, mut type_: RTTIType) -> *mut FactoryClass {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubFactoryPresent_135)) != 0) {
            return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubFactory_134))
                as *mut FactoryClass);
        }
        return std::ptr::null_mut();
    }
}
impl HouseClass {
    pub unsafe fn Is_Hack_Prevented(this: *mut Self, mut type_: RTTIType, mut id: i32) -> bool {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubHackPrevented_136)) != (0));
    }
}
impl HouseClass {
    pub unsafe fn Manual_Place(
        this: *mut Self,
        mut builder: *mut BuildingClass,
        mut pending: *mut BuildingClass,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ManualPlaceCount_49)).postfix_inc();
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LockCount_128)).postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut LockResult_130)) != (0));
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Unlock(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UnlockCount_129)).postfix_inc();
    }
}
pub unsafe fn Build_Translucent_Table_163(
    palette: *const PaletteClass,
    mut control: *const TLucentType,
    mut count: i32,
    mut buffer: *mut ::libc::c_void,
) -> *mut ::libc::c_void {
    let mut sum: i32 = 0;
    {
        let mut i: i32 = (((6) * (16)) * (3));
        'loop_: while ((i) < ((((6) * (16)) + (7)) * (3))) {
            'for_body: {
                sum += ((*palette).data[(i) as usize] as i32);
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastCycleSum_124)) = sum;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastCount_122)) = count;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastDestNonnull_123)) =
        if !((buffer).is_null()) { 1 } else { 0 };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentCount_121)).postfix_inc();
    return (buffer);
}
pub unsafe fn Conquer_Build_Fading_Table_164(
    palette: *const PaletteClass,
    mut dest: *mut ::libc::c_void,
    mut color: i32,
    mut frac: i32,
) -> *mut ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingLastColor_126)) = color;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingLastFrac_127)) = frac;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingCount_125)).postfix_inc();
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDLastLen_119)) = len;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDLastChecksum_120)) = sum;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDCount_118)).postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDSlotCount_117)))
            {
                'for_body: {
                    if ((libc::strcmp(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDNames_116))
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
        let mut slot: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDSlotCount_117));
        if ((slot) < (64)) {
            (unsafe {
                strncpy_165(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDNames_116))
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDNames_116))[(slot) as usize]
                [(31) as usize] = ('\0' as libc::c_char);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDSlotCount_117)).postfix_inc();
        }
        return ((((131072) + ((slot) * (16))) as u32) as *const ::libc::c_void);
    }
}
pub unsafe fn Record_Draw_166(
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut remapper: *const ::libc::c_void,
    mut translucent: *const ::libc::c_void,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastShape_108)) =
        (shapefile as u32).clone();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastNum_109)) = shapenum;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastX_110)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastY_111)) = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastWindow_112)) = (window as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastFlags_113)) = (flags as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastHasRemap_114)) =
        if !((remapper).is_null()) { 1 } else { 0 };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastHasTrans_115)) =
        if !((translucent).is_null()) { 1 } else { 0 };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawCount_107)).postfix_inc();
}
pub unsafe fn CC_Draw_Shape_167(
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
        Record_Draw_166(
            shapefile, shapenum, x, y, window, flags, fadingdata, ghostdata,
        )
    });
}
impl PowerClass {}
impl PowerClass {
    unsafe fn One_Time(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerOneTimeCount_68)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Init_Clear(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitClearCount_69)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Init_IO(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitIOCount_70)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Init_Theater(&mut self, theater: TheaterType) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitTheaterLast_72)) =
            (theater as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitTheaterCount_71)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Draw_It(&mut self, complete: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerDrawItLast_74)) =
            if complete { 1 } else { 0 };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerDrawItCount_73)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerAICount_75)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Refresh_Cells(&mut self, cell: i32, list: *const i16) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerRefreshCount_76)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Flag_To_Redraw(&mut self, complete: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FlagRedrawLast_78)) =
            if complete { 1 } else { 0 };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut FlagRedrawCount_77)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Add_A_Button(&mut self, gadget: *mut GadgetClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AddButtonLast_80)) = ((gadget) as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AddButtonCount_79)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Remove_A_Button(&mut self, gadget: *mut GadgetClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RemoveButtonLast_82)) = ((gadget) as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RemoveButtonCount_81)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Set_View_Dimensions(&mut self, x: i32, y: i32, width: i32, height: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastX_84)) = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastY_85)) = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastW_86)) = width;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastH_87)) = height;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsCount_83)).postfix_inc();
    }
}
impl PowerClass {
    unsafe fn Help_Text_14(&mut self, text: i32, x: i32, y: i32, color: i32, try_you: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastText_89)) = text;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastX_90)) = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastY_91)) = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastColor_92)) = color;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastTry_93)) =
            if try_you { 1 } else { 0 };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextCount_88)).postfix_inc();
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastStrSum_94)) = sum;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastStrLen_95)) = len;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastText_89)) = -77_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastX_90)) = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastY_91)) = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastColor_92)) = color;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastTry_93)) =
            if try_you { 1 } else { 0 };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextCount_88)).postfix_inc();
    }
}
impl PowerClass {
    pub unsafe fn Repair_Mode_Control(this: *mut Self, mut control: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RepairModeLast_97)) = control;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RepairModeCount_96)).postfix_inc();
    }
}
impl PowerClass {
    pub unsafe fn Sell_Mode_Control(this: *mut Self, mut control: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SellModeLast_99)) = control;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SellModeCount_98)).postfix_inc();
    }
}
impl PowerClass {
    pub unsafe fn Is_Zoomable(this: *mut Self) -> bool {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut IsZoomableFlag_67)) != (0));
    }
}
impl DisplayStubClass {
    pub unsafe fn Override_Mouse_Shape(this: *mut Self, mut mouse: MouseType, mut hide: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseLast_101)) = (mouse as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseLastHide_102)) =
            if hide { 1 } else { 0 };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseCount_100)).postfix_inc();
    }
}
impl DisplayStubClass {
    pub unsafe fn Set_Cursor_Shape(this: *mut Self, mut shape: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCursorLast_106)) = shape;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCursorCount_105)).postfix_inc();
    }
}
impl DisplayStubClass {
    pub unsafe fn Set_Cost(this: *mut Self, mut cost: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCostLast_104)) = cost;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCostCount_103)).postfix_inc();
    }
}
pub unsafe fn Stub_Set_Tech_Present_168(mut present: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechPresent_132)) = present;
}
pub unsafe fn Stub_Set_Tech_Can_Build_169(mut can: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechCanBuild_133)) = can;
}
pub unsafe fn Stub_Set_Tech_Remap_170(mut remap: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTech_131)).Remap = remap;
}
pub unsafe fn Stub_Set_Tech_Cost_171(mut cost: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTech_131)).Cost = cost;
}
pub unsafe fn Stub_Set_Tech_Cameo_172(mut cameo: *const ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTech_131)).CameoData = cameo;
}
pub unsafe fn Stub_Set_Factory_Present_173(mut present: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubFactoryPresent_135)) = present;
}
pub unsafe fn Stub_Set_Hack_Prevented_174(mut prevented: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubHackPrevented_136)) = prevented;
}
pub unsafe fn Stub_Set_Builder_Present_175(mut present: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubBuilderPresent_138)) = present;
}
pub unsafe fn Stub_Set_Lock_Result_176(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LockResult_130)) = result;
}
pub unsafe fn Stub_Set_Is_Zoomable_177(mut v: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsZoomableFlag_67)) = v;
}
pub unsafe fn Stub_Set_Zoom_Flags_178(
    mut zoomed: i32,
    mut spy_next: i32,
    mut spying: i32,
    mut player_names: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomedFlag_56)) = zoomed;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpyNextFlag_57)) = spy_next;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpyingFlag_58)) = spying;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesFlag_59)) = player_names;
}
pub unsafe fn Stub_Reset_Recorders_179() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakCount_45)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakLast_46)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundCount_47)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundLast_48)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ManualPlaceCount_49)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseCount_50)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseLast_51)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseLastHide_52)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnselectAllCount_53)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CoordCellCount_54)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CoordCellLast_55)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesCount_60)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesLast_61)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomModeCount_62)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomModeLast_63)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BStartCount_64)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BEndCount_65)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BenchLast_66)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerOneTimeCount_68)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitClearCount_69)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitIOCount_70)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitTheaterCount_71)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitTheaterLast_72)) = -99_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerDrawItCount_73)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerDrawItLast_74)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerAICount_75)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerRefreshCount_76)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FlagRedrawCount_77)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FlagRedrawLast_78)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AddButtonCount_79)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AddButtonLast_80)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RemoveButtonCount_81)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RemoveButtonLast_82)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsCount_83)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastX_84)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastY_85)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastW_86)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastH_87)) = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastH_87))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastW_86))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastY_85))
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextCount_88)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastText_89)) = -99_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastX_90)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastY_91)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastColor_92)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastTry_93)) = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastTry_93))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastColor_92))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastY_91))
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastStrSum_94)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastStrLen_95)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RepairModeCount_96)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RepairModeLast_97)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SellModeCount_98)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SellModeLast_99)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Gadget_Zap_Count_18)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Gadget_Flag_Redraw_Count_19)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Control_Action_Count_20)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Shape_Draw_Count_21)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Shape_Last_Data_22)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseCount_100)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseLast_101)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseLastHide_102)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCostCount_103)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCostLast_104)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCursorCount_105)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCursorLast_106)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawCount_107)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastShape_108)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastNum_109)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastX_110)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastY_111)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastWindow_112)) = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastFlags_113)) = {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastHasRemap_114)) = {
                            (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut DrawLastHasTrans_115,
                            )) = 0;
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastHasTrans_115))
                        };
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastHasRemap_114))
                    };
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastFlags_113))
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastWindow_112))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastY_111))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastX_110))
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDSlotCount_117)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDCount_118)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDLastLen_119)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDLastChecksum_120)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentCount_121)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastCount_122)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastDestNonnull_123)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastCycleSum_124)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingCount_125)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingLastColor_126)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingLastFrac_127)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LockCount_128)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnlockCount_129)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LockResult_130)) = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsZoomableFlag_67)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomedFlag_56)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SpyNextFlag_57)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpyingFlag_58)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesFlag_59)) = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesFlag_59))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SpyingFlag_58))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SpyNextFlag_57))
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubFactoryPresent_135)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubHackPrevented_136)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubBuilderPresent_138)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechPresent_132)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechCanBuild_133)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25)).Count = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25)).Last = {
        let mut __v: EventClass = <EventClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FactoryPool_139))[(i) as usize] = {
                    let mut __v: FactoryClass = <FactoryClass>::zero_init();
                    DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                    __v
                };
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubFactory_134)) = {
        let mut __v: FactoryClass = <FactoryClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_26)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_27))
            as *mut GraphicViewPortClass);
}
pub unsafe fn Stub_Speak_Count_180() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakCount_45));
}
pub unsafe fn Stub_Speak_Last_181() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakLast_46));
}
pub unsafe fn Stub_Sound_Count_182() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundCount_47));
}
pub unsafe fn Stub_Sound_Last_183() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SoundLast_48));
}
pub unsafe fn Stub_Event_Count_184() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25)).Count);
}
pub unsafe fn Stub_Event_Last_Type_185() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25))
        .Last
        .Type);
}
pub unsafe fn Stub_Event_Last_ID_186() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25))
        .Last
        .ID);
}
pub unsafe fn Stub_Event_Last_Param_187() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25))
        .Last
        .Param);
}
pub unsafe fn Stub_Manual_Place_Count_188() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ManualPlaceCount_49));
}
pub unsafe fn Stub_Power_One_Time_Count_189() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerOneTimeCount_68));
}
pub unsafe fn Stub_Power_Init_Clear_Count_190() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitClearCount_69));
}
pub unsafe fn Stub_Power_Init_IO_Count_191() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitIOCount_70));
}
pub unsafe fn Stub_Power_Init_Theater_Count_192() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitTheaterCount_71));
}
pub unsafe fn Stub_Power_Init_Theater_Last_193() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerInitTheaterLast_72));
}
pub unsafe fn Stub_Power_Draw_It_Count_194() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerDrawItCount_73));
}
pub unsafe fn Stub_Power_Draw_It_Last_195() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerDrawItLast_74));
}
pub unsafe fn Stub_Power_AI_Count_196() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerAICount_75));
}
pub unsafe fn Stub_Power_Refresh_Count_197() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerRefreshCount_76));
}
pub unsafe fn Stub_Flag_Redraw_Count_198() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FlagRedrawCount_77));
}
pub unsafe fn Stub_Flag_Redraw_Last_199() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FlagRedrawLast_78));
}
pub unsafe fn Stub_Add_Button_Count_200() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut AddButtonCount_79));
}
pub unsafe fn Stub_Add_Button_Last_201() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut AddButtonLast_80));
}
pub unsafe fn Stub_Remove_Button_Count_202() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RemoveButtonCount_81));
}
pub unsafe fn Stub_Remove_Button_Last_203() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RemoveButtonLast_82));
}
pub unsafe fn Stub_View_Dims_Count_204() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsCount_83));
}
pub unsafe fn Stub_View_Dims_Last_X_205() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastX_84));
}
pub unsafe fn Stub_View_Dims_Last_Y_206() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastY_85));
}
pub unsafe fn Stub_View_Dims_Last_W_207() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastW_86));
}
pub unsafe fn Stub_View_Dims_Last_H_208() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ViewDimsLastH_87));
}
pub unsafe fn Stub_Help_Text_Count_209() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextCount_88));
}
pub unsafe fn Stub_Help_Text_Last_Text_210() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastText_89));
}
pub unsafe fn Stub_Help_Text_Last_X_211() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastX_90));
}
pub unsafe fn Stub_Help_Text_Last_Y_212() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastY_91));
}
pub unsafe fn Stub_Help_Text_Last_Color_213() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastColor_92));
}
pub unsafe fn Stub_Help_Text_Last_Try_214() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastTry_93));
}
pub unsafe fn Stub_Help_Text_Last_Str_Sum_215() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastStrSum_94));
}
pub unsafe fn Stub_Help_Text_Last_Str_Len_216() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut HelpTextLastStrLen_95));
}
pub unsafe fn Stub_Repair_Mode_Count_217() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RepairModeCount_96));
}
pub unsafe fn Stub_Repair_Mode_Last_218() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RepairModeLast_97));
}
pub unsafe fn Stub_Sell_Mode_Count_219() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SellModeCount_98));
}
pub unsafe fn Stub_Sell_Mode_Last_220() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SellModeLast_99));
}
pub unsafe fn Stub_Set_Default_Mouse_Count_221() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseCount_50));
}
pub unsafe fn Stub_Set_Default_Mouse_Last_222() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseLast_51));
}
pub unsafe fn Stub_Set_Default_Mouse_Last_Hide_223() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetDefaultMouseLastHide_52));
}
pub unsafe fn Stub_Unselect_All_Count_224() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut UnselectAllCount_53));
}
pub unsafe fn Stub_Coord_Cell_Count_225() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CoordCellCount_54));
}
pub unsafe fn Stub_Coord_Cell_Last_226() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CoordCellLast_55));
}
pub unsafe fn Stub_Player_Names_Count_227() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesCount_60));
}
pub unsafe fn Stub_Player_Names_Last_228() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerNamesLast_61));
}
pub unsafe fn Stub_Zoom_Mode_Count_229() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomModeCount_62));
}
pub unsafe fn Stub_Zoom_Mode_Last_230() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ZoomModeLast_63));
}
pub unsafe fn Stub_BStart_Count_231() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BStartCount_64));
}
pub unsafe fn Stub_BEnd_Count_232() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BEndCount_65));
}
pub unsafe fn Stub_Bench_Last_233() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BenchLast_66));
}
pub unsafe fn Stub_Draw_Count_234() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawCount_107));
}
pub unsafe fn Stub_Draw_Last_Shape_235() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastShape_108));
}
pub unsafe fn Stub_Draw_Last_Num_236() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastNum_109));
}
pub unsafe fn Stub_Draw_Last_X_237() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastX_110));
}
pub unsafe fn Stub_Draw_Last_Y_238() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastY_111));
}
pub unsafe fn Stub_Draw_Last_Window_239() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastWindow_112));
}
pub unsafe fn Stub_Draw_Last_Flags_240() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastFlags_113));
}
pub unsafe fn Stub_Draw_Last_Has_Remap_241() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastHasRemap_114));
}
pub unsafe fn Stub_Draw_Last_Has_Trans_242() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut DrawLastHasTrans_115));
}
pub unsafe fn Stub_MFCD_Count_243() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDCount_118));
}
pub unsafe fn Stub_MFCD_Last_Len_244() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDLastLen_119));
}
pub unsafe fn Stub_MFCD_Last_Checksum_245() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MFCDLastChecksum_120));
}
pub unsafe fn Stub_Translucent_Count_246() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentCount_121));
}
pub unsafe fn Stub_Translucent_Last_Count_247() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastCount_122));
}
pub unsafe fn Stub_Translucent_Last_Dest_Nonnull_248() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastDestNonnull_123));
}
pub unsafe fn Stub_Translucent_Last_Cycle_Sum_249() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut TranslucentLastCycleSum_124));
}
pub unsafe fn Stub_Fading_Count_250() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingCount_125));
}
pub unsafe fn Stub_Fading_Last_Color_251() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingLastColor_126));
}
pub unsafe fn Stub_Fading_Last_Frac_252() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut FadingLastFrac_127));
}
pub unsafe fn Stub_Lock_Count_253() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LockCount_128));
}
pub unsafe fn Stub_Unlock_Count_254() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut UnlockCount_129));
}
pub unsafe fn Stub_Override_Mouse_Count_255() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseCount_100));
}
pub unsafe fn Stub_Override_Mouse_Last_256() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseLast_101));
}
pub unsafe fn Stub_Override_Mouse_Last_Hide_257() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut OverrideMouseLastHide_102));
}
pub unsafe fn Stub_Set_Cost_Count_258() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCostCount_103));
}
pub unsafe fn Stub_Set_Cost_Last_259() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCostLast_104));
}
pub unsafe fn Stub_Set_Cursor_Count_260() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCursorCount_105));
}
pub unsafe fn Stub_Set_Cursor_Last_261() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetCursorLast_106));
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl SidebarClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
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
    }
}
impl DefaultConstructibleUnsafe for SidebarClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Column).write(std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: SidebarClass_StripClass = <SidebarClass_StripClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).IsSidebarActive).write((false as u32));
        (&raw mut (*this).IsToRedraw).write((true as u32));
        (&raw mut (*this).IsRepairActive).write((false as u32));
        (&raw mut (*this).IsUpgradeActive).write((false as u32));
        (&raw mut (*this).IsDemolishActive).write((false as u32));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_11))
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWX) as usize] =
            ((SidebarClass_SideBarClassEnums_SIDE_X as i32) + (8));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_11))
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWY) as usize] =
            (((SidebarClass_SideBarClassEnums_SIDE_Y as i32) + (1))
                + (SidebarClass_SideBarClassEnums_TOP_HEIGHT as i32));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_11))
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWWIDTH) as usize] =
            (SidebarClass_SideBarClassEnums_SIDE_WIDTH as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_11))
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWHEIGHT) as usize] =
            ((SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32)
                * (SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32));
        {
            let __p: *mut SidebarClass_StripClass =
                Box::leak(Box::new(<SidebarClass_StripClass>::zero_init()));
            {
                let mut __tmp_0: InitClass = <InitClass>::default();
                SidebarClass_StripClass::construct_2(__p, &mut __tmp_0)
            };
            __p
        };
        {
            let __p: *mut SidebarClass_StripClass =
                Box::leak(Box::new(<SidebarClass_StripClass>::zero_init()));
            {
                let mut __tmp_1: InitClass = <InitClass>::default();
                SidebarClass_StripClass::construct_2(__p, &mut __tmp_1)
            };
            __p
        };
        (*this).Column[(0) as usize].X =
            ((SidebarClass_SideBarClassEnums_COLUMN_ONE_X as i32) * (2));
        (*this).Column[(0) as usize].Y =
            ((SidebarClass_SideBarClassEnums_COLUMN_ONE_Y as i32) * (2));
        (*this).Column[(1) as usize].X =
            ((SidebarClass_SideBarClassEnums_COLUMN_TWO_X as i32) * (2));
        (*this).Column[(1) as usize].Y =
            ((SidebarClass_SideBarClassEnums_COLUMN_TWO_Y as i32) * (2));
    }
}
pub static mut SidebarShape_30: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut SidebarMiddleShape_31: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut SidebarBottomShape_32: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ClockTranslucentTable_43: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub type ButtonNumberType = u32;
pub const ButtonNumberType_BUTTON_RADAR: ButtonNumberType = 100;
pub const ButtonNumberType_BUTTON_REPAIR: ButtonNumberType = 101;
pub const ButtonNumberType_BUTTON_DEMOLISH: ButtonNumberType = 102;
pub const ButtonNumberType_BUTTON_UPGRADE: ButtonNumberType = 103;
pub const ButtonNumberType_BUTTON_SELECT: ButtonNumberType = 104;
pub const ButtonNumberType_BUTTON_ZOOM: ButtonNumberType = 105;
pub static mut Background_36: std::cell::LazyCell<SidebarClass_SBGadgetClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SidebarClass_SBGadgetClass = <SidebarClass_SBGadgetClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Repair_33: std::cell::LazyCell<ShapeButtonClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: ShapeButtonClass = <ShapeButtonClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Upgrade_34: std::cell::LazyCell<ShapeButtonClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: ShapeButtonClass = <ShapeButtonClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Zoom_35: std::cell::LazyCell<ShapeButtonClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: ShapeButtonClass = <ShapeButtonClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut UpButton_40: std::cell::LazyCell<[ShapeButtonClass; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: ShapeButtonClass = <ShapeButtonClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut DownButton_41: std::cell::LazyCell<[ShapeButtonClass; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: ShapeButtonClass = <ShapeButtonClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut SelectButton_42: std::cell::LazyCell<[[SidebarClass_StripClass_SelectClass; 4]; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: SidebarClass_StripClass_SelectClass =
                <SidebarClass_StripClass_SelectClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut LogoShapes_37: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ClockShapes_38: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut SpecialShapes_39: std::cell::LazyCell<[*const ::libc::c_void; 8]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null(); 8] });
impl SidebarClass {}
impl SidebarClass {
    pub unsafe fn Reload_Sidebar(this: *mut Self) {
        let mut houseloaded: i32 = 0;
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_15)).is_null() {
            houseloaded = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_15))).ActLike;
        }
        let mut sb_name: [libc::c_char; 16] = [(0 as libc::c_char); 16];
        (unsafe {
            strcpy_156(
                sb_name.as_mut_ptr(),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut sidebarnames_262))
                    [(houseloaded) as usize])
                    .cast_const(),
            )
        });
        sb_name[(4) as usize] = ('1' as libc::c_char);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarShape_30)) =
            ((unsafe { MFCD::Retrieve((sb_name.as_mut_ptr()).cast_const()) })
                as *mut ::libc::c_void);
        sb_name[(4) as usize] = ('2' as libc::c_char);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarMiddleShape_31)) =
            ((unsafe { MFCD::Retrieve((sb_name.as_mut_ptr()).cast_const()) })
                as *mut ::libc::c_void);
        sb_name[(4) as usize] = ('3' as libc::c_char);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarBottomShape_32)) =
            ((unsafe { MFCD::Retrieve((sb_name.as_mut_ptr()).cast_const()) })
                as *mut ::libc::c_void);
        (unsafe {
            SidebarClass_StripClass::Reload_LogoShapes(&raw mut (*this).Column[(0) as usize])
        });
        (unsafe {
            SidebarClass_StripClass::Reload_LogoShapes(&raw mut (*this).Column[(1) as usize])
        });
    }
}
static mut sidebarnames_262: std::cell::LazyCell<[*mut libc::c_char; 10]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"SIDE?NA.SHP".as_ptr()).cast_mut(),
            (c"SIDE?NA.SHP".as_ptr()).cast_mut(),
            (c"SIDE?US.SHP".as_ptr()).cast_mut(),
            (c"SIDE?NA.SHP".as_ptr()).cast_mut(),
            (c"SIDE?US.SHP".as_ptr()).cast_mut(),
            (c"SIDE?NA.SHP".as_ptr()).cast_mut(),
            (c"SIDE?NA.SHP".as_ptr()).cast_mut(),
            (c"SIDE?NA.SHP".as_ptr()).cast_mut(),
            (c"SIDE?NA.SHP".as_ptr()).cast_mut(),
            (c"SIDE?US.SHP".as_ptr()).cast_mut(),
        ]
    });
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
        assert!(((type_ as u32) < (RTTIType_RTTI_COUNT as u32)));
        assert!(((id) >= (0)));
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
                (unsafe { Set_Default_Mouse_144(MouseType_MOUSE_NORMAL, false) });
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
                (unsafe { Set_Default_Mouse_144(MouseType_MOUSE_NORMAL, false) });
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
                (unsafe { Set_Default_Mouse_144(MouseType_MOUSE_NORMAL, false) });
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
        assert!(((type_ as u32) < (RTTIType_RTTI_COUNT as u32)));
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_7)) {
            let mut column: i32 = (unsafe { SidebarClass::Which_Column(this, type_) });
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
    pub unsafe fn Scroll(this: *mut Self, mut up: bool, mut column: i32) -> bool {
        if ((column) == (-1_i32)) {
            let mut scr: bool = false;
            scr = ((scr as i32)
                | ((unsafe {
                    SidebarClass_StripClass::Scroll(&raw mut (*this).Column[(0) as usize], up)
                }) as i32))
                != 0;
            scr = ((scr as i32)
                | ((unsafe {
                    SidebarClass_StripClass::Scroll(&raw mut (*this).Column[(1) as usize], up)
                }) as i32))
                != 0;
            if !(scr) {
                (unsafe { Sound_Effect_143(VocType_VOC_SCOLD) });
            }
            if scr {
                (*this).IsToRedraw = (true as u32);
                (unsafe { (*this).Flag_To_Redraw(false) });
                return (true);
            }
            return (false);
        }
        if (unsafe {
            SidebarClass_StripClass::Scroll(&raw mut (*this).Column[(column) as usize], up)
        }) {
            (unsafe { (*this).Flag_To_Redraw(false) });
            return (true);
        }
        return (false);
    }
}
impl SidebarClass {
    pub unsafe fn Recalc(this: *mut Self) {
        let mut redraw: bool = false;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_17)).Type)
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_17)).Play != 0) {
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
                        ((8) * (2)),
                        ((((320) - (SidebarClass_SideBarClassEnums_SIDE_WIDTH as i32)) / (24))
                            * (2)),
                        -1_i32,
                    )
                });
                (*this).IsToRedraw = (true as u32);
                (unsafe { (*this).Help_Text_14(0, -1_i32, -1_i32, 0, false) });
                (unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_33)).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_33)),
                    )
                });
                (unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_34)).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_34)),
                    )
                });
                (unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_35)).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_35)),
                    )
                });
                (unsafe {
                    SidebarClass_StripClass::Activate(&raw mut (*this).Column[(0) as usize])
                });
                (unsafe {
                    SidebarClass_StripClass::Activate(&raw mut (*this).Column[(1) as usize])
                });
                (unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Background_36)).Zap() });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Background_36)),
                    )
                });
                (unsafe {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44))
                        .RadarButton
                        .Zap()
                });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).RadarButton,
                    )
                });
                (unsafe {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44))
                        .PowerButton
                        .Zap()
                });
                (unsafe {
                    (*this).Add_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).PowerButton,
                    )
                });
            } else {
                (unsafe { (*this).Help_Text_14(0, -1_i32, -1_i32, 0, false) });
                (unsafe { (*this).Set_View_Dimensions(0, ((8) * (2)), -1_i32, -1_i32) });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_33)),
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_34)),
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_35)),
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Background_36)),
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
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).RadarButton,
                    )
                });
                (unsafe {
                    (*this).Remove_A_Button(
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).PowerButton,
                    )
                });
            }
            (unsafe { (*this).Flag_To_Redraw(true) });
        }
        return (old);
    }
}
impl SidebarClass_StripClass {}
impl SidebarClass_StripClass {
    pub unsafe fn One_Time(this: *mut Self, mut _a0: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ClockShapes_38)) =
            (unsafe { MFCD::Retrieve(c"CLOCK.SHP".as_ptr()) });
        {
            let mut lp: SpecialWeaponType = SpecialWeaponType_SPC_FIRST;
            'loop_: while ((lp as i32) < (SpecialWeaponType_SPC_COUNT as i32)) {
                'for_body: {
                    let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
                    (unsafe {
                        sprintf_263(
                            buffer.as_mut_ptr(),
                            c"%sICON".as_ptr(),
                            Box::new([((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut SpecialWeaponFile_14,
                            ))[(lp) as usize])
                                .into()]),
                        )
                    });
                    let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                    (unsafe {
                        _makepath_155(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (buffer.as_mut_ptr()).cast_const(),
                            c".SHP".as_ptr(),
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialShapes_39))
                        [(lp) as usize] =
                        (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                }
                (unsafe {
                    let _n: *mut SpecialWeaponType = &mut lp;
                    operator_post_inc_1(_n, 0)
                });
            }
        }
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn Get_Special_Cameo(
        this: *mut Self,
        mut type_: SpecialWeaponType,
    ) -> *const ::libc::c_void {
        if ((type_ as u32) < (SpecialWeaponType_SPC_COUNT as u32)) {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialShapes_39))
                [(type_) as usize]);
        }
        return std::ptr::null();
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_40))[((*this).ID) as usize]
            .IsSticky = (true as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_40))[((*this).ID) as usize].ID =
            (((SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_UP as i32) + (id)) as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_40))[((*this).ID) as usize].X =
            (((*this).X)
                + ((SidebarClass_StripClass_SideBarGeneralEnums_UP_X_OFFSET as i32) * (2)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_40))[((*this).ID) as usize].Y =
            (((*this).Y)
                + ((SidebarClass_StripClass_SideBarGeneralEnums_UP_Y_OFFSET as i32) * (2)));
        (unsafe {
            ShapeButtonClass::Set_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_40))
                    [((*this).ID) as usize],
                (unsafe { MFCD::Retrieve(c"STRIPUP.SHP".as_ptr()) }),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_41))[((*this).ID) as usize]
            .IsSticky = (true as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_41))[((*this).ID) as usize].ID =
            (((SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_DOWN as i32) + (id)) as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_41))[((*this).ID) as usize].X =
            (((*this).X)
                + ((SidebarClass_StripClass_SideBarGeneralEnums_DOWN_X_OFFSET as i32) * (2)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_41))[((*this).ID) as usize].Y =
            (((*this).Y)
                + ((SidebarClass_StripClass_SideBarGeneralEnums_DOWN_Y_OFFSET as i32) * (2)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_40))[((*this).ID) as usize]
            .Y
            .postfix_dec();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_41))[((*this).ID) as usize]
            .Y
            .postfix_dec();
        (unsafe {
            ShapeButtonClass::Set_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_41))
                    [((*this).ID) as usize],
                (unsafe { MFCD::Retrieve(c"STRIPDN.SHP".as_ptr()) }),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
            {
                'for_body: {
                    let g: *mut SidebarClass_StripClass_SelectClass =
                        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SelectButton_42))
                            [((*this).ID) as usize][(index) as usize];
                    (*g).ID = (SidebarClass_StripClass_SideBarGeneralEnums_BUTTON_SELECT as u32);
                    (*g).X = (*this).X;
                    (*g).Y = (((*this).Y)
                        + (((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32)
                            * (index))
                            * (2)));
                    (*g).Width =
                        ((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_WIDTH as i32) * (2));
                    (*g).Height =
                        ((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32) * (2));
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
        (unsafe { SidebarClass_StripClass::Reload_LogoShapes(this) });
        if ((theater as i32) != (TheaterType_THEATER_NONE as i32))
            && ((theater as i32)
                != ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_12)) as i32))
        {
            let mut pal: PaletteClass =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_28));
            {
                let mut __tmp_2 = {
                    ((&mut (*(unsafe {
                        PaletteClass::operator_index_2(&raw mut pal, (((6) * (16)) * (3)))
                    })) as *mut u8) as *mut ::libc::c_void)
                };
                let byte_0 = __tmp_2 as *mut u8;
                for offset in 0..(((7) * (3)) as usize) {
                    *byte_0.offset(offset as isize) = 63 as u8;
                }
                __tmp_2
            };
            (unsafe {
                Build_Translucent_Table_163(
                    &pal,
                    (&(*std::cell::LazyCell::force_mut(&mut *&raw mut ClockCols_264))[(0) as usize]
                        as *const TLucentType),
                    1,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut ClockTranslucentTable_43))
                        .as_mut_ptr() as *mut ::libc::c_void),
                )
            });
            (unsafe {
                Conquer_Build_Fading_Table_164(
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_29)),
                    ((&mut (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut ClockTranslucentTable_43,
                    ))[(256) as usize] as *mut libc::c_char)
                        as *mut ::libc::c_void),
                    0,
                    100,
                )
            });
        }
    }
}
static mut ClockCols_264: std::cell::LazyCell<[TLucentType; 1]> =
    std::cell::LazyCell::new(|| unsafe {
        [TLucentType {
            SourceColor: 4_u8,
            DestColor: 0_u8,
            Fading: 100_u8,
            reserved: 0_u8,
        }]
    });
impl SidebarClass_StripClass {
    pub unsafe fn Reload_LogoShapes(this: *mut Self) {
        let mut houseloaded: i32 = 0;
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_15)).is_null() {
            houseloaded = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_15))).ActLike;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogoShapes_37)) = ((unsafe {
            MFCD::Retrieve(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut stripnames_265))
                    [(houseloaded) as usize])
                    .cast_const(),
            )
        })
            as *mut ::libc::c_void);
    }
}
static mut stripnames_265: std::cell::LazyCell<[*mut libc::c_char; 10]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (c"stripna.shp".as_ptr()).cast_mut(),
            (c"stripna.shp".as_ptr()).cast_mut(),
            (c"stripus.shp".as_ptr()).cast_mut(),
            (c"stripna.shp".as_ptr()).cast_mut(),
            (c"stripus.shp".as_ptr()).cast_mut(),
            (c"stripna.shp".as_ptr()).cast_mut(),
            (c"stripna.shp".as_ptr()).cast_mut(),
            (c"stripna.shp".as_ptr()).cast_mut(),
            (c"stripna.shp".as_ptr()).cast_mut(),
            (c"stripus.shp".as_ptr()).cast_mut(),
        ]
    });
impl SidebarClass_StripClass {
    pub unsafe fn Activate(this: *mut Self) {
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_40))[((*this).ID) as usize]
                .Zap()
        });
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).Add_A_Button(
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_40))
                    [((*this).ID) as usize],
            )
        });
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_41))[((*this).ID) as usize]
                .Zap()
        });
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).Add_A_Button(
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_41))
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
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SelectButton_42))
                            [((*this).ID) as usize][(index) as usize]
                            .Zap()
                    });
                    (unsafe {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).Add_A_Button(
                            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SelectButton_42))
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
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).Remove_A_Button(
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_40))
                    [((*this).ID) as usize],
            )
        });
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).Remove_A_Button(
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_41))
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
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).Remove_A_Button(
                            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SelectButton_42))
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
            if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_8)))
                && ((type_ as i32) != (RTTIType_RTTI_SPECIAL as i32))
            {
                (unsafe { Speak_142(VoxType_VOX_NEW_CONSTRUCT) });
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
            if !((*this).TopIndex != 0) {
                return (false);
            }
            (*this).Scroller.postfix_dec();
        } else {
            if ((((*this).TopIndex)
                + (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
                >= ((*this).BuildableCount))
            {
                return (false);
            }
            (*this).Scroller.postfix_inc();
        }
        return (true);
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRedraw = (true as u32);
        (unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).Flag_To_Redraw(false) });
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn AI(this: *mut Self, input: *mut KeyNumType, mut _a1: i32, mut _a2: i32) -> bool {
        let mut redraw: bool = false;
        if (((*input) as u32)
            == (((*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_40))
                [((*this).ID) as usize]
                .ID)
                | (KeyNumType_KN_BUTTON as u32)))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_40))[((*this).ID) as usize]
                .IsPressed = (false as u32);
            if !(unsafe { SidebarClass_StripClass::Scroll(this, true) }) {
                (unsafe { Sound_Effect_143(VocType_VOC_SCOLD) });
            }
        }
        if (((*input) as u32)
            == (((*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_41))
                [((*this).ID) as usize]
                .ID)
                | (KeyNumType_KN_BUTTON as u32)))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_41))
                [((*this).ID) as usize]
                .IsPressed = (false as u32);
            if !(unsafe { SidebarClass_StripClass::Scroll(this, false) }) {
                (unsafe { Sound_Effect_143(VocType_VOC_SCOLD) });
            }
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
                        (*this).Slid =
                            (SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32);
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
                if (((*this).Slid)
                    >= (SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32))
                {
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
                                        &mut *&raw mut Factories_23,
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
                                    if !((pending).is_null()) {
                                        'switch: {
                                            match {
                                                ((unsafe {
                                                    TechnoClass::What_Am_I(
                                                        &raw const (*(pending).cast_const()),
                                                    )
                                                })
                                                    as i32)
                                            } {
                                                __v if __v == (RTTIType_RTTI_VESSEL as i32)
                                                    || __v == (RTTIType_RTTI_UNIT as i32)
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
                                                        EventListClass :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25)) , & mut _ev , )
                                                    });
                                                    if !(unsafe {
                                                        FactoryClass::Is_Blocked(
                                                            &raw const (*(factory).cast_const()),
                                                        )
                                                    }) {
                                                        (unsafe {
                                                            Speak_142(VoxType_VOX_UNIT_READY)
                                                        });
                                                    }
                                                    break 'switch;
                                                }
                                                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                                                    (unsafe {
                                                        Speak_142(VoxType_VOX_CONSTRUCTION)
                                                    });
                                                    break 'switch;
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
                                                        EventListClass :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_25)) , & mut _ev , )
                                                    });
                                                    if !(unsafe {
                                                        FactoryClass::Is_Blocked(
                                                            &raw const (*(factory).cast_const()),
                                                        )
                                                    }) {
                                                        (unsafe {
                                                            Speak_142(VoxType_VOX_UNIT_READY)
                                                        });
                                                    }
                                                    break 'switch;
                                                }
                                                _ => {}
                                            }
                                        };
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
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_9)) {
                return;
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarRedraws_10)).postfix_inc();
            if (((*this).BuildableCount)
                < (SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32))
            {
                (unsafe {
                    let _shapenum: i32 = (*this).ID;
                    let _x: i32 = (((*this).X) + ((2) * (2)));
                    let _y: i32 = (*this).Y;
                    CC_Draw_Shape_167(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogoShapes_37))
                            .cast_const(),
                        _shapenum,
                        _x,
                        _y,
                        WindowNumberType_WINDOW_MAIN,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_WIN_REL_3))
                            | (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_NORMAL_2))),
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    )
                });
            }
            (unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut UpButton_40))[((*this).ID) as usize]
                    .Draw_Me((true as i32))
            });
            (unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut DownButton_41))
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
                        let mut y: i32 = (((*this).Y)
                            + (((i)
                                * (SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT
                                    as i32))
                                * (2)));
                        if ((*this).IsScrolling != 0) {
                            y -= (((SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT
                                as i32)
                                - ((*this).Slid))
                                * (2));
                        }
                        if ((index) < ((*this).BuildableCount)) {
                            let mut obj: *const ObjectTypeClass = std::ptr::null();
                            let mut spc: SpecialWeaponType = SpecialWeaponType_SPC_NONE;
                            if (((*this).Buildables[(index) as usize].BuildableType as i32)
                                != (RTTIType_RTTI_SPECIAL as i32))
                            {
                                obj = (unsafe {
                                    let _type_: RTTIType =
                                        (*this).Buildables[(index) as usize].BuildableType;
                                    let _id: i32 = (*this).Buildables[(index) as usize].BuildableID;
                                    Fetch_Techno_Type_159(_type_, _id)
                                });
                                if !((obj).is_null()) {
                                    remapper = (unsafe {
                                        HouseClass::Remap_Table(
                                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_15,
                                            ))),
                                            false,
                                            (*(obj as *const TechnoTypeClass)).Remap,
                                        )
                                    })
                                    .cast_const();
                                    let mut isbusy: bool = (!((unsafe {
                                        HouseClass::Fetch_Factory(
                                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_15,
                                            ))),
                                            (*this).Buildables[(index) as usize].BuildableType,
                                        )
                                    })
                                    .is_null()));
                                    if (!(isbusy))
                                        && (unsafe {
                                            let _type_: RTTIType =
                                                (*this).Buildables[(index) as usize].BuildableType;
                                            let _id: i32 =
                                                (*this).Buildables[(index) as usize].BuildableID;
                                            HouseClass::Is_Hack_Prevented(
                                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut PlayerPtr_15,
                                                ))),
                                                _type_,
                                                _id,
                                            )
                                        })
                                    {
                                        isbusy = true;
                                    }
                                    if (((*this).Buildables[(index) as usize].BuildableType as i32)
                                        == (RTTIType_RTTI_INFANTRYTYPE as i32))
                                    {
                                        remapper = std::ptr::null();
                                    }
                                    shapefile = (unsafe {
                                        ObjectTypeClass::Get_Cameo_Data(&raw const (*obj))
                                    });
                                    shapenum = 0;
                                    if (((*this).Buildables[(index) as usize].Factory) != (-1_i32))
                                    {
                                        factory = (unsafe {
                                            FactoryListClass::Raw_Ptr(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Factories_23,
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
                                } else {
                                    darken = (unsafe {
                                        let _type_: RTTIType =
                                            (*this).Buildables[(index) as usize].BuildableType;
                                        let _id: i32 =
                                            (*this).Buildables[(index) as usize].BuildableID;
                                        HouseClass::Is_Hack_Prevented(
                                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PlayerPtr_15,
                                            ))),
                                            _type_,
                                            _id,
                                        )
                                    });
                                }
                            } else {
                                spc = (((*this).Buildables[(index) as usize].BuildableID)
                                    as SpecialWeaponType);
                                shapefile = (unsafe {
                                    SidebarClass_StripClass::Get_Special_Cameo(this, spc)
                                });
                                shapenum = 0;
                                production = true;
                                completed = (unsafe {
                                    SuperWeaponStubClass::Is_Ready(
                                        &raw const (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_15,
                                        )))
                                        .SuperWeapon[(spc) as usize],
                                    )
                                });
                                stage = (unsafe {
                                    SuperWeaponStubClass::Anim_Stage(
                                        &raw const (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_15,
                                        )))
                                        .SuperWeapon[(spc) as usize],
                                    )
                                });
                                darken = false;
                            }
                            if (!((obj).is_null()))
                                || ((spc as i32) != (SpecialWeaponType_SPC_NONE as i32))
                            {
                                if (((*this).Flasher) == (index))
                                    && (((unsafe { StageClass::Fetch_Stage(this) }) & (1)) != 0)
                                {
                                    remapper =
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44))
                                            .FadingLight;
                                }
                            } else {
                                shapefile =
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogoShapes_37))
                                        .cast_const();
                                if !(darken) {
                                    shapenum =
                                        (SidebarClass_StripClass_SideBarStipShapeEnums_SB_BLANK
                                            as i32);
                                }
                            }
                        } else {
                            shapefile =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut LogoShapes_37))
                                    .cast_const();
                            shapenum =
                                (SidebarClass_StripClass_SideBarStipShapeEnums_SB_BLANK as i32);
                            production = false;
                        }
                        remapper = std::ptr::null();
                        if ((shapenum)
                            != (SidebarClass_StripClass_SideBarStipShapeEnums_SB_BLANK as i32))
                            || ((shapefile)
                                != ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogoShapes_37,
                                ))
                                .cast_const()))
                        {
                            (unsafe {
                                let _x: i32 = (((x)
                                    - ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut WindowList_11,
                                    ))
                                        [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                        [(WindowIndexType_WINDOWX) as usize]))
                                    + ((SidebarClass_StripClass_SideBarGeneralEnums_LEFT_EDGE_OFFSET
                                        as i32)
                                        * (2)));
                                let _y: i32 = ((y)
                                    - ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut WindowList_11,
                                    ))
                                        [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                        [(WindowIndexType_WINDOWY) as usize]));
                                let _flags: i32 = (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SHAPE_NORMAL_2,
                                )) | (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SHAPE_WIN_REL_3,
                                ))) | (if !(remapper).is_null() {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_FADING_5))
                                } else {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_NORMAL_2))
                                }));
                                let _fadingdata: *const ::libc::c_void = remapper;
                                CC_Draw_Shape_167(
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
                            if darken {
                                (unsafe {
                                    let _x: i32  = ( ( ( ( x ) - ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_11)) [ ( WindowNumberType_WINDOW_SIDEBAR ) as usize ] [ ( WindowIndexType_WINDOWX ) as usize ] ) ) ) ) + ( ( ( ( ( SidebarClass_StripClass_SideBarGeneralEnums_LEFT_EDGE_OFFSET as i32 ) ) * ( 2 ) ) ) ) ) ;
                                    let _y: i32 = ((y)
                                        - ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut WindowList_11,
                                        ))
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWY) as usize]));
                                    CC_Draw_Shape_167(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ClockShapes_38,
                                        )),
                                        0,
                                        _x,
                                        _y,
                                        WindowNumberType_WINDOW_SIDEBAR,
                                        (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SHAPE_NORMAL_2,
                                        )) | (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SHAPE_WIN_REL_3,
                                        ))) | (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SHAPE_GHOST_6,
                                        ))),
                                        std::ptr::null(),
                                        ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ClockTranslucentTable_43,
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
                                    let _x: i32  = ( ( ( ( ( x ) - ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_11)) [ ( WindowNumberType_WINDOW_SIDEBAR ) as usize ] [ ( WindowIndexType_WINDOWX ) as usize ] ) ) ) ) ) + ( ( ( ( ( ( ( SidebarClass_StripClass_SideBarGeneralEnums_LEFT_EDGE_OFFSET as i32 ) ) + ( 15 ) ) ) ) * ( 2 ) ) ) ) ;
                                    let _y: i32 = (((y)
                                        - ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut WindowList_11,
                                        ))
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWY) as usize]))
                                        + ((4) * (2)));
                                    CC_Draw_Shape_167(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PipShapes_24,
                                        )),
                                        (PipEnum_PIP_READY as i32),
                                        _x,
                                        _y,
                                        WindowNumberType_WINDOW_SIDEBAR,
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SHAPE_CENTER_4,
                                        )),
                                        std::ptr::null(),
                                        std::ptr::null(),
                                        0,
                                    )
                                });
                            } else {
                                (unsafe {
                                    let _x: i32  = ( ( ( ( x ) - ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_11)) [ ( WindowNumberType_WINDOW_SIDEBAR ) as usize ] [ ( WindowIndexType_WINDOWX ) as usize ] ) ) ) ) + ( ( ( ( ( SidebarClass_StripClass_SideBarGeneralEnums_LEFT_EDGE_OFFSET as i32 ) ) * ( 2 ) ) ) ) ) ;
                                    let _y: i32 = ((y)
                                        - ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut WindowList_11,
                                        ))
                                            [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                            [(WindowIndexType_WINDOWY) as usize]));
                                    CC_Draw_Shape_167(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ClockShapes_38,
                                        )),
                                        ((stage) + (1)),
                                        _x,
                                        _y,
                                        WindowNumberType_WINDOW_SIDEBAR,
                                        (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SHAPE_NORMAL_2,
                                        )) | (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SHAPE_WIN_REL_3,
                                        ))) | (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut SHAPE_GHOST_6,
                                        ))),
                                        std::ptr::null(),
                                        ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut ClockTranslucentTable_43,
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
                                        let _x: i32  = ( ( ( ( ( x ) - ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_11)) [ ( WindowNumberType_WINDOW_SIDEBAR ) as usize ] [ ( WindowIndexType_WINDOWX ) as usize ] ) ) ) ) ) + ( ( ( ( ( ( ( ( SidebarClass_StripClass_SideBarGeneralEnums_LEFT_EDGE_OFFSET as i32 ) ) + ( 15 ) ) ) ) * ( 2 ) ) ) ) ) ;
                                        let _y: i32 = (((y)
                                            - ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut WindowList_11,
                                            ))
                                                [(WindowNumberType_WINDOW_SIDEBAR) as usize]
                                                [(WindowIndexType_WINDOWY) as usize]))
                                            + ((4) * (2)));
                                        CC_Draw_Shape_167(
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut PipShapes_24,
                                            )),
                                            (PipEnum_PIP_HOLDING as i32),
                                            _x,
                                            _y,
                                            WindowNumberType_WINDOW_SIDEBAR,
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut SHAPE_CENTER_4,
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
            (*this).LastSlid = (*this).Slid;
        }
    }
}
impl SidebarClass_StripClass {
    pub unsafe fn Recalc(this: *mut Self) -> bool {
        let mut ok: i32 = 0_i32;
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_7))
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
                        Fetch_Techno_Type_159(_type_, _id)
                    });
                    if !((tech).is_null()) {
                        ok = ((!((unsafe {
                            TechnoTypeClass::Who_Can_Build_Me(
                                &raw const (*tech),
                                true,
                                false,
                                (*(*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_15,
                                )))
                                .Class)
                                    .House,
                            )
                        })
                        .is_null())) as i32);
                    } else {
                        if (((*this).Buildables[(index) as usize].BuildableID as u32)
                            < (SpecialWeaponType_SPC_COUNT as u32))
                        {
                            ok = ((unsafe {
                                SuperWeaponStubClass::Is_Present(
                                    &raw const (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut PlayerPtr_15,
                                    )))
                                    .SuperWeapon[((*this)
                                        .Buildables[(index) as usize]
                                        .BuildableID)
                                        as usize],
                                )
                            }) as i32);
                        } else {
                            ok = (false as i32);
                        }
                    }
                    if !(ok != 0) {
                        if (((*this).BuildableCount) > (1))
                            && ((index) < (((*this).BuildableCount) - (1)))
                        {
                            {
                                let mut __tmp_3 = {
                                    ((&mut (*this).Buildables[(index) as usize]
                                        as *mut SidebarClass_StripClass_BuildType)
                                        as *mut ::libc::c_void)
                                };
                                let mut __tmp_4 = {
                                    ((&mut (*this).Buildables[((index) + (1)) as usize]
                                        as *mut SidebarClass_StripClass_BuildType)
                                        as *const ::libc::c_void)
                                };
                                let mut __tmp_5 = {
                                    (::std::mem::size_of::<SidebarClass_StripClass_BuildType>()
                                        as usize)
                                        .wrapping_mul(
                                            (((((*this).BuildableCount) - (index)) - (1)) as usize),
                                        )
                                };
                                if __tmp_5 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
                                }
                                __tmp_3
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
        (*this).Strip = (strip);
        (*this).Index = index;
        (*this).X = (*strip).X;
        (*this).Y = (((*strip).Y)
            + (((index) * (SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32))
                * (2)));
    }
}
impl SidebarClass_SBGadgetClass {
    unsafe fn Action(&mut self, _a0: u32, _a1: *mut KeyNumType) -> i32 {
        (unsafe {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44))
                .Help_Text_14(0, -1_i32, -1_i32, 0, false)
        });
        (unsafe {
            DisplayStubClass::Override_Mouse_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)),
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
                                            &mut *&raw mut Factories_23,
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
impl SidebarClass {
    pub unsafe fn Zoom_Mode_Control(this: *mut Self) {
        if (*this).IsRadarActive {
            if (unsafe { Is_Zoomed_147() })
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_17)).Type)
                    == (GameType_GAME_NORMAL as i32))
            {
                if (unsafe { Is_Zoomed_147() }) || (!(unsafe { Spy_Next_House_148() })) {
                    (unsafe {
                        Zoom_Mode_152(
                            (unsafe {
                                Coord_Cell_146(
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TacticalCoord_13,
                                    )),
                                )
                            }),
                        )
                    });
                }
            } else {
                if (!(unsafe { Spying_On_House_149() })) && (!(unsafe { Is_Player_Names_150() })) {
                    (unsafe { Player_Names_151(1) });
                } else {
                    (unsafe { Player_Names_151(0) });
                    if !(unsafe { Spy_Next_House_148() }) {
                        (unsafe {
                            Zoom_Mode_152(
                                (unsafe {
                                    Coord_Cell_146(
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut TacticalCoord_13,
                                        )),
                                    )
                                }),
                            )
                        });
                    }
                }
            }
        } else {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_17)).Type)
                != (GameType_GAME_NORMAL as i32))
            {
                (unsafe {
                    Player_Names_151(((((unsafe { Is_Player_Names_150() }) as i32) == (0)) as i32))
                });
            }
        }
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
        let scheme: *mut RemapControlType = (unsafe { GadgetClass::Get_Color_Scheme() });
        let choice: *const ObjectTypeClass = std::ptr::null();
        let spc: SpecialWeaponType = SpecialWeaponType_SPC_NONE;
        let factory: *mut FactoryClass = (unsafe {
            HouseClass::Fetch_Factory(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_15))),
                otype,
            )
        });
        (unsafe {
            DisplayStubClass::Override_Mouse_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)),
                MouseType_MOUSE_NORMAL,
                false,
            )
        });
        if ((index) < ((*self.Strip).BuildableCount)) {
            if ((otype as i32) != (RTTIType_RTTI_SPECIAL as i32)) {
                choice = (unsafe { Fetch_Techno_Type_159(otype, oid) });
            } else {
                spc = ((oid) as SpecialWeaponType);
            }
            if ((fnumber) != (-1_i32)) {
                factory = (unsafe {
                    FactoryListClass::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_23)),
                        fnumber,
                    )
                });
            }
        } else {
            (unsafe {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44))
                    .Help_Text_14(0, -1_i32, -1_i32, 0, false)
            });
        }
        if ((spc as i32) != (SpecialWeaponType_SPC_NONE as i32)) {
            if (((flags) & (GadgetClass_FlagEnum_LEFTUP as u32)) != 0) {
                (unsafe {
                    let _x: i32 = self.X;
                    let _y: i32 = self.Y;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).Help_Text_14(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SpecialWeaponHelp_16))
                            [(spc) as usize],
                        _x,
                        _y,
                        (*scheme).Color,
                        true,
                    )
                });
                flags &= (!(GadgetClass_FlagEnum_LEFTUP as i32) as u32);
            }
            if (((flags) & (GadgetClass_FlagEnum_RIGHTPRESS as u32)) != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).IsTargettingMode =
                    (SpecialWeaponType_SPC_NONE as i32);
            }
            if (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
                if ((spc as u32) < (SpecialWeaponType_SPC_COUNT as u32)) {
                    if (unsafe {
                        SuperWeaponStubClass::Is_Ready(
                            &raw const (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut PlayerPtr_15,
                            )))
                            .SuperWeapon[(spc) as usize],
                        )
                    }) {
                        if ((spc as i32) != (SpecialWeaponType_SPC_SONAR_PULSE as i32)) {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44))
                                .IsTargettingMode = (spc as i32);
                            (unsafe { Unselect_All_145() });
                            (unsafe { Speak_142(VoxType_VOX_SELECT_TARGET) });
                        } else {
                            (unsafe {
                                let mut _ev: EventClass = <EventClass>::zero_init();
                                EventClass::construct_1(
                                    &raw mut _ev,
                                    (EventClass_EventEnum_SPECIAL_PLACE as i32),
                                    (SpecialWeaponType_SPC_SONAR_PULSE as i32),
                                    0,
                                );
                                EventListClass::Add(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut OutList_25,
                                    )),
                                    &mut _ev,
                                )
                            });
                        }
                    } else {
                        (unsafe {
                            SuperWeaponStubClass::Impatient_Click(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_15,
                                )))
                                .SuperWeapon[(spc) as usize],
                            )
                        });
                    }
                }
            }
        } else {
            if !((choice).is_null()) {
                if (((flags) & (GadgetClass_FlagEnum_LEFTUP as u32)) != 0) {
                    (unsafe {
                        let _x: i32 = self.X;
                        let _y: i32 = self.Y;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).Help_Text_15(
                            (unsafe { ObjectTypeClass::Full_Name(&raw const (*choice)) }),
                            _x,
                            _y,
                            (*scheme).Color,
                            true,
                        )
                    });
                    (unsafe {
                        DisplayStubClass::Set_Cost(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)),
                            ((unsafe { ObjectTypeClass::Cost_Of(&raw const (*choice)) })
                                * ((*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_15,
                                )))
                                .CostBias)),
                        )
                    });
                    flags &= (!(GadgetClass_FlagEnum_LEFTUP as i32) as u32);
                }
                if (((flags) & (GadgetClass_FlagEnum_RIGHTPRESS as u32)) != 0) {
                    if !((factory).is_null()) {
                        if (!((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44))
                            .PendingObjectPtr)
                            .is_null())
                            && (unsafe {
                                TechnoClass::Is_Techno(
                                    &raw const (*((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_44,
                                    ))
                                    .PendingObjectPtr)
                                        .cast_const()),
                                )
                            })
                        {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44))
                                .PendingObjectPtr = std::ptr::null_mut();
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44))
                                .PendingObject = 0;
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).PendingHouse =
                                HousesType_HOUSE_NONE;
                            (unsafe {
                                DisplayStubClass::Set_Cursor_Shape(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_44,
                                    )),
                                    0,
                                )
                            });
                        }
                        if !(unsafe {
                            FactoryClass::Is_Building(&raw const (*(factory).cast_const()))
                        }) {
                            (unsafe { Speak_142(VoxType_VOX_CANCELED) });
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
                                        &mut *&raw mut OutList_25,
                                    )),
                                    &mut _ev,
                                )
                            });
                        } else {
                            (unsafe { Speak_142(VoxType_VOX_SUSPENDED) });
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
                                        &mut *&raw mut OutList_25,
                                    )),
                                    &mut _ev,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).Column
                                [(0) as usize]
                                .IsToRedraw = (true as u32);
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44)).Column
                                [(1) as usize]
                                .IsToRedraw = (true as u32);
                        }
                    }
                }
                if (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
                    if ((fnumber) == (-1_i32)) && (!((factory).is_null())) {
                        (unsafe { Speak_142(VoxType_VOX_NO_FACTORY) });
                        (unsafe { self.Action(flags, key) });
                        return ((true) as i32);
                    }
                    if !((factory).is_null()) {
                        if (unsafe {
                            FactoryClass::Is_Building(&raw const (*(factory).cast_const()))
                        }) {
                            (unsafe { Speak_142(VoxType_VOX_NO_FACTORY) });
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
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_44))
                                        .IsTargettingMode = (SpecialWeaponType_SPC_ANY as i32);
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
                                                    &mut *&raw mut OutList_25,
                                                )),
                                                &mut _ev,
                                            )
                                        });
                                        (unsafe { Speak_142(VoxType_VOX_NO_FACTORY) });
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
                                                        &mut *&raw mut PlayerPtr_15,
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
                                                        &mut *&raw mut OutList_25,
                                                    )),
                                                    &mut _ev,
                                                )
                                            });
                                        }
                                    }
                                }
                            } else {
                                if (unsafe {
                                    HouseClass::Is_Hack_Prevented(
                                        &raw mut (*(*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut PlayerPtr_15,
                                        ))),
                                        otype,
                                        oid,
                                    )
                                }) {
                                } else {
                                    if ((otype as i32) == (RTTIType_RTTI_INFANTRYTYPE as i32)) {
                                        (unsafe { Speak_142(VoxType_VOX_TRAINING) });
                                    } else {
                                        (unsafe { Speak_142(VoxType_VOX_BUILDING) });
                                    }
                                    (unsafe {
                                        let mut _ev: EventClass = <EventClass>::zero_init();
                                        EventClass::construct_1(
                                            &raw mut _ev,
                                            (EventClass_EventEnum_PRODUCE as i32),
                                            ((*self.Strip).Buildables[(index) as usize]
                                                .BuildableType
                                                as i32),
                                            (*self.Strip).Buildables[(index) as usize].BuildableID,
                                        );
                                        EventListClass::Add(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut OutList_25,
                                            )),
                                            &mut _ev,
                                        )
                                    });
                                }
                            }
                        }
                    } else {
                        if (unsafe {
                            HouseClass::Is_Hack_Prevented(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut PlayerPtr_15,
                                ))),
                                otype,
                                oid,
                            )
                        }) {
                        } else {
                            if ((otype as i32) == (RTTIType_RTTI_INFANTRYTYPE as i32)) {
                                (unsafe { Speak_142(VoxType_VOX_TRAINING) });
                            } else {
                                (unsafe { Speak_142(VoxType_VOX_BUILDING) });
                            }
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
                                        &mut *&raw mut OutList_25,
                                    )),
                                    &mut _ev,
                                )
                            });
                        }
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Control_Action_Count_20))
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_11))
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWX) as usize] =
            (((SidebarClass_SideBarClassEnums_SIDE_X as i32) + (8)) * (2));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_11))
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWY) as usize] =
            ((((SidebarClass_SideBarClassEnums_SIDE_Y as i32) + (1))
                + (SidebarClass_SideBarClassEnums_TOP_HEIGHT as i32))
                * (2));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_11))
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWWIDTH) as usize] =
            (((SidebarClass_SideBarClassEnums_SIDE_WIDTH) as i32) * (2));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_11))
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWHEIGHT) as usize] =
            (((SidebarClass_StripClass_SideBarGeneralEnums_MAX_VISIBLE as i32)
                * (SidebarClass_StripClass_SideBarGeneralEnums_OBJECT_HEIGHT as i32))
                * (2));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_11))
            [(WindowNumberType_WINDOW_SIDEBAR) as usize][(WindowIndexType_WINDOWY) as usize] -=
            ((1) * (2));
        (unsafe { SidebarClass_StripClass::One_Time(&raw mut self.Column[(0) as usize], 0) });
        (unsafe { SidebarClass_StripClass::One_Time(&raw mut self.Column[(1) as usize], 1) });
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarShape_30)).is_null() {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarShape_30)) =
                ((unsafe { MFCD::Retrieve(c"SIDEBAR.SHP".as_ptr()) }) as *mut ::libc::c_void);
        }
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
        (unsafe { self.Init_IO() });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_7)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_33)).IsSticky = (true as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_33)).ID =
                (ButtonNumberType_BUTTON_REPAIR as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_33)).X = (((498) / (2)) * (2));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_33)).Y = (((150) / (2)) * (2));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_33)).IsPressed = (false as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_33)).IsToggleType =
                (true as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_33)).ReflectButtonState =
                (true as u32);
            (unsafe {
                ShapeButtonClass::Set_Shape(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_33)),
                    (unsafe { MFCD::Retrieve(c"REPAIR.SHP".as_ptr()) }),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_34)).IsSticky = (true as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_34)).ID =
                (ButtonNumberType_BUTTON_UPGRADE as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_34)).X = 543;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_34)).Y = (((150) / (2)) * (2));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_34)).IsPressed = (false as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_34)).IsToggleType =
                (true as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_34)).ReflectButtonState =
                (true as u32);
            (unsafe {
                ShapeButtonClass::Set_Shape(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_34)),
                    (unsafe { MFCD::Retrieve(c"SELL.SHP".as_ptr()) }),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_35)).IsSticky = (true as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_35)).ID =
                (ButtonNumberType_BUTTON_ZOOM as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_35)).X = (((588) / (2)) * (2));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_35)).Y = (((150) / (2)) * (2));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_35)).IsPressed = (false as u32);
            (unsafe {
                ShapeButtonClass::Set_Shape(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_35)),
                    (unsafe { MFCD::Retrieve(c"MAP.SHP".as_ptr()) }),
                )
            });
            if ((self.IsRadarActive)
                && (unsafe { PowerClass::Is_Zoomable((self as *mut SidebarClass)) }))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_17)).Type)
                    != (GameType_GAME_NORMAL as i32))
            {
                (unsafe {
                    ShapeButtonClass::Enable(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_35)),
                    )
                });
            } else {
                (unsafe {
                    ShapeButtonClass::Disable(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_35)),
                    )
                });
            }
            (unsafe { SidebarClass_StripClass::Init_IO(&raw mut self.Column[(0) as usize], 0) });
            (unsafe { SidebarClass_StripClass::Init_IO(&raw mut self.Column[(1) as usize], 1) });
            if (self.IsSidebarActive != 0) {
                self.IsSidebarActive = (false as u32);
                (unsafe { SidebarClass::Activate((self as *mut SidebarClass), 1) });
            }
        }
    }
    unsafe fn Init_Theater(&mut self, theater: TheaterType) {
        (unsafe { SidebarClass::Reload_Sidebar((self as *mut SidebarClass)) });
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
        (unsafe { BStart_153(BenchType_BENCH_SIDEBAR) });
        if ((self.IsSidebarActive != 0) && ((self.IsToRedraw != 0) || (complete)))
            && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_7)))
        {
            self.IsToRedraw = (false as u32);
            if (unsafe {
                GraphicViewPortClass::Lock(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_26))),
                )
            }) {
                let shape: i32 = if complete { 0 } else { 1 };
                (unsafe {
                    CC_Draw_Shape_167(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarShape_30))
                            .cast_const(),
                        0,
                        ((SidebarClass_SideBarClassEnums_SIDE_X as i32) * (2)),
                        ((8) * (2)),
                        WindowNumberType_WINDOW_MAIN,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_WIN_REL_3)),
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    )
                });
                (unsafe {
                    CC_Draw_Shape_167(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarMiddleShape_31))
                            .cast_const(),
                        shape,
                        ((SidebarClass_SideBarClassEnums_SIDE_X as i32) * (2)),
                        (((8) + (80)) * (2)),
                        WindowNumberType_WINDOW_MAIN,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_WIN_REL_3)),
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    )
                });
                (unsafe {
                    CC_Draw_Shape_167(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SidebarBottomShape_32))
                            .cast_const(),
                        shape,
                        ((SidebarClass_SideBarClassEnums_SIDE_X as i32) * (2)),
                        ((((8) + (80)) + (50)) * (2)),
                        WindowNumberType_WINDOW_MAIN,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut SHAPE_WIN_REL_3)),
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    )
                });
                (unsafe {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_33))
                        .Draw_Me((true as i32))
                });
                (unsafe {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_34))
                        .Draw_Me((true as i32))
                });
                (unsafe {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_35)).Draw_Me((true as i32))
                });
                (unsafe {
                    GraphicViewPortClass::Unlock(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_26))),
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
            if (complete) || (self.IsToRedraw != 0) {
                (unsafe {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_33))
                        .Draw_Me((true as i32))
                });
                (unsafe {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_34))
                        .Draw_Me((true as i32))
                });
                (unsafe {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Zoom_35)).Draw_Me((true as i32))
                });
            }
        }
        self.IsToRedraw = (false as u32);
        (unsafe { BEnd_154(BenchType_BENCH_SIDEBAR) });
    }
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        let redraw: bool = false;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_17)).Type)
            == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
        {
            (unsafe { self.AI(input, x, y) });
            return;
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_7)) {
            (unsafe { SidebarClass::Activate((self as *mut SidebarClass), 1) });
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_7)) {
            (unsafe {
                SidebarClass_StripClass::AI(&raw mut self.Column[(0) as usize], input, x, y)
            });
            (unsafe {
                SidebarClass_StripClass::AI(&raw mut self.Column[(1) as usize], input, x, y)
            });
        }
        if (self.IsSidebarActive != 0) {
            if (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_15))).BScan {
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
                (unsafe { SidebarClass::Zoom_Mode_Control((self as *mut SidebarClass)) });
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
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_33)).IsOn != 0)
        {
            (unsafe {
                ToggleClass::Turn_Off(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Repair_33)),
                )
            });
        }
        if (!(self.IsSellMode))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_34)).IsOn != 0)
        {
            (unsafe {
                ToggleClass::Turn_Off(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Upgrade_34)),
                )
            });
        }
        (unsafe { self.AI(input, x, y) });
    }
}
unsafe impl ToggleClass for ShapeButtonClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Shape_Draw_Count_21)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Shape_Last_Data_22)) =
            (self.ShapeData as u32).clone();
        return (unsafe { self.Draw_Me(forced) });
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Shape_Draw_Count_21)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Stub_Shape_Last_Data_22)) =
            (self.ShapeData as u32).clone();
        return (unsafe { self.Draw_Me(forced) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const SHAPE_NORMAL_2);
    std::cell::LazyCell::force(&*&raw const SHAPE_WIN_REL_3);
    std::cell::LazyCell::force(&*&raw const SHAPE_CENTER_4);
    std::cell::LazyCell::force(&*&raw const SHAPE_FADING_5);
    std::cell::LazyCell::force(&*&raw const SHAPE_GHOST_6);
    std::cell::LazyCell::force(&*&raw const Debug_Map_7);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_8);
    std::cell::LazyCell::force(&*&raw const RunningAsDLL_9);
    std::cell::LazyCell::force(&*&raw const SidebarRedraws_10);
    std::cell::LazyCell::force(&*&raw const WindowList_11);
    std::cell::LazyCell::force(&*&raw const LastTheater_12);
    std::cell::LazyCell::force(&*&raw const TacticalCoord_13);
    std::cell::LazyCell::force(&*&raw const SpecialWeaponFile_14);
    std::cell::LazyCell::force(&*&raw const Session_17);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_15);
    std::cell::LazyCell::force(&*&raw const SpecialWeaponHelp_16);
    std::cell::LazyCell::force(&*&raw const SpeakCount_45);
    std::cell::LazyCell::force(&*&raw const SpeakLast_46);
    std::cell::LazyCell::force(&*&raw const SoundCount_47);
    std::cell::LazyCell::force(&*&raw const SoundLast_48);
    std::cell::LazyCell::force(&*&raw const ManualPlaceCount_49);
    std::cell::LazyCell::force(&*&raw const SetDefaultMouseCount_50);
    std::cell::LazyCell::force(&*&raw const SetDefaultMouseLast_51);
    std::cell::LazyCell::force(&*&raw const SetDefaultMouseLastHide_52);
    std::cell::LazyCell::force(&*&raw const UnselectAllCount_53);
    std::cell::LazyCell::force(&*&raw const CoordCellCount_54);
    std::cell::LazyCell::force(&*&raw const CoordCellLast_55);
    std::cell::LazyCell::force(&*&raw const ZoomedFlag_56);
    std::cell::LazyCell::force(&*&raw const SpyNextFlag_57);
    std::cell::LazyCell::force(&*&raw const SpyingFlag_58);
    std::cell::LazyCell::force(&*&raw const PlayerNamesFlag_59);
    std::cell::LazyCell::force(&*&raw const PlayerNamesCount_60);
    std::cell::LazyCell::force(&*&raw const PlayerNamesLast_61);
    std::cell::LazyCell::force(&*&raw const ZoomModeCount_62);
    std::cell::LazyCell::force(&*&raw const ZoomModeLast_63);
    std::cell::LazyCell::force(&*&raw const BStartCount_64);
    std::cell::LazyCell::force(&*&raw const BEndCount_65);
    std::cell::LazyCell::force(&*&raw const BenchLast_66);
    std::cell::LazyCell::force(&*&raw const IsZoomableFlag_67);
    std::cell::LazyCell::force(&*&raw const PowerOneTimeCount_68);
    std::cell::LazyCell::force(&*&raw const PowerInitClearCount_69);
    std::cell::LazyCell::force(&*&raw const PowerInitIOCount_70);
    std::cell::LazyCell::force(&*&raw const PowerInitTheaterCount_71);
    std::cell::LazyCell::force(&*&raw const PowerInitTheaterLast_72);
    std::cell::LazyCell::force(&*&raw const PowerDrawItCount_73);
    std::cell::LazyCell::force(&*&raw const PowerDrawItLast_74);
    std::cell::LazyCell::force(&*&raw const PowerAICount_75);
    std::cell::LazyCell::force(&*&raw const PowerRefreshCount_76);
    std::cell::LazyCell::force(&*&raw const FlagRedrawCount_77);
    std::cell::LazyCell::force(&*&raw const FlagRedrawLast_78);
    std::cell::LazyCell::force(&*&raw const AddButtonCount_79);
    std::cell::LazyCell::force(&*&raw const AddButtonLast_80);
    std::cell::LazyCell::force(&*&raw const RemoveButtonCount_81);
    std::cell::LazyCell::force(&*&raw const RemoveButtonLast_82);
    std::cell::LazyCell::force(&*&raw const ViewDimsCount_83);
    std::cell::LazyCell::force(&*&raw const ViewDimsLastX_84);
    std::cell::LazyCell::force(&*&raw const ViewDimsLastY_85);
    std::cell::LazyCell::force(&*&raw const ViewDimsLastW_86);
    std::cell::LazyCell::force(&*&raw const ViewDimsLastH_87);
    std::cell::LazyCell::force(&*&raw const HelpTextCount_88);
    std::cell::LazyCell::force(&*&raw const HelpTextLastText_89);
    std::cell::LazyCell::force(&*&raw const HelpTextLastX_90);
    std::cell::LazyCell::force(&*&raw const HelpTextLastY_91);
    std::cell::LazyCell::force(&*&raw const HelpTextLastColor_92);
    std::cell::LazyCell::force(&*&raw const HelpTextLastTry_93);
    std::cell::LazyCell::force(&*&raw const HelpTextLastStrSum_94);
    std::cell::LazyCell::force(&*&raw const HelpTextLastStrLen_95);
    std::cell::LazyCell::force(&*&raw const RepairModeCount_96);
    std::cell::LazyCell::force(&*&raw const RepairModeLast_97);
    std::cell::LazyCell::force(&*&raw const SellModeCount_98);
    std::cell::LazyCell::force(&*&raw const SellModeLast_99);
    std::cell::LazyCell::force(&*&raw const Stub_Gadget_Zap_Count_18);
    std::cell::LazyCell::force(&*&raw const Stub_Gadget_Flag_Redraw_Count_19);
    std::cell::LazyCell::force(&*&raw const Stub_Control_Action_Count_20);
    std::cell::LazyCell::force(&*&raw const Stub_Shape_Draw_Count_21);
    std::cell::LazyCell::force(&*&raw const Stub_Shape_Last_Data_22);
    std::cell::LazyCell::force(&*&raw const OverrideMouseCount_100);
    std::cell::LazyCell::force(&*&raw const OverrideMouseLast_101);
    std::cell::LazyCell::force(&*&raw const OverrideMouseLastHide_102);
    std::cell::LazyCell::force(&*&raw const SetCostCount_103);
    std::cell::LazyCell::force(&*&raw const SetCostLast_104);
    std::cell::LazyCell::force(&*&raw const SetCursorCount_105);
    std::cell::LazyCell::force(&*&raw const SetCursorLast_106);
    std::cell::LazyCell::force(&*&raw const DrawCount_107);
    std::cell::LazyCell::force(&*&raw const DrawLastShape_108);
    std::cell::LazyCell::force(&*&raw const DrawLastNum_109);
    std::cell::LazyCell::force(&*&raw const DrawLastX_110);
    std::cell::LazyCell::force(&*&raw const DrawLastY_111);
    std::cell::LazyCell::force(&*&raw const DrawLastWindow_112);
    std::cell::LazyCell::force(&*&raw const DrawLastFlags_113);
    std::cell::LazyCell::force(&*&raw const DrawLastHasRemap_114);
    std::cell::LazyCell::force(&*&raw const DrawLastHasTrans_115);
    std::cell::LazyCell::force(&*&raw const MFCDNames_116);
    std::cell::LazyCell::force(&*&raw const MFCDSlotCount_117);
    std::cell::LazyCell::force(&*&raw const MFCDCount_118);
    std::cell::LazyCell::force(&*&raw const MFCDLastLen_119);
    std::cell::LazyCell::force(&*&raw const MFCDLastChecksum_120);
    std::cell::LazyCell::force(&*&raw const TranslucentCount_121);
    std::cell::LazyCell::force(&*&raw const TranslucentLastCount_122);
    std::cell::LazyCell::force(&*&raw const TranslucentLastDestNonnull_123);
    std::cell::LazyCell::force(&*&raw const TranslucentLastCycleSum_124);
    std::cell::LazyCell::force(&*&raw const FadingCount_125);
    std::cell::LazyCell::force(&*&raw const FadingLastColor_126);
    std::cell::LazyCell::force(&*&raw const FadingLastFrac_127);
    std::cell::LazyCell::force(&*&raw const LockCount_128);
    std::cell::LazyCell::force(&*&raw const UnlockCount_129);
    std::cell::LazyCell::force(&*&raw const LockResult_130);
    std::cell::LazyCell::force(&*&raw const StubTech_131);
    std::cell::LazyCell::force(&*&raw const StubTechPresent_132);
    std::cell::LazyCell::force(&*&raw const StubTechCanBuild_133);
    std::cell::LazyCell::force(&*&raw const StubFactory_134);
    std::cell::LazyCell::force(&*&raw const StubFactoryPresent_135);
    std::cell::LazyCell::force(&*&raw const StubHackPrevented_136);
    std::cell::LazyCell::force(&*&raw const StubBuilder_137);
    std::cell::LazyCell::force(&*&raw const StubBuilderPresent_138);
    std::cell::LazyCell::force(&*&raw const FactoryPool_139);
    std::cell::LazyCell::force(&*&raw const StubScheme_140);
    std::cell::LazyCell::force(&*&raw const PipShapes_24);
    std::cell::LazyCell::force(&*&raw const Factories_23);
    std::cell::LazyCell::force(&*&raw const OutList_25);
    std::cell::LazyCell::force(&*&raw const SeenBuff_27);
    std::cell::LazyCell::force(&*&raw const LogicPage_26);
    std::cell::LazyCell::force(&*&raw const OtherPage_141);
    std::cell::LazyCell::force(&*&raw const OriginalPalette_28);
    std::cell::LazyCell::force(&*&raw const GamePalette_29);
    std::cell::LazyCell::force(&*&raw const Map_44);
    std::cell::LazyCell::force(&*&raw const StubIOBuffer_157);
    std::cell::LazyCell::force(&*&raw const StubIOLen_158);
    std::cell::LazyCell::force(&*&raw const SidebarShape_30);
    std::cell::LazyCell::force(&*&raw const SidebarMiddleShape_31);
    std::cell::LazyCell::force(&*&raw const SidebarBottomShape_32);
    std::cell::LazyCell::force(&*&raw const ClockTranslucentTable_43);
    std::cell::LazyCell::force(&*&raw const Background_36);
    std::cell::LazyCell::force(&*&raw const Repair_33);
    std::cell::LazyCell::force(&*&raw const Upgrade_34);
    std::cell::LazyCell::force(&*&raw const Zoom_35);
    std::cell::LazyCell::force(&*&raw const UpButton_40);
    std::cell::LazyCell::force(&*&raw const DownButton_41);
    std::cell::LazyCell::force(&*&raw const SelectButton_42);
    std::cell::LazyCell::force(&*&raw const LogoShapes_37);
    std::cell::LazyCell::force(&*&raw const ClockShapes_38);
    std::cell::LazyCell::force(&*&raw const SpecialShapes_39);
}
