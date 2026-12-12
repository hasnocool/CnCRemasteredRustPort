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
pub type MissionType = libc::c_char;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_QMOVE: MissionType = 3;
pub const MissionType_MISSION_RETREAT: MissionType = 4;
pub const MissionType_MISSION_GUARD: MissionType = 5;
pub const MissionType_MISSION_STICKY: MissionType = 6;
pub const MissionType_MISSION_ENTER: MissionType = 7;
pub const MissionType_MISSION_CAPTURE: MissionType = 8;
pub const MissionType_MISSION_HARVEST: MissionType = 9;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 10;
pub const MissionType_MISSION_RETURN: MissionType = 11;
pub const MissionType_MISSION_STOP: MissionType = 12;
pub const MissionType_MISSION_AMBUSH: MissionType = 13;
pub const MissionType_MISSION_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_HARMLESS: MissionType = 22;
pub const MissionType_MISSION_COUNT: MissionType = 23;
pub const MissionType_MISSION_FIRST: MissionType = 0;
pub type PlayerColorType = libc::c_char;
pub const PlayerColorType_PCOLOR_NONE: PlayerColorType = -1;
pub const PlayerColorType_PCOLOR_GOLD: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_PCOLOR_RED: PlayerColorType = 2;
pub const PlayerColorType_PCOLOR_GREEN: PlayerColorType = 3;
pub const PlayerColorType_PCOLOR_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_PCOLOR_BLUE: PlayerColorType = 5;
pub const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;
pub const PlayerColorType_PCOLOR_BROWN: PlayerColorType = 7;
pub const PlayerColorType_PCOLOR_TYPE: PlayerColorType = 8;
pub const PlayerColorType_PCOLOR_REALLY_BLUE: PlayerColorType = 9;
pub const PlayerColorType_PCOLOR_DIALOG_BLUE: PlayerColorType = 10;
pub const PlayerColorType_PCOLOR_COUNT: PlayerColorType = 11;
pub const PlayerColorType_PCOLOR_FIRST: PlayerColorType = 0;
pub unsafe fn Lepton_To_Pixel_0(mut lepton: i16) -> i32 {
    return ((lepton as i32) >> (8));
}
pub unsafe fn XY_Coord_1(mut x: i16, mut y: i16) -> i32 {
    return (((((y as u16) as i32) << (16)) | ((x as u16) as i32)) as i32);
}
pub unsafe fn Coord_X_2(mut coord: i32) -> i16 {
    return ((((coord) & (65535)) as i16) as i16);
}
pub unsafe fn Coord_Y_3(mut coord: i32) -> i16 {
    return (((((coord) >> (16)) & (65535)) as i16) as i16);
}
pub unsafe fn XY_Cell_4(mut x: i32, mut y: i32) -> i32 {
    return ((((x) & (255)) | (((y) & (255)) << (8))) as i32);
}
pub unsafe fn Cell_X_5(mut cell: i32) -> i32 {
    return ((cell) & (255));
}
pub unsafe fn Cell_Y_6(mut cell: i32) -> i32 {
    return (((cell) >> (8)) & (255));
}
pub unsafe fn Cell_To_Lepton_7(mut cell_distance: i32) -> i16 {
    return ((((cell_distance) & (255)) << (8)) as i16);
}
pub unsafe fn Lepton_To_Cell_8(mut lepton_distance: i16) -> i32 {
    let mut cell: i32 = (((lepton_distance as i32) >> (8)) & (255));
    if (((lepton_distance as i32) & (255)) >= ((256) / (2))) {
        cell.postfix_inc();
    }
    return cell;
}
pub unsafe fn Coord_XCell_9(mut coord: i32) -> i32 {
    return (((((unsafe { Coord_X_2(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_YCell_10(mut coord: i32) -> i32 {
    return (((((unsafe { Coord_Y_3(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_Cell_11(mut coord: i32) -> i32 {
    return (unsafe {
        let _x: i32 = (unsafe { Coord_XCell_9(coord) });
        let _y: i32 = (unsafe { Coord_YCell_10(coord) });
        XY_Cell_4(_x, _y)
    });
}
pub unsafe fn Coord_Whole_12(mut coord: i32) -> i32 {
    return (((coord as i64) & (4278255360_i64)) as i32);
}
pub unsafe fn Cell_Coord_13(mut cell: i32) -> i32 {
    return (unsafe {
        let _x: i16 = ((((unsafe { Cell_X_5(cell) }) << (8)) + ((256) / (2))) as i16);
        let _y: i16 = ((((unsafe { Cell_Y_6(cell) }) << (8)) + ((256) / (2))) as i16);
        XY_Coord_1(_x, _y)
    });
}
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
pub unsafe fn operator_inc_14(h: *mut HousesType) -> *mut HousesType {
    return match (
        { ((((*h) as i32) + (1)) as HousesType) },
        (h as *mut HousesType),
    ) {
        (__tmp_1, __tmp_0) => {
            __tmp_0.write(__tmp_1);
            __tmp_0
        }
    };
}
pub unsafe fn operator_post_inc_15(h: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut o: HousesType = (*h);
    (unsafe {
        let _h: *mut HousesType = h;
        operator_inc_14(_h)
    });
    return (o);
}
pub type TextPrintType = u16;
pub const TextPrintType_TPF_CENTER_T: TextPrintType = 32768;
pub const TextPrintType_TPF_EFNT: TextPrintType = 9;
pub const TextPrintType_TPF_NOSHADOW: TextPrintType = 16;
pub const TextPrintType_TPF_MEDIUM_COLOR: TextPrintType = 4096;
pub const TextPrintType_TPF_BRIGHT_COLOR: TextPrintType = 8192;
pub const TextPrintType_TPF_RIGHT_T: TextPrintType = 64;
pub const TextPrintType_TPF_FULLSHADOW_T: TextPrintType = 32;
pub unsafe fn operator_bitor_16(mut a: TextPrintType, mut b: TextPrintType) -> TextPrintType {
    return ((((a as u16) as i32) | ((b as u16) as i32)) as TextPrintType);
}
pub type anon_17 = i32;
pub const anon_17_RTTI_NONE_STUB: anon_17 = -1;
pub const anon_17_RTTI_TEMPLATETYPE: anon_17 = 11;
pub const anon_17_RTTI_OVERLAYTYPE: anon_17 = 21;
pub const anon_17_RTTI_SMUDGETYPE: anon_17 = 31;
pub const anon_17_RTTI_TERRAINTYPE: anon_17 = 41;
pub const anon_17_RTTI_UNITTYPE: anon_17 = 51;
pub const anon_17_RTTI_INFANTRYTYPE: anon_17 = 61;
pub const anon_17_RTTI_VESSELTYPE: anon_17 = 71;
pub const anon_17_RTTI_BUILDINGTYPE: anon_17 = 81;
pub const anon_17_RTTI_AIRCRAFTTYPE: anon_17 = 91;
pub const anon_17_RTTI_BUILDING: anon_17 = 50;
pub const anon_17_RTTI_INFANTRY: anon_17 = 20;
pub const anon_17_RTTI_UNIT: anon_17 = 10;
pub const anon_17_RTTI_TERRAIN: anon_17 = 60;
pub type AttachType = u32;
pub const AttachType_ATTACH_NONE: AttachType = 0;
pub const AttachType_ATTACH_OBJECT: AttachType = 1;
pub const AttachType_ATTACH_CELL: AttachType = 2;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub Idx: i32,
    pub FlagHome: i32,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).FlagHome).write(0_i32);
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
pub struct HouseTypeClass {
    pub IniName: [libc::c_char; 24],
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 24]);
        (*this).IniName[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectTypeClass {
    pub RTTI_: i32,
    pub Occupy: [i16; 16],
    pub FullNameBuf: [libc::c_char; 32],
    pub Type: i32,
    pub Width: i32,
    pub IsTiberium: bool,
    pub CreateFail: i32,
    pub TemplateIdx: i32,
    pub OwnableMask: i32,
}
impl ObjectTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> i32 {
        return ((*this).RTTI_);
    }
    pub unsafe fn Get_Ownable(this: *const Self) -> i32 {
        return ((*this).OwnableMask);
    }
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).RTTI_).write(0);
        (&raw mut (*this).Occupy).write([0_i16; 16]);
        (&raw mut (*this).FullNameBuf).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).Type).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).IsTiberium).write(false);
        (&raw mut (*this).CreateFail).write(0);
        (&raw mut (*this).TemplateIdx).write(0);
        (&raw mut (*this).OwnableMask).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    (*this).Occupy[(i) as usize] = ((-1_i32) as i16);
                }
                i.postfix_inc();
            }
        }
        (*this).FullNameBuf[(0) as usize] = (0 as libc::c_char);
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
pub struct TemplateTypeClass {}
impl TemplateTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(0) });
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
pub struct OverlayTypeClass {}
impl OverlayTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(1) });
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
pub struct SmudgeTypeClass {}
impl SmudgeTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(2) });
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
pub struct TerrainTypeClass {}
impl TerrainTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(3) });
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
pub struct UnitTypeClass {}
impl UnitTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(4) });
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
pub struct InfantryTypeClass {}
impl InfantryTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(5) });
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
pub struct VesselTypeClass {}
impl VesselTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(6) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingTypeClass {
    pub Level: i32,
}
impl BuildingTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(7) });
    }
}
impl DefaultConstructibleUnsafe for BuildingTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Level).write(0);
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AircraftTypeClass {}
impl AircraftTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(8) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerClass {
    pub Idx: i32,
    pub Attaches: i32,
}
impl TriggerClass {
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (true);
    }
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).Attaches).write(0);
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
pub struct TriggerRef {
    pub Ptr: *mut TriggerClass,
}
impl TriggerRef {
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).Ptr).is_null()));
    }
    pub unsafe fn operator_assign_3(this: *mut Self, mut t: *mut TriggerClass) -> *mut TriggerRef {
        (*this).Ptr = t;
        return &mut (*this);
    }
}
impl DefaultConstructibleUnsafe for TriggerRef {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Ptr).write(std::ptr::null_mut());
    }
}
impl Default for TriggerRef {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerRef = <TriggerRef>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoTypeClass {
    pub IsTurretEquipped: bool,
    pub MaxStrength: i32,
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsTurretEquipped).write(false);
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
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct ObjectClass {
    pub Idx: i32,
    pub TemplateIdx: i32,
    pub IsTechnoFlag: bool,
    pub IsInfantryFlag: bool,
    pub Coord: i32,
    pub OwnerHouse: HousesType,
    pub Trigger: TriggerRef,
    pub UnlimboResult: i32,
    pub TypePtr: *mut TechnoTypeClass,
    pub RTTI_: i32,
    pub Strength: i32,
    pub Mission: i32,
    pub HealthRatio: i32,
    pub TargetVal: i32,
    pub FullNameBuf: [libc::c_char; 32],
}
impl ObjectClass {
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return ((*this).IsTechnoFlag);
    }
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return ((*this).OwnerHouse);
    }
    pub unsafe fn What_Am_I(this: *const Self) -> i32 {
        return ((*this).RTTI_);
    }
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).TargetVal as i32);
    }
    pub unsafe fn Get_Mission(this: *const Self) -> i32 {
        return ((*this).Mission);
    }
    pub unsafe fn Health_Ratio(this: *const Self) -> i32 {
        return ((*this).HealthRatio);
    }
    pub unsafe fn Is_Infantry(this: *const Self) -> bool {
        return ((*this).IsInfantryFlag);
    }
    pub unsafe fn Full_Name(this: *const Self) -> *const libc::c_char {
        return ((*this).FullNameBuf).as_ptr();
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Idx).write(0);
        (&raw mut (*this).TemplateIdx).write(0);
        (&raw mut (*this).IsTechnoFlag).write(false);
        (&raw mut (*this).IsInfantryFlag).write(false);
        (&raw mut (*this).Coord).write(0);
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Trigger);
        (&raw mut (*this).UnlimboResult).write(1);
        (&raw mut (*this).TypePtr).write(std::ptr::null_mut());
        (&raw mut (*this).RTTI_).write(0);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).Mission).write(0);
        (&raw mut (*this).HealthRatio).write(0);
        (&raw mut (*this).TargetVal).write(0);
        (&raw mut (*this).FullNameBuf).write([(0 as libc::c_char); 32]);
        (*this).FullNameBuf[(0) as usize] = (0 as libc::c_char);
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(i32, to_i32)]
pub struct FacingClass {
    pub Val: i32,
}
impl FacingClass {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*this).Val as i32);
    }
    pub unsafe fn Get(this: *const Self) -> i32 {
        return ((*this).Val);
    }
    pub unsafe fn Set(this: *mut Self, mut facing: i32) {
        (*this).Val = (facing as i32);
    }
}
impl DefaultConstructibleUnsafe for FacingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Val).write(0);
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(i32, to_i32)]
pub struct fixed {
    pub Raw: i32,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Raw).write(if (denominator != 0) {
            ((((numerator as i64) << (16)) / (denominator as i64)) as i32)
        } else {
            0
        });
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (((*this).Raw) >> (16));
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Raw).write(0);
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = <fixed>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn operator_mul_21(mut a: i32, b: *const fixed) -> fixed {
    object_unsafe!(r, fixed);
    r.Raw = (((a as i64) * ((*b).Raw as i64)) as i32);
    return (r);
}
pub unsafe fn operator_mul_22(a: *const fixed, mut b: i32) -> fixed {
    object_unsafe!(r, fixed);
    r.Raw = ((((*a).Raw as i64) * (b as i64)) as i32);
    return (r);
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct TechnoClass {
    pub House: *mut HouseClass,
    pub IsOwnedByPlayer: bool,
    pub PrimaryFacing: FacingClass,
}
impl TechnoClass {
    pub unsafe fn Set_Mission(this: *mut Self, mut mission: i32) {
        (*this).Mission = mission;
    }
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).IsOwnedByPlayer).write(false);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).PrimaryFacing);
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct BuildingClass {
    pub IsAllowedToSell: bool,
    pub IsToRebuild: bool,
    pub Class: *mut BuildingTypeClass,
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsAllowedToSell).write(false);
        (&raw mut (*this).IsToRebuild).write(false);
        (&raw mut (*this).Class).write(std::ptr::null_mut());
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct InfantryClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct UnitClass {
    pub SecondaryFacing: FacingClass,
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).SecondaryFacing);
    }
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = <UnitClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub TType: i32,
    pub TIcon: u8,
    pub Overlay: u8,
    pub OverlayData: i32,
    pub Smudge: u8,
    pub Trigger: TriggerRef,
    pub Occupier: *mut ObjectClass,
    pub IsWaypoint: i32,
}
impl CellClass {
    pub unsafe fn Spot_Index(mut coord: i32) -> i32 {
        return (0);
    }
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TType).write(0);
        (&raw mut (*this).TIcon).write(0_u8);
        (&raw mut (*this).Overlay).write(0_u8);
        (&raw mut (*this).OverlayData).write(0);
        (&raw mut (*this).Smudge).write(0_u8);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Trigger);
        (&raw mut (*this).Occupier).write(std::ptr::null_mut());
        (&raw mut (*this).IsWaypoint).write(0);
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
    pub Type: i32,
    pub Cell: i32,
    pub Building: *mut BuildingClass,
}
impl BaseNodeClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: i32, mut cell: i32) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Cell).write(cell);
        (&raw mut (*this).Building).write(std::ptr::null_mut());
    }
}
impl DefaultConstructibleUnsafe for BaseNodeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0);
        (&raw mut (*this).Cell).write(0);
        (&raw mut (*this).Building).write(std::ptr::null_mut());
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
pub struct DynamicVectorClass_BaseNodeClass_ {
    Items: [BaseNodeClass; 64],
    ActiveCount: i32,
}
impl DynamicVectorClass_BaseNodeClass_ {
    pub unsafe fn Add(this: *mut Self, object: *const BaseNodeClass) -> i32 {
        if (((*this).ActiveCount) >= (64)) {
            return ((false) as i32);
        }
        (*this).Items[((*this).ActiveCount.postfix_inc()) as usize] = (*object);
        return ((true) as i32);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_6(this: *mut Self, mut index: i32) -> *mut BaseNodeClass {
        return &mut ((*this).Items[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_BaseNodeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write(std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: BaseNodeClass = <BaseNodeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).ActiveCount).write(0);
    }
}
impl Default for DynamicVectorClass_BaseNodeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_BaseNodeClass_ =
                    <DynamicVectorClass_BaseNodeClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BaseClass {
    pub Nodes: DynamicVectorClass_BaseNodeClass_,
    pub House: HousesType,
}
impl DefaultConstructibleUnsafe for BaseClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Nodes);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
    }
}
impl Default for BaseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseClass = <BaseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScenarioClass {
    pub Percent: i32,
    pub Waypoint: [i32; 10],
    pub CarryOverMoney: i32,
    pub ScenarioName: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Percent).write(100);
        (&raw mut (*this).Waypoint).write([0_i32; 10]);
        (&raw mut (*this).CarryOverMoney).write(0);
        (&raw mut (*this).ScenarioName).write([(0 as libc::c_char); 64]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (10)) {
                'for_body: {
                    (*this).Waypoint[(i) as usize] = -1_i32;
                }
                i.postfix_inc();
            }
        }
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RemapControlType {
    pub Bright: i32,
    pub Shadow: i32,
}
impl DefaultConstructibleUnsafe for RemapControlType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Bright).write(0);
        (&raw mut (*this).Shadow).write(0);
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
pub type anon_26 = u32;
pub const anon_26_LEFTPRESS: anon_26 = 1;
pub const anon_26_LEFTRELEASE: anon_26 = 2;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GadgetClass {
    pub Id: i32,
    pub OnOff: i32,
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).OnOff).write(0);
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ControlClass {
    pub Next: *mut ControlClass,
}
impl ControlClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: i32,
        mut pressed: bool,
    ) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (*this).Id = id;
    }
}
impl DefaultConstructibleUnsafe for ControlClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TextButtonClass {}
impl TextButtonClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut id: i32,
        mut text: i32,
        mut flags: TextPrintType,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .TextButtonCtorCalls
            .postfix_inc();
        (*this).Id = id;
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut id: i32,
        mut text: *const libc::c_char,
        mut flags: TextPrintType,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .TextButtonCtorCalls
            .postfix_inc();
        (*this).Id = id;
    }
    pub unsafe fn construct_3(
        this: *mut Self,
        mut id: i32,
        mut text: i32,
        mut flags: TextPrintType,
        mut x: i32,
        mut y: i32,
        mut w: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .TextButtonCtorCalls
            .postfix_inc();
        (*this).Id = id;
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
    pub CurrentIndex: i32,
    pub SelectedIndex: i32,
}
impl ListClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: TextPrintType,
        mut up: *const ::libc::c_void,
        mut down: *const ::libc::c_void,
    ) {
        (&raw mut (*this).CurrentIndex).write(0_i32);
        (&raw mut (*this).SelectedIndex).write(0_i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .ListCtorCalls
            .postfix_inc();
        (*this).Id = id;
        (*this).CurrentIndex = 0;
        (*this).SelectedIndex = 0;
    }
    pub unsafe fn Set_Selected_Index(this: *mut Self, mut idx: i32) {
        (*this).SelectedIndex = idx;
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
pub struct GraphicPageClass {}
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
pub struct WWMessageBox {}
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct PaletteClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionStubClass {
    pub Type: i32,
}
impl DefaultConstructibleUnsafe for SessionStubClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(0);
    }
}
impl Default for SessionStubClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionStubClass = <SessionStubClass>::zero_init();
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_into(u32, to_u32)]
pub struct TickCountClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GaugeClass {
    pub Maximum: i32,
    pub Value: i32,
}
impl GaugeClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).Maximum).write(0_i32);
        (&raw mut (*this).Value).write(0_i32);
        (*this).Maximum = 0;
        (*this).Value = 0;
    }
    pub unsafe fn Get_Value(this: *const Self) -> i32 {
        return ((*this).Value);
    }
}
impl DefaultConstructibleUnsafe for GaugeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Maximum).write(0);
        (&raw mut (*this).Value).write(0);
    }
}
impl Default for GaugeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GaugeClass = <GaugeClass>::zero_init();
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
    }
    pub unsafe fn Use_Thumb(this: *mut Self, mut use_: bool) {}
    pub unsafe fn Set_Red_Limit(this: *mut Self, mut limit: i32) {}
    pub unsafe fn Set_Yellow_Limit(this: *mut Self, mut limit: i32) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Dial8Class {
    pub Direction: i32,
}
impl Dial8Class {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut id: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut dir: i32,
    ) {
        (&raw mut (*this).Direction).write(0_i32);
        (*this).Direction = (dir as i32);
    }
    pub unsafe fn Set_Direction(this: *mut Self, mut dir: i32) {
        (*this).Direction = dir;
    }
    pub unsafe fn Get_Direction(this: *const Self) -> i32 {
        return ((*this).Direction);
    }
}
impl DefaultConstructibleUnsafe for Dial8Class {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Direction).write(0);
    }
}
impl Default for Dial8Class {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Dial8Class = <Dial8Class>::zero_init();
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
pub struct TextLabelClass {}
impl TextLabelClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut text: *mut libc::c_char,
        mut x: i32,
        mut y: i32,
        mut scheme: *mut RemapControlType,
        mut flags: TextPrintType,
    ) {
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut text: *const libc::c_char,
        mut x: i32,
        mut y: i32,
        mut scheme: *mut RemapControlType,
        mut flags: TextPrintType,
    ) {
    }
}
pub type EditClass_EditEnum = u32;
pub const EditClass_EditEnum_ALPHANUMERIC: EditClass_EditEnum = 1;
pub const EditClass_EditEnum_NUMERIC: EditClass_EditEnum = 2;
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
pub struct EditClass {}
impl EditClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut text: *mut libc::c_char,
        mut maxlen: i32,
        mut flags: TextPrintType,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut mode: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .EditCtorCalls
            .postfix_inc();
        (*this).Id = id;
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SelectedObjectsType {
    pub Items: [*mut ObjectClass; 16],
    pub Count_: i32,
}
impl SelectedObjectsType {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).Count_);
    }
    pub unsafe fn operator_index(this: *mut Self, mut index: i32) -> *mut *mut ObjectClass {
        return &mut ((*this).Items[(index) as usize]);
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
pub struct MouseClass {
    pub TacticalCoord: i32,
    pub ZoneCell: i32,
    pub ZoneOffset: i16,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub TacLeptonWidth: i16,
    pub TacLeptonHeight: i16,
    pub PendingObjectPtr: *mut ObjectClass,
    pub PendingObject: *const ObjectTypeClass,
    pub PendingHouse: HousesType,
    pub TotalValue: i32,
    pub CurrentCell: i32,
}
impl MouseClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_23))
            [((cell) & (255)) as usize]);
    }
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TacticalCoord).write(0);
        (&raw mut (*this).ZoneCell).write(0);
        (&raw mut (*this).ZoneOffset).write(0_i16);
        (&raw mut (*this).TacPixelX).write(0);
        (&raw mut (*this).TacPixelY).write(0);
        (&raw mut (*this).TacLeptonWidth).write(0_i16);
        (&raw mut (*this).TacLeptonHeight).write(0_i16);
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).PendingObject).write(std::ptr::null());
        (&raw mut (*this).PendingHouse).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).TotalValue).write(0);
        (&raw mut (*this).CurrentCell).write(0);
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
pub struct MapClass {}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_23))
            [((cell) & (255)) as usize]);
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct MapEditClass {
    pub Objects: [*const ObjectTypeClass; 64],
    pub ObjCount: i32,
    pub LastChoice: i32,
    pub LastHouse: HousesType,
    pub NumType: [i32; 9],
    pub TypeOffset: [i32; 9],
    pub CurTrigger: *mut TriggerClass,
    pub BaseBuilding: u32,
    pub HouseList: *mut ListClass,
    pub GrabbedObject: *mut ObjectClass,
    pub GrabOffset: i32,
    pub LastClickTime: u32,
    pub Changed: u32,
    pub LMouseDown: u32,
    pub CurTeam: *mut TeamTypeClass,
    pub MissionList: *mut ListClass,
    pub HealthGauge: *mut TriColorGaugeClass,
    pub FacingDial: *mut Dial8Class,
    pub MapArea: *mut ControlClass,
    pub HealthText: *mut TextLabelClass,
    pub Sellable: *mut TextButtonClass,
    pub Rebuildable: *mut TextButtonClass,
    pub BaseGauge: *mut GaugeClass,
    pub BaseLabel: *mut TextLabelClass,
}
impl Default for MapEditClass {
    fn default() -> Self {
        unsafe {
            MapEditClass {
                Objects: [std::ptr::null(); 64],
                ObjCount: 0_i32,
                LastChoice: 0_i32,
                LastHouse: (0 as libc::c_char),
                NumType: [0_i32; 9],
                TypeOffset: [0_i32; 9],
                CurTrigger: std::ptr::null_mut(),
                BaseBuilding: 0_u32,
                HouseList: std::ptr::null_mut(),
                GrabbedObject: std::ptr::null_mut(),
                GrabOffset: 0_i32,
                LastClickTime: 0_u32,
                Changed: 0_u32,
                LMouseDown: 0_u32,
                CurTeam: std::ptr::null_mut(),
                MissionList: std::ptr::null_mut(),
                HealthGauge: std::ptr::null_mut(),
                FacingDial: std::ptr::null_mut(),
                MapArea: std::ptr::null_mut(),
                HealthText: std::ptr::null_mut(),
                Sellable: std::ptr::null_mut(),
                Rebuildable: std::ptr::null_mut(),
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
)]
pub struct MapeditStubRecord {
    pub PrepForAddCalls: [i32; 9],
    pub TypeCounts: [i32; 9],
    pub ClearListCalls: i32,
    pub CreateOneOfCalls: i32,
    pub LastCreateHouse: i32,
    pub UnlimboCalls: i32,
    pub LastUnlimboCoord: i32,
    pub UnlimboScenarioInit: i32,
    pub MarkCalls: i32,
    pub LastMark: i32,
    pub LastMarkIdx: i32,
    pub CanEnterCalls: i32,
    pub LastCanEnterCell: i32,
    pub CanEnterResult: i32,
    pub CellOccupierCalls: i32,
    pub RecalcCalls: i32,
    pub WallUpdateCalls: i32,
    pub ConcreteCalcCalls: i32,
    pub SetOccupyBitCalls: i32,
    pub LastSetOccupyCoord: i64,
    pub SpotFreeCalls: i32,
    pub SpotFreeResult: i32,
    pub ClosestCalls: i32,
    pub ClosestSpot: i64,
    pub PixelCoord: i64,
    pub SetCursorPosCalls: i32,
    pub SetCursorShapeCalls: i32,
    pub LastCursorShapeNull: i32,
    pub LastCursorShapeFirst: i32,
    pub DefaultMouseCalls: i32,
    pub LastDefaultMouse: i32,
    pub OverrideMouseCalls: i32,
    pub LastOverrideMouse: i32,
    pub HidClearCalls: i32,
    pub FlagRedrawCalls: i32,
    pub LastFlagRedraw: i32,
    pub RenderCalls: i32,
    pub OverpassCalls: i32,
    pub OverpassValue: i32,
    pub VerifyHouseCalls: i32,
    pub LastVerifyHouse: i32,
    pub VerifyHouseResult: i32,
    pub CycleHouseCalls: i32,
    pub LastCycleHouse: i32,
    pub CycleHouseResult: i32,
    pub HouseAsPointerCalls: i32,
    pub LastHouseArg: i32,
    pub HouseNull: i32,
    pub InputCalls: i32,
    pub InputQueue: [i32; 32],
    pub InputLen: i32,
    pub InputPos: i32,
    pub AddTailCalls: i32,
    pub DrawAllCalls: i32,
    pub TurnOnCalls: i32,
    pub TurnOffCalls: i32,
    pub ListAddItemCalls: i32,
    pub ListCurrentIndex: i32,
    pub ListCtorCalls: i32,
    pub TextButtonCtorCalls: i32,
    pub MFCDRetrieveCalls: i32,
    pub LastMFCDName: [libc::c_char; 32],
    pub DialogBoxCalls: i32,
    pub LastDialogX: i32,
    pub LastDialogY: i32,
    pub LastDialogW: i32,
    pub LastDialogH: i32,
    pub DrawCaptionCalls: i32,
    pub LastCaptionId: i32,
    pub DrawBoxCalls: i32,
    pub ChangeWindowCalls: i32,
    pub SetLogicPageCalls: i32,
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub CallBackCalls: i32,
    pub FancyTextCalls: i32,
    pub LastFancyText: [libc::c_char; 64],
    pub LastFancyFlags: i32,
    pub FillRectCalls: i32,
    pub DrawLineCalls: i32,
    pub GetColorSchemeCalls: i32,
    pub WWMessageBoxCalls: i32,
    pub LastMessageBoxText: [libc::c_char; 64],
    pub FindOrMakeCalls: i32,
    pub FindOrMakeNull: i32,
    pub ObjectDeleteCalls: i32,
    pub LastDeletedTemplate: i32,
    pub DisplayCalls: i32,
    pub LastDisplayX: i32,
    pub LastDisplayY: i32,
    pub LastDisplayWindow: i32,
    pub LastDisplayHouse: i32,
    pub OccupyListCalls: i32,
    pub FullNameCalls: i32,
    pub AttachCalls: i32,
    pub ClickCellCalcCalls: i32,
    pub CellObjectCalls: i32,
    pub CellObjectIdx: i32,
    pub ClickCell: i32,
    pub BaseIsBuiltCalls: i32,
    pub BaseGetBuildingCalls: i32,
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
    pub StubSetHouseButtonsCalls: i32,
    pub LastSetHouseButtonsHouse: i32,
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
    pub StubScenarioDialogCalls: i32,
    pub ScenarioDialogResult: i32,
    pub StubHandleTriggersCalls: i32,
    pub StubSelectTriggerCalls: i32,
    pub SelectTriggerResult: i32,
    pub StubHandleTeamsCalls: i32,
    pub StubSelectTeamCalls: i32,
    pub SelectTeamResult: i32,
    pub StubTeamMembersCalls: i32,
    pub TeamMembersResult: i32,
    pub DoMenuCalls: i32,
    pub DoMenuResult: i32,
    pub WWMessageBoxResult: i32,
    pub StartScenarioCalls: i32,
    pub GoEditorCalls: i32,
    pub LastGoEditorValue: i32,
    pub EmergencyExitCalls: i32,
    pub MonoPrintfCalls: i32,
    pub MonoClearCalls: i32,
    pub FlagCellCalls: i32,
    pub TextStringCalls: i32,
    pub MainLoopCalls: i32,
    pub MainLoopResult: i32,
    pub PaletteSetCalls: i32,
    pub MouseOneTimeCalls: i32,
    pub MouseInitIOCalls: i32,
    pub MouseAICalls: i32,
    pub MouseDrawItCalls: i32,
    pub MouseReadINICalls: i32,
    pub MouseWriteINICalls: i32,
    pub MouseScrollMapCalls: i32,
    pub MouseScrollMapResult: i32,
    pub UnselectAllCalls: i32,
    pub SetTacticalCalls: i32,
    pub LastTacticalCoord: i64,
    pub AddButtonCalls: i32,
    pub AddSeq: [i32; 32],
    pub AddSeqLen: i32,
    pub RemoveButtonCalls: i32,
    pub RemoveSeq: [i32; 32],
    pub RemoveSeqLen: i32,
    pub SelectCalls: i32,
    pub LastSelectedIdx: i32,
    pub NextObjectCalls: i32,
    pub NextObjectIdx: i32,
    pub DefaultMouseAtTactical: i32,
    pub EditCtorCalls: i32,
    pub EditSetFocusCalls: i32,
    pub ControlFlagRedrawCalls: i32,
    pub MapFlagRedrawCalls: i32,
    pub GaugeSetValueCalls: i32,
    pub LastGaugeValue: i32,
    pub MissionNameCalls: i32,
    pub DoMenuUnknownKey: i32,
    pub TickCountValue: u32,
    pub DownResult: i32,
    pub UnselectCalls: i32,
    pub ClearOccupyCalls: i32,
    pub LastClearOccupyCoord: i64,
    pub LastMoveFacing: i32,
    pub LastCursorPosCell: i32,
    pub LastStartScenarioName: [libc::c_char; 64],
    pub LastDrawBoxStyle: i32,
    pub LastWindow: i32,
}
impl Default for MapeditStubRecord {
    fn default() -> Self {
        unsafe {
            MapeditStubRecord {
                PrepForAddCalls: [0_i32; 9],
                TypeCounts: [0_i32; 9],
                ClearListCalls: 0_i32,
                CreateOneOfCalls: 0_i32,
                LastCreateHouse: 0_i32,
                UnlimboCalls: 0_i32,
                LastUnlimboCoord: 0_i32,
                UnlimboScenarioInit: 0_i32,
                MarkCalls: 0_i32,
                LastMark: 0_i32,
                LastMarkIdx: 0_i32,
                CanEnterCalls: 0_i32,
                LastCanEnterCell: 0_i32,
                CanEnterResult: 0_i32,
                CellOccupierCalls: 0_i32,
                RecalcCalls: 0_i32,
                WallUpdateCalls: 0_i32,
                ConcreteCalcCalls: 0_i32,
                SetOccupyBitCalls: 0_i32,
                LastSetOccupyCoord: 0_i64,
                SpotFreeCalls: 0_i32,
                SpotFreeResult: 0_i32,
                ClosestCalls: 0_i32,
                ClosestSpot: 0_i64,
                PixelCoord: 0_i64,
                SetCursorPosCalls: 0_i32,
                SetCursorShapeCalls: 0_i32,
                LastCursorShapeNull: 0_i32,
                LastCursorShapeFirst: 0_i32,
                DefaultMouseCalls: 0_i32,
                LastDefaultMouse: 0_i32,
                OverrideMouseCalls: 0_i32,
                LastOverrideMouse: 0_i32,
                HidClearCalls: 0_i32,
                FlagRedrawCalls: 0_i32,
                LastFlagRedraw: 0_i32,
                RenderCalls: 0_i32,
                OverpassCalls: 0_i32,
                OverpassValue: 0_i32,
                VerifyHouseCalls: 0_i32,
                LastVerifyHouse: 0_i32,
                VerifyHouseResult: 0_i32,
                CycleHouseCalls: 0_i32,
                LastCycleHouse: 0_i32,
                CycleHouseResult: 0_i32,
                HouseAsPointerCalls: 0_i32,
                LastHouseArg: 0_i32,
                HouseNull: 0_i32,
                InputCalls: 0_i32,
                InputQueue: [0_i32; 32],
                InputLen: 0_i32,
                InputPos: 0_i32,
                AddTailCalls: 0_i32,
                DrawAllCalls: 0_i32,
                TurnOnCalls: 0_i32,
                TurnOffCalls: 0_i32,
                ListAddItemCalls: 0_i32,
                ListCurrentIndex: 0_i32,
                ListCtorCalls: 0_i32,
                TextButtonCtorCalls: 0_i32,
                MFCDRetrieveCalls: 0_i32,
                LastMFCDName: [(0 as libc::c_char); 32],
                DialogBoxCalls: 0_i32,
                LastDialogX: 0_i32,
                LastDialogY: 0_i32,
                LastDialogW: 0_i32,
                LastDialogH: 0_i32,
                DrawCaptionCalls: 0_i32,
                LastCaptionId: 0_i32,
                DrawBoxCalls: 0_i32,
                ChangeWindowCalls: 0_i32,
                SetLogicPageCalls: 0_i32,
                HideMouseCalls: 0_i32,
                ShowMouseCalls: 0_i32,
                CallBackCalls: 0_i32,
                FancyTextCalls: 0_i32,
                LastFancyText: [(0 as libc::c_char); 64],
                LastFancyFlags: 0_i32,
                FillRectCalls: 0_i32,
                DrawLineCalls: 0_i32,
                GetColorSchemeCalls: 0_i32,
                WWMessageBoxCalls: 0_i32,
                LastMessageBoxText: [(0 as libc::c_char); 64],
                FindOrMakeCalls: 0_i32,
                FindOrMakeNull: 0_i32,
                ObjectDeleteCalls: 0_i32,
                LastDeletedTemplate: 0_i32,
                DisplayCalls: 0_i32,
                LastDisplayX: 0_i32,
                LastDisplayY: 0_i32,
                LastDisplayWindow: 0_i32,
                LastDisplayHouse: 0_i32,
                OccupyListCalls: 0_i32,
                FullNameCalls: 0_i32,
                AttachCalls: 0_i32,
                ClickCellCalcCalls: 0_i32,
                CellObjectCalls: 0_i32,
                CellObjectIdx: 0_i32,
                ClickCell: 0_i32,
                BaseIsBuiltCalls: 0_i32,
                BaseGetBuildingCalls: 0_i32,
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
                StubSetHouseButtonsCalls: 0_i32,
                LastSetHouseButtonsHouse: 0_i32,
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
                StubScenarioDialogCalls: 0_i32,
                ScenarioDialogResult: 0_i32,
                StubHandleTriggersCalls: 0_i32,
                StubSelectTriggerCalls: 0_i32,
                SelectTriggerResult: 0_i32,
                StubHandleTeamsCalls: 0_i32,
                StubSelectTeamCalls: 0_i32,
                SelectTeamResult: 0_i32,
                StubTeamMembersCalls: 0_i32,
                TeamMembersResult: 0_i32,
                DoMenuCalls: 0_i32,
                DoMenuResult: 0_i32,
                WWMessageBoxResult: 0_i32,
                StartScenarioCalls: 0_i32,
                GoEditorCalls: 0_i32,
                LastGoEditorValue: 0_i32,
                EmergencyExitCalls: 0_i32,
                MonoPrintfCalls: 0_i32,
                MonoClearCalls: 0_i32,
                FlagCellCalls: 0_i32,
                TextStringCalls: 0_i32,
                MainLoopCalls: 0_i32,
                MainLoopResult: 0_i32,
                PaletteSetCalls: 0_i32,
                MouseOneTimeCalls: 0_i32,
                MouseInitIOCalls: 0_i32,
                MouseAICalls: 0_i32,
                MouseDrawItCalls: 0_i32,
                MouseReadINICalls: 0_i32,
                MouseWriteINICalls: 0_i32,
                MouseScrollMapCalls: 0_i32,
                MouseScrollMapResult: 0_i32,
                UnselectAllCalls: 0_i32,
                SetTacticalCalls: 0_i32,
                LastTacticalCoord: 0_i64,
                AddButtonCalls: 0_i32,
                AddSeq: [0_i32; 32],
                AddSeqLen: 0_i32,
                RemoveButtonCalls: 0_i32,
                RemoveSeq: [0_i32; 32],
                RemoveSeqLen: 0_i32,
                SelectCalls: 0_i32,
                LastSelectedIdx: 0_i32,
                NextObjectCalls: 0_i32,
                NextObjectIdx: 0_i32,
                DefaultMouseAtTactical: 0_i32,
                EditCtorCalls: 0_i32,
                EditSetFocusCalls: 0_i32,
                ControlFlagRedrawCalls: 0_i32,
                MapFlagRedrawCalls: 0_i32,
                GaugeSetValueCalls: 0_i32,
                LastGaugeValue: 0_i32,
                MissionNameCalls: 0_i32,
                DoMenuUnknownKey: 0_i32,
                TickCountValue: 0_u32,
                DownResult: 0_i32,
                UnselectCalls: 0_i32,
                ClearOccupyCalls: 0_i32,
                LastClearOccupyCoord: 0_i64,
                LastMoveFacing: 0_i32,
                LastCursorPosCell: 0_i32,
                LastStartScenarioName: [(0 as libc::c_char); 64],
                LastDrawBoxStyle: 0_i32,
                LastWindow: 0_i32,
            }
        }
    }
}
pub static mut record_28: std::cell::LazyCell<MapeditStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <MapeditStubRecord>::default() });
pub static mut ObjectTable_56: std::cell::LazyCell<[TemplateTypeClass; 64]> =
    std::cell::LazyCell::new(|| unsafe { [<TemplateTypeClass>::default(); 64] });
pub static mut BldgRefTable_57: std::cell::LazyCell<[BuildingTypeClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut PooledObjects_58: std::cell::LazyCell<[BuildingClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: BuildingClass = <BuildingClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TechnoTypeTable_59: std::cell::LazyCell<[TechnoTypeClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut HouseTable_60: std::cell::LazyCell<[HouseClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseClass = <HouseClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut KeyboardInstance_61: std::cell::LazyCell<KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: KeyboardClass = <KeyboardClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenInstance_62: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicBufferClass>::default() });
pub static mut LogicPageInstance_63: std::cell::LazyCell<GraphicPageClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicPageClass>::default() });
pub static mut SchemeInstance_64: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut ObjectCursor_65: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BaseBuiltTable_66: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut PlayerPtr_18: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut HouseTypeTable_19: std::cell::LazyCell<[HouseTypeClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut TriggerTable_20: std::cell::LazyCell<[TriggerClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TriggerClass = <TriggerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut CellTable_23: std::cell::LazyCell<[CellClass; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut Base_24: std::cell::LazyCell<BaseClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: BaseClass = <BaseClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Scen_25: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ScenarioClass = <ScenarioClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut GadgetTable_27: std::cell::LazyCell<[GadgetClass; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: GadgetClass = <GadgetClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut HidPage_29: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicBufferClass>::default() });
pub static mut SeenBuff_30: std::cell::LazyCell<*mut GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenInstance_62))
            as *mut GraphicBufferClass)
    });
pub static mut LogicPage_31: std::cell::LazyCell<*mut GraphicPageClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_63))
            as *mut GraphicPageClass)
    });
pub static mut Keyboard_32: std::cell::LazyCell<*mut KeyboardClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_61))
            as *mut KeyboardClass)
    });
pub static mut Map_52: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { <MapClass>::default() });
pub static mut ActiveEditor_53: std::cell::LazyCell<*mut MapEditClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ScenarioInit_33: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WindowList_34: std::cell::LazyCell<[[i32; 4]; 4]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 4]; 4] });
pub static mut WinW_35: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 152 });
pub static mut WinH_36: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 105 });
pub static mut SeenPage_38: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicBufferClass>::default() });
pub static mut GamePalette_39: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe { <PaletteClass>::default() });
pub static mut Session_40: std::cell::LazyCell<SessionStubClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SessionStubClass = <SessionStubClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Debug_Map_41: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Passable_42: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Debug_Flag_43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Frame_45: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MapCellX_46: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MapCellY_47: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MapCellWidth_48: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MapCellHeight_49: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UnknownKey_67: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ColorRemaps_37: std::cell::LazyCell<[RemapControlType; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: RemapControlType = <RemapControlType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut CurrentObject_50: std::cell::LazyCell<SelectedObjectsType> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SelectedObjectsType = <SelectedObjectsType>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Buttons_51: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut DummyTechnoType_68: std::cell::LazyCell<TechnoTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub unsafe fn copy_str_69(mut dst: *mut libc::c_char, mut src: *const libc::c_char, mut size: i32) {
    if !(!(src).is_null()) {
        src = c"".as_ptr();
    }
    (unsafe { strncpy_70(dst, src, (((size) - (1)) as usize)) });
    (*dst.offset(((size) - (1)) as isize)) = (0 as libc::c_char);
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .HouseAsPointerCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastHouseArg = house;
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).HouseNull != 0)
            || ((house) < (0)))
            || ((house) >= (32))
        {
            return std::ptr::null_mut();
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_60))
            [(house) as usize] as *mut HouseClass);
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *mut HouseTypeClass {
        let mut idx: i32 = ((house as i32) + (1));
        if ((idx) < (0)) {
            idx = 0;
        }
        if ((idx) >= (32)) {
            idx = 31;
        }
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_19))
            [(idx) as usize]);
    }
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut BuildingTypeClass {
        let mut idx: i32 = ((type_) & (7));
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut BldgRefTable_57))
            [(idx) as usize]);
    }
}
impl ObjectTypeClass {
    pub unsafe fn Occupy_List(this: *const Self) -> *const i16 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .OccupyListCalls
            .postfix_inc();
        return ((*this).Occupy).as_ptr();
    }
}
impl ObjectTypeClass {
    pub unsafe fn Full_Name(this: *const Self) -> *const libc::c_char {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .FullNameCalls
            .postfix_inc();
        return ((*this).FullNameBuf).as_ptr();
    }
}
impl ObjectTypeClass {
    pub unsafe fn Display(
        this: *const Self,
        mut x: i32,
        mut y: i32,
        mut window: i32,
        mut house: HousesType,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .DisplayCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastDisplayX = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastDisplayY = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastDisplayWindow = window;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastDisplayHouse =
            (house as i32);
    }
}
impl ObjectTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .CreateOneOfCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastCreateHouse =
            if !(house).is_null() {
                (*house).Idx
            } else {
                -1_i32
            };
        if ((*this).CreateFail != 0) {
            return std::ptr::null_mut();
        }
        let mut obj: *mut BuildingClass = {
            let __p: *mut BuildingClass = Box::leak(Box::new(<BuildingClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        let mut t: i32 = (((*this).TemplateIdx) & (7));
        (*obj).Idx =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))[(t) as usize].Idx;
        (*obj).TemplateIdx = (*this).TemplateIdx;
        (*obj).IsTechnoFlag = (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
            [(t) as usize]
            .IsTechnoFlag;
        (*obj).IsInfantryFlag = (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
            [(t) as usize]
            .IsInfantryFlag;
        (*obj).Coord =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))[(t) as usize].Coord;
        (*obj).OwnerHouse = (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
            [(t) as usize]
            .OwnerHouse;
        (*obj).UnlimboResult = (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
            [(t) as usize]
            .UnlimboResult;
        (*obj).PrimaryFacing = (*(&mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut PooledObjects_58,
        ))[(t) as usize] as *mut BuildingClass))
            .PrimaryFacing;
        (*obj).RTTI_ =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))[(t) as usize].RTTI_;
        (*obj).Strength = (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
            [(t) as usize]
            .Strength;
        (*obj).Mission = (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
            [(t) as usize]
            .Mission;
        (*obj).HealthRatio = (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
            [(t) as usize]
            .HealthRatio;
        (*obj).TargetVal = (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
            [(t) as usize]
            .TargetVal;
        (*obj).TypePtr = (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
            [(t) as usize]
            .TypePtr;
        (*obj).Trigger = (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
            [(t) as usize]
            .Trigger;
        (*obj).IsAllowedToSell = (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
            [(t) as usize]
            .IsAllowedToSell;
        (*obj).IsToRebuild = (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
            [(t) as usize]
            .IsToRebuild;
        (*obj).Class =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))[(t) as usize].Class;
        (unsafe {
            let ___dest: *mut libc::c_char = (*obj).FullNameBuf.as_mut_ptr();
            let ___src: *const libc::c_char =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))[(t) as usize]
                    .FullNameBuf
                    .as_mut_ptr())
                .cast_const();
            strcpy_71(___dest, ___src)
        });
        return (obj);
    }
}
impl ObjectTypeClass {
    pub unsafe fn Prep_For_Add_Category(mut category: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).PrepForAddCalls
            [(category) as usize]
            .postfix_inc();
        let mut count: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).TypeCounts
            [(category) as usize];
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_53)).is_null() {
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_53))).NumType
                [(category) as usize] = count;
            {
                let mut k: i32 = 0;
                'loop_: while ((k) < (count)) {
                    'for_body: {
                        let mut idx: i32 =
                            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_53)))
                                .ObjCount;
                        if ((idx) >= (0)) && ((idx) < (64)) {
                            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_53)))
                                .Objects[(idx) as usize] = (&mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut ObjectTable_56,
                            ))[(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut ObjectCursor_65,
                            )) as usize]
                                as *mut TemplateTypeClass);
                            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_53)))
                                .ObjCount
                                .postfix_inc();
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectCursor_65))
                            .postfix_inc();
                    }
                    k.postfix_inc();
                }
            }
        }
    }
}
impl TriggerClass {
    pub unsafe fn Attaches_To(this: *mut Self) -> AttachType {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .AttachCalls
            .postfix_inc();
        return (((*this).Attaches) as AttachType);
    }
}
pub unsafe fn Find_Or_Make_72(mut trigger: *mut TriggerClass) -> *mut TriggerClass {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .FindOrMakeCalls
        .postfix_inc();
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).FindOrMakeNull != 0) {
        return std::ptr::null_mut();
    }
    if !(!(trigger).is_null()) {
        return std::ptr::null_mut();
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_20))
        [(((*trigger).Idx) & (7)) as usize] as *mut TriggerClass);
}
impl DestructibleUnsafe for ObjectClass {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .ObjectDeleteCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastDeletedTemplate =
            (*this).TemplateIdx;
    }
}
impl ObjectClass {
    pub unsafe fn Mark(this: *mut Self, mut mark: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MarkCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastMark = mark;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastMarkIdx = (*this).Idx;
        return (0);
    }
}
impl ObjectClass {
    pub unsafe fn Can_Enter_Cell(this: *mut Self, mut cell: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .CanEnterCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastCanEnterCell = cell;
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).CanEnterResult);
    }
}
impl ObjectClass {
    pub unsafe fn Unlimbo(this: *mut Self, mut coord: i32) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .UnlimboCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastUnlimboCoord =
            ((coord as i64) as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).UnlimboScenarioInit =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_33));
        return (((*this).UnlimboResult) != (0));
    }
}
impl InfantryClass {
    pub unsafe fn Set_Occupy_Bit(this: *mut Self, mut coord: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .SetOccupyBitCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastSetOccupyCoord =
            (coord as i64);
    }
}
impl CellClass {
    pub unsafe fn Cell_Occupier(this: *mut Self) -> *mut ObjectClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .CellOccupierCalls
            .postfix_inc();
        return ((*this).Occupier);
    }
}
impl CellClass {
    pub unsafe fn Recalc_Attributes(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .RecalcCalls
            .postfix_inc();
    }
}
impl CellClass {
    pub unsafe fn Wall_Update(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .WallUpdateCalls
            .postfix_inc();
    }
}
impl CellClass {
    pub unsafe fn Concrete_Calc(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .ConcreteCalcCalls
            .postfix_inc();
    }
}
impl BaseClass {
    pub unsafe fn Is_Built(this: *mut Self, mut index: i32) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .BaseIsBuiltCalls
            .postfix_inc();
        return ((((index) >= (0)) && ((index) < (16)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut BaseBuiltTable_66))
                [(index) as usize])
                != (0)));
    }
}
impl BaseClass {
    pub unsafe fn Get_Building(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .BaseGetBuildingCalls
            .postfix_inc();
        return ({
            let __p: *mut BuildingClass = Box::leak(Box::new(<BuildingClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        });
    }
}
impl GadgetClass {
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .GetColorSchemeCalls
            .postfix_inc();
        return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SchemeInstance_64))
            as *mut RemapControlType);
    }
}
impl GadgetClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .TurnOnCalls
            .postfix_inc();
        (*this).OnOff = 1;
    }
}
impl GadgetClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .TurnOffCalls
            .postfix_inc();
        (*this).OnOff = 0;
    }
}
impl GadgetClass {
    pub unsafe fn Extract_Gadget(this: *mut Self, mut id: i32) -> *mut GadgetClass {
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GadgetTable_27))
            [((id) & (31)) as usize] as *mut GadgetClass);
    }
}
impl ControlClass {
    pub unsafe fn Add_Tail(this: *mut Self, control: *mut ControlClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .AddTailCalls
            .postfix_inc();
        (*this).Next = (control);
    }
}
impl ControlClass {
    pub unsafe fn Draw_All(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .DrawAllCalls
            .postfix_inc();
    }
}
impl ControlClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .InputCalls
            .postfix_inc();
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).InputPos)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).InputLen))
        {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).InputQueue
                [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
                    .InputPos
                    .postfix_inc()) as usize]);
        }
        return (258);
    }
}
impl TextButtonClass {}
impl TextButtonClass {}
impl ListClass {}
impl ListClass {
    pub unsafe fn Add_Item(this: *mut Self, mut text: *const libc::c_char) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .ListAddItemCalls
            .postfix_inc();
    }
}
impl ListClass {
    pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ListCurrentIndex);
    }
}
impl MFCD {
    pub unsafe fn Retrieve(mut name: *const libc::c_char) -> *const ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MFCDRetrieveCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
                    .LastMFCDName
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
            copy_str_69(_dst, name, _size)
        });
        return ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut dummy_73)) as *mut i32)
            as *const ::libc::c_void);
    }
}
static mut dummy_73: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .HidClearCalls
            .postfix_inc();
    }
}
impl GraphicPageClass {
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
    }
}
impl GraphicPageClass {
    pub unsafe fn Draw_Line(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .DrawLineCalls
            .postfix_inc();
    }
}
impl WWMessageBox {
    pub unsafe fn Process_1(this: *mut Self, mut text: *const libc::c_char) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .WWMessageBoxCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
                    .LastMessageBoxText
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            copy_str_69(_dst, text, _size)
        });
        return (0);
    }
}
pub unsafe fn Hide_Mouse_74() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_75() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back_76() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Dialog_Box_77(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .DialogBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastDialogX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastDialogY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastDialogW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastDialogH = h;
}
pub unsafe fn Draw_Caption_78(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .DrawCaptionCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastCaptionId = id;
}
pub unsafe fn Draw_Box_79(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut style: i32,
    mut filled: bool,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .DrawBoxCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastDrawBoxStyle = style;
}
pub unsafe fn Change_Window_80(mut window: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .ChangeWindowCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastWindow = window;
}
pub unsafe fn Set_Logic_Page_81(mut page: *mut GraphicBufferClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .SetLogicPageCalls
        .postfix_inc();
}
pub unsafe fn Fancy_Text_Print_82(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut scheme: *mut RemapControlType,
    mut color: i32,
    mut flags: TextPrintType,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .FancyTextCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .LastFancyText
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
        copy_str_69(_dst, text, _size)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFancyFlags = (flags as i32);
}
pub unsafe fn Flag_To_Redraw_83(mut redraw: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .FlagRedrawCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFlagRedraw =
        if redraw { 1 } else { 0 };
}
pub unsafe fn Click_Cell_Calc_84(mut x: i32, mut y: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .ClickCellCalcCalls
        .postfix_inc();
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ClickCell);
}
pub unsafe fn Cell_Object_85(mut cell: i32, mut x: i32, mut y: i32) -> *mut ObjectClass {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .CellObjectCalls
        .postfix_inc();
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).CellObjectIdx) < (0))
        || (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).CellObjectIdx) >= (8))
    {
        return std::ptr::null_mut();
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).CellObjectIdx) as usize]
        as *mut BuildingClass);
}
pub unsafe fn Pixel_To_Coord_86(mut x: i32, mut y: i32) -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).PixelCoord as i32);
}
pub unsafe fn Get_Mouse_X_87() -> i32 {
    return ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_32))).MouseQX);
}
pub unsafe fn Get_Mouse_Y_88() -> i32 {
    return ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_32))).MouseQY);
}
pub unsafe fn Is_Spot_Free_89(mut coord: i32) -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .SpotFreeCalls
        .postfix_inc();
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SpotFreeResult) != (0));
}
pub unsafe fn Closest_Free_Spot_90(mut coord: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .ClosestCalls
        .postfix_inc();
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ClosestSpot as i32);
}
pub unsafe fn Set_Default_Mouse_91(mut shape: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .DefaultMouseCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastDefaultMouse = shape;
}
pub unsafe fn Override_Mouse_Shape_92(mut shape: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .OverrideMouseCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastOverrideMouse = shape;
}
impl MouseClass {
    pub unsafe fn Render(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .RenderCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Set_Cursor_Pos_4(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .SetCursorPosCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Set_Cursor_Shape(this: *mut Self, mut shape: *const i16) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .SetCursorShapeCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastCursorShapeNull =
            if !(shape).is_null() { 0 } else { 1 };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastCursorShapeFirst =
            if !(shape).is_null() {
                ((*shape.offset((0) as isize)) as i32)
            } else {
                -99_i32
            };
    }
}
impl MouseClass {
    pub unsafe fn Overpass(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .OverpassCalls
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).OverpassValue);
    }
}
impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .PaletteSetCalls
            .postfix_inc();
    }
}
impl HouseClass {
    pub unsafe fn Flag_Attach(this: *mut Self, mut cell: i32, mut attach: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .FlagCellCalls
            .postfix_inc();
    }
}
impl HouseClass {
    pub unsafe fn Flag_Remove(this: *mut Self, mut target: i32, mut attach: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .FlagCellCalls
            .postfix_inc();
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
                this,
            )
        });
    }
}
impl ObjectClass {
    pub unsafe fn Class_Of(this: *mut Self) -> *mut TechnoTypeClass {
        return if !((*this).TypePtr).is_null() {
            (&mut (*(*this).TypePtr) as *mut TechnoTypeClass)
        } else {
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut DummyTechnoType_68))
                as *mut TechnoTypeClass)
        };
    }
}
impl BaseClass {
    pub unsafe fn Is_Node(this: *mut Self, mut building: *mut BuildingClass) -> bool {
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe { DynamicVectorClass_BaseNodeClass_::Count(&raw const (*this).Nodes) }))
            {
                'for_body: {
                    if (((*(unsafe {
                        DynamicVectorClass_BaseNodeClass_::operator_index_6(
                            &raw mut (*this).Nodes,
                            i,
                        )
                    }))
                    .Building)
                        == (building))
                    {
                        return (true);
                    }
                }
                i.postfix_inc();
            }
        }
        return (false);
    }
}
impl BaseClass {
    pub unsafe fn Get_Node(
        this: *mut Self,
        mut building: *mut BuildingClass,
    ) -> *mut BaseNodeClass {
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe { DynamicVectorClass_BaseNodeClass_::Count(&raw const (*this).Nodes) }))
            {
                'for_body: {
                    if (((*(unsafe {
                        DynamicVectorClass_BaseNodeClass_::operator_index_6(
                            &raw mut (*this).Nodes,
                            i,
                        )
                    }))
                    .Building)
                        == (building))
                    {
                        return (&mut (*(unsafe {
                            DynamicVectorClass_BaseNodeClass_::operator_index_6(
                                &raw mut (*this).Nodes,
                                i,
                            )
                        })) as *mut BaseNodeClass);
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}
impl MissionClass {
    pub unsafe fn Mission_Name(mut mission: MissionType) -> *const libc::c_char {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MissionNameCalls
            .postfix_inc();
        (unsafe {
            libc::snprintf(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut buf_93)).as_mut_ptr()
                    as *mut libc::c_char,
                ::std::mem::size_of::<[libc::c_char; 16]>() as usize,
                c"M%d".as_ptr() as *const libc::c_char,
                (mission as i32),
            )
        });
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut buf_93)).as_mut_ptr())
            .cast_const();
    }
}
static mut buf_93: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 16] });
impl ControlClass {}
impl ControlClass {
    pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .ControlFlagRedrawCalls
            .postfix_inc();
    }
}
impl TextButtonClass {}
impl EditClass {}
impl EditClass {
    pub unsafe fn Set_Focus(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .EditSetFocusCalls
            .postfix_inc();
    }
}
impl EditClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .ControlFlagRedrawCalls
            .postfix_inc();
    }
}
impl GaugeClass {
    pub unsafe fn Set_Maximum(this: *mut Self, mut max: i32) {
        (*this).Maximum = max;
    }
}
impl GaugeClass {
    pub unsafe fn Set_Value(this: *mut Self, mut value: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .GaugeSetValueCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastGaugeValue = value;
        (*this).Value = value;
    }
}
impl WWMessageBox {
    pub unsafe fn Process_2(
        this: *mut Self,
        mut text: *const libc::c_char,
        mut yes: i32,
        mut no: i32,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .WWMessageBoxCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
                    .LastMessageBoxText
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            copy_str_69(_dst, text, _size)
        });
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).WWMessageBoxResult);
    }
}
impl WWMessageBox {
    pub unsafe fn Process_3(
        this: *mut Self,
        mut text: *const libc::c_char,
        mut yes: i32,
        mut no: i32,
        mut cancel: i32,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .WWMessageBoxCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
                    .LastMessageBoxText
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
            copy_str_69(_dst, text, _size)
        });
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).WWMessageBoxResult);
    }
}
pub unsafe fn Add_A_Button_94(gadget: *mut GadgetClass) {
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
pub unsafe fn Remove_A_Button_95(gadget: *mut GadgetClass) {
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
pub unsafe fn Flag_Cell_96(mut cell: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .FlagCellCalls
        .postfix_inc();
}
pub unsafe fn As_Target_97(mut cell: i32) -> i32 {
    return (cell as i32);
}
pub unsafe fn Text_String_98(mut text: *const libc::c_char) -> *const libc::c_char {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .TextStringCalls
        .postfix_inc();
    return (text);
}
pub unsafe fn Do_Menu_99(mut menus: *mut *const libc::c_char, mut state: bool) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .DoMenuCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_67)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).DoMenuUnknownKey;
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).DoMenuResult);
}
pub unsafe fn Main_Loop_100() -> bool {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .MainLoopCalls
        .postfix_inc();
    return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).MainLoopResult) != (0));
}
pub unsafe fn Start_Scenario_101(mut name: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .StartScenarioCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .LastStartScenarioName
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
        copy_str_69(_dst, name, _size)
    });
}
pub unsafe fn Go_Editor_102(mut editor: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .GoEditorCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastGoEditorValue =
        if editor { 1 } else { 0 };
}
pub unsafe fn Emergency_Exit_103(mut code: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .EmergencyExitCalls
        .postfix_inc();
}
pub unsafe fn Mono_Clear_Screen_104() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .MonoClearCalls
        .postfix_inc();
}
pub unsafe fn Mono_Printf_105(mut fmt: *const libc::c_char, __args: Box<[VaArg]>) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .MonoPrintfCalls
        .postfix_inc();
}
impl CCINIClass {
    pub unsafe fn Get_Int(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut key: *const libc::c_char,
        mut def: i32,
    ) -> i32 {
        return (def);
    }
}
impl CCINIClass {
    pub unsafe fn Get_String(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut key: *const libc::c_char,
        mut def: *const libc::c_char,
        mut buf: *mut libc::c_char,
        mut size: i32,
    ) {
        if (!(buf).is_null()) && ((size) > (0)) {
            (unsafe { copy_str_69(buf, def, size) });
        }
    }
}
impl CCINIClass {
    pub unsafe fn Put_Int(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut key: *const libc::c_char,
        mut value: i32,
    ) {
    }
}
impl CCINIClass {
    pub unsafe fn Put_String(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut key: *const libc::c_char,
        mut value: *const libc::c_char,
    ) {
    }
}
impl MouseClass {
    unsafe fn One_Time(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MouseOneTimeCalls
            .postfix_inc();
    }
}
impl MouseClass {
    unsafe fn Init_IO(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MouseInitIOCalls
            .postfix_inc();
    }
}
impl MouseClass {
    unsafe fn AI(&mut self, input: *mut i32, x: i32, y: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MouseAICalls
            .postfix_inc();
    }
}
impl MouseClass {
    unsafe fn Draw_It(&mut self, forced: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MouseDrawItCalls
            .postfix_inc();
    }
}
impl MouseClass {
    unsafe fn Read_INI(&mut self, ini: *mut CCINIClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MouseReadINICalls
            .postfix_inc();
    }
}
impl MouseClass {
    unsafe fn Write_INI(&mut self, ini: *mut CCINIClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MouseWriteINICalls
            .postfix_inc();
    }
}
impl MouseClass {
    unsafe fn Scroll_Map(&mut self, facing: i32, distance: *mut i32, really: bool) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MouseScrollMapCalls
            .postfix_inc();
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MouseScrollMapResult)
            != (0));
    }
}
impl MouseClass {
    pub unsafe fn Unselect_All(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .UnselectAllCalls
            .postfix_inc();
        (unsafe {
            SelectedObjectsType::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
            )
        });
    }
}
impl MouseClass {
    pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .SetTacticalCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastTacticalCoord =
            (coord as i64);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).DefaultMouseAtTactical =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_33));
        (*this).TacticalCoord = coord;
    }
}
impl MapClass {
    pub unsafe fn Next_Object(this: *mut Self, mut obj: *mut ObjectClass) -> *mut ObjectClass {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .NextObjectCalls
            .postfix_inc();
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).NextObjectIdx) < (0))
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).NextObjectIdx) >= (8))
        {
            return std::ptr::null_mut();
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).NextObjectIdx) as usize]
            as *mut BuildingClass);
    }
}
impl MapClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut redraw: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .MapFlagRedrawCalls
            .postfix_inc();
    }
}
impl MapEditClass {
    pub unsafe fn Placement_Dialog(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubPlacementDialogCalls
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).PlacementDialogResult);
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
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).PlaceObjectResult);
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
        mut house: HousesType,
        mut btnlist: *mut GadgetClass,
        mut base_id: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubSetHouseButtonsCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastSetHouseButtonsHouse =
            (house as i32);
        if !((*this).HouseList).is_null() {
            (unsafe {
                ListClass::Set_Selected_Index(&raw mut (*(*this).HouseList), (house as i32))
            });
        }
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
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).NewScenarioResult);
    }
}
impl MapEditClass {
    pub unsafe fn Load_Scenario(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubLoadScenarioCalls
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LoadScenarioResult);
    }
}
impl MapEditClass {
    pub unsafe fn Save_Scenario(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubSaveScenarioCalls
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SaveScenarioResult);
    }
}
impl MapEditClass {
    pub unsafe fn Size_Map(this: *mut Self, mut x: i32, mut y: i32, mut w: i32, mut h: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubSizeMapCalls
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SizeMapResult);
    }
}
impl MapEditClass {
    pub unsafe fn Scenario_Dialog(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubScenarioDialogCalls
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ScenarioDialogResult);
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
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SelectTriggerResult);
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
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SelectTeamResult);
    }
}
impl MapEditClass {
    pub unsafe fn Team_Members(this: *mut Self, mut house: HousesType) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .StubTeamMembersCalls
            .postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).TeamMembersResult);
    }
}
pub static mut TickCount_44: std::cell::LazyCell<TickCountClass> =
    std::cell::LazyCell::new(|| unsafe { <TickCountClass>::default() });
impl TickCountClass {
    pub unsafe fn operator_call(this: *const Self) -> u32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).TickCountValue);
    }
}
impl TickCountClass {
    pub unsafe fn to_u32_2(this: *const Self) -> u32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).TickCountValue);
    }
}
pub unsafe fn KN_To_Facing_106(mut input: i32) -> i32 {
    return (((input) & (255)) as i32);
}
impl KeyboardClass {
    pub unsafe fn Down(this: *mut Self, mut key: i32) -> bool {
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).DownResult) != (0));
    }
}
impl ObjectClass {
    pub unsafe fn Unselect(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .UnselectCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    SelectedObjectsType::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_50,
                        )),
                    )
                }))
            {
                'for_body: {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)).Items
                        [(i) as usize])
                        == (this))
                    {
                        {
                            let mut k: i32 = i;
                            'loop_: while (((k) + (1))
                                < (unsafe {
                                    SelectedObjectsType::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_50,
                                        )),
                                    )
                                }))
                            {
                                'for_body: {
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_50,
                                    ))
                                    .Items[(k) as usize] = (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_50,
                                    ))
                                    .Items[((k) + (1)) as usize];
                                }
                                k.postfix_inc();
                            }
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50))
                            .Count_
                            .postfix_dec();
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl ObjectClass {
    pub unsafe fn Move(this: *mut Self, mut dir: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastMoveFacing = (dir as i32);
    }
}
impl InfantryClass {
    pub unsafe fn Clear_Occupy_Bit(this: *mut Self, mut coord: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .ClearOccupyCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastClearOccupyCoord =
            (coord as i64);
    }
}
impl GadgetClass {
    pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .ControlFlagRedrawCalls
            .postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Set_Cursor_Pos_5(this: *mut Self, mut cell: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .SetCursorPosCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastCursorPosCell =
            (cell as i32);
    }
}
pub unsafe fn Fancy_Text_Print_107(
    mut text: *const libc::c_char,
    mut x: i32,
    mut y: i32,
    mut scheme: *mut RemapControlType,
    mut color: i32,
    mut flags: TextPrintType,
    mut value: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        .FancyTextCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut libc::c_char = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            .LastFancyText
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 64]>() as i32);
        copy_str_69(_dst, text, _size)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LastFancyFlags = (flags as i32);
}
pub unsafe fn CNC_MAPEDIT_Record_Get_108() -> *mut MapeditStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
        as *mut MapeditStubRecord);
}
pub unsafe fn CNC_MAPEDIT_Record_Reset_109() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            as *mut MapeditStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapeditStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28))
            as *mut MapeditStubRecord) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_56)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TemplateTypeClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_56)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_56))[(i) as usize]
                    .TemplateIdx = i;
                {
                    let mut k: i32 = 0;
                    'loop_: while ((k) < (16)) {
                        'for_body: {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_56))
                                [(i) as usize]
                                .Occupy[(k) as usize] = ((-1_i32) as i16);
                        }
                        k.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
    }
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut BldgRefTable_57)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[BuildingTypeClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut BldgRefTable_57)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BldgRefTable_57))[(i) as usize]
                    .TemplateIdx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[BuildingClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))[(i) as usize]
                    .Idx = i;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))[(i) as usize]
                    .TemplateIdx = i;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))[(i) as usize]
                    .UnlimboResult = 1;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))[(i) as usize]
                    .TypePtr =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TechnoTypeTable_59))
                        [(i) as usize] as *mut TechnoTypeClass);
            }
            i.postfix_inc();
        }
    }
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TechnoTypeTable_59))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TechnoTypeClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TechnoTypeTable_59)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_60)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_60)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_60))[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    {
        let byte_0 =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_61))
                as *mut KeyboardClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_61))
            as *mut KeyboardClass) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_23)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[CellClass; 256]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_23)).as_mut_ptr()
            as *mut ::libc::c_void)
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_24)).House = HousesType_HOUSE_NONE;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut BaseBuiltTable_66))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[i32; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut BaseBuiltTable_66)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Percent = 100;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_20)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TriggerClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_20)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_20))[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut GadgetTable_27)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[GadgetClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut GadgetTable_27)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_19))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseTypeClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_19)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (unsafe {
                    libc::snprintf(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypeTable_19))
                            [(i) as usize]
                            .IniName
                            .as_mut_ptr() as *mut libc::c_char,
                        24_usize as usize,
                        c"H%d".as_ptr() as *const libc::c_char,
                        ((i) - (1)),
                    )
                });
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SchemeInstance_64)).Bright = 55;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SchemeInstance_64)).Shadow = 77;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectCursor_65)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_33)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_18)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinW_35)) = 152;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WinH_36)) = 105;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_34)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 4]; 4]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_34)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_41)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Passable_42)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_43)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).TickCountValue = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).DownResult = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_45)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_67)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_40)).Type = 0;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_37)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[RemapControlType; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_37)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_37))
        [(PlayerColorType_PCOLOR_BROWN) as usize]
        .Shadow = 103;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_37))
        [(PlayerColorType_PCOLOR_GREY) as usize]
        .Shadow = 102;
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50))
            as *mut SelectedObjectsType) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SelectedObjectsType>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50))
            as *mut SelectedObjectsType) as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_51)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_46)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_47)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_48)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_49)) = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_49))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_48))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_47))
    };
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_53)).is_null() {
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_53))).ObjCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_53))).Objects
                        [(i) as usize] = std::ptr::null();
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (9)) {
                'for_body: {
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_53))).NumType
                        [(i) as usize] = {
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_53)))
                            .TypeOffset[(i) as usize] = 0;
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_53)))
                            .TypeOffset[(i) as usize]
                    };
                }
                i.postfix_inc();
            }
        }
    }
}
pub unsafe fn CNC_MAPEDIT_TypeCount_Set_110(mut category: i32, mut count: i32) {
    if ((category) >= (0)) && ((category) < (9)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).TypeCounts
            [(category) as usize] = count;
    }
}
pub unsafe fn CNC_MAPEDIT_Object_Set_111(mut idx: i32, mut field: i32, mut value: i64) {
    if ((idx) < (0)) || ((idx) >= (64)) {
        return;
    }
    let mut o: *mut TemplateTypeClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_56))[(idx) as usize]
            as *mut TemplateTypeClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*o).RTTI_ = (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*o).Type = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*o).Width = (value as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*o).IsTiberium = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 4 => {
                (*o).CreateFail = (value as i32);
                break 'switch;
            }
            __v if __v == 6 => {
                (*o).OwnableMask = (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDIT_Object_Occupy_Set_112(mut idx: i32, mut pos: i32, mut value: i64) {
    if ((((idx) < (0)) || ((idx) >= (64))) || ((pos) < (0))) || ((pos) >= (16)) {
        return;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_56))[(idx) as usize].Occupy
        [(pos) as usize] = (value as i16);
}
pub unsafe fn CNC_MAPEDIT_Object_Name_Set_113(mut idx: i32, mut name: *const libc::c_char) {
    if ((idx) < (0)) || ((idx) >= (64)) {
        return;
    }
    (unsafe {
        let _dst: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_56))[(idx) as usize]
                .FullNameBuf
                .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
        copy_str_69(_dst, name, _size)
    });
}
pub unsafe fn CNC_MAPEDIT_Input_Set_114(mut pos: i32, mut key: i32) {
    if ((pos) < (0)) || ((pos) >= (32)) {
        return;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).InputQueue[(pos) as usize] = key;
    if (((pos) + (1)) > ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).InputLen)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).InputLen = ((pos) + (1));
    }
}
pub unsafe fn CNC_MAPEDIT_ListIndex_Set_115(mut idx: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ListCurrentIndex = idx;
}
pub unsafe fn CNC_MAPEDIT_Cell_Set_116(mut cell: i32, mut field: i32, mut value: i64) {
    if ((cell) < (0)) || ((cell) >= (256)) {
        return;
    }
    let mut c: *mut CellClass = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CellTable_23))
        [(cell) as usize] as *mut CellClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*c).Occupier = if (((value) >= (0_i64)) && ((value) < (8_i64))) {
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
                        [(value) as usize] as *mut BuildingClass)
                } else {
                    std::ptr::null_mut()
                };
                break 'switch;
            }
            __v if __v == 1 => {
                (*c).TType = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*c).TIcon = (value as u8);
                break 'switch;
            }
            __v if __v == 3 => {
                (*c).Overlay = (value as u8);
                break 'switch;
            }
            __v if __v == 4 => {
                (*c).OverlayData = (value as i32);
                break 'switch;
            }
            __v if __v == 5 => {
                (*c).Smudge = (value as u8);
                break 'switch;
            }
            __v if __v == 6 => {
                (unsafe {
                    TriggerRef::operator_assign_3(
                        &raw mut (*c).Trigger,
                        if (((value) >= (0_i64)) && ((value) < (8_i64))) {
                            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_20))
                                [(value) as usize]
                                as *mut TriggerClass)
                        } else {
                            std::ptr::null_mut()
                        },
                    )
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDIT_Pooled_Set_117(mut idx: i32, mut field: i32, mut value: i64) {
    if ((idx) < (0)) || ((idx) >= (8)) {
        return;
    }
    let mut o: *mut ObjectClass =
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))[(idx) as usize]
            as *mut BuildingClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*o).IsTechnoFlag = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 1 => {
                (*o).Coord = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*o).OwnerHouse = ((value) as HousesType);
                break 'switch;
            }
            __v if __v == 3 => {
                (*o).UnlimboResult = (value as i32);
                break 'switch;
            }
            __v if __v == 4 => {
                (*o).IsInfantryFlag = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 5 => {
                (*o).RTTI_ = (value as i32);
                break 'switch;
            }
            __v if __v == 6 => {
                (unsafe {
                    FacingClass::Set(
                        &raw mut (*(o as *mut TechnoClass)).PrimaryFacing,
                        (value as i32),
                    )
                });
                break 'switch;
            }
            __v if __v == 7 => {
                (*o).Strength = (value as i32);
                break 'switch;
            }
            __v if __v == 8 => {
                (*o).TargetVal = (value as i32);
                break 'switch;
            }
            __v if __v == 9 => {
                (*o).Mission = (value as i32);
                break 'switch;
            }
            __v if __v == 10 => {
                (*o).HealthRatio = (value as i32);
                break 'switch;
            }
            __v if __v == 13 => {
                (*(o as *mut BuildingClass)).IsAllowedToSell = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 14 => {
                (*(o as *mut BuildingClass)).IsToRebuild = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 15 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TechnoTypeTable_59))
                    [(idx) as usize]
                    .RTTI_ = (value as i32);
                (*o).TypePtr =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TechnoTypeTable_59))
                        [(idx) as usize] as *mut TechnoTypeClass);
                break 'switch;
            }
            __v if __v == 16 => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TechnoTypeTable_59))
                    [(idx) as usize]
                    .IsTurretEquipped = ((value) != (0_i64));
                (*o).TypePtr =
                    (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TechnoTypeTable_59))
                        [(idx) as usize] as *mut TechnoTypeClass);
                break 'switch;
            }
            __v if __v == 17 => {
                (unsafe {
                    TriggerRef::operator_assign_3(
                        &raw mut (*o).Trigger,
                        if (((value) >= (0_i64)) && ((value) < (8_i64))) {
                            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_20))
                                [(value) as usize]
                                as *mut TriggerClass)
                        } else {
                            std::ptr::null_mut()
                        },
                    )
                });
                break 'switch;
            }
            __v if __v == 18 => {
                let mut b: *mut BuildingClass = (o as *mut BuildingClass);
                (*b).Class = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ClassTable_118))
                    [(idx) as usize] as *mut BuildingTypeClass);
                (*(*b).Class).Level = (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDIT_BaseNode_Set_119(mut pos: i32, mut type_: i32, mut cell: i64) {
    (unsafe {
        let mut _object: BaseNodeClass = <BaseNodeClass>::zero_init();
        BaseNodeClass::construct_1(&raw mut _object, type_, (cell as i32));
        DynamicVectorClass_BaseNodeClass_::Add(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_24)).Nodes,
            &mut _object,
        )
    });
}
pub unsafe fn CNC_MAPEDIT_BaseHouse_Set_120(mut house: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_24)).House = ((house) as HousesType);
}
pub unsafe fn CNC_MAPEDIT_BaseBuilt_Set_121(mut pos: i32, mut built: i32) {
    if ((pos) >= (0)) && ((pos) < (16)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BaseBuiltTable_66))[(pos) as usize] = built;
    }
}
pub unsafe fn CNC_MAPEDIT_ScenPercent_Set_122(mut percent: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Percent = percent;
}
pub unsafe fn CNC_MAPEDIT_VerifyHouse_Set_123(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).VerifyHouseResult = result;
}
pub unsafe fn CNC_MAPEDIT_CycleHouse_Set_124(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).CycleHouseResult = result;
}
pub unsafe fn CNC_MAPEDIT_HouseNull_Set_125(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).HouseNull = value;
}
pub unsafe fn CNC_MAPEDIT_CanEnter_Set_126(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).CanEnterResult = result;
}
pub unsafe fn CNC_MAPEDIT_SpotFree_Set_127(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SpotFreeResult = result;
}
pub unsafe fn CNC_MAPEDIT_ClosestSpot_Set_128(mut coord: i64) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ClosestSpot = coord;
}
pub unsafe fn CNC_MAPEDIT_PixelCoord_Set_129(mut coord: i64) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).PixelCoord = coord;
}
pub unsafe fn CNC_MAPEDIT_CellObject_Set_130(mut idx: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).CellObjectIdx = idx;
}
pub unsafe fn CNC_MAPEDIT_ClickCell_Set_131(mut cell: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ClickCell = cell;
}
pub unsafe fn CNC_MAPEDIT_Mouse_Set_132(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_61)).MouseQX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyboardInstance_61)).MouseQY = y;
}
pub unsafe fn CNC_MAPEDIT_FindOrMake_Set_133(mut is_null: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).FindOrMakeNull = is_null;
}
pub unsafe fn CNC_MAPEDIT_Trigger_Set_134(mut idx: i32, mut attaches: i32) {
    if ((idx) >= (0)) && ((idx) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_20))[(idx) as usize]
            .Attaches = attaches;
    }
}
pub unsafe fn CNC_MAPEDIT_CurTrigger_Set_135(mut idx: i32) {
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_53)).is_null() {
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ActiveEditor_53))).CurTrigger =
            if (((idx) >= (0)) && ((idx) < (8))) {
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTable_20))
                    [(idx) as usize] as *mut TriggerClass)
            } else {
                std::ptr::null_mut()
            };
    }
}
pub unsafe fn CNC_MAPEDIT_Overpass_Set_136(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).OverpassValue = value;
}
pub unsafe fn CNC_MAPEDIT_DoMenu_Set_137(mut result: i32, mut unknown_key: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).DoMenuResult = result;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).DoMenuUnknownKey = unknown_key;
}
pub unsafe fn CNC_MAPEDIT_MainLoop_Set_138(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).MainLoopResult = result;
}
pub unsafe fn CNC_MAPEDIT_WWMessageBoxResult_Set_139(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).WWMessageBoxResult = result;
}
pub unsafe fn CNC_MAPEDIT_PlacementDialogResult_Set_140(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).PlacementDialogResult = result;
}
pub unsafe fn CNC_MAPEDIT_PlaceObjectResult_Set_141(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).PlaceObjectResult = result;
}
pub unsafe fn CNC_MAPEDIT_NewScenarioResult_Set_142(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).NewScenarioResult = result;
}
pub unsafe fn CNC_MAPEDIT_LoadScenarioResult_Set_143(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).LoadScenarioResult = result;
}
pub unsafe fn CNC_MAPEDIT_SaveScenarioResult_Set_144(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SaveScenarioResult = result;
}
pub unsafe fn CNC_MAPEDIT_SizeMapResult_Set_145(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SizeMapResult = result;
}
pub unsafe fn CNC_MAPEDIT_ScenarioDialogResult_Set_146(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).ScenarioDialogResult = result;
}
pub unsafe fn CNC_MAPEDIT_SelectTriggerResult_Set_147(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SelectTriggerResult = result;
}
pub unsafe fn CNC_MAPEDIT_SelectTeamResult_Set_148(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).SelectTeamResult = result;
}
pub unsafe fn CNC_MAPEDIT_TeamMembersResult_Set_149(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).TeamMembersResult = result;
}
pub unsafe fn CNC_MAPEDIT_ScrollMapResult_Set_150(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).MouseScrollMapResult = result;
}
pub unsafe fn CNC_MAPEDIT_TickCount_Set_151(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).TickCountValue = (value as u32);
}
pub unsafe fn CNC_MAPEDIT_Down_Set_152(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).DownResult = value;
}
pub unsafe fn CNC_MAPEDIT_DebugMap_Set_153(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_41)) = ((value) != (0));
}
pub unsafe fn CNC_MAPEDIT_SessionType_Set_154(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_40)).Type = value;
}
pub unsafe fn CNC_MAPEDIT_BaseNodeBuilding_Set_155(mut pos: i32, mut pooled_idx: i32) {
    if ((((pos) >= (0))
        && ((pos)
            < (unsafe {
                DynamicVectorClass_BaseNodeClass_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_24)).Nodes,
                )
            })))
        && ((pooled_idx) >= (0)))
        && ((pooled_idx) < (8))
    {
        (*(unsafe {
            DynamicVectorClass_BaseNodeClass_::operator_index_6(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_24)).Nodes,
                pos,
            )
        }))
        .Building = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
            [(pooled_idx) as usize] as *mut BuildingClass);
    }
}
pub unsafe fn CNC_MAPEDIT_HouseFlagHome_Set_156(mut house: i32, mut cell: i64) {
    if ((house) >= (0)) && ((house) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_60))[(house) as usize]
            .FlagHome = (cell as i32);
    }
}
pub unsafe fn CNC_MAPEDIT_PooledName_Set_157(mut idx: i32, mut name: *const libc::c_char) {
    if ((idx) >= (0)) && ((idx) < (8)) {
        (unsafe {
            let _dst: *mut libc::c_char =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))[(idx) as usize]
                    .FullNameBuf
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 32]>() as i32);
            copy_str_69(_dst, name, _size)
        });
    }
}
pub unsafe fn CNC_MAPEDIT_Current_Add_158(mut idx: i32) {
    if ((idx) >= (0)) && ((idx) < (8)) {
        (unsafe {
            SelectedObjectsType::Add(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PooledObjects_58))
                    [(idx) as usize] as *mut BuildingClass),
            )
        });
    }
}
pub unsafe fn CNC_MAPEDIT_DebugFlag_Set_159(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_43)) = ((value) != (0));
}
pub unsafe fn CNC_MAPEDIT_ScenWaypoint_Set_160(mut idx: i32, mut cell: i64) {
    if ((idx) >= (0)) && ((idx) < (10)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Waypoint[(idx) as usize] =
            (cell as i32);
    }
}
pub unsafe fn CNC_MAPEDIT_NextObject_Set_161(mut idx: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_28)).NextObjectIdx = idx;
}
static mut ClassTable_118: std::cell::LazyCell<[BuildingTypeClass; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl DynamicVectorClass_BaseNodeClass_ {
    pub unsafe fn Delete(this: *mut Self, object: *const BaseNodeClass) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (unsafe {
                        WeaklyEqualityComparableWithUnsafe::equal(
                            &raw const (*this).Items[(i) as usize],
                            object,
                        )
                    }) {
                        {
                            let mut k: i32 = i;
                            'loop_: while (((k) + (1)) < ((*this).ActiveCount)) {
                                'for_body: {
                                    (*this).Items[(k) as usize] =
                                        (*this).Items[((k) + (1)) as usize];
                                }
                                k.postfix_inc();
                            }
                        }
                        (*this).ActiveCount.postfix_dec();
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl DefaultConstructibleUnsafe for MapEditClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Objects).write([std::ptr::null(); 64]);
        (&raw mut (*this).ObjCount).write(0_i32);
        (&raw mut (*this).LastChoice).write(0_i32);
        (&raw mut (*this).LastHouse).write((0 as libc::c_char));
        (&raw mut (*this).NumType).write([0_i32; 9]);
        (&raw mut (*this).TypeOffset).write([0_i32; 9]);
        (&raw mut (*this).CurTrigger).write(std::ptr::null_mut());
        (&raw mut (*this).BaseBuilding).write(0_u32);
        (&raw mut (*this).HouseList).write(std::ptr::null_mut());
        (&raw mut (*this).GrabbedObject).write(std::ptr::null_mut());
        (&raw mut (*this).GrabOffset).write(0_i32);
        (&raw mut (*this).LastClickTime).write(0_u32);
        (&raw mut (*this).Changed).write(0_u32);
        (&raw mut (*this).LMouseDown).write(0_u32);
        (&raw mut (*this).CurTeam).write(std::ptr::null_mut());
        (&raw mut (*this).MissionList).write(std::ptr::null_mut());
        (&raw mut (*this).HealthGauge).write(std::ptr::null_mut());
        (&raw mut (*this).FacingDial).write(std::ptr::null_mut());
        (&raw mut (*this).MapArea).write(std::ptr::null_mut());
        (&raw mut (*this).HealthText).write(std::ptr::null_mut());
        (&raw mut (*this).Sellable).write(std::ptr::null_mut());
        (&raw mut (*this).Rebuildable).write(std::ptr::null_mut());
        (&raw mut (*this).BaseGauge).write(std::ptr::null_mut());
        (&raw mut (*this).BaseLabel).write(std::ptr::null_mut());
        (*this).ObjCount = 0;
        (*this).LastChoice = 0;
        (*this).LastHouse = HousesType_HOUSE_GOOD;
        (*this).GrabbedObject = std::ptr::null_mut();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (9)) {
                'for_body: {
                    (*this).NumType[(i) as usize] = 0;
                    (*this).TypeOffset[(i) as usize] = 0;
                }
                i.postfix_inc();
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Waypoint[(0) as usize] = 0;
        (*this).CurrentCell = 0;
        (*this).CurTeam = std::ptr::null_mut();
        (*this).CurTrigger = std::ptr::null_mut();
        (*this).Changed = 0_u32;
        (*this).LMouseDown = 0_u32;
        (*this).BaseBuilding = (false as u32);
    }
}
pub static mut MapEditMissions_55: std::cell::LazyCell<[MissionType; 9]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            MissionType_MISSION_GUARD,
            MissionType_MISSION_STICKY,
            MissionType_MISSION_HARMLESS,
            MissionType_MISSION_HARVEST,
            MissionType_MISSION_GUARD_AREA,
            MissionType_MISSION_RETURN,
            MissionType_MISSION_AMBUSH,
            MissionType_MISSION_HUNT,
            MissionType_MISSION_SLEEP,
        ]
    });
pub static mut HealthBuf_54: std::cell::LazyCell<[libc::c_char; 20]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 20] });
impl MapEditClass {
    pub unsafe fn Clear_List(this: *mut Self) {
        (*this).ObjCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (9)) {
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
                    __v if __v == (anon_17_RTTI_TEMPLATETYPE as i32) => {
                        (*this).NumType[(0) as usize].postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (anon_17_RTTI_OVERLAYTYPE as i32) => {
                        (*this).NumType[(1) as usize].postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (anon_17_RTTI_SMUDGETYPE as i32) => {
                        (*this).NumType[(2) as usize].postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (anon_17_RTTI_TERRAINTYPE as i32) => {
                        (*this).NumType[(3) as usize].postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (anon_17_RTTI_UNITTYPE as i32) => {
                        (*this).NumType[(4) as usize].postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (anon_17_RTTI_INFANTRYTYPE as i32) => {
                        (*this).NumType[(5) as usize].postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (anon_17_RTTI_VESSELTYPE as i32) => {
                        (*this).NumType[(6) as usize].postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (anon_17_RTTI_BUILDINGTYPE as i32) => {
                        (*this).NumType[(7) as usize].postfix_inc();
                        break 'switch;
                    }
                    __v if __v == (anon_17_RTTI_AIRCRAFTTYPE as i32) => {
                        (*this).NumType[(8) as usize].postfix_inc();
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
    pub unsafe fn Mouse_Moved(this: *mut Self) -> bool {
        let mut objtype: *const ObjectTypeClass = std::ptr::null();
        let mut retcode: bool = false;
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut old_mx_163))
            == (unsafe { Get_Mouse_X_87() }))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut old_my_164))
                == (unsafe { Get_Mouse_Y_88() }))
        {
            return (false);
        }
        if !((*this).PendingObject).is_null() {
            objtype = (*this).PendingObject;
        } else {
            if !((*this).GrabbedObject).is_null() {
                objtype = (unsafe { ObjectClass::Class_Of(&raw mut (*(*this).GrabbedObject)) });
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut old_mx_163)) =
                    (unsafe { Get_Mouse_X_87() });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut old_my_164)) =
                    (unsafe { Get_Mouse_Y_88() });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut old_zonecell_165)) =
                    (*this).ZoneCell;
                return (false);
            }
        }
        if ((unsafe { ObjectTypeClass::What_Am_I(&raw const (*objtype)) })
            == (anon_17_RTTI_INFANTRYTYPE as i32))
        {
            retcode = true;
        } else {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut old_zonecell_165))
                != ((*this).ZoneCell))
            {
                retcode = true;
            } else {
                retcode = false;
            }
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut old_mx_163)) =
            (unsafe { Get_Mouse_X_87() });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut old_my_164)) =
            (unsafe { Get_Mouse_Y_88() });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut old_zonecell_165)) = (*this).ZoneCell;
        return (retcode);
    }
}
static mut old_mx_163: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut old_my_164: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut old_zonecell_165: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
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
        (unsafe { Override_Mouse_Shape_92(0) });
        process = true;
        'loop_: while process {
            (unsafe { Call_Back_76() });
            (unsafe { Hide_Mouse_74() });
            selection = (unsafe {
                Do_Menu_99(
                    (&mut _menus[(0) as usize] as *mut *const libc::c_char),
                    true,
                )
            });
            (unsafe { Show_Mouse_75() });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_67)) == (258))
                || ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_67)) == (8192)))
                || ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_67)) == (8193))
            {
                break;
            }
            'switch: {
                match { selection } {
                    __v if __v == 0 => {
                        if ((*this).Changed != 0) {
                            rc = (unsafe {
                                WWMessageBox::Process_2(
                                    &mut <WWMessageBox>::default(),
                                    c"Save Changes?".as_ptr(),
                                    910,
                                    911,
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HidPage_29,
                                    )),
                                )
                            });
                            (unsafe { Flag_To_Redraw_83(true) });
                            (unsafe { MouseClass::Render(this) });
                            if ((rc) == (0)) {
                                if ((unsafe { MapEditClass::Save_Scenario(this) }) != (0)) {
                                    break 'switch;
                                } else {
                                    (*this).Changed = 0_u32;
                                }
                            }
                        }
                        if ((unsafe { MapEditClass::New_Scenario(this) }) == (0)) {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25))
                                .CarryOverMoney = 0;
                            (*this).Changed = 1_u32;
                        }
                        process = false;
                        break 'switch;
                    }
                    __v if __v == 1 => {
                        if ((*this).Changed != 0) {
                            rc = (unsafe {
                                WWMessageBox::Process_2(
                                    &mut <WWMessageBox>::default(),
                                    c"Save Changes?".as_ptr(),
                                    910,
                                    911,
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HidPage_29,
                                    )),
                                )
                            });
                            (unsafe { Flag_To_Redraw_83(true) });
                            (unsafe { MouseClass::Render(this) });
                            if ((rc) == (0)) {
                                if ((unsafe { MapEditClass::Save_Scenario(this) }) != (0)) {
                                    break 'switch;
                                } else {
                                    (*this).Changed = 0_u32;
                                }
                            }
                        }
                        if ((unsafe { MapEditClass::Load_Scenario(this) }) == (0)) {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25))
                                .CarryOverMoney = 0;
                            (*this).Changed = 0_u32;
                        }
                        process = false;
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        if ((unsafe { MapEditClass::Save_Scenario(this) }) == (0)) {
                            (*this).Changed = 0_u32;
                        }
                        process = false;
                        break 'switch;
                    }
                    __v if __v == 3 => {
                        if ((unsafe {
                            MapEditClass::Size_Map(
                                this,
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellX_46)),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellY_47)),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellWidth_48)),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut MapCellHeight_49)),
                            )
                        }) == (0))
                        {
                            process = false;
                            (*this).Changed = 1_u32;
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
                            (*this).Changed = 1_u32;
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
                                WWMessageBox::Process_3(
                                    &mut <WWMessageBox>::default(),
                                    c"Save Changes?".as_ptr(),
                                    910,
                                    911,
                                    912,
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HidPage_29,
                                    )),
                                )
                            });
                            (unsafe { Flag_To_Redraw_83(true) });
                            (unsafe { MouseClass::Render(this) });
                            if ((rc) == (2)) {
                                return;
                            }
                            if ((rc) == (0)) {
                                if ((unsafe { MapEditClass::Save_Scenario(this) }) != (0)) {
                                    break 'switch;
                                } else {
                                    (*this).Changed = 0_u32;
                                }
                            }
                        }
                        (*this).Changed = 0_u32;
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_41)) = false;
                        (unsafe {
                            Start_Scenario_101(
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25))
                                    .ScenarioName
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_29)),
            )
        });
        (unsafe { Flag_To_Redraw_83(true) });
        (unsafe { MouseClass::Render(this) });
    }
}
impl MapEditClass {
    pub unsafe fn AI_Menu(this: *mut Self) {
        let mut selection: i32 = 0_i32;
        let mut process: bool = false;
        let mut _menus: [*const libc::c_char; 7] = [std::ptr::null(); 7];
        _menus[(0) as usize] = c"Pre-Build a Base".as_ptr();
        _menus[(1) as usize] = c"Edit Triggers".as_ptr();
        _menus[(2) as usize] = c"Edit Teams".as_ptr();
        _menus[(3) as usize] = std::ptr::null();
        (unsafe { Override_Mouse_Shape_92(0) });
        process = true;
        'loop_: while process {
            (unsafe { Call_Back_76() });
            (unsafe { Hide_Mouse_74() });
            selection = (unsafe {
                Do_Menu_99(
                    (&mut _menus[(0) as usize] as *mut *const libc::c_char),
                    true,
                )
            });
            (unsafe { Show_Mouse_75() });
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_67)) == (258))
                || ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_67)) == (8192)))
                || ((*std::cell::LazyCell::force_mut(&mut *&raw mut UnknownKey_67)) == (8193))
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
                        (unsafe { MapEditClass::Handle_Triggers(this) });
                        if !((*this).CurTrigger).is_null() {
                            (unsafe { MapEditClass::Start_Trigger_Placement(this) });
                        }
                        process = false;
                        break 'switch;
                    }
                    __v if __v == 2 => {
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
        mut house: HousesType,
        mut objtype: *const ObjectTypeClass,
    ) -> bool {
        return (((unsafe { ObjectTypeClass::Get_Ownable(&raw const (*objtype)) })
            & ((1) << (house as i32)))
            != (0));
    }
}
impl MapEditClass {
    pub unsafe fn Cycle_House(
        this: *mut Self,
        mut curhouse: HousesType,
        mut _a1: *const ObjectTypeClass,
    ) -> HousesType {
        let mut count: HousesType = (0 as libc::c_char);
        count = HousesType_HOUSE_NONE;
        'loop_: while true {
            (unsafe {
                let _h: *mut HousesType = &mut curhouse;
                operator_post_inc_15(_h, 0)
            });
            if ((curhouse as i32) == (HousesType_HOUSE_COUNT as i32)) {
                curhouse = HousesType_HOUSE_FIRST;
            }
            (unsafe {
                let _h: *mut HousesType = &mut count;
                operator_post_inc_15(_h, 0)
            });
            if ((count as i32) == (HousesType_HOUSE_COUNT as i32)) {
                curhouse = HousesType_HOUSE_NONE;
                break;
            }
            break;
        }
        return (curhouse);
    }
}
impl MapEditClass {
    pub unsafe fn Fatal(this: *mut Self, mut txt: i32) {
        (unsafe { libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (txt)) });
        (unsafe { Emergency_Exit_103(1) });
    }
}
impl MapEditClass {
    unsafe fn Detach(&mut self, object: *mut ObjectClass) {
        if ((self.GrabbedObject) == (object)) {
            self.GrabbedObject = std::ptr::null_mut();
        }
    }
}
impl MapEditClass {
    pub unsafe fn Get_Waypoint_Name(this: *mut Self, mut wayptname: *mut libc::c_char) -> bool {
        let mut cancel: bool = false;
        (*wayptname.offset((0) as isize)) = (0 as libc::c_char);
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        object_unsafe!(
            button,
            TextButtonClass::construct_3(
                (anon_167_BUTTON_OK as i32),
                913,
                ((((TextPrintType_TPF_CENTER_T as i32) | (9)) | (16)) as TextPrintType),
                (anon_166_D_BUTTON_X as i32),
                (anon_166_D_BUTTON_Y as i32),
                (anon_166_D_BUTTON_W as i32)
            )
        );
        object_unsafe!(
            cancelbtn,
            TextButtonClass::construct_3(
                (anon_167_BUTTON_CANCEL as i32),
                912,
                ((((TextPrintType_TPF_CENTER_T as i32) | (9)) | (16)) as TextPrintType),
                (anon_166_D_CANCEL_X as i32),
                (anon_166_D_CANCEL_Y as i32),
                (anon_166_D_CANCEL_W as i32)
            )
        );
        object_unsafe!(
            editbtn,
            EditClass(
                (anon_167_BUTTON_EDIT as i32),
                wayptname,
                3,
                (unsafe { operator_bitor_16(TextPrintType_TPF_EFNT, TextPrintType_TPF_NOSHADOW,) }),
                (anon_166_D_EDIT_X as i32),
                (anon_166_D_EDIT_Y as i32),
                (anon_166_D_EDIT_W as i32),
                -1_i32,
                (EditClass_EditEnum_ALPHANUMERIC as i32)
            )
        );
        (unsafe {
            Set_Logic_Page_81((*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_30)))
        });
        commands = (&mut button as *mut TextButtonClass);
        (unsafe { ControlClass::Add_Tail(&raw mut cancelbtn, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail(&raw mut editbtn, &mut (*commands)) });
        (unsafe { EditClass::Set_Focus(&raw mut editbtn) });
        let mut firsttime: bool = true;
        let mut display: bool = true;
        let mut process: bool = true;
        'loop_: while process {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_40)).Type) == (0)) {
                (unsafe { Call_Back_76() });
            } else if (unsafe { Main_Loop_100() }) {
                process = false;
                cancel = true;
            }
            if display {
                (unsafe { Hide_Mouse_74() });
                if display {
                    (unsafe {
                        Dialog_Box_77(
                            (anon_166_D_DIALOG_X as i32),
                            (anon_166_D_DIALOG_Y as i32),
                            (anon_166_D_DIALOG_W as i32),
                            (anon_166_D_DIALOG_H as i32),
                        )
                    });
                }
                if display {
                    (unsafe { ControlClass::Flag_List_To_Redraw(&raw mut (*commands)) });
                }
                (unsafe { Show_Mouse_75() });
                display = false;
            }
            let mut input: i32 = (unsafe { ControlClass::Input(&raw mut (*commands)) });
            if firsttime {
                firsttime = false;
                (unsafe { EditClass::Set_Focus(&raw mut editbtn) });
                (unsafe { EditClass::Flag_To_Redraw(&raw mut editbtn) });
            }
            if ((input) == (257)) {
                input = (((anon_167_BUTTON_OK as i32) | (4096)) as i32);
            }
            'switch: {
                match { input } {
                    __v if __v == ((anon_167_BUTTON_OK as i32) | (4096)) => {
                        (unsafe { Hide_Mouse_74() });
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SeenPage_38,
                                )),
                            )
                        });
                        (unsafe {
                            PaletteClass::Set(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut GamePalette_39,
                                )),
                            )
                        });
                        (unsafe { Show_Mouse_75() });
                        process = false;
                        cancel = false;
                        break 'switch;
                    }
                    __v if __v == (258) || __v == ((anon_167_BUTTON_CANCEL as i32) | (4096)) => {
                        (unsafe { Hide_Mouse_74() });
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut SeenPage_38,
                                )),
                            )
                        });
                        (unsafe {
                            PaletteClass::Set(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut GamePalette_39,
                                )),
                            )
                        });
                        (unsafe { Show_Mouse_75() });
                        cancel = true;
                        process = false;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
        }
        (unsafe {
            MapClass::Flag_To_Redraw(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_52)),
                true,
            )
        });
        if cancel {
            return (false);
        }
        return (true);
    }
}
pub type anon_166 = u32;
pub const anon_166_D_DIALOG_W: anon_166 = 100;
pub const anon_166_D_DIALOG_H: anon_166 = 56;
pub const anon_166_D_DIALOG_X: anon_166 = 110;
pub const anon_166_D_DIALOG_Y: anon_166 = 72;
pub const anon_166_D_DIALOG_CX: anon_166 = 160;
pub const anon_166_D_TXT8_H: anon_166 = 11;
pub const anon_166_D_MARGIN: anon_166 = 7;
pub const anon_166_D_EDIT_W: anon_166 = 86;
pub const anon_166_D_EDIT_H: anon_166 = 13;
pub const anon_166_D_EDIT_X: anon_166 = 117;
pub const anon_166_D_EDIT_Y: anon_166 = 92;
pub const anon_166_D_BUTTON_X: anon_166 = 117;
pub const anon_166_D_BUTTON_Y: anon_166 = 112;
pub const anon_166_D_BUTTON_W: anon_166 = 40;
pub const anon_166_D_BUTTON_H: anon_166 = 13;
pub const anon_166_D_CANCEL_X: anon_166 = 163;
pub const anon_166_D_CANCEL_Y: anon_166 = 112;
pub const anon_166_D_CANCEL_W: anon_166 = 40;
pub const anon_166_D_CANCEL_H: anon_166 = 13;
pub type anon_167 = u32;
pub const anon_167_BUTTON_OK: anon_167 = 100;
pub const anon_167_BUTTON_CANCEL: anon_167 = 101;
pub const anon_167_BUTTON_EDIT: anon_167 = 102;
impl MapEditClass {
    pub unsafe fn Update_Waypoint(this: *mut Self, mut waypt_idx: i32) {
        let mut cell: i32 = 0_i32;
        cell = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Waypoint
            [(waypt_idx) as usize];
        if ((cell) != (-1_i32)) {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Waypoint[(0) as usize])
                != (cell))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Waypoint
                    [(1) as usize])
                    != (cell))
            {
                (*(unsafe { MouseClass::operator_index(&raw mut (*this), cell) })).IsWaypoint = 0;
            }
            (unsafe { Flag_Cell_96(cell) });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Waypoint[(waypt_idx) as usize] =
            (*this).CurrentCell;
        (*(unsafe {
            let _cell: i32 = (*this).CurrentCell;
            MouseClass::operator_index(&raw mut (*this), _cell)
        }))
        .IsWaypoint = 1;
        (*this).Changed = 1_u32;
        (unsafe { Flag_Cell_96((*this).CurrentCell) });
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
        x = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_32))).MouseQX;
        y = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Keyboard_32))).MouseQY;
        cell = (unsafe { Click_Cell_Calc_84(x, y) });
        x = (((x) - ((*this).TacPixelX)) % (24));
        y = (((y) - ((*this).TacPixelY)) % (24));
        object = (unsafe { Cell_Object_85(cell, x, y) });
        if !(!(object).is_null()) {
            if ((unsafe {
                SelectedObjectsType::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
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
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
                )
            }) != 0))
                || (((unsafe {
                    SelectedObjectsType::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut CurrentObject_50,
                        )),
                    )
                }) != 0)
                    && ((object)
                        != (*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_50,
                                )),
                                0,
                            )
                        }))))
            {
                (unsafe { MouseClass::Unselect_All(this) });
                (unsafe { ObjectClass::Select(&raw mut (*object)) });
                (unsafe { Set_Default_Mouse_91(0) });
                (unsafe { Override_Mouse_Shape_92(0) });
                (unsafe { MapEditClass::Popup_Controls(this) });
            }
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_29)),
            )
        });
        (unsafe { Flag_To_Redraw_83(true) });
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
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_52)),
                (*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
                        0,
                    )
                })),
            )
        });
        if !(obj).is_null() {
            (unsafe { MouseClass::Unselect_All(this) });
            (unsafe { ObjectClass::Select(&raw mut (*obj)) });
        }
        (unsafe { Set_Default_Mouse_91(0) });
        (unsafe { Override_Mouse_Shape_92(0) });
        (unsafe { MapEditClass::Popup_Controls(this) });
        smap_w = (unsafe { Lepton_To_Cell_8((*this).TacLeptonWidth) });
        smap_h = (unsafe { Lepton_To_Cell_8((*this).TacLeptonHeight) });
        obj_cell = (unsafe {
            Coord_Cell_11(
                (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
                        0,
                    )
                })))
                .Coord,
            )
        });
        cell_x = (unsafe { Cell_X_5(obj_cell) });
        cell_y = (unsafe { Cell_Y_6(obj_cell) });
        tcell_x = (unsafe { Coord_XCell_9((*this).TacticalCoord) });
        tcell_y = (unsafe { Coord_YCell_10((*this).TacticalCoord) });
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_33)).postfix_inc();
        (unsafe {
            MouseClass::Set_Tactical_Position(
                this,
                (unsafe {
                    let _x: i16 = (unsafe { Cell_To_Lepton_7(tcell_x) });
                    let _y: i16 = (unsafe { Cell_To_Lepton_7(tcell_y) });
                    XY_Coord_1(_x, _y)
                }),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_33)).postfix_dec();
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_29)),
            )
        });
        (unsafe { Flag_To_Redraw_83(true) });
    }
}
impl MapEditClass {
    pub unsafe fn Popup_Controls(this: *mut Self) {
        let mut objtype: *const TechnoTypeClass = std::ptr::null();
        let mut owner: HousesType = (0 as libc::c_char);
        let mut mission_index: i32 = 0_i32;
        let mut strength: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        (unsafe { Remove_A_Button_95(&mut (*(*this).HouseList)) });
        (unsafe { Remove_A_Button_95(&mut (*(*this).MissionList)) });
        (unsafe { Remove_A_Button_95(&mut (*(*this).HealthGauge)) });
        (unsafe { Remove_A_Button_95(&mut (*(*this).HealthText)) });
        (unsafe { Remove_A_Button_95(&mut (*(*this).FacingDial)) });
        (unsafe { Remove_A_Button_95(&mut (*(*this).BaseGauge)) });
        (unsafe { Remove_A_Button_95(&mut (*(*this).BaseLabel)) });
        (unsafe { Remove_A_Button_95(&mut (*(*this).MapArea)) });
        (unsafe { Remove_A_Button_95(&mut (*(*this).Sellable)) });
        (unsafe { Remove_A_Button_95(&mut (*(*this).Rebuildable)) });
        if !((unsafe {
            SelectedObjectsType::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
            )
        }) != 0)
        {
            (unsafe { Add_A_Button_94(&mut (*(*this).BaseGauge)) });
            (unsafe { Add_A_Button_94(&mut (*(*this).BaseLabel)) });
            (unsafe { Add_A_Button_94(&mut (*(*this).MapArea)) });
            return;
        }
        if !(unsafe {
            ObjectClass::Is_Techno(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) {
            (unsafe { Add_A_Button_94(&mut (*(*this).BaseGauge)) });
            (unsafe { Add_A_Button_94(&mut (*(*this).BaseLabel)) });
            (unsafe { Add_A_Button_94(&mut (*(*this).MapArea)) });
            return;
        }
        objtype = ((unsafe {
            ObjectClass::Class_Of(
                &raw mut (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
                        0,
                    )
                }))),
            )
        }) as *const TechnoTypeClass);
        owner = (unsafe {
            ObjectClass::Owner(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
                        0,
                    )
                }))
                .cast_const()),
            )
        });
        mission_index = 0;
        i = 0;
        'loop_: while ((i as usize)
            < ((::std::mem::size_of::<[MissionType; 9]>() as usize)
                .wrapping_div((::std::mem::size_of::<MissionType>() as usize))))
        {
            'for_body: {
                if ((unsafe {
                    ObjectClass::Get_Mission(
                        &raw const (*(*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_50,
                                )),
                                0,
                            )
                        }))
                        .cast_const()),
                    )
                }) == ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapEditMissions_55))
                    [(i) as usize] as i32))
                {
                    mission_index = i;
                }
            }
            i.postfix_inc();
        }
        strength = ((unsafe {
            ObjectClass::Health_Ratio(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) * (256));
        'switch: {
            match { (unsafe { ObjectTypeClass::What_Am_I(&raw const (*objtype)) }) } {
                __v if __v == (anon_17_RTTI_VESSELTYPE as i32)
                    || __v == (anon_17_RTTI_UNITTYPE as i32)
                    || __v == (anon_17_RTTI_INFANTRYTYPE as i32)
                    || __v == (anon_17_RTTI_AIRCRAFTTYPE as i32) =>
                {
                    (unsafe {
                        ListClass::Set_Selected_Index(
                            &raw mut (*(*this).MissionList),
                            mission_index,
                        )
                    });
                    (unsafe { GaugeClass::Set_Value(&raw mut (*(*this).HealthGauge), strength) });
                    (unsafe {
                        sprintf_162(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut HealthBuf_54))
                                .as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([((*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_50,
                                    )),
                                    0,
                                )
                            })))
                            .Strength)
                                .into()]),
                        )
                    });
                    (unsafe {
                        Dial8Class::Set_Direction(
                            &raw mut (*(*this).FacingDial),
                            (unsafe {
                                FacingClass::to_i32(
                                    &raw const (*((*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_50,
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
                    (unsafe { Add_A_Button_94(&mut (*(*this).HealthGauge)) });
                    (unsafe { Add_A_Button_94(&mut (*(*this).HouseList)) });
                    (unsafe {
                        ListClass::Set_Selected_Index(&raw mut (*(*this).HouseList), (owner as i32))
                    });
                    (unsafe { Add_A_Button_94(&mut (*(*this).MissionList)) });
                    (unsafe { Add_A_Button_94(&mut (*(*this).HealthText)) });
                    (unsafe { Add_A_Button_94(&mut (*(*this).FacingDial)) });
                    break 'switch;
                }
                __v if __v == (anon_17_RTTI_BUILDINGTYPE as i32) => {
                    (unsafe { GaugeClass::Set_Value(&raw mut (*(*this).HealthGauge), strength) });
                    (unsafe {
                        sprintf_162(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut HealthBuf_54))
                                .as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([((*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_50,
                                    )),
                                    0,
                                )
                            })))
                            .Strength)
                                .into()]),
                        )
                    });
                    (unsafe { Add_A_Button_94(&mut (*(*this).HealthGauge)) });
                    (unsafe { Add_A_Button_94(&mut (*(*this).HouseList)) });
                    (unsafe {
                        ListClass::Set_Selected_Index(&raw mut (*(*this).HouseList), (owner as i32))
                    });
                    (unsafe { Add_A_Button_94(&mut (*(*this).HealthText)) });
                    (unsafe { Add_A_Button_94(&mut (*(*this).Sellable)) });
                    if (*((*(unsafe {
                        SelectedObjectsType::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_50,
                            )),
                            0,
                        )
                    })) as *mut BuildingClass))
                        .IsAllowedToSell
                    {
                        (unsafe { GadgetClass::Turn_On(&raw mut (*(*this).Sellable)) });
                    } else {
                        (unsafe { GadgetClass::Turn_Off(&raw mut (*(*this).Sellable)) });
                    }
                    (unsafe { Add_A_Button_94(&mut (*(*this).Rebuildable)) });
                    if (*((*(unsafe {
                        SelectedObjectsType::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_50,
                            )),
                            0,
                        )
                    })) as *mut BuildingClass))
                        .IsToRebuild
                    {
                        (unsafe { GadgetClass::Turn_On(&raw mut (*(*this).Rebuildable)) });
                    } else {
                        (unsafe { GadgetClass::Turn_Off(&raw mut (*(*this).Rebuildable)) });
                    }
                    if (*objtype).IsTurretEquipped {
                        (unsafe {
                            Dial8Class::Set_Direction(
                                &raw mut (*(*this).FacingDial),
                                (unsafe {
                                    FacingClass::to_i32(
                                        &raw const (*((*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut CurrentObject_50,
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
                        (unsafe { Add_A_Button_94(&mut (*(*this).FacingDial)) });
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        (unsafe { Add_A_Button_94(&mut (*(*this).BaseGauge)) });
        (unsafe { Add_A_Button_94(&mut (*(*this).BaseLabel)) });
        (unsafe { Add_A_Button_94(&mut (*(*this).MapArea)) });
    }
}
impl MapEditClass {
    pub unsafe fn Grab_Object(this: *mut Self) {
        let mut cell: i32 = 0_i32;
        if ((unsafe {
            SelectedObjectsType::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
            )
        }) != 0)
        {
            (*this).GrabbedObject = (*(unsafe {
                SelectedObjectsType::operator_index(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
                    0,
                )
            }));
            cell = (unsafe { Coord_Cell_11((*(*this).GrabbedObject).Coord) });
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
                Is_Spot_Free_89(
                    (unsafe {
                        Pixel_To_Coord_86(
                            (unsafe { Get_Mouse_X_87() }),
                            (unsafe { Get_Mouse_Y_88() }),
                        )
                    }),
                )
            }) {
                new_coord = (unsafe {
                    Closest_Free_Spot_90(
                        (unsafe {
                            Pixel_To_Coord_86(
                                (unsafe { Get_Mouse_X_87() }),
                                (unsafe { Get_Mouse_Y_88() }),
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
            new_coord = (unsafe { Cell_Coord_13((((*this).ZoneCell) + ((*this).GrabOffset))) });
            if ((unsafe {
                ObjectClass::What_Am_I(&raw const (*((*this).GrabbedObject).cast_const()))
            }) == (anon_17_RTTI_BUILDING as i32))
                || ((unsafe {
                    ObjectClass::What_Am_I(&raw const (*((*this).GrabbedObject).cast_const()))
                }) == (anon_17_RTTI_TERRAIN as i32))
            {
                new_coord = (unsafe { Coord_Whole_12(new_coord) });
            }
            if ((unsafe {
                ObjectClass::Can_Enter_Cell(
                    &raw mut (*(*this).GrabbedObject),
                    (unsafe { Coord_Cell_11(new_coord) }),
                )
            }) != (0))
            {
                new_coord = (Default::default() as i32);
            }
        }
        if !((new_coord as i64).is_null()) {
            if ((unsafe {
                ObjectClass::What_Am_I(&raw const (*((*this).GrabbedObject).cast_const()))
            }) == (anon_17_RTTI_BUILDING as i32))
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
                .Cell = (unsafe { Coord_Cell_11(new_coord) });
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
        (unsafe { Set_Default_Mouse_91(0) });
        (unsafe { Override_Mouse_Shape_92(0) });
        (unsafe { Flag_To_Redraw_83(true) });
        return (retval);
    }
}
impl MapEditClass {
    pub unsafe fn Change_House(this: *mut Self, mut newhouse: HousesType) -> bool {
        let mut tp: *mut TechnoClass = std::ptr::null_mut();
        if !((unsafe {
            SelectedObjectsType::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
            )
        }) != 0)
        {
            return (false);
        }
        if !(unsafe {
            ObjectClass::Is_Techno(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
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
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) == (anon_17_RTTI_BUILDING as i32))
            && (unsafe {
                BaseClass::Is_Node(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_24)),
                    ((*(unsafe {
                        SelectedObjectsType::operator_index(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_50,
                            )),
                            0,
                        )
                    })) as *mut BuildingClass),
                )
            })
        {
            return (false);
        }
        if (unsafe { HouseClass::As_Pointer((newhouse as i32)) }).is_null() {
            return (false);
        }
        tp = ((*(unsafe {
            SelectedObjectsType::operator_index(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
                0,
            )
        })) as *mut TechnoClass);
        (*tp).House = (unsafe { HouseClass::As_Pointer((newhouse as i32)) });
        (*tp).IsOwnedByPlayer = false;
        if (((*tp).House) == (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_18))) {
            (*tp).IsOwnedByPlayer = true;
        }
        return (true);
    }
}
impl WeaklyEqualityComparableWithUnsafe for BaseNodeClass {
    unsafe fn equal(this: *const Self, o: *const BaseNodeClass) -> bool {
        return (((((*this).Type) == ((*o).Type)) && (((*this).Cell) == ((*o).Cell)))
            && (((*this).Building) == ((*o).Building)));
    }
}
unsafe impl MouseClass for MapEditClass {
    unsafe fn One_Time(&mut self) {
        (unsafe { self.One_Time() });
        self.MapArea = {
            let __p: *mut ControlClass = Box::leak(Box::new(<ControlClass>::zero_init()));
            ControlClass::construct_1(
                __p,
                516,
                0,
                8,
                ((640) - (8)),
                ((400) - (8)),
                ((anon_26_LEFTPRESS as i32) | (anon_26_LEFTRELEASE as i32)),
                false,
            );
            __p
        };
        self.HouseList = {
            let __p: *mut ListClass = Box::leak(Box::new(<ListClass>::zero_init()));
            ListClass::construct(
                __p,
                509,
                10,
                100,
                60,
                90,
                (unsafe { operator_bitor_16(TextPrintType_TPF_EFNT, TextPrintType_TPF_NOSHADOW) }),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr()) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr()) }),
            );
            __p
        };
        {
            let house: HousesType = HousesType_HOUSE_FIRST;
            'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        ListClass::Add_Item(
                            &raw mut (*self.HouseList),
                            ((*(unsafe { HouseTypeClass::As_Reference(house) }))
                                .IniName
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    });
                }
                (unsafe {
                    let _h: *mut HousesType = &mut house;
                    operator_post_inc_15(_h, 0)
                });
            }
        }
        self.MissionList = {
            let __p: *mut ListClass = Box::leak(Box::new(<ListClass>::zero_init()));
            ListClass::construct(
                __p,
                512,
                70,
                150,
                80,
                40,
                (unsafe { operator_bitor_16(TextPrintType_TPF_EFNT, TextPrintType_TPF_NOSHADOW) }),
                (unsafe { MFCD::Retrieve(c"EBTN-UP.SHP".as_ptr()) }),
                (unsafe { MFCD::Retrieve(c"EBTN-DN.SHP".as_ptr()) }),
            );
            __p
        };
        {
            let i: i32 = 0;
            'loop_: while ((i as usize)
                < ((::std::mem::size_of::<[MissionType; 9]>() as usize)
                    .wrapping_div((::std::mem::size_of::<MissionType>() as usize))))
            {
                'for_body: {
                    (unsafe {
                        ListClass::Add_Item(
                            &raw mut (*self.MissionList),
                            (unsafe {
                                MissionClass::Mission_Name(
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut MapEditMissions_55,
                                    ))[(i) as usize],
                                )
                            }),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        self.HealthGauge = {
            let __p: *mut TriColorGaugeClass =
                Box::leak(Box::new(<TriColorGaugeClass>::zero_init()));
            TriColorGaugeClass::construct(__p, 513, 200, 170, 50, 10);
            __p
        };
        (unsafe { TriColorGaugeClass::Use_Thumb(&raw mut (*self.HealthGauge), true) });
        (unsafe { GaugeClass::Set_Maximum(&raw mut (*self.HealthGauge), 256) });
        (unsafe { TriColorGaugeClass::Set_Red_Limit(&raw mut (*self.HealthGauge), ((63) - (1))) });
        (unsafe {
            TriColorGaugeClass::Set_Yellow_Limit(&raw mut (*self.HealthGauge), ((127) - (1)))
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut HealthBuf_54))[(0) as usize] =
            (0 as libc::c_char);
        self.HealthText = {
            let __p: *mut TextLabelClass = Box::leak(Box::new(<TextLabelClass>::zero_init()));
            TextLabelClass::construct_1(
                __p,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut HealthBuf_54)).as_mut_ptr(),
                ((200) + ((50) / (2))),
                (((170) + (10)) + (1)),
                (unsafe { GadgetClass::Get_Color_Scheme() }),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        operator_bitor_16(
                            (TextPrintType_TPF_CENTER_T as TextPrintType),
                            (TextPrintType_TPF_FULLSHADOW_T as TextPrintType),
                        )
                    });
                    operator_bitor_16(_a, TextPrintType_TPF_EFNT)
                }),
            );
            __p
        };
        self.Sellable = {
            let __p: *mut TextButtonClass = Box::leak(Box::new(<TextButtonClass>::zero_init()));
            TextButtonClass::construct_3(
                __p,
                510,
                914,
                ((((TextPrintType_TPF_CENTER_T as i32) | (9)) | (16)) as TextPrintType),
                ((320) - (65)),
                ((200) - (25)),
                60,
            );
            __p
        };
        self.Rebuildable = {
            let __p: *mut TextButtonClass = Box::leak(Box::new(<TextButtonClass>::zero_init()));
            TextButtonClass::construct_3(
                __p,
                511,
                915,
                ((((TextPrintType_TPF_CENTER_T as i32) | (9)) | (16)) as TextPrintType),
                ((320) - (65)),
                ((200) - (15)),
                60,
            );
            __p
        };
        self.FacingDial = {
            let __p: *mut Dial8Class = Box::leak(Box::new(<Dial8Class>::zero_init()));
            Dial8Class::construct_1(__p, 514, 160, 160, 30, 30, (0 as i32));
            __p
        };
        self.BaseGauge = {
            let __p: *mut GaugeClass = Box::leak(Box::new(<GaugeClass>::zero_init()));
            GaugeClass::construct_1(__p, 515, 250, 0, 50, 8);
            __p
        };
        self.BaseLabel = {
            let __p: *mut TextLabelClass = Box::leak(Box::new(<TextLabelClass>::zero_init()));
            TextLabelClass::construct_2(
                __p,
                c"Base:".as_ptr(),
                ((250) - (3)),
                0,
                (unsafe { GadgetClass::Get_Color_Scheme() }),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        operator_bitor_16(
                            (TextPrintType_TPF_RIGHT_T as TextPrintType),
                            TextPrintType_TPF_NOSHADOW,
                        )
                    });
                    operator_bitor_16(_a, TextPrintType_TPF_EFNT)
                }),
            );
            __p
        };
        (unsafe { GaugeClass::Set_Maximum(&raw mut (*self.BaseGauge), 100) });
        (unsafe {
            GaugeClass::Set_Value(
                &raw mut (*self.BaseGauge),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Percent,
            )
        });
    }
    unsafe fn Init_IO(&mut self) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_41)) {
            (unsafe { self.Init_IO() });
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_51)) = std::ptr::null_mut();
            (unsafe { Add_A_Button_94(&mut (*self.BaseGauge)) });
            (unsafe { Add_A_Button_94(&mut (*self.BaseLabel)) });
            (unsafe { Add_A_Button_94(&mut (*self.MapArea)) });
        }
    }
    unsafe fn AI(&mut self, input: *mut i32, x: i32, y: i32) {
        let rc: i32 = 0_i32;
        let mission: MissionType = (0 as libc::c_char);
        let strength: i32 = 0_i32;
        let cell: i32 = 0_i32;
        let i: i32 = 0_i32;
        let found: i32 = 0_i32;
        let waypt_idx: i32 = 0_i32;
        let node: *mut BaseNodeClass = std::ptr::null_mut();
        let house: HousesType = (0 as libc::c_char);
        let wayname: [libc::c_char; 4] = [(0 as libc::c_char); 4];
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Flag_43)) {
            if (((*input) == (264))
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_40)).Type) == (0)))
                || ((*input) == ((264) | (65536)))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_33)) = 0;
                if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_41))
                    && (self.Changed != 0)
                {
                    rc = (unsafe {
                        WWMessageBox::Process_2(
                            &mut <WWMessageBox>::default(),
                            c"Save Changes?".as_ptr(),
                            910,
                            911,
                        )
                    });
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_29)),
                        )
                    });
                    (unsafe { Flag_To_Redraw_83(true) });
                    (unsafe { MouseClass::Render((self as *mut MapEditClass)) });
                    if ((rc) == (0)) {
                        if ((unsafe { MapEditClass::Save_Scenario((self as *mut MapEditClass)) })
                            != (0))
                        {
                            (*input) = 0;
                        } else {
                            self.Changed = 0_u32;
                            (unsafe {
                                Go_Editor_102(
                                    !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_41)),
                                )
                            });
                        }
                    } else {
                        (unsafe {
                            Go_Editor_102(
                                !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_41)),
                            )
                        });
                    }
                } else {
                    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_41)) {
                        self.Changed = 0_u32;
                    }
                    (unsafe {
                        GaugeClass::Set_Value(
                            &raw mut (*self.BaseGauge),
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Percent,
                        )
                    });
                    (unsafe {
                        Go_Editor_102(
                            !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_41)),
                        )
                    });
                }
            }
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_41)) {
            (unsafe { self.AI(input, x, y) });
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_45)).postfix_inc();
        if ((((unsafe { Get_Mouse_X_87() }) > (self.TacPixelX))
            && ((unsafe { Get_Mouse_X_87() })
                < ((self.TacPixelX) + (unsafe { Lepton_To_Pixel_0(self.TacLeptonWidth) }))))
            && ((unsafe { Get_Mouse_Y_88() }) > (self.TacPixelY)))
            && ((unsafe { Get_Mouse_Y_88() })
                < ((self.TacPixelY) + (unsafe { Lepton_To_Pixel_0(self.TacLeptonHeight) })))
        {
            if !(self.CurTrigger).is_null() {
                (unsafe { Override_Mouse_Shape_92(1) });
            } else {
                (unsafe { Override_Mouse_Shape_92(0) });
            }
        }
        if ((((unsafe { Get_Mouse_X_87() }) >= (self.TacPixelX))
            && ((unsafe { Get_Mouse_X_87() })
                <= ((self.TacPixelX) + (unsafe { Lepton_To_Pixel_0(self.TacLeptonWidth) }))))
            && ((unsafe { Get_Mouse_Y_88() }) >= (self.TacPixelY)))
            && ((unsafe { Get_Mouse_Y_88() })
                <= ((self.TacPixelY) + (unsafe { Lepton_To_Pixel_0(self.TacLeptonHeight) })))
        {
            cell = (unsafe {
                Click_Cell_Calc_84((unsafe { Get_Mouse_X_87() }), (unsafe { Get_Mouse_Y_88() }))
            });
            if ((cell) != (-1_i32)) {
                (unsafe { MouseClass::Set_Cursor_Pos_5((self as *mut MapEditClass), cell) });
                if !(self.PendingObject).is_null() {
                    (unsafe { Flag_To_Redraw_83(true) });
                }
            }
        }
        rc = ((unsafe { MapEditClass::Mouse_Moved((self as *mut MapEditClass)) }) as i32);
        if (self.LMouseDown != 0) && (rc != 0) {
            if !(self.PendingObject).is_null() {
                (unsafe { Flag_To_Redraw_83(true) });
                if ((unsafe { MapEditClass::Place_Object((self as *mut MapEditClass)) }) == (0)) {
                    self.Changed = 1_u32;
                    (unsafe { MapEditClass::Start_Placement((self as *mut MapEditClass)) });
                }
            } else {
                if !(self.GrabbedObject).is_null() {
                    (unsafe { ObjectClass::Mark(&raw mut (*self.GrabbedObject), 3) });
                    if ((unsafe { MapEditClass::Move_Grabbed_Object((self as *mut MapEditClass)) })
                        == (0))
                    {
                        self.Changed = 1_u32;
                    }
                }
            }
        }
        'switch: {
            match { (*input) } {
                __v if __v == 8193 => {
                    if !(self.PendingObject).is_null() {
                        if (self.BaseBuilding != 0) {
                            (unsafe {
                                MapEditClass::Cancel_Base_Building((self as *mut MapEditClass))
                            });
                        } else {
                            (unsafe {
                                MapEditClass::Cancel_Placement((self as *mut MapEditClass))
                            });
                        }
                    }
                    if !(self.CurTrigger).is_null() {
                        (unsafe {
                            MapEditClass::Stop_Trigger_Placement((self as *mut MapEditClass))
                        });
                    }
                    if ((unsafe {
                        SelectedObjectsType::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_50,
                            )),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            ObjectClass::Unselect(
                                &raw mut (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_50,
                                        )),
                                        0,
                                    )
                                }))),
                            )
                        });
                        (unsafe { MapEditClass::Popup_Controls((self as *mut MapEditClass)) });
                    }
                    (unsafe { MapEditClass::Main_Menu((self as *mut MapEditClass)) });
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 267 => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Passable_42)) =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Passable_42))
                            as i32)
                            == (false as i32));
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_29)),
                        )
                    });
                    (unsafe { Flag_To_Redraw_83(true) });
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 266 => {
                    if !(!(self.PendingObject).is_null()) {
                        if ((unsafe {
                            SelectedObjectsType::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_50,
                                )),
                            )
                        }) != 0)
                        {
                            (unsafe {
                                ObjectClass::Unselect(
                                    &raw mut (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_50,
                                            )),
                                            0,
                                        )
                                    }))),
                                )
                            });
                            (unsafe { MapEditClass::Popup_Controls((self as *mut MapEditClass)) });
                        }
                        (unsafe { MapEditClass::Start_Placement((self as *mut MapEditClass)) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 258 => {
                    if !(self.PendingObject).is_null() {
                        if (self.BaseBuilding != 0) {
                            (unsafe {
                                MapEditClass::Cancel_Base_Building((self as *mut MapEditClass))
                            });
                        } else {
                            (unsafe {
                                MapEditClass::Cancel_Placement((self as *mut MapEditClass))
                            });
                        }
                        (*input) = 0;
                        break 'switch;
                    } else {
                        if !(self.CurTrigger).is_null() {
                            (unsafe {
                                MapEditClass::Stop_Trigger_Placement((self as *mut MapEditClass))
                            });
                            (*input) = 0;
                            break 'switch;
                        } else {
                            rc = (unsafe {
                                WWMessageBox::Process_2(
                                    &mut <WWMessageBox>::default(),
                                    c"Exit Scenario Editor?".as_ptr(),
                                    910,
                                    911,
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HidPage_29,
                                    )),
                                )
                            });
                            (unsafe { Flag_To_Redraw_83(true) });
                            (unsafe { MouseClass::Render((self as *mut MapEditClass)) });
                            if ((rc) == (1)) {
                                (*input) = 0;
                                break 'switch;
                            }
                            if (self.Changed != 0) {
                                rc = (unsafe {
                                    WWMessageBox::Process_2(
                                        &mut <WWMessageBox>::default(),
                                        c"Save Changes?".as_ptr(),
                                        910,
                                        911,
                                    )
                                });
                                (unsafe {
                                    GraphicBufferClass::Clear(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut HidPage_29,
                                        )),
                                    )
                                });
                                (unsafe { Flag_To_Redraw_83(true) });
                                (unsafe { MouseClass::Render((self as *mut MapEditClass)) });
                                if ((rc) == (0)) {
                                    if ((unsafe {
                                        MapEditClass::Save_Scenario((self as *mut MapEditClass))
                                    }) != (0))
                                    {
                                        (*input) = 0;
                                        break 'switch;
                                    } else {
                                        self.Changed = 0_u32;
                                    }
                                }
                            }
                        }
                    }
                    (unsafe { Emergency_Exit_103(0) });
                    break 'switch;
                }
                __v if __v == 259 => {
                    if !(self.PendingObject).is_null() {
                        (unsafe { MapEditClass::Place_Prev((self as *mut MapEditClass)) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 260 => {
                    if !(self.PendingObject).is_null() {
                        (unsafe { MapEditClass::Place_Next((self as *mut MapEditClass)) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 261 => {
                    if !(self.PendingObject).is_null() {
                        (unsafe { MapEditClass::Place_Prev_Category((self as *mut MapEditClass)) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 262 => {
                    if !(self.PendingObject).is_null() {
                        (unsafe { MapEditClass::Place_Next_Category((self as *mut MapEditClass)) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 263 => {
                    if !(self.PendingObject).is_null() {
                        (unsafe { MapEditClass::Place_Home((self as *mut MapEditClass)) });
                    } else {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_33))
                            .postfix_inc();
                        (unsafe {
                            MouseClass::Set_Tactical_Position(
                                (self as *mut MapEditClass),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Waypoint
                                    [(0) as usize],
                            )
                        });
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_33))
                            .postfix_dec();
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HidPage_29,
                                )),
                            )
                        });
                        (unsafe { Flag_To_Redraw_83(true) });
                        (unsafe { MouseClass::Render((self as *mut MapEditClass)) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((263) | (32768)) => {
                    if ((self.CurrentCell) != (0)) {
                        cell = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Waypoint
                            [(0) as usize];
                        if ((cell) != (-1_i32)) {
                            found = 0;
                            i = 0;
                            'loop_: while ((i) < (10)) {
                                'for_body: {
                                    if ((i) != (0))
                                        && (((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Scen_25,
                                        ))
                                        .Waypoint[(i) as usize])
                                            == (cell))
                                    {
                                        found = 1;
                                    }
                                }
                                i.postfix_inc();
                            }
                            if ((found) == (0)) {
                                (*(unsafe {
                                    MouseClass::operator_index(
                                        &raw mut (*(self as *mut MapEditClass)),
                                        cell,
                                    )
                                }))
                                .IsWaypoint = 0;
                                (unsafe { Flag_Cell_96(cell) });
                            }
                        }
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Waypoint
                            [(0) as usize] = self.CurrentCell;
                        (*(unsafe {
                            let _cell: i32 = self.CurrentCell;
                            MouseClass::operator_index(
                                &raw mut (*(self as *mut MapEditClass)),
                                _cell,
                            )
                        }))
                        .IsWaypoint = 1;
                        (unsafe { Flag_Cell_96(self.CurrentCell) });
                        self.Changed = 1_u32;
                        (*input) = 0;
                    }
                    break 'switch;
                }
                __v if __v == ((82) | (32768)) => {
                    if ((self.CurrentCell) == (0))
                        || ((self.CurrentCell)
                            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Waypoint
                                [(0) as usize]))
                    {
                        break 'switch;
                    }
                    cell = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Waypoint
                        [(1) as usize];
                    if ((cell) != (-1_i32)) {
                        found = 0;
                        i = 0;
                        'loop_: while ((i) < (10)) {
                            'for_body: {
                                if ((i) != (1))
                                    && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25))
                                        .Waypoint[(i) as usize])
                                        == (cell))
                                {
                                    found = 1;
                                }
                            }
                            i.postfix_inc();
                        }
                        if ((found) == (0)) {
                            (*(unsafe {
                                MouseClass::operator_index(
                                    &raw mut (*(self as *mut MapEditClass)),
                                    cell,
                                )
                            }))
                            .IsWaypoint = 0;
                            (unsafe { Flag_Cell_96(cell) });
                        }
                    }
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Waypoint
                        [(1) as usize] = self.CurrentCell;
                    (*(unsafe {
                        let _cell: i32 = self.CurrentCell;
                        MouseClass::operator_index(&raw mut (*(self as *mut MapEditClass)), _cell)
                    }))
                    .IsWaypoint = 1;
                    (unsafe { Flag_Cell_96(self.CurrentCell) });
                    self.Changed = 1_u32;
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((65) | (16384))
                    || __v == ((66) | (16384))
                    || __v == ((67) | (16384))
                    || __v == ((68) | (16384))
                    || __v == ((69) | (16384))
                    || __v == ((70) | (16384))
                    || __v == ((71) | (16384))
                    || __v == ((72) | (16384))
                    || __v == ((73) | (16384))
                    || __v == ((74) | (16384))
                    || __v == ((75) | (16384))
                    || __v == ((76) | (16384))
                    || __v == ((77) | (16384))
                    || __v == ((78) | (16384))
                    || __v == ((79) | (16384))
                    || __v == ((80) | (16384))
                    || __v == ((81) | (16384))
                    || __v == ((82) | (16384))
                    || __v == ((83) | (16384))
                    || __v == ((84) | (16384))
                    || __v == ((85) | (16384))
                    || __v == ((86) | (16384))
                    || __v == ((87) | (16384))
                    || __v == ((88) | (16384))
                    || __v == ((89) | (16384))
                    || __v == ((90) | (16384)) =>
                {
                    if ((self.CurrentCell) != (0)) {
                        waypt_idx = (((*input) & (!16384)) - (65));
                        (unsafe {
                            MapEditClass::Update_Waypoint((self as *mut MapEditClass), waypt_idx)
                        });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 46 || __v == ((46) | (16384)) => {
                    if ((self.CurrentCell) != (0))
                        && (unsafe {
                            MapEditClass::Get_Waypoint_Name(
                                (self as *mut MapEditClass),
                                wayname.as_mut_ptr(),
                            )
                        })
                    {
                        let waynm: i32 = 0;
                        if (libc::strlen((wayname.as_mut_ptr()).cast_const()) != 0) {
                            wayname[(0) as usize] = (({
                                let mut __tmp_0 = { (wayname[(0) as usize] as i32) };
                                if (0..=255).contains(&__tmp_0) {
                                    (__tmp_0 as u8).to_ascii_uppercase() as i32
                                } else {
                                    __tmp_0
                                }
                            })
                                as libc::c_char);
                            wayname[(1) as usize] = (({
                                let mut __tmp_1 = { (wayname[(1) as usize] as i32) };
                                if (0..=255).contains(&__tmp_1) {
                                    (__tmp_1 as u8).to_ascii_uppercase() as i32
                                } else {
                                    __tmp_1
                                }
                            })
                                as libc::c_char);
                            if ((wayname[(0) as usize] as i32) >= (('A' as libc::c_char) as i32))
                                && ((wayname[(0) as usize] as i32)
                                    <= (('Z' as libc::c_char) as i32))
                            {
                                waynm = ((wayname[(0) as usize] as i32)
                                    - (('A' as libc::c_char) as i32));
                                if ((wayname[(1) as usize] as i32)
                                    >= (('A' as libc::c_char) as i32))
                                    && ((wayname[(1) as usize] as i32)
                                        <= (('Z' as libc::c_char) as i32))
                                {
                                    waynm = ((((waynm) + (1)) * (26))
                                        + ((wayname[(1) as usize] as i32)
                                            - (('A' as libc::c_char) as i32)));
                                }
                                if ((waynm) < (0)) {
                                    (unsafe {
                                        MapEditClass::Update_Waypoint(
                                            (self as *mut MapEditClass),
                                            waynm,
                                        )
                                    });
                                }
                            }
                        }
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((32) | (16384)) => {
                    if ((self.CurrentCell) != (0)) {
                        i = 0;
                        'loop_: while ((i) < (0)) {
                            'for_body: {
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25))
                                    .Waypoint[(i) as usize])
                                    == (self.CurrentCell))
                                {
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25))
                                        .Waypoint[(i) as usize] = -1_i32;
                                }
                            }
                            i.postfix_inc();
                        }
                        i = 0;
                        'loop_: while ((i) < (8)) {
                            'for_body: {
                                house = (((HousesType_HOUSE_MULTI1 as i32) + (i)) as HousesType);
                                if (!(unsafe { HouseClass::As_Pointer((house as i32)) }).is_null())
                                    && ((self.CurrentCell)
                                        == ((*(unsafe { HouseClass::As_Pointer((house as i32)) }))
                                            .FlagHome))
                                {
                                    (unsafe {
                                        HouseClass::Flag_Remove(
                                            &raw mut (*(unsafe {
                                                HouseClass::As_Pointer((house as i32))
                                            })),
                                            (unsafe { As_Target_97(self.CurrentCell) }),
                                            true,
                                        )
                                    });
                                }
                            }
                            i.postfix_inc();
                        }
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Waypoint
                            [(0) as usize])
                            != (self.CurrentCell))
                            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25))
                                .Waypoint[(1) as usize])
                                != (self.CurrentCell))
                        {
                            (*(unsafe {
                                let _cell: i32 = self.CurrentCell;
                                MouseClass::operator_index(
                                    &raw mut (*(self as *mut MapEditClass)),
                                    _cell,
                                )
                            }))
                            .IsWaypoint = 0;
                        }
                        self.Changed = 1_u32;
                        (unsafe { Flag_Cell_96(self.CurrentCell) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 72 || __v == ((72) | (32768)) => {
                    if !(self.PendingObject).is_null() {
                        (unsafe { MapEditClass::Toggle_House((self as *mut MapEditClass)) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((516) | (4096)) => {
                    if (unsafe {
                        KeyboardClass::Down(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Keyboard_32,
                            ))),
                            8192,
                        )
                    }) {
                        self.LMouseDown = 1_u32;
                        if !(self.PendingObject).is_null() {
                            if ((unsafe {
                                MapEditClass::Place_Object((self as *mut MapEditClass))
                            }) == (0))
                            {
                                self.Changed = 1_u32;
                                (unsafe {
                                    MapEditClass::Start_Placement((self as *mut MapEditClass))
                                });
                            }
                        } else {
                            if !(self.CurTrigger).is_null() {
                                (unsafe {
                                    MapEditClass::Place_Trigger((self as *mut MapEditClass))
                                });
                                self.Changed = 1_u32;
                            } else {
                                if ((unsafe {
                                    SelectedObjectsType::Count(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_50,
                                        )),
                                    )
                                }) != 0)
                                    && (((unsafe {
                                        TickCountClass::to_u32(
                                            &raw const (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut TickCount_44,
                                            )),
                                        )
                                    })
                                    .wrapping_sub(self.LastClickTime))
                                        < (15_u32))
                                {
                                } else {
                                    if ((unsafe {
                                        MapEditClass::Select_Object((self as *mut MapEditClass))
                                    }) == (0))
                                    {
                                        self.CurrentCell = 0;
                                        (unsafe {
                                            MapEditClass::Grab_Object((self as *mut MapEditClass))
                                        });
                                    } else {
                                        self.CurrentCell = (unsafe {
                                            let _x: i32 = (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Keyboard_32,
                                            )))
                                            .MouseQX;
                                            let _y: i32 = (*(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Keyboard_32,
                                            )))
                                            .MouseQY;
                                            Click_Cell_Calc_84(_x, _y)
                                        });
                                        (unsafe {
                                            GraphicBufferClass::Clear(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut HidPage_29,
                                                )),
                                            )
                                        });
                                        (unsafe { Flag_To_Redraw_83(true) });
                                        (unsafe {
                                            MouseClass::Render((self as *mut MapEditClass))
                                        });
                                    }
                                }
                            }
                        }
                        self.LastClickTime = (unsafe {
                            TickCountClass::operator_call(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TickCount_44,
                                )),
                            )
                        });
                        (*input) = 0;
                    } else {
                        self.LMouseDown = 0_u32;
                        self.GrabbedObject = std::ptr::null_mut();
                        (*input) = 0;
                    }
                    break 'switch;
                }
                __v if __v == (((272) | (16384)) | (32768))
                    || __v == (((273) | (16384)) | (32768))
                    || __v == (((259) | (16384)) | (32768))
                    || __v == (((260) | (16384)) | (32768)) =>
                {
                    if ((unsafe {
                        SelectedObjectsType::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_50,
                            )),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            ObjectClass::Move(
                                &raw mut (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_50,
                                        )),
                                        0,
                                    )
                                }))),
                                (unsafe { KN_To_Facing_106((*input)) }),
                            )
                        });
                        self.Changed = 1_u32;
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 265 => {
                    if ((unsafe {
                        SelectedObjectsType::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut CurrentObject_50,
                            )),
                        )
                    }) != 0)
                    {
                        if (unsafe {
                            TriggerRef::Is_Valid(
                                &raw const (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_50,
                                        )),
                                        0,
                                    )
                                })))
                                .Trigger,
                            )
                        }) {
                            (unsafe {
                                TriggerRef::operator_assign_3(
                                    &raw mut (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_50,
                                            )),
                                            0,
                                        )
                                    })))
                                    .Trigger,
                                    std::ptr::null_mut(),
                                )
                            });
                        } else {
                            if ((unsafe {
                                ObjectClass::What_Am_I(
                                    &raw const (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_50,
                                            )),
                                            0,
                                        )
                                    }))
                                    .cast_const()),
                                )
                            }) == (anon_17_RTTI_BUILDING as i32))
                                && (unsafe {
                                    BaseClass::Is_Node(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Base_24,
                                        )),
                                        ((*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut CurrentObject_50,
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
                                                    &mut *&raw mut CurrentObject_50,
                                                )),
                                                0,
                                            )
                                        }))
                                            as *mut BuildingClass),
                                    )
                                });
                                (unsafe {
                                    DynamicVectorClass_BaseNodeClass_::Delete(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Base_24,
                                        ))
                                        .Nodes,
                                        &(*node),
                                    )
                                });
                            }
                            {
                                let __p = (*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_50,
                                        )),
                                        0,
                                    )
                                }));
                                if !__p.is_null() {
                                    DestructibleUnsafe::destroy(__p);
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                            (unsafe { MapEditClass::Popup_Controls((self as *mut MapEditClass)) });
                        }
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HidPage_29,
                                )),
                            )
                        });
                        (unsafe { Flag_To_Redraw_83(true) });
                        self.Changed = 1_u32;
                    } else {
                        if (self.CurrentCell != 0) {
                            if (unsafe {
                                TriggerRef::Is_Valid(
                                    &raw const (*(unsafe {
                                        let _cell: i32 = self.CurrentCell;
                                        MouseClass::operator_index(
                                            &raw mut (*(self as *mut MapEditClass)),
                                            _cell,
                                        )
                                    }))
                                    .Trigger,
                                )
                            }) {
                                (unsafe {
                                    TriggerRef::operator_assign_3(
                                        &raw mut (*(unsafe {
                                            let _cell: i32 = self.CurrentCell;
                                            MouseClass::operator_index(
                                                &raw mut (*(self as *mut MapEditClass)),
                                                _cell,
                                            )
                                        }))
                                        .Trigger,
                                        std::ptr::null_mut(),
                                    )
                                });
                                (unsafe {
                                    GraphicBufferClass::Clear(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut HidPage_29,
                                        )),
                                    )
                                });
                                (unsafe { Flag_To_Redraw_83(true) });
                                self.Changed = 1_u32;
                            }
                        }
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 274 => {
                    (unsafe { MapEditClass::Select_Next((self as *mut MapEditClass)) });
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((509) | (4096)) => {
                    house = ((unsafe {
                        ListClass::Current_Index(
                            &raw mut (*((unsafe {
                                GadgetClass::Extract_Gadget(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buttons_51,
                                    ))),
                                    509,
                                )
                            }) as *mut ListClass)),
                        )
                    }) as HousesType);
                    if (((unsafe {
                        ObjectClass::Owner(
                            &raw const (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_50,
                                    )),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) as i32)
                        != (house as i32))
                    {
                        if (unsafe {
                            MapEditClass::Change_House((self as *mut MapEditClass), house)
                        }) {
                            self.Changed = 1_u32;
                        }
                    }
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_29)),
                        )
                    });
                    (unsafe {
                        GadgetClass::Flag_List_To_Redraw(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Buttons_51,
                            ))),
                        )
                    });
                    (unsafe { Flag_To_Redraw_83(true) });
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((510) | (4096)) => {
                    if ((unsafe {
                        ObjectClass::What_Am_I(
                            &raw const (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_50,
                                    )),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) == (anon_17_RTTI_BUILDING as i32))
                    {
                        let building: *mut BuildingClass = ((*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_50,
                                )),
                                0,
                            )
                        }))
                            as *mut BuildingClass);
                        if (((*(*building).Class).Level) != (-1_i32)) {
                            (*building).IsAllowedToSell =
                                (((*building).IsAllowedToSell as i32) == (false as i32));
                            (unsafe { ObjectClass::Mark(&raw mut (*building), 3) });
                        }
                        if (*building).IsAllowedToSell {
                            (unsafe { GadgetClass::Turn_On(&raw mut (*self.Sellable)) });
                        } else {
                            (unsafe { GadgetClass::Turn_Off(&raw mut (*self.Sellable)) });
                        }
                    }
                    break 'switch;
                }
                __v if __v == ((511) | (4096)) => {
                    if ((unsafe {
                        ObjectClass::What_Am_I(
                            &raw const (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_50,
                                    )),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) == (anon_17_RTTI_BUILDING as i32))
                    {
                        let building: *mut BuildingClass = ((*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut CurrentObject_50,
                                )),
                                0,
                            )
                        }))
                            as *mut BuildingClass);
                        if (((*(*building).Class).Level) != (-1_i32)) {
                            (*building).IsToRebuild =
                                (((*building).IsToRebuild as i32) == (false as i32));
                            (unsafe { ObjectClass::Mark(&raw mut (*building), 3) });
                        }
                        if (*building).IsToRebuild {
                            (unsafe { GadgetClass::Turn_On(&raw mut (*self.Rebuildable)) });
                        } else {
                            (unsafe { GadgetClass::Turn_Off(&raw mut (*self.Rebuildable)) });
                        }
                    }
                    break 'switch;
                }
                __v if __v == ((512) | (4096)) => {
                    if (unsafe {
                        ObjectClass::Is_Techno(
                            &raw const (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_50,
                                    )),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) {
                        mission = (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut MapEditMissions_55,
                        ))[(unsafe {
                            ListClass::Current_Index(&raw mut (*self.MissionList))
                        }) as usize];
                        if ((unsafe {
                            ObjectClass::Get_Mission(
                                &raw const (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_50,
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
                                                &mut *&raw mut CurrentObject_50,
                                            )),
                                            0,
                                        )
                                    }))
                                        as *mut TechnoClass)),
                                    (mission as i32),
                                )
                            });
                            self.Changed = 1_u32;
                            (unsafe {
                                GadgetClass::Flag_List_To_Redraw(
                                    &raw mut (*(*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buttons_51,
                                    ))),
                                )
                            });
                            (unsafe { Flag_To_Redraw_83(true) });
                        }
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((513) | (4096)) => {
                    if (unsafe {
                        ObjectClass::Is_Techno(
                            &raw const (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_50,
                                    )),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) {
                        strength = (unsafe {
                            fixed::to_i32(
                                &(unsafe {
                                    let _a: i32 = (*(unsafe {
                                        ObjectClass::Class_Of(
                                            &raw mut (*(*(unsafe {
                                                SelectedObjectsType::operator_index(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut CurrentObject_50,
                                                    )),
                                                    0,
                                                )
                                            }))),
                                        )
                                    }))
                                    .MaxStrength;
                                    let mut _b: fixed = <fixed>::zero_init();
                                    fixed::construct_1(
                                        &raw mut _b,
                                        (unsafe {
                                            GaugeClass::Get_Value(&raw const (*self.HealthGauge))
                                        }),
                                        256,
                                    );
                                    operator_mul_21(_a, &mut _b)
                                }),
                            )
                        });
                        if ((strength) <= (0)) {
                            strength = 1;
                        }
                        if ((strength)
                            != ((*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_50,
                                    )),
                                    0,
                                )
                            })))
                            .Strength))
                        {
                            (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_50,
                                    )),
                                    0,
                                )
                            })))
                            .Strength = strength;
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HidPage_29,
                                    )),
                                )
                            });
                            (unsafe { Flag_To_Redraw_83(true) });
                            self.Changed = 1_u32;
                        }
                        (unsafe {
                            sprintf_162(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut HealthBuf_54))
                                    .as_mut_ptr(),
                                c"%d".as_ptr(),
                                Box::new([(strength).into()]),
                            )
                        });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((514) | (4096)) => {
                    if (unsafe {
                        ObjectClass::Is_Techno(
                            &raw const (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut CurrentObject_50,
                                    )),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) {
                        if ((unsafe {
                            Dial8Class::Get_Direction(&raw const (*(self.FacingDial).cast_const()))
                        }) != (unsafe {
                            FacingClass::Get(
                                &raw const (*((*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_50,
                                        )),
                                        0,
                                    )
                                }))
                                    as *mut TechnoClass))
                                    .PrimaryFacing,
                            )
                        })) {
                            (unsafe {
                                FacingClass::Set(
                                    &raw mut (*((*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_50,
                                            )),
                                            0,
                                        )
                                    }))
                                        as *mut TechnoClass))
                                        .PrimaryFacing,
                                    (unsafe {
                                        Dial8Class::Get_Direction(
                                            &raw const (*(self.FacingDial).cast_const()),
                                        )
                                    }),
                                )
                            });
                            if ((unsafe {
                                ObjectClass::What_Am_I(
                                    &raw const (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_50,
                                            )),
                                            0,
                                        )
                                    }))
                                    .cast_const()),
                                )
                            }) == (anon_17_RTTI_UNIT as i32))
                            {
                                (unsafe {
                                    FacingClass::Set(
                                        &raw mut (*((*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut CurrentObject_50,
                                                )),
                                                0,
                                            )
                                        }))
                                            as *mut UnitClass))
                                            .SecondaryFacing,
                                        (unsafe {
                                            Dial8Class::Get_Direction(
                                                &raw const (*(self.FacingDial).cast_const()),
                                            )
                                        }),
                                    )
                                });
                            }
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut HidPage_29,
                                    )),
                                )
                            });
                            (unsafe { Flag_To_Redraw_83(true) });
                            self.Changed = 1_u32;
                        }
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((515) | (4096)) => {
                    if ((unsafe {
                        GaugeClass::Get_Value(&raw const (*(self.BaseGauge).cast_const()))
                    }) != ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Percent))
                    {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Percent = (unsafe {
                            GaugeClass::Get_Value(&raw const (*(self.BaseGauge).cast_const()))
                        });
                        (unsafe {
                            MapEditClass::Build_Base_To(
                                (self as *mut MapEditClass),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Percent,
                            )
                        });
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HidPage_29,
                                )),
                            )
                        });
                        (unsafe { Flag_To_Redraw_83(true) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        (unsafe { self.AI(input, x, y) });
    }
    unsafe fn Draw_It(&mut self, forced: bool) {
        let label: *const libc::c_char = std::ptr::null();
        let buf: [libc::c_char; 40] = [(0 as libc::c_char); 40];
        let tptr: *const libc::c_char = std::ptr::null();
        (unsafe { self.Draw_It(forced) });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_41)) {
            return;
        }
        (unsafe {
            Fancy_Text_Print_107(
                c"Tiberium=%ld   ".as_ptr(),
                0,
                0,
                (unsafe { GadgetClass::Get_Color_Scheme() }),
                0,
                (unsafe { operator_bitor_16(TextPrintType_TPF_EFNT, TextPrintType_TPF_NOSHADOW) }),
                self.TotalValue,
            )
        });
        if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_51)).is_null()) {
            return;
        }
        if forced {
            if ((unsafe {
                SelectedObjectsType::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_50)),
                )
            }) != 0)
            {
                label = (unsafe {
                    Text_String_98(
                        (unsafe {
                            ObjectClass::Full_Name(
                                &raw const (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut CurrentObject_50,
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
                    sprintf_162(
                        buf.as_mut_ptr(),
                        c"%s (%d)".as_ptr(),
                        Box::new([
                            (tptr).into(),
                            (unsafe {
                                ObjectClass::As_Target(
                                    &raw const (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut CurrentObject_50,
                                            )),
                                            0,
                                        )
                                    }))
                                    .cast_const()),
                                )
                            })
                            .into(),
                        ]),
                    )
                });
                (unsafe {
                    Fancy_Text_Print_82(
                        (buf.as_mut_ptr()).cast_const(),
                        160,
                        0,
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_37))
                            [(PlayerColorType_PCOLOR_BROWN) as usize]
                            as *mut RemapControlType),
                        0,
                        (unsafe {
                            let _a: TextPrintType = (unsafe {
                                operator_bitor_16(
                                    (TextPrintType_TPF_CENTER_T as TextPrintType),
                                    TextPrintType_TPF_NOSHADOW,
                                )
                            });
                            operator_bitor_16(_a, TextPrintType_TPF_EFNT)
                        }),
                    )
                });
            }
        }
    }
    unsafe fn Scroll_Map(&mut self, facing: i32, distance: *mut i32, really: bool) -> bool {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_41)) {
            if really {
                (unsafe { Flag_To_Redraw_83(true) });
            }
        }
        return (unsafe { self.Scroll_Map(facing, distance, really) });
    }
    unsafe fn Read_INI(&mut self, ini: *mut CCINIClass) {
        (unsafe { Mono_Printf_105(c"We are in Read_INI\n".as_ptr(), Box::new([])) });
        (unsafe { self.Read_INI(ini) });
        (unsafe {
            GaugeClass::Set_Value(
                &raw mut (*self.BaseGauge),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Percent,
            )
        });
        (unsafe { Mono_Clear_Screen_104() });
        (unsafe {
            Mono_Printf_105(
                c"Scen.Percent = %d".as_ptr(),
                Box::new([
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_25)).Percent).into(),
                ]),
            )
        });
    }
    unsafe fn Write_INI(&mut self, ini: *mut CCINIClass) {
        (unsafe { self.Write_INI(ini) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_28);
    std::cell::LazyCell::force(&*&raw const ObjectTable_56);
    std::cell::LazyCell::force(&*&raw const BldgRefTable_57);
    std::cell::LazyCell::force(&*&raw const PooledObjects_58);
    std::cell::LazyCell::force(&*&raw const TechnoTypeTable_59);
    std::cell::LazyCell::force(&*&raw const HouseTable_60);
    std::cell::LazyCell::force(&*&raw const KeyboardInstance_61);
    std::cell::LazyCell::force(&*&raw const SeenInstance_62);
    std::cell::LazyCell::force(&*&raw const LogicPageInstance_63);
    std::cell::LazyCell::force(&*&raw const SchemeInstance_64);
    std::cell::LazyCell::force(&*&raw const ObjectCursor_65);
    std::cell::LazyCell::force(&*&raw const BaseBuiltTable_66);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_18);
    std::cell::LazyCell::force(&*&raw const HouseTypeTable_19);
    std::cell::LazyCell::force(&*&raw const TriggerTable_20);
    std::cell::LazyCell::force(&*&raw const CellTable_23);
    std::cell::LazyCell::force(&*&raw const Base_24);
    std::cell::LazyCell::force(&*&raw const Scen_25);
    std::cell::LazyCell::force(&*&raw const GadgetTable_27);
    std::cell::LazyCell::force(&*&raw const HidPage_29);
    std::cell::LazyCell::force(&*&raw const SeenBuff_30);
    std::cell::LazyCell::force(&*&raw const LogicPage_31);
    std::cell::LazyCell::force(&*&raw const Keyboard_32);
    std::cell::LazyCell::force(&*&raw const Map_52);
    std::cell::LazyCell::force(&*&raw const ActiveEditor_53);
    std::cell::LazyCell::force(&*&raw const ScenarioInit_33);
    std::cell::LazyCell::force(&*&raw const WindowList_34);
    std::cell::LazyCell::force(&*&raw const WinW_35);
    std::cell::LazyCell::force(&*&raw const WinH_36);
    std::cell::LazyCell::force(&*&raw const SeenPage_38);
    std::cell::LazyCell::force(&*&raw const GamePalette_39);
    std::cell::LazyCell::force(&*&raw const Session_40);
    std::cell::LazyCell::force(&*&raw const Debug_Map_41);
    std::cell::LazyCell::force(&*&raw const Debug_Passable_42);
    std::cell::LazyCell::force(&*&raw const Debug_Flag_43);
    std::cell::LazyCell::force(&*&raw const Frame_45);
    std::cell::LazyCell::force(&*&raw const MapCellX_46);
    std::cell::LazyCell::force(&*&raw const MapCellY_47);
    std::cell::LazyCell::force(&*&raw const MapCellWidth_48);
    std::cell::LazyCell::force(&*&raw const MapCellHeight_49);
    std::cell::LazyCell::force(&*&raw const UnknownKey_67);
    std::cell::LazyCell::force(&*&raw const ColorRemaps_37);
    std::cell::LazyCell::force(&*&raw const CurrentObject_50);
    std::cell::LazyCell::force(&*&raw const Buttons_51);
    std::cell::LazyCell::force(&*&raw const DummyTechnoType_68);
    std::cell::LazyCell::force(&*&raw const TickCount_44);
    std::cell::LazyCell::force(&*&raw const MapEditMissions_55);
    std::cell::LazyCell::force(&*&raw const HealthBuf_54);
}
