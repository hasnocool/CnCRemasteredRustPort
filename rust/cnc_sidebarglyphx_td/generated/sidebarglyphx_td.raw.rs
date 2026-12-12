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
pub struct ControlClass {
    pub ID: u32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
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
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).Flags).write(flags);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write((if (sticky != 0) { 1 } else { 0 } as u32));
        (&raw mut (*this).IsDisabled).write(0_u32);
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).X).write(0);
        (&raw mut (*this).Y).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
    }
}
impl DefaultConstructibleUnsafe for ControlClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).X).write(0);
        (&raw mut (*this).Y).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
    }
}
impl Default for ControlClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ControlClass = <ControlClass>::zero_init();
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
        (&raw mut (*this).Stage).write(0_i32);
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
pub type SidebarGlyphxClass_SideBarClassEnums = u32;
pub const SidebarGlyphxClass_SideBarClassEnums_COLUMNS: SidebarGlyphxClass_SideBarClassEnums = 2;
pub type SidebarGlyphxClass_StripClass_SideBarGeneralEnums = u32;
pub const SidebarGlyphxClass_StripClass_SideBarGeneralEnums_MAX_BUILDABLES:
    SidebarGlyphxClass_StripClass_SideBarGeneralEnums = 30;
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
struct SidebarGlyphxClass_StripClass_SelectClass {
    pub Strip: *mut SidebarGlyphxClass_StripClass,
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
pub struct SidebarGlyphxClass_StripClass_BuildType {
    pub BuildableID: i32,
    pub BuildableType: RTTIType,
    pub Factory: i32,
    pub BuildableViaCapture: bool,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct SidebarGlyphxClass_StripClass {
    pub ParentSidebar: *mut SidebarGlyphxClass,
    pub ID: i32,
    pub IsBuilding: u32,
    pub BuildableCount: i32,
    pub Buildables: [SidebarGlyphxClass_StripClass_BuildType; 30],
}
impl SidebarGlyphxClass_StripClass {
    pub unsafe fn Set_Parent_Sidebar(this: *mut Self, mut parent: *mut SidebarGlyphxClass) {
        (*this).ParentSidebar = parent;
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct SidebarGlyphxClass {
    pub Column: [SidebarGlyphxClass_StripClass; 2],
    SidebarPlayerPtr: *mut HouseClass,
}
pub static mut Debug_Map_0: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ScenarioInit_1: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SpeakCount_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SpeakLast_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut ManualPlaceCount_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubTech_8: std::cell::LazyCell<TechnoTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut StubTechPresent_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubTechCanBuild_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubFactory_11: std::cell::LazyCell<FactoryClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: FactoryClass = <FactoryClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut StubFactoryPresent_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubHackPrevented_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubBuilder_14: std::cell::LazyCell<BuildingClass> =
    std::cell::LazyCell::new(|| unsafe { <BuildingClass>::default() });
pub static mut StubBuilderPresent_15: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut FactoryPool_16: std::cell::LazyCell<[FactoryClass; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: FactoryClass = <FactoryClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut StubContext_17: std::cell::LazyCell<*mut SidebarGlyphxClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut StubScheme_18: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { RemapControlType { Color: 7 } });
pub static mut StubIOBuffer_19: std::cell::LazyCell<[u8; 16384]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 16384] });
pub static mut StubIOLen_20: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubPipePutCount_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubPipeLastLen_22: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubStrawGetCount_23: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubStrawLastLen_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PipShapes_3: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { (152109056_u32 as *const ::libc::c_void) });
pub static mut Factories_2: std::cell::LazyCell<FactoryListClass> =
    std::cell::LazyCell::new(|| unsafe { <FactoryListClass>::default() });
pub static mut OutList_4: std::cell::LazyCell<EventListClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: EventListClass = <EventListClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub unsafe fn Speak_25(mut vox: VoxType) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakLast_6)) = (vox as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakCount_5)).postfix_inc();
}
impl ControlClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubScheme_18))
            as *mut RemapControlType);
    }
}
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut buf: *mut ::libc::c_void, mut len: i32) -> i32 {
        let mut n: i32 = len;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubStrawGetCount_23)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubStrawLastLen_24)) = len;
        if ((n) > (*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOLen_20))) {
            n = (*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOLen_20));
        }
        if ((n) > (0)) && (!(buf).is_null()) {
            {
                let mut __tmp_0 = { (n as usize) };
                if __tmp_0 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOBuffer_19))
                            .as_mut_ptr() as *const ::libc::c_void),
                        buf,
                        __tmp_0,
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubPipePutCount_21)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubPipeLastLen_22)) = len;
        if ((n) > (::std::mem::size_of::<[u8; 16384]>() as i32)) {
            n = (::std::mem::size_of::<[u8; 16384]>() as i32);
        }
        if ((n) > (0)) && (!(buf).is_null()) {
            {
                let mut __tmp_1 = { (n as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        buf,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOBuffer_19))
                            .as_mut_ptr() as *mut ::libc::c_void),
                        __tmp_1,
                    )
                }
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOBuffer_19)).as_mut_ptr()
                    as *mut ::libc::c_void)
            };
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOLen_20)) = n;
    }
}
pub unsafe fn Read_Object_26(
    mut ptr: *mut ::libc::c_void,
    mut class_size: i32,
    file: *mut FileClass,
    mut has_vtable: bool,
) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubStrawGetCount_23)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubStrawLastLen_24)) = class_size;
    let mut n: i32 = class_size;
    if ((n) > (*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOLen_20))) {
        n = (*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOLen_20));
    }
    if ((n) > (0)) && (!(ptr).is_null()) {
        {
            let mut __tmp_2 = { (n as usize) };
            if __tmp_2 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOBuffer_19)).as_mut_ptr()
                        as *const ::libc::c_void),
                    ptr,
                    __tmp_2,
                )
            }
            ptr
        };
    }
    return ((n) == (class_size));
}
pub unsafe fn Write_Object_27(
    mut ptr: *mut ::libc::c_void,
    mut class_size: i32,
    file: *mut FileClass,
) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubPipePutCount_21)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubPipeLastLen_22)) = class_size;
    let mut n: i32 = class_size;
    if ((n) > (::std::mem::size_of::<[u8; 16384]>() as i32)) {
        n = (::std::mem::size_of::<[u8; 16384]>() as i32);
    }
    if ((n) > (0)) && (!(ptr).is_null()) {
        {
            let mut __tmp_3 = { (ptr).cast_const() };
            let mut __tmp_4 = { (n as usize) };
            if __tmp_4 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_3,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOBuffer_19)).as_mut_ptr()
                        as *mut ::libc::c_void),
                    __tmp_4,
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOBuffer_19)).as_mut_ptr()
                as *mut ::libc::c_void)
        };
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOLen_20)) = n;
    return (true);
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubBuilderPresent_15)) != 0) {
            return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubBuilder_14))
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
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FactoryPool_16))[(id) as usize]
            as *mut FactoryClass);
    }
}
impl TechnoTypeClass {
    pub unsafe fn Who_Can_Build_Me(
        this: *const Self,
        mut a: bool,
        mut b: bool,
        mut house: HousesType,
    ) -> *mut ::libc::c_void {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechCanBuild_10)) != 0) {
            return ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTech_8))
                as *mut TechnoTypeClass) as *mut ::libc::c_void);
        }
        return std::ptr::null_mut();
    }
}
pub unsafe fn Fetch_Techno_Type_28(mut type_: RTTIType, mut id: i32) -> *const TechnoTypeClass {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechPresent_9)) != 0) {
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTech_8))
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
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut init_31))[(idx) as usize] != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut types_30))[(idx) as usize].House =
                house;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut houses_29))[(idx) as usize].Class =
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut types_30))[(idx) as usize]
                    as *mut HouseTypeStub);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut init_31))[(idx) as usize] = 1;
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut houses_29))[(idx) as usize]
            as *mut HouseClass);
    }
}
static mut houses_29: std::cell::LazyCell<[HouseClass; 16]> = std::cell::LazyCell::new(|| unsafe {
    std::array::from_fn::<_, 16, _>(|_| {
        let mut __v: HouseClass = <HouseClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    })
});
static mut types_30: std::cell::LazyCell<[HouseTypeStub; 16]> =
    std::cell::LazyCell::new(|| unsafe { [<HouseTypeStub>::default(); 16] });
static mut init_31: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
impl HouseClass {
    pub unsafe fn Remap_Table(this: *mut Self, mut a: bool, mut remap: i32) -> *mut ::libc::c_void {
        return ((((65536) + (remap)) as u32) as *mut ::libc::c_void);
    }
}
impl HouseClass {
    pub unsafe fn Fetch_Factory(this: *mut Self, mut type_: RTTIType) -> *mut FactoryClass {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubFactoryPresent_12)) != 0) {
            return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubFactory_11))
                as *mut FactoryClass);
        }
        return std::ptr::null_mut();
    }
}
impl HouseClass {
    pub unsafe fn Is_Hack_Prevented(this: *mut Self, mut type_: RTTIType, mut id: i32) -> bool {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubHackPrevented_13)) != (0));
    }
}
impl HouseClass {
    pub unsafe fn Manual_Place(
        this: *mut Self,
        mut builder: *mut BuildingClass,
        mut pending: *mut BuildingClass,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ManualPlaceCount_7)).postfix_inc();
    }
}
impl EventListClass {
    pub unsafe fn Add(this: *mut Self, ev: *const EventClass) {
        (*this).Last = (*ev);
        (*this).Count.postfix_inc();
    }
}
pub unsafe fn Get_Current_Context_Sidebar_32(
    mut player_ptr: *mut HouseClass,
) -> *mut SidebarGlyphxClass {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubContext_17));
}
pub unsafe fn Stub_Set_Tech_Present_33(mut present: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechPresent_9)) = present;
}
pub unsafe fn Stub_Set_Tech_Can_Build_34(mut can: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechCanBuild_10)) = can;
}
pub unsafe fn Stub_Set_Tech_Remap_35(mut remap: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTech_8)).Remap = remap;
}
pub unsafe fn Stub_Set_Tech_Cost_36(mut cost: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTech_8)).Cost = cost;
}
pub unsafe fn Stub_Set_Tech_Cameo_37(mut cameo: *const ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTech_8)).CameoData = cameo;
}
pub unsafe fn Stub_Set_Factory_Present_38(mut present: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubFactoryPresent_12)) = present;
}
pub unsafe fn Stub_Set_Hack_Prevented_39(mut prevented: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubHackPrevented_13)) = prevented;
}
pub unsafe fn Stub_Set_Builder_Present_40(mut present: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubBuilderPresent_15)) = present;
}
pub unsafe fn Stub_Set_Context_Sidebar_41(mut sidebar: *mut SidebarGlyphxClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubContext_17)) = sidebar;
}
pub unsafe fn Stub_Reset_Recorders_42() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakCount_5)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakLast_6)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ManualPlaceCount_7)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubFactoryPresent_12)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubHackPrevented_13)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubBuilderPresent_15)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechPresent_9)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTechCanBuild_10)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubContext_17)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubIOLen_20)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubPipePutCount_21)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubPipeLastLen_22)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubStrawGetCount_23)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubStrawLastLen_24)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_4)).Count = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_4)).Last = {
        let mut __v: EventClass = <EventClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FactoryPool_16))[(i) as usize] = {
                    let mut __v: FactoryClass = <FactoryClass>::zero_init();
                    DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                    __v
                };
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubFactory_11)) = {
        let mut __v: FactoryClass = <FactoryClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    };
}
pub unsafe fn Stub_Speak_Count_43() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakCount_5));
}
pub unsafe fn Stub_Speak_Last_44() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SpeakLast_6));
}
pub unsafe fn Stub_Event_Count_45() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_4)).Count);
}
pub unsafe fn Stub_Event_Last_Type_46() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_4))
        .Last
        .Type);
}
pub unsafe fn Stub_Event_Last_ID_47() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_4))
        .Last
        .ID);
}
pub unsafe fn Stub_Event_Last_Param_48() -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_4))
        .Last
        .Param);
}
pub unsafe fn Stub_Manual_Place_Count_49() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ManualPlaceCount_7));
}
pub unsafe fn Stub_Pipe_Put_Count_50() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubPipePutCount_21));
}
pub unsafe fn Stub_Pipe_Last_Len_51() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubPipeLastLen_22));
}
pub unsafe fn Stub_Straw_Get_Count_52() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubStrawGetCount_23));
}
pub unsafe fn Stub_Straw_Last_Len_53() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubStrawLastLen_24));
}
impl DefaultConstructibleUnsafe for SidebarGlyphxClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Column).write(std::array::from_fn::<_, 2, _>(|_| {
            let mut __v: SidebarGlyphxClass_StripClass =
                <SidebarGlyphxClass_StripClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).SidebarPlayerPtr).write(std::ptr::null_mut());
    }
}
impl SidebarGlyphxClass {
    pub unsafe fn Init_Clear(this: *mut Self, mut player_ptr: *mut HouseClass) {
        (*this).SidebarPlayerPtr = player_ptr;
        (unsafe {
            let _parent: *mut SidebarGlyphxClass = this;
            SidebarGlyphxClass_StripClass::Set_Parent_Sidebar(
                &raw mut (*this).Column[(0) as usize],
                _parent,
            )
        });
        (unsafe {
            let _parent: *mut SidebarGlyphxClass = this;
            SidebarGlyphxClass_StripClass::Set_Parent_Sidebar(
                &raw mut (*this).Column[(1) as usize],
                _parent,
            )
        });
        (unsafe {
            SidebarGlyphxClass_StripClass::Init_Clear(&raw mut (*this).Column[(0) as usize])
        });
        (unsafe {
            SidebarGlyphxClass_StripClass::Init_Clear(&raw mut (*this).Column[(1) as usize])
        });
    }
}
impl SidebarGlyphxClass {
    pub unsafe fn Init_IO(this: *mut Self) {}
}
impl SidebarGlyphxClass {
    unsafe fn Which_Column(this: *mut Self, mut type_: RTTIType) -> i32 {
        if ((type_ as i32) == (RTTIType_RTTI_BUILDINGTYPE as i32))
            || ((type_ as i32) == (RTTIType_RTTI_BUILDING as i32))
        {
            return (0);
        }
        return (1);
    }
}
impl SidebarGlyphxClass {
    pub unsafe fn Factory_Link(
        this: *mut Self,
        mut factory: i32,
        mut type_: RTTIType,
        mut id: i32,
    ) -> bool {
        return (unsafe {
            let _type_: RTTIType = type_;
            SidebarGlyphxClass_StripClass::Factory_Link(
                &raw mut (*this).Column
                    [(unsafe { SidebarGlyphxClass::Which_Column(this, type_) }) as usize],
                factory,
                _type_,
                id,
            )
        });
    }
}
impl SidebarGlyphxClass {
    pub unsafe fn Add(
        this: *mut Self,
        mut type_: RTTIType,
        mut id: i32,
        mut via_capture: bool,
    ) -> bool {
        let mut column: i32 = 0_i32;
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_0)) {
            column = (unsafe { SidebarGlyphxClass::Which_Column(this, type_) });
            if (unsafe {
                SidebarGlyphxClass_StripClass::Add(
                    &raw mut (*this).Column[(column) as usize],
                    type_,
                    id,
                    via_capture,
                )
            }) {
                return (true);
            }
            return (false);
        }
        return (false);
    }
}
impl SidebarGlyphxClass {
    pub unsafe fn AI(this: *mut Self, input: *mut KeyNumType, mut x: i32, mut y: i32) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_0)) {
            (unsafe {
                SidebarGlyphxClass_StripClass::AI(
                    &raw mut (*this).Column[(0) as usize],
                    input,
                    x,
                    y,
                )
            });
            (unsafe {
                SidebarGlyphxClass_StripClass::AI(
                    &raw mut (*this).Column[(1) as usize],
                    input,
                    x,
                    y,
                )
            });
        }
    }
}
impl SidebarGlyphxClass {
    pub unsafe fn Recalc(this: *mut Self) {
        (unsafe { SidebarGlyphxClass_StripClass::Recalc(&raw mut (*this).Column[(0) as usize]) });
        (unsafe { SidebarGlyphxClass_StripClass::Recalc(&raw mut (*this).Column[(1) as usize]) });
    }
}
impl SidebarGlyphxClass_StripClass {
    pub unsafe fn Init_Clear(this: *mut Self) {
        (*this).IsBuilding = (false as u32);
        (*this).BuildableCount = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (SidebarGlyphxClass_StripClass_SideBarGeneralEnums_MAX_BUILDABLES as i32))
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
impl SidebarGlyphxClass_StripClass {
    pub unsafe fn Add(
        this: *mut Self,
        mut type_: RTTIType,
        mut id: i32,
        mut via_capture: bool,
    ) -> bool {
        if (((*this).BuildableCount)
            <= (SidebarGlyphxClass_StripClass_SideBarGeneralEnums_MAX_BUILDABLES as i32))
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
            if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_1)))
                && ((type_ as i32) != (RTTIType_RTTI_SPECIAL as i32))
            {
                (unsafe { Speak_25(VoxType_VOX_NEW_CONSTRUCT) });
            }
            (*this).Buildables[((*this).BuildableCount) as usize].BuildableType = type_;
            (*this).Buildables[((*this).BuildableCount) as usize].BuildableID = id;
            (*this).Buildables[((*this).BuildableCount) as usize].Factory = -1_i32;
            (*this).Buildables[((*this).BuildableCount) as usize].BuildableViaCapture = via_capture;
            (*this).BuildableCount.postfix_inc();
            return (true);
        }
        return (false);
    }
}
impl SidebarGlyphxClass_StripClass {
    pub unsafe fn AI(this: *mut Self, input: *mut KeyNumType, mut _a1: i32, mut _a2: i32) -> bool {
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
                                        &mut *&raw mut Factories_2,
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
                                if (unsafe {
                                    FactoryClass::Has_Completed(
                                        &raw const (*(factory).cast_const()),
                                    )
                                }) {
                                    let mut pending: *mut TechnoClass =
                                        (unsafe { FactoryClass::Get_Object(&raw mut (*factory)) });
                                    if !(pending).is_null() {
                                        'switch: {
                                            match {
                                                ((unsafe {
                                                    TechnoClass::What_Am_I(
                                                        &raw const (*(pending).cast_const()),
                                                    )
                                                })
                                                    as i32)
                                            } {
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
                                                        EventListClass :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_4)) , & mut _ev , )
                                                    });
                                                    if !(unsafe {
                                                        FactoryClass::Is_Blocked(
                                                            &raw const (*(factory).cast_const()),
                                                        )
                                                    }) {
                                                        (unsafe {
                                                            Speak_25(VoxType_VOX_UNIT_READY)
                                                        });
                                                    }
                                                    break 'switch;
                                                }
                                                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                                                    if !(unsafe {
                                                        FactoryClass::Is_Blocked(
                                                            &raw const (*(factory).cast_const()),
                                                        )
                                                    }) {
                                                        (unsafe {
                                                            Speak_25(VoxType_VOX_CONSTRUCTION)
                                                        });
                                                    }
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
                                                        EventListClass :: Add ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OutList_4)) , & mut _ev , )
                                                    });
                                                    if !(unsafe {
                                                        FactoryClass::Is_Blocked(
                                                            &raw const (*(factory).cast_const()),
                                                        )
                                                    }) {
                                                        (unsafe {
                                                            Speak_25(VoxType_VOX_UNIT_READY)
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
        return (false);
    }
}
impl SidebarGlyphxClass_StripClass {
    pub unsafe fn Recalc(this: *mut Self) -> bool {
        let mut ok: i32 = 0_i32;
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_0))
            || (!((*this).BuildableCount != 0))
        {
            return (false);
        }
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).BuildableCount)) {
                'for_body: {
                    let mut tech: *const TechnoTypeClass = (unsafe {
                        let _type_: RTTIType = (*this).Buildables[(index) as usize].BuildableType;
                        let _id: i32 = (*this).Buildables[(index) as usize].BuildableID;
                        Fetch_Techno_Type_28(_type_, _id)
                    });
                    if !(tech).is_null() {
                        ok = ((!((unsafe {
                            TechnoTypeClass::Who_Can_Build_Me(
                                &raw const (*tech),
                                true,
                                false,
                                (*(*(*(*this).ParentSidebar).SidebarPlayerPtr).Class).House,
                            )
                        })
                        .is_null())) as i32);
                    } else {
                        'switch: {
                            match { (*this).Buildables[(index) as usize].BuildableID } {
                                __v if __v == (SpecialWeaponType_SPC_ION_CANNON as i32) => {
                                    ok = ((unsafe {
                                        SuperWeaponStubClass::Is_Present(
                                            &raw const (*(*(*this).ParentSidebar).SidebarPlayerPtr)
                                                .IonCannon,
                                        )
                                    }) as i32);
                                    break 'switch;
                                }
                                __v if __v == (SpecialWeaponType_SPC_NUCLEAR_BOMB as i32) => {
                                    ok = ((unsafe {
                                        SuperWeaponStubClass::Is_Present(
                                            &raw const (*(*(*this).ParentSidebar).SidebarPlayerPtr)
                                                .NukeStrike,
                                        )
                                    }) as i32);
                                    break 'switch;
                                }
                                __v if __v == (SpecialWeaponType_SPC_AIR_STRIKE as i32) => {
                                    ok = ((unsafe {
                                        SuperWeaponStubClass::Is_Present(
                                            &raw const (*(*(*this).ParentSidebar).SidebarPlayerPtr)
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
                                let mut __tmp_0 = {
                                    ((&mut (*this).Buildables[(index) as usize]
                                        as *mut SidebarGlyphxClass_StripClass_BuildType)
                                        as *mut ::libc::c_void)
                                };
                                let mut __tmp_1 = {
                                    ((&mut (*this).Buildables[((index) + (1)) as usize]
                                        as *mut SidebarGlyphxClass_StripClass_BuildType)
                                        as *const ::libc::c_void)
                                };
                                let mut __tmp_2 = {
                                    (::std::mem::size_of::<SidebarGlyphxClass_StripClass_BuildType>(
                                    ) as usize)
                                        .wrapping_mul(
                                            (((((*this).BuildableCount) - (index)) - (1)) as usize),
                                        )
                                };
                                if __tmp_2 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
                                }
                                __tmp_0
                            };
                        }
                        (*this).BuildableCount.postfix_dec();
                        index.postfix_dec();
                        (*this).Buildables[((*this).BuildableCount) as usize].BuildableID = 0;
                        (*this).Buildables[((*this).BuildableCount) as usize].BuildableType =
                            RTTIType_RTTI_NONE;
                        (*this).Buildables[((*this).BuildableCount) as usize].Factory = -1_i32;
                        (*this).Buildables[((*this).BuildableCount) as usize].BuildableViaCapture =
                            false;
                    }
                }
                index.postfix_inc();
            }
        }
        return (false);
    }
}
impl SidebarGlyphxClass_StripClass {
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
                        return (true);
                    }
                }
                index.postfix_inc();
            }
        }
        return (false);
    }
}
impl SidebarGlyphxClass {
    pub unsafe fn Abandon_Production(
        this: *mut Self,
        mut type_: RTTIType,
        mut factory: i32,
    ) -> bool {
        return (unsafe {
            SidebarGlyphxClass_StripClass::Abandon_Production(
                &raw mut (*this).Column
                    [(unsafe { SidebarGlyphxClass::Which_Column(this, type_) }) as usize],
                factory,
            )
        });
    }
}
impl SidebarGlyphxClass_StripClass {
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
                                            &mut *&raw mut Factories_2,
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
        if noprod {
            (*this).IsBuilding = (false as u32);
        }
        return (abandon);
    }
}
impl SidebarGlyphxClass {
    pub unsafe fn Code_Pointers(this: *mut Self) {
        if !((*this).SidebarPlayerPtr).is_null() {
            ((*this).SidebarPlayerPtr) =
                ((*(*(*this).SidebarPlayerPtr).Class).House as *mut HouseClass);
        } else {
            ((*this).SidebarPlayerPtr) = (HousesType_HOUSE_NONE as *mut HouseClass);
        }
    }
}
impl SidebarGlyphxClass {
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        if (((*((&mut (*this).SidebarPlayerPtr as *mut *mut HouseClass) as *mut HousesType))
            as i32)
            == (HousesType_HOUSE_NONE as i32))
        {
            (*this).SidebarPlayerPtr = std::ptr::null_mut();
        } else {
            ((*this).SidebarPlayerPtr) = (unsafe {
                HouseClass::As_Pointer(
                    (*((&mut (*this).SidebarPlayerPtr as *mut *mut HouseClass) as *mut HousesType)),
                )
            });
        }
    }
}
impl SidebarGlyphxClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        {
            let __p: *mut SidebarGlyphxClass =
                Box::leak(Box::new(<SidebarGlyphxClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        let mut ok: bool = (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<SidebarGlyphxClass>() as i32);
            Read_Object_26(_ptr, _class_size, file, false)
        });
        (unsafe {
            let _parent: *mut SidebarGlyphxClass = this;
            SidebarGlyphxClass_StripClass::Set_Parent_Sidebar(
                &raw mut (*this).Column[(0) as usize],
                _parent,
            )
        });
        (unsafe {
            let _parent: *mut SidebarGlyphxClass = this;
            SidebarGlyphxClass_StripClass::Set_Parent_Sidebar(
                &raw mut (*this).Column[(1) as usize],
                _parent,
            )
        });
        return ok;
    }
}
impl SidebarGlyphxClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        return (unsafe {
            let _ptr: *mut ::libc::c_void = (this as *mut ::libc::c_void);
            let _class_size: i32 = (::std::mem::size_of::<SidebarGlyphxClass>() as i32);
            Write_Object_27(_ptr, _class_size, file)
        });
    }
}
pub unsafe fn Sidebar_Glyphx_Init_Clear_54(mut player_ptr: *mut HouseClass) {
    let mut sidebar: *mut SidebarGlyphxClass =
        (unsafe { Get_Current_Context_Sidebar_32(player_ptr) });
    if !(sidebar).is_null() {
        (unsafe { SidebarGlyphxClass::Init_Clear(&raw mut (*sidebar), player_ptr) });
    }
}
pub unsafe fn Sidebar_Glyphx_Init_IO_55(mut player_ptr: *mut HouseClass) {
    let mut sidebar: *mut SidebarGlyphxClass =
        (unsafe { Get_Current_Context_Sidebar_32(player_ptr) });
    if !(sidebar).is_null() {
        (unsafe { SidebarGlyphxClass::Init_IO(&raw mut (*sidebar)) });
    }
}
pub unsafe fn Sidebar_Glyphx_Abandon_Production_56(
    mut type_: RTTIType,
    mut factory: i32,
    mut player_ptr: *mut HouseClass,
) -> bool {
    let mut sidebar: *mut SidebarGlyphxClass =
        (unsafe { Get_Current_Context_Sidebar_32(player_ptr) });
    if !(sidebar).is_null() {
        return (unsafe {
            SidebarGlyphxClass::Abandon_Production(&raw mut (*sidebar), type_, factory)
        });
    }
    return false;
}
pub unsafe fn Sidebar_Glyphx_Add_57(
    mut type_: RTTIType,
    mut id: i32,
    mut player_ptr: *mut HouseClass,
    mut via_capture: bool,
) -> bool {
    let mut sidebar: *mut SidebarGlyphxClass =
        (unsafe { Get_Current_Context_Sidebar_32(player_ptr) });
    if !(sidebar).is_null() {
        return (unsafe { SidebarGlyphxClass::Add(&raw mut (*sidebar), type_, id, via_capture) });
    }
    return false;
}
pub unsafe fn Sidebar_Glyphx_Recalc_58(mut player_ptr: *mut HouseClass) {
    let mut sidebar: *mut SidebarGlyphxClass =
        (unsafe { Get_Current_Context_Sidebar_32(player_ptr) });
    if !(sidebar).is_null() {
        (unsafe { SidebarGlyphxClass::Recalc(&raw mut (*sidebar)) });
    }
}
pub unsafe fn Sidebar_Glyphx_AI_59(mut player_ptr: *mut HouseClass, input: *mut KeyNumType) {
    let mut sidebar: *mut SidebarGlyphxClass =
        (unsafe { Get_Current_Context_Sidebar_32(player_ptr) });
    if !(sidebar).is_null() {
        (unsafe { SidebarGlyphxClass::AI(&raw mut (*sidebar), input, 0, 0) });
    }
}
pub unsafe fn Sidebar_Glyphx_Factory_Link_60(
    mut factory: i32,
    mut type_: RTTIType,
    mut id: i32,
    mut player_ptr: *mut HouseClass,
) -> bool {
    let mut sidebar: *mut SidebarGlyphxClass =
        (unsafe { Get_Current_Context_Sidebar_32(player_ptr) });
    if !(sidebar).is_null() {
        return (unsafe {
            SidebarGlyphxClass::Factory_Link(&raw mut (*sidebar), factory, type_, id)
        });
    }
    return false;
}
pub unsafe fn Sidebar_Glyphx_Save_61(
    file: *mut FileClass,
    mut sidebar: *mut SidebarGlyphxClass,
) -> bool {
    if !(sidebar).is_null() {
        return (unsafe { SidebarGlyphxClass::Save(&raw mut (*sidebar), file) });
    }
    return false;
}
pub unsafe fn Sidebar_Glyphx_Load_62(
    file: *mut FileClass,
    mut sidebar: *mut SidebarGlyphxClass,
) -> bool {
    if !(sidebar).is_null() {
        return (unsafe { SidebarGlyphxClass::Load(&raw mut (*sidebar), file) });
    }
    return false;
}
pub unsafe fn Sidebar_Glyphx_Code_Pointers_63(mut sidebar: *mut SidebarGlyphxClass) {
    if !(sidebar).is_null() {
        (unsafe { SidebarGlyphxClass::Code_Pointers(&raw mut (*sidebar)) });
    }
}
pub unsafe fn Sidebar_Glyphx_Decode_Pointers_64(mut sidebar: *mut SidebarGlyphxClass) {
    if !(sidebar).is_null() {
        (unsafe { SidebarGlyphxClass::Decode_Pointers(&raw mut (*sidebar)) });
    }
}
impl DefaultConstructibleUnsafe for SidebarGlyphxClass_StripClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("SidebarGlyphxClass_StripClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for SidebarGlyphxClass_StripClass_SelectClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!(
            "SidebarGlyphxClass_StripClass_SelectClass::default_constructor is never defined"
        )
    }
}
unsafe impl ControlClass for SidebarGlyphxClass_StripClass_SelectClass {}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Debug_Map_0);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_1);
    std::cell::LazyCell::force(&*&raw const SpeakCount_5);
    std::cell::LazyCell::force(&*&raw const SpeakLast_6);
    std::cell::LazyCell::force(&*&raw const ManualPlaceCount_7);
    std::cell::LazyCell::force(&*&raw const StubTech_8);
    std::cell::LazyCell::force(&*&raw const StubTechPresent_9);
    std::cell::LazyCell::force(&*&raw const StubTechCanBuild_10);
    std::cell::LazyCell::force(&*&raw const StubFactory_11);
    std::cell::LazyCell::force(&*&raw const StubFactoryPresent_12);
    std::cell::LazyCell::force(&*&raw const StubHackPrevented_13);
    std::cell::LazyCell::force(&*&raw const StubBuilder_14);
    std::cell::LazyCell::force(&*&raw const StubBuilderPresent_15);
    std::cell::LazyCell::force(&*&raw const FactoryPool_16);
    std::cell::LazyCell::force(&*&raw const StubContext_17);
    std::cell::LazyCell::force(&*&raw const StubScheme_18);
    std::cell::LazyCell::force(&*&raw const StubIOBuffer_19);
    std::cell::LazyCell::force(&*&raw const StubIOLen_20);
    std::cell::LazyCell::force(&*&raw const StubPipePutCount_21);
    std::cell::LazyCell::force(&*&raw const StubPipeLastLen_22);
    std::cell::LazyCell::force(&*&raw const StubStrawGetCount_23);
    std::cell::LazyCell::force(&*&raw const StubStrawLastLen_24);
    std::cell::LazyCell::force(&*&raw const PipShapes_3);
    std::cell::LazyCell::force(&*&raw const Factories_2);
    std::cell::LazyCell::force(&*&raw const OutList_4);
}
