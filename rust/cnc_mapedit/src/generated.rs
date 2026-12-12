use std::ffi::{c_char, c_void};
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
pub type MissionType = c_char;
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
pub type PlayerColorType = c_char;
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
pub type HousesType = c_char;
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
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Idx: i32,
    pub FlagHome: i32,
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
pub struct HouseTypeClass {
    pub IniName: [c_char; 24],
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
pub struct ObjectTypeClass {
    pub RTTI_: i32,
    pub Occupy: [i16; 16],
    pub FullNameBuf: [c_char; 32],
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
pub unsafe fn Occupy_List(this: *const Self) -> *const i16 {
        (*record_28_get_mut())
            .OccupyListCalls
            .postfix_inc();
        return ((*this).Occupy).as_ptr();
    }
pub unsafe fn Full_Name(this: *const Self) -> *const c_char {
        (*record_28_get_mut())
            .FullNameCalls
            .postfix_inc();
        return ((*this).FullNameBuf).as_ptr();
    }
pub unsafe fn Display(
        this: *const Self,
        mut x: i32,
        mut y: i32,
        mut window: i32,
        mut house: HousesType,
    ) {
        (*record_28_get_mut())
            .DisplayCalls
            .postfix_inc();
        (*record_28_get_mut()).LastDisplayX = x;
        (*record_28_get_mut()).LastDisplayY = y;
        (*record_28_get_mut()).LastDisplayWindow = window;
        (*record_28_get_mut()).LastDisplayHouse =
            (house as i32);
    }
pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        (*record_28_get_mut())
            .CreateOneOfCalls
            .postfix_inc();
        (*record_28_get_mut()).LastCreateHouse =
            if !(house).is_null() {
                (*house).Idx
            } else {
                -1_i32
            };
        if ((*this).CreateFail != 0) {
            return std::ptr::null_mut();
        }
        let mut obj: *mut BuildingClass = {
            let mut __p: *mut BuildingClass = Box::leak(Box::new(std::mem::zeroed()));

            __p
        };
        let mut t: i32 = (((*this).TemplateIdx) & (7));
        (*obj).Idx =
            (*PooledObjects_58_get_mut())[(t) as usize].Idx;
        (*obj).TemplateIdx = (*this).TemplateIdx;
        (*obj).IsTechnoFlag = (*PooledObjects_58_get_mut())
            [(t) as usize]
            .IsTechnoFlag;
        (*obj).IsInfantryFlag = (*PooledObjects_58_get_mut())
            [(t) as usize]
            .IsInfantryFlag;
        (*obj).Coord =
            (*PooledObjects_58_get_mut())[(t) as usize].Coord;
        (*obj).OwnerHouse = (*PooledObjects_58_get_mut())
            [(t) as usize]
            .OwnerHouse;
        (*obj).UnlimboResult = (*PooledObjects_58_get_mut())
            [(t) as usize]
            .UnlimboResult;
        (*obj).PrimaryFacing = (*(&raw mut (*PooledObjects_58_get_mut())[(t) as usize] as *mut TechnoClass))
            .PrimaryFacing;
        (*obj).RTTI_ =
            (*PooledObjects_58_get_mut())[(t) as usize].RTTI_;
        (*obj).Strength = (*PooledObjects_58_get_mut())
            [(t) as usize]
            .Strength;
        (*obj).Mission = (*PooledObjects_58_get_mut())
            [(t) as usize]
            .Mission;
        (*obj).HealthRatio = (*PooledObjects_58_get_mut())
            [(t) as usize]
            .HealthRatio;
        (*obj).TargetVal = (*PooledObjects_58_get_mut())
            [(t) as usize]
            .TargetVal;
        (*obj).TypePtr = (*PooledObjects_58_get_mut())
            [(t) as usize]
            .TypePtr;
        (*obj).Trigger = (*PooledObjects_58_get_mut())
            [(t) as usize]
            .Trigger;
        (*obj).IsAllowedToSell = (*PooledObjects_58_get_mut())
            [(t) as usize]
            .IsAllowedToSell;
        (*obj).IsToRebuild = (*PooledObjects_58_get_mut())
            [(t) as usize]
            .IsToRebuild;
        (*obj).Class =
            (*PooledObjects_58_get_mut())[(t) as usize].Class;
        (unsafe {
            let ___dest: *mut c_char = (*obj).FullNameBuf.as_mut_ptr();
            let ___src: *const c_char =
                ((*PooledObjects_58_get_mut())[(t) as usize]
                    .FullNameBuf
                    .as_mut_ptr())
                .cast_const();
            cnc_strcpy(___dest, ___src)
        });
        return (obj as *mut ObjectClass);
    }
pub unsafe fn Prep_For_Add_Category(mut category: i32) {
        (*record_28_get_mut()).PrepForAddCalls
            [(category) as usize]
            .postfix_inc();
        let mut count: i32 = (*record_28_get_mut()).TypeCounts
            [(category) as usize];
        if !(*ActiveEditor_53_get_mut()).is_null() {
            (*(*ActiveEditor_53_get_mut())).NumType
                [(category) as usize] = count;
            {
                let mut k: i32 = 0;
                'loop_: while ((k) < (count)) {
                    'for_body: {
                        let mut idx: i32 =
                            (*(*ActiveEditor_53_get_mut()))
                                .ObjCount;
                        if ((idx) >= (0)) && ((idx) < (64)) {
                            (*(*ActiveEditor_53_get_mut()))
                                .Objects[(idx) as usize] = (&raw const (*ObjectTable_56_get_mut())[(*ObjectCursor_65_get_mut()) as usize] as *const ObjectTypeClass);
                            (*(*ActiveEditor_53_get_mut()))
                                .ObjCount
                                .postfix_inc();
                        }
                        (*ObjectCursor_65_get_mut())
                            .postfix_inc();
                    }
                    k.postfix_inc();
                }
            }
        }
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TemplateTypeClass {
    pub RTTI_: i32,
    pub Occupy: [i16; 16],
    pub FullNameBuf: [c_char; 32],
    pub Type: i32,
    pub Width: i32,
    pub IsTiberium: bool,
    pub CreateFail: i32,
    pub TemplateIdx: i32,
    pub OwnableMask: i32,
}
impl TemplateTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(0) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayTypeClass {
    pub RTTI_: i32,
    pub Occupy: [i16; 16],
    pub FullNameBuf: [c_char; 32],
    pub Type: i32,
    pub Width: i32,
    pub IsTiberium: bool,
    pub CreateFail: i32,
    pub TemplateIdx: i32,
    pub OwnableMask: i32,
}
impl OverlayTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(1) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SmudgeTypeClass {
    pub RTTI_: i32,
    pub Occupy: [i16; 16],
    pub FullNameBuf: [c_char; 32],
    pub Type: i32,
    pub Width: i32,
    pub IsTiberium: bool,
    pub CreateFail: i32,
    pub TemplateIdx: i32,
    pub OwnableMask: i32,
}
impl SmudgeTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(2) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TerrainTypeClass {
    pub RTTI_: i32,
    pub Occupy: [i16; 16],
    pub FullNameBuf: [c_char; 32],
    pub Type: i32,
    pub Width: i32,
    pub IsTiberium: bool,
    pub CreateFail: i32,
    pub TemplateIdx: i32,
    pub OwnableMask: i32,
}
impl TerrainTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(3) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitTypeClass {
    pub RTTI_: i32,
    pub Occupy: [i16; 16],
    pub FullNameBuf: [c_char; 32],
    pub Type: i32,
    pub Width: i32,
    pub IsTiberium: bool,
    pub CreateFail: i32,
    pub TemplateIdx: i32,
    pub OwnableMask: i32,
}
impl UnitTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(4) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryTypeClass {
    pub RTTI_: i32,
    pub Occupy: [i16; 16],
    pub FullNameBuf: [c_char; 32],
    pub Type: i32,
    pub Width: i32,
    pub IsTiberium: bool,
    pub CreateFail: i32,
    pub TemplateIdx: i32,
    pub OwnableMask: i32,
}
impl InfantryTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(5) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VesselTypeClass {
    pub RTTI_: i32,
    pub Occupy: [i16; 16],
    pub FullNameBuf: [c_char; 32],
    pub Type: i32,
    pub Width: i32,
    pub IsTiberium: bool,
    pub CreateFail: i32,
    pub TemplateIdx: i32,
    pub OwnableMask: i32,
}
impl VesselTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(6) });
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingTypeClass {
    pub RTTI_: i32,
    pub Occupy: [i16; 16],
    pub FullNameBuf: [c_char; 32],
    pub Type: i32,
    pub Width: i32,
    pub IsTiberium: bool,
    pub CreateFail: i32,
    pub TemplateIdx: i32,
    pub OwnableMask: i32,
    pub Level: i32,
}
impl BuildingTypeClass {
pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(7) });
    }
pub unsafe fn As_Reference(mut type_: i32) -> *mut BuildingTypeClass {
        let mut idx: i32 = ((type_) & (7));
        return &mut ((*BldgRefTable_57_get_mut())
            [(idx) as usize]);
    }
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypeClass {
    pub RTTI_: i32,
    pub Occupy: [i16; 16],
    pub FullNameBuf: [c_char; 32],
    pub Type: i32,
    pub Width: i32,
    pub IsTiberium: bool,
    pub CreateFail: i32,
    pub TemplateIdx: i32,
    pub OwnableMask: i32,
}
impl AircraftTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(8) });
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerClass {
    pub Idx: i32,
    pub Attaches: i32,
}
impl TriggerClass {
pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (true);
    }
pub unsafe fn Attaches_To(this: *mut Self) -> AttachType {
        (*record_28_get_mut())
            .AttachCalls
            .postfix_inc();
        return (((*this).Attaches) as AttachType);
    }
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
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for TriggerRef {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerRef = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub RTTI_: i32,
    pub Occupy: [i16; 16],
    pub FullNameBuf: [c_char; 32],
    pub Type: i32,
    pub Width: i32,
    pub IsTiberium: bool,
    pub CreateFail: i32,
    pub TemplateIdx: i32,
    pub OwnableMask: i32,
    pub IsTurretEquipped: bool,
    pub MaxStrength: i32,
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
#[derive(Clone)]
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
    pub FullNameBuf: [c_char; 32],
}
impl Drop for ObjectClass {
    fn drop(&mut self) {
        unsafe {
            (*record_28_get_mut()).ObjectDeleteCalls += 1;
            (*record_28_get_mut()).LastDeletedTemplate = self.TemplateIdx;
        }
    }
}
impl Drop for TechnoClass {
    fn drop(&mut self) {
        unsafe {
            (*record_28_get_mut()).ObjectDeleteCalls += 1;
            (*record_28_get_mut()).LastDeletedTemplate = self.TemplateIdx;
        }
    }
}
impl Drop for BuildingClass {
    fn drop(&mut self) {
        unsafe {
            (*record_28_get_mut()).ObjectDeleteCalls += 1;
            (*record_28_get_mut()).LastDeletedTemplate = self.TemplateIdx;
        }
    }
}
impl Drop for InfantryClass {
    fn drop(&mut self) {
        unsafe {
            (*record_28_get_mut()).ObjectDeleteCalls += 1;
            (*record_28_get_mut()).LastDeletedTemplate = self.TemplateIdx;
        }
    }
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
pub unsafe fn Full_Name(this: *const Self) -> *const c_char {
        return ((*this).FullNameBuf).as_ptr();
    }
pub unsafe fn Mark(this: *mut Self, mut mark: i32) -> i32 {
        (*record_28_get_mut())
            .MarkCalls
            .postfix_inc();
        (*record_28_get_mut()).LastMark = mark;
        (*record_28_get_mut()).LastMarkIdx = (*this).Idx;
        return (0);
    }
pub unsafe fn Can_Enter_Cell(this: *mut Self, mut cell: i32) -> i32 {
        (*record_28_get_mut())
            .CanEnterCalls
            .postfix_inc();
        (*record_28_get_mut()).LastCanEnterCell = cell;
        return ((*record_28_get_mut()).CanEnterResult);
    }
pub unsafe fn Unlimbo(this: *mut Self, mut coord: i32) -> bool {
        (*record_28_get_mut())
            .UnlimboCalls
            .postfix_inc();
        (*record_28_get_mut()).LastUnlimboCoord =
            ((coord as i64) as i32);
        (*record_28_get_mut()).UnlimboScenarioInit =
            (*ScenarioInit_33_get_mut());
        return (((*this).UnlimboResult) != (0));
    }
pub unsafe fn Select(this: *mut Self) {
        (*record_28_get_mut())
            .SelectCalls
            .postfix_inc();
        (*record_28_get_mut()).LastSelectedIdx = (*this).Idx;
        (unsafe {
            SelectedObjectsType::Add(
                &raw mut (*CurrentObject_50_get_mut()),
                this,
            )
        });
    }
pub unsafe fn Class_Of(this: *mut Self) -> *mut TechnoTypeClass {
        return if !((*this).TypePtr).is_null() {
            (&mut (*(*this).TypePtr) as *mut TechnoTypeClass)
        } else {
            (&raw mut (*DummyTechnoType_68_get_mut())
                as *mut TechnoTypeClass)
        };
    }
pub unsafe fn Unselect(this: *mut Self) {
        (*record_28_get_mut())
            .UnselectCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    SelectedObjectsType::Count(
                        &raw const (*CurrentObject_50_get_mut()),
                    )
                }))
            {
                'for_body: {
                    if (((*CurrentObject_50_get_mut()).Items
                        [(i) as usize])
                        == (this))
                    {
                        {
                            let mut k: i32 = i;
                            'loop__2: while (((k) + (1))
                                < (unsafe {
                                    SelectedObjectsType::Count(
                                        &raw const (*CurrentObject_50_get_mut()),
                                    )
                                }))
                            {
                                'for_body_2: {
                                    (*CurrentObject_50_get_mut())
                                    .Items[(k) as usize] = (*CurrentObject_50_get_mut())
                                    .Items[((k) + (1)) as usize];
                                }
                                k.postfix_inc();
                            }
                        }
                        (*CurrentObject_50_get_mut())
                            .Count_
                            .postfix_dec();
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Move(this: *mut Self, mut dir: i32) {
        (*record_28_get_mut()).LastMoveFacing = (dir as i32);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for FacingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FacingClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = std::mem::zeroed();

                __v
            }
        }
    }
}
pub unsafe fn operator_mul_21(mut a: i32, b: *const fixed) -> fixed {
    let mut r: fixed = std::mem::zeroed();
    r.Raw = (((a as i64) * ((*b).Raw as i64)) as i32);
    return (r);
}
pub unsafe fn operator_mul_22(a: *const fixed, mut b: i32) -> fixed {
    let mut r: fixed = std::mem::zeroed();
    r.Raw = ((((*a).Raw as i64) * (b as i64)) as i32);
    return (r);
}
#[repr(C)]
#[derive(Clone)]
pub struct TechnoClass {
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
    pub FullNameBuf: [c_char; 32],
    pub House: *mut HouseClass,
    pub IsOwnedByPlayer: bool,
    pub PrimaryFacing: FacingClass,
}
impl TechnoClass {
    pub unsafe fn Set_Mission(this: *mut Self, mut mission: i32) {
        (*this).Mission = mission;
    }
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct BuildingClass {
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
    pub FullNameBuf: [c_char; 32],
    pub House: *mut HouseClass,
    pub IsOwnedByPlayer: bool,
    pub PrimaryFacing: FacingClass,
    pub IsAllowedToSell: bool,
    pub IsToRebuild: bool,
    pub Class: *mut BuildingTypeClass,
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone, Default)]
pub struct InfantryClass {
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
    pub FullNameBuf: [c_char; 32],
    pub House: *mut HouseClass,
    pub IsOwnedByPlayer: bool,
    pub PrimaryFacing: FacingClass,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitClass {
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
    pub FullNameBuf: [c_char; 32],
    pub House: *mut HouseClass,
    pub IsOwnedByPlayer: bool,
    pub PrimaryFacing: FacingClass,
    pub SecondaryFacing: FacingClass,
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
pub unsafe fn Cell_Occupier(this: *mut Self) -> *mut ObjectClass {
        (*record_28_get_mut())
            .CellOccupierCalls
            .postfix_inc();
        return ((*this).Occupier);
    }
pub unsafe fn Recalc_Attributes(this: *mut Self) {
        (*record_28_get_mut())
            .RecalcCalls
            .postfix_inc();
    }
pub unsafe fn Wall_Update(this: *mut Self) {
        (*record_28_get_mut())
            .WallUpdateCalls
            .postfix_inc();
    }
pub unsafe fn Concrete_Calc(this: *mut Self) {
        (*record_28_get_mut())
            .ConcreteCalcCalls
            .postfix_inc();
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for BaseNodeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseNodeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_BaseNodeClass_ {
    Items: [BaseNodeClass; 64],
    ActiveCount: i32,
}
impl DynamicVectorClass_BaseNodeClass_ {
pub unsafe fn Add(this: *mut Self, mut object: *const BaseNodeClass) -> i32 {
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
pub unsafe fn Delete(this: *mut Self, mut object: *const BaseNodeClass) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ActiveCount)) {
                'for_body: {
                    if (unsafe {
                        (((*this).Items[(i) as usize].Type == (*(object)).Type) && ((*this).Items[(i) as usize].Cell == (*(object)).Cell) && ((*this).Items[(i) as usize].Building == (*(object)).Building))
                    }) {
                        {
                            let mut k: i32 = i;
                            'loop__3: while (((k) + (1)) < ((*this).ActiveCount)) {
                                'for_body_3: {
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
impl Default for DynamicVectorClass_BaseNodeClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_BaseNodeClass_ =
                    std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BaseClass {
    pub Nodes: DynamicVectorClass_BaseNodeClass_,
    pub House: HousesType,
}
impl Default for BaseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScenarioClass {
    pub Percent: i32,
    pub Waypoint: [i32; 10],
    pub CarryOverMoney: i32,
    pub ScenarioName: [c_char; 64],
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RemapControlType {
    pub Bright: i32,
    pub Shadow: i32,
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RemapControlType = std::mem::zeroed();

                __v
            }
        }
    }
}
pub type anon_26 = u32;
pub const anon_26_LEFTPRESS: anon_26 = 1;
pub const anon_26_LEFTRELEASE: anon_26 = 2;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GadgetClass {
    pub Id: i32,
    pub OnOff: i32,
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ControlClass {
    pub Id: i32,
    pub OnOff: i32,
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
pub unsafe fn Add_Tail(this: *mut Self, control: *mut ControlClass) {
        (*record_28_get_mut())
            .AddTailCalls
            .postfix_inc();
        (*this).Next = (control);
    }
pub unsafe fn Draw_All(this: *mut Self) {
        (*record_28_get_mut())
            .DrawAllCalls
            .postfix_inc();
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .InputCalls
            .postfix_inc();
        if (((*record_28_get_mut()).InputPos)
            < ((*record_28_get_mut()).InputLen))
        {
            return ((*record_28_get_mut()).InputQueue
                [((*record_28_get_mut())
                    .InputPos
                    .postfix_inc()) as usize]);
        }
        return (258);
    }
pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        (*record_28_get_mut())
            .ControlFlagRedrawCalls
            .postfix_inc();
    }
}
impl Default for ControlClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ControlClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextButtonClass {
    pub Id: i32,
    pub OnOff: i32,
    pub Next: *mut ControlClass,
}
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
        (*record_28_get_mut())
            .TextButtonCtorCalls
            .postfix_inc();
        (*this).Id = id;
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut id: i32,
        mut text: *const c_char,
        mut flags: TextPrintType,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*record_28_get_mut())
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
        (*record_28_get_mut())
            .TextButtonCtorCalls
            .postfix_inc();
        (*this).Id = id;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ListClass {
    pub Id: i32,
    pub OnOff: i32,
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
        mut up: *const c_void,
        mut down: *const c_void,
    ) {
        (&raw mut (*this).CurrentIndex).write(0_i32);
        (&raw mut (*this).SelectedIndex).write(0_i32);
        (*record_28_get_mut())
            .ListCtorCalls
            .postfix_inc();
        (*this).Id = id;
        (*this).CurrentIndex = 0;
        (*this).SelectedIndex = 0;
    }
pub unsafe fn Set_Selected_Index(this: *mut Self, mut idx: i32) {
        (*this).SelectedIndex = idx;
    }
pub unsafe fn Add_Item(this: *mut Self, mut text: *const c_char) {
        (*record_28_get_mut())
            .ListAddItemCalls
            .postfix_inc();
    }
pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        return ((*record_28_get_mut()).ListCurrentIndex);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicBufferClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicPageClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct KeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
impl Default for KeyboardClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: KeyboardClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWMessageBox {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCINIClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PaletteClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionStubClass {
    pub Type: i32,
}
impl Default for SessionStubClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionStubClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TickCountClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GaugeClass {
    pub Id: i32,
    pub OnOff: i32,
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
pub unsafe fn Set_Maximum(this: *mut Self, mut max: i32) {
        (*this).Maximum = max;
    }
pub unsafe fn Set_Value(this: *mut Self, mut value: i32) {
        (*record_28_get_mut())
            .GaugeSetValueCalls
            .postfix_inc();
        (*record_28_get_mut()).LastGaugeValue = value;
        (*this).Value = value;
    }
}
impl Default for GaugeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GaugeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TriColorGaugeClass {
    pub Id: i32,
    pub OnOff: i32,
    pub Maximum: i32,
    pub Value: i32,
}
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
#[derive(Copy, Clone)]
pub struct Dial8Class {
    pub Id: i32,
    pub OnOff: i32,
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
impl Default for Dial8Class {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Dial8Class = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextLabelClass {
    pub Id: i32,
    pub OnOff: i32,
}
impl TextLabelClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut text: *mut c_char,
        mut x: i32,
        mut y: i32,
        mut scheme: *mut RemapControlType,
        mut flags: TextPrintType,
    ) {
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut text: *const c_char,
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
#[derive(Copy, Clone, Default)]
pub struct EditClass {
    pub Id: i32,
    pub OnOff: i32,
    pub Next: *mut ControlClass,
}
impl EditClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut text: *mut c_char,
        mut maxlen: i32,
        mut flags: TextPrintType,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut mode: i32,
    ) {
        (*record_28_get_mut())
            .EditCtorCalls
            .postfix_inc();
        (*this).Id = id;
    }
pub unsafe fn Set_Focus(this: *mut Self) {
        (*record_28_get_mut())
            .EditSetFocusCalls
            .postfix_inc();
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*record_28_get_mut())
            .ControlFlagRedrawCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MissionClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamTypeClass {
    pub Idx: i32,
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for SelectedObjectsType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SelectedObjectsType = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
        return &mut ((*CellTable_23_get_mut())
            [((cell) & (255)) as usize]);
    }
pub unsafe fn Render(this: *mut Self) {
        (*record_28_get_mut())
            .RenderCalls
            .postfix_inc();
    }
pub unsafe fn Set_Cursor_Pos_4(this: *mut Self) {
        (*record_28_get_mut())
            .SetCursorPosCalls
            .postfix_inc();
    }
pub unsafe fn Set_Cursor_Shape(this: *mut Self, mut shape: *const i16) {
        (*record_28_get_mut())
            .SetCursorShapeCalls
            .postfix_inc();
        (*record_28_get_mut()).LastCursorShapeNull =
            if !(shape).is_null() { 0 } else { 1 };
        (*record_28_get_mut()).LastCursorShapeFirst =
            if !(shape).is_null() {
                ((*shape.offset((0) as isize)) as i32)
            } else {
                -99_i32
            };
    }
pub unsafe fn Overpass(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .OverpassCalls
            .postfix_inc();
        return ((*record_28_get_mut()).OverpassValue);
    }
pub unsafe fn One_Time(&mut self) {
        (*record_28_get_mut())
            .MouseOneTimeCalls
            .postfix_inc();
    }
pub unsafe fn Init_IO(&mut self) {
        (*record_28_get_mut())
            .MouseInitIOCalls
            .postfix_inc();
    }
pub unsafe fn AI(&mut self, mut input: *mut i32, mut x: i32, mut y: i32) {
        (*record_28_get_mut())
            .MouseAICalls
            .postfix_inc();
    }
pub unsafe fn Draw_It(&mut self, forced: bool) {
        (*record_28_get_mut())
            .MouseDrawItCalls
            .postfix_inc();
    }
pub unsafe fn Read_INI(&mut self, ini: *mut CCINIClass) {
        (*record_28_get_mut())
            .MouseReadINICalls
            .postfix_inc();
    }
pub unsafe fn Write_INI(&mut self, ini: *mut CCINIClass) {
        (*record_28_get_mut())
            .MouseWriteINICalls
            .postfix_inc();
    }
pub unsafe fn Scroll_Map(&mut self, facing: i32, distance: *mut i32, really: bool) -> bool {
        (*record_28_get_mut())
            .MouseScrollMapCalls
            .postfix_inc();
        return (((*record_28_get_mut())
            .MouseScrollMapResult)
            != (0));
    }
pub unsafe fn Unselect_All(this: *mut Self) {
        (*record_28_get_mut())
            .UnselectAllCalls
            .postfix_inc();
        (unsafe {
            SelectedObjectsType::Clear(
                &raw mut (*CurrentObject_50_get_mut()),
            )
        });
    }
pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: i32) {
        (*record_28_get_mut())
            .SetTacticalCalls
            .postfix_inc();
        (*record_28_get_mut()).LastTacticalCoord =
            (coord as i64);
        (*record_28_get_mut()).DefaultMouseAtTactical =
            (*ScenarioInit_33_get_mut());
        (*this).TacticalCoord = coord;
    }
pub unsafe fn Set_Cursor_Pos_5(this: *mut Self, mut cell: i32) {
        (*record_28_get_mut())
            .SetCursorPosCalls
            .postfix_inc();
        (*record_28_get_mut()).LastCursorPosCell =
            (cell as i32);
    }
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass {}
impl MapClass {
pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut ((*CellTable_23_get_mut())
            [((cell) & (255)) as usize]);
    }
pub unsafe fn Next_Object(this: *mut Self, mut obj: *mut ObjectClass) -> *mut ObjectClass {
        (*record_28_get_mut())
            .NextObjectCalls
            .postfix_inc();
        if (((*record_28_get_mut()).NextObjectIdx) < (0))
            || (((*record_28_get_mut()).NextObjectIdx) >= (8))
        {
            return std::ptr::null_mut();
        }
        return (&raw mut (*PooledObjects_58_get_mut())[((*record_28_get_mut()).NextObjectIdx) as usize] as *mut ObjectClass);
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self, mut redraw: bool) {
        (*record_28_get_mut())
            .MapFlagRedrawCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapEditClass {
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
                TacticalCoord: 0_i32,
                ZoneCell: 0_i32,
                ZoneOffset: 0_i16,
                TacPixelX: 0_i32,
                TacPixelY: 0_i32,
                TacLeptonWidth: 0_i16,
                TacLeptonHeight: 0_i16,
                PendingObjectPtr: std::ptr::null_mut(),
                PendingObject: std::ptr::null(),
                PendingHouse: (0 as c_char),
                TotalValue: 0_i32,
                CurrentCell: 0_i32,
                Objects: [std::ptr::null(); 64],
                ObjCount: 0_i32,
                LastChoice: 0_i32,
                LastHouse: (0 as c_char),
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
#[derive(Copy, Clone)]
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
    pub LastMFCDName: [c_char; 32],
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
    pub LastFancyText: [c_char; 64],
    pub LastFancyFlags: i32,
    pub FillRectCalls: i32,
    pub DrawLineCalls: i32,
    pub GetColorSchemeCalls: i32,
    pub WWMessageBoxCalls: i32,
    pub LastMessageBoxText: [c_char; 64],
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
    pub LastStartScenarioName: [c_char; 64],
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
                LastMFCDName: [(0 as c_char); 32],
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
                LastFancyText: [(0 as c_char); 64],
                LastFancyFlags: 0_i32,
                FillRectCalls: 0_i32,
                DrawLineCalls: 0_i32,
                GetColorSchemeCalls: 0_i32,
                WWMessageBoxCalls: 0_i32,
                LastMessageBoxText: [(0 as c_char); 64],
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
                LastStartScenarioName: [(0 as c_char); 64],
                LastDrawBoxStyle: 0_i32,
                LastWindow: 0_i32,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_28_SyncCell<T>(T);
impl<T> std::ops::Deref for record_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_28_SyncCell<T> {}
unsafe impl<T> Send for record_28_SyncCell<T> {}

unsafe fn __static_init_record_28() -> record_28_SyncCell<MapeditStubRecord> {
    record_28_SyncCell(unsafe {  <MapeditStubRecord>::default()
    })
}

/// The static, initialised exactly once.
pub static record_28: std::sync::OnceLock<record_28_SyncCell<MapeditStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_28_get() -> &'static MapeditStubRecord {
    &record_28.get_or_init(|| unsafe { __static_init_record_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_28_get_mut() -> &'static mut MapeditStubRecord {
    let cell = record_28.get_or_init(|| unsafe { __static_init_record_28() });
    &mut (*(cell as *const record_28_SyncCell<MapeditStubRecord> as *mut record_28_SyncCell<MapeditStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ObjectTable_56_SyncCell<T>(T);
impl<T> std::ops::Deref for ObjectTable_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ObjectTable_56_SyncCell<T> {}
unsafe impl<T> Send for ObjectTable_56_SyncCell<T> {}

unsafe fn __static_init_ObjectTable_56() -> ObjectTable_56_SyncCell<[TemplateTypeClass; 64]> {
    ObjectTable_56_SyncCell(unsafe {  [<TemplateTypeClass>::default(); 64]
    })
}

/// The static, initialised exactly once.
pub static ObjectTable_56: std::sync::OnceLock<ObjectTable_56_SyncCell<[TemplateTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ObjectTable_56_get() -> &'static [TemplateTypeClass; 64] {
    &ObjectTable_56.get_or_init(|| unsafe { __static_init_ObjectTable_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ObjectTable_56_get_mut() -> &'static mut [TemplateTypeClass; 64] {
    let cell = ObjectTable_56.get_or_init(|| unsafe { __static_init_ObjectTable_56() });
    &mut (*(cell as *const ObjectTable_56_SyncCell<[TemplateTypeClass; 64]> as *mut ObjectTable_56_SyncCell<[TemplateTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BldgRefTable_57_SyncCell<T>(T);
impl<T> std::ops::Deref for BldgRefTable_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BldgRefTable_57_SyncCell<T> {}
unsafe impl<T> Send for BldgRefTable_57_SyncCell<T> {}

unsafe fn __static_init_BldgRefTable_57() -> BldgRefTable_57_SyncCell<[BuildingTypeClass; 8]> {
    BldgRefTable_57_SyncCell(unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: BuildingTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static BldgRefTable_57: std::sync::OnceLock<BldgRefTable_57_SyncCell<[BuildingTypeClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BldgRefTable_57_get() -> &'static [BuildingTypeClass; 8] {
    &BldgRefTable_57.get_or_init(|| unsafe { __static_init_BldgRefTable_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BldgRefTable_57_get_mut() -> &'static mut [BuildingTypeClass; 8] {
    let cell = BldgRefTable_57.get_or_init(|| unsafe { __static_init_BldgRefTable_57() });
    &mut (*(cell as *const BldgRefTable_57_SyncCell<[BuildingTypeClass; 8]> as *mut BldgRefTable_57_SyncCell<[BuildingTypeClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PooledObjects_58_SyncCell<T>(T);
impl<T> std::ops::Deref for PooledObjects_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PooledObjects_58_SyncCell<T> {}
unsafe impl<T> Send for PooledObjects_58_SyncCell<T> {}

unsafe fn __static_init_PooledObjects_58() -> PooledObjects_58_SyncCell<[BuildingClass; 8]> {
    PooledObjects_58_SyncCell(unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: BuildingClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static PooledObjects_58: std::sync::OnceLock<PooledObjects_58_SyncCell<[BuildingClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PooledObjects_58_get() -> &'static [BuildingClass; 8] {
    &PooledObjects_58.get_or_init(|| unsafe { __static_init_PooledObjects_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PooledObjects_58_get_mut() -> &'static mut [BuildingClass; 8] {
    let cell = PooledObjects_58.get_or_init(|| unsafe { __static_init_PooledObjects_58() });
    &mut (*(cell as *const PooledObjects_58_SyncCell<[BuildingClass; 8]> as *mut PooledObjects_58_SyncCell<[BuildingClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TechnoTypeTable_59_SyncCell<T>(T);
impl<T> std::ops::Deref for TechnoTypeTable_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TechnoTypeTable_59_SyncCell<T> {}
unsafe impl<T> Send for TechnoTypeTable_59_SyncCell<T> {}

unsafe fn __static_init_TechnoTypeTable_59() -> TechnoTypeTable_59_SyncCell<[TechnoTypeClass; 8]> {
    TechnoTypeTable_59_SyncCell(unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TechnoTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static TechnoTypeTable_59: std::sync::OnceLock<TechnoTypeTable_59_SyncCell<[TechnoTypeClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TechnoTypeTable_59_get() -> &'static [TechnoTypeClass; 8] {
    &TechnoTypeTable_59.get_or_init(|| unsafe { __static_init_TechnoTypeTable_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TechnoTypeTable_59_get_mut() -> &'static mut [TechnoTypeClass; 8] {
    let cell = TechnoTypeTable_59.get_or_init(|| unsafe { __static_init_TechnoTypeTable_59() });
    &mut (*(cell as *const TechnoTypeTable_59_SyncCell<[TechnoTypeClass; 8]> as *mut TechnoTypeTable_59_SyncCell<[TechnoTypeClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTable_60_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTable_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTable_60_SyncCell<T> {}
unsafe impl<T> Send for HouseTable_60_SyncCell<T> {}

unsafe fn __static_init_HouseTable_60() -> HouseTable_60_SyncCell<[HouseClass; 32]> {
    HouseTable_60_SyncCell(unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static HouseTable_60: std::sync::OnceLock<HouseTable_60_SyncCell<[HouseClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_60_get() -> &'static [HouseClass; 32] {
    &HouseTable_60.get_or_init(|| unsafe { __static_init_HouseTable_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_60_get_mut() -> &'static mut [HouseClass; 32] {
    let cell = HouseTable_60.get_or_init(|| unsafe { __static_init_HouseTable_60() });
    &mut (*(cell as *const HouseTable_60_SyncCell<[HouseClass; 32]> as *mut HouseTable_60_SyncCell<[HouseClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyboardInstance_61_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyboardInstance_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyboardInstance_61_SyncCell<T> {}
unsafe impl<T> Send for KeyboardInstance_61_SyncCell<T> {}

unsafe fn __static_init_KeyboardInstance_61() -> KeyboardInstance_61_SyncCell<KeyboardClass> {
    KeyboardInstance_61_SyncCell(unsafe {
        {
            let mut __v: KeyboardClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static KeyboardInstance_61: std::sync::OnceLock<KeyboardInstance_61_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_61_get() -> &'static KeyboardClass {
    &KeyboardInstance_61.get_or_init(|| unsafe { __static_init_KeyboardInstance_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_61_get_mut() -> &'static mut KeyboardClass {
    let cell = KeyboardInstance_61.get_or_init(|| unsafe { __static_init_KeyboardInstance_61() });
    &mut (*(cell as *const KeyboardInstance_61_SyncCell<KeyboardClass> as *mut KeyboardInstance_61_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenInstance_62_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenInstance_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenInstance_62_SyncCell<T> {}
unsafe impl<T> Send for SeenInstance_62_SyncCell<T> {}

unsafe fn __static_init_SeenInstance_62() -> SeenInstance_62_SyncCell<GraphicBufferClass> {
    SeenInstance_62_SyncCell(unsafe {  <GraphicBufferClass>::default()
    })
}

/// The static, initialised exactly once.
pub static SeenInstance_62: std::sync::OnceLock<SeenInstance_62_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenInstance_62_get() -> &'static GraphicBufferClass {
    &SeenInstance_62.get_or_init(|| unsafe { __static_init_SeenInstance_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenInstance_62_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenInstance_62.get_or_init(|| unsafe { __static_init_SeenInstance_62() });
    &mut (*(cell as *const SeenInstance_62_SyncCell<GraphicBufferClass> as *mut SeenInstance_62_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPageInstance_63_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPageInstance_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPageInstance_63_SyncCell<T> {}
unsafe impl<T> Send for LogicPageInstance_63_SyncCell<T> {}

unsafe fn __static_init_LogicPageInstance_63() -> LogicPageInstance_63_SyncCell<GraphicPageClass> {
    LogicPageInstance_63_SyncCell(unsafe {  <GraphicPageClass>::default()
    })
}

/// The static, initialised exactly once.
pub static LogicPageInstance_63: std::sync::OnceLock<LogicPageInstance_63_SyncCell<GraphicPageClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_63_get() -> &'static GraphicPageClass {
    &LogicPageInstance_63.get_or_init(|| unsafe { __static_init_LogicPageInstance_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_63_get_mut() -> &'static mut GraphicPageClass {
    let cell = LogicPageInstance_63.get_or_init(|| unsafe { __static_init_LogicPageInstance_63() });
    &mut (*(cell as *const LogicPageInstance_63_SyncCell<GraphicPageClass> as *mut LogicPageInstance_63_SyncCell<GraphicPageClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SchemeInstance_64_SyncCell<T>(T);
impl<T> std::ops::Deref for SchemeInstance_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SchemeInstance_64_SyncCell<T> {}
unsafe impl<T> Send for SchemeInstance_64_SyncCell<T> {}

unsafe fn __static_init_SchemeInstance_64() -> SchemeInstance_64_SyncCell<RemapControlType> {
    SchemeInstance_64_SyncCell(unsafe {
        {
            let mut __v: RemapControlType = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static SchemeInstance_64: std::sync::OnceLock<SchemeInstance_64_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SchemeInstance_64_get() -> &'static RemapControlType {
    &SchemeInstance_64.get_or_init(|| unsafe { __static_init_SchemeInstance_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SchemeInstance_64_get_mut() -> &'static mut RemapControlType {
    let cell = SchemeInstance_64.get_or_init(|| unsafe { __static_init_SchemeInstance_64() });
    &mut (*(cell as *const SchemeInstance_64_SyncCell<RemapControlType> as *mut SchemeInstance_64_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ObjectCursor_65_SyncCell<T>(T);
impl<T> std::ops::Deref for ObjectCursor_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ObjectCursor_65_SyncCell<T> {}
unsafe impl<T> Send for ObjectCursor_65_SyncCell<T> {}

unsafe fn __static_init_ObjectCursor_65() -> ObjectCursor_65_SyncCell<i32> {
    ObjectCursor_65_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ObjectCursor_65: std::sync::OnceLock<ObjectCursor_65_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ObjectCursor_65_get() -> &'static i32 {
    &ObjectCursor_65.get_or_init(|| unsafe { __static_init_ObjectCursor_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ObjectCursor_65_get_mut() -> &'static mut i32 {
    let cell = ObjectCursor_65.get_or_init(|| unsafe { __static_init_ObjectCursor_65() });
    &mut (*(cell as *const ObjectCursor_65_SyncCell<i32> as *mut ObjectCursor_65_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BaseBuiltTable_66_SyncCell<T>(T);
impl<T> std::ops::Deref for BaseBuiltTable_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BaseBuiltTable_66_SyncCell<T> {}
unsafe impl<T> Send for BaseBuiltTable_66_SyncCell<T> {}

unsafe fn __static_init_BaseBuiltTable_66() -> BaseBuiltTable_66_SyncCell<[i32; 16]> {
    BaseBuiltTable_66_SyncCell(unsafe {  [0_i32; 16]
    })
}

/// The static, initialised exactly once.
pub static BaseBuiltTable_66: std::sync::OnceLock<BaseBuiltTable_66_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BaseBuiltTable_66_get() -> &'static [i32; 16] {
    &BaseBuiltTable_66.get_or_init(|| unsafe { __static_init_BaseBuiltTable_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BaseBuiltTable_66_get_mut() -> &'static mut [i32; 16] {
    let cell = BaseBuiltTable_66.get_or_init(|| unsafe { __static_init_BaseBuiltTable_66() });
    &mut (*(cell as *const BaseBuiltTable_66_SyncCell<[i32; 16]> as *mut BaseBuiltTable_66_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_18_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_18_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_18_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_18() -> PlayerPtr_18_SyncCell<*mut HouseClass> {
    PlayerPtr_18_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_18: std::sync::OnceLock<PlayerPtr_18_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_18_get() -> &'static *mut HouseClass {
    &PlayerPtr_18.get_or_init(|| unsafe { __static_init_PlayerPtr_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_18_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_18.get_or_init(|| unsafe { __static_init_PlayerPtr_18() });
    &mut (*(cell as *const PlayerPtr_18_SyncCell<*mut HouseClass> as *mut PlayerPtr_18_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTypeTable_19_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTypeTable_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTypeTable_19_SyncCell<T> {}
unsafe impl<T> Send for HouseTypeTable_19_SyncCell<T> {}

unsafe fn __static_init_HouseTypeTable_19() -> HouseTypeTable_19_SyncCell<[HouseTypeClass; 32]> {
    HouseTypeTable_19_SyncCell(unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static HouseTypeTable_19: std::sync::OnceLock<HouseTypeTable_19_SyncCell<[HouseTypeClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTypeTable_19_get() -> &'static [HouseTypeClass; 32] {
    &HouseTypeTable_19.get_or_init(|| unsafe { __static_init_HouseTypeTable_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTypeTable_19_get_mut() -> &'static mut [HouseTypeClass; 32] {
    let cell = HouseTypeTable_19.get_or_init(|| unsafe { __static_init_HouseTypeTable_19() });
    &mut (*(cell as *const HouseTypeTable_19_SyncCell<[HouseTypeClass; 32]> as *mut HouseTypeTable_19_SyncCell<[HouseTypeClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TriggerTable_20_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerTable_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerTable_20_SyncCell<T> {}
unsafe impl<T> Send for TriggerTable_20_SyncCell<T> {}

unsafe fn __static_init_TriggerTable_20() -> TriggerTable_20_SyncCell<[TriggerClass; 8]> {
    TriggerTable_20_SyncCell(unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TriggerClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static TriggerTable_20: std::sync::OnceLock<TriggerTable_20_SyncCell<[TriggerClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerTable_20_get() -> &'static [TriggerClass; 8] {
    &TriggerTable_20.get_or_init(|| unsafe { __static_init_TriggerTable_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerTable_20_get_mut() -> &'static mut [TriggerClass; 8] {
    let cell = TriggerTable_20.get_or_init(|| unsafe { __static_init_TriggerTable_20() });
    &mut (*(cell as *const TriggerTable_20_SyncCell<[TriggerClass; 8]> as *mut TriggerTable_20_SyncCell<[TriggerClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CellTable_23_SyncCell<T>(T);
impl<T> std::ops::Deref for CellTable_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CellTable_23_SyncCell<T> {}
unsafe impl<T> Send for CellTable_23_SyncCell<T> {}

unsafe fn __static_init_CellTable_23() -> CellTable_23_SyncCell<[CellClass; 256]> {
    CellTable_23_SyncCell(unsafe {
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: CellClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static CellTable_23: std::sync::OnceLock<CellTable_23_SyncCell<[CellClass; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CellTable_23_get() -> &'static [CellClass; 256] {
    &CellTable_23.get_or_init(|| unsafe { __static_init_CellTable_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CellTable_23_get_mut() -> &'static mut [CellClass; 256] {
    let cell = CellTable_23.get_or_init(|| unsafe { __static_init_CellTable_23() });
    &mut (*(cell as *const CellTable_23_SyncCell<[CellClass; 256]> as *mut CellTable_23_SyncCell<[CellClass; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Base_24_SyncCell<T>(T);
impl<T> std::ops::Deref for Base_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Base_24_SyncCell<T> {}
unsafe impl<T> Send for Base_24_SyncCell<T> {}

unsafe fn __static_init_Base_24() -> Base_24_SyncCell<BaseClass> {
    Base_24_SyncCell(unsafe {
    {
        let mut __v: BaseClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Base_24: std::sync::OnceLock<Base_24_SyncCell<BaseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Base_24_get() -> &'static BaseClass {
    &Base_24.get_or_init(|| unsafe { __static_init_Base_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Base_24_get_mut() -> &'static mut BaseClass {
    let cell = Base_24.get_or_init(|| unsafe { __static_init_Base_24() });
    &mut (*(cell as *const Base_24_SyncCell<BaseClass> as *mut Base_24_SyncCell<BaseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scen_25_SyncCell<T>(T);
impl<T> std::ops::Deref for Scen_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scen_25_SyncCell<T> {}
unsafe impl<T> Send for Scen_25_SyncCell<T> {}

unsafe fn __static_init_Scen_25() -> Scen_25_SyncCell<ScenarioClass> {
    Scen_25_SyncCell(unsafe {
    {
        let mut __v: ScenarioClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Scen_25: std::sync::OnceLock<Scen_25_SyncCell<ScenarioClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scen_25_get() -> &'static ScenarioClass {
    &Scen_25.get_or_init(|| unsafe { __static_init_Scen_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scen_25_get_mut() -> &'static mut ScenarioClass {
    let cell = Scen_25.get_or_init(|| unsafe { __static_init_Scen_25() });
    &mut (*(cell as *const Scen_25_SyncCell<ScenarioClass> as *mut Scen_25_SyncCell<ScenarioClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GadgetTable_27_SyncCell<T>(T);
impl<T> std::ops::Deref for GadgetTable_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GadgetTable_27_SyncCell<T> {}
unsafe impl<T> Send for GadgetTable_27_SyncCell<T> {}

unsafe fn __static_init_GadgetTable_27() -> GadgetTable_27_SyncCell<[GadgetClass; 32]> {
    GadgetTable_27_SyncCell(unsafe {
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: GadgetClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static GadgetTable_27: std::sync::OnceLock<GadgetTable_27_SyncCell<[GadgetClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GadgetTable_27_get() -> &'static [GadgetClass; 32] {
    &GadgetTable_27.get_or_init(|| unsafe { __static_init_GadgetTable_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GadgetTable_27_get_mut() -> &'static mut [GadgetClass; 32] {
    let cell = GadgetTable_27.get_or_init(|| unsafe { __static_init_GadgetTable_27() });
    &mut (*(cell as *const GadgetTable_27_SyncCell<[GadgetClass; 32]> as *mut GadgetTable_27_SyncCell<[GadgetClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_29_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_29_SyncCell<T> {}
unsafe impl<T> Send for HidPage_29_SyncCell<T> {}

unsafe fn __static_init_HidPage_29() -> HidPage_29_SyncCell<GraphicBufferClass> {
    HidPage_29_SyncCell(unsafe {  <GraphicBufferClass>::default()
    })
}

/// The static, initialised exactly once.
pub static HidPage_29: std::sync::OnceLock<HidPage_29_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_29_get() -> &'static GraphicBufferClass {
    &HidPage_29.get_or_init(|| unsafe { __static_init_HidPage_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_29_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_29.get_or_init(|| unsafe { __static_init_HidPage_29() });
    &mut (*(cell as *const HidPage_29_SyncCell<GraphicBufferClass> as *mut HidPage_29_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_30_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_30_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_30_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_30() -> SeenBuff_30_SyncCell<*mut GraphicBufferClass> {
    SeenBuff_30_SyncCell(unsafe {
        (&raw mut (*SeenInstance_62_get_mut())
            as *mut GraphicBufferClass)

    })
}

/// The static, initialised exactly once.
pub static SeenBuff_30: std::sync::OnceLock<SeenBuff_30_SyncCell<*mut GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_30_get() -> &'static *mut GraphicBufferClass {
    &SeenBuff_30.get_or_init(|| unsafe { __static_init_SeenBuff_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_30_get_mut() -> &'static mut *mut GraphicBufferClass {
    let cell = SeenBuff_30.get_or_init(|| unsafe { __static_init_SeenBuff_30() });
    &mut (*(cell as *const SeenBuff_30_SyncCell<*mut GraphicBufferClass> as *mut SeenBuff_30_SyncCell<*mut GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_31_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_31_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_31_SyncCell<T> {}

unsafe fn __static_init_LogicPage_31() -> LogicPage_31_SyncCell<*mut GraphicPageClass> {
    LogicPage_31_SyncCell(unsafe {
        (&raw mut (*LogicPageInstance_63_get_mut())
            as *mut GraphicPageClass)

    })
}

/// The static, initialised exactly once.
pub static LogicPage_31: std::sync::OnceLock<LogicPage_31_SyncCell<*mut GraphicPageClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_31_get() -> &'static *mut GraphicPageClass {
    &LogicPage_31.get_or_init(|| unsafe { __static_init_LogicPage_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_31_get_mut() -> &'static mut *mut GraphicPageClass {
    let cell = LogicPage_31.get_or_init(|| unsafe { __static_init_LogicPage_31() });
    &mut (*(cell as *const LogicPage_31_SyncCell<*mut GraphicPageClass> as *mut LogicPage_31_SyncCell<*mut GraphicPageClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_32_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_32_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_32_SyncCell<T> {}

unsafe fn __static_init_Keyboard_32() -> Keyboard_32_SyncCell<*mut KeyboardClass> {
    Keyboard_32_SyncCell(unsafe {
        (&raw mut (*KeyboardInstance_61_get_mut())
            as *mut KeyboardClass)

    })
}

/// The static, initialised exactly once.
pub static Keyboard_32: std::sync::OnceLock<Keyboard_32_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_32_get() -> &'static *mut KeyboardClass {
    &Keyboard_32.get_or_init(|| unsafe { __static_init_Keyboard_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_32_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_32.get_or_init(|| unsafe { __static_init_Keyboard_32() });
    &mut (*(cell as *const Keyboard_32_SyncCell<*mut KeyboardClass> as *mut Keyboard_32_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_52_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_52_SyncCell<T> {}
unsafe impl<T> Send for Map_52_SyncCell<T> {}

unsafe fn __static_init_Map_52() -> Map_52_SyncCell<MapClass> {
    Map_52_SyncCell(unsafe {  <MapClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Map_52: std::sync::OnceLock<Map_52_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_52_get() -> &'static MapClass {
    &Map_52.get_or_init(|| unsafe { __static_init_Map_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_52_get_mut() -> &'static mut MapClass {
    let cell = Map_52.get_or_init(|| unsafe { __static_init_Map_52() });
    &mut (*(cell as *const Map_52_SyncCell<MapClass> as *mut Map_52_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ActiveEditor_53_SyncCell<T>(T);
impl<T> std::ops::Deref for ActiveEditor_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ActiveEditor_53_SyncCell<T> {}
unsafe impl<T> Send for ActiveEditor_53_SyncCell<T> {}

unsafe fn __static_init_ActiveEditor_53() -> ActiveEditor_53_SyncCell<*mut MapEditClass> {
    ActiveEditor_53_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static ActiveEditor_53: std::sync::OnceLock<ActiveEditor_53_SyncCell<*mut MapEditClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ActiveEditor_53_get() -> &'static *mut MapEditClass {
    &ActiveEditor_53.get_or_init(|| unsafe { __static_init_ActiveEditor_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ActiveEditor_53_get_mut() -> &'static mut *mut MapEditClass {
    let cell = ActiveEditor_53.get_or_init(|| unsafe { __static_init_ActiveEditor_53() });
    &mut (*(cell as *const ActiveEditor_53_SyncCell<*mut MapEditClass> as *mut ActiveEditor_53_SyncCell<*mut MapEditClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_33_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_33_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_33_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_33() -> ScenarioInit_33_SyncCell<i32> {
    ScenarioInit_33_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_33: std::sync::OnceLock<ScenarioInit_33_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_33_get() -> &'static i32 {
    &ScenarioInit_33.get_or_init(|| unsafe { __static_init_ScenarioInit_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_33_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_33.get_or_init(|| unsafe { __static_init_ScenarioInit_33() });
    &mut (*(cell as *const ScenarioInit_33_SyncCell<i32> as *mut ScenarioInit_33_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_34_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_34_SyncCell<T> {}
unsafe impl<T> Send for WindowList_34_SyncCell<T> {}

unsafe fn __static_init_WindowList_34() -> WindowList_34_SyncCell<[[i32; 4]; 4]> {
    WindowList_34_SyncCell(unsafe {  [[0_i32; 4]; 4]
    })
}

/// The static, initialised exactly once.
pub static WindowList_34: std::sync::OnceLock<WindowList_34_SyncCell<[[i32; 4]; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_34_get() -> &'static [[i32; 4]; 4] {
    &WindowList_34.get_or_init(|| unsafe { __static_init_WindowList_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_34_get_mut() -> &'static mut [[i32; 4]; 4] {
    let cell = WindowList_34.get_or_init(|| unsafe { __static_init_WindowList_34() });
    &mut (*(cell as *const WindowList_34_SyncCell<[[i32; 4]; 4]> as *mut WindowList_34_SyncCell<[[i32; 4]; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinW_35_SyncCell<T>(T);
impl<T> std::ops::Deref for WinW_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinW_35_SyncCell<T> {}
unsafe impl<T> Send for WinW_35_SyncCell<T> {}

unsafe fn __static_init_WinW_35() -> WinW_35_SyncCell<i32> {
    WinW_35_SyncCell(unsafe {  152
    })
}

/// The static, initialised exactly once.
pub static WinW_35: std::sync::OnceLock<WinW_35_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinW_35_get() -> &'static i32 {
    &WinW_35.get_or_init(|| unsafe { __static_init_WinW_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinW_35_get_mut() -> &'static mut i32 {
    let cell = WinW_35.get_or_init(|| unsafe { __static_init_WinW_35() });
    &mut (*(cell as *const WinW_35_SyncCell<i32> as *mut WinW_35_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinH_36_SyncCell<T>(T);
impl<T> std::ops::Deref for WinH_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinH_36_SyncCell<T> {}
unsafe impl<T> Send for WinH_36_SyncCell<T> {}

unsafe fn __static_init_WinH_36() -> WinH_36_SyncCell<i32> {
    WinH_36_SyncCell(unsafe {  105
    })
}

/// The static, initialised exactly once.
pub static WinH_36: std::sync::OnceLock<WinH_36_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinH_36_get() -> &'static i32 {
    &WinH_36.get_or_init(|| unsafe { __static_init_WinH_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinH_36_get_mut() -> &'static mut i32 {
    let cell = WinH_36.get_or_init(|| unsafe { __static_init_WinH_36() });
    &mut (*(cell as *const WinH_36_SyncCell<i32> as *mut WinH_36_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenPage_38_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenPage_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenPage_38_SyncCell<T> {}
unsafe impl<T> Send for SeenPage_38_SyncCell<T> {}

unsafe fn __static_init_SeenPage_38() -> SeenPage_38_SyncCell<GraphicBufferClass> {
    SeenPage_38_SyncCell(unsafe {  <GraphicBufferClass>::default()
    })
}

/// The static, initialised exactly once.
pub static SeenPage_38: std::sync::OnceLock<SeenPage_38_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_38_get() -> &'static GraphicBufferClass {
    &SeenPage_38.get_or_init(|| unsafe { __static_init_SeenPage_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_38_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenPage_38.get_or_init(|| unsafe { __static_init_SeenPage_38() });
    &mut (*(cell as *const SeenPage_38_SyncCell<GraphicBufferClass> as *mut SeenPage_38_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_39_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_39_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_39_SyncCell<T> {}

unsafe fn __static_init_GamePalette_39() -> GamePalette_39_SyncCell<PaletteClass> {
    GamePalette_39_SyncCell(unsafe {  <PaletteClass>::default()
    })
}

/// The static, initialised exactly once.
pub static GamePalette_39: std::sync::OnceLock<GamePalette_39_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_39_get() -> &'static PaletteClass {
    &GamePalette_39.get_or_init(|| unsafe { __static_init_GamePalette_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_39_get_mut() -> &'static mut PaletteClass {
    let cell = GamePalette_39.get_or_init(|| unsafe { __static_init_GamePalette_39() });
    &mut (*(cell as *const GamePalette_39_SyncCell<PaletteClass> as *mut GamePalette_39_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_40_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_40_SyncCell<T> {}
unsafe impl<T> Send for Session_40_SyncCell<T> {}

unsafe fn __static_init_Session_40() -> Session_40_SyncCell<SessionStubClass> {
    Session_40_SyncCell(unsafe {
        {
            let mut __v: SessionStubClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Session_40: std::sync::OnceLock<Session_40_SyncCell<SessionStubClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_40_get() -> &'static SessionStubClass {
    &Session_40.get_or_init(|| unsafe { __static_init_Session_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_40_get_mut() -> &'static mut SessionStubClass {
    let cell = Session_40.get_or_init(|| unsafe { __static_init_Session_40() });
    &mut (*(cell as *const Session_40_SyncCell<SessionStubClass> as *mut Session_40_SyncCell<SessionStubClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_41_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_41_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_41_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_41() -> Debug_Map_41_SyncCell<bool> {
    Debug_Map_41_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_41: std::sync::OnceLock<Debug_Map_41_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_41_get() -> &'static bool {
    &Debug_Map_41.get_or_init(|| unsafe { __static_init_Debug_Map_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_41_get_mut() -> &'static mut bool {
    let cell = Debug_Map_41.get_or_init(|| unsafe { __static_init_Debug_Map_41() });
    &mut (*(cell as *const Debug_Map_41_SyncCell<bool> as *mut Debug_Map_41_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Passable_42_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Passable_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Passable_42_SyncCell<T> {}
unsafe impl<T> Send for Debug_Passable_42_SyncCell<T> {}

unsafe fn __static_init_Debug_Passable_42() -> Debug_Passable_42_SyncCell<bool> {
    Debug_Passable_42_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Debug_Passable_42: std::sync::OnceLock<Debug_Passable_42_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Passable_42_get() -> &'static bool {
    &Debug_Passable_42.get_or_init(|| unsafe { __static_init_Debug_Passable_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Passable_42_get_mut() -> &'static mut bool {
    let cell = Debug_Passable_42.get_or_init(|| unsafe { __static_init_Debug_Passable_42() });
    &mut (*(cell as *const Debug_Passable_42_SyncCell<bool> as *mut Debug_Passable_42_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Flag_43_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Flag_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Flag_43_SyncCell<T> {}
unsafe impl<T> Send for Debug_Flag_43_SyncCell<T> {}

unsafe fn __static_init_Debug_Flag_43() -> Debug_Flag_43_SyncCell<bool> {
    Debug_Flag_43_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Debug_Flag_43: std::sync::OnceLock<Debug_Flag_43_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Flag_43_get() -> &'static bool {
    &Debug_Flag_43.get_or_init(|| unsafe { __static_init_Debug_Flag_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Flag_43_get_mut() -> &'static mut bool {
    let cell = Debug_Flag_43.get_or_init(|| unsafe { __static_init_Debug_Flag_43() });
    &mut (*(cell as *const Debug_Flag_43_SyncCell<bool> as *mut Debug_Flag_43_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frame_45_SyncCell<T>(T);
impl<T> std::ops::Deref for Frame_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frame_45_SyncCell<T> {}
unsafe impl<T> Send for Frame_45_SyncCell<T> {}

unsafe fn __static_init_Frame_45() -> Frame_45_SyncCell<i32> {
    Frame_45_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Frame_45: std::sync::OnceLock<Frame_45_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frame_45_get() -> &'static i32 {
    &Frame_45.get_or_init(|| unsafe { __static_init_Frame_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frame_45_get_mut() -> &'static mut i32 {
    let cell = Frame_45.get_or_init(|| unsafe { __static_init_Frame_45() });
    &mut (*(cell as *const Frame_45_SyncCell<i32> as *mut Frame_45_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellX_46_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellX_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellX_46_SyncCell<T> {}
unsafe impl<T> Send for MapCellX_46_SyncCell<T> {}

unsafe fn __static_init_MapCellX_46() -> MapCellX_46_SyncCell<i32> {
    MapCellX_46_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MapCellX_46: std::sync::OnceLock<MapCellX_46_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellX_46_get() -> &'static i32 {
    &MapCellX_46.get_or_init(|| unsafe { __static_init_MapCellX_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellX_46_get_mut() -> &'static mut i32 {
    let cell = MapCellX_46.get_or_init(|| unsafe { __static_init_MapCellX_46() });
    &mut (*(cell as *const MapCellX_46_SyncCell<i32> as *mut MapCellX_46_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellY_47_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellY_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellY_47_SyncCell<T> {}
unsafe impl<T> Send for MapCellY_47_SyncCell<T> {}

unsafe fn __static_init_MapCellY_47() -> MapCellY_47_SyncCell<i32> {
    MapCellY_47_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MapCellY_47: std::sync::OnceLock<MapCellY_47_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellY_47_get() -> &'static i32 {
    &MapCellY_47.get_or_init(|| unsafe { __static_init_MapCellY_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellY_47_get_mut() -> &'static mut i32 {
    let cell = MapCellY_47.get_or_init(|| unsafe { __static_init_MapCellY_47() });
    &mut (*(cell as *const MapCellY_47_SyncCell<i32> as *mut MapCellY_47_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellWidth_48_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellWidth_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellWidth_48_SyncCell<T> {}
unsafe impl<T> Send for MapCellWidth_48_SyncCell<T> {}

unsafe fn __static_init_MapCellWidth_48() -> MapCellWidth_48_SyncCell<i32> {
    MapCellWidth_48_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MapCellWidth_48: std::sync::OnceLock<MapCellWidth_48_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellWidth_48_get() -> &'static i32 {
    &MapCellWidth_48.get_or_init(|| unsafe { __static_init_MapCellWidth_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellWidth_48_get_mut() -> &'static mut i32 {
    let cell = MapCellWidth_48.get_or_init(|| unsafe { __static_init_MapCellWidth_48() });
    &mut (*(cell as *const MapCellWidth_48_SyncCell<i32> as *mut MapCellWidth_48_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellHeight_49_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellHeight_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellHeight_49_SyncCell<T> {}
unsafe impl<T> Send for MapCellHeight_49_SyncCell<T> {}

unsafe fn __static_init_MapCellHeight_49() -> MapCellHeight_49_SyncCell<i32> {
    MapCellHeight_49_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MapCellHeight_49: std::sync::OnceLock<MapCellHeight_49_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellHeight_49_get() -> &'static i32 {
    &MapCellHeight_49.get_or_init(|| unsafe { __static_init_MapCellHeight_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellHeight_49_get_mut() -> &'static mut i32 {
    let cell = MapCellHeight_49.get_or_init(|| unsafe { __static_init_MapCellHeight_49() });
    &mut (*(cell as *const MapCellHeight_49_SyncCell<i32> as *mut MapCellHeight_49_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnknownKey_67_SyncCell<T>(T);
impl<T> std::ops::Deref for UnknownKey_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnknownKey_67_SyncCell<T> {}
unsafe impl<T> Send for UnknownKey_67_SyncCell<T> {}

unsafe fn __static_init_UnknownKey_67() -> UnknownKey_67_SyncCell<i32> {
    UnknownKey_67_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static UnknownKey_67: std::sync::OnceLock<UnknownKey_67_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnknownKey_67_get() -> &'static i32 {
    &UnknownKey_67.get_or_init(|| unsafe { __static_init_UnknownKey_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnknownKey_67_get_mut() -> &'static mut i32 {
    let cell = UnknownKey_67.get_or_init(|| unsafe { __static_init_UnknownKey_67() });
    &mut (*(cell as *const UnknownKey_67_SyncCell<i32> as *mut UnknownKey_67_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorRemaps_37_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorRemaps_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorRemaps_37_SyncCell<T> {}
unsafe impl<T> Send for ColorRemaps_37_SyncCell<T> {}

unsafe fn __static_init_ColorRemaps_37() -> ColorRemaps_37_SyncCell<[RemapControlType; 16]> {
    ColorRemaps_37_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: RemapControlType = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static ColorRemaps_37: std::sync::OnceLock<ColorRemaps_37_SyncCell<[RemapControlType; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_37_get() -> &'static [RemapControlType; 16] {
    &ColorRemaps_37.get_or_init(|| unsafe { __static_init_ColorRemaps_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorRemaps_37_get_mut() -> &'static mut [RemapControlType; 16] {
    let cell = ColorRemaps_37.get_or_init(|| unsafe { __static_init_ColorRemaps_37() });
    &mut (*(cell as *const ColorRemaps_37_SyncCell<[RemapControlType; 16]> as *mut ColorRemaps_37_SyncCell<[RemapControlType; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentObject_50_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentObject_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentObject_50_SyncCell<T> {}
unsafe impl<T> Send for CurrentObject_50_SyncCell<T> {}

unsafe fn __static_init_CurrentObject_50() -> CurrentObject_50_SyncCell<SelectedObjectsType> {
    CurrentObject_50_SyncCell(unsafe {
        {
            let mut __v: SelectedObjectsType = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static CurrentObject_50: std::sync::OnceLock<CurrentObject_50_SyncCell<SelectedObjectsType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_50_get() -> &'static SelectedObjectsType {
    &CurrentObject_50.get_or_init(|| unsafe { __static_init_CurrentObject_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_50_get_mut() -> &'static mut SelectedObjectsType {
    let cell = CurrentObject_50.get_or_init(|| unsafe { __static_init_CurrentObject_50() });
    &mut (*(cell as *const CurrentObject_50_SyncCell<SelectedObjectsType> as *mut CurrentObject_50_SyncCell<SelectedObjectsType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buttons_51_SyncCell<T>(T);
impl<T> std::ops::Deref for Buttons_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buttons_51_SyncCell<T> {}
unsafe impl<T> Send for Buttons_51_SyncCell<T> {}

unsafe fn __static_init_Buttons_51() -> Buttons_51_SyncCell<*mut GadgetClass> {
    Buttons_51_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static Buttons_51: std::sync::OnceLock<Buttons_51_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buttons_51_get() -> &'static *mut GadgetClass {
    &Buttons_51.get_or_init(|| unsafe { __static_init_Buttons_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buttons_51_get_mut() -> &'static mut *mut GadgetClass {
    let cell = Buttons_51.get_or_init(|| unsafe { __static_init_Buttons_51() });
    &mut (*(cell as *const Buttons_51_SyncCell<*mut GadgetClass> as *mut Buttons_51_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DummyTechnoType_68_SyncCell<T>(T);
impl<T> std::ops::Deref for DummyTechnoType_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DummyTechnoType_68_SyncCell<T> {}
unsafe impl<T> Send for DummyTechnoType_68_SyncCell<T> {}

unsafe fn __static_init_DummyTechnoType_68() -> DummyTechnoType_68_SyncCell<TechnoTypeClass> {
    DummyTechnoType_68_SyncCell(unsafe {
        {
            let mut __v: TechnoTypeClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static DummyTechnoType_68: std::sync::OnceLock<DummyTechnoType_68_SyncCell<TechnoTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DummyTechnoType_68_get() -> &'static TechnoTypeClass {
    &DummyTechnoType_68.get_or_init(|| unsafe { __static_init_DummyTechnoType_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DummyTechnoType_68_get_mut() -> &'static mut TechnoTypeClass {
    let cell = DummyTechnoType_68.get_or_init(|| unsafe { __static_init_DummyTechnoType_68() });
    &mut (*(cell as *const DummyTechnoType_68_SyncCell<TechnoTypeClass> as *mut DummyTechnoType_68_SyncCell<TechnoTypeClass>)).0
}
pub unsafe fn copy_str_69(mut dst: *mut c_char, mut src: *const c_char, mut size: i32) {
    if !(!(src).is_null()) {
        src = c"".as_ptr();
    }
    (unsafe { cnc_strncpy(dst, src, (((size) - (1)) as usize)) });
    (*dst.offset(((size) - (1)) as isize)) = (0 as c_char);
}
impl HouseClass {
pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        (*record_28_get_mut())
            .HouseAsPointerCalls
            .postfix_inc();
        (*record_28_get_mut()).LastHouseArg = house;
        if (((*record_28_get_mut()).HouseNull != 0)
            || ((house) < (0)))
            || ((house) >= (32))
        {
            return std::ptr::null_mut();
        }
        return (&mut (*HouseTable_60_get_mut())
            [(house) as usize] as *mut HouseClass);
    }
pub unsafe fn Flag_Attach(this: *mut Self, mut cell: i32, mut attach: bool) {
        (*record_28_get_mut())
            .FlagCellCalls
            .postfix_inc();
    }
pub unsafe fn Flag_Remove(this: *mut Self, mut target: i32, mut attach: bool) {
        (*record_28_get_mut())
            .FlagCellCalls
            .postfix_inc();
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
        return &mut ((*HouseTypeTable_19_get_mut())
            [(idx) as usize]);
    }
}

pub unsafe fn Find_Or_Make_72(mut trigger: *mut TriggerClass) -> *mut TriggerClass {
    (*record_28_get_mut())
        .FindOrMakeCalls
        .postfix_inc();
    if ((*record_28_get_mut()).FindOrMakeNull != 0) {
        return std::ptr::null_mut();
    }
    if !(!(trigger).is_null()) {
        return std::ptr::null_mut();
    }
    return (&mut (*TriggerTable_20_get_mut())
        [(((*trigger).Idx) & (7)) as usize] as *mut TriggerClass);
}

impl InfantryClass {
pub unsafe fn Set_Occupy_Bit(this: *mut Self, mut coord: i32) {
        (*record_28_get_mut())
            .SetOccupyBitCalls
            .postfix_inc();
        (*record_28_get_mut()).LastSetOccupyCoord =
            (coord as i64);
    }
pub unsafe fn Clear_Occupy_Bit(this: *mut Self, mut coord: i32) {
        (*record_28_get_mut())
            .ClearOccupyCalls
            .postfix_inc();
        (*record_28_get_mut()).LastClearOccupyCoord =
            (coord as i64);
    }
}

impl BaseClass {
pub unsafe fn Is_Built(this: *mut Self, mut index: i32) -> bool {
        (*record_28_get_mut())
            .BaseIsBuiltCalls
            .postfix_inc();
        return ((((index) >= (0)) && ((index) < (16)))
            && (((*BaseBuiltTable_66_get_mut())
                [(index) as usize])
                != (0)));
    }
pub unsafe fn Get_Building(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        (*record_28_get_mut())
            .BaseGetBuildingCalls
            .postfix_inc();
        return ({
            let mut __p: *mut BuildingClass = Box::leak(Box::new(std::mem::zeroed()));

            __p
        });
    }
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

impl GadgetClass {
pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        (*record_28_get_mut())
            .GetColorSchemeCalls
            .postfix_inc();
        return (&raw mut (*SchemeInstance_64_get_mut())
            as *mut RemapControlType);
    }
pub unsafe fn Turn_On(this: *mut Self) {
        (*record_28_get_mut())
            .TurnOnCalls
            .postfix_inc();
        (*this).OnOff = 1;
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*record_28_get_mut())
            .TurnOffCalls
            .postfix_inc();
        (*this).OnOff = 0;
    }
pub unsafe fn Extract_Gadget(this: *mut Self, mut id: i32) -> *mut GadgetClass {
        return (&mut (*GadgetTable_27_get_mut())
            [((id) & (31)) as usize] as *mut GadgetClass);
    }
pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        (*record_28_get_mut())
            .ControlFlagRedrawCalls
            .postfix_inc();
    }
}

impl MFCD {
    pub unsafe fn Retrieve(mut name: *const c_char) -> *const c_void {
        (*record_28_get_mut())
            .MFCDRetrieveCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut c_char =
                (*record_28_get_mut())
                    .LastMFCDName
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 32]>() as i32);
            copy_str_69(_dst, name, _size)
        });
        return ((&raw mut (*dummy_73_get_mut()) as *mut i32)
            as *const c_void);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct dummy_73_SyncCell<T>(T);
impl<T> std::ops::Deref for dummy_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for dummy_73_SyncCell<T> {}
unsafe impl<T> Send for dummy_73_SyncCell<T> {}

unsafe fn __static_init_dummy_73() -> dummy_73_SyncCell<i32> {
    dummy_73_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static dummy_73: std::sync::OnceLock<dummy_73_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn dummy_73_get() -> &'static i32 {
    &dummy_73.get_or_init(|| unsafe { __static_init_dummy_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn dummy_73_get_mut() -> &'static mut i32 {
    let cell = dummy_73.get_or_init(|| unsafe { __static_init_dummy_73() });
    &mut (*(cell as *const dummy_73_SyncCell<i32> as *mut dummy_73_SyncCell<i32>)).0
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*record_28_get_mut())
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
        (*record_28_get_mut())
            .FillRectCalls
            .postfix_inc();
    }
pub unsafe fn Draw_Line(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        mut color: i32,
    ) {
        (*record_28_get_mut())
            .DrawLineCalls
            .postfix_inc();
    }
}

impl WWMessageBox {
pub unsafe fn Process_1(this: *mut Self, mut text: *const c_char) -> i32 {
        (*record_28_get_mut())
            .WWMessageBoxCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut c_char =
                (*record_28_get_mut())
                    .LastMessageBoxText
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            copy_str_69(_dst, text, _size)
        });
        return (0);
    }
pub unsafe fn Process_2(
        this: *mut Self,
        mut text: *const c_char,
        mut yes: i32,
        mut no: i32,
    ) -> i32 {
        (*record_28_get_mut())
            .WWMessageBoxCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut c_char =
                (*record_28_get_mut())
                    .LastMessageBoxText
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            copy_str_69(_dst, text, _size)
        });
        return ((*record_28_get_mut()).WWMessageBoxResult);
    }
pub unsafe fn Process_3(
        this: *mut Self,
        mut text: *const c_char,
        mut yes: i32,
        mut no: i32,
        mut cancel: i32,
    ) -> i32 {
        (*record_28_get_mut())
            .WWMessageBoxCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut c_char =
                (*record_28_get_mut())
                    .LastMessageBoxText
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            copy_str_69(_dst, text, _size)
        });
        return ((*record_28_get_mut()).WWMessageBoxResult);
    }
}
pub unsafe fn Hide_Mouse_74() {
    (*record_28_get_mut())
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_75() {
    (*record_28_get_mut())
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back_76() {
    (*record_28_get_mut())
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Dialog_Box_77(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*record_28_get_mut())
        .DialogBoxCalls
        .postfix_inc();
    (*record_28_get_mut()).LastDialogX = x;
    (*record_28_get_mut()).LastDialogY = y;
    (*record_28_get_mut()).LastDialogW = w;
    (*record_28_get_mut()).LastDialogH = h;
}
pub unsafe fn Draw_Caption_78(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*record_28_get_mut())
        .DrawCaptionCalls
        .postfix_inc();
    (*record_28_get_mut()).LastCaptionId = id;
}
pub unsafe fn Draw_Box_79(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut style: i32,
    mut filled: bool,
) {
    (*record_28_get_mut())
        .DrawBoxCalls
        .postfix_inc();
    (*record_28_get_mut()).LastDrawBoxStyle = style;
}
pub unsafe fn Change_Window_80(mut window: i32) {
    (*record_28_get_mut())
        .ChangeWindowCalls
        .postfix_inc();
    (*record_28_get_mut()).LastWindow = window;
}
pub unsafe fn Set_Logic_Page_81(mut page: *mut GraphicBufferClass) {
    (*record_28_get_mut())
        .SetLogicPageCalls
        .postfix_inc();
}
pub unsafe fn Fancy_Text_Print_82(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut scheme: *mut RemapControlType,
    mut color: i32,
    mut flags: TextPrintType,
) {
    (*record_28_get_mut())
        .FancyTextCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut c_char = (*record_28_get_mut())
            .LastFancyText
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
        copy_str_69(_dst, text, _size)
    });
    (*record_28_get_mut()).LastFancyFlags = (flags as i32);
}
pub unsafe fn Flag_To_Redraw_83(mut redraw: bool) {
    (*record_28_get_mut())
        .FlagRedrawCalls
        .postfix_inc();
    (*record_28_get_mut()).LastFlagRedraw =
        if redraw { 1 } else { 0 };
}
pub unsafe fn Click_Cell_Calc_84(mut x: i32, mut y: i32) -> i32 {
    (*record_28_get_mut())
        .ClickCellCalcCalls
        .postfix_inc();
    return ((*record_28_get_mut()).ClickCell);
}
pub unsafe fn Cell_Object_85(mut cell: i32, mut x: i32, mut y: i32) -> *mut ObjectClass {
    (*record_28_get_mut())
        .CellObjectCalls
        .postfix_inc();
    if (((*record_28_get_mut()).CellObjectIdx) < (0))
        || (((*record_28_get_mut()).CellObjectIdx) >= (8))
    {
        return std::ptr::null_mut();
    }
    return (&raw mut (*PooledObjects_58_get_mut())[((*record_28_get_mut()).CellObjectIdx) as usize] as *mut ObjectClass);
}
pub unsafe fn Pixel_To_Coord_86(mut x: i32, mut y: i32) -> i32 {
    return ((*record_28_get_mut()).PixelCoord as i32);
}
pub unsafe fn Get_Mouse_X_87() -> i32 {
    return ((*(*Keyboard_32_get_mut())).MouseQX);
}
pub unsafe fn Get_Mouse_Y_88() -> i32 {
    return ((*(*Keyboard_32_get_mut())).MouseQY);
}
pub unsafe fn Is_Spot_Free_89(mut coord: i32) -> bool {
    (*record_28_get_mut())
        .SpotFreeCalls
        .postfix_inc();
    return (((*record_28_get_mut()).SpotFreeResult) != (0));
}
pub unsafe fn Closest_Free_Spot_90(mut coord: i32) -> i32 {
    (*record_28_get_mut())
        .ClosestCalls
        .postfix_inc();
    return ((*record_28_get_mut()).ClosestSpot as i32);
}
pub unsafe fn Set_Default_Mouse_91(mut shape: i32) {
    (*record_28_get_mut())
        .DefaultMouseCalls
        .postfix_inc();
    (*record_28_get_mut()).LastDefaultMouse = shape;
}
pub unsafe fn Override_Mouse_Shape_92(mut shape: i32) {
    (*record_28_get_mut())
        .OverrideMouseCalls
        .postfix_inc();
    (*record_28_get_mut()).LastOverrideMouse = shape;
}

impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*record_28_get_mut())
            .PaletteSetCalls
            .postfix_inc();
    }
}

impl MissionClass {
    pub unsafe fn Mission_Name(mut mission: MissionType) -> *const c_char {
        (*record_28_get_mut())
            .MissionNameCalls
            .postfix_inc();
        (unsafe {
            cnc_snprintf(
                (*buf_93_get_mut()).as_mut_ptr()
                    as *mut c_char,
                ::std::mem::size_of::<[c_char; 16]>() as usize,
                c"M%d".as_ptr() as *const c_char,
                (mission as i32),
            )
        });
        return ((*buf_93_get_mut()).as_mut_ptr())
            .cast_const();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct buf_93_SyncCell<T>(T);
impl<T> std::ops::Deref for buf_93_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for buf_93_SyncCell<T> {}
unsafe impl<T> Send for buf_93_SyncCell<T> {}

unsafe fn __static_init_buf_93() -> buf_93_SyncCell<[c_char; 16]> {
    buf_93_SyncCell(unsafe {  [(0 as c_char); 16]
    })
}

/// The static, initialised exactly once.
pub static buf_93: std::sync::OnceLock<buf_93_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn buf_93_get() -> &'static [c_char; 16] {
    &buf_93.get_or_init(|| unsafe { __static_init_buf_93() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn buf_93_get_mut() -> &'static mut [c_char; 16] {
    let cell = buf_93.get_or_init(|| unsafe { __static_init_buf_93() });
    &mut (*(cell as *const buf_93_SyncCell<[c_char; 16]> as *mut buf_93_SyncCell<[c_char; 16]>)).0
}

pub unsafe fn Add_A_Button_94(gadget: *mut GadgetClass) {
    (*record_28_get_mut())
        .AddButtonCalls
        .postfix_inc();
    if (((*record_28_get_mut()).AddSeqLen) < (32)) {
        (*record_28_get_mut()).AddSeq
            [((*record_28_get_mut())
                .AddSeqLen
                .postfix_inc()) as usize] = (*gadget).Id;
    }
}
pub unsafe fn Remove_A_Button_95(gadget: *mut GadgetClass) {
    (*record_28_get_mut())
        .RemoveButtonCalls
        .postfix_inc();
    if (((*record_28_get_mut()).RemoveSeqLen) < (32)) {
        (*record_28_get_mut()).RemoveSeq
            [((*record_28_get_mut())
                .RemoveSeqLen
                .postfix_inc()) as usize] = (*gadget).Id;
    }
}
pub unsafe fn Flag_Cell_96(mut cell: i32) {
    (*record_28_get_mut())
        .FlagCellCalls
        .postfix_inc();
}
pub unsafe fn As_Target_97(mut cell: i32) -> i32 {
    return (cell as i32);
}
pub unsafe fn Text_String_98(mut text: *const c_char) -> *const c_char {
    (*record_28_get_mut())
        .TextStringCalls
        .postfix_inc();
    return (text);
}
pub unsafe fn Do_Menu_99(mut menus: *mut *const c_char, mut state: bool) -> i32 {
    (*record_28_get_mut())
        .DoMenuCalls
        .postfix_inc();
    (*UnknownKey_67_get_mut()) =
        (*record_28_get_mut()).DoMenuUnknownKey;
    return ((*record_28_get_mut()).DoMenuResult);
}
pub unsafe fn Main_Loop_100() -> bool {
    (*record_28_get_mut())
        .MainLoopCalls
        .postfix_inc();
    return (((*record_28_get_mut()).MainLoopResult) != (0));
}
pub unsafe fn Start_Scenario_101(mut name: *const c_char) {
    (*record_28_get_mut())
        .StartScenarioCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut c_char = (*record_28_get_mut())
            .LastStartScenarioName
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
        copy_str_69(_dst, name, _size)
    });
}
pub unsafe fn Go_Editor_102(mut editor: bool) {
    (*record_28_get_mut())
        .GoEditorCalls
        .postfix_inc();
    (*record_28_get_mut()).LastGoEditorValue =
        if editor { 1 } else { 0 };
}
pub unsafe fn Emergency_Exit_103(mut code: i32) {
    (*record_28_get_mut())
        .EmergencyExitCalls
        .postfix_inc();
}
pub unsafe fn Mono_Clear_Screen_104() {
    (*record_28_get_mut())
        .MonoClearCalls
        .postfix_inc();
}
pub unsafe fn Mono_Printf_105(mut fmt: *const c_char, __args: Box<[VaArg]>) {
    (*record_28_get_mut())
        .MonoPrintfCalls
        .postfix_inc();
}
impl CCINIClass {
pub unsafe fn Get_Int(
        this: *mut Self,
        mut section: *const c_char,
        mut key: *const c_char,
        mut def: i32,
    ) -> i32 {
        return (def);
    }
pub unsafe fn Get_String(
        this: *mut Self,
        mut section: *const c_char,
        mut key: *const c_char,
        mut def: *const c_char,
        mut buf: *mut c_char,
        mut size: i32,
    ) {
        if (!(buf).is_null()) && ((size) > (0)) {
            (unsafe { copy_str_69(buf, def, size) });
        }
    }
pub unsafe fn Put_Int(
        this: *mut Self,
        mut section: *const c_char,
        mut key: *const c_char,
        mut value: i32,
    ) {
    }
pub unsafe fn Put_String(
        this: *mut Self,
        mut section: *const c_char,
        mut key: *const c_char,
        mut value: *const c_char,
    ) {
    }
}

impl MapEditClass {
pub unsafe fn Placement_Dialog(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .StubPlacementDialogCalls
            .postfix_inc();
        return ((*record_28_get_mut()).PlacementDialogResult);
    }
pub unsafe fn Start_Placement(this: *mut Self) {
        (*record_28_get_mut())
            .StubStartPlacementCalls
            .postfix_inc();
    }
pub unsafe fn Place_Object(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .StubPlaceObjectCalls
            .postfix_inc();
        return ((*record_28_get_mut()).PlaceObjectResult);
    }
pub unsafe fn Cancel_Placement(this: *mut Self) {
        (*record_28_get_mut())
            .StubCancelPlacementCalls
            .postfix_inc();
    }
pub unsafe fn Place_Next(this: *mut Self) {
        (*record_28_get_mut())
            .StubPlaceNextCalls
            .postfix_inc();
    }
pub unsafe fn Place_Prev(this: *mut Self) {
        (*record_28_get_mut())
            .StubPlacePrevCalls
            .postfix_inc();
    }
pub unsafe fn Place_Next_Category(this: *mut Self) {
        (*record_28_get_mut())
            .StubPlaceNextCategoryCalls
            .postfix_inc();
    }
pub unsafe fn Place_Prev_Category(this: *mut Self) {
        (*record_28_get_mut())
            .StubPlacePrevCategoryCalls
            .postfix_inc();
    }
pub unsafe fn Place_Home(this: *mut Self) {
        (*record_28_get_mut())
            .StubPlaceHomeCalls
            .postfix_inc();
    }
pub unsafe fn Toggle_House(this: *mut Self) {
        (*record_28_get_mut())
            .StubToggleHouseCalls
            .postfix_inc();
    }
pub unsafe fn Set_House_Buttons(
        this: *mut Self,
        mut house: HousesType,
        mut btnlist: *mut GadgetClass,
        mut base_id: i32,
    ) {
        (*record_28_get_mut())
            .StubSetHouseButtonsCalls
            .postfix_inc();
        (*record_28_get_mut()).LastSetHouseButtonsHouse =
            (house as i32);
        if !((*this).HouseList).is_null() {
            (unsafe {
                ListClass::Set_Selected_Index(&raw mut (*(*this).HouseList), (house as i32))
            });
        }
    }
pub unsafe fn Start_Trigger_Placement(this: *mut Self) {
        (*record_28_get_mut())
            .StubStartTriggerPlacementCalls
            .postfix_inc();
    }
pub unsafe fn Stop_Trigger_Placement(this: *mut Self) {
        (*record_28_get_mut())
            .StubStopTriggerPlacementCalls
            .postfix_inc();
    }
pub unsafe fn Place_Trigger(this: *mut Self) {
        (*record_28_get_mut())
            .StubPlaceTriggerCalls
            .postfix_inc();
    }
pub unsafe fn Start_Base_Building(this: *mut Self) {
        (*record_28_get_mut())
            .StubStartBaseBuildingCalls
            .postfix_inc();
    }
pub unsafe fn Cancel_Base_Building(this: *mut Self) {
        (*record_28_get_mut())
            .StubCancelBaseBuildingCalls
            .postfix_inc();
    }
pub unsafe fn Build_Base_To(this: *mut Self, mut percent: i32) {
        (*record_28_get_mut())
            .StubBuildBaseToCalls
            .postfix_inc();
        (*record_28_get_mut()).LastBuildBasePercent = percent;
    }
pub unsafe fn New_Scenario(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .StubNewScenarioCalls
            .postfix_inc();
        return ((*record_28_get_mut()).NewScenarioResult);
    }
pub unsafe fn Load_Scenario(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .StubLoadScenarioCalls
            .postfix_inc();
        return ((*record_28_get_mut()).LoadScenarioResult);
    }
pub unsafe fn Save_Scenario(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .StubSaveScenarioCalls
            .postfix_inc();
        return ((*record_28_get_mut()).SaveScenarioResult);
    }
pub unsafe fn Size_Map(this: *mut Self, mut x: i32, mut y: i32, mut w: i32, mut h: i32) -> i32 {
        (*record_28_get_mut())
            .StubSizeMapCalls
            .postfix_inc();
        return ((*record_28_get_mut()).SizeMapResult);
    }
pub unsafe fn Scenario_Dialog(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .StubScenarioDialogCalls
            .postfix_inc();
        return ((*record_28_get_mut()).ScenarioDialogResult);
    }
pub unsafe fn Handle_Triggers(this: *mut Self) {
        (*record_28_get_mut())
            .StubHandleTriggersCalls
            .postfix_inc();
    }
pub unsafe fn Select_Trigger(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .StubSelectTriggerCalls
            .postfix_inc();
        return ((*record_28_get_mut()).SelectTriggerResult);
    }
pub unsafe fn Handle_Teams(this: *mut Self, mut caption: *const c_char) {
        (*record_28_get_mut())
            .StubHandleTeamsCalls
            .postfix_inc();
    }
pub unsafe fn Select_Team(this: *mut Self, mut caption: *const c_char) -> i32 {
        (*record_28_get_mut())
            .StubSelectTeamCalls
            .postfix_inc();
        return ((*record_28_get_mut()).SelectTeamResult);
    }
pub unsafe fn Team_Members(this: *mut Self, mut house: HousesType) -> i32 {
        (*record_28_get_mut())
            .StubTeamMembersCalls
            .postfix_inc();
        return ((*record_28_get_mut()).TeamMembersResult);
    }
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
pub unsafe fn Mouse_Moved(this: *mut Self) -> bool {
        let mut objtype: *const ObjectTypeClass = std::ptr::null();
        let mut retcode: bool = false;
        if ((*old_mx_163_get_mut())
            == (unsafe { Get_Mouse_X_87() }))
            && ((*old_my_164_get_mut())
                == (unsafe { Get_Mouse_Y_88() }))
        {
            return (false);
        }
        if !((*this).PendingObject).is_null() {
            objtype = (*this).PendingObject;
        } else {
            if !((*this).GrabbedObject).is_null() {
                objtype = (unsafe { ObjectClass::Class_Of(&raw mut (*(*this).GrabbedObject)) } as *const ObjectTypeClass);
            } else {
                (*old_mx_163_get_mut()) =
                    (unsafe { Get_Mouse_X_87() });
                (*old_my_164_get_mut()) =
                    (unsafe { Get_Mouse_Y_88() });
                (*old_zonecell_165_get_mut()) =
                    (*this).ZoneCell;
                return (false);
            }
        }
        if ((unsafe { ObjectTypeClass::What_Am_I(&raw const (*objtype) as *const ObjectTypeClass) })
            == (anon_17_RTTI_INFANTRYTYPE as i32))
        {
            retcode = true;
        } else {
            if ((*old_zonecell_165_get_mut())
                != ((*this).ZoneCell))
            {
                retcode = true;
            } else {
                retcode = false;
            }
        }
        (*old_mx_163_get_mut()) =
            (unsafe { Get_Mouse_X_87() });
        (*old_my_164_get_mut()) =
            (unsafe { Get_Mouse_Y_88() });
        (*old_zonecell_165_get_mut()) = (*this).ZoneCell;
        return (retcode);
    }
pub unsafe fn Main_Menu(this: *mut Self) {
        let mut _menus: [*const c_char; 9] = [std::ptr::null(); 9];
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
                    (&mut _menus[(0) as usize] as *mut *const c_char),
                    true,
                )
            });
            (unsafe { Show_Mouse_75() });
            if (((*UnknownKey_67_get_mut()) == (258))
                || ((*UnknownKey_67_get_mut()) == (8192)))
                || ((*UnknownKey_67_get_mut()) == (8193))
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
                                    &raw mut (*HidPage_29_get_mut()),
                                )
                            });
                            (unsafe { Flag_To_Redraw_83(true) });
                            (unsafe { MouseClass::Render(this as *mut MouseClass) });
                            if ((rc) == (0)) {
                                if ((unsafe { MapEditClass::Save_Scenario(this) }) != (0)) {
                                    break 'switch;
                                } else {
                                    (*this).Changed = 0_u32;
                                }
                            }
                        }
                        if ((unsafe { MapEditClass::New_Scenario(this) }) == (0)) {
                            (*Scen_25_get_mut())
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
                                    &raw mut (*HidPage_29_get_mut()),
                                )
                            });
                            (unsafe { Flag_To_Redraw_83(true) });
                            (unsafe { MouseClass::Render(this as *mut MouseClass) });
                            if ((rc) == (0)) {
                                if ((unsafe { MapEditClass::Save_Scenario(this) }) != (0)) {
                                    break 'switch;
                                } else {
                                    (*this).Changed = 0_u32;
                                }
                            }
                        }
                        if ((unsafe { MapEditClass::Load_Scenario(this) }) == (0)) {
                            (*Scen_25_get_mut())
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
                                (*MapCellX_46_get_mut()),
                                (*MapCellY_47_get_mut()),
                                (*MapCellWidth_48_get_mut()),
                                (*MapCellHeight_49_get_mut()),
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
                                    &raw mut (*HidPage_29_get_mut()),
                                )
                            });
                            (unsafe { Flag_To_Redraw_83(true) });
                            (unsafe { MouseClass::Render(this as *mut MouseClass) });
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
                        (*Debug_Map_41_get_mut()) = false;
                        (unsafe {
                            Start_Scenario_101(
                                ((*Scen_25_get_mut())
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
                &raw mut (*HidPage_29_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw_83(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
    }
pub unsafe fn AI_Menu(this: *mut Self) {
        let mut selection: i32 = 0_i32;
        let mut process: bool = false;
        let mut _menus: [*const c_char; 7] = [std::ptr::null(); 7];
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
                    (&mut _menus[(0) as usize] as *mut *const c_char),
                    true,
                )
            });
            (unsafe { Show_Mouse_75() });
            if (((*UnknownKey_67_get_mut()) == (258))
                || ((*UnknownKey_67_get_mut()) == (8192)))
                || ((*UnknownKey_67_get_mut()) == (8193))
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
pub unsafe fn Verify_House(
        this: *mut Self,
        mut house: HousesType,
        mut objtype: *const ObjectTypeClass,
    ) -> bool {
        return (((unsafe { ObjectTypeClass::Get_Ownable(&raw const (*objtype)) })
            & ((1) << (house as i32)))
            != (0));
    }
pub unsafe fn Cycle_House(
        this: *mut Self,
        mut curhouse: HousesType,
        mut _a1: *const ObjectTypeClass,
    ) -> HousesType {
        let mut count: HousesType = (0 as c_char);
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
pub unsafe fn Fatal(this: *mut Self, mut txt: i32) {
        (unsafe { cnc_printf(c"%s\n".as_ptr() as *const c_char, (txt)) });
        (unsafe { Emergency_Exit_103(1) });
    }
pub unsafe fn Detach(&mut self, mut object: *mut ObjectClass) {
        if ((self.GrabbedObject) == (object)) {
            self.GrabbedObject = std::ptr::null_mut();
        }
    }
pub unsafe fn Get_Waypoint_Name(this: *mut Self, mut wayptname: *mut c_char) -> bool {
        let mut cancel: bool = false;
        (*wayptname.offset((0) as isize)) = (0 as c_char);
        let mut commands: *mut ControlClass = std::ptr::null_mut();
        let mut button: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_3(&raw mut button,
                (anon_167_BUTTON_OK as i32),
                913,
                ((((TextPrintType_TPF_CENTER_T as i32) | (9)) | (16)) as TextPrintType),
                (anon_166_D_BUTTON_X as i32),
                (anon_166_D_BUTTON_Y as i32),
                (anon_166_D_BUTTON_W as i32)
            );
        let mut cancelbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct_3(&raw mut cancelbtn,
                (anon_167_BUTTON_CANCEL as i32),
                912,
                ((((TextPrintType_TPF_CENTER_T as i32) | (9)) | (16)) as TextPrintType),
                (anon_166_D_CANCEL_X as i32),
                (anon_166_D_CANCEL_Y as i32),
                (anon_166_D_CANCEL_W as i32)
            );
        let mut editbtn: EditClass = std::mem::zeroed();
    EditClass::construct(&raw mut editbtn,
                (anon_167_BUTTON_EDIT as i32),
                wayptname,
                3,
                (unsafe { operator_bitor_16(TextPrintType_TPF_EFNT, TextPrintType_TPF_NOSHADOW,) }),
                (anon_166_D_EDIT_X as i32),
                (anon_166_D_EDIT_Y as i32),
                (anon_166_D_EDIT_W as i32),
                -1_i32,
                (EditClass_EditEnum_ALPHANUMERIC as i32)
            );
        (unsafe {
            Set_Logic_Page_81((*SeenBuff_30_get_mut()))
        });
        commands = ((&raw mut button) as *mut ControlClass);
        (unsafe { ControlClass::Add_Tail((&raw mut cancelbtn) as *mut ControlClass, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail((&raw mut editbtn) as *mut ControlClass, &mut (*commands)) });
        (unsafe { EditClass::Set_Focus(&raw mut editbtn) });
        let mut firsttime: bool = true;
        let mut display: bool = true;
        let mut process: bool = true;
        'loop_: while process {
            if (((*Session_40_get_mut()).Type) == (0)) {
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
                                &raw mut (*SeenPage_38_get_mut()),
                            )
                        });
                        (unsafe {
                            PaletteClass::Set(
                                &raw mut (*GamePalette_39_get_mut()),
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
                                &raw mut (*SeenPage_38_get_mut()),
                            )
                        });
                        (unsafe {
                            PaletteClass::Set(
                                &raw mut (*GamePalette_39_get_mut()),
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
                &raw mut (*Map_52_get_mut()),
                true,
            )
        });
        if cancel {
            return (false);
        }
        return (true);
    }
pub unsafe fn Update_Waypoint(this: *mut Self, mut waypt_idx: i32) {
        let mut cell: i32 = 0_i32;
        cell = (*Scen_25_get_mut()).Waypoint
            [(waypt_idx) as usize];
        if ((cell) != (-1_i32)) {
            if (((*Scen_25_get_mut()).Waypoint[(0) as usize])
                != (cell))
                && (((*Scen_25_get_mut()).Waypoint
                    [(1) as usize])
                    != (cell))
            {
                (*(unsafe { MouseClass::operator_index(this as *mut MouseClass, cell) })).IsWaypoint = 0;
            }
            (unsafe { Flag_Cell_96(cell) });
        }
        (*Scen_25_get_mut()).Waypoint[(waypt_idx) as usize] =
            (*this).CurrentCell;
        (*(unsafe {
            let _cell: i32 = (*this).CurrentCell;
            MouseClass::operator_index(this as *mut MouseClass, _cell)
        }))
        .IsWaypoint = 1;
        (*this).Changed = 1_u32;
        (unsafe { Flag_Cell_96((*this).CurrentCell) });
    }
pub unsafe fn Select_Object(this: *mut Self) -> i32 {
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut cell: i32 = 0_i32;
        let mut rc: i32 = 0;
        x = (*(*Keyboard_32_get_mut())).MouseQX;
        y = (*(*Keyboard_32_get_mut())).MouseQY;
        cell = (unsafe { Click_Cell_Calc_84(x, y) });
        x = (((x) - ((*this).TacPixelX)) % (24));
        y = (((y) - ((*this).TacPixelY)) % (24));
        object = (unsafe { Cell_Object_85(cell, x, y) });
        if !(!(object).is_null()) {
            if ((unsafe {
                SelectedObjectsType::Count(
                    &raw const (*CurrentObject_50_get_mut()),
                )
            }) != 0)
            {
                (unsafe { MouseClass::Unselect_All(this as *mut MouseClass) });
                (unsafe { MapEditClass::Popup_Controls(this) });
            }
            rc = -1_i32;
        } else {
            if (!((unsafe {
                SelectedObjectsType::Count(
                    &raw const (*CurrentObject_50_get_mut()),
                )
            }) != 0))
                || (((unsafe {
                    SelectedObjectsType::Count(
                        &raw const (*CurrentObject_50_get_mut()),
                    )
                }) != 0)
                    && ((object)
                        != (*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*CurrentObject_50_get_mut()),
                                0,
                            )
                        }))))
            {
                (unsafe { MouseClass::Unselect_All(this as *mut MouseClass) });
                (unsafe { ObjectClass::Select(&raw mut (*object)) });
                (unsafe { Set_Default_Mouse_91(0) });
                (unsafe { Override_Mouse_Shape_92(0) });
                (unsafe { MapEditClass::Popup_Controls(this) });
            }
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HidPage_29_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw_83(true) });
        return (rc);
    }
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
                &raw mut (*Map_52_get_mut()),
                (*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_50_get_mut()),
                        0,
                    )
                })),
            )
        });
        if !(obj).is_null() {
            (unsafe { MouseClass::Unselect_All(this as *mut MouseClass) });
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
                        &raw mut (*CurrentObject_50_get_mut()),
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
        (*ScenarioInit_33_get_mut()).postfix_inc();
        (unsafe {
            MouseClass::Set_Tactical_Position(this as *mut MouseClass,
                (unsafe {
                    let _x: i16 = (unsafe { Cell_To_Lepton_7(tcell_x) });
                    let _y: i16 = (unsafe { Cell_To_Lepton_7(tcell_y) });
                    XY_Coord_1(_x, _y)
                }),
            )
        });
        (*ScenarioInit_33_get_mut()).postfix_dec();
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HidPage_29_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw_83(true) });
    }
pub unsafe fn Popup_Controls(this: *mut Self) {
        let mut objtype: *const TechnoTypeClass = std::ptr::null();
        let mut owner: HousesType = (0 as c_char);
        let mut mission_index: i32 = 0_i32;
        let mut strength: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        (unsafe { Remove_A_Button_95((&raw mut (*(*this).HouseList) as *mut GadgetClass)) });
        (unsafe { Remove_A_Button_95((&raw mut (*(*this).MissionList) as *mut GadgetClass)) });
        (unsafe { Remove_A_Button_95((&raw mut (*(*this).HealthGauge) as *mut GadgetClass)) });
        (unsafe { Remove_A_Button_95((&raw mut (*(*this).HealthText) as *mut GadgetClass)) });
        (unsafe { Remove_A_Button_95((&raw mut (*(*this).FacingDial) as *mut GadgetClass)) });
        (unsafe { Remove_A_Button_95((&raw mut (*(*this).BaseGauge) as *mut GadgetClass)) });
        (unsafe { Remove_A_Button_95((&raw mut (*(*this).BaseLabel) as *mut GadgetClass)) });
        (unsafe { Remove_A_Button_95((&raw mut (*(*this).MapArea) as *mut GadgetClass)) });
        (unsafe { Remove_A_Button_95((&raw mut (*(*this).Sellable) as *mut GadgetClass)) });
        (unsafe { Remove_A_Button_95((&raw mut (*(*this).Rebuildable) as *mut GadgetClass)) });
        if !((unsafe {
            SelectedObjectsType::Count(
                &raw const (*CurrentObject_50_get_mut()),
            )
        }) != 0)
        {
            (unsafe { Add_A_Button_94((&raw mut (*(*this).BaseGauge) as *mut GadgetClass)) });
            (unsafe { Add_A_Button_94((&raw mut (*(*this).BaseLabel) as *mut GadgetClass)) });
            (unsafe { Add_A_Button_94((&raw mut (*(*this).MapArea) as *mut GadgetClass)) });
            return;
        }
        if !(unsafe {
            ObjectClass::Is_Techno(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_50_get_mut()),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) {
            (unsafe { Add_A_Button_94((&raw mut (*(*this).BaseGauge) as *mut GadgetClass)) });
            (unsafe { Add_A_Button_94((&raw mut (*(*this).BaseLabel) as *mut GadgetClass)) });
            (unsafe { Add_A_Button_94((&raw mut (*(*this).MapArea) as *mut GadgetClass)) });
            return;
        }
        objtype = ((unsafe {
            ObjectClass::Class_Of(
                &raw mut (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_50_get_mut()),
                        0,
                    )
                }))),
            )
        }) as *const TechnoTypeClass);
        owner = (unsafe {
            ObjectClass::Owner(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_50_get_mut()),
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
                                &raw mut (*CurrentObject_50_get_mut()),
                                0,
                            )
                        }))
                        .cast_const()),
                    )
                }) == ((*MapEditMissions_55_get_mut())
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
                        &raw mut (*CurrentObject_50_get_mut()),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) * (256));
        'switch: {
            match { (unsafe { ObjectTypeClass::What_Am_I(&raw const (*objtype) as *const ObjectTypeClass) }) } {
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
                    (unsafe { GaugeClass::Set_Value((&raw mut (*(*this).HealthGauge)) as *mut GaugeClass, strength) });
                    (unsafe {
                        cnc_sprintf(
                            (*HealthBuf_54_get_mut())
                                .as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([((*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_50_get_mut()),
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
                                            &raw mut (*CurrentObject_50_get_mut()),
                                            0,
                                        )
                                    }))
                                        as *mut TechnoClass))
                                        .PrimaryFacing,
                                )
                            }),
                        )
                    });
                    (unsafe { Add_A_Button_94((&raw mut (*(*this).HealthGauge) as *mut GadgetClass)) });
                    (unsafe { Add_A_Button_94((&raw mut (*(*this).HouseList) as *mut GadgetClass)) });
                    (unsafe {
                        ListClass::Set_Selected_Index(&raw mut (*(*this).HouseList), (owner as i32))
                    });
                    (unsafe { Add_A_Button_94((&raw mut (*(*this).MissionList) as *mut GadgetClass)) });
                    (unsafe { Add_A_Button_94((&raw mut (*(*this).HealthText) as *mut GadgetClass)) });
                    (unsafe { Add_A_Button_94((&raw mut (*(*this).FacingDial) as *mut GadgetClass)) });
                    break 'switch;
                }
                __v if __v == (anon_17_RTTI_BUILDINGTYPE as i32) => {
                    (unsafe { GaugeClass::Set_Value((&raw mut (*(*this).HealthGauge)) as *mut GaugeClass, strength) });
                    (unsafe {
                        cnc_sprintf(
                            (*HealthBuf_54_get_mut())
                                .as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([((*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_50_get_mut()),
                                    0,
                                )
                            })))
                            .Strength)
                                .into()]),
                        )
                    });
                    (unsafe { Add_A_Button_94((&raw mut (*(*this).HealthGauge) as *mut GadgetClass)) });
                    (unsafe { Add_A_Button_94((&raw mut (*(*this).HouseList) as *mut GadgetClass)) });
                    (unsafe {
                        ListClass::Set_Selected_Index(&raw mut (*(*this).HouseList), (owner as i32))
                    });
                    (unsafe { Add_A_Button_94((&raw mut (*(*this).HealthText) as *mut GadgetClass)) });
                    (unsafe { Add_A_Button_94((&raw mut (*(*this).Sellable) as *mut GadgetClass)) });
                    if (*((*(unsafe {
                        SelectedObjectsType::operator_index(
                            &raw mut (*CurrentObject_50_get_mut()),
                            0,
                        )
                    })) as *mut BuildingClass))
                        .IsAllowedToSell
                    {
                        (unsafe { GadgetClass::Turn_On((&raw mut (*(*this).Sellable) as *mut GadgetClass)) });
                    } else {
                        (unsafe { GadgetClass::Turn_Off((&raw mut (*(*this).Sellable) as *mut GadgetClass)) });
                    }
                    (unsafe { Add_A_Button_94((&raw mut (*(*this).Rebuildable) as *mut GadgetClass)) });
                    if (*((*(unsafe {
                        SelectedObjectsType::operator_index(
                            &raw mut (*CurrentObject_50_get_mut()),
                            0,
                        )
                    })) as *mut BuildingClass))
                        .IsToRebuild
                    {
                        (unsafe { GadgetClass::Turn_On((&raw mut (*(*this).Rebuildable) as *mut GadgetClass)) });
                    } else {
                        (unsafe { GadgetClass::Turn_Off((&raw mut (*(*this).Rebuildable) as *mut GadgetClass)) });
                    }
                    if (*objtype).IsTurretEquipped {
                        (unsafe {
                            Dial8Class::Set_Direction(
                                &raw mut (*(*this).FacingDial),
                                (unsafe {
                                    FacingClass::to_i32(
                                        &raw const (*((*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*CurrentObject_50_get_mut()),
                                                0,
                                            )
                                        }))
                                            as *mut TechnoClass))
                                            .PrimaryFacing,
                                    )
                                }),
                            )
                        });
                        (unsafe { Add_A_Button_94((&raw mut (*(*this).FacingDial) as *mut GadgetClass)) });
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        (unsafe { Add_A_Button_94((&raw mut (*(*this).BaseGauge) as *mut GadgetClass)) });
        (unsafe { Add_A_Button_94((&raw mut (*(*this).BaseLabel) as *mut GadgetClass)) });
        (unsafe { Add_A_Button_94((&raw mut (*(*this).MapArea) as *mut GadgetClass)) });
    }
pub unsafe fn Grab_Object(this: *mut Self) {
        let mut cell: i32 = 0_i32;
        if ((unsafe {
            SelectedObjectsType::Count(
                &raw const (*CurrentObject_50_get_mut()),
            )
        }) != 0)
        {
            (*this).GrabbedObject = (*(unsafe {
                SelectedObjectsType::operator_index(
                    &raw mut (*CurrentObject_50_get_mut()),
                    0,
                )
            }));
            cell = (unsafe { Coord_Cell_11((*(*this).GrabbedObject).Coord) });
            (*this).GrabOffset = ((cell) - ((*this).ZoneCell));
        }
    }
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
                new_coord = Default::default();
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
                new_coord = Default::default();
            }
        }
        if ((new_coord) != 0) {
            if ((unsafe {
                ObjectClass::What_Am_I(&raw const (*((*this).GrabbedObject).cast_const()))
            }) == (anon_17_RTTI_BUILDING as i32))
                && (!(unsafe {
                    BaseClass::Get_Node(
                        &raw mut (*Base_24_get_mut()),
                        ((*this).GrabbedObject as *mut BuildingClass),
                    )
                })
                .is_null())
            {
                (*(unsafe {
                    BaseClass::Get_Node(
                        &raw mut (*Base_24_get_mut()),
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
pub unsafe fn Change_House(this: *mut Self, mut newhouse: HousesType) -> bool {
        let mut tp: *mut TechnoClass = std::ptr::null_mut();
        if !((unsafe {
            SelectedObjectsType::Count(
                &raw const (*CurrentObject_50_get_mut()),
            )
        }) != 0)
        {
            return (false);
        }
        if !(unsafe {
            ObjectClass::Is_Techno(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_50_get_mut()),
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
                        &raw mut (*CurrentObject_50_get_mut()),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) == (anon_17_RTTI_BUILDING as i32))
            && (unsafe {
                BaseClass::Is_Node(
                    &raw mut (*Base_24_get_mut()),
                    ((*(unsafe {
                        SelectedObjectsType::operator_index(
                            &raw mut (*CurrentObject_50_get_mut()),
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
                &raw mut (*CurrentObject_50_get_mut()),
                0,
            )
        })) as *mut TechnoClass);
        (*tp).House = (unsafe { HouseClass::As_Pointer((newhouse as i32)) });
        (*tp).IsOwnedByPlayer = false;
        if (((*tp).House) == (*PlayerPtr_18_get_mut())) {
            (*tp).IsOwnedByPlayer = true;
        }
        return (true);
    }
pub unsafe fn One_Time(&mut self) {
        (unsafe { MouseClass::One_Time(&mut *(self as *mut MapEditClass as *mut MouseClass)) });
        self.MapArea = {
            let mut __p: *mut ControlClass = Box::leak(Box::new(std::mem::zeroed()));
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
            let mut __p: *mut ListClass = Box::leak(Box::new(std::mem::zeroed()));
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
            let mut house: HousesType = HousesType_HOUSE_FIRST;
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
            let mut __p: *mut ListClass = Box::leak(Box::new(std::mem::zeroed()));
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
            let mut i: i32 = 0;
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
                                    (*MapEditMissions_55_get_mut())[(i) as usize],
                                )
                            }),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        self.HealthGauge = {
            let mut __p: *mut TriColorGaugeClass =
                Box::leak(Box::new(std::mem::zeroed()));
            TriColorGaugeClass::construct(__p, 513, 200, 170, 50, 10);
            __p
        };
        (unsafe { TriColorGaugeClass::Use_Thumb(&raw mut (*self.HealthGauge), true) });
        (unsafe { GaugeClass::Set_Maximum((&raw mut (*self.HealthGauge)) as *mut GaugeClass, 256) });
        (unsafe { TriColorGaugeClass::Set_Red_Limit(&raw mut (*self.HealthGauge), ((63) - (1))) });
        (unsafe {
            TriColorGaugeClass::Set_Yellow_Limit(&raw mut (*self.HealthGauge), ((127) - (1)))
        });
        (*HealthBuf_54_get_mut())[(0) as usize] =
            (0 as c_char);
        self.HealthText = {
            let mut __p: *mut TextLabelClass = Box::leak(Box::new(std::mem::zeroed()));
            TextLabelClass::construct_1(
                __p,
                (*HealthBuf_54_get_mut()).as_mut_ptr(),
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
            let mut __p: *mut TextButtonClass = Box::leak(Box::new(std::mem::zeroed()));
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
            let mut __p: *mut TextButtonClass = Box::leak(Box::new(std::mem::zeroed()));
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
            let mut __p: *mut Dial8Class = Box::leak(Box::new(std::mem::zeroed()));
            Dial8Class::construct_1(__p, 514, 160, 160, 30, 30, (0 as i32));
            __p
        };
        self.BaseGauge = {
            let mut __p: *mut GaugeClass = Box::leak(Box::new(std::mem::zeroed()));
            GaugeClass::construct_1(__p, 515, 250, 0, 50, 8);
            __p
        };
        self.BaseLabel = {
            let mut __p: *mut TextLabelClass = Box::leak(Box::new(std::mem::zeroed()));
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
                (*Scen_25_get_mut()).Percent,
            )
        });
    }
pub unsafe fn Init_IO(&mut self) {
        if !(*Debug_Map_41_get_mut()) {
            (unsafe { MouseClass::Init_IO(&mut *(self as *mut MapEditClass as *mut MouseClass)) });
        } else {
            (*Buttons_51_get_mut()) = std::ptr::null_mut();
            (unsafe { Add_A_Button_94((&raw mut (*self.BaseGauge) as *mut GadgetClass)) });
            (unsafe { Add_A_Button_94((&raw mut (*self.BaseLabel) as *mut GadgetClass)) });
            (unsafe { Add_A_Button_94((&raw mut (*self.MapArea) as *mut GadgetClass)) });
        }
    }
pub unsafe fn AI(&mut self, mut input: *mut i32, mut x: i32, mut y: i32) {
        let mut rc: i32 = 0_i32;
        let mut mission: MissionType = (0 as c_char);
        let mut strength: i32 = 0_i32;
        let mut cell: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut found: i32 = 0_i32;
        let mut waypt_idx: i32 = 0_i32;
        let mut node: *mut BaseNodeClass = std::ptr::null_mut();
        let mut house: HousesType = (0 as c_char);
        let mut wayname: [c_char; 4] = [(0 as c_char); 4];
        if (*Debug_Flag_43_get_mut()) {
            if (((*input) == (264))
                && (((*Session_40_get_mut()).Type) == (0)))
                || ((*input) == ((264) | (65536)))
            {
                (*ScenarioInit_33_get_mut()) = 0;
                if (*Debug_Map_41_get_mut())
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
                            &raw mut (*HidPage_29_get_mut()),
                        )
                    });
                    (unsafe { Flag_To_Redraw_83(true) });
                    (unsafe { MouseClass::Render((self as *mut MapEditClass) as *mut MouseClass) });
                    if ((rc) == (0)) {
                        if ((unsafe { MapEditClass::Save_Scenario((self as *mut MapEditClass)) })
                            != (0))
                        {
                            (*input) = 0;
                        } else {
                            self.Changed = 0_u32;
                            (unsafe {
                                Go_Editor_102(
                                    !(*Debug_Map_41_get_mut()),
                                )
                            });
                        }
                    } else {
                        (unsafe {
                            Go_Editor_102(
                                !(*Debug_Map_41_get_mut()),
                            )
                        });
                    }
                } else {
                    if !(*Debug_Map_41_get_mut()) {
                        self.Changed = 0_u32;
                    }
                    (unsafe {
                        GaugeClass::Set_Value(
                            &raw mut (*self.BaseGauge),
                            (*Scen_25_get_mut()).Percent,
                        )
                    });
                    (unsafe {
                        Go_Editor_102(
                            !(*Debug_Map_41_get_mut()),
                        )
                    });
                }
            }
        }
        if !(*Debug_Map_41_get_mut()) {
            (unsafe { MouseClass::AI(&mut *(self as *mut MapEditClass as *mut MouseClass), input, x, y) });
            return;
        }
        (*Frame_45_get_mut()).postfix_inc();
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
                (unsafe { MouseClass::Set_Cursor_Pos_5((self as *mut MapEditClass) as *mut MouseClass, cell) });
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
                            &raw const (*CurrentObject_50_get_mut()),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            ObjectClass::Unselect(
                                &raw mut (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*CurrentObject_50_get_mut()),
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
                    (*Debug_Passable_42_get_mut()) =
                        (((*Debug_Passable_42_get_mut())
                            as i32)
                            == (false as i32));
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*HidPage_29_get_mut()),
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
                                &raw const (*CurrentObject_50_get_mut()),
                            )
                        }) != 0)
                        {
                            (unsafe {
                                ObjectClass::Unselect(
                                    &raw mut (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*CurrentObject_50_get_mut()),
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
                                    &raw mut (*HidPage_29_get_mut()),
                                )
                            });
                            (unsafe { Flag_To_Redraw_83(true) });
                            (unsafe { MouseClass::Render((self as *mut MapEditClass) as *mut MouseClass) });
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
                                        &raw mut (*HidPage_29_get_mut()),
                                    )
                                });
                                (unsafe { Flag_To_Redraw_83(true) });
                                (unsafe { MouseClass::Render((self as *mut MapEditClass) as *mut MouseClass) });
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
                        (*ScenarioInit_33_get_mut())
                            .postfix_inc();
                        (unsafe {
                            MouseClass::Set_Tactical_Position((self as *mut MapEditClass) as *mut MouseClass,
                                (*Scen_25_get_mut()).Waypoint
                                    [(0) as usize],
                            )
                        });
                        (*ScenarioInit_33_get_mut())
                            .postfix_dec();
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*HidPage_29_get_mut()),
                            )
                        });
                        (unsafe { Flag_To_Redraw_83(true) });
                        (unsafe { MouseClass::Render((self as *mut MapEditClass) as *mut MouseClass) });
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((263) | (32768)) => {
                    if ((self.CurrentCell) != (0)) {
                        cell = (*Scen_25_get_mut()).Waypoint
                            [(0) as usize];
                        if ((cell) != (-1_i32)) {
                            found = 0;
                            i = 0;
                            'loop_: while ((i) < (10)) {
                                'for_body: {
                                    if ((i) != (0))
                                        && (((*Scen_25_get_mut())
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
                                    MouseClass::operator_index((self as *mut MapEditClass) as *mut MouseClass,
                                        cell,
                                    )
                                }))
                                .IsWaypoint = 0;
                                (unsafe { Flag_Cell_96(cell) });
                            }
                        }
                        (*Scen_25_get_mut()).Waypoint
                            [(0) as usize] = self.CurrentCell;
                        (*(unsafe {
                            let _cell: i32 = self.CurrentCell;
                            MouseClass::operator_index((self as *mut MapEditClass) as *mut MouseClass,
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
                            == ((*Scen_25_get_mut()).Waypoint
                                [(0) as usize]))
                    {
                        break 'switch;
                    }
                    cell = (*Scen_25_get_mut()).Waypoint
                        [(1) as usize];
                    if ((cell) != (-1_i32)) {
                        found = 0;
                        i = 0;
                        'loop_: while ((i) < (10)) {
                            'for_body: {
                                if ((i) != (1))
                                    && (((*Scen_25_get_mut())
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
                                MouseClass::operator_index((self as *mut MapEditClass) as *mut MouseClass,
                                    cell,
                                )
                            }))
                            .IsWaypoint = 0;
                            (unsafe { Flag_Cell_96(cell) });
                        }
                    }
                    (*Scen_25_get_mut()).Waypoint
                        [(1) as usize] = self.CurrentCell;
                    (*(unsafe {
                        let _cell: i32 = self.CurrentCell;
                        MouseClass::operator_index((self as *mut MapEditClass) as *mut MouseClass, _cell)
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
                        let mut waynm: i32 = 0;
                        if (cnc_strlen((wayname.as_mut_ptr()).cast_const()) != 0) {
                            wayname[(0) as usize] = (({
                                let mut __tmp_0 = { (wayname[(0) as usize] as i32) };
                                if (0..=255).contains(&__tmp_0) {
                                    (__tmp_0 as u8).to_ascii_uppercase() as i32
                                } else {
                                    __tmp_0
                                }
                            })
                                as c_char);
                            wayname[(1) as usize] = (({
                                let mut __tmp_1 = { (wayname[(1) as usize] as i32) };
                                if (0..=255).contains(&__tmp_1) {
                                    (__tmp_1 as u8).to_ascii_uppercase() as i32
                                } else {
                                    __tmp_1
                                }
                            })
                                as c_char);
                            if ((wayname[(0) as usize] as i32) >= (('A' as c_char) as i32))
                                && ((wayname[(0) as usize] as i32)
                                    <= (('Z' as c_char) as i32))
                            {
                                waynm = ((wayname[(0) as usize] as i32)
                                    - (('A' as c_char) as i32));
                                if ((wayname[(1) as usize] as i32)
                                    >= (('A' as c_char) as i32))
                                    && ((wayname[(1) as usize] as i32)
                                        <= (('Z' as c_char) as i32))
                                {
                                    waynm = ((((waynm) + (1)) * (26))
                                        + ((wayname[(1) as usize] as i32)
                                            - (('A' as c_char) as i32)));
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
                                if (((*Scen_25_get_mut())
                                    .Waypoint[(i) as usize])
                                    == (self.CurrentCell))
                                {
                                    (*Scen_25_get_mut())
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
                        if (((*Scen_25_get_mut()).Waypoint
                            [(0) as usize])
                            != (self.CurrentCell))
                            && (((*Scen_25_get_mut())
                                .Waypoint[(1) as usize])
                                != (self.CurrentCell))
                        {
                            (*(unsafe {
                                let _cell: i32 = self.CurrentCell;
                                MouseClass::operator_index((self as *mut MapEditClass) as *mut MouseClass,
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
                            &raw mut (*(*Keyboard_32_get_mut())),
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
                                        &raw const (*CurrentObject_50_get_mut()),
                                    )
                                }) != 0)
                                    && (((unsafe {
                                        TickCountClass::to_u32_2(
                                            &raw const (*TickCount_44_get_mut()),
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
                                            let _x: i32 = (*(*Keyboard_32_get_mut()))
                                            .MouseQX;
                                            let _y: i32 = (*(*Keyboard_32_get_mut()))
                                            .MouseQY;
                                            Click_Cell_Calc_84(_x, _y)
                                        });
                                        (unsafe {
                                            GraphicBufferClass::Clear(
                                                &raw mut (*HidPage_29_get_mut()),
                                            )
                                        });
                                        (unsafe { Flag_To_Redraw_83(true) });
                                        (unsafe {
                                            MouseClass::Render((self as *mut MapEditClass) as *mut MouseClass)
                                        });
                                    }
                                }
                            }
                        }
                        self.LastClickTime = (unsafe {
                            TickCountClass::operator_call(
                                &raw const (*TickCount_44_get_mut()),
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
                            &raw const (*CurrentObject_50_get_mut()),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            ObjectClass::Move(
                                &raw mut (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*CurrentObject_50_get_mut()),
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
                            &raw const (*CurrentObject_50_get_mut()),
                        )
                    }) != 0)
                    {
                        if (unsafe {
                            TriggerRef::Is_Valid(
                                &raw const (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*CurrentObject_50_get_mut()),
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
                                            &raw mut (*CurrentObject_50_get_mut()),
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
                                            &raw mut (*CurrentObject_50_get_mut()),
                                            0,
                                        )
                                    }))
                                    .cast_const()),
                                )
                            }) == (anon_17_RTTI_BUILDING as i32))
                                && (unsafe {
                                    BaseClass::Is_Node(
                                        &raw mut (*Base_24_get_mut()),
                                        ((*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*CurrentObject_50_get_mut()),
                                                0,
                                            )
                                        }))
                                            as *mut BuildingClass),
                                    )
                                })
                            {
                                node = (unsafe {
                                    BaseClass::Get_Node(
                                        &raw mut (*Base_24_get_mut()),
                                        ((*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*CurrentObject_50_get_mut()),
                                                0,
                                            )
                                        }))
                                            as *mut BuildingClass),
                                    )
                                });
                                (unsafe {
                                    DynamicVectorClass_BaseNodeClass_::Delete(
                                        &raw mut (*Base_24_get_mut())
                                        .Nodes,
                                        &(*node),
                                    )
                                });
                            }
                            {
                                let mut __p = (*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*CurrentObject_50_get_mut()),
                                        0,
                                    )
                                }));
                                if !__p.is_null() {

                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                            (unsafe { MapEditClass::Popup_Controls((self as *mut MapEditClass)) });
                        }
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*HidPage_29_get_mut()),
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
                                        MouseClass::operator_index((self as *mut MapEditClass) as *mut MouseClass,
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
                                            MouseClass::operator_index((self as *mut MapEditClass) as *mut MouseClass,
                                                _cell,
                                            )
                                        }))
                                        .Trigger,
                                        std::ptr::null_mut(),
                                    )
                                });
                                (unsafe {
                                    GraphicBufferClass::Clear(
                                        &raw mut (*HidPage_29_get_mut()),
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
                                    &raw mut (*(*Buttons_51_get_mut())),
                                    509,
                                )
                            }) as *mut ListClass)),
                        )
                    }) as HousesType);
                    if (((unsafe {
                        ObjectClass::Owner(
                            &raw const (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_50_get_mut()),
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
                            &raw mut (*HidPage_29_get_mut()),
                        )
                    });
                    (unsafe {
                        GadgetClass::Flag_List_To_Redraw(
                            &raw mut (*(*Buttons_51_get_mut())),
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
                                    &raw mut (*CurrentObject_50_get_mut()),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) == (anon_17_RTTI_BUILDING as i32))
                    {
                        let building: *mut BuildingClass = ((*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*CurrentObject_50_get_mut()),
                                0,
                            )
                        }))
                            as *mut BuildingClass);
                        if (((*(*building).Class).Level) != (-1_i32)) {
                            (*building).IsAllowedToSell =
                                (((*building).IsAllowedToSell as i32) == (false as i32));
                            (unsafe { ObjectClass::Mark((&raw mut (*building)) as *mut ObjectClass, 3) });
                        }
                        if (*building).IsAllowedToSell {
                            (unsafe { GadgetClass::Turn_On((&raw mut (*self.Sellable) as *mut GadgetClass)) });
                        } else {
                            (unsafe { GadgetClass::Turn_Off((&raw mut (*self.Sellable) as *mut GadgetClass)) });
                        }
                    }
                    break 'switch;
                }
                __v if __v == ((511) | (4096)) => {
                    if ((unsafe {
                        ObjectClass::What_Am_I(
                            &raw const (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_50_get_mut()),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) == (anon_17_RTTI_BUILDING as i32))
                    {
                        let building: *mut BuildingClass = ((*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*CurrentObject_50_get_mut()),
                                0,
                            )
                        }))
                            as *mut BuildingClass);
                        if (((*(*building).Class).Level) != (-1_i32)) {
                            (*building).IsToRebuild =
                                (((*building).IsToRebuild as i32) == (false as i32));
                            (unsafe { ObjectClass::Mark((&raw mut (*building)) as *mut ObjectClass, 3) });
                        }
                        if (*building).IsToRebuild {
                            (unsafe { GadgetClass::Turn_On((&raw mut (*self.Rebuildable) as *mut GadgetClass)) });
                        } else {
                            (unsafe { GadgetClass::Turn_Off((&raw mut (*self.Rebuildable) as *mut GadgetClass)) });
                        }
                    }
                    break 'switch;
                }
                __v if __v == ((512) | (4096)) => {
                    if (unsafe {
                        ObjectClass::Is_Techno(
                            &raw const (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_50_get_mut()),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) {
                        mission = (*MapEditMissions_55_get_mut())[(unsafe {
                            ListClass::Current_Index(&raw mut (*self.MissionList))
                        }) as usize];
                        if ((unsafe {
                            ObjectClass::Get_Mission(
                                &raw const (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*CurrentObject_50_get_mut()),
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
                                            &raw mut (*CurrentObject_50_get_mut()),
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
                                    &raw mut (*(*Buttons_51_get_mut())),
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
                                    &raw mut (*CurrentObject_50_get_mut()),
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
                                                    &raw mut (*CurrentObject_50_get_mut()),
                                                    0,
                                                )
                                            }))),
                                        )
                                    }))
                                    .MaxStrength;
                                    let mut _b: fixed = std::mem::zeroed();
                                    fixed::construct_1(
                                        &raw mut _b,
                                        (unsafe {
                                            GaugeClass::Get_Value((&raw const (*self.HealthGauge)) as *const GaugeClass)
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
                                    &raw mut (*CurrentObject_50_get_mut()),
                                    0,
                                )
                            })))
                            .Strength))
                        {
                            (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_50_get_mut()),
                                    0,
                                )
                            })))
                            .Strength = strength;
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*HidPage_29_get_mut()),
                                )
                            });
                            (unsafe { Flag_To_Redraw_83(true) });
                            self.Changed = 1_u32;
                        }
                        (unsafe {
                            cnc_sprintf(
                                (*HealthBuf_54_get_mut())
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
                                    &raw mut (*CurrentObject_50_get_mut()),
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
                                        &raw mut (*CurrentObject_50_get_mut()),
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
                                            &raw mut (*CurrentObject_50_get_mut()),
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
                                            &raw mut (*CurrentObject_50_get_mut()),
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
                                                &raw mut (*CurrentObject_50_get_mut()),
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
                                    &raw mut (*HidPage_29_get_mut()),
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
                    }) != ((*Scen_25_get_mut()).Percent))
                    {
                        (*Scen_25_get_mut()).Percent = (unsafe {
                            GaugeClass::Get_Value(&raw const (*(self.BaseGauge).cast_const()))
                        });
                        (unsafe {
                            MapEditClass::Build_Base_To(
                                (self as *mut MapEditClass),
                                (*Scen_25_get_mut()).Percent,
                            )
                        });
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*HidPage_29_get_mut()),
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
        (unsafe { MouseClass::AI(&mut *(self as *mut MapEditClass as *mut MouseClass), input, x, y) });
    }
    pub unsafe fn Draw_It(&mut self, forced: bool) {
        let mut label: *const c_char = std::ptr::null();
        let mut buf: [c_char; 40] = [(0 as c_char); 40];
        let mut tptr: *const c_char = std::ptr::null();
        (unsafe { MouseClass::Draw_It(&mut *(self as *mut MapEditClass as *mut MouseClass), forced) });
        if !(*Debug_Map_41_get_mut()) {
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
        if !(!(*Buttons_51_get_mut()).is_null()) {
            return;
        }
        if forced {
            if ((unsafe {
                SelectedObjectsType::Count(
                    &raw const (*CurrentObject_50_get_mut()),
                )
            }) != 0)
            {
                label = (unsafe {
                    Text_String_98(
                        (unsafe {
                            ObjectClass::Full_Name(
                                &raw const (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*CurrentObject_50_get_mut()),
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
                    cnc_sprintf(
                        buf.as_mut_ptr(),
                        c"%s (%d)".as_ptr(),
                        Box::new([
                            CrtArg::Str(tptr),
                            (unsafe {
                                ObjectClass::As_Target(
                                    &raw const (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*CurrentObject_50_get_mut()),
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
                        (&mut (*ColorRemaps_37_get_mut())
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
    pub unsafe fn Scroll_Map(&mut self, facing: i32, distance: *mut i32, really: bool) -> bool {
        if (*Debug_Map_41_get_mut()) {
            if really {
                (unsafe { Flag_To_Redraw_83(true) });
            }
        }
        return (unsafe { MouseClass::Scroll_Map(&mut *(self as *mut MapEditClass as *mut MouseClass), facing, distance, really) });
    }
    pub unsafe fn Read_INI(&mut self, ini: *mut CCINIClass) {
        (unsafe { Mono_Printf_105(c"We are in Read_INI\n".as_ptr(), Box::new([])) });
        (unsafe { MouseClass::Read_INI(&mut *(self as *mut MapEditClass as *mut MouseClass), ini) });
        (unsafe {
            GaugeClass::Set_Value(
                &raw mut (*self.BaseGauge),
                (*Scen_25_get_mut()).Percent,
            )
        });
        (unsafe { Mono_Clear_Screen_104() });
        (unsafe {
            Mono_Printf_105(
                c"Scen.Percent = %d".as_ptr(),
                Box::new([
                    ((*Scen_25_get_mut()).Percent).into(),
                ]),
            )
        });
    }
    pub unsafe fn Write_INI(&mut self, ini: *mut CCINIClass) {
        (unsafe { MouseClass::Write_INI(&mut *(self as *mut MapEditClass as *mut MouseClass), ini) });
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TickCount_44_SyncCell<T>(T);
impl<T> std::ops::Deref for TickCount_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TickCount_44_SyncCell<T> {}
unsafe impl<T> Send for TickCount_44_SyncCell<T> {}

unsafe fn __static_init_TickCount_44() -> TickCount_44_SyncCell<TickCountClass> {
    TickCount_44_SyncCell(unsafe {  <TickCountClass>::default()
    })
}

/// The static, initialised exactly once.
pub static TickCount_44: std::sync::OnceLock<TickCount_44_SyncCell<TickCountClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TickCount_44_get() -> &'static TickCountClass {
    &TickCount_44.get_or_init(|| unsafe { __static_init_TickCount_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TickCount_44_get_mut() -> &'static mut TickCountClass {
    let cell = TickCount_44.get_or_init(|| unsafe { __static_init_TickCount_44() });
    &mut (*(cell as *const TickCount_44_SyncCell<TickCountClass> as *mut TickCount_44_SyncCell<TickCountClass>)).0
}
impl TickCountClass {
pub unsafe fn operator_call(this: *const Self) -> u32 {
        return ((*record_28_get_mut()).TickCountValue);
    }
pub unsafe fn to_u32_2(this: *const Self) -> u32 {
        return ((*record_28_get_mut()).TickCountValue);
    }
}

pub unsafe fn KN_To_Facing_106(mut input: i32) -> i32 {
    return (((input) & (255)) as i32);
}
impl KeyboardClass {
    pub unsafe fn Down(this: *mut Self, mut key: i32) -> bool {
        return (((*record_28_get_mut()).DownResult) != (0));
    }
}

pub unsafe fn Fancy_Text_Print_107(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut scheme: *mut RemapControlType,
    mut color: i32,
    mut flags: TextPrintType,
    mut value: i32,
) {
    (*record_28_get_mut())
        .FancyTextCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut c_char = (*record_28_get_mut())
            .LastFancyText
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
        copy_str_69(_dst, text, _size)
    });
    (*record_28_get_mut()).LastFancyFlags = (flags as i32);
}
pub unsafe fn CNC_MAPEDIT_Record_Get() -> *mut MapeditStubRecord {
    return (&raw mut (*record_28_get_mut())
        as *mut MapeditStubRecord);
}
pub unsafe fn CNC_MAPEDIT_Record_Reset() {
    {
        let mut byte_0 = ((&raw mut (*record_28_get_mut())
            as *mut MapeditStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapeditStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_28_get_mut())
            as *mut MapeditStubRecord) as *mut c_void)
    };
    {
        let mut byte_0 = ((*ObjectTable_56_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TemplateTypeClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*ObjectTable_56_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*ObjectTable_56_get_mut())[(i) as usize]
                    .TemplateIdx = i;
                {
                    let mut k: i32 = 0;
                    'loop__4: while ((k) < (16)) {
                        'for_body_4: {
                            (*ObjectTable_56_get_mut())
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
        let mut byte_0 = ((*BldgRefTable_57_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[BuildingTypeClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*BldgRefTable_57_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*BldgRefTable_57_get_mut())[(i) as usize]
                    .TemplateIdx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut byte_0 = ((*PooledObjects_58_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[BuildingClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*PooledObjects_58_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*PooledObjects_58_get_mut())[(i) as usize]
                    .Idx = i;
                (*PooledObjects_58_get_mut())[(i) as usize]
                    .TemplateIdx = i;
                (*PooledObjects_58_get_mut())[(i) as usize]
                    .UnlimboResult = 1;
                (*PooledObjects_58_get_mut())[(i) as usize]
                    .TypePtr =
                    (&mut (*TechnoTypeTable_59_get_mut())
                        [(i) as usize] as *mut TechnoTypeClass);
            }
            i.postfix_inc();
        }
    }
    {
        let mut byte_0 = ((*TechnoTypeTable_59_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TechnoTypeClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TechnoTypeTable_59_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*HouseTable_60_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTable_60_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (*HouseTable_60_get_mut())[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut byte_0 =
            ((&raw mut (*KeyboardInstance_61_get_mut())
                as *mut KeyboardClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*KeyboardInstance_61_get_mut())
            as *mut KeyboardClass) as *mut c_void)
    };
    {
        let mut byte_0 = ((*CellTable_23_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[CellClass; 256]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*CellTable_23_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*Base_24_get_mut())
            as *mut BaseClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<BaseClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Base_24_get_mut()) as *mut BaseClass)
            as *mut c_void)
    };
    (*Base_24_get_mut()).House = HousesType_HOUSE_NONE;
    {
        let mut byte_0 = ((*BaseBuiltTable_66_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[i32; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*BaseBuiltTable_66_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*Scen_25_get_mut()).Percent = 100;
    {
        let mut byte_0 = ((*TriggerTable_20_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TriggerClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TriggerTable_20_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*TriggerTable_20_get_mut())[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut byte_0 = ((*GadgetTable_27_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[GadgetClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*GadgetTable_27_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*HouseTypeTable_19_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseTypeClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTypeTable_19_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (unsafe {
                    cnc_snprintf(
                        (*HouseTypeTable_19_get_mut())
                            [(i) as usize]
                            .IniName
                            .as_mut_ptr() as *mut c_char,
                        24_usize as usize,
                        c"H%d".as_ptr() as *const c_char,
                        ((i) - (1)),
                    )
                });
            }
            i.postfix_inc();
        }
    }
    (*SchemeInstance_64_get_mut()).Bright = 55;
    (*SchemeInstance_64_get_mut()).Shadow = 77;
    (*ObjectCursor_65_get_mut()) = 0;
    (*ScenarioInit_33_get_mut()) = 0;
    (*PlayerPtr_18_get_mut()) = std::ptr::null_mut();
    (*WinW_35_get_mut()) = 152;
    (*WinH_36_get_mut()) = 105;
    {
        let mut byte_0 = ((*WindowList_34_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 4]; 4]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*WindowList_34_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*Debug_Map_41_get_mut()) = false;
    (*Debug_Passable_42_get_mut()) = false;
    (*Debug_Flag_43_get_mut()) = false;
    (*record_28_get_mut()).TickCountValue = 0_u32;
    (*record_28_get_mut()).DownResult = 0;
    (*Frame_45_get_mut()) = 0;
    (*UnknownKey_67_get_mut()) = 0;
    (*Session_40_get_mut()).Type = 0;
    {
        let mut byte_0 = ((*ColorRemaps_37_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[RemapControlType; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*ColorRemaps_37_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*ColorRemaps_37_get_mut())
        [(PlayerColorType_PCOLOR_BROWN) as usize]
        .Shadow = 103;
    (*ColorRemaps_37_get_mut())
        [(PlayerColorType_PCOLOR_GREY) as usize]
        .Shadow = 102;
    {
        let mut byte_0 = ((&raw mut (*CurrentObject_50_get_mut())
            as *mut SelectedObjectsType) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SelectedObjectsType>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*CurrentObject_50_get_mut())
            as *mut SelectedObjectsType) as *mut c_void)
    };
    (*Buttons_51_get_mut()) = std::ptr::null_mut();
    (*MapCellX_46_get_mut()) = {
        (*MapCellY_47_get_mut()) = {
            (*MapCellWidth_48_get_mut()) = {
                (*MapCellHeight_49_get_mut()) = 0;
                (*MapCellHeight_49_get_mut())
            };
            (*MapCellWidth_48_get_mut())
        };
        (*MapCellY_47_get_mut())
    };
    if !(*ActiveEditor_53_get_mut()).is_null() {
        (*(*ActiveEditor_53_get_mut())).ObjCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*(*ActiveEditor_53_get_mut())).Objects
                        [(i) as usize] = std::ptr::null();
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (9)) {
                'for_body: {
                    (*(*ActiveEditor_53_get_mut())).NumType
                        [(i) as usize] = {
                        (*(*ActiveEditor_53_get_mut()))
                            .TypeOffset[(i) as usize] = 0;
                        (*(*ActiveEditor_53_get_mut()))
                            .TypeOffset[(i) as usize]
                    };
                }
                i.postfix_inc();
            }
        }
    }
}
pub unsafe fn CNC_MAPEDIT_TypeCount_Set(mut category: i32, mut count: i32) {
    if ((category) >= (0)) && ((category) < (9)) {
        (*record_28_get_mut()).TypeCounts
            [(category) as usize] = count;
    }
}
pub unsafe fn CNC_MAPEDIT_Object_Set(mut idx: i32, mut field: i32, mut value: i64) {
    if ((idx) < (0)) || ((idx) >= (64)) {
        return;
    }
    let mut o: *mut TemplateTypeClass =
        (&mut (*ObjectTable_56_get_mut())[(idx) as usize]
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
pub unsafe fn CNC_MAPEDIT_Object_Occupy_Set(mut idx: i32, mut pos: i32, mut value: i64) {
    if ((((idx) < (0)) || ((idx) >= (64))) || ((pos) < (0))) || ((pos) >= (16)) {
        return;
    }
    (*ObjectTable_56_get_mut())[(idx) as usize].Occupy
        [(pos) as usize] = (value as i16);
}
pub unsafe fn CNC_MAPEDIT_Object_Name_Set(mut idx: i32, mut name: *const c_char) {
    if ((idx) < (0)) || ((idx) >= (64)) {
        return;
    }
    (unsafe {
        let _dst: *mut c_char =
            (*ObjectTable_56_get_mut())[(idx) as usize]
                .FullNameBuf
                .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 32]>() as i32);
        copy_str_69(_dst, name, _size)
    });
}
pub unsafe fn CNC_MAPEDIT_Input_Set(mut pos: i32, mut key: i32) {
    if ((pos) < (0)) || ((pos) >= (32)) {
        return;
    }
    (*record_28_get_mut()).InputQueue[(pos) as usize] = key;
    if (((pos) + (1)) > ((*record_28_get_mut()).InputLen)) {
        (*record_28_get_mut()).InputLen = ((pos) + (1));
    }
}
pub unsafe fn CNC_MAPEDIT_ListIndex_Set(mut idx: i32) {
    (*record_28_get_mut()).ListCurrentIndex = idx;
}
pub unsafe fn CNC_MAPEDIT_Cell_Set(mut cell: i32, mut field: i32, mut value: i64) {
    if ((cell) < (0)) || ((cell) >= (256)) {
        return;
    }
    let mut c: *mut CellClass = (&mut (*CellTable_23_get_mut())
        [(cell) as usize] as *mut CellClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*c).Occupier = if (((value) >= (0_i64)) && ((value) < (8_i64))) {
                    (&raw mut (*PooledObjects_58_get_mut())[(value) as usize] as *mut ObjectClass)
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
                            (&mut (*TriggerTable_20_get_mut())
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
pub unsafe fn CNC_MAPEDIT_Pooled_Set(mut idx: i32, mut field: i32, mut value: i64) {
    if ((idx) < (0)) || ((idx) >= (8)) {
        return;
    }
    let mut o: *mut ObjectClass =
        (&raw mut (*PooledObjects_58_get_mut())[(idx) as usize] as *mut ObjectClass);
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
                (*TechnoTypeTable_59_get_mut())
                    [(idx) as usize]
                    .RTTI_ = (value as i32);
                (*o).TypePtr =
                    (&mut (*TechnoTypeTable_59_get_mut())
                        [(idx) as usize] as *mut TechnoTypeClass);
                break 'switch;
            }
            __v if __v == 16 => {
                (*TechnoTypeTable_59_get_mut())
                    [(idx) as usize]
                    .IsTurretEquipped = ((value) != (0_i64));
                (*o).TypePtr =
                    (&mut (*TechnoTypeTable_59_get_mut())
                        [(idx) as usize] as *mut TechnoTypeClass);
                break 'switch;
            }
            __v if __v == 17 => {
                (unsafe {
                    TriggerRef::operator_assign_3(
                        &raw mut (*o).Trigger,
                        if (((value) >= (0_i64)) && ((value) < (8_i64))) {
                            (&mut (*TriggerTable_20_get_mut())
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
                (*b).Class = (&mut (*ClassTable_118_get_mut())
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
pub unsafe fn CNC_MAPEDIT_BaseNode_Set(mut pos: i32, mut type_: i32, mut cell: i64) {
    (unsafe {
        let mut _object: BaseNodeClass = std::mem::zeroed();
        BaseNodeClass::construct_1(&raw mut _object, type_, (cell as i32));
        DynamicVectorClass_BaseNodeClass_::Add(
            &raw mut (*Base_24_get_mut()).Nodes,
            &mut _object,
        )
    });
}
pub unsafe fn CNC_MAPEDIT_BaseHouse_Set(mut house: i32) {
    (*Base_24_get_mut()).House = ((house) as HousesType);
}
pub unsafe fn CNC_MAPEDIT_BaseBuilt_Set(mut pos: i32, mut built: i32) {
    if ((pos) >= (0)) && ((pos) < (16)) {
        (*BaseBuiltTable_66_get_mut())[(pos) as usize] = built;
    }
}
pub unsafe fn CNC_MAPEDIT_ScenPercent_Set(mut percent: i32) {
    (*Scen_25_get_mut()).Percent = percent;
}
pub unsafe fn CNC_MAPEDIT_VerifyHouse_Set(mut result: i32) {
    (*record_28_get_mut()).VerifyHouseResult = result;
}
pub unsafe fn CNC_MAPEDIT_CycleHouse_Set(mut result: i32) {
    (*record_28_get_mut()).CycleHouseResult = result;
}
pub unsafe fn CNC_MAPEDIT_HouseNull_Set(mut value: i32) {
    (*record_28_get_mut()).HouseNull = value;
}
pub unsafe fn CNC_MAPEDIT_CanEnter_Set(mut result: i32) {
    (*record_28_get_mut()).CanEnterResult = result;
}
pub unsafe fn CNC_MAPEDIT_SpotFree_Set(mut result: i32) {
    (*record_28_get_mut()).SpotFreeResult = result;
}
pub unsafe fn CNC_MAPEDIT_ClosestSpot_Set(mut coord: i64) {
    (*record_28_get_mut()).ClosestSpot = coord;
}
pub unsafe fn CNC_MAPEDIT_PixelCoord_Set(mut coord: i64) {
    (*record_28_get_mut()).PixelCoord = coord;
}
pub unsafe fn CNC_MAPEDIT_CellObject_Set(mut idx: i32) {
    (*record_28_get_mut()).CellObjectIdx = idx;
}
pub unsafe fn CNC_MAPEDIT_ClickCell_Set(mut cell: i32) {
    (*record_28_get_mut()).ClickCell = cell;
}
pub unsafe fn CNC_MAPEDIT_Mouse_Set(mut x: i32, mut y: i32) {
    (*KeyboardInstance_61_get_mut()).MouseQX = x;
    (*KeyboardInstance_61_get_mut()).MouseQY = y;
}
pub unsafe fn CNC_MAPEDIT_FindOrMake_Set(mut is_null: i32) {
    (*record_28_get_mut()).FindOrMakeNull = is_null;
}
pub unsafe fn CNC_MAPEDIT_Trigger_Set(mut idx: i32, mut attaches: i32) {
    if ((idx) >= (0)) && ((idx) < (8)) {
        (*TriggerTable_20_get_mut())[(idx) as usize]
            .Attaches = attaches;
    }
}
pub unsafe fn CNC_MAPEDIT_CurTrigger_Set(mut idx: i32) {
    if !(*ActiveEditor_53_get_mut()).is_null() {
        (*(*ActiveEditor_53_get_mut())).CurTrigger =
            if (((idx) >= (0)) && ((idx) < (8))) {
                (&mut (*TriggerTable_20_get_mut())
                    [(idx) as usize] as *mut TriggerClass)
            } else {
                std::ptr::null_mut()
            };
    }
}
pub unsafe fn CNC_MAPEDIT_Overpass_Set(mut value: i32) {
    (*record_28_get_mut()).OverpassValue = value;
}
pub unsafe fn CNC_MAPEDIT_DoMenu_Set(mut result: i32, mut unknown_key: i32) {
    (*record_28_get_mut()).DoMenuResult = result;
    (*record_28_get_mut()).DoMenuUnknownKey = unknown_key;
}
pub unsafe fn CNC_MAPEDIT_MainLoop_Set(mut result: i32) {
    (*record_28_get_mut()).MainLoopResult = result;
}
pub unsafe fn CNC_MAPEDIT_WWMessageBoxResult_Set(mut result: i32) {
    (*record_28_get_mut()).WWMessageBoxResult = result;
}
pub unsafe fn CNC_MAPEDIT_PlacementDialogResult_Set(mut result: i32) {
    (*record_28_get_mut()).PlacementDialogResult = result;
}
pub unsafe fn CNC_MAPEDIT_PlaceObjectResult_Set(mut result: i32) {
    (*record_28_get_mut()).PlaceObjectResult = result;
}
pub unsafe fn CNC_MAPEDIT_NewScenarioResult_Set(mut result: i32) {
    (*record_28_get_mut()).NewScenarioResult = result;
}
pub unsafe fn CNC_MAPEDIT_LoadScenarioResult_Set(mut result: i32) {
    (*record_28_get_mut()).LoadScenarioResult = result;
}
pub unsafe fn CNC_MAPEDIT_SaveScenarioResult_Set(mut result: i32) {
    (*record_28_get_mut()).SaveScenarioResult = result;
}
pub unsafe fn CNC_MAPEDIT_SizeMapResult_Set(mut result: i32) {
    (*record_28_get_mut()).SizeMapResult = result;
}
pub unsafe fn CNC_MAPEDIT_ScenarioDialogResult_Set(mut result: i32) {
    (*record_28_get_mut()).ScenarioDialogResult = result;
}
pub unsafe fn CNC_MAPEDIT_SelectTriggerResult_Set(mut result: i32) {
    (*record_28_get_mut()).SelectTriggerResult = result;
}
pub unsafe fn CNC_MAPEDIT_SelectTeamResult_Set(mut result: i32) {
    (*record_28_get_mut()).SelectTeamResult = result;
}
pub unsafe fn CNC_MAPEDIT_TeamMembersResult_Set(mut result: i32) {
    (*record_28_get_mut()).TeamMembersResult = result;
}
pub unsafe fn CNC_MAPEDIT_ScrollMapResult_Set(mut result: i32) {
    (*record_28_get_mut()).MouseScrollMapResult = result;
}
pub unsafe fn CNC_MAPEDIT_TickCount_Set(mut value: i32) {
    (*record_28_get_mut()).TickCountValue = (value as u32);
}
pub unsafe fn CNC_MAPEDIT_Down_Set(mut value: i32) {
    (*record_28_get_mut()).DownResult = value;
}
pub unsafe fn CNC_MAPEDIT_DebugMap_Set(mut value: i32) {
    (*Debug_Map_41_get_mut()) = ((value) != (0));
}
pub unsafe fn CNC_MAPEDIT_SessionType_Set(mut value: i32) {
    (*Session_40_get_mut()).Type = value;
}
pub unsafe fn CNC_MAPEDIT_BaseNodeBuilding_Set(mut pos: i32, mut pooled_idx: i32) {
    if ((((pos) >= (0))
        && ((pos)
            < (unsafe {
                DynamicVectorClass_BaseNodeClass_::Count(
                    &raw const (*Base_24_get_mut()).Nodes,
                )
            })))
        && ((pooled_idx) >= (0)))
        && ((pooled_idx) < (8))
    {
        (*(unsafe {
            DynamicVectorClass_BaseNodeClass_::operator_index_6(
                &raw mut (*Base_24_get_mut()).Nodes,
                pos,
            )
        }))
        .Building = (&raw mut (*PooledObjects_58_get_mut())[(pooled_idx) as usize] as *mut BuildingClass);
    }
}
pub unsafe fn CNC_MAPEDIT_HouseFlagHome_Set(mut house: i32, mut cell: i64) {
    if ((house) >= (0)) && ((house) < (32)) {
        (*HouseTable_60_get_mut())[(house) as usize]
            .FlagHome = (cell as i32);
    }
}
pub unsafe fn CNC_MAPEDIT_PooledName_Set(mut idx: i32, mut name: *const c_char) {
    if ((idx) >= (0)) && ((idx) < (8)) {
        (unsafe {
            let _dst: *mut c_char =
                (*PooledObjects_58_get_mut())[(idx) as usize]
                    .FullNameBuf
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 32]>() as i32);
            copy_str_69(_dst, name, _size)
        });
    }
}
pub unsafe fn CNC_MAPEDIT_Current_Add(mut idx: i32) {
    if ((idx) >= (0)) && ((idx) < (8)) {
        (unsafe {
            SelectedObjectsType::Add(
                &raw mut (*CurrentObject_50_get_mut()),
                (&raw mut (*PooledObjects_58_get_mut())[(idx) as usize] as *mut ObjectClass),
            )
        });
    }
}
pub unsafe fn CNC_MAPEDIT_DebugFlag_Set(mut value: i32) {
    (*Debug_Flag_43_get_mut()) = ((value) != (0));
}
pub unsafe fn CNC_MAPEDIT_ScenWaypoint_Set(mut idx: i32, mut cell: i64) {
    if ((idx) >= (0)) && ((idx) < (10)) {
        (*Scen_25_get_mut()).Waypoint[(idx) as usize] =
            (cell as i32);
    }
}
pub unsafe fn CNC_MAPEDIT_NextObject_Set(mut idx: i32) {
    (*record_28_get_mut()).NextObjectIdx = idx;
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ClassTable_118_SyncCell<T>(T);
impl<T> std::ops::Deref for ClassTable_118_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ClassTable_118_SyncCell<T> {}
unsafe impl<T> Send for ClassTable_118_SyncCell<T> {}

unsafe fn __static_init_ClassTable_118() -> ClassTable_118_SyncCell<[BuildingTypeClass; 8]> {
    ClassTable_118_SyncCell(unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: BuildingTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static ClassTable_118: std::sync::OnceLock<ClassTable_118_SyncCell<[BuildingTypeClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ClassTable_118_get() -> &'static [BuildingTypeClass; 8] {
    &ClassTable_118.get_or_init(|| unsafe { __static_init_ClassTable_118() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ClassTable_118_get_mut() -> &'static mut [BuildingTypeClass; 8] {
    let cell = ClassTable_118.get_or_init(|| unsafe { __static_init_ClassTable_118() });
    &mut (*(cell as *const ClassTable_118_SyncCell<[BuildingTypeClass; 8]> as *mut ClassTable_118_SyncCell<[BuildingTypeClass; 8]>)).0
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapEditMissions_55_SyncCell<T>(T);
impl<T> std::ops::Deref for MapEditMissions_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapEditMissions_55_SyncCell<T> {}
unsafe impl<T> Send for MapEditMissions_55_SyncCell<T> {}

unsafe fn __static_init_MapEditMissions_55() -> MapEditMissions_55_SyncCell<[MissionType; 9]> {
    MapEditMissions_55_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static MapEditMissions_55: std::sync::OnceLock<MapEditMissions_55_SyncCell<[MissionType; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapEditMissions_55_get() -> &'static [MissionType; 9] {
    &MapEditMissions_55.get_or_init(|| unsafe { __static_init_MapEditMissions_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapEditMissions_55_get_mut() -> &'static mut [MissionType; 9] {
    let cell = MapEditMissions_55.get_or_init(|| unsafe { __static_init_MapEditMissions_55() });
    &mut (*(cell as *const MapEditMissions_55_SyncCell<[MissionType; 9]> as *mut MapEditMissions_55_SyncCell<[MissionType; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HealthBuf_54_SyncCell<T>(T);
impl<T> std::ops::Deref for HealthBuf_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HealthBuf_54_SyncCell<T> {}
unsafe impl<T> Send for HealthBuf_54_SyncCell<T> {}

unsafe fn __static_init_HealthBuf_54() -> HealthBuf_54_SyncCell<[c_char; 20]> {
    HealthBuf_54_SyncCell(unsafe {  [(0 as c_char); 20]
    })
}

/// The static, initialised exactly once.
pub static HealthBuf_54: std::sync::OnceLock<HealthBuf_54_SyncCell<[c_char; 20]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HealthBuf_54_get() -> &'static [c_char; 20] {
    &HealthBuf_54.get_or_init(|| unsafe { __static_init_HealthBuf_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HealthBuf_54_get_mut() -> &'static mut [c_char; 20] {
    let cell = HealthBuf_54.get_or_init(|| unsafe { __static_init_HealthBuf_54() });
    &mut (*(cell as *const HealthBuf_54_SyncCell<[c_char; 20]> as *mut HealthBuf_54_SyncCell<[c_char; 20]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct old_mx_163_SyncCell<T>(T);
impl<T> std::ops::Deref for old_mx_163_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for old_mx_163_SyncCell<T> {}
unsafe impl<T> Send for old_mx_163_SyncCell<T> {}

unsafe fn __static_init_old_mx_163() -> old_mx_163_SyncCell<i32> {
    old_mx_163_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static old_mx_163: std::sync::OnceLock<old_mx_163_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn old_mx_163_get() -> &'static i32 {
    &old_mx_163.get_or_init(|| unsafe { __static_init_old_mx_163() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn old_mx_163_get_mut() -> &'static mut i32 {
    let cell = old_mx_163.get_or_init(|| unsafe { __static_init_old_mx_163() });
    &mut (*(cell as *const old_mx_163_SyncCell<i32> as *mut old_mx_163_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct old_my_164_SyncCell<T>(T);
impl<T> std::ops::Deref for old_my_164_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for old_my_164_SyncCell<T> {}
unsafe impl<T> Send for old_my_164_SyncCell<T> {}

unsafe fn __static_init_old_my_164() -> old_my_164_SyncCell<i32> {
    old_my_164_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static old_my_164: std::sync::OnceLock<old_my_164_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn old_my_164_get() -> &'static i32 {
    &old_my_164.get_or_init(|| unsafe { __static_init_old_my_164() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn old_my_164_get_mut() -> &'static mut i32 {
    let cell = old_my_164.get_or_init(|| unsafe { __static_init_old_my_164() });
    &mut (*(cell as *const old_my_164_SyncCell<i32> as *mut old_my_164_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct old_zonecell_165_SyncCell<T>(T);
impl<T> std::ops::Deref for old_zonecell_165_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for old_zonecell_165_SyncCell<T> {}
unsafe impl<T> Send for old_zonecell_165_SyncCell<T> {}

unsafe fn __static_init_old_zonecell_165() -> old_zonecell_165_SyncCell<i32> {
    old_zonecell_165_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static old_zonecell_165: std::sync::OnceLock<old_zonecell_165_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn old_zonecell_165_get() -> &'static i32 {
    &old_zonecell_165.get_or_init(|| unsafe { __static_init_old_zonecell_165() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn old_zonecell_165_get_mut() -> &'static mut i32 {
    let cell = old_zonecell_165.get_or_init(|| unsafe { __static_init_old_zonecell_165() });
    &mut (*(cell as *const old_zonecell_165_SyncCell<i32> as *mut old_zonecell_165_SyncCell<i32>)).0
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

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);

pub unsafe fn __cpp2rust_init_globals() {
    *record_28_get();
    *ObjectTable_56_get();
    *BldgRefTable_57_get();
    PooledObjects_58_get();
    *TechnoTypeTable_59_get();
    *HouseTable_60_get();
    *KeyboardInstance_61_get();
    *SeenInstance_62_get();
    *LogicPageInstance_63_get();
    *SchemeInstance_64_get();
    *ObjectCursor_65_get();
    *BaseBuiltTable_66_get();
    *PlayerPtr_18_get();
    *HouseTypeTable_19_get();
    *TriggerTable_20_get();
    *CellTable_23_get();
    *Base_24_get();
    *Scen_25_get();
    *GadgetTable_27_get();
    *HidPage_29_get();
    *SeenBuff_30_get();
    *LogicPage_31_get();
    *Keyboard_32_get();
    *Map_52_get();
    *ActiveEditor_53_get();
    *ScenarioInit_33_get();
    *WindowList_34_get();
    *WinW_35_get();
    *WinH_36_get();
    *SeenPage_38_get();
    *GamePalette_39_get();
    *Session_40_get();
    *Debug_Map_41_get();
    *Debug_Passable_42_get();
    *Debug_Flag_43_get();
    *Frame_45_get();
    *MapCellX_46_get();
    *MapCellY_47_get();
    *MapCellWidth_48_get();
    *MapCellHeight_49_get();
    *UnknownKey_67_get();
    *ColorRemaps_37_get();
    *CurrentObject_50_get();
    *Buttons_51_get();
    *DummyTechnoType_68_get();
    *TickCount_44_get();
    *MapEditMissions_55_get();
    *HealthBuf_54_get();
}
