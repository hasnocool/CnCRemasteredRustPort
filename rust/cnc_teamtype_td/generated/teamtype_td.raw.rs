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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn stricmp_0(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    if (!(!(a).is_null())) || (!(!(b).is_null())) {
        return if ((a) == (b)) {
            0
        } else {
            (if !(a).is_null() { 1 } else { -1_i32 })
        };
    }
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_1((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_1((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_1((((*a) as u8) as i32)) })
        - (unsafe { tolower_1((((*b) as u8) as i32)) }));
}
pub type RTTIType = u8;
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
pub type InfantryType = libc::c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_E5: InfantryType = 4;
pub const InfantryType_INFANTRY_E7: InfantryType = 5;
pub const InfantryType_INFANTRY_RAMBO: InfantryType = 6;
pub const InfantryType_INFANTRY_C1: InfantryType = 7;
pub const InfantryType_INFANTRY_C2: InfantryType = 8;
pub const InfantryType_INFANTRY_C3: InfantryType = 9;
pub const InfantryType_INFANTRY_C4: InfantryType = 10;
pub const InfantryType_INFANTRY_C5: InfantryType = 11;
pub const InfantryType_INFANTRY_C6: InfantryType = 12;
pub const InfantryType_INFANTRY_C7: InfantryType = 13;
pub const InfantryType_INFANTRY_C8: InfantryType = 14;
pub const InfantryType_INFANTRY_C9: InfantryType = 15;
pub const InfantryType_INFANTRY_C10: InfantryType = 16;
pub const InfantryType_INFANTRY_MOEBIUS: InfantryType = 17;
pub const InfantryType_INFANTRY_DELPHI: InfantryType = 18;
pub const InfantryType_INFANTRY_CHAN: InfantryType = 19;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 20;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
pub type UnitType = libc::c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_LTANK: UnitType = 2;
pub const UnitType_UNIT_STANK: UnitType = 3;
pub const UnitType_UNIT_FTANK: UnitType = 4;
pub const UnitType_UNIT_VICE: UnitType = 5;
pub const UnitType_UNIT_APC: UnitType = 6;
pub const UnitType_UNIT_MLRS: UnitType = 7;
pub const UnitType_UNIT_JEEP: UnitType = 8;
pub const UnitType_UNIT_BUGGY: UnitType = 9;
pub const UnitType_UNIT_HARVESTER: UnitType = 10;
pub const UnitType_UNIT_ARTY: UnitType = 11;
pub const UnitType_UNIT_MSAM: UnitType = 12;
pub const UnitType_UNIT_HOVER: UnitType = 13;
pub const UnitType_UNIT_MHQ: UnitType = 14;
pub const UnitType_UNIT_GUNBOAT: UnitType = 15;
pub const UnitType_UNIT_MCV: UnitType = 16;
pub const UnitType_UNIT_BIKE: UnitType = 17;
pub const UnitType_UNIT_TRIC: UnitType = 18;
pub const UnitType_UNIT_TREX: UnitType = 19;
pub const UnitType_UNIT_RAPT: UnitType = 20;
pub const UnitType_UNIT_STEG: UnitType = 21;
pub const UnitType_UNIT_COUNT: UnitType = 22;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub type AircraftType = libc::c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_A10: AircraftType = 1;
pub const AircraftType_AIRCRAFT_HELICOPTER: AircraftType = 2;
pub const AircraftType_AIRCRAFT_CARGO: AircraftType = 3;
pub const AircraftType_AIRCRAFT_ORCA: AircraftType = 4;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 5;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_FIRST: AircraftType = 0;
pub type KindType = u8;
pub const KindType_KIND_NONE: KindType = 0;
pub const KindType_KIND_CELL: KindType = 1;
pub const KindType_KIND_UNIT: KindType = 2;
pub const KindType_KIND_INFANTRY: KindType = 3;
pub const KindType_KIND_BUILDING: KindType = 4;
pub const KindType_KIND_TERRAIN: KindType = 5;
pub const KindType_KIND_AIRCRAFT: KindType = 6;
pub const KindType_KIND_TEMPLATE: KindType = 7;
pub const KindType_KIND_BULLET: KindType = 8;
pub const KindType_KIND_ANIMATION: KindType = 9;
pub const KindType_KIND_TRIGGER: KindType = 10;
pub const KindType_KIND_TEAM: KindType = 11;
pub const KindType_KIND_TEAMTYPE: KindType = 12;
pub unsafe fn Build_Target_2(mut kind: KindType, mut value: i32) -> u16 {
    return ((((kind as u32) << (12)) | (value as u32)) as u16);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoTypeClass {
    pub IniName: [libc::c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
}
impl TechnoTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).IRTTI;
    }
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).IRTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).IType).write(0);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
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
pub struct InfantryTypeClass {
    pub Type: InfantryType,
}
impl DefaultConstructibleUnsafe for InfantryTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(InfantryType_INFANTRY_NONE);
    }
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitTypeClass {
    pub Type: UnitType,
}
impl DefaultConstructibleUnsafe for UnitTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(UnitType_UNIT_NONE);
    }
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AircraftTypeClass {
    pub Type: AircraftType,
}
impl DefaultConstructibleUnsafe for AircraftTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(AircraftType_AIRCRAFT_NONE);
    }
}
impl Default for AircraftTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftTypeClass = <AircraftTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub House: HousesType,
    pub IniName: *const libc::c_char,
    pub FullName: i32,
    pub Suffix: [libc::c_char; 4],
}
impl HouseTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut h: HousesType, mut ini: *const libc::c_char) {
        (&raw mut (*this).House).write(h);
        (&raw mut (*this).IniName).write(ini);
        (&raw mut (*this).FullName).write(0);
        (&raw mut (*this).Suffix).write([(0 as libc::c_char); 4]);
        (*this).Suffix[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IniName).write(c"".as_ptr());
        (&raw mut (*this).FullName).write(0);
        (&raw mut (*this).Suffix).write([(0 as libc::c_char); 4]);
        (*this).Suffix[(0) as usize] = ('\0' as libc::c_char);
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
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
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
pub struct TeamClass {
    pub Class: *const TeamTypeClass,
    pub House: *mut HouseClass,
}
impl TeamClass {}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).House).write(std::ptr::null_mut());
    }
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = <TeamClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerClass {
    pub Team: *mut TeamTypeClass,
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Team).write(std::ptr::null_mut());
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
pub unsafe fn operator_post_inc_6(e: *mut InfantryType, mut _a1: i32) -> InfantryType {
    return {
        (*e) = ((((*e) as i32) + (1)) as InfantryType);
        (*e)
    };
}
pub unsafe fn operator_post_inc_7(e: *mut UnitType, mut _a1: i32) -> UnitType {
    return {
        (*e) = ((((*e) as i32) + (1)) as UnitType);
        (*e)
    };
}
pub unsafe fn operator_post_inc_8(e: *mut AircraftType, mut _a1: i32) -> AircraftType {
    return {
        (*e) = ((((*e) as i32) + (1)) as AircraftType);
        (*e)
    };
}
pub unsafe fn operator_post_inc_9(e: *mut HousesType, mut _a1: i32) -> HousesType {
    return {
        (*e) = ((((*e) as i32) + (1)) as HousesType);
        (*e)
    };
}
pub type TeamMissionType = libc::c_char;
pub const TeamMissionType_TMISSION_NONE: TeamMissionType = -1;
pub const TeamMissionType_TMISSION_ATTACKBASE: TeamMissionType = 0;
pub const TeamMissionType_TMISSION_ATTACKUNITS: TeamMissionType = 1;
pub const TeamMissionType_TMISSION_ATTACKCIVILIANS: TeamMissionType = 2;
pub const TeamMissionType_TMISSION_RAMPAGE: TeamMissionType = 3;
pub const TeamMissionType_TMISSION_DEFENDBASE: TeamMissionType = 4;
pub const TeamMissionType_TMISSION_MOVE: TeamMissionType = 5;
pub const TeamMissionType_TMISSION_MOVECELL: TeamMissionType = 6;
pub const TeamMissionType_TMISSION_RETREAT: TeamMissionType = 7;
pub const TeamMissionType_TMISSION_GUARD: TeamMissionType = 8;
pub const TeamMissionType_TMISSION_LOOP: TeamMissionType = 9;
pub const TeamMissionType_TMISSION_ATTACKTARCOM: TeamMissionType = 10;
pub const TeamMissionType_TMISSION_UNLOAD: TeamMissionType = 11;
pub const TeamMissionType_TMISSION_COUNT: TeamMissionType = 12;
pub const TeamMissionType_TMISSION_FIRST: TeamMissionType = 0;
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
pub struct TeamMissionTag {
    pub Mission: TeamMissionType,
    pub Argument: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AbstractTypeClass {
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: i32, mut ini: *const libc::c_char) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
        (*this).Name = name;
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 9]>();
            strncpy_10(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as libc::c_char);
    }
    pub unsafe fn Set_Name(this: *const Self, mut buf: *const libc::c_char) {
        (unsafe {
            let ___dest: *mut libc::c_char = ((*this).IniName.as_ptr() as *mut libc::c_char);
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 9]>();
            strncpy_10(___dest, buf, ___n)
        });
        (*(&raw const (*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 9]>() as usize).wrapping_sub(1_usize))])
            .cast_mut()) = ('\0' as libc::c_char);
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return RTTIType_RTTI_ABSTRACTTYPE;
    }
    pub unsafe fn Get_Ownable(this: *const Self) -> u16 {
        return 65535_u16;
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (*this).Name;
    }
}
impl DefaultConstructibleUnsafe for AbstractTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
    }
}
impl Default for AbstractTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractTypeClass = <AbstractTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type TeamTypeClass_TeamTypeClassEnums = u32;
pub const TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_CLASSCOUNT: TeamTypeClass_TeamTypeClassEnums =
    5;
pub const TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_MISSIONS: TeamTypeClass_TeamTypeClassEnums = 20;
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct TeamTypeClass {
    pub IsActive: u32,
    pub IsRoundAbout: u32,
    pub IsLearning: u32,
    pub IsSuicide: u32,
    pub IsAutocreate: u32,
    pub IsMercenary: u32,
    pub IsPrebuilt: u32,
    pub IsReinforcable: u32,
    pub IsTransient: u32,
    pub RecruitPriority: i32,
    pub InitNum: u8,
    pub MaxAllowed: u8,
    pub Fear: u8,
    pub House: HousesType,
    pub MissionCount: i32,
    pub MissionList: [TeamMissionTag; 20],
    pub ClassCount: u8,
    pub Class: [*const TechnoTypeClass; 5],
    pub DesiredNum: [u8; 5],
    pub SaveLoadPadding: [u8; 32],
}
impl TeamTypeClass {
    pub unsafe fn INI_Name() -> *mut libc::c_char {
        return (c"TeamTypes".as_ptr()).cast_mut();
    }
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRoundAbout).write(0_u32);
        (&raw mut (*this).IsLearning).write(0_u32);
        (&raw mut (*this).IsSuicide).write(0_u32);
        (&raw mut (*this).IsAutocreate).write(0_u32);
        (&raw mut (*this).IsMercenary).write(0_u32);
        (&raw mut (*this).IsPrebuilt).write(0_u32);
        (&raw mut (*this).IsReinforcable).write(0_u32);
        (&raw mut (*this).IsTransient).write(0_u32);
        (&raw mut (*this).RecruitPriority).write(0_i32);
        (&raw mut (*this).InitNum).write(0_u8);
        (&raw mut (*this).MaxAllowed).write(0_u8);
        (&raw mut (*this).Fear).write(0_u8);
        (&raw mut (*this).House).write((0 as libc::c_char));
        (&raw mut (*this).MissionCount).write(0_i32);
        (&raw mut (*this).MissionList).write([<TeamMissionTag>::default(); 20]);
        (&raw mut (*this).ClassCount).write(0_u8);
        (&raw mut (*this).Class).write([std::ptr::null(); 5]);
        (&raw mut (*this).DesiredNum).write([0_u8; 5]);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        (*this).IsPrebuilt = (true as u32);
        (*this).IsReinforcable = (true as u32);
        (*this).IsRoundAbout = (false as u32);
        (*this).IsLearning = (false as u32);
        (*this).IsSuicide = (false as u32);
        (*this).IsAutocreate = (false as u32);
        (*this).IsTransient = (false as u32);
        (*this).IsMercenary = (false as u32);
        (*this).RecruitPriority = 7;
        (*this).MaxAllowed = 0_u8;
        (*this).Fear = 0_u8;
        (*this).InitNum = 0_u8;
        (*this).House = HousesType_HOUSE_NONE;
        (*this).MissionCount = 0;
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
        (*this).ClassCount = 0_u8;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_CLASSCOUNT as i32)) {
                'for_body: {
                    (*this).Class[(i) as usize] = std::ptr::null();
                    (*this).DesiredNum[(i) as usize] = 0_u8;
                }
                i.postfix_inc();
            }
        }
    }
}
impl DestructibleUnsafe for TeamTypeClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeHeap {
    pub Active: [bool; 60],
    pub Slots: [*mut TeamTypeClass; 60],
}
impl Default for TeamTypeHeap {
    fn default() -> Self {
        unsafe {
            TeamTypeHeap {
                Active: [false; 60],
                Slots: [std::ptr::null_mut(); 60],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerHeap {
    pub P: [*mut TriggerClass; 64],
    pub ActiveCount: i32,
}
impl TriggerHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut TriggerClass {
        return (*this).P[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for TriggerHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).P).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).P[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for TriggerHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerHeap = <TriggerHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamHeap {
    pub P: [*mut TeamClass; 64],
    pub ActiveCount: i32,
}
impl TeamHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut TeamClass {
        return (*this).P[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for TeamHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).P).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).P[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for TeamHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamHeap = <TeamHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut TMissions_11: std::cell::LazyCell<[*const libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"Attack Base".as_ptr(),
            c"Attack Units".as_ptr(),
            c"Attack Civil.".as_ptr(),
            c"Rampage".as_ptr(),
            c"Defend Base".as_ptr(),
            c"Move".as_ptr(),
            c"Move to Cell".as_ptr(),
            c"Retreat".as_ptr(),
            c"Guard".as_ptr(),
            c"Loop".as_ptr(),
            c"Attack Tarcom".as_ptr(),
            c"Unload".as_ptr(),
        ]
    });
static mut VTable_12: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl TeamTypeClass {
    pub unsafe fn Init() {
        let mut ptr: *mut TeamTypeClass = std::ptr::null_mut();
        (unsafe {
            TeamTypeHeap::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13)),
            )
        });
        ptr = {
            let __p: *mut TeamTypeClass = Box::leak(Box::new(<TeamTypeClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut VTable_12)) =
            (*(((ptr as *mut libc::c_char)
                .offset((::std::mem::size_of::<AbstractTypeClass>()) as isize)
                .offset(-((4) as isize))) as *mut *mut ::libc::c_void)
                .offset((0) as isize));
        {
            let __p = ptr;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl TeamTypeClass {
    pub unsafe fn Read_INI(mut buffer: *mut libc::c_char) {
        let mut team: *mut TeamTypeClass = std::ptr::null_mut();
        let mut tbuffer: *mut libc::c_char = std::ptr::null_mut();
        let mut len: i32 = 0_i32;
        let mut buf: [libc::c_char; 500] = [(0 as libc::c_char); 500];
        len = (((libc::strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = buffer.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_16(
                (unsafe { TeamTypeClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_4)) - (len)),
                buffer,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
            team = {
                let __p: *mut TeamTypeClass = Box::leak(Box::new(<TeamTypeClass>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
            (unsafe {
                let _retbuffer: *mut libc::c_char = buf.as_mut_ptr();
                let _retlen: i32 = (((::std::mem::size_of::<[libc::c_char; 500]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                WWGetPrivateProfileString_16(
                    (unsafe { TeamTypeClass::INI_Name() }).cast_const(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _retbuffer,
                    _retlen,
                    buffer,
                )
            });
            (unsafe { TeamTypeClass::Fill_In(&raw mut (*team), tbuffer, buf.as_mut_ptr()) });
            tbuffer =
                (tbuffer).wrapping_add(
                    (libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
        if ((unsafe {
            TeamTypeHeap::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13)),
            )
        }) == (0))
        {
            (unsafe { TeamTypeClass::Read_Old_INI(buffer) });
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn Fill_In(
        this: *mut Self,
        mut name: *mut libc::c_char,
        mut entry: *mut libc::c_char,
    ) {
        let mut num_classes: i32 = 0_i32;
        let mut p1: *mut libc::c_char = std::ptr::null_mut();
        let mut p2: *mut libc::c_char = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        let mut otype: *const TechnoTypeClass = std::ptr::null();
        let mut i_id: InfantryType = (0 as libc::c_char);
        let mut u_id: UnitType = (0 as libc::c_char);
        let mut a_id: AircraftType = (0 as libc::c_char);
        let mut mission: TeamMissionTag = <TeamMissionTag>::default();
        (unsafe { AbstractTypeClass::Set_Name(this, (name).cast_const()) });
        (*this).House = (unsafe {
            HouseTypeClass::From_Name((unsafe { strtok_17(entry, c",".as_ptr()) }).cast_const())
        });
        (*this).IsRoundAbout = ((unsafe {
            atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u32);
        (*this).IsLearning = ((unsafe {
            atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u32);
        (*this).IsSuicide = ((unsafe {
            atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u32);
        (*this).IsAutocreate = ((unsafe {
            atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u32);
        (*this).IsMercenary = ((unsafe {
            atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u32);
        (*this).RecruitPriority = (unsafe {
            atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        });
        (*this).MaxAllowed = ((unsafe {
            atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u8);
        (*this).InitNum = ((unsafe {
            atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u8);
        (*this).Fear = ((unsafe {
            atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u8);
        num_classes = (unsafe {
            atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        });
        (*this).ClassCount = 0_u8;
        i = 0;
        'loop_: while ((i) < (num_classes)) {
            'for_body: {
                p1 = (unsafe { strtok_17(std::ptr::null_mut(), c",:".as_ptr()) });
                p2 = (unsafe { strtok_17(std::ptr::null_mut(), c",:".as_ptr()) });
                otype = std::ptr::null();
                i_id = (unsafe { InfantryTypeClass::From_Name((p1).cast_const()) });
                if ((i_id as i32) != (InfantryType_INFANTRY_NONE as i32)) {
                    otype = (unsafe { InfantryTypeClass::As_Reference(i_id) });
                }
                u_id = (unsafe { UnitTypeClass::From_Name((p1).cast_const()) });
                if ((u_id as i32) != (UnitType_UNIT_NONE as i32)) {
                    otype = (unsafe { UnitTypeClass::As_Reference(u_id) });
                }
                a_id = (unsafe { AircraftTypeClass::From_Name((p1).cast_const()) });
                if ((a_id as i32) != (AircraftType_AIRCRAFT_NONE as i32)) {
                    otype = (unsafe { AircraftTypeClass::As_Reference(a_id) });
                }
                if !(otype).is_null() {
                    if (((*this).ClassCount as i32)
                        < (TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_CLASSCOUNT as i32))
                    {
                        (*this).Class[((*this).ClassCount) as usize] = otype;
                        (*this).DesiredNum[((*this).ClassCount) as usize] =
                            ((unsafe { atoi_18((p2).cast_const()) }) as u8);
                        (*this).ClassCount.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
        (*this).MissionCount = (unsafe {
            atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        });
        i = 0;
        'loop_: while ((i) < ((*this).MissionCount)) {
            'for_body: {
                p1 = (unsafe { strtok_17(std::ptr::null_mut(), c",:".as_ptr()) });
                p2 = (unsafe { strtok_17(std::ptr::null_mut(), c",:".as_ptr()) });
                mission.Mission = (unsafe { TeamTypeClass::Mission_From_Name((p1).cast_const()) });
                mission.Argument = (unsafe { atoi_18((p2).cast_const()) });
                (*this).MissionList[(i) as usize] = mission;
            }
            i.postfix_inc();
        }
        let mut ptr: *mut libc::c_char =
            (unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) });
        if !(ptr).is_null() {
            (*this).IsReinforcable = ((unsafe { atoi_18((ptr).cast_const()) }) as u32);
        }
        ptr = (unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) });
        if !(ptr).is_null() {
            (*this).IsPrebuilt = ((unsafe { atoi_18((ptr).cast_const()) }) as u32);
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn Write_INI(mut buffer: *mut libc::c_char, mut refresh: bool) {
        let mut index: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut buf: [libc::c_char; 500] = [(0 as libc::c_char); 500];
        let mut team: *mut TeamTypeClass = std::ptr::null_mut();
        let mut hname: *const libc::c_char = std::ptr::null();
        (unsafe {
            WWWritePrivateProfileString_19(
                c"Teams".as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                buffer,
            )
        });
        if refresh {
            (unsafe {
                WWWritePrivateProfileString_19(
                    (unsafe { TeamTypeClass::INI_Name() }).cast_const(),
                    std::ptr::null(),
                    std::ptr::null(),
                    buffer,
                )
            });
        }
        buf[(0) as usize] = (0 as libc::c_char);
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TeamTypeHeap::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13)),
                )
            }))
        {
            'for_body: {
                team = (unsafe {
                    TeamTypeHeap::Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13)),
                        index,
                    )
                });
                if (((*team).House as i32) == (HousesType_HOUSE_NONE as i32)) {
                    hname = c"None".as_ptr();
                } else {
                    hname = (*(*(unsafe { HouseClass::As_Pointer((*team).House) })).Class).IniName;
                }
                (unsafe {
                    sprintf_20(
                        buf.as_mut_ptr(),
                        c"%s,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d".as_ptr(),
                        Box::new([
                            (hname).into(),
                            ((*team).IsRoundAbout as i32).into(),
                            ((*team).IsLearning as i32).into(),
                            ((*team).IsSuicide as i32).into(),
                            ((*team).IsAutocreate as i32).into(),
                            ((*team).IsMercenary as i32).into(),
                            ((*team).RecruitPriority).into(),
                            ((*team).MaxAllowed as i32).into(),
                            ((*team).InitNum as i32).into(),
                            ((*team).Fear as i32).into(),
                            ((*team).ClassCount as i32).into(),
                        ]),
                    )
                });
                i = 0;
                'loop_: while ((i) < ((*team).ClassCount as i32)) {
                    'for_body: {
                        (unsafe {
                            sprintf_20(
                                buf.as_mut_ptr().offset(
                                    (libc::strlen((buf.as_mut_ptr()).cast_const())) as isize,
                                ),
                                c",%s:%d".as_ptr(),
                                Box::new([
                                    ((*(*team).Class[(i) as usize]).IniName.as_ptr()).into(),
                                    ((*team).DesiredNum[(i) as usize] as i32).into(),
                                ]),
                            )
                        });
                    }
                    i.postfix_inc();
                }
                (unsafe {
                    sprintf_20(
                        buf.as_mut_ptr()
                            .offset((libc::strlen((buf.as_mut_ptr()).cast_const())) as isize),
                        c",%d".as_ptr(),
                        Box::new([((*team).MissionCount).into()]),
                    )
                });
                i = 0;
                'loop_: while ((i) < ((*team).MissionCount)) {
                    'for_body: {
                        (unsafe {
                            sprintf_20(
                                buf.as_mut_ptr().offset(
                                    (libc::strlen((buf.as_mut_ptr()).cast_const())) as isize,
                                ),
                                c",%s:%d".as_ptr(),
                                Box::new([
                                    (unsafe {
                                        TeamTypeClass::Name_From_Mission(
                                            (*team).MissionList[(i) as usize].Mission,
                                        )
                                    })
                                    .into(),
                                    ((*team).MissionList[(i) as usize].Argument).into(),
                                ]),
                            )
                        });
                    }
                    i.postfix_inc();
                }
                if ((*team).IsReinforcable != 0) {
                    (unsafe { strcat_21(buf.as_mut_ptr(), c",1".as_ptr()) });
                } else {
                    (unsafe { strcat_21(buf.as_mut_ptr(), c",0".as_ptr()) });
                }
                if ((*team).IsPrebuilt != 0) {
                    (unsafe { strcat_21(buf.as_mut_ptr(), c",1".as_ptr()) });
                } else {
                    (unsafe { strcat_21(buf.as_mut_ptr(), c",0".as_ptr()) });
                }
                (unsafe {
                    WWWritePrivateProfileString_19(
                        (unsafe { TeamTypeClass::INI_Name() }).cast_const(),
                        ((*team).IniName.as_mut_ptr()).cast_const(),
                        (buf.as_mut_ptr()).cast_const(),
                        buffer,
                    )
                });
            }
            index.postfix_inc();
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn Read_Old_INI(mut buffer: *mut libc::c_char) {
        let mut team: *mut TeamTypeClass = std::ptr::null_mut();
        let mut tbuffer: *mut libc::c_char = std::ptr::null_mut();
        let mut len: i32 = 0_i32;
        let mut buf: [libc::c_char; 256] = [(0 as libc::c_char); 256];
        let mut p1: *mut libc::c_char = std::ptr::null_mut();
        let mut p2: *mut libc::c_char = std::ptr::null_mut();
        let mut index: i32 = 0_i32;
        let mut otype: *const TechnoTypeClass = std::ptr::null();
        let mut i_id: InfantryType = (0 as libc::c_char);
        let mut u_id: UnitType = (0 as libc::c_char);
        let mut a_id: AircraftType = (0 as libc::c_char);
        len = (((libc::strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = buffer.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_16(
                c"Teams".as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_4)) - (len)),
                buffer,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as libc::c_char) as i32)) {
            team = {
                let __p: *mut TeamTypeClass = Box::leak(Box::new(<TeamTypeClass>::zero_init()));
                DefaultConstructibleUnsafe::default_constructor(__p);
                __p
            };
            (unsafe { AbstractTypeClass::Set_Name(&raw const (*team), (tbuffer).cast_const()) });
            (unsafe {
                let _retbuffer: *mut libc::c_char = buf.as_mut_ptr();
                let _retlen: i32 = (((::std::mem::size_of::<[libc::c_char; 256]>() as usize)
                    .wrapping_sub(1_usize)) as i32);
                WWGetPrivateProfileString_16(
                    c"Teams".as_ptr(),
                    (tbuffer).cast_const(),
                    std::ptr::null(),
                    _retbuffer,
                    _retlen,
                    buffer,
                )
            });
            (*team).House = (unsafe {
                HouseTypeClass::From_Name(
                    (unsafe { strtok_17(buf.as_mut_ptr(), c",".as_ptr()) }).cast_const(),
                )
            });
            (*team).IsRoundAbout = ((unsafe {
                atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            }) as u32);
            (*team).IsLearning = ((unsafe {
                atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            }) as u32);
            (*team).IsSuicide = ((unsafe {
                atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            }) as u32);
            (*team).IsAutocreate = ((unsafe {
                atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            }) as u32);
            (*team).IsMercenary = ((unsafe {
                atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            }) as u32);
            (*team).RecruitPriority = (unsafe {
                atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            });
            (*team).MaxAllowed = ((unsafe {
                atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            }) as u8);
            (*team).InitNum = ((unsafe {
                atoi_18((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            }) as u8);
            (unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) });
            index = 0;
            p1 = (unsafe { strtok_17(std::ptr::null_mut(), c",:".as_ptr()) });
            p2 = (unsafe { strtok_17(std::ptr::null_mut(), c",:".as_ptr()) });
            'loop_: while (!(p1).is_null()) && (!(p2).is_null()) {
                otype = std::ptr::null();
                i_id = (unsafe { InfantryTypeClass::From_Name((p1).cast_const()) });
                if ((i_id as i32) != (InfantryType_INFANTRY_NONE as i32)) {
                    otype = (unsafe { InfantryTypeClass::As_Reference(i_id) });
                }
                u_id = (unsafe { UnitTypeClass::From_Name((p1).cast_const()) });
                if ((u_id as i32) != (UnitType_UNIT_NONE as i32)) {
                    otype = (unsafe { UnitTypeClass::As_Reference(u_id) });
                }
                a_id = (unsafe { AircraftTypeClass::From_Name((p1).cast_const()) });
                if ((a_id as i32) != (AircraftType_AIRCRAFT_NONE as i32)) {
                    otype = (unsafe { AircraftTypeClass::As_Reference(a_id) });
                }
                if !(otype).is_null() {
                    (*team).Class[(index) as usize] = otype;
                    (*team).DesiredNum[(index) as usize] =
                        ((unsafe { atoi_18((p2).cast_const()) }) as u8);
                    index.postfix_inc();
                    (*team).ClassCount = (index as u8);
                }
                p1 = (unsafe { strtok_17(std::ptr::null_mut(), c",:".as_ptr()) });
                p2 = (unsafe { strtok_17(std::ptr::null_mut(), c",:".as_ptr()) });
            }
            (*team).Fear = 0_u8;
            tbuffer =
                (tbuffer).wrapping_add(
                    (libc::strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn As_Pointer(mut name: *mut libc::c_char) -> *mut TeamTypeClass {
        let mut i: i32 = 0_i32;
        if (name).is_null() {
            return std::ptr::null_mut();
        }
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TeamTypeHeap::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13)),
                )
            }))
        {
            'for_body: {
                if !((unsafe {
                    stricmp_0(
                        (name).cast_const(),
                        ((*(unsafe {
                            TeamTypeHeap::Ptr(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TeamTypes_13,
                                )),
                                i,
                            )
                        }))
                        .IniName
                        .as_mut_ptr())
                        .cast_const(),
                    )
                }) != 0)
                {
                    return (unsafe {
                        TeamTypeHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TeamTypes_13,
                            )),
                            i,
                        )
                    });
                }
            }
            i.postfix_inc();
        }
        return std::ptr::null_mut();
    }
}
impl TeamTypeClass {
    pub unsafe fn Remove(this: *mut Self) {
        let mut i: i32 = 0_i32;
        let mut trigger: *mut TriggerClass = std::ptr::null_mut();
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                TriggerHeap::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_14)),
                )
            }))
        {
            'for_body: {
                trigger = (unsafe {
                    TriggerHeap::Ptr(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_14)),
                        i,
                    )
                });
                if (((*trigger).Team) == (this)) {
                    (*trigger).Team = std::ptr::null_mut();
                }
            }
            i.postfix_inc();
        }
        {
            let __p = this;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl TeamTypeClass {
    pub unsafe fn Mission_From_Name(mut name: *const libc::c_char) -> TeamMissionType {
        let mut order: i32 = 0_i32;
        if !(name).is_null() {
            order = (TeamMissionType_TMISSION_FIRST as i32);
            'loop_: while ((order) < (TeamMissionType_TMISSION_COUNT as i32)) {
                'for_body: {
                    if ((unsafe {
                        stricmp_0(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TMissions_11))
                                [(order) as usize],
                            name,
                        )
                    }) == (0))
                    {
                        return ((order) as TeamMissionType);
                    }
                }
                order.postfix_inc();
            }
        }
        return (TeamMissionType_TMISSION_NONE);
    }
}
impl TeamTypeClass {
    pub unsafe fn Name_From_Mission(mut order: TeamMissionType) -> *const libc::c_char {
        if ((order as i32) <= (TeamMissionType_TMISSION_NONE as i32))
            || ((order as i32) >= (TeamMissionType_TMISSION_COUNT as i32))
        {
            return (c"None").as_ptr();
        } else {
            return ((*std::cell::LazyCell::force_mut(&mut *&raw mut TMissions_11))
                [(order) as usize]);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl TeamTypeClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            TeamTypeHeap::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13)),
            )
        });
        if !(ptr).is_null() {
            (*(ptr as *mut TeamTypeClass)).IsActive = (true as u32);
        }
        return (ptr);
    }
}
impl TeamTypeClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut TeamTypeClass)).IsActive = (false as u32);
        }
        (unsafe {
            TeamTypeHeap::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13)),
                (ptr as *mut TeamTypeClass),
            )
        });
    }
}
impl TeamTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self) -> *mut TeamClass {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_5)) != 0)
            || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Number_3))[(unsafe {
                TeamTypeHeap::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13)),
                    this,
                )
            }) as usize] as i32)
                < ((*this).MaxAllowed as i32))
        {
            return ({
                let __p: *mut TeamClass = Box::leak(Box::new(<TeamClass>::zero_init()));
                TeamClass::construct_1(
                    __p,
                    this,
                    (unsafe { HouseClass::As_Pointer((*this).House) }),
                );
                __p
            });
        }
        return std::ptr::null_mut();
    }
}
impl TeamTypeClass {
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        return (unsafe {
            Build_Target_2(
                KindType_KIND_TEAMTYPE,
                (unsafe {
                    TeamTypeHeap::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13)),
                        this,
                    )
                }),
            )
        });
    }
}
impl TeamTypeClass {
    pub unsafe fn Destroy_All_Of(this: *const Self) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    TeamHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_15)),
                    )
                }))
            {
                'for_body: {
                    let mut team: *mut TeamClass = (unsafe {
                        TeamHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_15)),
                            index,
                        )
                    });
                    if (((*team).Class) == (this)) {
                        {
                            let __p = team;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        index.postfix_dec();
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn Suggested_New_Team(
        mut house: *mut HouseClass,
        mut utypes: i32,
        mut itypes: i32,
        mut alerted: bool,
    ) -> *const TeamTypeClass {
        let mut best: *const TeamTypeClass = std::ptr::null();
        let mut bestvalue: i32 = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    TeamTypeHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13)),
                    )
                }))
            {
                'for_body: {
                    let mut ttype: *const TeamTypeClass = (unsafe {
                        TeamTypeHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TeamTypes_13,
                            )),
                            index,
                        )
                    })
                    .cast_const();
                    if ((!(ttype).is_null())
                        && (((*ttype).House as i32) == ((*(*house).Class).House as i32)))
                        && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Number_3))
                            [(index) as usize] as i32)
                            < (if ((alerted) || (!((*ttype).IsAutocreate != 0))) {
                                ((*ttype).MaxAllowed as i32)
                            } else {
                                0
                            }))
                    {
                        let mut uneeded: i32 = 0;
                        let mut ineeded: i32 = 0;
                        {
                            let mut ctype: i32 = 0;
                            'loop_: while ((ctype) < ((*ttype).ClassCount as i32)) {
                                'for_body: {
                                    'switch: {
                                        match {
                                            ((unsafe {
                                                TechnoTypeClass::What_Am_I(
                                                    &raw const (*(*ttype).Class[(ctype) as usize]),
                                                )
                                            }) as i32)
                                        } {
                                            __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                                                ineeded |= ((1)
                                                    << ((*((*ttype).Class[(ctype) as usize]
                                                        as *mut InfantryTypeClass))
                                                        .Type
                                                        as i32));
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                                                uneeded |= ((1)
                                                    << ((*((*ttype).Class[(ctype) as usize]
                                                        as *mut UnitTypeClass))
                                                        .Type
                                                        as i32));
                                                break 'switch;
                                            }
                                            _ => {}
                                        }
                                    };
                                }
                                ctype.postfix_inc();
                            }
                        }
                        let mut value: i32 = 0;
                        if (((ineeded) & (itypes)) != 0) || (((uneeded) & (utypes)) != 0) {
                            value = (*ttype).RecruitPriority;
                        } else {
                            value = (((*ttype).RecruitPriority) / (2));
                        }
                        if (!(!(best).is_null())) || ((bestvalue) < (value)) {
                            bestvalue = value;
                            best = ttype;
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        return (best);
    }
}
impl DefaultConstructibleUnsafe for TeamTypeHeap {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TeamTypeHeap::default_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const TMissions_11);
    std::cell::LazyCell::force(&*&raw const VTable_12);
}
