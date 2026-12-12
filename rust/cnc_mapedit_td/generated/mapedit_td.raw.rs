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
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn KN_To_KA_0(mut kn: i32) -> i32 {
    return kn;
}
pub unsafe fn KN_To_Facing_1(mut kn: i32) -> i32 {
    return kn;
}
pub unsafe fn Lepton_To_Pixel_2(mut lepton: i32) -> i32 {
    return (((((lepton) * (24)) + ((256) / (2)))
        - (if ((lepton) < (0)) { ((256) - (1)) } else { 0 }))
        / (256));
}
pub unsafe fn Fixed_To_Cardinal_3(mut base: u32, mut fixed: u32) -> u32 {
    let mut r: u32 = ((base).wrapping_mul(fixed)).wrapping_add(128_u32);
    if (((r) & (4278190080_u32)) != 0) {
        r = 16777215_u32;
    }
    return ((r) >> (8));
}
pub unsafe fn XY_Coord_4(mut x: i16, mut y: i16) -> i32 {
    return (((((y as u16) as i32) << (16)) | ((x as u16) as i32)) as i32);
}
pub unsafe fn Coord_X_5(mut coord: i32) -> i16 {
    return ((((coord) & (65535)) as i16) as i16);
}
pub unsafe fn Coord_Y_6(mut coord: i32) -> i16 {
    return (((((coord) >> (16)) & (65535)) as i16) as i16);
}
pub unsafe fn XY_Cell_7(mut x: i32, mut y: i32) -> i32 {
    return ((((x) & (255)) | (((y) & (255)) << (8))) as i32);
}
pub unsafe fn Cell_X_8(mut cell: i32) -> i32 {
    return ((cell) & (255));
}
pub unsafe fn Cell_Y_9(mut cell: i32) -> i32 {
    return (((cell) >> (8)) & (255));
}
pub unsafe fn Cell_To_Lepton_10(mut cell_distance: i32) -> i16 {
    return ((((cell_distance) & (255)) << (8)) as i16);
}
pub unsafe fn Lepton_To_Cell_11(mut lepton_distance: i16) -> i32 {
    let mut cell: i32 = (((lepton_distance as i32) >> (8)) & (255));
    if (((lepton_distance as i32) & (255)) >= ((256) / (2))) {
        cell.postfix_inc();
    }
    return cell;
}
pub unsafe fn Coord_XCell_12(mut coord: i32) -> i32 {
    return (((((unsafe { Coord_X_5(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_YCell_13(mut coord: i32) -> i32 {
    return (((((unsafe { Coord_Y_6(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_Cell_14(mut coord: i32) -> i32 {
    return (unsafe {
        let _x: i32 = (unsafe { Coord_XCell_12(coord) });
        let _y: i32 = (unsafe { Coord_YCell_13(coord) });
        XY_Cell_7(_x, _y)
    });
}
pub unsafe fn Cell_Coord_15(mut cell: i32) -> i32 {
    return (unsafe {
        let _x: i16 = ((((unsafe { Cell_X_8(cell) }) << (8)) + ((256) / (2))) as i16);
        let _y: i16 = ((((unsafe { Cell_Y_9(cell) }) << (8)) + ((256) / (2))) as i16);
        XY_Coord_4(_x, _y)
    });
}
pub unsafe fn Coord_Whole_16(mut coord: i32) -> i32 {
    return (((coord as i64) & (4278255360_i64)) as i32);
}
pub type anon_17 = u32;
pub const anon_17_POPUP_GDI_W: anon_17 = 100;
pub const anon_17_POPUP_GDI_H: anon_17 = 18;
pub const anon_17_POPUP_GDI_X: anon_17 = 20;
pub const anon_17_POPUP_GDI_Y: anon_17 = 320;
pub const anon_17_POPUP_NOD_W: anon_17 = 100;
pub const anon_17_POPUP_NOD_H: anon_17 = 18;
pub const anon_17_POPUP_NOD_X: anon_17 = 20;
pub const anon_17_POPUP_NOD_Y: anon_17 = 338;
pub const anon_17_POPUP_NEUTRAL_W: anon_17 = 100;
pub const anon_17_POPUP_NEUTRAL_H: anon_17 = 18;
pub const anon_17_POPUP_NEUTRAL_X: anon_17 = 20;
pub const anon_17_POPUP_NEUTRAL_Y: anon_17 = 356;
pub const anon_17_POPUP_MULTI1_W: anon_17 = 50;
pub const anon_17_POPUP_MULTI1_H: anon_17 = 18;
pub const anon_17_POPUP_MULTI1_X: anon_17 = 20;
pub const anon_17_POPUP_MULTI1_Y: anon_17 = 320;
pub const anon_17_POPUP_MULTI2_W: anon_17 = 50;
pub const anon_17_POPUP_MULTI2_H: anon_17 = 18;
pub const anon_17_POPUP_MULTI2_X: anon_17 = 70;
pub const anon_17_POPUP_MULTI2_Y: anon_17 = 320;
pub const anon_17_POPUP_MULTI3_W: anon_17 = 50;
pub const anon_17_POPUP_MULTI3_H: anon_17 = 18;
pub const anon_17_POPUP_MULTI3_X: anon_17 = 20;
pub const anon_17_POPUP_MULTI3_Y: anon_17 = 330;
pub const anon_17_POPUP_MULTI4_W: anon_17 = 50;
pub const anon_17_POPUP_MULTI4_H: anon_17 = 18;
pub const anon_17_POPUP_MULTI4_X: anon_17 = 70;
pub const anon_17_POPUP_MULTI4_Y: anon_17 = 338;
pub const anon_17_POPUP_MISSION_W: anon_17 = 160;
pub const anon_17_POPUP_MISSION_H: anon_17 = 80;
pub const anon_17_POPUP_MISSION_X: anon_17 = 140;
pub const anon_17_POPUP_MISSION_Y: anon_17 = 300;
pub const anon_17_POPUP_FACEBOX_W: anon_17 = 60;
pub const anon_17_POPUP_FACEBOX_H: anon_17 = 60;
pub const anon_17_POPUP_FACEBOX_X: anon_17 = 320;
pub const anon_17_POPUP_FACEBOX_Y: anon_17 = 320;
pub const anon_17_POPUP_HEALTH_W: anon_17 = 100;
pub const anon_17_POPUP_HEALTH_H: anon_17 = 20;
pub const anon_17_POPUP_HEALTH_X: anon_17 = 400;
pub const anon_17_POPUP_HEALTH_Y: anon_17 = 340;
pub const anon_17_POPUP_BASE_W: anon_17 = 100;
pub const anon_17_POPUP_BASE_H: anon_17 = 16;
pub const anon_17_POPUP_BASE_X: anon_17 = 500;
pub const anon_17_POPUP_BASE_Y: anon_17 = 0;
pub const anon_17_POPUP_GDI: anon_17 = 500;
pub const anon_17_POPUP_NOD: anon_17 = 501;
pub const anon_17_POPUP_NEUTRAL: anon_17 = 502;
pub const anon_17_POPUP_HOUSE_JP: anon_17 = 503;
pub const anon_17_POPUP_MULTI1: anon_17 = 504;
pub const anon_17_POPUP_MULTI2: anon_17 = 505;
pub const anon_17_POPUP_MULTI3: anon_17 = 506;
pub const anon_17_POPUP_MULTI4: anon_17 = 507;
pub const anon_17_POPUP_MULTI5: anon_17 = 508;
pub const anon_17_POPUP_MULTI6: anon_17 = 509;
pub const anon_17_POPUP_MISSIONLIST: anon_17 = 510;
pub const anon_17_POPUP_HEALTHGAUGE: anon_17 = 511;
pub const anon_17_POPUP_FACINGDIAL: anon_17 = 512;
pub const anon_17_POPUP_BASEPERCENT: anon_17 = 513;
pub const anon_17_MAP_AREA: anon_17 = 514;
pub const anon_17_BUTTON_FLAG: anon_17 = 32768;
pub type anon_18 = i32;
pub const anon_18_HOUSE_NONE: anon_18 = -1;
pub const anon_18_HOUSE_GOOD: anon_18 = 0;
pub const anon_18_HOUSE_BAD: anon_18 = 1;
pub const anon_18_HOUSE_NEUTRAL: anon_18 = 2;
pub const anon_18_HOUSE_JP: anon_18 = 3;
pub const anon_18_HOUSE_MULTI1: anon_18 = 4;
pub const anon_18_HOUSE_MULTI2: anon_18 = 5;
pub const anon_18_HOUSE_MULTI3: anon_18 = 6;
pub const anon_18_HOUSE_MULTI4: anon_18 = 7;
pub const anon_18_HOUSE_MULTI5: anon_18 = 8;
pub const anon_18_HOUSE_MULTI6: anon_18 = 9;
pub const anon_18_HOUSE_COUNT: anon_18 = 10;
pub const anon_18_HOUSE_FIRST: anon_18 = 0;
pub type ScenarioPlayerType = libc::c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type ScenarioVarType = libc::c_char;
pub const ScenarioVarType_SCEN_VAR_NONE: ScenarioVarType = -1;
pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;
pub const ScenarioVarType_SCEN_VAR_B: ScenarioVarType = 1;
pub const ScenarioVarType_SCEN_VAR_C: ScenarioVarType = 2;
pub const ScenarioVarType_SCEN_VAR_D: ScenarioVarType = 3;
pub const ScenarioVarType_SCEN_VAR_COUNT: ScenarioVarType = 4;
pub const ScenarioVarType_SCEN_VAR_LOSE: ScenarioVarType = 5;
pub const ScenarioVarType_SCEN_VAR_FIRST: ScenarioVarType = 0;
pub type MissionType = libc::c_char;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_RETREAT: MissionType = 3;
pub const MissionType_MISSION_GUARD: MissionType = 4;
pub const MissionType_MISSION_STICKY: MissionType = 5;
pub const MissionType_MISSION_ENTER: MissionType = 6;
pub const MissionType_MISSION_CAPTURE: MissionType = 7;
pub const MissionType_MISSION_HARVEST: MissionType = 8;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 9;
pub const MissionType_MISSION_RETURN: MissionType = 10;
pub const MissionType_MISSION_STOP: MissionType = 11;
pub const MissionType_MISSION_AMBUSH: MissionType = 12;
pub const MissionType_MISSION_HUNT: MissionType = 13;
pub const MissionType_MISSION_UNLOAD: MissionType = 14;
pub const MissionType_MISSION_SABOTAGE: MissionType = 15;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 16;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_REPAIR: MissionType = 18;
pub const MissionType_MISSION_RESCUE: MissionType = 19;
pub const MissionType_MISSION_MISSILE: MissionType = 20;
pub const MissionType_MISSION_HARMLESS: MissionType = 21;
pub const MissionType_MISSION_COUNT: MissionType = 22;
pub const MissionType_MISSION_FIRST: MissionType = 0;
pub type anon_20 = i32;
pub const anon_20_RTTI_NONE_STUB: anon_20 = -1;
pub const anon_20_RTTI_UNIT: anon_20 = 10;
pub const anon_20_RTTI_UNITTYPE: anon_20 = 11;
pub const anon_20_RTTI_INFANTRY: anon_20 = 20;
pub const anon_20_RTTI_INFANTRYTYPE: anon_20 = 21;
pub const anon_20_RTTI_VESSEL: anon_20 = 30;
pub const anon_20_RTTI_VESSELTYPE: anon_20 = 31;
pub const anon_20_RTTI_AIRCRAFT: anon_20 = 40;
pub const anon_20_RTTI_AIRCRAFTTYPE: anon_20 = 41;
pub const anon_20_RTTI_BUILDING: anon_20 = 50;
pub const anon_20_RTTI_BUILDINGTYPE: anon_20 = 51;
pub const anon_20_RTTI_TERRAIN: anon_20 = 60;
pub const anon_20_RTTI_TERRAINTYPE: anon_20 = 61;
pub const anon_20_RTTI_TEMPLATETYPE: anon_20 = 70;
pub const anon_20_RTTI_OVERLAYTYPE: anon_20 = 71;
pub const anon_20_RTTI_SMUDGETYPE: anon_20 = 72;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub Idx: i32,
    pub FlagHome: i32,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).FlagHome).write(-1_i32);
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerClass {
    pub Idx: i32,
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
    }
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = <TriggerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectTypeClass {
    pub Idx: i32,
    pub RTTI: i32,
    pub IniName: [libc::c_char; 32],
    pub Name: i32,
    pub IsTurretEquipped: bool,
    pub OwnableMask: i32,
}
impl ObjectTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> i32 {
        return (*this).RTTI;
    }
    pub unsafe fn Get_Ownable(this: *const Self) -> u16 {
        return ((*this).OwnableMask as u16);
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (*this).Name;
    }
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).RTTI).write(0);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).Name).write(0);
        (&raw mut (*this).IsTurretEquipped).write(false);
        (&raw mut (*this).OwnableMask).write(0);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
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
    pub MaxStrength: i32,
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MaxStrength).write(0);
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(i32, to_i32)]
pub struct FacingClass {
    pub Value: i32,
}
impl FacingClass {
    pub unsafe fn Get(this: *const Self) -> i32 {
        return (*this).Value;
    }
    pub unsafe fn Set(this: *mut Self, mut v: i32) {
        (*this).Value = v;
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*this).Value;
    }
}
impl DefaultConstructibleUnsafe for FacingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Value).write(0);
    }
}
impl Default for FacingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FacingClass = <FacingClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub Idx: i32,
    pub IsTechnoFlag: bool,
    pub IsInfantryFlag: bool,
    pub RTTI: i32,
    pub Coord: i32,
    pub Strength: i32,
    pub Mission: i32,
    pub HealthRatio: i32,
    pub OwnerHouse: i32,
    pub TypePtr: *mut TechnoTypeClass,
    pub Trigger: *mut TriggerClass,
}
impl ObjectClass {
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (*this).IsTechnoFlag;
    }
    pub unsafe fn Is_Infantry(this: *const Self) -> bool {
        return (*this).IsInfantryFlag;
    }
    pub unsafe fn What_Am_I(this: *const Self) -> i32 {
        return (*this).RTTI;
    }
    pub unsafe fn Owner(this: *const Self) -> i32 {
        return (*this).OwnerHouse;
    }
    pub unsafe fn Get_Mission(this: *const Self) -> i32 {
        return (*this).Mission;
    }
    pub unsafe fn Health_Ratio(this: *const Self) -> i32 {
        return (*this).HealthRatio;
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (*this).Idx;
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).IsTechnoFlag).write(false);
        (&raw mut (*this).IsInfantryFlag).write(false);
        (&raw mut (*this).RTTI).write(0);
        (&raw mut (*this).Coord).write(0);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).Mission).write(0);
        (&raw mut (*this).HealthRatio).write(0);
        (&raw mut (*this).OwnerHouse).write((anon_18_HOUSE_NONE as i32));
        (&raw mut (*this).TypePtr).write(std::ptr::null_mut());
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = <ObjectClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoClass {
    pub PrimaryFacing: FacingClass,
    pub House: *mut HouseClass,
    pub IsOwnedByPlayer: bool,
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).PrimaryFacing);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).IsOwnedByPlayer).write(false);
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
pub struct BuildingClass {
    pub IsAllowedToSell: bool,
    pub IsToRebuild: bool,
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsAllowedToSell).write(false);
        (&raw mut (*this).IsToRebuild).write(false);
    }
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = <BuildingClass>::zero_init();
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
pub struct InfantryClass {}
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
pub struct UnitClass {
    pub SecondaryFacing: FacingClass,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub IsWaypoint: i32,
    pub IsTrigger: i32,
    pub TType: i32,
    pub TIcon: i32,
    pub Overlay: i32,
    pub OverlayData: i32,
    pub Smudge: i32,
    pub Trigger: *mut TriggerClass,
    pub Occupier: *mut ObjectClass,
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsWaypoint).write(0);
        (&raw mut (*this).IsTrigger).write(0);
        (&raw mut (*this).TType).write(0);
        (&raw mut (*this).TIcon).write(0);
        (&raw mut (*this).Overlay).write(0);
        (&raw mut (*this).OverlayData).write(0);
        (&raw mut (*this).Smudge).write(0);
        (&raw mut (*this).Trigger).write(std::ptr::null_mut());
        (&raw mut (*this).Occupier).write(std::ptr::null_mut());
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BaseNodeClass {
    pub Building: *mut BuildingClass,
    pub Coord: i32,
}
impl DefaultConstructibleUnsafe for BaseNodeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Building).write(std::ptr::null_mut());
        (&raw mut (*this).Coord).write(0);
    }
}
impl Default for BaseNodeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseNodeClass = <BaseNodeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BaseNodeList {
    pub Items: [BaseNodeClass; 4],
    pub Count_: i32,
}
impl BaseNodeList {
    pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
}
impl DefaultConstructibleUnsafe for BaseNodeList {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write(std::array::from_fn::<_, 4, _>(|_| {
            let mut __v: BaseNodeClass = <BaseNodeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).Count_).write(0);
    }
}
impl Default for BaseNodeList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseNodeList = <BaseNodeList>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct BaseClass {
    pub Nodes: BaseNodeList,
}
impl DefaultConstructibleUnsafe for BaseClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Nodes);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SelectedObjectsType {
    pub Items: [*mut ObjectClass; 16],
    pub Count_: i32,
}
impl SelectedObjectsType {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut *mut ObjectClass {
        return &mut (*this).Items[(index) as usize];
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Count_ = 0;
    }
    pub unsafe fn Add(this: *mut Self, mut obj: *mut ObjectClass) {
        if (((*this).Count_) < (16)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = obj;
        }
    }
}
impl DefaultConstructibleUnsafe for SelectedObjectsType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).Count_).write(0);
    }
}
impl Default for SelectedObjectsType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SelectedObjectsType = <SelectedObjectsType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RemapControlType {
    pub Idx: i32,
}
impl DefaultConstructibleUnsafe for RemapControlType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
    }
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RemapControlType = <RemapControlType>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type GadgetClass_GadgetFlags = u32;
pub const GadgetClass_GadgetFlags_LEFTPRESS: GadgetClass_GadgetFlags = 1;
pub const GadgetClass_GadgetFlags_LEFTRELEASE: GadgetClass_GadgetFlags = 2;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GadgetClass {
    pub Id: i32,
    pub OnOff: i32,
    pub SelectedIndex: i32,
    pub Value: i32,
    pub Direction: i32,
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).OnOff).write(0);
        (&raw mut (*this).SelectedIndex).write(0);
        (&raw mut (*this).Value).write(0);
        (&raw mut (*this).Direction).write(0);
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
pub struct ControlClass {}
impl ControlClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: i32,
        mut enabled: bool,
    ) {
        (*this).Id = id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .ControlCtorCalls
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TextButtonClass {}
impl TextButtonClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut text: *const libc::c_char,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*this).Id = id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .TextButtonCtorCalls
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct ListClass {
    pub Items: [*const libc::c_char; 16],
    pub Count_: i32,
}
impl ListClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: i32,
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
        (&raw mut (*this).Items).write([std::ptr::null(); 16]);
        (&raw mut (*this).Count_).write(0);
        (*this).Id = id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .ListCtorCalls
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct GaugeClass {}
impl GaugeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*this).Id = id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .GaugeCtorCalls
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TriColorGaugeClass {}
impl TriColorGaugeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*this).Id = id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .TriColorCtorCalls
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct Dial8Class {}
impl Dial8Class {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut dir: i32,
    ) {
        (*this).Id = id;
        (*this).Direction = dir;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .DialCtorCalls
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TextLabelClass {}
impl TextLabelClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut text: *mut libc::c_char,
        mut x: i32,
        mut y: i32,
        mut fore: *mut RemapControlType,
        mut flags: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .TextLabelCtorCalls
            .postfix_inc();
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut text: *const libc::c_char,
        mut x: i32,
        mut y: i32,
        mut fore: *mut RemapControlType,
        mut flags: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .TextLabelCtorCalls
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct GraphicBufferClass {}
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
pub struct KeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
impl DefaultConstructibleUnsafe for KeyboardClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MouseQX).write(0);
        (&raw mut (*this).MouseQY).write(0);
    }
}
impl Default for KeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: KeyboardClass = <KeyboardClass>::zero_init();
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
pub struct TickCountClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeClass {
    pub Idx: i32,
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
    }
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = <TeamTypeClass>::zero_init();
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
pub struct MapClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MouseClass {
    pub TacticalCoord: i32,
    pub ZoneCell: i32,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub TacLeptonWidth: i16,
    pub TacLeptonHeight: i16,
    pub PendingObject: *const ObjectTypeClass,
    pub PendingHouse: i32,
    pub CurrentCell: i32,
    pub Waypoint: [i32; 28],
    pub TotalValue: i32,
    pub CarryOverMoney: i32,
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TacticalCoord).write(0);
        (&raw mut (*this).ZoneCell).write(0);
        (&raw mut (*this).TacPixelX).write(0);
        (&raw mut (*this).TacPixelY).write(0);
        (&raw mut (*this).TacLeptonWidth).write(0_i16);
        (&raw mut (*this).TacLeptonHeight).write(0_i16);
        (&raw mut (*this).PendingObject).write(std::ptr::null());
        (&raw mut (*this).PendingHouse).write((anon_18_HOUSE_NONE as i32));
        (&raw mut (*this).CurrentCell).write(0);
        (&raw mut (*this).Waypoint).write([0_i32; 28]);
        (&raw mut (*this).TotalValue).write(0);
        (&raw mut (*this).CarryOverMoney).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (28)) {
                'for_body: {
                    (*this).Waypoint[(i) as usize] = -1_i32;
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = <MouseClass>::zero_init();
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
pub struct MissionClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapEditClass {
    pub ScenVar: ScenarioVarType,
    pub Objects: [*const ObjectTypeClass; 64],
    pub ObjCount: i32,
    pub LastChoice: i32,
    pub LastHouse: i32,
    pub GrabbedObject: *mut ObjectClass,
    pub GrabOffset: i32,
    pub LastClickTime: u32,
    pub NumType: [i32; 8],
    pub TypeOffset: [i32; 8],
    pub CurTrigger: *mut TriggerClass,
    pub CurTeam: *mut TeamTypeClass,
    pub Changed: i32,
    pub LMouseDown: i32,
    pub BaseBuilding: i32,
    pub BasePercent: i32,
    pub GDIButton: *mut TextButtonClass,
    pub NODButton: *mut TextButtonClass,
    pub NeutralButton: *mut TextButtonClass,
    pub Multi1Button: *mut TextButtonClass,
    pub Multi2Button: *mut TextButtonClass,
    pub Multi3Button: *mut TextButtonClass,
    pub Multi4Button: *mut TextButtonClass,
    pub MissionList: *mut ListClass,
    pub HealthGauge: *mut TriColorGaugeClass,
    pub FacingDial: *mut Dial8Class,
    pub MapArea: *mut ControlClass,
    pub HealthText: *mut TextLabelClass,
    pub BaseGauge: *mut GaugeClass,
    pub BaseLabel: *mut TextLabelClass,
}
impl Default for MapEditClass {
    fn default() -> Self {
        unsafe {
            MapEditClass {
                ScenVar: (0 as libc::c_char),
                Objects: [std::ptr::null(); 64],
                ObjCount: 0_i32,
                LastChoice: 0_i32,
                LastHouse: 0_i32,
                GrabbedObject: std::ptr::null_mut(),
                GrabOffset: 0_i32,
                LastClickTime: 0_u32,
                NumType: [0_i32; 8],
                TypeOffset: [0_i32; 8],
                CurTrigger: std::ptr::null_mut(),
                CurTeam: std::ptr::null_mut(),
                Changed: 0_i32,
                LMouseDown: 0_i32,
                BaseBuilding: 0_i32,
                BasePercent: 0_i32,
                GDIButton: std::ptr::null_mut(),
                NODButton: std::ptr::null_mut(),
                NeutralButton: std::ptr::null_mut(),
                Multi1Button: std::ptr::null_mut(),
                Multi2Button: std::ptr::null_mut(),
                Multi3Button: std::ptr::null_mut(),
                Multi4Button: std::ptr::null_mut(),
                MissionList: std::ptr::null_mut(),
                HealthGauge: std::ptr::null_mut(),
                FacingDial: std::ptr::null_mut(),
                MapArea: std::ptr::null_mut(),
                HealthText: std::ptr::null_mut(),
                BaseGauge: std::ptr::null_mut(),
                BaseLabel: std::ptr::null_mut(),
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
pub struct CCMessageBoxClass {}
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
pub struct MapeditTdStubRecord {
    pub MouseOneTimeCalls: i32,
    pub MouseInitIOCalls: i32,
    pub MouseAICalls: i32,
    pub LastMouseAIInput: i32,
    pub MouseDrawItCalls: i32,
    pub MouseReadINICalls: i32,
    pub MouseWriteINICalls: i32,
    pub MouseScrollMapCalls: i32,
    pub RenderCalls: i32,
    pub UnselectAllCalls: i32,
    pub SetTacticalCalls: i32,
    pub LastTacticalCoord: i64,
    pub SetCursorPosCalls: i32,
    pub LastCursorPosCell: i32,
    pub ControlCtorCalls: i32,
    pub TextButtonCtorCalls: i32,
    pub ListCtorCalls: i32,
    pub GaugeCtorCalls: i32,
    pub TriColorCtorCalls: i32,
    pub DialCtorCalls: i32,
    pub TextLabelCtorCalls: i32,
    pub GaugeSetValueCalls: i32,
    pub LastGaugeValue: i32,
    pub GaugeSetMaximumCalls: i32,
    pub LastGaugeMaximum: i32,
    pub ThumbCalls: i32,
    pub RedLimitCalls: i32,
    pub YellowLimitCalls: i32,
    pub AddItemCalls: i32,
    pub LastAddItemHash: i64,
    pub ListIndexOverride: i32,
    pub AddButtonCalls: i32,
    pub RemoveButtonCalls: i32,
    pub AddSeq: [i32; 32],
    pub AddSeqLen: i32,
    pub RemoveSeq: [i32; 32],
    pub RemoveSeqLen: i32,
    pub DoMenuCalls: i32,
    pub DoMenuSeq: [i32; 16],
    pub DoMenuSeqLen: i32,
    pub DoMenuPos: i32,
    pub LastDoMenuHash: i64,
    pub MessageBoxCalls: i32,
    pub MessageBoxResult: i32,
    pub LastMessageHash: i64,
    pub GoEditorCalls: i32,
    pub LastGoEditorValue: i32,
    pub ProgEndCalls: i32,
    pub StartScenarioCalls: i32,
    pub LastStartScenarioName: [libc::c_char; 64],
    pub WWGetProfileCalls: i32,
    pub WWGetProfileResult: i32,
    pub LastWWGetSectionHash: i64,
    pub LastWWGetKeyHash: i64,
    pub WWWriteProfileCalls: i32,
    pub LastWWWriteValue: i32,
    pub SetHouseButtonsCalls: i32,
    pub LastHouseButtonsHouse: i32,
    pub LastHouseButtonsBase: i32,
    pub StubPlacementDialogCalls: i32,
    pub PlacementDialogResult: i32,
    pub StubStartPlacementCalls: i32,
    pub StubPlaceObjectCalls: i32,
    pub PlaceObjectResult: i32,
    pub StubCancelPlacementCalls: i32,
    pub StubPlaceNextCalls: i32,
    pub StubPlacePrevCalls: i32,
    pub StubPlaceNextCategoryCalls: i32,
    pub StubPlacePrevCategoryCalls: i32,
    pub StubPlaceHomeCalls: i32,
    pub StubToggleHouseCalls: i32,
    pub StubStartTriggerPlacementCalls: i32,
    pub StubStopTriggerPlacementCalls: i32,
    pub StubPlaceTriggerCalls: i32,
    pub StubStartBaseBuildingCalls: i32,
    pub StubCancelBaseBuildingCalls: i32,
    pub StubBuildBaseToCalls: i32,
    pub LastBuildBasePercent: i32,
    pub StubNewScenarioCalls: i32,
    pub NewScenarioResult: i32,
    pub StubLoadScenarioCalls: i32,
    pub LoadScenarioResult: i32,
    pub StubSaveScenarioCalls: i32,
    pub SaveScenarioResult: i32,
    pub StubSizeMapCalls: i32,
    pub SizeMapResult: i32,
    pub LastSizeMapX: i32,
    pub LastSizeMapY: i32,
    pub LastSizeMapW: i32,
    pub LastSizeMapH: i32,
    pub StubScenarioDialogCalls: i32,
    pub ScenarioDialogResult: i32,
    pub StubHandleTriggersCalls: i32,
    pub StubSelectTriggerCalls: i32,
    pub SelectTriggerResult: i32,
    pub StubEditTriggerCalls: i32,
    pub EditTriggerResult: i32,
    pub StubImportTriggersCalls: i32,
    pub ImportTriggersResult: i32,
    pub StubImportTeamsCalls: i32,
    pub ImportTeamsResult: i32,
    pub StubHandleTeamsCalls: i32,
    pub StubSelectTeamCalls: i32,
    pub SelectTeamResult: i32,
    pub StubEditTeamCalls: i32,
    pub EditTeamResult: i32,
    pub StubTeamMembersCalls: i32,
    pub TeamMembersResult: i32,
    pub LastTeamMembersHouse: i32,
    pub StubDrawMemberCalls: i32,
    pub StubBuildMissionListCalls: i32,
    pub SelectCalls: i32,
    pub LastSelectedIdx: i32,
    pub UnselectCalls: i32,
    pub LastUnselectedIdx: i32,
    pub MarkCalls: i32,
    pub LastMark: i32,
    pub LastMarkIdx: i32,
    pub CanEnterCalls: i32,
    pub LastCanEnterCell: i32,
    pub CanEnterResult: i32,
    pub MoveCalls: i32,
    pub LastMoveFacing: i32,
    pub LastMoveIdx: i32,
    pub ObjectDeleteCalls: i32,
    pub LastDeletedIdx: i32,
    pub OccupyCalls: i32,
    pub LastOccupyCoord: i64,
    pub SpotFreeCalls: i32,
    pub SpotFreeResult: i32,
    pub ClosestCalls: i32,
    pub ClosestResult: i64,
    pub ClickCellCalcCalls: i32,
    pub ClickCellResult: i32,
    pub CellObjectCalls: i32,
    pub CellObjectResult: i32,
    pub PixelCoordResult: i64,
    pub DefaultMouseCalls: i32,
    pub LastDefaultMouse: i32,
    pub OverrideMouseCalls: i32,
    pub LastOverrideMouse: i32,
    pub FlagRedrawCalls: i32,
    pub FlagCellCalls: i32,
    pub LastFlagCell: i32,
    pub HidClearCalls: i32,
    pub FillRectCalls: i32,
    pub LastFillX1: i32,
    pub LastFillY1: i32,
    pub LastFillX2: i32,
    pub LastFillY2: i32,
    pub LastFillColor: i32,
    pub FancyCalls: i32,
    pub LastFancyTextHash: i64,
    pub LastFancyX: i32,
    pub LastFancyY: i32,
    pub LastFancyBack: i32,
    pub LastFancyFlags: i32,
    pub LastFancyQuant: i64,
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub CallBackCalls: i32,
    pub HouseAsPointerCalls: i32,
    pub LastHouseArg: i32,
    pub FlagAttachCalls: i32,
    pub LastFlagAttachCell: i32,
    pub FlagAttachUnit: i32,
    pub FlagRemoveCalls: i32,
    pub KeyboardDownCalls: i32,
    pub KeyboardDownResult: i32,
    pub TextStringCalls: i32,
    pub LastTextStringId: i32,
    pub MissionNameCalls: i32,
    pub HouseCount: i32,
    pub TickValue: i64,
}
impl Default for MapeditTdStubRecord {
    fn default() -> Self {
        unsafe {
            MapeditTdStubRecord {
                MouseOneTimeCalls: 0_i32,
                MouseInitIOCalls: 0_i32,
                MouseAICalls: 0_i32,
                LastMouseAIInput: 0_i32,
                MouseDrawItCalls: 0_i32,
                MouseReadINICalls: 0_i32,
                MouseWriteINICalls: 0_i32,
                MouseScrollMapCalls: 0_i32,
                RenderCalls: 0_i32,
                UnselectAllCalls: 0_i32,
                SetTacticalCalls: 0_i32,
                LastTacticalCoord: 0_i64,
                SetCursorPosCalls: 0_i32,
                LastCursorPosCell: 0_i32,
                ControlCtorCalls: 0_i32,
                TextButtonCtorCalls: 0_i32,
                ListCtorCalls: 0_i32,
                GaugeCtorCalls: 0_i32,
                TriColorCtorCalls: 0_i32,
                DialCtorCalls: 0_i32,
                TextLabelCtorCalls: 0_i32,
                GaugeSetValueCalls: 0_i32,
                LastGaugeValue: 0_i32,
                GaugeSetMaximumCalls: 0_i32,
                LastGaugeMaximum: 0_i32,
                ThumbCalls: 0_i32,
                RedLimitCalls: 0_i32,
                YellowLimitCalls: 0_i32,
                AddItemCalls: 0_i32,
                LastAddItemHash: 0_i64,
                ListIndexOverride: 0_i32,
                AddButtonCalls: 0_i32,
                RemoveButtonCalls: 0_i32,
                AddSeq: [0_i32; 32],
                AddSeqLen: 0_i32,
                RemoveSeq: [0_i32; 32],
                RemoveSeqLen: 0_i32,
                DoMenuCalls: 0_i32,
                DoMenuSeq: [0_i32; 16],
                DoMenuSeqLen: 0_i32,
                DoMenuPos: 0_i32,
                LastDoMenuHash: 0_i64,
                MessageBoxCalls: 0_i32,
                MessageBoxResult: 0_i32,
                LastMessageHash: 0_i64,
                GoEditorCalls: 0_i32,
                LastGoEditorValue: 0_i32,
                ProgEndCalls: 0_i32,
                StartScenarioCalls: 0_i32,
                LastStartScenarioName: [(0 as libc::c_char); 64],
                WWGetProfileCalls: 0_i32,
                WWGetProfileResult: 0_i32,
                LastWWGetSectionHash: 0_i64,
                LastWWGetKeyHash: 0_i64,
                WWWriteProfileCalls: 0_i32,
                LastWWWriteValue: 0_i32,
                SetHouseButtonsCalls: 0_i32,
                LastHouseButtonsHouse: 0_i32,
                LastHouseButtonsBase: 0_i32,
                StubPlacementDialogCalls: 0_i32,
                PlacementDialogResult: 0_i32,
                StubStartPlacementCalls: 0_i32,
                StubPlaceObjectCalls: 0_i32,
                PlaceObjectResult: 0_i32,
                StubCancelPlacementCalls: 0_i32,
                StubPlaceNextCalls: 0_i32,
                StubPlacePrevCalls: 0_i32,
                StubPlaceNextCategoryCalls: 0_i32,
                StubPlacePrevCategoryCalls: 0_i32,
                StubPlaceHomeCalls: 0_i32,
                StubToggleHouseCalls: 0_i32,
                StubStartTriggerPlacementCalls: 0_i32,
                StubStopTriggerPlacementCalls: 0_i32,
                StubPlaceTriggerCalls: 0_i32,
                StubStartBaseBuildingCalls: 0_i32,
                StubCancelBaseBuildingCalls: 0_i32,
                StubBuildBaseToCalls: 0_i32,
                LastBuildBasePercent: 0_i32,
                StubNewScenarioCalls: 0_i32,
                NewScenarioResult: 0_i32,
                StubLoadScenarioCalls: 0_i32,
                LoadScenarioResult: 0_i32,
                StubSaveScenarioCalls: 0_i32,
                SaveScenarioResult: 0_i32,
                StubSizeMapCalls: 0_i32,
                SizeMapResult: 0_i32,
                LastSizeMapX: 0_i32,
                LastSizeMapY: 0_i32,
                LastSizeMapW: 0_i32,
                LastSizeMapH: 0_i32,
                StubScenarioDialogCalls: 0_i32,
                ScenarioDialogResult: 0_i32,
                StubHandleTriggersCalls: 0_i32,
                StubSelectTriggerCalls: 0_i32,
                SelectTriggerResult: 0_i32,
                StubEditTriggerCalls: 0_i32,
                EditTriggerResult: 0_i32,
                StubImportTriggersCalls: 0_i32,
                ImportTriggersResult: 0_i32,
                StubImportTeamsCalls: 0_i32,
                ImportTeamsResult: 0_i32,
                StubHandleTeamsCalls: 0_i32,
                StubSelectTeamCalls: 0_i32,
                SelectTeamResult: 0_i32,
                StubEditTeamCalls: 0_i32,
                EditTeamResult: 0_i32,
                StubTeamMembersCalls: 0_i32,
                TeamMembersResult: 0_i32,
                LastTeamMembersHouse: 0_i32,
                StubDrawMemberCalls: 0_i32,
                StubBuildMissionListCalls: 0_i32,
                SelectCalls: 0_i32,
                LastSelectedIdx: 0_i32,
                UnselectCalls: 0_i32,
                LastUnselectedIdx: 0_i32,
                MarkCalls: 0_i32,
                LastMark: 0_i32,
                LastMarkIdx: 0_i32,
                CanEnterCalls: 0_i32,
                LastCanEnterCell: 0_i32,
                CanEnterResult: 0_i32,
                MoveCalls: 0_i32,
                LastMoveFacing: 0_i32,
                LastMoveIdx: 0_i32,
                ObjectDeleteCalls: 0_i32,
                LastDeletedIdx: 0_i32,
                OccupyCalls: 0_i32,
                LastOccupyCoord: 0_i64,
                SpotFreeCalls: 0_i32,
                SpotFreeResult: 0_i32,
                ClosestCalls: 0_i32,
                ClosestResult: 0_i64,
                ClickCellCalcCalls: 0_i32,
                ClickCellResult: 0_i32,
                CellObjectCalls: 0_i32,
                CellObjectResult: 0_i32,
                PixelCoordResult: 0_i64,
                DefaultMouseCalls: 0_i32,
                LastDefaultMouse: 0_i32,
                OverrideMouseCalls: 0_i32,
                LastOverrideMouse: 0_i32,
                FlagRedrawCalls: 0_i32,
                FlagCellCalls: 0_i32,
                LastFlagCell: 0_i32,
                HidClearCalls: 0_i32,
                FillRectCalls: 0_i32,
                LastFillX1: 0_i32,
                LastFillY1: 0_i32,
                LastFillX2: 0_i32,
                LastFillY2: 0_i32,
                LastFillColor: 0_i32,
                FancyCalls: 0_i32,
                LastFancyTextHash: 0_i64,
                LastFancyX: 0_i32,
                LastFancyY: 0_i32,
                LastFancyBack: 0_i32,
                LastFancyFlags: 0_i32,
                LastFancyQuant: 0_i64,
                HideMouseCalls: 0_i32,
                ShowMouseCalls: 0_i32,
                CallBackCalls: 0_i32,
                HouseAsPointerCalls: 0_i32,
                LastHouseArg: 0_i32,
                FlagAttachCalls: 0_i32,
                LastFlagAttachCell: 0_i32,
                FlagAttachUnit: 0_i32,
                FlagRemoveCalls: 0_i32,
                KeyboardDownCalls: 0_i32,
                KeyboardDownResult: 0_i32,
                TextStringCalls: 0_i32,
                LastTextStringId: 0_i32,
                MissionNameCalls: 0_i32,
                HouseCount: 0_i32,
                TickValue: 0_i64,
            }
        }
    }
}
pub static mut record_28: std::cell::LazyCell<MapeditTdStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <MapeditTdStubRecord>::default() });
pub static mut TypeTable_49: std::cell::LazyCell<[TechnoTypeClass; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut PooledObjects_50: std::cell::LazyCell<[UnitClass; 8]> =
    std::cell::LazyCell::new(|| unsafe { [<UnitClass>::default(); 8] });
pub static mut HouseTable_51: std::cell::LazyCell<[HouseClass; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TriggerTable_52: std::cell::LazyCell<[TriggerClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TriggerClass = <TriggerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut KeyboardInstance_53: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: KeyboardClass = <KeyboardClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPageInstance_54: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut messageBox_55: std::cell::LazyCell<CCMessageBoxClass> =
    std::cell::LazyCell::new(|| unsafe { <CCMessageBoxClass>::default() });
pub static mut GreenInstance_56: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TanInstance_57: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuffStorage_58: std::cell::LazyCell<[libc::c_char; 8]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 8] });
pub static mut TextStringBuf_59: std::cell::LazyCell<[libc::c_char; 32]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 32] });
pub static mut PlayerPtr_21: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Base_24: std::cell::LazyCell<BaseClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: BaseClass = <BaseClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut CurrentObject_25: std::cell::LazyCell<SelectedObjectsType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SelectedObjectsType = <SelectedObjectsType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Map_33: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { <MapClass>::default() });
pub static mut CellTable_23: std::cell::LazyCell<[CellClass; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut CellTriggers_22: std::cell::LazyCell<[*mut TriggerClass; 64]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 64] });
pub static mut HiddenPage_29: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicBufferClass>::default() });
pub static mut LogicPage_30: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_54))
            as *mut GraphicViewPortClass)
    });
pub static mut _Kbd_31: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_53))
            as *mut KeyboardClass)
    });
pub static mut CC_GREEN_26: std::cell::LazyCell<*mut RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GreenInstance_56))
            as *mut RemapControlType)
    });
pub static mut CC_TAN_27: std::cell::LazyCell<*mut RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TanInstance_57))
            as *mut RemapControlType)
    });
pub static mut TickCount_32: std::cell::LazyCell<TickCountClass> =
    std::cell::LazyCell::new(|| unsafe { <TickCountClass>::default() });
pub static mut Buttons_34: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ScenPlayer_19: std::cell::LazyCell<ScenarioPlayerType> =
    std::cell::LazyCell::new(|| unsafe { ScenarioPlayerType_SCEN_PLAYER_GDI });
pub static mut ScenarioInit_37: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Frame_38: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UnknownKey_39: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut Debug_Map_40: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Flag_41: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Passable_42: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut RunningAsDLL_43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ScenarioName_44: std::cell::LazyCell<[libc::c_char; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0 as libc::c_char; 64] });
pub static mut MapCellX_45: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MapCellY_46: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MapCellWidth_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub static mut MapCellHeight_48: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 32 });
pub unsafe fn hash_cstr_60(mut s: *const libc::c_char) -> i64 {
    let mut h: u64 = 5381_u64;
    if !(s).is_null() {
        {
            let mut p: *const u8 = (s as *const u8);
            'loop_: while ((*p) != 0) {
                'for_body: {
                    h = ((h).wrapping_mul(33_u64)).wrapping_add(((*p) as u64));
                }
                p.postfix_inc();
            }
        }
    }
    return (h as i64);
}
pub unsafe fn pooled_index_61(mut obj: *mut ObjectClass) -> i32 {
    if !(!(obj).is_null()) {
        return -1_i32;
    }
    let mut off: i64 = ((((obj as *const libc::c_char) as usize
        - ((*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_50)).as_mut_ptr()
            as *const libc::c_char) as usize)
        / ::std::mem::size_of::<libc::c_char>()) as i64);
    let mut sz: i64 = (::std::mem::size_of::<UnitClass>() as i64);
    if (((off) < (0_i64)) || ((off) >= ((8_i64) * (sz)))) || (((off) % (sz)) != (0_i64)) {
        return -2_i32;
    }
    return (((off) / (sz)) as i32);
}
pub unsafe fn type_index_62(mut obj: *const ObjectTypeClass) -> i32 {
    if !(!(obj).is_null()) {
        return -1_i32;
    }
    let mut off: i64 = ((((obj as *const libc::c_char) as usize
        - ((*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_49)).as_mut_ptr()
            as *const libc::c_char) as usize)
        / ::std::mem::size_of::<libc::c_char>()) as i64);
    let mut sz: i64 = (::std::mem::size_of::<TechnoTypeClass>() as i64);
    if (((off) < (0_i64)) || ((off) >= ((64_i64) * (sz)))) || (((off) % (sz)) != (0_i64)) {
        return -2_i32;
    }
    return (((off) / (sz)) as i32);
}
impl ObjectClass {
    pub unsafe fn operator_new(mut size: usize) -> *mut ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .ObjectDeleteCalls
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_50)).as_mut_ptr()
            as *mut ::libc::c_void);
    }
}
impl ObjectClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .ObjectDeleteCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastDeletedIdx =
            (unsafe { pooled_index_61((ptr as *mut ObjectClass)) });
    }
}
impl ObjectClass {
    pub unsafe fn Select(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .SelectCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastSelectedIdx = (*this).Idx;
        (unsafe {
            SelectedObjectsType::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                this,
            )
        });
    }
}
impl ObjectClass {
    pub unsafe fn Unselect(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .UnselectCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastUnselectedIdx = (*this).Idx;
    }
}
impl ObjectClass {
    pub unsafe fn Class_Of(this: *mut Self) -> *mut TechnoTypeClass {
        return &mut (*(*this).TypePtr);
    }
}
impl ObjectClass {
    pub unsafe fn As_Target(this: *mut Self) -> i32 {
        return ((1000) + ((*this).Idx));
    }
}
impl ObjectClass {
    pub unsafe fn Mark(this: *mut Self, mut mark: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MarkCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastMark = mark;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastMarkIdx = (*this).Idx;
        return 0;
    }
}
impl ObjectClass {
    pub unsafe fn Can_Enter_Cell(this: *mut Self, mut cell: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .CanEnterCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastCanEnterCell = cell;
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).CanEnterResult;
    }
}
impl ObjectClass {
    pub unsafe fn Move(this: *mut Self, mut facing: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MoveCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastMoveFacing = facing;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastMoveIdx = (*this).Idx;
    }
}
impl TechnoClass {
    pub unsafe fn Set_Mission(this: *mut Self, mut mission: i32) {
        (*this).Mission = mission;
    }
}
impl InfantryClass {
    pub unsafe fn Clear_Occupy_Bit(this: *mut Self, mut coord: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .OccupyCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastOccupyCoord =
            (coord as i64);
    }
}
impl InfantryClass {
    pub unsafe fn Set_Occupy_Bit(this: *mut Self, mut coord: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .OccupyCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastOccupyCoord =
            (coord as i64);
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .HouseAsPointerCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastHouseArg = house;
        if ((house) < (0))
            || ((house) >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).HouseCount))
        {
            return std::ptr::null_mut();
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_51))
            [(house) as usize] as *mut HouseClass);
    }
}
impl HouseClass {
    pub unsafe fn Flag_Attach_3(this: *mut Self, mut cell: i32, mut attach: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .FlagAttachCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFlagAttachCell = cell;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).FlagAttachUnit = 0;
    }
}
impl HouseClass {
    pub unsafe fn Flag_Attach_4(this: *mut Self, mut unit: *mut UnitClass, mut attach: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .FlagAttachCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFlagAttachCell =
            if !(unit).is_null() {
                ((*unit).Coord as i32)
            } else {
                -1_i32
            };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).FlagAttachUnit =
            if !(unit).is_null() {
                (*unit).Idx
            } else {
                -1_i32
            };
    }
}
impl HouseClass {
    pub unsafe fn Flag_Remove(this: *mut Self, mut target: i32, mut all: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .FlagRemoveCalls
            .postfix_inc();
    }
}
impl BaseClass {
    pub unsafe fn Is_Node(this: *mut Self, mut building: *mut BuildingClass) -> bool {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Nodes.Count_)) {
                'for_body: {
                    if (((*this).Nodes.Items[(i) as usize].Building) == (building)) {
                        return true;
                    }
                }
                i.postfix_inc();
            }
        }
        return false;
    }
}
impl BaseClass {
    pub unsafe fn Get_Node(
        this: *mut Self,
        mut building: *mut BuildingClass,
    ) -> *mut BaseNodeClass {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Nodes.Count_)) {
                'for_body: {
                    if (((*this).Nodes.Items[(i) as usize].Building) == (building)) {
                        return (&mut (*this).Nodes.Items[(i) as usize] as *mut BaseNodeClass);
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}
impl BaseNodeList {
    pub unsafe fn Delete(this: *mut Self, node: *mut BaseNodeClass) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if ((&mut (*this).Items[(i) as usize] as *mut BaseNodeClass) == (node)) {
                        {
                            let mut j: i32 = i;
                            'loop_: while (((j) + (1)) < ((*this).Count_)) {
                                'for_body: {
                                    (*this).Items[(j) as usize] =
                                        (*this).Items[((j) + (1)) as usize];
                                }
                                j.postfix_inc();
                            }
                        }
                        (*this).Count_.postfix_dec();
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        if ((cell) < (0)) || ((cell) >= (64)) {
            cell = 0;
        }
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_23))
            [(cell) as usize];
    }
}
impl MapClass {
    pub unsafe fn Next_Object(this: *mut Self, mut obj: *mut ObjectClass) -> *mut ObjectClass {
        let mut idx: i32 = (unsafe { pooled_index_61(obj) });
        let mut next: i32 = (if ((idx) < (0)) { 0 } else { ((idx) + (1)) });
        if ((next) >= (8)) {
            return std::ptr::null_mut();
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_50))
            [(next) as usize] as *mut UnitClass);
    }
}
impl GadgetClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).OnOff = 1;
    }
}
impl GadgetClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).OnOff = 0;
    }
}
impl GadgetClass {
    pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
    }
}
impl GadgetClass {
    pub unsafe fn Set_Value(this: *mut Self, mut value: i32) {
        (*this).Value = value;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .GaugeSetValueCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastGaugeValue = value;
    }
}
impl GadgetClass {
    pub unsafe fn Get_Value(this: *mut Self) -> i32 {
        return (*this).Value;
    }
}
impl GadgetClass {
    pub unsafe fn Set_Direction(this: *mut Self, mut dir: i32) {
        (*this).Direction = dir;
    }
}
impl GadgetClass {
    pub unsafe fn Get_Direction(this: *mut Self) -> i32 {
        return (*this).Direction;
    }
}
impl ControlClass {}
impl TextButtonClass {}
impl ListClass {}
impl ListClass {
    pub unsafe fn Add_Item(this: *mut Self, mut item: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .AddItemCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastAddItemHash =
            (unsafe { hash_cstr_60(item) });
        if (((*this).Count_) < (16)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
}
impl ListClass {
    pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ListIndexOverride) >= (0))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ListIndexOverride;
        }
        return (*this).SelectedIndex;
    }
}
impl GaugeClass {}
impl GaugeClass {
    pub unsafe fn Set_Maximum(this: *mut Self, mut maximum: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .GaugeSetMaximumCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastGaugeMaximum = maximum;
    }
}
impl TriColorGaugeClass {}
impl TriColorGaugeClass {
    pub unsafe fn Use_Thumb(this: *mut Self, mut use_: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .ThumbCalls
            .postfix_inc();
    }
}
impl TriColorGaugeClass {
    pub unsafe fn Set_Maximum(this: *mut Self, mut maximum: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .GaugeSetMaximumCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastGaugeMaximum = maximum;
    }
}
impl TriColorGaugeClass {
    pub unsafe fn Set_Red_Limit(this: *mut Self, mut limit: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .RedLimitCalls
            .postfix_inc();
    }
}
impl TriColorGaugeClass {
    pub unsafe fn Set_Yellow_Limit(this: *mut Self, mut limit: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .YellowLimitCalls
            .postfix_inc();
    }
}
impl Dial8Class {}
impl TextLabelClass {}
impl TextLabelClass {}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .HidClearCalls
            .postfix_inc();
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .FillRectCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFillX1 = x1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFillY1 = y1;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFillX2 = x2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFillY2 = y2;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFillColor = color;
    }
}
impl KeyboardClass {
    pub unsafe fn Down(mut key: i32) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .KeyboardDownCalls
            .postfix_inc();
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).KeyboardDownResult)
            != (0));
    }
}
impl TickCountClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).TickValue as i32);
    }
}
impl MouseClass {
    pub unsafe fn One_Time(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MouseOneTimeCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Init_IO(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MouseInitIOCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn AI(this: *mut Self, input: *mut i32, mut x: i32, mut y: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MouseAICalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastMouseAIInput = (*input);
    }
}
impl MouseClass {
    pub unsafe fn Draw_It(this: *mut Self, mut forced: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MouseDrawItCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Read_INI(this: *mut Self, mut buffer: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MouseReadINICalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Write_INI(this: *mut Self, mut buffer: *mut libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MouseWriteINICalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Scroll_Map(
        this: *mut Self,
        mut facing: i32,
        distance: *mut i32,
        mut really: bool,
    ) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MouseScrollMapCalls
            .postfix_inc();
        return true;
    }
}
impl MouseClass {
    pub unsafe fn Render(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .RenderCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Unselect_All(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .UnselectAllCalls
            .postfix_inc();
        (unsafe {
            SelectedObjectsType::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
            )
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)).Items
                        [(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl MouseClass {
    pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .SetTacticalCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastTacticalCoord =
            (coord as i64);
        (*this).TacticalCoord = coord;
    }
}
impl MouseClass {
    pub unsafe fn Set_Cursor_Pos(this: *mut Self, mut cell: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .SetCursorPosCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastCursorPosCell = cell;
    }
}
impl MissionClass {
    pub unsafe fn Mission_Name(mut mission: MissionType) -> *const libc::c_char {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MissionNameCalls
            .postfix_inc();
        if (((mission as i32) == (MissionType_MISSION_NONE as i32)) || ((mission as i32) < (0)))
            || ((mission as i32) >= (MissionType_MISSION_COUNT as i32))
        {
            return c"None".as_ptr();
        }
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut Missions_63))[(mission) as usize];
    }
}
static mut Missions_63: std::cell::LazyCell<[*const libc::c_char; 22]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"Sleep".as_ptr(),
            c"Attack".as_ptr(),
            c"Move".as_ptr(),
            c"Retreat".as_ptr(),
            c"Guard".as_ptr(),
            c"Sticky".as_ptr(),
            c"Enter".as_ptr(),
            c"Capture".as_ptr(),
            c"Harvest".as_ptr(),
            c"Area Guard".as_ptr(),
            c"Return".as_ptr(),
            c"Stop".as_ptr(),
            c"Ambush".as_ptr(),
            c"Hunt".as_ptr(),
            c"Timed Hunt".as_ptr(),
            c"Unload".as_ptr(),
            c"Sabotage".as_ptr(),
            c"Construction".as_ptr(),
            c"Selling".as_ptr(),
            c"Repair".as_ptr(),
            c"Rescue".as_ptr(),
            c"Missile".as_ptr(),
        ]
    });
pub unsafe fn Click_Cell_Calc_64(mut x: i32, mut y: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .ClickCellCalcCalls
        .postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ClickCellResult;
}
pub unsafe fn Cell_Object_65(mut cell: i32, mut x: i32, mut y: i32) -> *mut ObjectClass {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .CellObjectCalls
        .postfix_inc();
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).CellObjectResult) < (0)) {
        return std::ptr::null_mut();
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_50))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).CellObjectResult) as usize]
        as *mut UnitClass);
}
pub unsafe fn Pixel_To_Coord_66(mut x: i32, mut y: i32) -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).PixelCoordResult as i32);
}
pub unsafe fn Get_Mouse_X_67() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31))).MouseQX;
}
pub unsafe fn Get_Mouse_Y_68() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31))).MouseQY;
}
pub unsafe fn Is_Spot_Free_69(mut coord: i32) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .SpotFreeCalls
        .postfix_inc();
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SpotFreeResult) != (0));
}
pub unsafe fn Closest_Free_Spot_70(mut coord: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .ClosestCalls
        .postfix_inc();
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ClosestResult as i32);
}
pub unsafe fn Set_Default_Mouse_71(mut shape: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .DefaultMouseCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastDefaultMouse = shape;
}
pub unsafe fn Override_Mouse_Shape_72(mut shape: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .OverrideMouseCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastOverrideMouse = shape;
}
pub unsafe fn Flag_To_Redraw_73(mut redraw: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .FlagRedrawCalls
        .postfix_inc();
}
pub unsafe fn Flag_Cell_74(mut cell: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .FlagCellCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFlagCell = cell;
}
pub unsafe fn Add_A_Button_75(gadget: *mut GadgetClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .AddButtonCalls
        .postfix_inc();
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).AddSeqLen) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).AddSeq
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
                .AddSeqLen
                .postfix_inc()) as usize] = (*gadget).Id;
    }
}
pub unsafe fn Remove_A_Button_76(gadget: *mut GadgetClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .RemoveButtonCalls
        .postfix_inc();
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).RemoveSeqLen) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).RemoveSeq
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
                .RemoveSeqLen
                .postfix_inc()) as usize] = (*gadget).Id;
    }
}
pub unsafe fn Do_Menu_77(mut menus: *mut *const libc::c_char, mut hidden: bool) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .DoMenuCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastDoMenuHash = (unsafe {
        hash_cstr_60(
            if (!(menus).is_null()) && (!(*menus.offset((0) as isize)).is_null()) {
                (*menus.offset((0) as isize))
            } else {
                c"".as_ptr()
            },
        )
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).DoMenuPos)
        < ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).DoMenuSeqLen))
    {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).DoMenuSeq
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
                .DoMenuPos
                .postfix_inc()) as usize];
    }
    return -1_i32;
}
pub unsafe fn Go_Editor_78(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .GoEditorCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastGoEditorValue = value;
}
pub unsafe fn Prog_End_79() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .ProgEndCalls
        .postfix_inc();
}
pub unsafe fn Start_Scenario_80(mut name: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .StartScenarioCalls
        .postfix_inc();
    (unsafe {
        libc::snprintf(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
                .LastStartScenarioName
                .as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            c"%s".as_ptr() as *const libc::c_char,
            (if !(name).is_null() {
                name
            } else {
                c"".as_ptr()
            }),
        )
    });
}
pub unsafe fn WWGetPrivateProfileInt_81(
    mut section: *const libc::c_char,
    mut key: *const libc::c_char,
    mut def: i32,
    mut buffer: *mut libc::c_char,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .WWGetProfileCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastWWGetSectionHash =
        (unsafe { hash_cstr_60(section) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastWWGetKeyHash =
        (unsafe { hash_cstr_60(key) });
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).WWGetProfileResult;
}
pub unsafe fn WWWritePrivateProfileInt_82(
    mut section: *const libc::c_char,
    mut key: *const libc::c_char,
    mut value: i32,
    mut buffer: *mut libc::c_char,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .WWWriteProfileCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastWWWriteValue = value;
    return 1;
}
pub unsafe fn Text_String_83(mut text: i32) -> *const libc::c_char {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .TextStringCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastTextStringId = text;
    (unsafe {
        libc::snprintf(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TextStringBuf_59)).as_mut_ptr()
                as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 32]>() as usize,
            c"TXT%d".as_ptr() as *const libc::c_char,
            (text),
        )
    });
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut TextStringBuf_59)).as_mut_ptr())
        .cast_const();
}
pub unsafe fn As_Target_84(mut cell: i32) -> i32 {
    return (cell as i32);
}
pub unsafe fn Hide_Mouse_85() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_86() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back_87() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn fancy_record_88(
    mut text_hash: i64,
    mut x: i32,
    mut y: i32,
    mut back: i32,
    mut flags: i32,
    mut quant: i64,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .FancyCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFancyTextHash = text_hash;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFancyX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFancyY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFancyBack = back;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFancyFlags = flags;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFancyQuant = quant;
}
pub unsafe fn Fancy_Text_Print_89(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
) {
    (unsafe { fancy_record_88((unsafe { hash_cstr_60(text) }), x, y, back, flags, 0_i64) });
}
pub unsafe fn Fancy_Text_Print_90(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
    mut quant: i32,
) {
    (unsafe {
        fancy_record_88(
            (unsafe { hash_cstr_60(text) }),
            x,
            y,
            back,
            flags,
            (quant as i64),
        )
    });
}
pub unsafe fn Hires_Retrieve_91(mut filename: *const libc::c_char) -> *const ::libc::c_void {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuffStorage_58)).as_mut_ptr()
        as *const ::libc::c_void);
}
impl CCMessageBoxClass {
    pub unsafe fn Process(
        this: *mut Self,
        mut message: *const libc::c_char,
        mut yes: i32,
        mut no: i32,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MessageBoxCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastMessageHash =
            (unsafe { hash_cstr_60(message) });
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).MessageBoxResult;
    }
}
pub unsafe fn CCMessageBox_92() -> *mut CCMessageBoxClass {
    return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut messageBox_55));
}
impl MapEditClass {
    pub unsafe fn Placement_Dialog(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubPlacementDialogCalls
            .postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).PlacementDialogResult;
    }
}
impl MapEditClass {
    pub unsafe fn Start_Placement(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubStartPlacementCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Place_Object(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubPlaceObjectCalls
            .postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).PlaceObjectResult;
    }
}
impl MapEditClass {
    pub unsafe fn Cancel_Placement(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubCancelPlacementCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Place_Next(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubPlaceNextCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Place_Prev(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubPlacePrevCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Place_Next_Category(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubPlaceNextCategoryCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Place_Prev_Category(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubPlacePrevCategoryCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Place_Home(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubPlaceHomeCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Toggle_House(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubToggleHouseCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Set_House_Buttons(
        this: *mut Self,
        mut house: i32,
        mut btnlist: *mut GadgetClass,
        mut base_id: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .SetHouseButtonsCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastHouseButtonsHouse =
            (house as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastHouseButtonsBase = base_id;
    }
}
impl MapEditClass {
    pub unsafe fn Start_Trigger_Placement(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubStartTriggerPlacementCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Stop_Trigger_Placement(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubStopTriggerPlacementCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Place_Trigger(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubPlaceTriggerCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Start_Base_Building(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubStartBaseBuildingCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Cancel_Base_Building(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubCancelBaseBuildingCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Build_Base_To(this: *mut Self, mut percent: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubBuildBaseToCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastBuildBasePercent = percent;
    }
}
impl MapEditClass {
    pub unsafe fn New_Scenario(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubNewScenarioCalls
            .postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).NewScenarioResult;
    }
}
impl MapEditClass {
    pub unsafe fn Load_Scenario(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubLoadScenarioCalls
            .postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LoadScenarioResult;
    }
}
impl MapEditClass {
    pub unsafe fn Save_Scenario(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubSaveScenarioCalls
            .postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SaveScenarioResult;
    }
}
impl MapEditClass {
    pub unsafe fn Size_Map(this: *mut Self, mut x: i32, mut y: i32, mut w: i32, mut h: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubSizeMapCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastSizeMapX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastSizeMapY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastSizeMapW = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastSizeMapH = h;
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SizeMapResult;
    }
}
impl MapEditClass {
    pub unsafe fn Scenario_Dialog(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubScenarioDialogCalls
            .postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ScenarioDialogResult;
    }
}
impl MapEditClass {
    pub unsafe fn Handle_Triggers(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubHandleTriggersCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Select_Trigger(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubSelectTriggerCalls
            .postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SelectTriggerResult;
    }
}
impl MapEditClass {
    pub unsafe fn Edit_Trigger(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubEditTriggerCalls
            .postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).EditTriggerResult;
    }
}
impl MapEditClass {
    pub unsafe fn Import_Triggers(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubImportTriggersCalls
            .postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ImportTriggersResult;
    }
}
impl MapEditClass {
    pub unsafe fn Import_Teams(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubImportTeamsCalls
            .postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ImportTeamsResult;
    }
}
impl MapEditClass {
    pub unsafe fn Handle_Teams(this: *mut Self, mut caption: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubHandleTeamsCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Select_Team(this: *mut Self, mut caption: *const libc::c_char) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubSelectTeamCalls
            .postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SelectTeamResult;
    }
}
impl MapEditClass {
    pub unsafe fn Edit_Team(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubEditTeamCalls
            .postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).EditTeamResult;
    }
}
impl MapEditClass {
    pub unsafe fn Team_Members(this: *mut Self, mut house: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubTeamMembersCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastTeamMembersHouse =
            (house as i32);
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).TeamMembersResult;
    }
}
impl MapEditClass {
    pub unsafe fn Draw_Member(
        this: *mut Self,
        mut ptr: *const TechnoTypeClass,
        mut index: i32,
        mut quant: i32,
        mut house: i32,
        mut pic_x: i32,
        mut pic_y: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubDrawMemberCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Build_Mission_List(
        this: *mut Self,
        mut missioncount: i32,
        mut missions: *mut ::libc::c_void,
        mut missionbuf: *mut [libc::c_char; 20],
        mut list: *mut ListClass,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubBuildMissionListCalls
            .postfix_inc();
    }
}
pub unsafe fn CNC_MAPEDIT_TD_Record_Get_93() -> *mut MapeditTdStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        as *mut MapeditTdStubRecord);
}
pub unsafe fn CNC_MAPEDIT_TD_Record_Reset_94() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            as *mut MapeditTdStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapeditTdStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            as *mut MapeditTdStubRecord) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_49)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TechnoTypeClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_49)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_50))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[UnitClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_50)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_51)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_51)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_52)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TriggerClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_52)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_23)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[CellClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_23)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_22)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut TriggerClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_22)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_53))
                as *mut KeyboardClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_53))
            as *mut KeyboardClass) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_24))
            as *mut BaseClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<BaseClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_24)) as *mut BaseClass)
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25))
            as *mut SelectedObjectsType) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SelectedObjectsType>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25))
            as *mut SelectedObjectsType) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_44)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_44)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_49))[(i) as usize].Idx =
                    i;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_49))[(i) as usize]
                    .OwnableMask = 3;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_50))[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_51))[(i) as usize].Idx =
                    i;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_51))[(i) as usize]
                    .FlagHome = -1_i32;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_52))[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_23))[(i) as usize]
                    .Trigger = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_21)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_34)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_19)) =
        ScenarioPlayerType_SCEN_PLAYER_GDI;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_37)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_38)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_39)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_40)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_41)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Passable_42)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_43)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_45)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_46)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_47)) = 32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_48)) = 32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).HouseCount = 16;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SpotFreeResult = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ClickCellResult = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).CellObjectResult = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ListIndexOverride = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).TickValue = 0_i64;
}
pub unsafe fn CNC_MAPEDIT_TD_Object_Set_95(mut idx: i32, mut field: i32, mut value: i64) {
    let mut o: *mut UnitClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_50))[(idx) as usize]
            as *mut UnitClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*o).IsTechnoFlag = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 1 => {
                (*o).IsInfantryFlag = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 2 => {
                (*o).RTTI = (value as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*o).Coord = (value as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*o).Strength = (value as i32);
                break 'switch;
            }
            __v if __v == 5 => {
                (*o).Mission = (value as i32);
                break 'switch;
            }
            __v if __v == 6 => {
                (*o).HealthRatio = (value as i32);
                break 'switch;
            }
            __v if __v == 7 => {
                (*o).OwnerHouse = (value as i32);
                break 'switch;
            }
            __v if __v == 8 => {
                (*o).TypePtr = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_49))
                    [(value) as usize] as *mut TechnoTypeClass);
                break 'switch;
            }
            __v if __v == 9 => {
                (*o).Trigger = if ((value) < (0_i64)) {
                    std::ptr::null_mut()
                } else {
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_52))
                        [(value) as usize] as *mut TriggerClass)
                };
                break 'switch;
            }
            __v if __v == 10 => {
                (*o).PrimaryFacing.Value = (value as i32);
                break 'switch;
            }
            __v if __v == 11 => {
                (*o).House = if ((value) < (0_i64)) {
                    std::ptr::null_mut()
                } else {
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_51))
                        [(value) as usize] as *mut HouseClass)
                };
                break 'switch;
            }
            __v if __v == 12 => {
                (*o).SecondaryFacing.Value = (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDIT_TD_Object_Name_Set_96(mut idx: i32, mut name: *const libc::c_char) {}
pub unsafe fn CNC_MAPEDIT_TD_Type_Set_97(mut idx: i32, mut field: i32, mut value: i64) {
    let mut t: *mut TechnoTypeClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_49))[(idx) as usize]
            as *mut TechnoTypeClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*t).RTTI = (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*t).OwnableMask = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*t).MaxStrength = (value as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*t).IsTurretEquipped = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 4 => {
                (*t).Name = (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDIT_TD_TypeName_Set_98(mut idx: i32, mut name: *const libc::c_char) {
    if ((!(name).is_null()) && ((idx) >= (0))) && ((idx) < (64)) {
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_49))[(idx) as usize]
                    .IniName
                    .as_mut_ptr() as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 32]>() as usize,
                c"%s".as_ptr() as *const libc::c_char,
                (name),
            )
        });
    }
}
pub unsafe fn CNC_MAPEDIT_TD_Cell_Set_99(mut cell: i32, mut field: i32, mut value: i64) {
    let mut c: *mut CellClass = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_23))
        [(cell) as usize] as *mut CellClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*c).IsWaypoint = (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*c).IsTrigger = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*c).TType = (value as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*c).TIcon = (value as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*c).Overlay = (value as i32);
                break 'switch;
            }
            __v if __v == 5 => {
                (*c).OverlayData = (value as i32);
                break 'switch;
            }
            __v if __v == 6 => {
                (*c).Smudge = (value as i32);
                break 'switch;
            }
            __v if __v == 7 => {
                (*c).Trigger = if ((value) < (0_i64)) {
                    std::ptr::null_mut()
                } else {
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_52))
                        [(value) as usize] as *mut TriggerClass)
                };
                break 'switch;
            }
            __v if __v == 8 => {
                (*c).Occupier = if ((value) < (0_i64)) {
                    std::ptr::null_mut()
                } else {
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_50))
                        [(value) as usize] as *mut UnitClass)
                };
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDIT_TD_CellTrigger_Set_100(mut cell: i32, mut tidx: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_22))[(cell) as usize] =
        if ((tidx) < (0)) {
            std::ptr::null_mut()
        } else {
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_52))[(tidx) as usize]
                as *mut TriggerClass)
        };
}
pub unsafe fn CNC_MAPEDIT_TD_Trigger_Set_101(mut idx: i32, mut attaches: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_52))[(idx) as usize].Idx = idx;
}
pub unsafe fn CNC_MAPEDIT_TD_House_Set_102(mut idx: i32, mut field: i32, mut value: i64) {
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_51))[(idx) as usize]
                    .FlagHome = (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDIT_TD_HouseCount_Set_103(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).HouseCount = value;
}
pub unsafe fn CNC_MAPEDIT_TD_BaseNode_Set_104(mut pos: i32, mut pooled_idx: i32, mut coord: i64) {
    if ((pos) < (0)) || ((pos) >= (4)) {
        return;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_24))
        .Nodes
        .Items[(pos) as usize]
        .Building = if ((pooled_idx) < (0)) {
        std::ptr::null_mut()
    } else {
        ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_50))
            [(pooled_idx) as usize] as *mut UnitClass) as *mut UnitClass
            as *mut BuildingClass)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_24))
        .Nodes
        .Items[(pos) as usize]
        .Coord = (coord as i32);
    if (((pos) + (1))
        > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Base_24))
            .Nodes
            .Count_))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_24))
            .Nodes
            .Count_ = ((pos) + (1));
    }
}
pub unsafe fn CNC_MAPEDIT_TD_Mouse_Set_105(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_53)).MouseQX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_53)).MouseQY = y;
}
pub unsafe fn CNC_MAPEDIT_TD_Tick_Set_106(mut value: i64) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).TickValue = value;
}
pub unsafe fn CNC_MAPEDIT_TD_Frame_Set_107(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_38)) = value;
}
pub unsafe fn CNC_MAPEDIT_TD_UnknownKey_Set_108(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_39)) = value;
}
pub unsafe fn CNC_MAPEDIT_TD_Debug_Set_109(mut which: i32, mut value: i32) {
    if ((which) == (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_40)) = ((value) != (0));
    } else if ((which) == (1)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_41)) = ((value) != (0));
    } else if ((which) == (2)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Passable_42)) = ((value) != (0));
    }
}
pub unsafe fn CNC_MAPEDIT_TD_ScenPlayer_Set_110(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_19)) =
        ((value) as ScenarioPlayerType);
}
pub unsafe fn CNC_MAPEDIT_TD_ScenarioInit_Set_111(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_37)) = value;
}
pub unsafe fn CNC_MAPEDIT_TD_DoMenu_Set_112(mut pos: i32, mut result: i32) {
    if ((pos) >= (0)) && ((pos) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).DoMenuSeq[(pos) as usize] =
            result;
        if (((pos) + (1))
            > ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).DoMenuSeqLen))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).DoMenuSeqLen =
                ((pos) + (1));
        }
    }
}
pub unsafe fn CNC_MAPEDIT_TD_MessageBox_Set_113(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).MessageBoxResult = result;
}
pub unsafe fn CNC_MAPEDIT_TD_WWGetProfile_Set_114(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).WWGetProfileResult = result;
}
pub unsafe fn CNC_MAPEDIT_TD_KeyboardDown_Set_115(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).KeyboardDownResult = result;
}
pub unsafe fn CNC_MAPEDIT_TD_ClickCell_Set_116(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ClickCellResult = value;
}
pub unsafe fn CNC_MAPEDIT_TD_CellObject_Set_117(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).CellObjectResult = value;
}
pub unsafe fn CNC_MAPEDIT_TD_PixelCoord_Set_118(mut value: i64) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).PixelCoordResult = value;
}
pub unsafe fn CNC_MAPEDIT_TD_SpotFree_Set_119(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SpotFreeResult = result;
}
pub unsafe fn CNC_MAPEDIT_TD_ClosestSpot_Set_120(mut value: i64) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ClosestResult = value;
}
pub unsafe fn CNC_MAPEDIT_TD_CanEnter_Set_121(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).CanEnterResult = result;
}
pub unsafe fn CNC_MAPEDIT_TD_ListIndex_Set_122(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ListIndexOverride = value;
}
pub unsafe fn CNC_MAPEDIT_TD_MapCell_Set_123(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_45)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_46)) = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_47)) = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_48)) = h;
}
pub unsafe fn CNC_MAPEDIT_TD_ScenarioName_Set_124(mut name: *const libc::c_char) {
    (unsafe {
        libc::snprintf(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_44)).as_mut_ptr()
                as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            c"%s".as_ptr() as *const libc::c_char,
            (if !(name).is_null() {
                name
            } else {
                c"".as_ptr()
            }),
        )
    });
}
pub unsafe fn CNC_MAPEDIT_TD_Result_Set_125(mut which: i32, mut result: i32) {
    'switch: {
        match { which } {
            __v if __v == 0 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).PlacementDialogResult =
                    result;
                break 'switch;
            }
            __v if __v == 1 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).PlaceObjectResult =
                    result;
                break 'switch;
            }
            __v if __v == 2 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).NewScenarioResult =
                    result;
                break 'switch;
            }
            __v if __v == 3 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LoadScenarioResult =
                    result;
                break 'switch;
            }
            __v if __v == 4 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SaveScenarioResult =
                    result;
                break 'switch;
            }
            __v if __v == 5 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SizeMapResult = result;
                break 'switch;
            }
            __v if __v == 6 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ScenarioDialogResult =
                    result;
                break 'switch;
            }
            __v if __v == 7 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SelectTriggerResult =
                    result;
                break 'switch;
            }
            __v if __v == 8 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).EditTriggerResult =
                    result;
                break 'switch;
            }
            __v if __v == 9 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ImportTriggersResult =
                    result;
                break 'switch;
            }
            __v if __v == 10 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ImportTeamsResult =
                    result;
                break 'switch;
            }
            __v if __v == 11 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SelectTeamResult =
                    result;
                break 'switch;
            }
            __v if __v == 12 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).EditTeamResult = result;
                break 'switch;
            }
            __v if __v == 13 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).TeamMembersResult =
                    result;
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDIT_TD_CurrentObject_Set_126(mut idx: i32, mut count: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)).Count_ = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)).Items
                    [(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    if ((count) > (0)) && ((idx) >= (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)).Items[(0) as usize] =
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_50))[(idx) as usize]
                as *mut UnitClass);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)).Count_ = count;
    }
}
pub unsafe fn CNC_MAPEDIT_TD_Pooled_Ptr_127(mut idx: i32) -> *mut ObjectClass {
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_50))[(idx) as usize]
        as *mut UnitClass);
}
pub unsafe fn CNC_MAPEDIT_TD_Type_Ptr_128(mut idx: i32) -> *mut ObjectTypeClass {
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TypeTable_49))[(idx) as usize]
        as *mut TechnoTypeClass);
}
pub unsafe fn CNC_MAPEDIT_TD_House_Ptr_129(mut idx: i32) -> *mut HouseClass {
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_51))[(idx) as usize]
        as *mut HouseClass);
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl DefaultConstructibleUnsafe for MapEditClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ScenVar).write((0 as libc::c_char));
        (&raw mut (*this).Objects).write([std::ptr::null(); 64]);
        (&raw mut (*this).ObjCount).write(0_i32);
        (&raw mut (*this).LastChoice).write(0_i32);
        (&raw mut (*this).LastHouse).write(0_i32);
        (&raw mut (*this).GrabbedObject).write(std::ptr::null_mut());
        (&raw mut (*this).GrabOffset).write(0_i32);
        (&raw mut (*this).LastClickTime).write(0_u32);
        (&raw mut (*this).NumType).write([0_i32; 8]);
        (&raw mut (*this).TypeOffset).write([0_i32; 8]);
        (&raw mut (*this).CurTrigger).write(std::ptr::null_mut());
        (&raw mut (*this).CurTeam).write(std::ptr::null_mut());
        (&raw mut (*this).Changed).write(0_i32);
        (&raw mut (*this).LMouseDown).write(0_i32);
        (&raw mut (*this).BaseBuilding).write(0_i32);
        (&raw mut (*this).BasePercent).write(0_i32);
        (&raw mut (*this).GDIButton).write(std::ptr::null_mut());
        (&raw mut (*this).NODButton).write(std::ptr::null_mut());
        (&raw mut (*this).NeutralButton).write(std::ptr::null_mut());
        (&raw mut (*this).Multi1Button).write(std::ptr::null_mut());
        (&raw mut (*this).Multi2Button).write(std::ptr::null_mut());
        (&raw mut (*this).Multi3Button).write(std::ptr::null_mut());
        (&raw mut (*this).Multi4Button).write(std::ptr::null_mut());
        (&raw mut (*this).MissionList).write(std::ptr::null_mut());
        (&raw mut (*this).HealthGauge).write(std::ptr::null_mut());
        (&raw mut (*this).FacingDial).write(std::ptr::null_mut());
        (&raw mut (*this).MapArea).write(std::ptr::null_mut());
        (&raw mut (*this).HealthText).write(std::ptr::null_mut());
        (&raw mut (*this).BaseGauge).write(std::ptr::null_mut());
        (&raw mut (*this).BaseLabel).write(std::ptr::null_mut());
        (*this).ScenVar = ScenarioVarType_SCEN_VAR_A;
        (*this).ObjCount = 0;
        (*this).LastChoice = 0;
        (*this).LastHouse = (anon_18_HOUSE_GOOD as i32);
        (*this).GrabbedObject = std::ptr::null_mut();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (8)) {
                'for_body: {
                    (*this).NumType[(i) as usize] = 0;
                    (*this).TypeOffset[(i) as usize] = 0;
                }
                i.postfix_inc();
            }
        }
        (*this).Waypoint[(26) as usize] = 0;
        (*this).CurrentCell = 0;
        (*this).CurTrigger = std::ptr::null_mut();
        (*this).Changed = 0;
        (*this).LMouseDown = 0;
        (*this).BaseBuilding = 0;
        (*this).BasePercent = 100;
    }
}
pub static mut MapEditMissions_36: std::cell::LazyCell<[MissionType; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            MissionType_MISSION_GUARD,
            MissionType_MISSION_STICKY,
            MissionType_MISSION_HARVEST,
            MissionType_MISSION_GUARD_AREA,
            MissionType_MISSION_RETURN,
            MissionType_MISSION_AMBUSH,
            MissionType_MISSION_HUNT,
            MissionType_MISSION_SLEEP,
        ]
    });
pub static mut HealthBuf_35: std::cell::LazyCell<[libc::c_char; 20]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 20] });
impl MapEditClass {
    pub unsafe fn One_Time(this: *mut Self) {
        (unsafe { MouseClass::One_Time(this) });
        (*this).MapArea = {
            let __p: *mut ControlClass = Box::leak(Box::new(<ControlClass>::zero_init()));
            ControlClass::construct(
                __p,
                (anon_17_MAP_AREA as i32),
                0,
                16,
                624,
                384,
                ((GadgetClass_GadgetFlags_LEFTPRESS as i32)
                    | (GadgetClass_GadgetFlags_LEFTRELEASE as i32)),
                false,
            );
            __p
        };
        (*this).GDIButton = {
            let __p: *mut TextButtonClass = Box::leak(Box::new(<TextButtonClass>::zero_init()));
            TextButtonClass::construct(
                __p,
                (anon_17_POPUP_GDI as i32),
                c"GDI".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_17_POPUP_GDI_X as i32),
                (anon_17_POPUP_GDI_Y as i32),
                (anon_17_POPUP_GDI_W as i32),
                (anon_17_POPUP_GDI_H as i32),
            );
            __p
        };
        (*this).NODButton = {
            let __p: *mut TextButtonClass = Box::leak(Box::new(<TextButtonClass>::zero_init()));
            TextButtonClass::construct(
                __p,
                (anon_17_POPUP_NOD as i32),
                c"NOD".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_17_POPUP_NOD_X as i32),
                (anon_17_POPUP_NOD_Y as i32),
                (anon_17_POPUP_NOD_W as i32),
                (anon_17_POPUP_NOD_H as i32),
            );
            __p
        };
        (*this).NeutralButton = {
            let __p: *mut TextButtonClass = Box::leak(Box::new(<TextButtonClass>::zero_init()));
            TextButtonClass::construct(
                __p,
                (anon_17_POPUP_NEUTRAL as i32),
                c"Neutral".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_17_POPUP_NEUTRAL_X as i32),
                (anon_17_POPUP_NEUTRAL_Y as i32),
                (anon_17_POPUP_NEUTRAL_W as i32),
                (anon_17_POPUP_NEUTRAL_H as i32),
            );
            __p
        };
        (*this).Multi1Button = {
            let __p: *mut TextButtonClass = Box::leak(Box::new(<TextButtonClass>::zero_init()));
            TextButtonClass::construct(
                __p,
                (anon_17_POPUP_MULTI1 as i32),
                c"M1".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_17_POPUP_MULTI1_X as i32),
                (anon_17_POPUP_MULTI1_Y as i32),
                (anon_17_POPUP_MULTI1_W as i32),
                (anon_17_POPUP_MULTI1_H as i32),
            );
            __p
        };
        (*this).Multi2Button = {
            let __p: *mut TextButtonClass = Box::leak(Box::new(<TextButtonClass>::zero_init()));
            TextButtonClass::construct(
                __p,
                (anon_17_POPUP_MULTI2 as i32),
                c"M2".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_17_POPUP_MULTI2_X as i32),
                (anon_17_POPUP_MULTI2_Y as i32),
                (anon_17_POPUP_MULTI2_W as i32),
                (anon_17_POPUP_MULTI2_H as i32),
            );
            __p
        };
        (*this).Multi3Button = {
            let __p: *mut TextButtonClass = Box::leak(Box::new(<TextButtonClass>::zero_init()));
            TextButtonClass::construct(
                __p,
                (anon_17_POPUP_MULTI3 as i32),
                c"M3".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_17_POPUP_MULTI3_X as i32),
                (anon_17_POPUP_MULTI3_Y as i32),
                (anon_17_POPUP_MULTI3_W as i32),
                (anon_17_POPUP_MULTI3_H as i32),
            );
            __p
        };
        (*this).Multi4Button = {
            let __p: *mut TextButtonClass = Box::leak(Box::new(<TextButtonClass>::zero_init()));
            TextButtonClass::construct(
                __p,
                (anon_17_POPUP_MULTI4 as i32),
                c"M4".as_ptr(),
                ((((1) | (4)) | (8)) | (16)),
                (anon_17_POPUP_MULTI4_X as i32),
                (anon_17_POPUP_MULTI4_Y as i32),
                (anon_17_POPUP_MULTI4_W as i32),
                (anon_17_POPUP_MULTI4_H as i32),
            );
            __p
        };
        (*this).MissionList = {
            let __p: *mut ListClass = Box::leak(Box::new(<ListClass>::zero_init()));
            ListClass::construct(
                __p,
                (anon_17_POPUP_MISSIONLIST as i32),
                (anon_17_POPUP_MISSION_X as i32),
                (anon_17_POPUP_MISSION_Y as i32),
                (anon_17_POPUP_MISSION_W as i32),
                (anon_17_POPUP_MISSION_H as i32),
                (((4) | (8)) | (16)),
                (unsafe { Hires_Retrieve_91(c"BTN-UP.SHP".as_ptr()) }),
                (unsafe { Hires_Retrieve_91(c"BTN-DN.SHP".as_ptr()) }),
            );
            __p
        };
        {
            let mut i: i32 = 0;
            'loop_: while ((i as usize)
                < ((::std::mem::size_of::<[MissionType; 8]>() as usize)
                    .wrapping_div((::std::mem::size_of::<MissionType>() as usize))))
            {
                'for_body: {
                    (unsafe {
                        ListClass::Add_Item(
                            &raw mut (*(*this).MissionList),
                            (unsafe {
                                MissionClass::Mission_Name(
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MapEditMissions_36,
                                    ))[(i) as usize],
                                )
                            }),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        (*this).HealthGauge = {
            let __p: *mut TriColorGaugeClass =
                Box::leak(Box::new(<TriColorGaugeClass>::zero_init()));
            TriColorGaugeClass::construct(
                __p,
                (anon_17_POPUP_HEALTHGAUGE as i32),
                (anon_17_POPUP_HEALTH_X as i32),
                (anon_17_POPUP_HEALTH_Y as i32),
                (anon_17_POPUP_HEALTH_W as i32),
                (anon_17_POPUP_HEALTH_H as i32),
            );
            __p
        };
        (unsafe { TriColorGaugeClass::Use_Thumb(&raw mut (*(*this).HealthGauge), true) });
        (unsafe { TriColorGaugeClass::Set_Maximum(&raw mut (*(*this).HealthGauge), 256) });
        (unsafe {
            TriColorGaugeClass::Set_Red_Limit(&raw mut (*(*this).HealthGauge), ((63) - (1)))
        });
        (unsafe {
            TriColorGaugeClass::Set_Yellow_Limit(&raw mut (*(*this).HealthGauge), ((127) - (1)))
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HealthBuf_35))[(0) as usize] =
            (0 as libc::c_char);
        (*this).HealthText = {
            let __p: *mut TextLabelClass = Box::leak(Box::new(<TextLabelClass>::zero_init()));
            TextLabelClass::construct_1(
                __p,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HealthBuf_35)).as_mut_ptr(),
                ((anon_17_POPUP_HEALTH_X as i32) + ((anon_17_POPUP_HEALTH_W as i32) / (2))),
                (((anon_17_POPUP_HEALTH_Y as i32) + (anon_17_POPUP_HEALTH_H as i32)) + (1)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CC_GREEN_26)),
                ((((1) | (64)) | (4)) | (8)),
            );
            __p
        };
        (*this).FacingDial = {
            let __p: *mut Dial8Class = Box::leak(Box::new(<Dial8Class>::zero_init()));
            Dial8Class::construct(
                __p,
                (anon_17_POPUP_FACINGDIAL as i32),
                (anon_17_POPUP_FACEBOX_X as i32),
                (anon_17_POPUP_FACEBOX_Y as i32),
                (anon_17_POPUP_FACEBOX_W as i32),
                (anon_17_POPUP_FACEBOX_H as i32),
                (0 as i32),
            );
            __p
        };
        (*this).BaseGauge = {
            let __p: *mut GaugeClass = Box::leak(Box::new(<GaugeClass>::zero_init()));
            GaugeClass::construct(
                __p,
                (anon_17_POPUP_BASEPERCENT as i32),
                (anon_17_POPUP_BASE_X as i32),
                (anon_17_POPUP_BASE_Y as i32),
                (anon_17_POPUP_BASE_W as i32),
                (anon_17_POPUP_BASE_H as i32),
            );
            __p
        };
        (*this).BaseLabel = {
            let __p: *mut TextLabelClass = Box::leak(Box::new(<TextLabelClass>::zero_init()));
            TextLabelClass::construct_2(
                __p,
                c"Base:".as_ptr(),
                ((anon_17_POPUP_BASE_X as i32) - (3)),
                (anon_17_POPUP_BASE_Y as i32),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CC_GREEN_26)),
                ((((2) | (16)) | (4)) | (8)),
            );
            __p
        };
        (unsafe { GaugeClass::Set_Maximum(&raw mut (*(*this).BaseGauge), 100) });
        (unsafe {
            let _value: i32 = (*this).BasePercent;
            GadgetClass::Set_Value(&raw mut (*(*this).BaseGauge), _value)
        });
    }
}
impl MapEditClass {
    pub unsafe fn Init_IO(this: *mut Self) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_40)) {
            (unsafe { MouseClass::Init_IO(this) });
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_34)) = std::ptr::null_mut();
            (unsafe { Add_A_Button_75(&mut (*(*this).BaseGauge)) });
            (unsafe { Add_A_Button_75(&mut (*(*this).BaseLabel)) });
            (unsafe { Add_A_Button_75(&mut (*(*this).MapArea)) });
        }
    }
}
impl MapEditClass {
    pub unsafe fn Read_INI(this: *mut Self, mut buffer: *mut libc::c_char) {
        (unsafe { MouseClass::Read_INI(this, buffer) });
        (*this).BasePercent = (unsafe {
            WWGetPrivateProfileInt_81(c"Basic".as_ptr(), c"Percent".as_ptr(), 0, buffer)
        });
        (unsafe {
            let _value: i32 = (*this).BasePercent;
            GadgetClass::Set_Value(&raw mut (*(*this).BaseGauge), _value)
        });
    }
}
impl MapEditClass {
    pub unsafe fn Write_INI(this: *mut Self, mut buffer: *mut libc::c_char) {
        (unsafe { MouseClass::Write_INI(this, buffer) });
        (unsafe {
            WWWritePrivateProfileInt_82(
                c"Basic".as_ptr(),
                c"Percent".as_ptr(),
                (*this).BasePercent,
                buffer,
            )
        });
    }
}
impl MapEditClass {
    pub unsafe fn Clear_List(this: *mut Self) {
        (*this).ObjCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (8)) {
                'for_body: {
                    (*this).NumType[(i) as usize] = 0;
                }
                i.postfix_inc();
            }
        }
    }
}
impl MapEditClass {
    pub unsafe fn Add_To_List(this: *mut Self, mut object: *const ObjectTypeClass) -> bool {
        if (!(object).is_null()) && (((*this).ObjCount) < (64)) {
            (*this).Objects[((*this).ObjCount.postfix_inc()) as usize] = object;
            'switch: {
                match { (unsafe { ObjectTypeClass::What_Am_I(&raw const (*object)) }) } {
                    __v if __v == (anon_20_RTTI_TEMPLATETYPE as i32) => {
                        (*this).NumType[(0) as usize].postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (anon_20_RTTI_OVERLAYTYPE as i32) => {
                        (*this).NumType[(1) as usize].postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (anon_20_RTTI_SMUDGETYPE as i32) => {
                        (*this).NumType[(2) as usize].postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (anon_20_RTTI_TERRAINTYPE as i32) => {
                        (*this).NumType[(3) as usize].postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (anon_20_RTTI_UNITTYPE as i32) => {
                        (*this).NumType[(4) as usize].postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (anon_20_RTTI_INFANTRYTYPE as i32) => {
                        (*this).NumType[(5) as usize].postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (anon_20_RTTI_AIRCRAFTTYPE as i32) => {
                        (*this).NumType[(6) as usize].postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (anon_20_RTTI_BUILDINGTYPE as i32) => {
                        (*this).NumType[(7) as usize].postfix_inc();
                        break 'switch;
                    }
                    _ => {}
                }
            };
            return (true);
        }
        return (false);
    }
}
impl MapEditClass {
    pub unsafe fn AI(this: *mut Self, input: *mut i32, mut x: i32, mut y: i32) {
        let mut rc: i32 = 0_i32;
        let mut mission: MissionType = (0 as libc::c_char);
        let mut strength: i32 = 0_i32;
        let mut cell: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut found: i32 = 0_i32;
        let mut waypt_idx: i32 = 0_i32;
        let mut node: *mut BaseNodeClass = std::ptr::null_mut();
        let mut house: i32 = 0_i32;
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_41)) {
            if ((*input) == ((60) | (8192))) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_37)) = 0;
                if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_40))
                    && ((*this).Changed != 0)
                {
                    rc = (unsafe {
                        CCMessageBoxClass::Process(
                            &raw mut (*(unsafe { CCMessageBox_92() })),
                            c"Save Changes?".as_ptr(),
                            200,
                            201,
                        )
                    });
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut HiddenPage_29,
                            )),
                        )
                    });
                    (unsafe { Flag_To_Redraw_73(true) });
                    (unsafe { MouseClass::Render(this) });
                    if ((rc) == (0)) {
                        if ((unsafe { MapEditClass::Save_Scenario(this) }) != (0)) {
                            (*input) = 0;
                        } else {
                            (*this).Changed = 0;
                            (unsafe {
                                Go_Editor_78(
                                    (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_40))
                                        as i32),
                                )
                            });
                        }
                    } else {
                        (unsafe {
                            Go_Editor_78(
                                (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_40))
                                    as i32),
                            )
                        });
                    }
                } else {
                    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_40)) {
                        (*this).Changed = 0;
                    }
                    (unsafe {
                        Go_Editor_78(
                            (!(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_40))
                                as i32),
                        )
                    });
                }
            }
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_40)) {
            (unsafe { MouseClass::AI(this, input, x, y) });
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_38)).postfix_inc();
        if ((((unsafe { Get_Mouse_X_67() }) > ((*this).TacPixelX))
            && ((unsafe { Get_Mouse_X_67() })
                < (((*this).TacPixelX)
                    + (unsafe { Lepton_To_Pixel_2(((*this).TacLeptonWidth as i32)) }))))
            && ((unsafe { Get_Mouse_Y_68() }) > ((*this).TacPixelY)))
            && ((unsafe { Get_Mouse_Y_68() })
                < (((*this).TacPixelY)
                    + (unsafe { Lepton_To_Pixel_2(((*this).TacLeptonHeight as i32)) })))
        {
            if !((*this).CurTrigger).is_null() {
                (unsafe { Override_Mouse_Shape_72(1) });
            } else {
                (unsafe { Override_Mouse_Shape_72(0) });
            }
        }
        if ((((unsafe { Get_Mouse_X_67() }) >= ((*this).TacPixelX))
            && ((unsafe { Get_Mouse_X_67() })
                <= (((*this).TacPixelX)
                    + (unsafe { Lepton_To_Pixel_2(((*this).TacLeptonWidth as i32)) }))))
            && ((unsafe { Get_Mouse_Y_68() }) >= ((*this).TacPixelY)))
            && ((unsafe { Get_Mouse_Y_68() })
                <= (((*this).TacPixelY)
                    + (unsafe { Lepton_To_Pixel_2(((*this).TacLeptonHeight as i32)) })))
        {
            cell = (unsafe {
                Click_Cell_Calc_64((unsafe { Get_Mouse_X_67() }), (unsafe { Get_Mouse_Y_68() }))
            });
            if ((cell) != (-1_i32)) {
                (unsafe { MouseClass::Set_Cursor_Pos(this, cell) });
                if !((*this).PendingObject).is_null() {
                    (unsafe { Flag_To_Redraw_73(true) });
                }
            }
        }
        rc = ((unsafe { MapEditClass::Mouse_Moved(this) }) as i32);
        if ((*this).LMouseDown != 0) && (rc != 0) {
            if !((*this).PendingObject).is_null() {
                (unsafe { Flag_To_Redraw_73(true) });
                if ((unsafe { MapEditClass::Place_Object(this) }) == (0)) {
                    (*this).Changed = 1;
                    (unsafe { MapEditClass::Start_Placement(this) });
                }
            } else {
                if !((*this).GrabbedObject).is_null() {
                    (unsafe { ObjectClass::Mark(&raw mut (*(*this).GrabbedObject), 3) });
                    if ((unsafe { MapEditClass::Move_Grabbed_Object(this) }) == (0)) {
                        (*this).Changed = 1;
                    }
                }
            }
        }
        'switch: {
            match { (*input) } {
                __v if __v == 514 => {
                    if !((*this).PendingObject).is_null() {
                        if ((*this).BaseBuilding != 0) {
                            (unsafe { MapEditClass::Cancel_Base_Building(this) });
                        } else {
                            (unsafe { MapEditClass::Cancel_Placement(this) });
                        }
                    }
                    if !((*this).CurTrigger).is_null() {
                        (unsafe { MapEditClass::Stop_Trigger_Placement(this) });
                    }
                    if ((unsafe {
                        SelectedObjectsType::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_25,
                            )),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            ObjectClass::Unselect(
                                &raw mut (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_25,
                                        )),
                                        0,
                                    )
                                }))),
                            )
                        });
                        (unsafe { MapEditClass::Popup_Controls(this) });
                    }
                    (unsafe { MapEditClass::Main_Menu(this) });
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 64 => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Passable_42)) =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Passable_42))
                            as i32)
                            == (false as i32));
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut HiddenPage_29,
                            )),
                        )
                    });
                    (unsafe { Flag_To_Redraw_73(true) });
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 82 => {
                    if !(!((*this).PendingObject).is_null()) {
                        if ((unsafe {
                            SelectedObjectsType::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_25,
                                )),
                            )
                        }) != 0)
                        {
                            (unsafe {
                                ObjectClass::Unselect(
                                    &raw mut (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_25,
                                            )),
                                            0,
                                        )
                                    }))),
                                )
                            });
                            (unsafe { MapEditClass::Popup_Controls(this) });
                        }
                        (unsafe { MapEditClass::Start_Placement(this) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 27 => {
                    if !((*this).PendingObject).is_null() {
                        if ((*this).BaseBuilding != 0) {
                            (unsafe { MapEditClass::Cancel_Base_Building(this) });
                        } else {
                            (unsafe { MapEditClass::Cancel_Placement(this) });
                        }
                        (*input) = 0;
                        break 'switch;
                    } else {
                        if !((*this).CurTrigger).is_null() {
                            (unsafe { MapEditClass::Stop_Trigger_Placement(this) });
                            (*input) = 0;
                            break 'switch;
                        } else {
                            rc = (unsafe {
                                CCMessageBoxClass::Process(
                                    &raw mut (*(unsafe { CCMessageBox_92() })),
                                    c"Exit Scenario Editor?".as_ptr(),
                                    200,
                                    201,
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HiddenPage_29,
                                    )),
                                )
                            });
                            (unsafe { Flag_To_Redraw_73(true) });
                            (unsafe { MouseClass::Render(this) });
                            if ((rc) == (1)) {
                                (*input) = 0;
                                break 'switch;
                            }
                            if ((*this).Changed != 0) {
                                rc = (unsafe {
                                    CCMessageBoxClass::Process(
                                        &raw mut (*(unsafe { CCMessageBox_92() })),
                                        c"Save Changes?".as_ptr(),
                                        200,
                                        201,
                                    )
                                });
                                (unsafe {
                                    GraphicBufferClass::Clear(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut HiddenPage_29,
                                        )),
                                    )
                                });
                                (unsafe { Flag_To_Redraw_73(true) });
                                (unsafe { MouseClass::Render(this) });
                                if ((rc) == (0)) {
                                    if ((unsafe { MapEditClass::Save_Scenario(this) }) != (0)) {
                                        (*input) = 0;
                                        break 'switch;
                                    } else {
                                        (*this).Changed = 0;
                                    }
                                }
                            }
                        }
                    }
                    (unsafe { Prog_End_79() });
                    libcc2rs::cpp2rust_exit(0);
                    break 'switch;
                }
                __v if __v == 75 => {
                    if !((*this).PendingObject).is_null() {
                        (unsafe { MapEditClass::Place_Prev(this) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 77 => {
                    if !((*this).PendingObject).is_null() {
                        (unsafe { MapEditClass::Place_Next(this) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 73 => {
                    if !((*this).PendingObject).is_null() {
                        (unsafe { MapEditClass::Place_Prev_Category(this) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 81 => {
                    if !((*this).PendingObject).is_null() {
                        (unsafe { MapEditClass::Place_Next_Category(this) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 71 => {
                    if !((*this).PendingObject).is_null() {
                        (unsafe { MapEditClass::Place_Home(this) });
                    } else {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_37))
                            .postfix_inc();
                        (unsafe {
                            let _coord: i32 = (*this).Waypoint[(26) as usize];
                            MouseClass::Set_Tactical_Position(this, _coord)
                        });
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_37))
                            .postfix_dec();
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HiddenPage_29,
                                )),
                            )
                        });
                        (unsafe { Flag_To_Redraw_73(true) });
                        (unsafe { MouseClass::Render(this) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((71) | (16384)) => {
                    cell = (*this).Waypoint[(26) as usize];
                    if ((cell) != (-1_i32)) {
                        found = 0;
                        i = 0;
                        'loop_: while ((i) < (28)) {
                            'for_body: {
                                if ((i) != (26)) && (((*this).Waypoint[(i) as usize]) == (cell)) {
                                    found = 1;
                                }
                            }
                            i.postfix_inc();
                        }
                        if ((found) == (0)) {
                            (*(unsafe { MapClass::operator_index(&raw mut (*this), cell) }))
                                .IsWaypoint = 0;
                            (unsafe { Flag_Cell_74(cell) });
                        }
                    }
                    (*this).Waypoint[(26) as usize] =
                        (unsafe { Coord_Cell_14((*this).TacticalCoord) });
                    (*(unsafe {
                        let _cell: i32 = (unsafe { Coord_Cell_14((*this).TacticalCoord) });
                        MapClass::operator_index(&raw mut (*this), _cell)
                    }))
                    .IsWaypoint = 1;
                    (unsafe { Flag_Cell_74((unsafe { Coord_Cell_14((*this).TacticalCoord) })) });
                    (*this).Changed = 1;
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((33) | (16384)) => {
                    if (((*this).CurrentCell) == (0))
                        || (((*this).CurrentCell) == ((*this).Waypoint[(26) as usize]))
                    {
                        break 'switch;
                    }
                    cell = (*this).Waypoint[(27) as usize];
                    if ((cell) != (-1_i32)) {
                        found = 0;
                        i = 0;
                        'loop_: while ((i) < (28)) {
                            'for_body: {
                                if ((i) != (27)) && (((*this).Waypoint[(i) as usize]) == (cell)) {
                                    found = 1;
                                }
                            }
                            i.postfix_inc();
                        }
                        if ((found) == (0)) {
                            (*(unsafe { MapClass::operator_index(&raw mut (*this), cell) }))
                                .IsWaypoint = 0;
                            (unsafe { Flag_Cell_74(cell) });
                        }
                    }
                    (*this).Waypoint[(27) as usize] = (*this).CurrentCell;
                    (*(unsafe {
                        let _cell: i32 = (*this).CurrentCell;
                        MapClass::operator_index(&raw mut (*this), _cell)
                    }))
                    .IsWaypoint = 1;
                    (unsafe { Flag_Cell_74((*this).CurrentCell) });
                    (*this).Changed = 1;
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((16) | (4096))
                    || __v == ((17) | (4096))
                    || __v == ((18) | (4096))
                    || __v == ((19) | (4096))
                    || __v == ((20) | (4096))
                    || __v == ((21) | (4096))
                    || __v == ((22) | (4096))
                    || __v == ((23) | (4096))
                    || __v == ((24) | (4096))
                    || __v == ((25) | (4096))
                    || __v == ((26) | (4096))
                    || __v == ((27) | (4096))
                    || __v == ((28) | (4096))
                    || __v == ((29) | (4096))
                    || __v == ((30) | (4096))
                    || __v == ((31) | (4096))
                    || __v == ((32) | (4096))
                    || __v == ((33) | (4096))
                    || __v == ((34) | (4096))
                    || __v == ((35) | (4096))
                    || __v == ((36) | (4096))
                    || __v == ((37) | (4096))
                    || __v == ((38) | (4096))
                    || __v == ((39) | (4096))
                    || __v == ((40) | (4096))
                    || __v == ((41) | (4096)) =>
                {
                    if (((*this).CurrentCell) != (0)) {
                        waypt_idx = ((unsafe { KN_To_KA_0(((*input) & (255))) }) - (16));
                        cell = (*this).Waypoint[(waypt_idx) as usize];
                        if ((cell) != (-1_i32)) {
                            if (((*this).Waypoint[(26) as usize]) != (cell))
                                && (((*this).Waypoint[(27) as usize]) != (cell))
                            {
                                (*(unsafe { MapClass::operator_index(&raw mut (*this), cell) }))
                                    .IsWaypoint = 0;
                            }
                            (unsafe { Flag_Cell_74(cell) });
                        }
                        (*this).Waypoint[(waypt_idx) as usize] = (*this).CurrentCell;
                        (*(unsafe {
                            let _cell: i32 = (*this).CurrentCell;
                            MapClass::operator_index(&raw mut (*this), _cell)
                        }))
                        .IsWaypoint = 1;
                        (*this).Changed = 1;
                        (unsafe { Flag_Cell_74((*this).CurrentCell) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((2) | (4096))
                    || __v == ((3) | (4096))
                    || __v == ((4) | (4096))
                    || __v == ((5) | (4096)) =>
                {
                    if (((*this).CurrentCell) != (0)) {
                        waypt_idx = ((unsafe { KN_To_KA_0(((*input) & (255))) }) - (2));
                        house = (((anon_18_HOUSE_MULTI1 as i32) + (waypt_idx)) as i32);
                        if !(unsafe { HouseClass::As_Pointer(house) }).is_null() {
                            (unsafe {
                                HouseClass::Flag_Attach_3(
                                    &raw mut (*(unsafe { HouseClass::As_Pointer(house) })),
                                    (*this).CurrentCell,
                                    true,
                                )
                            });
                        }
                    } else {
                        if !((*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_25,
                                )),
                                0,
                            )
                        }))
                        .is_null())
                        {
                            waypt_idx = ((unsafe { KN_To_KA_0(((*input) & (255))) }) - (2));
                            house = (((anon_18_HOUSE_MULTI1 as i32) + (waypt_idx)) as i32);
                            if (!(unsafe { HouseClass::As_Pointer(house) }).is_null())
                                && ((unsafe {
                                    ObjectClass::What_Am_I(
                                        &raw const (*(*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut CurrentObject_25,
                                                )),
                                                0,
                                            )
                                        }))
                                        .cast_const()),
                                    )
                                }) == (anon_20_RTTI_UNIT as i32))
                            {
                                (unsafe {
                                    HouseClass::Flag_Attach_4(
                                        &raw mut (*(unsafe { HouseClass::As_Pointer(house) })),
                                        ((*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut CurrentObject_25,
                                                )),
                                                0,
                                            )
                                        }))
                                            as *mut UnitClass),
                                        true,
                                    )
                                });
                            }
                        }
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((57) | (4096)) => {
                    if (((*this).CurrentCell) != (0)) {
                        i = 0;
                        'loop_: while ((i) < (26)) {
                            'for_body: {
                                if (((*this).Waypoint[(i) as usize]) == ((*this).CurrentCell)) {
                                    (*this).Waypoint[(i) as usize] = -1_i32;
                                }
                            }
                            i.postfix_inc();
                        }
                        i = 0;
                        'loop_: while ((i) < (6)) {
                            'for_body: {
                                house = (((anon_18_HOUSE_MULTI1 as i32) + (i)) as i32);
                                if (!(unsafe { HouseClass::As_Pointer(house) }).is_null())
                                    && (((*this).CurrentCell)
                                        == ((*(unsafe { HouseClass::As_Pointer(house) })).FlagHome))
                                {
                                    (unsafe {
                                        HouseClass::Flag_Remove(
                                            &raw mut (*(unsafe { HouseClass::As_Pointer(house) })),
                                            (unsafe { As_Target_84((*this).CurrentCell) }),
                                            true,
                                        )
                                    });
                                }
                            }
                            i.postfix_inc();
                        }
                        if (((*this).Waypoint[(26) as usize]) != ((*this).CurrentCell))
                            && (((*this).Waypoint[(27) as usize]) != ((*this).CurrentCell))
                        {
                            (*(unsafe {
                                let _cell: i32 = (*this).CurrentCell;
                                MapClass::operator_index(&raw mut (*this), _cell)
                            }))
                            .IsWaypoint = 0;
                        }
                        (*this).Changed = 1;
                        (unsafe { Flag_Cell_74((*this).CurrentCell) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 23 || __v == ((23) | (16384)) => {
                    if !((*this).PendingObject).is_null() {
                        (unsafe { MapEditClass::Toggle_House(this) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((anon_17_MAP_AREA as i32) | (32768)) => {
                    if (unsafe { KeyboardClass::Down(513) }) {
                        (*this).LMouseDown = 1;
                        if !((*this).PendingObject).is_null() {
                            if ((unsafe { MapEditClass::Place_Object(this) }) == (0)) {
                                (*this).Changed = 1;
                                (unsafe { MapEditClass::Start_Placement(this) });
                            }
                        } else {
                            if !((*this).CurTrigger).is_null() {
                                (unsafe { MapEditClass::Place_Trigger(this) });
                                (*this).Changed = 1;
                            } else {
                                if ((unsafe {
                                    SelectedObjectsType::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_25,
                                        )),
                                    )
                                }) != 0)
                                    && ((((unsafe {
                                        TickCountClass::Time(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut TickCount_32,
                                            )),
                                        )
                                    }) as u32)
                                        .wrapping_sub((*this).LastClickTime))
                                        < (15_u32))
                                {
                                } else {
                                    if ((unsafe { MapEditClass::Select_Object(this) }) == (0)) {
                                        (*this).CurrentCell = 0;
                                        (unsafe { MapEditClass::Grab_Object(this) });
                                    } else {
                                        (*this).CurrentCell = (unsafe {
                                            let _x: i32 = (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut _Kbd_31,
                                            )))
                                            .MouseQX;
                                            let _y: i32 = (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut _Kbd_31,
                                            )))
                                            .MouseQY;
                                            Click_Cell_Calc_64(_x, _y)
                                        });
                                        (unsafe {
                                            GraphicBufferClass::Clear(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut HiddenPage_29,
                                                )),
                                            )
                                        });
                                        (unsafe { Flag_To_Redraw_73(true) });
                                        (unsafe { MouseClass::Render(this) });
                                    }
                                }
                            }
                        }
                        (*this).LastClickTime = ((unsafe {
                            TickCountClass::Time(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TickCount_32,
                                )),
                            )
                        }) as u32);
                        (*input) = 0;
                    } else {
                        (*this).LMouseDown = 0;
                        (*this).GrabbedObject = std::ptr::null_mut();
                        (*input) = 0;
                    }
                    break 'switch;
                }
                __v if __v == (((72) | (4096)) | (16384))
                    || __v == (((80) | (4096)) | (16384))
                    || __v == (((75) | (4096)) | (16384))
                    || __v == (((77) | (4096)) | (16384)) =>
                {
                    if ((unsafe {
                        SelectedObjectsType::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_25,
                            )),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            ObjectClass::Move(
                                &raw mut (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_25,
                                        )),
                                        0,
                                    )
                                }))),
                                (unsafe { KN_To_Facing_1((*input)) }),
                            )
                        });
                        (*this).Changed = 1;
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 83 => {
                    if ((unsafe {
                        SelectedObjectsType::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_25,
                            )),
                        )
                    }) != 0)
                    {
                        if !((*(*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_25,
                                )),
                                0,
                            )
                        })))
                        .Trigger)
                            .is_null()
                        {
                            (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            })))
                            .Trigger = std::ptr::null_mut();
                        } else {
                            if ((unsafe {
                                ObjectClass::What_Am_I(
                                    &raw const (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_25,
                                            )),
                                            0,
                                        )
                                    }))
                                    .cast_const()),
                                )
                            }) == (anon_20_RTTI_BUILDING as i32))
                                && (unsafe {
                                    BaseClass::Is_Node(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Base_24,
                                        )),
                                        ((*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut CurrentObject_25,
                                                )),
                                                0,
                                            )
                                        }))
                                            as *mut BuildingClass),
                                    )
                                })
                            {
                                node = (unsafe {
                                    BaseClass::Get_Node(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Base_24,
                                        )),
                                        ((*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut CurrentObject_25,
                                                )),
                                                0,
                                            )
                                        }))
                                            as *mut BuildingClass),
                                    )
                                });
                                (unsafe {
                                    BaseNodeList::Delete(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Base_24,
                                        ))
                                        .Nodes,
                                        &mut (*node),
                                    )
                                });
                            }
                            {
                                let __p = (*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_25,
                                        )),
                                        0,
                                    )
                                }));
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                            (unsafe { MapEditClass::Popup_Controls(this) });
                        }
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HiddenPage_29,
                                )),
                            )
                        });
                        (unsafe { Flag_To_Redraw_73(true) });
                        (*this).Changed = 1;
                    } else {
                        if ((*this).CurrentCell != 0) {
                            if ((*(unsafe {
                                let _cell: i32 = (*this).CurrentCell;
                                MapClass::operator_index(&raw mut (*this), _cell)
                            }))
                            .IsTrigger
                                != 0)
                            {
                                (*(unsafe {
                                    let _cell: i32 = (*this).CurrentCell;
                                    MapClass::operator_index(&raw mut (*this), _cell)
                                }))
                                .IsTrigger = 0;
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_22))
                                    [((*this).CurrentCell) as usize] = std::ptr::null_mut();
                                (unsafe {
                                    GraphicBufferClass::Clear(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut HiddenPage_29,
                                        )),
                                    )
                                });
                                (unsafe { Flag_To_Redraw_73(true) });
                                (*this).Changed = 1;
                            }
                        }
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 15 => {
                    (unsafe { MapEditClass::Select_Next(this) });
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((anon_17_POPUP_GDI as i32) | (32768))
                    || __v == ((anon_17_POPUP_NOD as i32) | (32768))
                    || __v == ((anon_17_POPUP_NEUTRAL as i32) | (32768))
                    || __v == ((anon_17_POPUP_MULTI1 as i32) | (32768))
                    || __v == ((anon_17_POPUP_MULTI2 as i32) | (32768))
                    || __v == ((anon_17_POPUP_MULTI3 as i32) | (32768))
                    || __v == ((anon_17_POPUP_MULTI4 as i32) | (32768)) =>
                {
                    house = ((((*input) & (!32768)) - (anon_17_POPUP_GDI as i32)) as i32);
                    if ((unsafe {
                        ObjectClass::Owner(
                            &raw const (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) != (house))
                    {
                        if (unsafe { MapEditClass::Change_House(this, house) }) {
                            (*this).Changed = 1;
                        }
                    }
                    (unsafe {
                        MapEditClass::Set_House_Buttons(
                            this,
                            (unsafe {
                                ObjectClass::Owner(
                                    &raw const (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_25,
                                            )),
                                            0,
                                        )
                                    }))
                                    .cast_const()),
                                )
                            }),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_34)),
                            (anon_17_POPUP_GDI as i32),
                        )
                    });
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut HiddenPage_29,
                            )),
                        )
                    });
                    (unsafe { Flag_To_Redraw_73(true) });
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((anon_17_POPUP_MISSIONLIST as i32) | (32768)) => {
                    if (unsafe {
                        ObjectClass::Is_Techno(
                            &raw const (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) {
                        mission = (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut MapEditMissions_36,
                        ))[(unsafe {
                            ListClass::Current_Index(&raw mut (*(*this).MissionList))
                        }) as usize];
                        if ((unsafe {
                            ObjectClass::Get_Mission(
                                &raw const (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_25,
                                        )),
                                        0,
                                    )
                                }))
                                .cast_const()),
                            )
                        }) != (mission as i32))
                        {
                            (unsafe {
                                TechnoClass::Set_Mission(
                                    &raw mut (*((*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_25,
                                            )),
                                            0,
                                        )
                                    }))
                                        as *mut TechnoClass)),
                                    (mission as i32),
                                )
                            });
                            (*this).Changed = 1;
                        }
                    }
                    (unsafe { Flag_To_Redraw_73(true) });
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((anon_17_POPUP_HEALTHGAUGE as i32) | (32768)) => {
                    if (unsafe {
                        ObjectClass::Is_Techno(
                            &raw const (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) {
                        strength = ((unsafe {
                            Fixed_To_Cardinal_3(
                                ((*(unsafe {
                                    ObjectClass::Class_Of(
                                        &raw mut (*(*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut CurrentObject_25,
                                                )),
                                                0,
                                            )
                                        }))),
                                    )
                                }))
                                .MaxStrength as u32),
                                ((unsafe {
                                    GadgetClass::Get_Value(&raw mut (*(*this).HealthGauge))
                                }) as u32),
                            )
                        }) as i32);
                        if ((strength) <= (0)) {
                            strength = 1;
                        }
                        if ((strength)
                            != ((*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            })))
                            .Strength))
                        {
                            (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            })))
                            .Strength = strength;
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HiddenPage_29,
                                    )),
                                )
                            });
                            (unsafe { Flag_To_Redraw_73(true) });
                            (*this).Changed = 1;
                        }
                        (unsafe {
                            sprintf_130(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut HealthBuf_35))
                                    .as_mut_ptr(),
                                c"%d".as_ptr(),
                                Box::new([(strength).into()]),
                            )
                        });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((anon_17_POPUP_FACINGDIAL as i32) | (32768)) => {
                    if (unsafe {
                        ObjectClass::Is_Techno(
                            &raw const (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) {
                        if ((unsafe { GadgetClass::Get_Direction(&raw mut (*(*this).FacingDial)) })
                            != (unsafe {
                                FacingClass::Get(
                                    &raw const (*((*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_25,
                                            )),
                                            0,
                                        )
                                    }))
                                        as *mut TechnoClass))
                                        .PrimaryFacing,
                                )
                            }))
                        {
                            (unsafe {
                                FacingClass::Set(
                                    &raw mut (*((*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_25,
                                            )),
                                            0,
                                        )
                                    }))
                                        as *mut TechnoClass))
                                        .PrimaryFacing,
                                    (unsafe {
                                        GadgetClass::Get_Direction(&raw mut (*(*this).FacingDial))
                                    }),
                                )
                            });
                            if ((unsafe {
                                ObjectClass::What_Am_I(
                                    &raw const (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_25,
                                            )),
                                            0,
                                        )
                                    }))
                                    .cast_const()),
                                )
                            }) == (anon_20_RTTI_UNIT as i32))
                            {
                                (unsafe {
                                    FacingClass::Set(
                                        &raw mut (*((*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut CurrentObject_25,
                                                )),
                                                0,
                                            )
                                        }))
                                            as *mut UnitClass))
                                            .SecondaryFacing,
                                        (unsafe {
                                            GadgetClass::Get_Direction(
                                                &raw mut (*(*this).FacingDial),
                                            )
                                        }),
                                    )
                                });
                            }
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HiddenPage_29,
                                    )),
                                )
                            });
                            (unsafe { Flag_To_Redraw_73(true) });
                            (*this).Changed = 1;
                        }
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((anon_17_POPUP_BASEPERCENT as i32) | (32768)) => {
                    if ((unsafe { GadgetClass::Get_Value(&raw mut (*(*this).BaseGauge)) })
                        != ((*this).BasePercent))
                    {
                        (*this).BasePercent =
                            (unsafe { GadgetClass::Get_Value(&raw mut (*(*this).BaseGauge)) });
                        (unsafe {
                            let _percent: i32 = (*this).BasePercent;
                            MapEditClass::Build_Base_To(this, _percent)
                        });
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HiddenPage_29,
                                )),
                            )
                        });
                        (unsafe { Flag_To_Redraw_73(true) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == (513) => {
                    (*input) = 0;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        (unsafe { MouseClass::AI(this, input, x, y) });
    }
}
impl MapEditClass {
    pub unsafe fn Draw_It(this: *mut Self, mut forced: bool) {
        let mut label: *const libc::c_char = std::ptr::null();
        let mut buf: [libc::c_char; 40] = [(0 as libc::c_char); 40];
        let mut tptr: *const libc::c_char = std::ptr::null();
        (unsafe { MouseClass::Draw_It(this, forced) });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_40)) {
            return;
        }
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_30))),
                0,
                0,
                640,
                16,
                0,
            )
        });
        (unsafe {
            Fancy_Text_Print_90(
                c"Tiberium=%ld   ".as_ptr(),
                0,
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CC_GREEN_26)),
                0,
                (((4) | (8)) | (16)),
                (*this).TotalValue,
            )
        });
        if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_34)).is_null()) {
            return;
        }
        if forced {
            if ((unsafe {
                SelectedObjectsType::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                )
            }) != 0)
            {
                label = (unsafe {
                    Text_String_83(
                        (unsafe {
                            ObjectClass::Full_Name(
                                &raw const (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_25,
                                        )),
                                        0,
                                    )
                                }))
                                .cast_const()),
                            )
                        }),
                    )
                });
                tptr = label;
                (unsafe {
                    sprintf_130(
                        buf.as_mut_ptr(),
                        c"%s (%d)".as_ptr(),
                        Box::new([
                            (tptr).into(),
                            (unsafe {
                                ObjectClass::As_Target(
                                    &raw mut (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_25,
                                            )),
                                            0,
                                        )
                                    }))),
                                )
                            })
                            .into(),
                        ]),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_89(
                        (buf.as_mut_ptr()).cast_const(),
                        320,
                        0,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut CC_TAN_27)),
                        0,
                        ((((1) | (16)) | (4)) | (8)),
                    )
                });
            }
        }
    }
}
impl MapEditClass {
    pub unsafe fn Mouse_Moved(this: *mut Self) -> bool {
        let mut objtype: *const ObjectTypeClass = std::ptr::null();
        let mut retcode: bool = false;
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut old_mx_131))
            == (unsafe { Get_Mouse_X_67() }))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut old_my_132))
                == (unsafe { Get_Mouse_Y_68() }))
        {
            return (false);
        }
        if !((*this).PendingObject).is_null() {
            objtype = (*this).PendingObject;
        } else {
            if !((*this).GrabbedObject).is_null() {
                objtype = (unsafe { ObjectClass::Class_Of(&raw mut (*(*this).GrabbedObject)) });
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut old_mx_131)) =
                    (unsafe { Get_Mouse_X_67() });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut old_my_132)) =
                    (unsafe { Get_Mouse_Y_68() });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut old_zonecell_133)) =
                    (*this).ZoneCell;
                return (false);
            }
        }
        if ((unsafe { ObjectTypeClass::What_Am_I(&raw const (*objtype)) })
            == (anon_20_RTTI_INFANTRYTYPE as i32))
        {
            retcode = true;
        } else {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut old_zonecell_133))
                != ((*this).ZoneCell))
            {
                retcode = true;
            } else {
                retcode = false;
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut old_mx_131)) =
            (unsafe { Get_Mouse_X_67() });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut old_my_132)) =
            (unsafe { Get_Mouse_Y_68() });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut old_zonecell_133)) = (*this).ZoneCell;
        return (retcode);
    }
}
static mut old_mx_131: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut old_my_132: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut old_zonecell_133: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
impl MapEditClass {
    pub unsafe fn Main_Menu(this: *mut Self) {
        let mut _menus: [*const libc::c_char; 9] = [std::ptr::null(); 9];
        let mut selection: i32 = 0_i32;
        let mut process: bool = false;
        let mut rc: i32 = 0_i32;
        _menus[(0) as usize] = c"New Scenario".as_ptr();
        _menus[(1) as usize] = c"Load Scenario".as_ptr();
        _menus[(2) as usize] = c"Save Scenario".as_ptr();
        _menus[(3) as usize] = c"Size Map".as_ptr();
        _menus[(4) as usize] = c"Add Game Object".as_ptr();
        _menus[(5) as usize] = c"Scenario Options".as_ptr();
        _menus[(6) as usize] = c"AI Options".as_ptr();
        _menus[(7) as usize] = c"Play Scenario".as_ptr();
        _menus[(8) as usize] = std::ptr::null();
        (unsafe { Override_Mouse_Shape_72(0) });
        process = true;
        'loop_: while process {
            (unsafe { Call_Back_87() });
            (unsafe { Hide_Mouse_85() });
            selection = (unsafe {
                Do_Menu_77(
                    (&mut _menus[(0) as usize] as *mut *const libc::c_char),
                    true,
                )
            });
            (unsafe { Show_Mouse_86() });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_39)) == (27))
                || ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_39)) == (513)))
                || ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_39)) == (514))
            {
                break;
            }
            'switch: {
                match { selection } {
                    __v if __v == 0 => {
                        if ((*this).Changed != 0) {
                            rc = (unsafe {
                                CCMessageBoxClass::Process(
                                    &raw mut (*(unsafe { CCMessageBox_92() })),
                                    c"Save Changes?".as_ptr(),
                                    200,
                                    201,
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HiddenPage_29,
                                    )),
                                )
                            });
                            (unsafe { Flag_To_Redraw_73(true) });
                            (unsafe { MouseClass::Render(this) });
                            if ((rc) == (0)) {
                                if ((unsafe { MapEditClass::Save_Scenario(this) }) != (0)) {
                                    break 'switch;
                                } else {
                                    (*this).Changed = 0;
                                }
                            }
                        }
                        if ((unsafe { MapEditClass::New_Scenario(this) }) == (0)) {
                            (*this).CarryOverMoney = 0;
                            (*this).Changed = 1;
                        }
                        process = false;
                        break 'switch;
                    }
                    __v if __v == 1 => {
                        if ((*this).Changed != 0) {
                            rc = (unsafe {
                                CCMessageBoxClass::Process(
                                    &raw mut (*(unsafe { CCMessageBox_92() })),
                                    c"Save Changes?".as_ptr(),
                                    200,
                                    201,
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HiddenPage_29,
                                    )),
                                )
                            });
                            (unsafe { Flag_To_Redraw_73(true) });
                            (unsafe { MouseClass::Render(this) });
                            if ((rc) == (0)) {
                                if ((unsafe { MapEditClass::Save_Scenario(this) }) != (0)) {
                                    break 'switch;
                                } else {
                                    (*this).Changed = 0;
                                }
                            }
                        }
                        if ((unsafe { MapEditClass::Load_Scenario(this) }) == (0)) {
                            (*this).CarryOverMoney = 0;
                            (*this).Changed = 0;
                        }
                        process = false;
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        if ((unsafe { MapEditClass::Save_Scenario(this) }) == (0)) {
                            (*this).Changed = 0;
                        }
                        process = false;
                        break 'switch;
                    }
                    __v if __v == 3 => {
                        if ((unsafe {
                            MapEditClass::Size_Map(
                                this,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_45)),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_46)),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_47)),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_48)),
                            )
                        }) == (0))
                        {
                            process = false;
                            (*this).Changed = 1;
                        }
                        break 'switch;
                    }
                    __v if __v == 4 => {
                        if ((unsafe { MapEditClass::Placement_Dialog(this) }) == (0)) {
                            (unsafe { MapEditClass::Start_Placement(this) });
                            process = false;
                        }
                        break 'switch;
                    }
                    __v if __v == 5 => {
                        if ((unsafe { MapEditClass::Scenario_Dialog(this) }) == (0)) {
                            (*this).Changed = 1;
                            process = false;
                        }
                        break 'switch;
                    }
                    __v if __v == 6 => {
                        (unsafe { MapEditClass::AI_Menu(this) });
                        process = false;
                        break 'switch;
                    }
                    __v if __v == 7 => {
                        if ((*this).Changed != 0) {
                            rc = (unsafe {
                                CCMessageBoxClass::Process(
                                    &raw mut (*(unsafe { CCMessageBox_92() })),
                                    c"Save Changes?".as_ptr(),
                                    200,
                                    201,
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HiddenPage_29,
                                    )),
                                )
                            });
                            (unsafe { Flag_To_Redraw_73(true) });
                            (unsafe { MouseClass::Render(this) });
                            if ((rc) == (0)) {
                                if ((unsafe { MapEditClass::Save_Scenario(this) }) != (0)) {
                                    break 'switch;
                                } else {
                                    (*this).Changed = 0;
                                }
                            }
                        }
                        (*this).Changed = 0;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_40)) = false;
                        (unsafe {
                            Start_Scenario_80(
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_44))
                                    .as_mut_ptr())
                                .cast_const(),
                            )
                        });
                        return;
                    }
                    _ => {}
                }
            };
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_29)),
            )
        });
        (unsafe { Flag_To_Redraw_73(true) });
        (unsafe { MouseClass::Render(this) });
    }
}
impl MapEditClass {
    pub unsafe fn AI_Menu(this: *mut Self) {
        let mut selection: i32 = 0_i32;
        let mut process: bool = false;
        let mut _menus: [*const libc::c_char; 7] = [std::ptr::null(); 7];
        _menus[(0) as usize] = c"Pre-Build a Base".as_ptr();
        _menus[(1) as usize] = c"Import Triggers".as_ptr();
        _menus[(2) as usize] = c"Edit Triggers".as_ptr();
        _menus[(3) as usize] = c"Import Teams".as_ptr();
        _menus[(4) as usize] = c"Edit Teams".as_ptr();
        _menus[(5) as usize] = std::ptr::null();
        (unsafe { Override_Mouse_Shape_72(0) });
        process = true;
        'loop_: while process {
            (unsafe { Call_Back_87() });
            (unsafe { Hide_Mouse_85() });
            selection = (unsafe {
                Do_Menu_77(
                    (&mut _menus[(0) as usize] as *mut *const libc::c_char),
                    true,
                )
            });
            (unsafe { Show_Mouse_86() });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_39)) == (27))
                || ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_39)) == (513)))
                || ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_39)) == (514))
            {
                break;
            }
            'switch: {
                match { selection } {
                    __v if __v == 0 => {
                        (unsafe { MapEditClass::Start_Base_Building(this) });
                        process = false;
                        break 'switch;
                    }
                    __v if __v == 1 => {
                        if ((unsafe { MapEditClass::Import_Triggers(this) }) == (0)) {
                            process = false;
                        }
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        (unsafe { MapEditClass::Handle_Triggers(this) });
                        if !((*this).CurTrigger).is_null() {
                            (unsafe { MapEditClass::Start_Trigger_Placement(this) });
                        }
                        process = false;
                        break 'switch;
                    }
                    __v if __v == 3 => {
                        if ((unsafe { MapEditClass::Import_Teams(this) }) == (0)) {
                            process = false;
                        }
                        break 'switch;
                    }
                    __v if __v == 4 => {
                        (unsafe { MapEditClass::Handle_Teams(this, c"Teams".as_ptr()) });
                        process = false;
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
    }
}
impl MapEditClass {
    pub unsafe fn Verify_House(
        this: *mut Self,
        mut house: i32,
        mut objtype: *const ObjectTypeClass,
    ) -> bool {
        return ((((unsafe { ObjectTypeClass::Get_Ownable(&raw const (*objtype)) }) as i32)
            & ((1) << (house)))
            != (0));
    }
}
impl MapEditClass {
    pub unsafe fn Cycle_House(
        this: *mut Self,
        mut curhouse: i32,
        mut objtype: *const ObjectTypeClass,
    ) -> i32 {
        let mut count: i32 = 0_i32;
        count = (anon_18_HOUSE_NONE as i32);
        'loop_: while true {
            curhouse.postfix_inc();
            if ((curhouse) == (anon_18_HOUSE_COUNT as i32)) {
                curhouse = (anon_18_HOUSE_FIRST as i32);
            }
            count.postfix_inc();
            if ((count) == (anon_18_HOUSE_COUNT as i32)) {
                curhouse = (anon_18_HOUSE_NONE as i32);
                break;
            }
            if (!(unsafe { HouseClass::As_Pointer(curhouse) }).is_null())
                && (unsafe { MapEditClass::Verify_House(this, curhouse, objtype) })
            {
                break;
            }
        }
        return (curhouse);
    }
}
impl MapEditClass {
    pub unsafe fn Fatal(this: *mut Self, mut txt: i32) {
        (unsafe { Prog_End_79() });
        (unsafe { libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (txt)) });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_43)) {
            libcc2rs::cpp2rust_exit(1);
        }
    }
}
impl MapEditClass {
    pub unsafe fn Scroll_Map(
        this: *mut Self,
        mut facing: i32,
        distance: *mut i32,
        mut really: bool,
    ) -> bool {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_40)) {
            if really {
                (unsafe { Flag_To_Redraw_73(true) });
            }
        }
        return (unsafe { MouseClass::Scroll_Map(this, facing, distance, really) });
    }
}
impl MapEditClass {
    pub unsafe fn Detach(this: *mut Self, mut object: *mut ObjectClass) {
        if (((*this).GrabbedObject) == (object)) {
            (*this).GrabbedObject = std::ptr::null_mut();
        }
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl MapEditClass {
    pub unsafe fn Select_Object(this: *mut Self) -> i32 {
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut cell: i32 = 0_i32;
        let mut rc: i32 = 0;
        x = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31))).MouseQX;
        y = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Kbd_31))).MouseQY;
        cell = (unsafe { Click_Cell_Calc_64(x, y) });
        x = (((x) - ((*this).TacPixelX)) % (24));
        y = (((y) - ((*this).TacPixelY)) % (24));
        object = (unsafe { Cell_Object_65(cell, x, y) });
        if !(!(object).is_null()) {
            if ((unsafe {
                SelectedObjectsType::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                )
            }) != 0)
            {
                (unsafe { MouseClass::Unselect_All(this) });
                (unsafe { MapEditClass::Popup_Controls(this) });
            }
            rc = -1_i32;
        } else {
            if (!((unsafe {
                SelectedObjectsType::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                )
            }) != 0))
                || (((unsafe {
                    SelectedObjectsType::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_25,
                        )),
                    )
                }) != 0)
                    && ((object)
                        != (*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_25,
                                )),
                                0,
                            )
                        }))))
            {
                (unsafe { MouseClass::Unselect_All(this) });
                (unsafe { ObjectClass::Select(&raw mut (*object)) });
                (unsafe { Set_Default_Mouse_71(0) });
                (unsafe { Override_Mouse_Shape_72(0) });
                (unsafe { MapEditClass::Popup_Controls(this) });
            }
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_29)),
            )
        });
        (unsafe { Flag_To_Redraw_73(true) });
        return (rc);
    }
}
impl MapEditClass {
    pub unsafe fn Select_Next(this: *mut Self) {
        let mut obj: *mut ObjectClass = std::ptr::null_mut();
        let mut obj_cell: i32 = 0_i32;
        let mut smap_w: i32 = 0_i32;
        let mut smap_h: i32 = 0_i32;
        let mut cell_x: i32 = 0_i32;
        let mut cell_y: i32 = 0_i32;
        let mut tcell_x: i32 = 0_i32;
        let mut tcell_y: i32 = 0_i32;
        obj = (unsafe {
            MapClass::Next_Object(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_33)),
                (*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                        0,
                    )
                })),
            )
        });
        if !(obj).is_null() {
            (unsafe { MouseClass::Unselect_All(this) });
            (unsafe { ObjectClass::Select(&raw mut (*obj)) });
        }
        (unsafe { Set_Default_Mouse_71(0) });
        (unsafe { Override_Mouse_Shape_72(0) });
        (unsafe { MapEditClass::Popup_Controls(this) });
        smap_w = (unsafe { Lepton_To_Cell_11((*this).TacLeptonWidth) });
        smap_h = (unsafe { Lepton_To_Cell_11((*this).TacLeptonHeight) });
        obj_cell = (unsafe {
            Coord_Cell_14(
                (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                        0,
                    )
                })))
                .Coord,
            )
        });
        cell_x = (unsafe { Cell_X_8(obj_cell) });
        cell_y = (unsafe { Cell_Y_9(obj_cell) });
        tcell_x = (unsafe { Coord_XCell_12((*this).TacticalCoord) });
        tcell_y = (unsafe { Coord_YCell_13((*this).TacticalCoord) });
        if ((cell_x) < (tcell_x)) {
            tcell_x = cell_x;
        } else {
            if ((cell_x) >= ((tcell_x) + (smap_w))) {
                tcell_x = (((cell_x) - (smap_w)) + (1));
            }
        }
        if ((cell_y) < (tcell_y)) {
            tcell_y = cell_y;
        } else {
            if ((cell_y) >= ((tcell_y) + (smap_h))) {
                tcell_y = (((cell_y) - (smap_h)) + (1));
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_37)).postfix_inc();
        (unsafe {
            MouseClass::Set_Tactical_Position(
                this,
                (unsafe {
                    let _x: i16 = (unsafe { Cell_To_Lepton_10(tcell_x) });
                    let _y: i16 = (unsafe { Cell_To_Lepton_10(tcell_y) });
                    XY_Coord_4(_x, _y)
                }),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_37)).postfix_dec();
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_29)),
            )
        });
        (unsafe { Flag_To_Redraw_73(true) });
    }
}
impl MapEditClass {
    pub unsafe fn Popup_Controls(this: *mut Self) {
        let mut objtype: *const TechnoTypeClass = std::ptr::null();
        let mut owner: i32 = 0_i32;
        let mut mission_index: i32 = 0_i32;
        let mut strength: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        (unsafe { Remove_A_Button_76(&mut (*(*this).GDIButton)) });
        (unsafe { Remove_A_Button_76(&mut (*(*this).NODButton)) });
        (unsafe { Remove_A_Button_76(&mut (*(*this).NeutralButton)) });
        (unsafe { Remove_A_Button_76(&mut (*(*this).Multi1Button)) });
        (unsafe { Remove_A_Button_76(&mut (*(*this).Multi2Button)) });
        (unsafe { Remove_A_Button_76(&mut (*(*this).Multi3Button)) });
        (unsafe { Remove_A_Button_76(&mut (*(*this).Multi4Button)) });
        (unsafe { Remove_A_Button_76(&mut (*(*this).MissionList)) });
        (unsafe { Remove_A_Button_76(&mut (*(*this).HealthGauge)) });
        (unsafe { Remove_A_Button_76(&mut (*(*this).HealthText)) });
        (unsafe { Remove_A_Button_76(&mut (*(*this).FacingDial)) });
        (unsafe { Remove_A_Button_76(&mut (*(*this).BaseGauge)) });
        (unsafe { Remove_A_Button_76(&mut (*(*this).BaseLabel)) });
        (unsafe { Remove_A_Button_76(&mut (*(*this).MapArea)) });
        if !((unsafe {
            SelectedObjectsType::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
            )
        }) != 0)
        {
            (unsafe { Add_A_Button_75(&mut (*(*this).BaseGauge)) });
            (unsafe { Add_A_Button_75(&mut (*(*this).BaseLabel)) });
            (unsafe { Add_A_Button_75(&mut (*(*this).MapArea)) });
            return;
        }
        if !(unsafe {
            ObjectClass::Is_Techno(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) {
            (unsafe { Add_A_Button_75(&mut (*(*this).BaseGauge)) });
            (unsafe { Add_A_Button_75(&mut (*(*this).BaseLabel)) });
            (unsafe { Add_A_Button_75(&mut (*(*this).MapArea)) });
            return;
        }
        objtype = ((unsafe {
            ObjectClass::Class_Of(
                &raw mut (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                        0,
                    )
                }))),
            )
        }) as *const TechnoTypeClass);
        owner = (unsafe {
            ObjectClass::Owner(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                        0,
                    )
                }))
                .cast_const()),
            )
        });
        mission_index = 0;
        i = 0;
        'loop_: while ((i as usize)
            < ((::std::mem::size_of::<[MissionType; 8]>() as usize)
                .wrapping_div((::std::mem::size_of::<MissionType>() as usize))))
        {
            'for_body: {
                if ((unsafe {
                    ObjectClass::Get_Mission(
                        &raw const (*(*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_25,
                                )),
                                0,
                            )
                        }))
                        .cast_const()),
                    )
                }) == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapEditMissions_36))
                    [(i) as usize] as i32))
                {
                    mission_index = i;
                }
            }
            i.postfix_inc();
        }
        strength = (unsafe {
            ObjectClass::Health_Ratio(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                        0,
                    )
                }))
                .cast_const()),
            )
        });
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_19)) as i32)
            == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32))
        {
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    (anon_18_HOUSE_NEUTRAL as i32),
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_75(&mut (*(*this).NeutralButton)) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    (anon_18_HOUSE_MULTI1 as i32),
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_75(&mut (*(*this).Multi1Button)) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    (anon_18_HOUSE_MULTI2 as i32),
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_75(&mut (*(*this).Multi2Button)) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    (anon_18_HOUSE_MULTI3 as i32),
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_75(&mut (*(*this).Multi3Button)) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    (anon_18_HOUSE_MULTI4 as i32),
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_75(&mut (*(*this).Multi4Button)) });
            }
        } else {
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    (anon_18_HOUSE_NEUTRAL as i32),
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_75(&mut (*(*this).NeutralButton)) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    (anon_18_HOUSE_BAD as i32),
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_75(&mut (*(*this).NODButton)) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    (anon_18_HOUSE_GOOD as i32),
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            }))),
                        )
                    }),
                )
            }) {
                (unsafe { Add_A_Button_75(&mut (*(*this).GDIButton)) });
            }
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_34)).is_null() {
            (unsafe {
                MapEditClass::Set_House_Buttons(
                    this,
                    owner,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_34)),
                    (anon_17_POPUP_GDI as i32),
                )
            });
        }
        'switch: {
            match { (unsafe { ObjectTypeClass::What_Am_I(&raw const (*objtype)) }) } {
                __v if __v == (anon_20_RTTI_UNITTYPE as i32)
                    || __v == (anon_20_RTTI_INFANTRYTYPE as i32)
                    || __v == (anon_20_RTTI_AIRCRAFTTYPE as i32) =>
                {
                    (unsafe {
                        GadgetClass::Set_Selected_Index(
                            &raw mut (*(*this).MissionList),
                            mission_index,
                        )
                    });
                    (unsafe { GadgetClass::Set_Value(&raw mut (*(*this).HealthGauge), strength) });
                    (unsafe {
                        sprintf_130(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut HealthBuf_35))
                                .as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([((*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            })))
                            .Strength)
                                .into()]),
                        )
                    });
                    (unsafe {
                        GadgetClass::Set_Direction(
                            &raw mut (*(*this).FacingDial),
                            (unsafe {
                                FacingClass::to_i32(
                                    &raw const (*((*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_25,
                                            )),
                                            0,
                                        )
                                    }))
                                        as *mut TechnoClass))
                                        .PrimaryFacing,
                                )
                            }),
                        )
                    });
                    (unsafe { Add_A_Button_75(&mut (*(*this).MissionList)) });
                    (unsafe { Add_A_Button_75(&mut (*(*this).HealthGauge)) });
                    (unsafe { Add_A_Button_75(&mut (*(*this).HealthText)) });
                    (unsafe { Add_A_Button_75(&mut (*(*this).FacingDial)) });
                    break 'switch;
                }
                __v if __v == (anon_20_RTTI_BUILDINGTYPE as i32) => {
                    (unsafe { GadgetClass::Set_Value(&raw mut (*(*this).HealthGauge), strength) });
                    (unsafe {
                        sprintf_130(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut HealthBuf_35))
                                .as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([((*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_25,
                                    )),
                                    0,
                                )
                            })))
                            .Strength)
                                .into()]),
                        )
                    });
                    (unsafe { Add_A_Button_75(&mut (*(*this).HealthGauge)) });
                    (unsafe { Add_A_Button_75(&mut (*(*this).HealthText)) });
                    if (*objtype).IsTurretEquipped {
                        (unsafe {
                            GadgetClass::Set_Direction(
                                &raw mut (*(*this).FacingDial),
                                (unsafe {
                                    FacingClass::to_i32(
                                        &raw const (*((*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut CurrentObject_25,
                                                )),
                                                0,
                                            )
                                        }))
                                            as *mut TechnoClass))
                                            .PrimaryFacing,
                                    )
                                }),
                            )
                        });
                        (unsafe { Add_A_Button_75(&mut (*(*this).FacingDial)) });
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        (unsafe { Add_A_Button_75(&mut (*(*this).BaseGauge)) });
        (unsafe { Add_A_Button_75(&mut (*(*this).BaseLabel)) });
        (unsafe { Add_A_Button_75(&mut (*(*this).MapArea)) });
    }
}
impl MapEditClass {
    pub unsafe fn Grab_Object(this: *mut Self) {
        let mut cell: i32 = 0_i32;
        if ((unsafe {
            SelectedObjectsType::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
            )
        }) != 0)
        {
            (*this).GrabbedObject = (*(unsafe {
                SelectedObjectsType::operator_index(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                    0,
                )
            }));
            cell = (unsafe { Coord_Cell_14((*(*this).GrabbedObject).Coord) });
            (*this).GrabOffset = ((cell) - ((*this).ZoneCell));
        }
    }
}
impl MapEditClass {
    pub unsafe fn Move_Grabbed_Object(this: *mut Self) -> i32 {
        let mut new_coord: i32 = 0;
        let mut retval: i32 = -1_i32;
        (unsafe { ObjectClass::Mark(&raw mut (*(*this).GrabbedObject), 1) });
        if (unsafe { ObjectClass::Is_Infantry(&raw const (*((*this).GrabbedObject).cast_const())) })
        {
            if (unsafe {
                Is_Spot_Free_69(
                    (unsafe {
                        Pixel_To_Coord_66(
                            (unsafe { Get_Mouse_X_67() }),
                            (unsafe { Get_Mouse_Y_68() }),
                        )
                    }),
                )
            }) {
                new_coord = (unsafe {
                    Closest_Free_Spot_70(
                        (unsafe {
                            Pixel_To_Coord_66(
                                (unsafe { Get_Mouse_X_67() }),
                                (unsafe { Get_Mouse_Y_68() }),
                            )
                        }),
                    )
                });
                (unsafe {
                    let _coord: i32 = (*(*this).GrabbedObject).Coord;
                    InfantryClass::Clear_Occupy_Bit(
                        &raw mut (*((*this).GrabbedObject as *mut InfantryClass)),
                        _coord,
                    )
                });
            } else {
                new_coord = (Default::default() as i32);
            }
        } else {
            new_coord = (unsafe { Cell_Coord_15((((*this).ZoneCell) + ((*this).GrabOffset))) });
            if ((unsafe {
                ObjectClass::What_Am_I(&raw const (*((*this).GrabbedObject).cast_const()))
            }) == (anon_20_RTTI_BUILDING as i32))
                || ((unsafe {
                    ObjectClass::What_Am_I(&raw const (*((*this).GrabbedObject).cast_const()))
                }) == (anon_20_RTTI_TERRAIN as i32))
            {
                new_coord = ((new_coord as i64) & 4278255360_i64) as i32;
            }
            if ((unsafe {
                ObjectClass::Can_Enter_Cell(
                    &raw mut (*(*this).GrabbedObject),
                    (unsafe { Coord_Cell_14(new_coord) }),
                )
            }) != (0))
            {
                new_coord = (Default::default() as i32);
            }
        }
        if !((new_coord as i64).is_null()) {
            if ((unsafe {
                ObjectClass::What_Am_I(&raw const (*((*this).GrabbedObject).cast_const()))
            }) == (anon_20_RTTI_BUILDING as i32))
                && (!(unsafe {
                    BaseClass::Get_Node(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_24)),
                        ((*this).GrabbedObject as *mut BuildingClass),
                    )
                })
                .is_null())
            {
                (*(unsafe {
                    BaseClass::Get_Node(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_24)),
                        ((*this).GrabbedObject as *mut BuildingClass),
                    )
                }))
                .Coord = new_coord;
            }
            (*(*this).GrabbedObject).Coord = new_coord;
            retval = 0;
        }
        (unsafe { ObjectClass::Mark(&raw mut (*(*this).GrabbedObject), 2) });
        if (unsafe { ObjectClass::Is_Infantry(&raw const (*((*this).GrabbedObject).cast_const())) })
        {
            (unsafe {
                InfantryClass::Set_Occupy_Bit(
                    &raw mut (*((*this).GrabbedObject as *mut InfantryClass)),
                    new_coord,
                )
            });
        }
        (unsafe { Set_Default_Mouse_71(0) });
        (unsafe { Override_Mouse_Shape_72(0) });
        (unsafe { Flag_To_Redraw_73(true) });
        return (retval);
    }
}
impl MapEditClass {
    pub unsafe fn Change_House(this: *mut Self, mut newhouse: i32) -> bool {
        let mut tp: *mut TechnoClass = std::ptr::null_mut();
        if !((unsafe {
            SelectedObjectsType::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
            )
        }) != 0)
        {
            return (false);
        }
        if !(unsafe {
            ObjectClass::Is_Techno(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) {
            return (false);
        }
        if ((unsafe {
            ObjectClass::What_Am_I(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) == (anon_20_RTTI_BUILDING as i32))
            && (unsafe {
                BaseClass::Is_Node(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_24)),
                    ((*(unsafe {
                        SelectedObjectsType::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_25,
                            )),
                            0,
                        )
                    })) as *mut BuildingClass),
                )
            })
        {
            return (false);
        }
        if (unsafe { HouseClass::As_Pointer(newhouse) }).is_null() {
            return (false);
        }
        if !(unsafe {
            MapEditClass::Verify_House(
                this,
                newhouse,
                (unsafe {
                    ObjectClass::Class_Of(
                        &raw mut (*(*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_25,
                                )),
                                0,
                            )
                        }))),
                    )
                }),
            )
        }) {
            return (false);
        }
        tp = ((*(unsafe {
            SelectedObjectsType::operator_index(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                0,
            )
        })) as *mut TechnoClass);
        (*tp).House = (unsafe { HouseClass::As_Pointer(newhouse) });
        return (true);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_28);
    std::cell::LazyCell::force(&*&raw const TypeTable_49);
    std::cell::LazyCell::force(&*&raw const PooledObjects_50);
    std::cell::LazyCell::force(&*&raw const HouseTable_51);
    std::cell::LazyCell::force(&*&raw const TriggerTable_52);
    std::cell::LazyCell::force(&*&raw const KeyboardInstance_53);
    std::cell::LazyCell::force(&*&raw const LogicPageInstance_54);
    std::cell::LazyCell::force(&*&raw const messageBox_55);
    std::cell::LazyCell::force(&*&raw const GreenInstance_56);
    std::cell::LazyCell::force(&*&raw const TanInstance_57);
    std::cell::LazyCell::force(&*&raw const SeenBuffStorage_58);
    std::cell::LazyCell::force(&*&raw const TextStringBuf_59);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_21);
    std::cell::LazyCell::force(&*&raw const Base_24);
    std::cell::LazyCell::force(&*&raw const CurrentObject_25);
    std::cell::LazyCell::force(&*&raw const Map_33);
    std::cell::LazyCell::force(&*&raw const CellTable_23);
    std::cell::LazyCell::force(&*&raw const CellTriggers_22);
    std::cell::LazyCell::force(&*&raw const HiddenPage_29);
    std::cell::LazyCell::force(&*&raw const LogicPage_30);
    std::cell::LazyCell::force(&*&raw const _Kbd_31);
    std::cell::LazyCell::force(&*&raw const CC_GREEN_26);
    std::cell::LazyCell::force(&*&raw const CC_TAN_27);
    std::cell::LazyCell::force(&*&raw const TickCount_32);
    std::cell::LazyCell::force(&*&raw const Buttons_34);
    std::cell::LazyCell::force(&*&raw const ScenPlayer_19);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_37);
    std::cell::LazyCell::force(&*&raw const Frame_38);
    std::cell::LazyCell::force(&*&raw const UnknownKey_39);
    std::cell::LazyCell::force(&*&raw const Debug_Map_40);
    std::cell::LazyCell::force(&*&raw const Debug_Flag_41);
    std::cell::LazyCell::force(&*&raw const Debug_Passable_42);
    std::cell::LazyCell::force(&*&raw const RunningAsDLL_43);
    std::cell::LazyCell::force(&*&raw const ScenarioName_44);
    std::cell::LazyCell::force(&*&raw const MapCellX_45);
    std::cell::LazyCell::force(&*&raw const MapCellY_46);
    std::cell::LazyCell::force(&*&raw const MapCellWidth_47);
    std::cell::LazyCell::force(&*&raw const MapCellHeight_48);
    std::cell::LazyCell::force(&*&raw const MapEditMissions_36);
    std::cell::LazyCell::force(&*&raw const HealthBuf_35);
}
