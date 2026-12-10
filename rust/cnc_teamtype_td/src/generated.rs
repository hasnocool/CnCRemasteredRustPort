use std::ffi::{c_char, c_void};
pub unsafe fn stricmp_0(mut a: *const c_char, mut b: *const c_char) -> i32 {
    if (!(!(a).is_null())) || (!(!(b).is_null())) {
        return if ((a) == (b)) {
            0
        } else {
            (if !(a).is_null() { 1 } else { -1_i32 })
        };
    }
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { cnc_tolower((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { cnc_tolower((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { cnc_tolower((((*a) as u8) as i32)) })
        - (unsafe { cnc_tolower((((*b) as u8) as i32)) }));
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
pub type HousesType = c_char;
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
pub type InfantryType = c_char;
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
pub type UnitType = c_char;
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
pub type AircraftType = c_char;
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
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
}
impl TechnoTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).IRTTI;
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,

    pub Type: InfantryType,
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,

    pub Type: UnitType,
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,

    pub Type: AircraftType,
}
impl Default for AircraftTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {
    pub House: HousesType,
    pub IniName: *const c_char,
    pub FullName: i32,
    pub Suffix: [c_char; 4],
}
impl HouseTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut h: HousesType, mut ini: *const c_char) {
        (&raw mut (*this).House).write(h);
        (&raw mut (*this).IniName).write(ini);
        (&raw mut (*this).FullName).write(0);
        (&raw mut (*this).Suffix).write([(0 as c_char); 4]);
        (*this).Suffix[(0) as usize] = ('\0' as c_char);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamClass {
    pub Class: *const TeamTypeClass,
    pub House: *mut HouseClass,
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerClass {
    pub Team: *mut TeamTypeClass,
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = std::mem::zeroed();
                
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
pub type TeamMissionType = c_char;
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
#[derive(Copy, Clone, Default)]
pub struct TeamMissionTag {
    pub Mission: TeamMissionType,
    pub Argument: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AbstractTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: i32, mut ini: *const c_char) {
        (&raw mut (*this).IniName).write([(0 as c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
        (*this).Name = name;
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 9]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
    pub unsafe fn Set_Name(this: *const Self, mut buf: *const c_char) {
        (unsafe {
            let ___dest: *mut c_char = ((*this).IniName.as_ptr() as *mut c_char);
            let ___n: usize = ::std::mem::size_of::<[c_char; 9]>();
            cnc_strncpy(___dest, buf, ___n)
        });
        (*(&raw const (*this).IniName
            [((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))])
            .cast_mut()) = ('\0' as c_char);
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
impl Default for AbstractTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractTypeClass = std::mem::zeroed();
                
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
#[derive(Clone)]
pub struct TeamTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,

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
pub unsafe fn INI_Name() -> *mut c_char {
        return (c"TeamTypes".as_ptr()).cast_mut();
    }
pub unsafe fn Init() {
        let mut ptr: *mut TeamTypeClass = std::ptr::null_mut();
        (unsafe {
            TeamTypeHeap::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13)),
            )
        });
        ptr = {
            let mut __p: *mut TeamTypeClass = TeamTypeHeap::Allocate(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13))) as *mut TeamTypeClass; if !__p.is_null() { TeamTypeClass::construct_0(__p); (*__p).IsActive = 1; }
            
            __p
        };
        (*VTable_12_get_mut()) = std::ptr::read_unaligned(((ptr as *mut c_char).offset((::std::mem::size_of::<AbstractTypeClass>()) as isize).offset(-((4) as isize))) as *const *mut c_void);
        TeamTypeClass::operator_delete(ptr as *mut c_void);
    }
pub unsafe fn Read_INI(mut buffer: *mut c_char) {
        let mut team: *mut TeamTypeClass = std::ptr::null_mut();
        let mut tbuffer: *mut c_char = std::ptr::null_mut();
        let mut len: i32 = 0_i32;
        let mut buf: [c_char; 500] = [(0 as c_char); 500];
        len = (((cnc_strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = buffer.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_16(
                (unsafe { TeamTypeClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_4))
                    - (len as i64)) as i32),
                buffer,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
            team = {
                let mut __p: *mut TeamTypeClass = TeamTypeHeap::Allocate(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13))) as *mut TeamTypeClass; if !__p.is_null() { TeamTypeClass::construct_0(__p); (*__p).IsActive = 1; }
                
                __p
            };
            (unsafe {
                let _retbuffer: *mut c_char = buf.as_mut_ptr();
                let _retlen: i32 = (((::std::mem::size_of::<[c_char; 500]>() as usize)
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
                    (cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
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
pub unsafe fn Fill_In(
        this: *mut Self,
        mut name: *mut c_char,
        mut entry: *mut c_char,
    ) {
        let mut num_classes: i32 = 0_i32;
        let mut p1: *mut c_char = std::ptr::null_mut();
        let mut p2: *mut c_char = std::ptr::null_mut();
        let mut i: i32 = 0_i32;
        let mut otype: *const TechnoTypeClass = std::ptr::null();
        let mut i_id: InfantryType = (0 as c_char);
        let mut u_id: UnitType = (0 as c_char);
        let mut a_id: AircraftType = (0 as c_char);
        let mut mission: TeamMissionTag = <TeamMissionTag>::default();
        (unsafe { AbstractTypeClass::Set_Name(this as *const AbstractTypeClass, (name).cast_const()) });
        (*this).House = (unsafe {
            HouseTypeClass::From_Name((unsafe { strtok_17(entry, c",".as_ptr()) }).cast_const())
        });
        (*this).IsRoundAbout = ((unsafe {
            cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u32);
        (*this).IsLearning = ((unsafe {
            cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u32);
        (*this).IsSuicide = ((unsafe {
            cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u32);
        (*this).IsAutocreate = ((unsafe {
            cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u32);
        (*this).IsMercenary = ((unsafe {
            cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u32);
        (*this).RecruitPriority = (unsafe {
            cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        });
        (*this).MaxAllowed = ((unsafe {
            cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u8);
        (*this).InitNum = ((unsafe {
            cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u8);
        (*this).Fear = ((unsafe {
            cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u8);
        num_classes = (unsafe {
            cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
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
                            ((unsafe { cnc_atoi((p2).cast_const()) }) as u8);
                        (*this).ClassCount.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
        (*this).MissionCount = (unsafe {
            cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        });
        i = 0;
        'loop_: while ((i) < ((*this).MissionCount)) {
            'for_body: {
                p1 = (unsafe { strtok_17(std::ptr::null_mut(), c",:".as_ptr()) });
                p2 = (unsafe { strtok_17(std::ptr::null_mut(), c",:".as_ptr()) });
                mission.Mission = (unsafe { TeamTypeClass::Mission_From_Name((p1).cast_const()) });
                mission.Argument = (unsafe { cnc_atoi((p2).cast_const()) });
                (*this).MissionList[(i) as usize] = mission;
            }
            i.postfix_inc();
        }
        let mut ptr: *mut c_char =
            (unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) });
        if !(ptr).is_null() {
            (*this).IsReinforcable = ((unsafe { cnc_atoi((ptr).cast_const()) }) as u32);
        }
        ptr = (unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) });
        if !(ptr).is_null() {
            (*this).IsPrebuilt = ((unsafe { cnc_atoi((ptr).cast_const()) }) as u32);
        }
    }
pub unsafe fn Write_INI(mut buffer: *mut c_char, mut refresh: bool) {
        let mut index: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut buf: [c_char; 500] = [(0 as c_char); 500];
        let mut team: *mut TeamTypeClass = std::ptr::null_mut();
        let mut hname: *const c_char = std::ptr::null();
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
        buf[(0) as usize] = (0 as c_char);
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
                    cnc_sprintf(
                        buf.as_mut_ptr(),
                        c"%s,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d".as_ptr(),
                        Box::new([
                            CrtArg::Str(hname),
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
                'loop__2: while ((i) < ((*team).ClassCount as i32)) {
                    'for_body_2: {
                        (unsafe {
                            cnc_sprintf(
                                buf.as_mut_ptr().offset(
                                    (cnc_strlen((buf.as_mut_ptr()).cast_const())) as isize,
                                ),
                                c",%s:%d".as_ptr(),
                                Box::new([
                                    CrtArg::Str((*(*team).Class[(i) as usize]).IniName.as_ptr()),
                                    ((*team).DesiredNum[(i) as usize] as i32).into(),
                                ]),
                            )
                        });
                    }
                    i.postfix_inc();
                }
                (unsafe {
                    cnc_sprintf(
                        buf.as_mut_ptr()
                            .offset((cnc_strlen((buf.as_mut_ptr()).cast_const())) as isize),
                        c",%d".as_ptr(),
                        Box::new([((*team).MissionCount).into()]),
                    )
                });
                i = 0;
                'loop__3: while ((i) < ((*team).MissionCount)) {
                    'for_body_3: {
                        (unsafe {
                            cnc_sprintf(
                                buf.as_mut_ptr().offset(
                                    (cnc_strlen((buf.as_mut_ptr()).cast_const())) as isize,
                                ),
                                c",%s:%d".as_ptr(),
                                Box::new([
                                    CrtArg::Str(unsafe {
                                        TeamTypeClass::Name_From_Mission(
                                            (*team).MissionList[(i) as usize].Mission,
                                        )
                                    }),
                                    ((*team).MissionList[(i) as usize].Argument).into(),
                                ]),
                            )
                        });
                    }
                    i.postfix_inc();
                }
                if ((*team).IsReinforcable != 0) {
                    (unsafe { cnc_strcat(buf.as_mut_ptr(), c",1".as_ptr()) });
                } else {
                    (unsafe { cnc_strcat(buf.as_mut_ptr(), c",0".as_ptr()) });
                }
                if ((*team).IsPrebuilt != 0) {
                    (unsafe { cnc_strcat(buf.as_mut_ptr(), c",1".as_ptr()) });
                } else {
                    (unsafe { cnc_strcat(buf.as_mut_ptr(), c",0".as_ptr()) });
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
pub unsafe fn Read_Old_INI(mut buffer: *mut c_char) {
        let mut team: *mut TeamTypeClass = std::ptr::null_mut();
        let mut tbuffer: *mut c_char = std::ptr::null_mut();
        let mut len: i32 = 0_i32;
        let mut buf: [c_char; 256] = [(0 as c_char); 256];
        let mut p1: *mut c_char = std::ptr::null_mut();
        let mut p2: *mut c_char = std::ptr::null_mut();
        let mut index: i32 = 0_i32;
        let mut otype: *const TechnoTypeClass = std::ptr::null();
        let mut i_id: InfantryType = (0 as c_char);
        let mut u_id: UnitType = (0 as c_char);
        let mut a_id: AircraftType = (0 as c_char);
        len = (((cnc_strlen((buffer).cast_const())).wrapping_add(2_usize)) as i32);
        tbuffer = buffer.offset((len) as isize);
        (unsafe {
            WWGetPrivateProfileString_16(
                c"Teams".as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                tbuffer,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_4))
                    - (len as i64)) as i32),
                buffer,
            )
        });
        'loop_: while (((*tbuffer) as i32) != (('\0' as c_char) as i32)) {
            team = {
                let mut __p: *mut TeamTypeClass = TeamTypeHeap::Allocate(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13))) as *mut TeamTypeClass; if !__p.is_null() { TeamTypeClass::construct_0(__p); (*__p).IsActive = 1; }
                
                __p
            };
            (unsafe { AbstractTypeClass::Set_Name((&raw const (*team)) as *const AbstractTypeClass, (tbuffer).cast_const()) });
            (unsafe {
                let _retbuffer: *mut c_char = buf.as_mut_ptr();
                let _retlen: i32 = (((::std::mem::size_of::<[c_char; 256]>() as usize)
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
                cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            }) as u32);
            (*team).IsLearning = ((unsafe {
                cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            }) as u32);
            (*team).IsSuicide = ((unsafe {
                cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            }) as u32);
            (*team).IsAutocreate = ((unsafe {
                cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            }) as u32);
            (*team).IsMercenary = ((unsafe {
                cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            }) as u32);
            (*team).RecruitPriority = (unsafe {
                cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            });
            (*team).MaxAllowed = ((unsafe {
                cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            }) as u8);
            (*team).InitNum = ((unsafe {
                cnc_atoi((unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
            }) as u8);
            (unsafe { strtok_17(std::ptr::null_mut(), c",".as_ptr()) });
            index = 0;
            p1 = (unsafe { strtok_17(std::ptr::null_mut(), c",:".as_ptr()) });
            p2 = (unsafe { strtok_17(std::ptr::null_mut(), c",:".as_ptr()) });
            'loop__4: while (!(p1).is_null()) && (!(p2).is_null()) {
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
                        ((unsafe { cnc_atoi((p2).cast_const()) }) as u8);
                    index.postfix_inc();
                    (*team).ClassCount = (index as u8);
                }
                p1 = (unsafe { strtok_17(std::ptr::null_mut(), c",:".as_ptr()) });
                p2 = (unsafe { strtok_17(std::ptr::null_mut(), c",:".as_ptr()) });
            }
            (*team).Fear = 0_u8;
            tbuffer =
                (tbuffer).wrapping_add(
                    (cnc_strlen((tbuffer).cast_const())).wrapping_add(1_usize) as usize,
                );
        }
    }
pub unsafe fn As_Pointer(mut name: *mut c_char) -> *mut TeamTypeClass {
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
        TeamTypeClass::operator_delete(this as *mut c_void);
    }
pub unsafe fn Mission_From_Name(mut name: *const c_char) -> TeamMissionType {
        let mut order: i32 = 0_i32;
        if !(name).is_null() {
            order = (TeamMissionType_TMISSION_FIRST as i32);
            'loop_: while ((order) < (TeamMissionType_TMISSION_COUNT as i32)) {
                'for_body: {
                    if ((unsafe {
                        stricmp_0(
                            (*TMissions_11_get_mut())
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
pub unsafe fn Name_From_Mission(mut order: TeamMissionType) -> *const c_char {
        if ((order as i32) <= (TeamMissionType_TMISSION_NONE as i32))
            || ((order as i32) >= (TeamMissionType_TMISSION_COUNT as i32))
        {
            return (c"None").as_ptr();
        } else {
            return ((*TMissions_11_get_mut())
                [(order) as usize]);
        }
        panic!("ub: non-void function does not return a value")
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            TeamTypeHeap::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_13)),
            )
        });
        if !(ptr).is_null() {
            (*(ptr as *mut TeamTypeClass)).IsActive = (true as u32);
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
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
                let mut __p: *mut TeamClass = Box::leak(Box::new(std::mem::zeroed()));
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
                            let mut __p = team;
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
pub unsafe fn Suggested_New_Team(
        mut house: *mut HouseClass,
        mut utypes: i64,
        mut itypes: i64,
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
                        let mut uneeded: i64 = 0_i64;
                        let mut ineeded: i64 = 0_i64;
                        {
                            let mut ctype: i32 = 0;
                            'loop__5: while ((ctype) < ((*ttype).ClassCount as i32)) {
                                'for_body_4: {
                                    'switch: {
                                        match {
                                            ((unsafe {
                                                TechnoTypeClass::What_Am_I(
                                                    &raw const (*(*ttype).Class[(ctype) as usize]),
                                                )
                                            }) as i32)
                                        } {
                                            __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                                                ineeded |= (((1)
                                                    << ((*((*ttype).Class[(ctype) as usize]
                                                        as *mut InfantryTypeClass))
                                                        .Type
                                                        as i32))
                                                    as i64);
                                                break 'switch;
                                            }
                                            __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                                                uneeded |= (((1)
                                                    << ((*((*ttype).Class[(ctype) as usize]
                                                        as *mut UnitTypeClass))
                                                        .Type
                                                        as i32))
                                                    as i64);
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
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone)]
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
impl Default for TriggerHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for TeamHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamHeap = std::mem::zeroed();
                
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TMissions_11_SyncCell<T>(T);
impl<T> std::ops::Deref for TMissions_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TMissions_11_SyncCell<T> {}
unsafe impl<T> Send for TMissions_11_SyncCell<T> {}

unsafe fn __static_init_TMissions_11() -> TMissions_11_SyncCell<[*const c_char; 12]> {
    TMissions_11_SyncCell(unsafe { 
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
    
    })
}

/// The static, initialised exactly once.
pub static TMissions_11: std::sync::OnceLock<TMissions_11_SyncCell<[*const c_char; 12]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TMissions_11_get() -> &'static [*const c_char; 12] {
    &TMissions_11.get_or_init(|| unsafe { __static_init_TMissions_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TMissions_11_get_mut() -> &'static mut [*const c_char; 12] {
    let cell = TMissions_11.get_or_init(|| unsafe { __static_init_TMissions_11() });
    &mut (*(cell as *const TMissions_11_SyncCell<[*const c_char; 12]> as *mut TMissions_11_SyncCell<[*const c_char; 12]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VTable_12_SyncCell<T>(T);
impl<T> std::ops::Deref for VTable_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VTable_12_SyncCell<T> {}
unsafe impl<T> Send for VTable_12_SyncCell<T> {}

unsafe fn __static_init_VTable_12() -> VTable_12_SyncCell<*mut c_void> {
    VTable_12_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static VTable_12: std::sync::OnceLock<VTable_12_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VTable_12_get() -> &'static *mut c_void {
    &VTable_12.get_or_init(|| unsafe { __static_init_VTable_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VTable_12_get_mut() -> &'static mut *mut c_void {
    let cell = VTable_12.get_or_init(|| unsafe { __static_init_VTable_12() });
    &mut (*(cell as *const VTable_12_SyncCell<*mut c_void> as *mut VTable_12_SyncCell<*mut c_void>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *TMissions_11_get();
    *VTable_12_get();
}
// ---- heap storage, globals, INI store, type tables (patch-restored) ----
pub static mut CNC_TT_STORAGE: std::cell::LazyCell<[TeamTypeClass; 60]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|_| unsafe { std::mem::zeroed::<TeamTypeClass>() }));
fn cnc_tt_heap_init() -> TeamTypeHeap {
    let mut h = TeamTypeHeap::default();
    unsafe {
        let storage = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TT_STORAGE);
        for i in 0..60 { h.Slots[i] = &raw mut storage[i]; h.Active[i] = false; }
    }
    h
}
pub static mut TeamTypes_13: std::cell::LazyCell<TeamTypeHeap> =
    std::cell::LazyCell::new(|| cnc_tt_heap_init());
pub static mut Triggers_14: std::cell::LazyCell<TriggerHeap> =
    std::cell::LazyCell::new(|| TriggerHeap::default());
pub static mut Teams_15: std::cell::LazyCell<TeamHeap> =
    std::cell::LazyCell::new(|| TeamHeap::default());
pub static mut ShapeBufferSize_4: std::cell::LazyCell<i64> = std::cell::LazyCell::new(|| 32768);
pub static mut ScenarioInit_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Number_3: std::cell::LazyCell<[u8; 60]> = std::cell::LazyCell::new(|| [0; 60]);
impl TeamTypeHeap {
    pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        for i in 0..60 { if !(*this).Active[i] { (*this).Active[i] = true; return (*this).Slots[i] as *mut c_void; } }
        std::ptr::null_mut()
    }
    pub unsafe fn Free(this: *mut Self, p: *mut TeamTypeClass) -> i32 {
        let id = TeamTypeHeap::ID(this as *const Self, p);
        if id >= 0 { (*this).Active[id as usize] = false; }
        0
    }
    pub unsafe fn Free_All(this: *mut Self) {
        for i in 0..60 { (*this).Active[i] = false; }
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        let mut n = 0; for i in 0..60 { if (*this).Active[i] { n += 1; } } n
    }
    pub unsafe fn Ptr(this: *const Self, index: i32) -> *mut TeamTypeClass {
        let mut n = -1;
        for i in 0..60 { if (*this).Active[i] { n += 1; if n == index { return (*this).Slots[i]; } } }
        std::ptr::null_mut()
    }
    pub unsafe fn ID(this: *const Self, p: *const TeamTypeClass) -> i32 {
        for i in 0..60 { if (*this).Slots[i] as *const TeamTypeClass == p { return i as i32; } }
        -1
    }
}
impl TeamTypeClass {
    /// Shipped default ctor (TEAMTYPE.CPP:122), dropped by cpp2rust.
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).IsRoundAbout = 0; (*this).IsLearning = 0;
        (*this).IsSuicide = 0; (*this).IsAutocreate = 0; (*this).IsMercenary = 0;
        (*this).IsPrebuilt = 0; (*this).IsReinforcable = 0; (*this).IsTransient = 0;
        (*this).RecruitPriority = 0; (*this).InitNum = 0; (*this).MaxAllowed = 0;
        (*this).Fear = 0; (*this).House = HousesType_HOUSE_NONE; (*this).MissionCount = 0;
        (*this).ClassCount = 0;
        for i in 0..5 { (*this).Class[i] = std::ptr::null(); (*this).DesiredNum[i] = 0; }
        for i in 0..9 { (*this).IniName[i] = 0; }
        (*this).IsPrebuilt = 1;
        (*this).IsReinforcable = 1;
        (*this).RecruitPriority = 7;
        (*this).IniName[0] = '\0' as c_char;
    }
}
impl TeamClass {
    pub unsafe fn construct_1(this: *mut Self, cls: *const TeamTypeClass, house: *mut HouseClass) {
        (*this).Class = cls; (*this).House = house;
        CNC_TEAM_REC_A[CNC_TEAM_REC_N] = this as *mut c_void;
        CNC_TEAM_REC_B[CNC_TEAM_REC_N] = cls as *mut c_void;
        if CNC_TEAM_REC_N < 63 { CNC_TEAM_REC_N += 1; }
    }
}
pub static mut CNC_TEAM_REC_A: [*mut c_void; 64] = [std::ptr::null_mut(); 64];
pub static mut CNC_TEAM_REC_B: [*mut c_void; 64] = [std::ptr::null_mut(); 64];
pub static mut CNC_TEAM_REC_N: usize = 0;
// strtok (C semantics, static state)
pub static mut CNC_STRTOK_SAVE: *mut c_char = std::ptr::null_mut();
pub unsafe fn strtok_17(mut s: *mut c_char, delim: *const c_char) -> *mut c_char {
    if s.is_null() { s = CNC_STRTOK_SAVE; }
    if s.is_null() || (*s) == 0 { CNC_STRTOK_SAVE = std::ptr::null_mut(); return std::ptr::null_mut(); }
    let start = s;
    while (*s) != 0 && !std::ffi::CStr::from_ptr(delim).to_bytes().contains(&((*s) as u8)) { s = s.add(1); }
    if (*s) != 0 {
        *s = 0;
        CNC_STRTOK_SAVE = s.add(1);
    } else { CNC_STRTOK_SAVE = s; }
    start
}
pub unsafe fn cnc_strcat(dst: *mut c_char, src: *const c_char) -> *mut c_char {
    let mut d = dst; while (*d) != 0 { d = d.add(1); }
    let mut s = src; while (*s) != 0 { *d = *s; d = d.add(1); s = s.add(1); }
    *d = 0; dst
}
// INI profile store
pub struct CncIniEntry { pub Section: [c_char; 32], pub Entry: [c_char; 64], pub Value: [c_char; 512], pub Used: bool }
pub static mut CNC_INI_STORE: std::cell::LazyCell<[CncIniEntry; 128]> = std::cell::LazyCell::new(|| {
    [const { CncIniEntry { Section: [0; 32], Entry: [0; 64], Value: [0; 512], Used: false } }; 128]
});
unsafe fn cnc_ini_copy(dst: *mut c_char, cap: usize, src: *const c_char) {
    let mut i = 0;
    if !src.is_null() { while i + 1 < cap && (*src.add(i)) != 0 { *dst.add(i) = *src.add(i); i += 1; } }
    *dst.add(i) = 0;
}
unsafe fn cnc_ini_eq(a: *const c_char, b: *const c_char) -> bool {
    cnc_stricmp_pub(a, b) == 0
}
pub unsafe fn cnc_stricmp_pub(a: *const c_char, b: *const c_char) -> i32 {
    if a.is_null() || b.is_null() { return if a == b { 0 } else if a.is_null() { -1 } else { 1 }; }
    let mut i = 0;
    loop {
        let ca = (*a.add(i) as u8).to_ascii_lowercase() as i32;
        let cb = (*b.add(i) as u8).to_ascii_lowercase() as i32;
        if ca != cb { return ca - cb; }
        if ca == 0 { return 0; }
        i += 1;
    }
}
unsafe fn cnc_ini_find(section: *const c_char, entry: *const c_char) -> i32 {
    let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
    for i in 0..128 {
        if store[i].Used && cnc_ini_eq(store[i].Section.as_ptr(), section) && cnc_ini_eq(store[i].Entry.as_ptr(), entry) { return i as i32; }
    }
    -1
}
pub unsafe fn CNC_INI_Set(section: *const c_char, entry: *const c_char, value: *const c_char) {
    let mut idx = cnc_ini_find(section, entry);
    let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
    if idx < 0 { for j in 0..128 { if !store[j].Used { idx = j as i32; break; } } }
    if idx < 0 { return; }
    let e = &mut store[idx as usize];
    e.Used = true;
    cnc_ini_copy(e.Section.as_mut_ptr(), 32, section);
    cnc_ini_copy(e.Entry.as_mut_ptr(), 64, entry);
    cnc_ini_copy(e.Value.as_mut_ptr(), 512, value);
}
pub unsafe fn WWGetPrivateProfileString_16(section: *const c_char, entry: *const c_char, def: *const c_char, retbuffer: *mut c_char, retlen: i32, _profile: *mut c_char) -> *mut c_char {
    let cap = retlen as usize;
    if entry.is_null() {
        let mut pos = 0usize;
        let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
        for i in 0..128 {
            if store[i].Used && cnc_ini_eq(store[i].Section.as_ptr(), section) {
                let name = store[i].Entry.as_ptr();
                let mut len = 0; while (*name.add(len)) != 0 { len += 1; }
                if pos + len + 1 < cap { cnc_ini_copy(retbuffer.add(pos), cap - pos, name); pos += len + 1; }
            }
        }
        if pos < cap { *retbuffer.add(pos) = 0; }
        return retbuffer;
    }
    let idx = cnc_ini_find(section, entry);
    let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
    let v = if idx >= 0 { store[idx as usize].Value.as_ptr() } else if !def.is_null() { def } else { std::ptr::null() };
    cnc_ini_copy(retbuffer, cap, v);
    retbuffer
}
pub unsafe fn WWWritePrivateProfileString_19(section: *const c_char, entry: *const c_char, string: *const c_char, _profile: *mut c_char) -> bool {
    let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
    if entry.is_null() {
        for i in 0..128 { if store[i].Used && cnc_ini_eq(store[i].Section.as_ptr(), section) { store[i].Used = false; } }
        return true;
    }
    if string.is_null() {
        let idx = cnc_ini_find(section, entry);
        if idx >= 0 { store[idx as usize].Used = false; }
        return true;
    }
    CNC_INI_Set(section, entry, string);
    true
}
// type tables
fn cnc_mk_techno(name: &[u8], rtti: RTTIType, itype: i32) -> TechnoTypeClass {
    let mut t = TechnoTypeClass::default();
    let mut i = 0; while i < name.len() && i < 8 { t.IniName[i] = name[i] as c_char; i += 1; }
    t.IRTTI = rtti; t.IType = itype; t
}
pub static mut CNC_INF_TABLE: std::cell::LazyCell<[InfantryTypeClass; 20]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 20] = [b"E1", b"E2", b"E3", b"E4", b"E5", b"E6", b"RAMBO", b"", b"", b"", b"", b"", b"", b"", b"", b"", b"", b"", b"", b""];
    let mut a = [InfantryTypeClass::default(); 20];
    for i in 0..20 { a[i].IniName = cnc_mk_techno(names[i], RTTIType_RTTI_INFANTRYTYPE, i as i32).IniName; a[i].IRTTI = RTTIType_RTTI_INFANTRYTYPE; a[i].IType = i as i32; a[i].Type = i as InfantryType; }
    a
});
pub static mut CNC_UNIT_TABLE: std::cell::LazyCell<[UnitTypeClass; 22]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 22] = [b"HTNK", b"MTNK", b"LTNK", b"STNK", b"FTNK", b"", b"APC", b"MLRS", b"JEEP", b"BUGGY", b"HARV", b"ARTY", b"MSAM", b"HOVR", b"MHQ", b"GBOT", b"MCV", b"BIKE", b"TRIC", b"TREX", b"RAPT", b"STEG"];
    let mut a = [UnitTypeClass::default(); 22];
    for i in 0..22 { a[i].IniName = cnc_mk_techno(names[i], RTTIType_RTTI_UNITTYPE, i as i32).IniName; a[i].IRTTI = RTTIType_RTTI_UNITTYPE; a[i].IType = i as i32; a[i].Type = i as UnitType; }
    a
});
pub static mut CNC_AIR_TABLE: std::cell::LazyCell<[AircraftTypeClass; 5]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 5] = [b"TRAN", b"A10", b"HELI", b"C17", b"ORCA"];
    let mut a = [AircraftTypeClass::default(); 5];
    for i in 0..5 { a[i].IniName = cnc_mk_techno(names[i], RTTIType_RTTI_AIRCRAFTTYPE, i as i32).IniName; a[i].IRTTI = RTTIType_RTTI_AIRCRAFTTYPE; a[i].IType = i as i32; a[i].Type = i as AircraftType; }
    a
});
impl InfantryTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> InfantryType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INF_TABLE);
            for i in 0..20 { if cnc_stricmp_pub(t[i].IniName.as_ptr(), name) == 0 { return i as InfantryType; } }
        }
        InfantryType_INFANTRY_NONE
    }
    pub unsafe fn As_Reference(t: InfantryType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INF_TABLE);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
impl UnitTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> UnitType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UNIT_TABLE);
            for i in 0..22 { if cnc_stricmp_pub(t[i].IniName.as_ptr(), name) == 0 { return i as UnitType; } }
        }
        UnitType_UNIT_NONE
    }
    pub unsafe fn As_Reference(t: UnitType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UNIT_TABLE);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
impl AircraftTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> AircraftType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AIR_TABLE);
            for i in 0..5 { if cnc_stricmp_pub(t[i].IniName.as_ptr(), name) == 0 { return i as AircraftType; } }
        }
        AircraftType_AIRCRAFT_NONE
    }
    pub unsafe fn As_Reference(t: AircraftType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AIR_TABLE);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
pub static mut CNC_HOUSE_TYPES: std::cell::LazyCell<[HouseTypeClass; 10]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 10] = [b"GoodGuy\0", b"BadGuy\0", b"Neutral\0", b"Special\0", b"Multi1\0", b"Multi2\0", b"Multi3\0", b"Multi4\0", b"Multi5\0", b"Multi6\0"];
    let mut a = [HouseTypeClass::default(); 10];
    for i in 0..10 { a[i].House = i as HousesType; a[i].IniName = names[i].as_ptr() as *const c_char; }
    a
});
pub static mut CNC_HOUSE_OBJS: std::cell::LazyCell<[HouseClass; 10]> = std::cell::LazyCell::new(|| [HouseClass::default(); 10]);
impl HouseTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> HousesType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_TYPES);
            for i in 0..10 { if cnc_stricmp_pub(t[i].IniName, name) == 0 { return i as HousesType; } }
        }
        HousesType_HOUSE_NONE
    }
    pub unsafe fn As_Reference(h: HousesType) -> *const HouseTypeClass {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_TYPES);
        &raw const t[h as usize]
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(h: HousesType) -> *mut HouseClass {
        let objs = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_OBJS);
        let types = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_TYPES);
        if (h as i32) < 0 || (h as i32) >= 10 { return std::ptr::null_mut(); }
        objs[h as usize].Class = &raw const types[h as usize];
        &raw mut objs[h as usize]
    }
}
