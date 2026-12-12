use std::ffi::{c_char, c_void};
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
pub unsafe fn KN_To_KA(mut kn: i32) -> i32 {
    return kn;
}
pub unsafe fn KN_To_Facing(mut kn: i32) -> i32 {
    return kn;
}
pub unsafe fn Lepton_To_Pixel(mut lepton: i32) -> i32 {
    return (((((lepton) * (24)) + ((256) / (2)))
        - (if ((lepton) < (0)) { ((256) - (1)) } else { 0 }))
        / (256));
}
pub unsafe fn Fixed_To_Cardinal(mut base: u32, mut fixed: u32) -> u32 {
    let mut r: u32 = ((base).wrapping_mul(fixed)).wrapping_add(128_u32);
    if (((r) & (4278190080_u32)) != 0) {
        r = 16777215_u32;
    }
    return ((r) >> (8));
}
pub unsafe fn XY_Coord(mut x: i16, mut y: i16) -> i32 {
    return (((((y as u16) as i32) << (16)) | ((x as u16) as i32)) as i32);
}
pub unsafe fn Coord_X(mut coord: i32) -> i16 {
    return ((((coord) & (65535)) as i16) as i16);
}
pub unsafe fn Coord_Y(mut coord: i32) -> i16 {
    return (((((coord) >> (16)) & (65535)) as i16) as i16);
}
pub unsafe fn XY_Cell(mut x: i32, mut y: i32) -> i32 {
    return ((((x) & (255)) | (((y) & (255)) << (8))) as i32);
}
pub unsafe fn Cell_X(mut cell: i32) -> i32 {
    return ((cell) & (255));
}
pub unsafe fn Cell_Y(mut cell: i32) -> i32 {
    return (((cell) >> (8)) & (255));
}
pub unsafe fn Cell_To_Lepton(mut cell_distance: i32) -> i16 {
    return ((((cell_distance) & (255)) << (8)) as i16);
}
pub unsafe fn Lepton_To_Cell(mut lepton_distance: i16) -> i32 {
    let mut cell: i32 = (((lepton_distance as i32) >> (8)) & (255));
    if (((lepton_distance as i32) & (255)) >= ((256) / (2))) {
        cell.postfix_inc();
    }
    return cell;
}
pub unsafe fn Coord_XCell(mut coord: i32) -> i32 {
    return (((((unsafe { Coord_X(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_YCell(mut coord: i32) -> i32 {
    return (((((unsafe { Coord_Y(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_Cell(mut coord: i32) -> i32 {
    return (unsafe {
        let _x: i32 = (unsafe { Coord_XCell(coord) });
        let _y: i32 = (unsafe { Coord_YCell(coord) });
        XY_Cell(_x, _y)
    });
}
pub unsafe fn Cell_Coord(mut cell: i32) -> i32 {
    return (unsafe {
        let _x: i16 = ((((unsafe { Cell_X(cell) }) << (8)) + ((256) / (2))) as i16);
        let _y: i16 = ((((unsafe { Cell_Y(cell) }) << (8)) + ((256) / (2))) as i16);
        XY_Coord(_x, _y)
    });
}
pub unsafe fn Coord_Whole(mut coord: i32) -> i32 {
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
pub type ScenarioPlayerType = c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type ScenarioVarType = c_char;
pub const ScenarioVarType_SCEN_VAR_NONE: ScenarioVarType = -1;
pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;
pub const ScenarioVarType_SCEN_VAR_B: ScenarioVarType = 1;
pub const ScenarioVarType_SCEN_VAR_C: ScenarioVarType = 2;
pub const ScenarioVarType_SCEN_VAR_D: ScenarioVarType = 3;
pub const ScenarioVarType_SCEN_VAR_COUNT: ScenarioVarType = 4;
pub const ScenarioVarType_SCEN_VAR_LOSE: ScenarioVarType = 5;
pub const ScenarioVarType_SCEN_VAR_FIRST: ScenarioVarType = 0;
pub type MissionType = c_char;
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
pub struct TriggerClass {
    pub Idx: i32,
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
pub struct ObjectTypeClass {
    pub Idx: i32,
    pub RTTI: i32,
    pub IniName: [c_char; 32],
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
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub Idx: i32,
    pub RTTI: i32,
    pub IniName: [c_char; 32],
    pub Name: i32,
    pub IsTurretEquipped: bool,
    pub OwnableMask: i32,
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
#[derive(Copy, Clone)]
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
pub unsafe fn operator_new(mut size: usize) -> *mut c_void {
        (*record_28_get_mut())
            .ObjectDeleteCalls
            .postfix_inc();
        return ((*PooledObjects_50_get_mut()).as_mut_ptr()
            as *mut c_void);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        (*record_28_get_mut())
            .ObjectDeleteCalls
            .postfix_inc();
        (*record_28_get_mut()).LastDeletedIdx =
            (unsafe { pooled_index((ptr as *mut ObjectClass)) });
    }
pub unsafe fn Select(this: *mut Self) {
        (*record_28_get_mut())
            .SelectCalls
            .postfix_inc();
        (*record_28_get_mut()).LastSelectedIdx = (*this).Idx;
        (unsafe {
            SelectedObjectsType::Add(
                &raw mut (*CurrentObject_25_get_mut()),
                this,
            )
        });
    }
pub unsafe fn Unselect(this: *mut Self) {
        (*record_28_get_mut())
            .UnselectCalls
            .postfix_inc();
        (*record_28_get_mut()).LastUnselectedIdx = (*this).Idx;
    }
pub unsafe fn Class_Of(this: *mut Self) -> *mut TechnoTypeClass {
        return &mut (*(*this).TypePtr);
    }
pub unsafe fn As_Target(this: *mut Self) -> i32 {
        return ((1000) + ((*this).Idx));
    }
pub unsafe fn Mark(this: *mut Self, mut mark: i32) -> i32 {
        (*record_28_get_mut())
            .MarkCalls
            .postfix_inc();
        (*record_28_get_mut()).LastMark = mark;
        (*record_28_get_mut()).LastMarkIdx = (*this).Idx;
        return 0;
    }
pub unsafe fn Can_Enter_Cell(this: *mut Self, mut cell: i32) -> i32 {
        (*record_28_get_mut())
            .CanEnterCalls
            .postfix_inc();
        (*record_28_get_mut()).LastCanEnterCell = cell;
        return (*record_28_get_mut()).CanEnterResult;
    }
pub unsafe fn Move(this: *mut Self, mut facing: i32) {
        (*record_28_get_mut())
            .MoveCalls
            .postfix_inc();
        (*record_28_get_mut()).LastMoveFacing = facing;
        (*record_28_get_mut()).LastMoveIdx = (*this).Idx;
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoClass {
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
    pub PrimaryFacing: FacingClass,
    pub House: *mut HouseClass,
    pub IsOwnedByPlayer: bool,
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
#[derive(Copy, Clone)]
pub struct BuildingClass {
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
    pub PrimaryFacing: FacingClass,
    pub House: *mut HouseClass,
    pub IsOwnedByPlayer: bool,
    pub IsAllowedToSell: bool,
    pub IsToRebuild: bool,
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
#[derive(Copy, Clone, Default)]
pub struct InfantryClass {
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
    pub PrimaryFacing: FacingClass,
    pub House: *mut HouseClass,
    pub IsOwnedByPlayer: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitClass {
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
    pub PrimaryFacing: FacingClass,
    pub House: *mut HouseClass,
    pub IsOwnedByPlayer: bool,
    pub SecondaryFacing: FacingClass,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
    pub Building: *mut BuildingClass,
    pub Coord: i32,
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
pub struct BaseNodeList {
    pub Items: [BaseNodeClass; 4],
    pub Count_: i32,
}
impl BaseNodeList {
pub unsafe fn Count(this: *mut Self) -> i32 {
        return (*this).Count_;
    }
pub unsafe fn Delete(this: *mut Self, mut node: *mut BaseNodeClass) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).Count_)) {
                'for_body: {
                    if ((&mut (*this).Items[(i) as usize] as *mut BaseNodeClass) == (node)) {
                        {
                            let mut j: i32 = i;
                            'loop__2: while (((j) + (1)) < ((*this).Count_)) {
                                'for_body_2: {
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
impl Default for BaseNodeList {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseNodeList = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BaseClass {
    pub Nodes: BaseNodeList,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
pub struct RemapControlType {
    pub Idx: i32,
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
pub type GadgetClass_GadgetFlags = u32;
pub const GadgetClass_GadgetFlags_LEFTPRESS: GadgetClass_GadgetFlags = 1;
pub const GadgetClass_GadgetFlags_LEFTRELEASE: GadgetClass_GadgetFlags = 2;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GadgetClass {
    pub Id: i32,
    pub OnOff: i32,
    pub SelectedIndex: i32,
    pub Value: i32,
    pub Direction: i32,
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
#[derive(Copy, Clone, Default)]
pub struct ControlClass {
    pub Id: i32,
    pub OnOff: i32,
    pub SelectedIndex: i32,
    pub Value: i32,
    pub Direction: i32,
}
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
        (*record_28_get_mut())
            .ControlCtorCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextButtonClass {
    pub Id: i32,
    pub OnOff: i32,
    pub SelectedIndex: i32,
    pub Value: i32,
    pub Direction: i32,
}
impl TextButtonClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: i32,
        mut text: *const c_char,
        mut flags: i32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (*this).Id = id;
        (*record_28_get_mut())
            .TextButtonCtorCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ListClass {
    pub Id: i32,
    pub OnOff: i32,
    pub SelectedIndex: i32,
    pub Value: i32,
    pub Direction: i32,
    pub Items: [*const c_char; 16],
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
        mut up: *const c_void,
        mut down: *const c_void,
    ) {
        (&raw mut (*this).Items).write([std::ptr::null(); 16]);
        (&raw mut (*this).Count_).write(0);
        (*this).Id = id;
        (*record_28_get_mut())
            .ListCtorCalls
            .postfix_inc();
    }
pub unsafe fn Add_Item(this: *mut Self, mut item: *const c_char) {
        (*record_28_get_mut())
            .AddItemCalls
            .postfix_inc();
        (*record_28_get_mut()).LastAddItemHash =
            (unsafe { hash_cstr(item) });
        if (((*this).Count_) < (16)) {
            (*this).Items[((*this).Count_.postfix_inc()) as usize] = item;
        }
    }
pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        if (((*record_28_get_mut()).ListIndexOverride) >= (0))
        {
            return (*record_28_get_mut()).ListIndexOverride;
        }
        return (*this).SelectedIndex;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GaugeClass {
    pub Id: i32,
    pub OnOff: i32,
    pub SelectedIndex: i32,
    pub Value: i32,
    pub Direction: i32,
}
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
        (*record_28_get_mut())
            .GaugeCtorCalls
            .postfix_inc();
    }
pub unsafe fn Set_Maximum(this: *mut Self, mut maximum: i32) {
        (*record_28_get_mut())
            .GaugeSetMaximumCalls
            .postfix_inc();
        (*record_28_get_mut()).LastGaugeMaximum = maximum;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TriColorGaugeClass {
    pub Id: i32,
    pub OnOff: i32,
    pub SelectedIndex: i32,
    pub Value: i32,
    pub Direction: i32,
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
        (*this).Id = id;
        (*record_28_get_mut())
            .TriColorCtorCalls
            .postfix_inc();
    }
pub unsafe fn Use_Thumb(this: *mut Self, mut use_: bool) {
        (*record_28_get_mut())
            .ThumbCalls
            .postfix_inc();
    }
pub unsafe fn Set_Maximum(this: *mut Self, mut maximum: i32) {
        (*record_28_get_mut())
            .GaugeSetMaximumCalls
            .postfix_inc();
        (*record_28_get_mut()).LastGaugeMaximum = maximum;
    }
pub unsafe fn Set_Red_Limit(this: *mut Self, mut limit: i32) {
        (*record_28_get_mut())
            .RedLimitCalls
            .postfix_inc();
    }
pub unsafe fn Set_Yellow_Limit(this: *mut Self, mut limit: i32) {
        (*record_28_get_mut())
            .YellowLimitCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Dial8Class {
    pub Id: i32,
    pub OnOff: i32,
    pub SelectedIndex: i32,
    pub Value: i32,
    pub Direction: i32,
}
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
        (*record_28_get_mut())
            .DialCtorCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextLabelClass {
    pub Id: i32,
    pub OnOff: i32,
    pub SelectedIndex: i32,
    pub Value: i32,
    pub Direction: i32,
}
impl TextLabelClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut text: *mut c_char,
        mut x: i32,
        mut y: i32,
        mut fore: *mut RemapControlType,
        mut flags: i32,
    ) {
        (*record_28_get_mut())
            .TextLabelCtorCalls
            .postfix_inc();
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut text: *const c_char,
        mut x: i32,
        mut y: i32,
        mut fore: *mut RemapControlType,
        mut flags: i32,
    ) {
        (*record_28_get_mut())
            .TextLabelCtorCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicBufferClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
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
pub struct TickCountClass {}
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
#[derive(Copy, Clone, Default)]
pub struct MapClass {}
#[repr(C)]
#[derive(Copy, Clone)]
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
pub struct MissionClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapEditClass {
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
                TacticalCoord: 0_i32,
                ZoneCell: 0_i32,
                TacPixelX: 0_i32,
                TacPixelY: 0_i32,
                TacLeptonWidth: 0_i16,
                TacLeptonHeight: 0_i16,
                PendingObject: std::ptr::null(),
                PendingHouse: (-1_i32),
                CurrentCell: 0_i32,
                Waypoint: [(-1_i32); 28],
                TotalValue: 0_i32,
                CarryOverMoney: 0_i32,
                ScenVar: (0 as c_char),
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
#[derive(Copy, Clone, Default)]
pub struct CCMessageBoxClass {}
#[repr(C)]
#[derive(Copy, Clone)]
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
    pub LastStartScenarioName: [c_char; 64],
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
                LastStartScenarioName: [(0 as c_char); 64],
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

unsafe fn __static_init_record_28() -> record_28_SyncCell<MapeditTdStubRecord> {
    record_28_SyncCell(unsafe {  <MapeditTdStubRecord>::default()
    })
}

/// The static, initialised exactly once.
pub static record_28: std::sync::OnceLock<record_28_SyncCell<MapeditTdStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_28_get() -> &'static MapeditTdStubRecord {
    &record_28.get_or_init(|| unsafe { __static_init_record_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_28_get_mut() -> &'static mut MapeditTdStubRecord {
    let cell = record_28.get_or_init(|| unsafe { __static_init_record_28() });
    &mut (*(cell as *const record_28_SyncCell<MapeditTdStubRecord> as *mut record_28_SyncCell<MapeditTdStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TypeTable_49_SyncCell<T>(T);
impl<T> std::ops::Deref for TypeTable_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TypeTable_49_SyncCell<T> {}
unsafe impl<T> Send for TypeTable_49_SyncCell<T> {}

unsafe fn __static_init_TypeTable_49() -> TypeTable_49_SyncCell<[TechnoTypeClass; 64]> {
    TypeTable_49_SyncCell(unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: TechnoTypeClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static TypeTable_49: std::sync::OnceLock<TypeTable_49_SyncCell<[TechnoTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TypeTable_49_get() -> &'static [TechnoTypeClass; 64] {
    &TypeTable_49.get_or_init(|| unsafe { __static_init_TypeTable_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TypeTable_49_get_mut() -> &'static mut [TechnoTypeClass; 64] {
    let cell = TypeTable_49.get_or_init(|| unsafe { __static_init_TypeTable_49() });
    &mut (*(cell as *const TypeTable_49_SyncCell<[TechnoTypeClass; 64]> as *mut TypeTable_49_SyncCell<[TechnoTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PooledObjects_50_SyncCell<T>(T);
impl<T> std::ops::Deref for PooledObjects_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PooledObjects_50_SyncCell<T> {}
unsafe impl<T> Send for PooledObjects_50_SyncCell<T> {}

unsafe fn __static_init_PooledObjects_50() -> PooledObjects_50_SyncCell<[UnitClass; 8]> {
    PooledObjects_50_SyncCell(unsafe {  [<UnitClass>::default(); 8]
    })
}

/// The static, initialised exactly once.
pub static PooledObjects_50: std::sync::OnceLock<PooledObjects_50_SyncCell<[UnitClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PooledObjects_50_get() -> &'static [UnitClass; 8] {
    &PooledObjects_50.get_or_init(|| unsafe { __static_init_PooledObjects_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PooledObjects_50_get_mut() -> &'static mut [UnitClass; 8] {
    let cell = PooledObjects_50.get_or_init(|| unsafe { __static_init_PooledObjects_50() });
    &mut (*(cell as *const PooledObjects_50_SyncCell<[UnitClass; 8]> as *mut PooledObjects_50_SyncCell<[UnitClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTable_51_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTable_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTable_51_SyncCell<T> {}
unsafe impl<T> Send for HouseTable_51_SyncCell<T> {}

unsafe fn __static_init_HouseTable_51() -> HouseTable_51_SyncCell<[HouseClass; 16]> {
    HouseTable_51_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static HouseTable_51: std::sync::OnceLock<HouseTable_51_SyncCell<[HouseClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_51_get() -> &'static [HouseClass; 16] {
    &HouseTable_51.get_or_init(|| unsafe { __static_init_HouseTable_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_51_get_mut() -> &'static mut [HouseClass; 16] {
    let cell = HouseTable_51.get_or_init(|| unsafe { __static_init_HouseTable_51() });
    &mut (*(cell as *const HouseTable_51_SyncCell<[HouseClass; 16]> as *mut HouseTable_51_SyncCell<[HouseClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TriggerTable_52_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerTable_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerTable_52_SyncCell<T> {}
unsafe impl<T> Send for TriggerTable_52_SyncCell<T> {}

unsafe fn __static_init_TriggerTable_52() -> TriggerTable_52_SyncCell<[TriggerClass; 8]> {
    TriggerTable_52_SyncCell(unsafe {
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TriggerClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static TriggerTable_52: std::sync::OnceLock<TriggerTable_52_SyncCell<[TriggerClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerTable_52_get() -> &'static [TriggerClass; 8] {
    &TriggerTable_52.get_or_init(|| unsafe { __static_init_TriggerTable_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerTable_52_get_mut() -> &'static mut [TriggerClass; 8] {
    let cell = TriggerTable_52.get_or_init(|| unsafe { __static_init_TriggerTable_52() });
    &mut (*(cell as *const TriggerTable_52_SyncCell<[TriggerClass; 8]> as *mut TriggerTable_52_SyncCell<[TriggerClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyboardInstance_53_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyboardInstance_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyboardInstance_53_SyncCell<T> {}
unsafe impl<T> Send for KeyboardInstance_53_SyncCell<T> {}

unsafe fn __static_init_KeyboardInstance_53() -> KeyboardInstance_53_SyncCell<KeyboardClass> {
    KeyboardInstance_53_SyncCell(unsafe {
        {
            let mut __v: KeyboardClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static KeyboardInstance_53: std::sync::OnceLock<KeyboardInstance_53_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_53_get() -> &'static KeyboardClass {
    &KeyboardInstance_53.get_or_init(|| unsafe { __static_init_KeyboardInstance_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_53_get_mut() -> &'static mut KeyboardClass {
    let cell = KeyboardInstance_53.get_or_init(|| unsafe { __static_init_KeyboardInstance_53() });
    &mut (*(cell as *const KeyboardInstance_53_SyncCell<KeyboardClass> as *mut KeyboardInstance_53_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPageInstance_54_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPageInstance_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPageInstance_54_SyncCell<T> {}
unsafe impl<T> Send for LogicPageInstance_54_SyncCell<T> {}

unsafe fn __static_init_LogicPageInstance_54() -> LogicPageInstance_54_SyncCell<GraphicViewPortClass> {
    LogicPageInstance_54_SyncCell(unsafe {  <GraphicViewPortClass>::default()
    })
}

/// The static, initialised exactly once.
pub static LogicPageInstance_54: std::sync::OnceLock<LogicPageInstance_54_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_54_get() -> &'static GraphicViewPortClass {
    &LogicPageInstance_54.get_or_init(|| unsafe { __static_init_LogicPageInstance_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_54_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = LogicPageInstance_54.get_or_init(|| unsafe { __static_init_LogicPageInstance_54() });
    &mut (*(cell as *const LogicPageInstance_54_SyncCell<GraphicViewPortClass> as *mut LogicPageInstance_54_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct messageBox_55_SyncCell<T>(T);
impl<T> std::ops::Deref for messageBox_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for messageBox_55_SyncCell<T> {}
unsafe impl<T> Send for messageBox_55_SyncCell<T> {}

unsafe fn __static_init_messageBox_55() -> messageBox_55_SyncCell<CCMessageBoxClass> {
    messageBox_55_SyncCell(unsafe {  <CCMessageBoxClass>::default()
    })
}

/// The static, initialised exactly once.
pub static messageBox_55: std::sync::OnceLock<messageBox_55_SyncCell<CCMessageBoxClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn messageBox_55_get() -> &'static CCMessageBoxClass {
    &messageBox_55.get_or_init(|| unsafe { __static_init_messageBox_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn messageBox_55_get_mut() -> &'static mut CCMessageBoxClass {
    let cell = messageBox_55.get_or_init(|| unsafe { __static_init_messageBox_55() });
    &mut (*(cell as *const messageBox_55_SyncCell<CCMessageBoxClass> as *mut messageBox_55_SyncCell<CCMessageBoxClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GreenInstance_56_SyncCell<T>(T);
impl<T> std::ops::Deref for GreenInstance_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GreenInstance_56_SyncCell<T> {}
unsafe impl<T> Send for GreenInstance_56_SyncCell<T> {}

unsafe fn __static_init_GreenInstance_56() -> GreenInstance_56_SyncCell<RemapControlType> {
    GreenInstance_56_SyncCell(unsafe {
        {
            let mut __v: RemapControlType = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static GreenInstance_56: std::sync::OnceLock<GreenInstance_56_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GreenInstance_56_get() -> &'static RemapControlType {
    &GreenInstance_56.get_or_init(|| unsafe { __static_init_GreenInstance_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GreenInstance_56_get_mut() -> &'static mut RemapControlType {
    let cell = GreenInstance_56.get_or_init(|| unsafe { __static_init_GreenInstance_56() });
    &mut (*(cell as *const GreenInstance_56_SyncCell<RemapControlType> as *mut GreenInstance_56_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TanInstance_57_SyncCell<T>(T);
impl<T> std::ops::Deref for TanInstance_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TanInstance_57_SyncCell<T> {}
unsafe impl<T> Send for TanInstance_57_SyncCell<T> {}

unsafe fn __static_init_TanInstance_57() -> TanInstance_57_SyncCell<RemapControlType> {
    TanInstance_57_SyncCell(unsafe {
        {
            let mut __v: RemapControlType = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static TanInstance_57: std::sync::OnceLock<TanInstance_57_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TanInstance_57_get() -> &'static RemapControlType {
    &TanInstance_57.get_or_init(|| unsafe { __static_init_TanInstance_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TanInstance_57_get_mut() -> &'static mut RemapControlType {
    let cell = TanInstance_57.get_or_init(|| unsafe { __static_init_TanInstance_57() });
    &mut (*(cell as *const TanInstance_57_SyncCell<RemapControlType> as *mut TanInstance_57_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuffStorage_58_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuffStorage_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuffStorage_58_SyncCell<T> {}
unsafe impl<T> Send for SeenBuffStorage_58_SyncCell<T> {}

unsafe fn __static_init_SeenBuffStorage_58() -> SeenBuffStorage_58_SyncCell<[c_char; 8]> {
    SeenBuffStorage_58_SyncCell(unsafe {  [(0 as c_char); 8]
    })
}

/// The static, initialised exactly once.
pub static SeenBuffStorage_58: std::sync::OnceLock<SeenBuffStorage_58_SyncCell<[c_char; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuffStorage_58_get() -> &'static [c_char; 8] {
    &SeenBuffStorage_58.get_or_init(|| unsafe { __static_init_SeenBuffStorage_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuffStorage_58_get_mut() -> &'static mut [c_char; 8] {
    let cell = SeenBuffStorage_58.get_or_init(|| unsafe { __static_init_SeenBuffStorage_58() });
    &mut (*(cell as *const SeenBuffStorage_58_SyncCell<[c_char; 8]> as *mut SeenBuffStorage_58_SyncCell<[c_char; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TextStringBuf_59_SyncCell<T>(T);
impl<T> std::ops::Deref for TextStringBuf_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TextStringBuf_59_SyncCell<T> {}
unsafe impl<T> Send for TextStringBuf_59_SyncCell<T> {}

unsafe fn __static_init_TextStringBuf_59() -> TextStringBuf_59_SyncCell<[c_char; 32]> {
    TextStringBuf_59_SyncCell(unsafe {  [(0 as c_char); 32]
    })
}

/// The static, initialised exactly once.
pub static TextStringBuf_59: std::sync::OnceLock<TextStringBuf_59_SyncCell<[c_char; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TextStringBuf_59_get() -> &'static [c_char; 32] {
    &TextStringBuf_59.get_or_init(|| unsafe { __static_init_TextStringBuf_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TextStringBuf_59_get_mut() -> &'static mut [c_char; 32] {
    let cell = TextStringBuf_59.get_or_init(|| unsafe { __static_init_TextStringBuf_59() });
    &mut (*(cell as *const TextStringBuf_59_SyncCell<[c_char; 32]> as *mut TextStringBuf_59_SyncCell<[c_char; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_21_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_21_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_21_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_21() -> PlayerPtr_21_SyncCell<*mut HouseClass> {
    PlayerPtr_21_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_21: std::sync::OnceLock<PlayerPtr_21_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_21_get() -> &'static *mut HouseClass {
    &PlayerPtr_21.get_or_init(|| unsafe { __static_init_PlayerPtr_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_21_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_21.get_or_init(|| unsafe { __static_init_PlayerPtr_21() });
    &mut (*(cell as *const PlayerPtr_21_SyncCell<*mut HouseClass> as *mut PlayerPtr_21_SyncCell<*mut HouseClass>)).0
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
struct CurrentObject_25_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentObject_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentObject_25_SyncCell<T> {}
unsafe impl<T> Send for CurrentObject_25_SyncCell<T> {}

unsafe fn __static_init_CurrentObject_25() -> CurrentObject_25_SyncCell<SelectedObjectsType> {
    CurrentObject_25_SyncCell(unsafe {
        {
            let mut __v: SelectedObjectsType = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static CurrentObject_25: std::sync::OnceLock<CurrentObject_25_SyncCell<SelectedObjectsType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_25_get() -> &'static SelectedObjectsType {
    &CurrentObject_25.get_or_init(|| unsafe { __static_init_CurrentObject_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_25_get_mut() -> &'static mut SelectedObjectsType {
    let cell = CurrentObject_25.get_or_init(|| unsafe { __static_init_CurrentObject_25() });
    &mut (*(cell as *const CurrentObject_25_SyncCell<SelectedObjectsType> as *mut CurrentObject_25_SyncCell<SelectedObjectsType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_33_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_33_SyncCell<T> {}
unsafe impl<T> Send for Map_33_SyncCell<T> {}

unsafe fn __static_init_Map_33() -> Map_33_SyncCell<MapClass> {
    Map_33_SyncCell(unsafe {  <MapClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Map_33: std::sync::OnceLock<Map_33_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_33_get() -> &'static MapClass {
    &Map_33.get_or_init(|| unsafe { __static_init_Map_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_33_get_mut() -> &'static mut MapClass {
    let cell = Map_33.get_or_init(|| unsafe { __static_init_Map_33() });
    &mut (*(cell as *const Map_33_SyncCell<MapClass> as *mut Map_33_SyncCell<MapClass>)).0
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

unsafe fn __static_init_CellTable_23() -> CellTable_23_SyncCell<[CellClass; 64]> {
    CellTable_23_SyncCell(unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: CellClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static CellTable_23: std::sync::OnceLock<CellTable_23_SyncCell<[CellClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CellTable_23_get() -> &'static [CellClass; 64] {
    &CellTable_23.get_or_init(|| unsafe { __static_init_CellTable_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CellTable_23_get_mut() -> &'static mut [CellClass; 64] {
    let cell = CellTable_23.get_or_init(|| unsafe { __static_init_CellTable_23() });
    &mut (*(cell as *const CellTable_23_SyncCell<[CellClass; 64]> as *mut CellTable_23_SyncCell<[CellClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CellTriggers_22_SyncCell<T>(T);
impl<T> std::ops::Deref for CellTriggers_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CellTriggers_22_SyncCell<T> {}
unsafe impl<T> Send for CellTriggers_22_SyncCell<T> {}

unsafe fn __static_init_CellTriggers_22() -> CellTriggers_22_SyncCell<[*mut TriggerClass; 64]> {
    CellTriggers_22_SyncCell(unsafe {  [std::ptr::null_mut(); 64]
    })
}

/// The static, initialised exactly once.
pub static CellTriggers_22: std::sync::OnceLock<CellTriggers_22_SyncCell<[*mut TriggerClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CellTriggers_22_get() -> &'static [*mut TriggerClass; 64] {
    &CellTriggers_22.get_or_init(|| unsafe { __static_init_CellTriggers_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CellTriggers_22_get_mut() -> &'static mut [*mut TriggerClass; 64] {
    let cell = CellTriggers_22.get_or_init(|| unsafe { __static_init_CellTriggers_22() });
    &mut (*(cell as *const CellTriggers_22_SyncCell<[*mut TriggerClass; 64]> as *mut CellTriggers_22_SyncCell<[*mut TriggerClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiddenPage_29_SyncCell<T>(T);
impl<T> std::ops::Deref for HiddenPage_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiddenPage_29_SyncCell<T> {}
unsafe impl<T> Send for HiddenPage_29_SyncCell<T> {}

unsafe fn __static_init_HiddenPage_29() -> HiddenPage_29_SyncCell<GraphicBufferClass> {
    HiddenPage_29_SyncCell(unsafe {  <GraphicBufferClass>::default()
    })
}

/// The static, initialised exactly once.
pub static HiddenPage_29: std::sync::OnceLock<HiddenPage_29_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_29_get() -> &'static GraphicBufferClass {
    &HiddenPage_29.get_or_init(|| unsafe { __static_init_HiddenPage_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_29_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HiddenPage_29.get_or_init(|| unsafe { __static_init_HiddenPage_29() });
    &mut (*(cell as *const HiddenPage_29_SyncCell<GraphicBufferClass> as *mut HiddenPage_29_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_30_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_30_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_30_SyncCell<T> {}

unsafe fn __static_init_LogicPage_30() -> LogicPage_30_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_30_SyncCell(unsafe {
        (&raw mut (*LogicPageInstance_54_get_mut())
            as *mut GraphicViewPortClass)

    })
}

/// The static, initialised exactly once.
pub static LogicPage_30: std::sync::OnceLock<LogicPage_30_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_30_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_30.get_or_init(|| unsafe { __static_init_LogicPage_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_30_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_30.get_or_init(|| unsafe { __static_init_LogicPage_30() });
    &mut (*(cell as *const LogicPage_30_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_30_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _Kbd_31_SyncCell<T>(T);
impl<T> std::ops::Deref for _Kbd_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _Kbd_31_SyncCell<T> {}
unsafe impl<T> Send for _Kbd_31_SyncCell<T> {}

unsafe fn __static_init__Kbd_31() -> _Kbd_31_SyncCell<*mut KeyboardClass> {
    _Kbd_31_SyncCell(unsafe {
        (&raw mut (*KeyboardInstance_53_get_mut())
            as *mut KeyboardClass)

    })
}

/// The static, initialised exactly once.
pub static _Kbd_31: std::sync::OnceLock<_Kbd_31_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_31_get() -> &'static *mut KeyboardClass {
    &_Kbd_31.get_or_init(|| unsafe { __static_init__Kbd_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_31_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = _Kbd_31.get_or_init(|| unsafe { __static_init__Kbd_31() });
    &mut (*(cell as *const _Kbd_31_SyncCell<*mut KeyboardClass> as *mut _Kbd_31_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CC_GREEN_26_SyncCell<T>(T);
impl<T> std::ops::Deref for CC_GREEN_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CC_GREEN_26_SyncCell<T> {}
unsafe impl<T> Send for CC_GREEN_26_SyncCell<T> {}

unsafe fn __static_init_CC_GREEN_26() -> CC_GREEN_26_SyncCell<*mut RemapControlType> {
    CC_GREEN_26_SyncCell(unsafe {
        (&raw mut (*GreenInstance_56_get_mut())
            as *mut RemapControlType)

    })
}

/// The static, initialised exactly once.
pub static CC_GREEN_26: std::sync::OnceLock<CC_GREEN_26_SyncCell<*mut RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CC_GREEN_26_get() -> &'static *mut RemapControlType {
    &CC_GREEN_26.get_or_init(|| unsafe { __static_init_CC_GREEN_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CC_GREEN_26_get_mut() -> &'static mut *mut RemapControlType {
    let cell = CC_GREEN_26.get_or_init(|| unsafe { __static_init_CC_GREEN_26() });
    &mut (*(cell as *const CC_GREEN_26_SyncCell<*mut RemapControlType> as *mut CC_GREEN_26_SyncCell<*mut RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CC_TAN_27_SyncCell<T>(T);
impl<T> std::ops::Deref for CC_TAN_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CC_TAN_27_SyncCell<T> {}
unsafe impl<T> Send for CC_TAN_27_SyncCell<T> {}

unsafe fn __static_init_CC_TAN_27() -> CC_TAN_27_SyncCell<*mut RemapControlType> {
    CC_TAN_27_SyncCell(unsafe {
        (&raw mut (*TanInstance_57_get_mut())
            as *mut RemapControlType)

    })
}

/// The static, initialised exactly once.
pub static CC_TAN_27: std::sync::OnceLock<CC_TAN_27_SyncCell<*mut RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CC_TAN_27_get() -> &'static *mut RemapControlType {
    &CC_TAN_27.get_or_init(|| unsafe { __static_init_CC_TAN_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CC_TAN_27_get_mut() -> &'static mut *mut RemapControlType {
    let cell = CC_TAN_27.get_or_init(|| unsafe { __static_init_CC_TAN_27() });
    &mut (*(cell as *const CC_TAN_27_SyncCell<*mut RemapControlType> as *mut CC_TAN_27_SyncCell<*mut RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TickCount_32_SyncCell<T>(T);
impl<T> std::ops::Deref for TickCount_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TickCount_32_SyncCell<T> {}
unsafe impl<T> Send for TickCount_32_SyncCell<T> {}

unsafe fn __static_init_TickCount_32() -> TickCount_32_SyncCell<TickCountClass> {
    TickCount_32_SyncCell(unsafe {  <TickCountClass>::default()
    })
}

/// The static, initialised exactly once.
pub static TickCount_32: std::sync::OnceLock<TickCount_32_SyncCell<TickCountClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TickCount_32_get() -> &'static TickCountClass {
    &TickCount_32.get_or_init(|| unsafe { __static_init_TickCount_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TickCount_32_get_mut() -> &'static mut TickCountClass {
    let cell = TickCount_32.get_or_init(|| unsafe { __static_init_TickCount_32() });
    &mut (*(cell as *const TickCount_32_SyncCell<TickCountClass> as *mut TickCount_32_SyncCell<TickCountClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buttons_34_SyncCell<T>(T);
impl<T> std::ops::Deref for Buttons_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buttons_34_SyncCell<T> {}
unsafe impl<T> Send for Buttons_34_SyncCell<T> {}

unsafe fn __static_init_Buttons_34() -> Buttons_34_SyncCell<*mut GadgetClass> {
    Buttons_34_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static Buttons_34: std::sync::OnceLock<Buttons_34_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buttons_34_get() -> &'static *mut GadgetClass {
    &Buttons_34.get_or_init(|| unsafe { __static_init_Buttons_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buttons_34_get_mut() -> &'static mut *mut GadgetClass {
    let cell = Buttons_34.get_or_init(|| unsafe { __static_init_Buttons_34() });
    &mut (*(cell as *const Buttons_34_SyncCell<*mut GadgetClass> as *mut Buttons_34_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenPlayer_19_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenPlayer_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenPlayer_19_SyncCell<T> {}
unsafe impl<T> Send for ScenPlayer_19_SyncCell<T> {}

unsafe fn __static_init_ScenPlayer_19() -> ScenPlayer_19_SyncCell<ScenarioPlayerType> {
    ScenPlayer_19_SyncCell(unsafe {  ScenarioPlayerType_SCEN_PLAYER_GDI
    })
}

/// The static, initialised exactly once.
pub static ScenPlayer_19: std::sync::OnceLock<ScenPlayer_19_SyncCell<ScenarioPlayerType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_19_get() -> &'static ScenarioPlayerType {
    &ScenPlayer_19.get_or_init(|| unsafe { __static_init_ScenPlayer_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_19_get_mut() -> &'static mut ScenarioPlayerType {
    let cell = ScenPlayer_19.get_or_init(|| unsafe { __static_init_ScenPlayer_19() });
    &mut (*(cell as *const ScenPlayer_19_SyncCell<ScenarioPlayerType> as *mut ScenPlayer_19_SyncCell<ScenarioPlayerType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_37_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_37_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_37_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_37() -> ScenarioInit_37_SyncCell<i32> {
    ScenarioInit_37_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_37: std::sync::OnceLock<ScenarioInit_37_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_37_get() -> &'static i32 {
    &ScenarioInit_37.get_or_init(|| unsafe { __static_init_ScenarioInit_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_37_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_37.get_or_init(|| unsafe { __static_init_ScenarioInit_37() });
    &mut (*(cell as *const ScenarioInit_37_SyncCell<i32> as *mut ScenarioInit_37_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frame_38_SyncCell<T>(T);
impl<T> std::ops::Deref for Frame_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frame_38_SyncCell<T> {}
unsafe impl<T> Send for Frame_38_SyncCell<T> {}

unsafe fn __static_init_Frame_38() -> Frame_38_SyncCell<i32> {
    Frame_38_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static Frame_38: std::sync::OnceLock<Frame_38_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frame_38_get() -> &'static i32 {
    &Frame_38.get_or_init(|| unsafe { __static_init_Frame_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frame_38_get_mut() -> &'static mut i32 {
    let cell = Frame_38.get_or_init(|| unsafe { __static_init_Frame_38() });
    &mut (*(cell as *const Frame_38_SyncCell<i32> as *mut Frame_38_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnknownKey_39_SyncCell<T>(T);
impl<T> std::ops::Deref for UnknownKey_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnknownKey_39_SyncCell<T> {}
unsafe impl<T> Send for UnknownKey_39_SyncCell<T> {}

unsafe fn __static_init_UnknownKey_39() -> UnknownKey_39_SyncCell<i32> {
    UnknownKey_39_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static UnknownKey_39: std::sync::OnceLock<UnknownKey_39_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnknownKey_39_get() -> &'static i32 {
    &UnknownKey_39.get_or_init(|| unsafe { __static_init_UnknownKey_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnknownKey_39_get_mut() -> &'static mut i32 {
    let cell = UnknownKey_39.get_or_init(|| unsafe { __static_init_UnknownKey_39() });
    &mut (*(cell as *const UnknownKey_39_SyncCell<i32> as *mut UnknownKey_39_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_40_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_40_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_40_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_40() -> Debug_Map_40_SyncCell<bool> {
    Debug_Map_40_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_40: std::sync::OnceLock<Debug_Map_40_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_40_get() -> &'static bool {
    &Debug_Map_40.get_or_init(|| unsafe { __static_init_Debug_Map_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_40_get_mut() -> &'static mut bool {
    let cell = Debug_Map_40.get_or_init(|| unsafe { __static_init_Debug_Map_40() });
    &mut (*(cell as *const Debug_Map_40_SyncCell<bool> as *mut Debug_Map_40_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Flag_41_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Flag_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Flag_41_SyncCell<T> {}
unsafe impl<T> Send for Debug_Flag_41_SyncCell<T> {}

unsafe fn __static_init_Debug_Flag_41() -> Debug_Flag_41_SyncCell<bool> {
    Debug_Flag_41_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static Debug_Flag_41: std::sync::OnceLock<Debug_Flag_41_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Flag_41_get() -> &'static bool {
    &Debug_Flag_41.get_or_init(|| unsafe { __static_init_Debug_Flag_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Flag_41_get_mut() -> &'static mut bool {
    let cell = Debug_Flag_41.get_or_init(|| unsafe { __static_init_Debug_Flag_41() });
    &mut (*(cell as *const Debug_Flag_41_SyncCell<bool> as *mut Debug_Flag_41_SyncCell<bool>)).0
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
struct RunningAsDLL_43_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningAsDLL_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningAsDLL_43_SyncCell<T> {}
unsafe impl<T> Send for RunningAsDLL_43_SyncCell<T> {}

unsafe fn __static_init_RunningAsDLL_43() -> RunningAsDLL_43_SyncCell<bool> {
    RunningAsDLL_43_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static RunningAsDLL_43: std::sync::OnceLock<RunningAsDLL_43_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_43_get() -> &'static bool {
    &RunningAsDLL_43.get_or_init(|| unsafe { __static_init_RunningAsDLL_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_43_get_mut() -> &'static mut bool {
    let cell = RunningAsDLL_43.get_or_init(|| unsafe { __static_init_RunningAsDLL_43() });
    &mut (*(cell as *const RunningAsDLL_43_SyncCell<bool> as *mut RunningAsDLL_43_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioName_44_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioName_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioName_44_SyncCell<T> {}
unsafe impl<T> Send for ScenarioName_44_SyncCell<T> {}

unsafe fn __static_init_ScenarioName_44() -> ScenarioName_44_SyncCell<[c_char; 64]> {
    ScenarioName_44_SyncCell(unsafe {  [0 as c_char; 64]
    })
}

/// The static, initialised exactly once.
pub static ScenarioName_44: std::sync::OnceLock<ScenarioName_44_SyncCell<[c_char; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioName_44_get() -> &'static [c_char; 64] {
    &ScenarioName_44.get_or_init(|| unsafe { __static_init_ScenarioName_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioName_44_get_mut() -> &'static mut [c_char; 64] {
    let cell = ScenarioName_44.get_or_init(|| unsafe { __static_init_ScenarioName_44() });
    &mut (*(cell as *const ScenarioName_44_SyncCell<[c_char; 64]> as *mut ScenarioName_44_SyncCell<[c_char; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellX_45_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellX_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellX_45_SyncCell<T> {}
unsafe impl<T> Send for MapCellX_45_SyncCell<T> {}

unsafe fn __static_init_MapCellX_45() -> MapCellX_45_SyncCell<i32> {
    MapCellX_45_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MapCellX_45: std::sync::OnceLock<MapCellX_45_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellX_45_get() -> &'static i32 {
    &MapCellX_45.get_or_init(|| unsafe { __static_init_MapCellX_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellX_45_get_mut() -> &'static mut i32 {
    let cell = MapCellX_45.get_or_init(|| unsafe { __static_init_MapCellX_45() });
    &mut (*(cell as *const MapCellX_45_SyncCell<i32> as *mut MapCellX_45_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellY_46_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellY_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellY_46_SyncCell<T> {}
unsafe impl<T> Send for MapCellY_46_SyncCell<T> {}

unsafe fn __static_init_MapCellY_46() -> MapCellY_46_SyncCell<i32> {
    MapCellY_46_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static MapCellY_46: std::sync::OnceLock<MapCellY_46_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellY_46_get() -> &'static i32 {
    &MapCellY_46.get_or_init(|| unsafe { __static_init_MapCellY_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellY_46_get_mut() -> &'static mut i32 {
    let cell = MapCellY_46.get_or_init(|| unsafe { __static_init_MapCellY_46() });
    &mut (*(cell as *const MapCellY_46_SyncCell<i32> as *mut MapCellY_46_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellWidth_47_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellWidth_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellWidth_47_SyncCell<T> {}
unsafe impl<T> Send for MapCellWidth_47_SyncCell<T> {}

unsafe fn __static_init_MapCellWidth_47() -> MapCellWidth_47_SyncCell<i32> {
    MapCellWidth_47_SyncCell(unsafe {  32
    })
}

/// The static, initialised exactly once.
pub static MapCellWidth_47: std::sync::OnceLock<MapCellWidth_47_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellWidth_47_get() -> &'static i32 {
    &MapCellWidth_47.get_or_init(|| unsafe { __static_init_MapCellWidth_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellWidth_47_get_mut() -> &'static mut i32 {
    let cell = MapCellWidth_47.get_or_init(|| unsafe { __static_init_MapCellWidth_47() });
    &mut (*(cell as *const MapCellWidth_47_SyncCell<i32> as *mut MapCellWidth_47_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapCellHeight_48_SyncCell<T>(T);
impl<T> std::ops::Deref for MapCellHeight_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapCellHeight_48_SyncCell<T> {}
unsafe impl<T> Send for MapCellHeight_48_SyncCell<T> {}

unsafe fn __static_init_MapCellHeight_48() -> MapCellHeight_48_SyncCell<i32> {
    MapCellHeight_48_SyncCell(unsafe {  32
    })
}

/// The static, initialised exactly once.
pub static MapCellHeight_48: std::sync::OnceLock<MapCellHeight_48_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapCellHeight_48_get() -> &'static i32 {
    &MapCellHeight_48.get_or_init(|| unsafe { __static_init_MapCellHeight_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapCellHeight_48_get_mut() -> &'static mut i32 {
    let cell = MapCellHeight_48.get_or_init(|| unsafe { __static_init_MapCellHeight_48() });
    &mut (*(cell as *const MapCellHeight_48_SyncCell<i32> as *mut MapCellHeight_48_SyncCell<i32>)).0
}
pub unsafe fn hash_cstr(mut s: *const c_char) -> i64 {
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
pub unsafe fn pooled_index(mut obj: *mut ObjectClass) -> i32 {
    if !(!(obj).is_null()) {
        return -1_i32;
    }
    let mut off: i64 = ((((obj as *const c_char) as usize
        - ((*PooledObjects_50_get_mut()).as_mut_ptr()
            as *const c_char) as usize)
        / ::std::mem::size_of::<c_char>()) as i64);
    let mut sz: i64 = (::std::mem::size_of::<UnitClass>() as i64);
    if (((off) < (0_i64)) || ((off) >= ((8_i64) * (sz)))) || (((off) % (sz)) != (0_i64)) {
        return -2_i32;
    }
    return (((off) / (sz)) as i32);
}
pub unsafe fn type_index(mut obj: *const ObjectTypeClass) -> i32 {
    if !(!(obj).is_null()) {
        return -1_i32;
    }
    let mut off: i64 = ((((obj as *const c_char) as usize
        - ((*TypeTable_49_get_mut()).as_mut_ptr()
            as *const c_char) as usize)
        / ::std::mem::size_of::<c_char>()) as i64);
    let mut sz: i64 = (::std::mem::size_of::<TechnoTypeClass>() as i64);
    if (((off) < (0_i64)) || ((off) >= ((64_i64) * (sz)))) || (((off) % (sz)) != (0_i64)) {
        return -2_i32;
    }
    return (((off) / (sz)) as i32);
}

impl TechnoClass {
    pub unsafe fn Set_Mission(this: *mut Self, mut mission: i32) {
        (*this).Mission = mission;
    }
}
impl InfantryClass {
pub unsafe fn Clear_Occupy_Bit(this: *mut Self, mut coord: i32) {
        (*record_28_get_mut())
            .OccupyCalls
            .postfix_inc();
        (*record_28_get_mut()).LastOccupyCoord =
            (coord as i64);
    }
pub unsafe fn Set_Occupy_Bit(this: *mut Self, mut coord: i32) {
        (*record_28_get_mut())
            .OccupyCalls
            .postfix_inc();
        (*record_28_get_mut()).LastOccupyCoord =
            (coord as i64);
    }
}

impl HouseClass {
pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        (*record_28_get_mut())
            .HouseAsPointerCalls
            .postfix_inc();
        (*record_28_get_mut()).LastHouseArg = house;
        if ((house) < (0))
            || ((house) >= ((*record_28_get_mut()).HouseCount))
        {
            return std::ptr::null_mut();
        }
        return (&mut (*HouseTable_51_get_mut())
            [(house) as usize] as *mut HouseClass);
    }
pub unsafe fn Flag_Attach_3(this: *mut Self, mut cell: i32, mut attach: bool) {
        (*record_28_get_mut())
            .FlagAttachCalls
            .postfix_inc();
        (*record_28_get_mut()).LastFlagAttachCell = cell;
        (*record_28_get_mut()).FlagAttachUnit = 0;
    }
pub unsafe fn Flag_Attach_4(this: *mut Self, mut unit: *mut UnitClass, mut attach: bool) {
        (*record_28_get_mut())
            .FlagAttachCalls
            .postfix_inc();
        (*record_28_get_mut()).LastFlagAttachCell =
            if !(unit).is_null() {
                ((*unit).Coord as i32)
            } else {
                -1_i32
            };
        (*record_28_get_mut()).FlagAttachUnit =
            if !(unit).is_null() {
                (*unit).Idx
            } else {
                -1_i32
            };
    }
pub unsafe fn Flag_Remove(this: *mut Self, mut target: i32, mut all: bool) {
        (*record_28_get_mut())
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

impl MapClass {
pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        if ((cell) < (0)) || ((cell) >= (64)) {
            cell = 0;
        }
        return &mut (*CellTable_23_get_mut())
            [(cell) as usize];
    }
pub unsafe fn Next_Object(this: *mut Self, mut obj: *mut ObjectClass) -> *mut ObjectClass {
        let mut idx: i32 = (unsafe { pooled_index(obj) });
        let mut next: i32 = (if ((idx) < (0)) { 0 } else { ((idx) + (1)) });
        if ((next) >= (8)) {
            return std::ptr::null_mut();
        }
        return (&raw mut (*PooledObjects_50_get_mut())[(next) as usize] as *mut ObjectClass);
    }
}

impl GadgetClass {
pub unsafe fn Turn_On(this: *mut Self) {
        (*this).OnOff = 1;
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).OnOff = 0;
    }
pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
    }
pub unsafe fn Set_Value(this: *mut Self, mut value: i32) {
        (*this).Value = value;
        (*record_28_get_mut())
            .GaugeSetValueCalls
            .postfix_inc();
        (*record_28_get_mut()).LastGaugeValue = value;
    }
pub unsafe fn Get_Value(this: *mut Self) -> i32 {
        return (*this).Value;
    }
pub unsafe fn Set_Direction(this: *mut Self, mut dir: i32) {
        (*this).Direction = dir;
    }
pub unsafe fn Get_Direction(this: *mut Self) -> i32 {
        return (*this).Direction;
    }
}

impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*record_28_get_mut())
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
        (*record_28_get_mut())
            .FillRectCalls
            .postfix_inc();
        (*record_28_get_mut()).LastFillX1 = x1;
        (*record_28_get_mut()).LastFillY1 = y1;
        (*record_28_get_mut()).LastFillX2 = x2;
        (*record_28_get_mut()).LastFillY2 = y2;
        (*record_28_get_mut()).LastFillColor = color;
    }
}
impl KeyboardClass {
    pub unsafe fn Down(mut key: i32) -> bool {
        (*record_28_get_mut())
            .KeyboardDownCalls
            .postfix_inc();
        return (((*record_28_get_mut()).KeyboardDownResult)
            != (0));
    }
}
impl TickCountClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        return ((*record_28_get_mut()).TickValue as i32);
    }
}
impl MouseClass {
pub unsafe fn One_Time(this: *mut Self) {
        (*record_28_get_mut())
            .MouseOneTimeCalls
            .postfix_inc();
    }
pub unsafe fn Init_IO(this: *mut Self) {
        (*record_28_get_mut())
            .MouseInitIOCalls
            .postfix_inc();
    }
pub unsafe fn AI(this: *mut Self, input: *mut i32, mut x: i32, mut y: i32) {
        (*record_28_get_mut())
            .MouseAICalls
            .postfix_inc();
        (*record_28_get_mut()).LastMouseAIInput = (*input);
    }
pub unsafe fn Draw_It(this: *mut Self, mut forced: bool) {
        (*record_28_get_mut())
            .MouseDrawItCalls
            .postfix_inc();
    }
pub unsafe fn Read_INI(this: *mut Self, mut buffer: *mut c_char) {
        (*record_28_get_mut())
            .MouseReadINICalls
            .postfix_inc();
    }
pub unsafe fn Write_INI(this: *mut Self, mut buffer: *mut c_char) {
        (*record_28_get_mut())
            .MouseWriteINICalls
            .postfix_inc();
    }
pub unsafe fn Scroll_Map(
        this: *mut Self,
        mut facing: i32,
        distance: *mut i32,
        mut really: bool,
    ) -> bool {
        (*record_28_get_mut())
            .MouseScrollMapCalls
            .postfix_inc();
        return true;
    }
pub unsafe fn Render(this: *mut Self) {
        (*record_28_get_mut())
            .RenderCalls
            .postfix_inc();
    }
pub unsafe fn Unselect_All(this: *mut Self) {
        (*record_28_get_mut())
            .UnselectAllCalls
            .postfix_inc();
        (unsafe {
            SelectedObjectsType::Clear(
                &raw mut (*CurrentObject_25_get_mut()),
            )
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    (*CurrentObject_25_get_mut()).Items
                        [(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: i32) {
        (*record_28_get_mut())
            .SetTacticalCalls
            .postfix_inc();
        (*record_28_get_mut()).LastTacticalCoord =
            (coord as i64);
        (*this).TacticalCoord = coord;
    }
pub unsafe fn Set_Cursor_Pos(this: *mut Self, mut cell: i32) {
        (*record_28_get_mut())
            .SetCursorPosCalls
            .postfix_inc();
        (*record_28_get_mut()).LastCursorPosCell = cell;
    }
}

impl MissionClass {
    pub unsafe fn Mission_Name(mut mission: MissionType) -> *const c_char {
        (*record_28_get_mut())
            .MissionNameCalls
            .postfix_inc();
        if (((mission as i32) == (MissionType_MISSION_NONE as i32)) || ((mission as i32) < (0)))
            || ((mission as i32) >= (MissionType_MISSION_COUNT as i32))
        {
            return c"None".as_ptr();
        }
        return (*Missions_63_get_mut())[(mission) as usize];
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Missions_63_SyncCell<T>(T);
impl<T> std::ops::Deref for Missions_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Missions_63_SyncCell<T> {}
unsafe impl<T> Send for Missions_63_SyncCell<T> {}

unsafe fn __static_init_Missions_63() -> Missions_63_SyncCell<[*const c_char; 22]> {
    Missions_63_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static Missions_63: std::sync::OnceLock<Missions_63_SyncCell<[*const c_char; 22]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Missions_63_get() -> &'static [*const c_char; 22] {
    &Missions_63.get_or_init(|| unsafe { __static_init_Missions_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Missions_63_get_mut() -> &'static mut [*const c_char; 22] {
    let cell = Missions_63.get_or_init(|| unsafe { __static_init_Missions_63() });
    &mut (*(cell as *const Missions_63_SyncCell<[*const c_char; 22]> as *mut Missions_63_SyncCell<[*const c_char; 22]>)).0
}
pub unsafe fn Click_Cell_Calc(mut x: i32, mut y: i32) -> i32 {
    (*record_28_get_mut())
        .ClickCellCalcCalls
        .postfix_inc();
    return (*record_28_get_mut()).ClickCellResult;
}
pub unsafe fn Cell_Object(mut cell: i32, mut x: i32, mut y: i32) -> *mut ObjectClass {
    (*record_28_get_mut())
        .CellObjectCalls
        .postfix_inc();
    if (((*record_28_get_mut()).CellObjectResult) < (0)) {
        return std::ptr::null_mut();
    }
    return (&raw mut (*PooledObjects_50_get_mut())[((*record_28_get_mut()).CellObjectResult) as usize] as *mut ObjectClass);
}
pub unsafe fn Pixel_To_Coord(mut x: i32, mut y: i32) -> i32 {
    return ((*record_28_get_mut()).PixelCoordResult as i32);
}
pub unsafe fn Get_Mouse_X() -> i32 {
    return (*(*_Kbd_31_get_mut())).MouseQX;
}
pub unsafe fn Get_Mouse_Y() -> i32 {
    return (*(*_Kbd_31_get_mut())).MouseQY;
}
pub unsafe fn Is_Spot_Free(mut coord: i32) -> bool {
    (*record_28_get_mut())
        .SpotFreeCalls
        .postfix_inc();
    return (((*record_28_get_mut()).SpotFreeResult) != (0));
}
pub unsafe fn Closest_Free_Spot(mut coord: i32) -> i32 {
    (*record_28_get_mut())
        .ClosestCalls
        .postfix_inc();
    return ((*record_28_get_mut()).ClosestResult as i32);
}
pub unsafe fn Set_Default_Mouse(mut shape: i32) {
    (*record_28_get_mut())
        .DefaultMouseCalls
        .postfix_inc();
    (*record_28_get_mut()).LastDefaultMouse = shape;
}
pub unsafe fn Override_Mouse_Shape(mut shape: i32) {
    (*record_28_get_mut())
        .OverrideMouseCalls
        .postfix_inc();
    (*record_28_get_mut()).LastOverrideMouse = shape;
}
pub unsafe fn Flag_To_Redraw(mut redraw: bool) {
    (*record_28_get_mut())
        .FlagRedrawCalls
        .postfix_inc();
}
pub unsafe fn Flag_Cell(mut cell: i32) {
    (*record_28_get_mut())
        .FlagCellCalls
        .postfix_inc();
    (*record_28_get_mut()).LastFlagCell = cell;
}
pub unsafe fn Add_A_Button(gadget: *mut GadgetClass) {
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
pub unsafe fn Remove_A_Button(gadget: *mut GadgetClass) {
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
pub unsafe fn Do_Menu(mut menus: *mut *const c_char, mut hidden: bool) -> i32 {
    (*record_28_get_mut())
        .DoMenuCalls
        .postfix_inc();
    (*record_28_get_mut()).LastDoMenuHash = (unsafe {
        hash_cstr(
            if (!(menus).is_null()) && (!(*menus.offset((0) as isize)).is_null()) {
                (*menus.offset((0) as isize))
            } else {
                c"".as_ptr()
            },
        )
    });
    if (((*record_28_get_mut()).DoMenuPos)
        < ((*record_28_get_mut()).DoMenuSeqLen))
    {
        return (*record_28_get_mut()).DoMenuSeq
            [((*record_28_get_mut())
                .DoMenuPos
                .postfix_inc()) as usize];
    }
    return -1_i32;
}
pub unsafe fn Go_Editor(mut value: i32) {
    (*record_28_get_mut())
        .GoEditorCalls
        .postfix_inc();
    (*record_28_get_mut()).LastGoEditorValue = value;
}
pub unsafe fn Prog_End() {
    (*record_28_get_mut())
        .ProgEndCalls
        .postfix_inc();
}
pub unsafe fn Start_Scenario(mut name: *const c_char) {
    (*record_28_get_mut())
        .StartScenarioCalls
        .postfix_inc();
    (unsafe {
        cnc_sprintf((*record_28_get_mut())
                .LastStartScenarioName
                .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(name).is_null() {
                name
            } else {
                c"".as_ptr()
            }))]))
    });
}
pub unsafe fn WWGetPrivateProfileInt(
    mut section: *const c_char,
    mut key: *const c_char,
    mut def: i32,
    mut buffer: *mut c_char,
) -> i32 {
    (*record_28_get_mut())
        .WWGetProfileCalls
        .postfix_inc();
    (*record_28_get_mut()).LastWWGetSectionHash =
        (unsafe { hash_cstr(section) });
    (*record_28_get_mut()).LastWWGetKeyHash =
        (unsafe { hash_cstr(key) });
    return (*record_28_get_mut()).WWGetProfileResult;
}
pub unsafe fn WWWritePrivateProfileInt(
    mut section: *const c_char,
    mut key: *const c_char,
    mut value: i32,
    mut buffer: *mut c_char,
) -> i32 {
    (*record_28_get_mut())
        .WWWriteProfileCalls
        .postfix_inc();
    (*record_28_get_mut()).LastWWWriteValue = value;
    return 1;
}
pub unsafe fn Text_String(mut text: i32) -> *const c_char {
    (*record_28_get_mut())
        .TextStringCalls
        .postfix_inc();
    (*record_28_get_mut()).LastTextStringId = text;
    (unsafe {
        cnc_sprintf((*TextStringBuf_59_get_mut()).as_mut_ptr(), c"TXT%d".as_ptr(), Box::new([CrtArg::Signed((text) as i64)]))
    });
    return ((*TextStringBuf_59_get_mut()).as_mut_ptr())
        .cast_const();
}
pub unsafe fn As_Target(mut cell: i32) -> i32 {
    return (cell as i32);
}
pub unsafe fn Hide_Mouse() {
    (*record_28_get_mut())
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse() {
    (*record_28_get_mut())
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back() {
    (*record_28_get_mut())
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn fancy_record(
    mut text_hash: i64,
    mut x: i32,
    mut y: i32,
    mut back: i32,
    mut flags: i32,
    mut quant: i64,
) {
    (*record_28_get_mut())
        .FancyCalls
        .postfix_inc();
    (*record_28_get_mut()).LastFancyTextHash = text_hash;
    (*record_28_get_mut()).LastFancyX = x;
    (*record_28_get_mut()).LastFancyY = y;
    (*record_28_get_mut()).LastFancyBack = back;
    (*record_28_get_mut()).LastFancyFlags = flags;
    (*record_28_get_mut()).LastFancyQuant = quant;
}
pub unsafe fn Fancy_Text_Print_89(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
) {
    (unsafe { fancy_record((unsafe { hash_cstr(text) }), x, y, back, flags, 0_i64) });
}
pub unsafe fn Fancy_Text_Print_90(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: i32,
    mut flags: i32,
    mut quant: i32,
) {
    (unsafe {
        fancy_record(
            (unsafe { hash_cstr(text) }),
            x,
            y,
            back,
            flags,
            (quant as i64),
        )
    });
}
pub unsafe fn Hires_Retrieve(mut filename: *const c_char) -> *const c_void {
    return ((*SeenBuffStorage_58_get_mut()).as_mut_ptr()
        as *const c_void);
}
impl CCMessageBoxClass {
    pub unsafe fn Process(
        this: *mut Self,
        mut message: *const c_char,
        mut yes: i32,
        mut no: i32,
    ) -> i32 {
        (*record_28_get_mut())
            .MessageBoxCalls
            .postfix_inc();
        (*record_28_get_mut()).LastMessageHash =
            (unsafe { hash_cstr(message) });
        return (*record_28_get_mut()).MessageBoxResult;
    }
}
pub unsafe fn CCMessageBox() -> *mut CCMessageBoxClass {
    return &mut (*messageBox_55_get_mut());
}
impl MapEditClass {
pub unsafe fn Placement_Dialog(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .StubPlacementDialogCalls
            .postfix_inc();
        return (*record_28_get_mut()).PlacementDialogResult;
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
        return (*record_28_get_mut()).PlaceObjectResult;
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
        mut house: i32,
        mut btnlist: *mut GadgetClass,
        mut base_id: i32,
    ) {
        (*record_28_get_mut())
            .SetHouseButtonsCalls
            .postfix_inc();
        (*record_28_get_mut()).LastHouseButtonsHouse =
            (house as i32);
        (*record_28_get_mut()).LastHouseButtonsBase = base_id;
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
        return (*record_28_get_mut()).NewScenarioResult;
    }
pub unsafe fn Load_Scenario(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .StubLoadScenarioCalls
            .postfix_inc();
        return (*record_28_get_mut()).LoadScenarioResult;
    }
pub unsafe fn Save_Scenario(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .StubSaveScenarioCalls
            .postfix_inc();
        return (*record_28_get_mut()).SaveScenarioResult;
    }
pub unsafe fn Size_Map(this: *mut Self, mut x: i32, mut y: i32, mut w: i32, mut h: i32) -> i32 {
        (*record_28_get_mut())
            .StubSizeMapCalls
            .postfix_inc();
        (*record_28_get_mut()).LastSizeMapX = x;
        (*record_28_get_mut()).LastSizeMapY = y;
        (*record_28_get_mut()).LastSizeMapW = w;
        (*record_28_get_mut()).LastSizeMapH = h;
        return (*record_28_get_mut()).SizeMapResult;
    }
pub unsafe fn Scenario_Dialog(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .StubScenarioDialogCalls
            .postfix_inc();
        return (*record_28_get_mut()).ScenarioDialogResult;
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
        return (*record_28_get_mut()).SelectTriggerResult;
    }
pub unsafe fn Edit_Trigger(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .StubEditTriggerCalls
            .postfix_inc();
        return (*record_28_get_mut()).EditTriggerResult;
    }
pub unsafe fn Import_Triggers(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .StubImportTriggersCalls
            .postfix_inc();
        return (*record_28_get_mut()).ImportTriggersResult;
    }
pub unsafe fn Import_Teams(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .StubImportTeamsCalls
            .postfix_inc();
        return (*record_28_get_mut()).ImportTeamsResult;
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
        return (*record_28_get_mut()).SelectTeamResult;
    }
pub unsafe fn Edit_Team(this: *mut Self) -> i32 {
        (*record_28_get_mut())
            .StubEditTeamCalls
            .postfix_inc();
        return (*record_28_get_mut()).EditTeamResult;
    }
pub unsafe fn Team_Members(this: *mut Self, mut house: i32) -> i32 {
        (*record_28_get_mut())
            .StubTeamMembersCalls
            .postfix_inc();
        (*record_28_get_mut()).LastTeamMembersHouse =
            (house as i32);
        return (*record_28_get_mut()).TeamMembersResult;
    }
pub unsafe fn Draw_Member(
        this: *mut Self,
        mut ptr: *const TechnoTypeClass,
        mut index: i32,
        mut quant: i32,
        mut house: i32,
        mut pic_x: i32,
        mut pic_y: i32,
    ) {
        (*record_28_get_mut())
            .StubDrawMemberCalls
            .postfix_inc();
    }
pub unsafe fn Build_Mission_List(
        this: *mut Self,
        mut missioncount: i32,
        mut missions: *mut c_void,
        mut missionbuf: *mut [c_char; 20],
        mut list: *mut ListClass,
    ) {
        (*record_28_get_mut())
            .StubBuildMissionListCalls
            .postfix_inc();
    }
pub unsafe fn One_Time(this: *mut Self) {
        (unsafe { MouseClass::One_Time(this as *mut MouseClass) });
        (*this).MapArea = {
            let mut __p: *mut ControlClass = Box::leak(Box::new(std::mem::zeroed()));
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
            let mut __p: *mut TextButtonClass = Box::leak(Box::new(std::mem::zeroed()));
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
            let mut __p: *mut TextButtonClass = Box::leak(Box::new(std::mem::zeroed()));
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
            let mut __p: *mut TextButtonClass = Box::leak(Box::new(std::mem::zeroed()));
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
            let mut __p: *mut TextButtonClass = Box::leak(Box::new(std::mem::zeroed()));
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
            let mut __p: *mut TextButtonClass = Box::leak(Box::new(std::mem::zeroed()));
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
            let mut __p: *mut TextButtonClass = Box::leak(Box::new(std::mem::zeroed()));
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
            let mut __p: *mut TextButtonClass = Box::leak(Box::new(std::mem::zeroed()));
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
            let mut __p: *mut ListClass = Box::leak(Box::new(std::mem::zeroed()));
            ListClass::construct(
                __p,
                (anon_17_POPUP_MISSIONLIST as i32),
                (anon_17_POPUP_MISSION_X as i32),
                (anon_17_POPUP_MISSION_Y as i32),
                (anon_17_POPUP_MISSION_W as i32),
                (anon_17_POPUP_MISSION_H as i32),
                (((4) | (8)) | (16)),
                (unsafe { Hires_Retrieve(c"BTN-UP.SHP".as_ptr()) }),
                (unsafe { Hires_Retrieve(c"BTN-DN.SHP".as_ptr()) }),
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
                                    (*MapEditMissions_36_get_mut())[(i) as usize],
                                )
                            }),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        (*this).HealthGauge = {
            let mut __p: *mut TriColorGaugeClass =
                Box::leak(Box::new(std::mem::zeroed()));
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
        (*HealthBuf_35_get_mut())[(0) as usize] =
            (0 as c_char);
        (*this).HealthText = {
            let mut __p: *mut TextLabelClass = Box::leak(Box::new(std::mem::zeroed()));
            TextLabelClass::construct_1(
                __p,
                (*HealthBuf_35_get_mut()).as_mut_ptr(),
                ((anon_17_POPUP_HEALTH_X as i32) + ((anon_17_POPUP_HEALTH_W as i32) / (2))),
                (((anon_17_POPUP_HEALTH_Y as i32) + (anon_17_POPUP_HEALTH_H as i32)) + (1)),
                (*CC_GREEN_26_get_mut()),
                ((((1) | (64)) | (4)) | (8)),
            );
            __p
        };
        (*this).FacingDial = {
            let mut __p: *mut Dial8Class = Box::leak(Box::new(std::mem::zeroed()));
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
            let mut __p: *mut GaugeClass = Box::leak(Box::new(std::mem::zeroed()));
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
            let mut __p: *mut TextLabelClass = Box::leak(Box::new(std::mem::zeroed()));
            TextLabelClass::construct_2(
                __p,
                c"Base:".as_ptr(),
                ((anon_17_POPUP_BASE_X as i32) - (3)),
                (anon_17_POPUP_BASE_Y as i32),
                (*CC_GREEN_26_get_mut()),
                ((((2) | (16)) | (4)) | (8)),
            );
            __p
        };
        (unsafe { GaugeClass::Set_Maximum(&raw mut (*(*this).BaseGauge), 100) });
        (unsafe {
            let _value: i32 = (*this).BasePercent;
            GadgetClass::Set_Value(&raw mut (*((*this).BaseGauge as *mut GadgetClass)), _value)
        });
    }
pub unsafe fn Init_IO(this: *mut Self) {
        if !(*Debug_Map_40_get_mut()) {
            (unsafe { MouseClass::Init_IO(this as *mut MouseClass) });
        } else {
            (*Buttons_34_get_mut()) = std::ptr::null_mut();
            (unsafe { Add_A_Button(&mut (*((*this).BaseGauge as *mut GadgetClass))) });
            (unsafe { Add_A_Button(&mut (*((*this).BaseLabel as *mut GadgetClass))) });
            (unsafe { Add_A_Button(&mut (*((*this).MapArea as *mut GadgetClass))) });
        }
    }
pub unsafe fn Read_INI(this: *mut Self, mut buffer: *mut c_char) {
        (unsafe { MouseClass::Read_INI(this as *mut MouseClass, buffer) });
        (*this).BasePercent = (unsafe {
            WWGetPrivateProfileInt(c"Basic".as_ptr(), c"Percent".as_ptr(), 0, buffer)
        });
        (unsafe {
            let _value: i32 = (*this).BasePercent;
            GadgetClass::Set_Value(&raw mut (*((*this).BaseGauge as *mut GadgetClass)), _value)
        });
    }
pub unsafe fn Write_INI(this: *mut Self, mut buffer: *mut c_char) {
        (unsafe { MouseClass::Write_INI(this as *mut MouseClass, buffer) });
        (unsafe {
            WWWritePrivateProfileInt(
                c"Basic".as_ptr(),
                c"Percent".as_ptr(),
                (*this).BasePercent,
                buffer,
            )
        });
    }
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
pub unsafe fn AI(this: *mut Self, input: *mut i32, mut x: i32, mut y: i32) {
        let mut rc: i32 = 0_i32;
        let mut mission: MissionType = (0 as c_char);
        let mut strength: i32 = 0_i32;
        let mut cell: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut found: i32 = 0_i32;
        let mut waypt_idx: i32 = 0_i32;
        let mut node: *mut BaseNodeClass = std::ptr::null_mut();
        let mut house: i32 = 0_i32;
        if (*Debug_Flag_41_get_mut()) {
            if ((*input) == ((60) | (8192))) {
                (*ScenarioInit_37_get_mut()) = 0;
                if (*Debug_Map_40_get_mut())
                    && ((*this).Changed != 0)
                {
                    rc = (unsafe {
                        CCMessageBoxClass::Process(
                            &raw mut (*(unsafe { CCMessageBox() })),
                            c"Save Changes?".as_ptr(),
                            200,
                            201,
                        )
                    });
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*HiddenPage_29_get_mut()),
                        )
                    });
                    (unsafe { Flag_To_Redraw(true) });
                    (unsafe { MouseClass::Render(this as *mut MouseClass) });
                    if ((rc) == (0)) {
                        if ((unsafe { MapEditClass::Save_Scenario(this) }) != (0)) {
                            (*input) = 0;
                        } else {
                            (*this).Changed = 0;
                            (unsafe {
                                Go_Editor(
                                    (!(*Debug_Map_40_get_mut())
                                        as i32),
                                )
                            });
                        }
                    } else {
                        (unsafe {
                            Go_Editor(
                                (!(*Debug_Map_40_get_mut())
                                    as i32),
                            )
                        });
                    }
                } else {
                    if !(*Debug_Map_40_get_mut()) {
                        (*this).Changed = 0;
                    }
                    (unsafe {
                        Go_Editor(
                            (!(*Debug_Map_40_get_mut())
                                as i32),
                        )
                    });
                }
            }
        }
        if !(*Debug_Map_40_get_mut()) {
            (unsafe { MouseClass::AI(this as *mut MouseClass, input, x, y) });
            return;
        }
        (*Frame_38_get_mut()).postfix_inc();
        if ((((unsafe { Get_Mouse_X() }) > ((*this).TacPixelX))
            && ((unsafe { Get_Mouse_X() })
                < (((*this).TacPixelX)
                    + (unsafe { Lepton_To_Pixel(((*this).TacLeptonWidth as i32)) }))))
            && ((unsafe { Get_Mouse_Y() }) > ((*this).TacPixelY)))
            && ((unsafe { Get_Mouse_Y() })
                < (((*this).TacPixelY)
                    + (unsafe { Lepton_To_Pixel(((*this).TacLeptonHeight as i32)) })))
        {
            if !((*this).CurTrigger).is_null() {
                (unsafe { Override_Mouse_Shape(1) });
            } else {
                (unsafe { Override_Mouse_Shape(0) });
            }
        }
        if ((((unsafe { Get_Mouse_X() }) >= ((*this).TacPixelX))
            && ((unsafe { Get_Mouse_X() })
                <= (((*this).TacPixelX)
                    + (unsafe { Lepton_To_Pixel(((*this).TacLeptonWidth as i32)) }))))
            && ((unsafe { Get_Mouse_Y() }) >= ((*this).TacPixelY)))
            && ((unsafe { Get_Mouse_Y() })
                <= (((*this).TacPixelY)
                    + (unsafe { Lepton_To_Pixel(((*this).TacLeptonHeight as i32)) })))
        {
            cell = (unsafe {
                Click_Cell_Calc((unsafe { Get_Mouse_X() }), (unsafe { Get_Mouse_Y() }))
            });
            if ((cell) != (-1_i32)) {
                (unsafe { MouseClass::Set_Cursor_Pos(this as *mut MouseClass, cell) });
                if !((*this).PendingObject).is_null() {
                    (unsafe { Flag_To_Redraw(true) });
                }
            }
        }
        rc = ((unsafe { MapEditClass::Mouse_Moved(this) }) as i32);
        if ((*this).LMouseDown != 0) && (rc != 0) {
            if !((*this).PendingObject).is_null() {
                (unsafe { Flag_To_Redraw(true) });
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
                            &raw const (*CurrentObject_25_get_mut()),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            ObjectClass::Unselect(
                                &raw mut (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*CurrentObject_25_get_mut()),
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
                    (*Debug_Passable_42_get_mut()) =
                        (((*Debug_Passable_42_get_mut())
                            as i32)
                            == (false as i32));
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*HiddenPage_29_get_mut()),
                        )
                    });
                    (unsafe { Flag_To_Redraw(true) });
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == 82 => {
                    if !(!((*this).PendingObject).is_null()) {
                        if ((unsafe {
                            SelectedObjectsType::Count(
                                &raw const (*CurrentObject_25_get_mut()),
                            )
                        }) != 0)
                        {
                            (unsafe {
                                ObjectClass::Unselect(
                                    &raw mut (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*CurrentObject_25_get_mut()),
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
                                    &raw mut (*(unsafe { CCMessageBox() })),
                                    c"Exit Scenario Editor?".as_ptr(),
                                    200,
                                    201,
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*HiddenPage_29_get_mut()),
                                )
                            });
                            (unsafe { Flag_To_Redraw(true) });
                            (unsafe { MouseClass::Render(this as *mut MouseClass) });
                            if ((rc) == (1)) {
                                (*input) = 0;
                                break 'switch;
                            }
                            if ((*this).Changed != 0) {
                                rc = (unsafe {
                                    CCMessageBoxClass::Process(
                                        &raw mut (*(unsafe { CCMessageBox() })),
                                        c"Save Changes?".as_ptr(),
                                        200,
                                        201,
                                    )
                                });
                                (unsafe {
                                    GraphicBufferClass::Clear(
                                        &raw mut (*HiddenPage_29_get_mut()),
                                    )
                                });
                                (unsafe { Flag_To_Redraw(true) });
                                (unsafe { MouseClass::Render(this as *mut MouseClass) });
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
                    (unsafe { Prog_End() });
                    cpp2rust_exit(0);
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
                        (*ScenarioInit_37_get_mut())
                            .postfix_inc();
                        (unsafe {
                            let _coord: i32 = (*this).Waypoint[(26) as usize];
                            MouseClass::Set_Tactical_Position(this as *mut MouseClass, _coord)
                        });
                        (*ScenarioInit_37_get_mut())
                            .postfix_dec();
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*HiddenPage_29_get_mut()),
                            )
                        });
                        (unsafe { Flag_To_Redraw(true) });
                        (unsafe { MouseClass::Render(this as *mut MouseClass) });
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
                            (*(unsafe { MapClass::operator_index(&raw mut (*(this as *mut MapClass)), cell) }))
                                .IsWaypoint = 0;
                            (unsafe { Flag_Cell(cell) });
                        }
                    }
                    (*this).Waypoint[(26) as usize] =
                        (unsafe { Coord_Cell((*this).TacticalCoord) });
                    (*(unsafe {
                        let _cell: i32 = (unsafe { Coord_Cell((*this).TacticalCoord) });
                        MapClass::operator_index(&raw mut (*(this as *mut MapClass)), _cell)
                    }))
                    .IsWaypoint = 1;
                    (unsafe { Flag_Cell((unsafe { Coord_Cell((*this).TacticalCoord) })) });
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
                            (*(unsafe { MapClass::operator_index(&raw mut (*(this as *mut MapClass)), cell) }))
                                .IsWaypoint = 0;
                            (unsafe { Flag_Cell(cell) });
                        }
                    }
                    (*this).Waypoint[(27) as usize] = (*this).CurrentCell;
                    (*(unsafe {
                        let _cell: i32 = (*this).CurrentCell;
                        MapClass::operator_index(&raw mut (*(this as *mut MapClass)), _cell)
                    }))
                    .IsWaypoint = 1;
                    (unsafe { Flag_Cell((*this).CurrentCell) });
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
                        waypt_idx = ((unsafe { KN_To_KA(((*input) & (255))) }) - (16));
                        cell = (*this).Waypoint[(waypt_idx) as usize];
                        if ((cell) != (-1_i32)) {
                            if (((*this).Waypoint[(26) as usize]) != (cell))
                                && (((*this).Waypoint[(27) as usize]) != (cell))
                            {
                                (*(unsafe { MapClass::operator_index(&raw mut (*(this as *mut MapClass)), cell) }))
                                    .IsWaypoint = 0;
                            }
                            (unsafe { Flag_Cell(cell) });
                        }
                        (*this).Waypoint[(waypt_idx) as usize] = (*this).CurrentCell;
                        (*(unsafe {
                            let _cell: i32 = (*this).CurrentCell;
                            MapClass::operator_index(&raw mut (*(this as *mut MapClass)), _cell)
                        }))
                        .IsWaypoint = 1;
                        (*this).Changed = 1;
                        (unsafe { Flag_Cell((*this).CurrentCell) });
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
                        waypt_idx = ((unsafe { KN_To_KA(((*input) & (255))) }) - (2));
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
                                &raw mut (*CurrentObject_25_get_mut()),
                                0,
                            )
                        }))
                        .is_null())
                        {
                            waypt_idx = ((unsafe { KN_To_KA(((*input) & (255))) }) - (2));
                            house = (((anon_18_HOUSE_MULTI1 as i32) + (waypt_idx)) as i32);
                            if (!(unsafe { HouseClass::As_Pointer(house) }).is_null())
                                && ((unsafe {
                                    ObjectClass::What_Am_I(
                                        &raw const (*(*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*CurrentObject_25_get_mut()),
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
                                                &raw mut (*CurrentObject_25_get_mut()),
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
                                            (unsafe { As_Target((*this).CurrentCell) }),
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
                                MapClass::operator_index(&raw mut (*(this as *mut MapClass)), _cell)
                            }))
                            .IsWaypoint = 0;
                        }
                        (*this).Changed = 1;
                        (unsafe { Flag_Cell((*this).CurrentCell) });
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
                                        &raw const (*CurrentObject_25_get_mut()),
                                    )
                                }) != 0)
                                    && ((((unsafe {
                                        TickCountClass::Time(
                                            &raw mut (*TickCount_32_get_mut()),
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
                                            let _x: i32 = (*(*_Kbd_31_get_mut()))
                                            .MouseQX;
                                            let _y: i32 = (*(*_Kbd_31_get_mut()))
                                            .MouseQY;
                                            Click_Cell_Calc(_x, _y)
                                        });
                                        (unsafe {
                                            GraphicBufferClass::Clear(
                                                &raw mut (*HiddenPage_29_get_mut()),
                                            )
                                        });
                                        (unsafe { Flag_To_Redraw(true) });
                                        (unsafe { MouseClass::Render(this as *mut MouseClass) });
                                    }
                                }
                            }
                        }
                        (*this).LastClickTime = ((unsafe {
                            TickCountClass::Time(
                                &raw mut (*TickCount_32_get_mut()),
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
                            &raw const (*CurrentObject_25_get_mut()),
                        )
                    }) != 0)
                    {
                        (unsafe {
                            ObjectClass::Move(
                                &raw mut (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*CurrentObject_25_get_mut()),
                                        0,
                                    )
                                }))),
                                (unsafe { KN_To_Facing((*input)) }),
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
                            &raw const (*CurrentObject_25_get_mut()),
                        )
                    }) != 0)
                    {
                        if !((*(*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*CurrentObject_25_get_mut()),
                                0,
                            )
                        })))
                        .Trigger)
                            .is_null()
                        {
                            (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            })))
                            .Trigger = std::ptr::null_mut();
                        } else {
                            if ((unsafe {
                                ObjectClass::What_Am_I(
                                    &raw const (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*CurrentObject_25_get_mut()),
                                            0,
                                        )
                                    }))
                                    .cast_const()),
                                )
                            }) == (anon_20_RTTI_BUILDING as i32))
                                && (unsafe {
                                    BaseClass::Is_Node(
                                        &raw mut (*Base_24_get_mut()),
                                        ((*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*CurrentObject_25_get_mut()),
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
                                                &raw mut (*CurrentObject_25_get_mut()),
                                                0,
                                            )
                                        }))
                                            as *mut BuildingClass),
                                    )
                                });
                                (unsafe {
                                    BaseNodeList::Delete(
                                        &raw mut (*Base_24_get_mut())
                                        .Nodes,
                                        &mut (*node),
                                    )
                                });
                            }
                            {
                                let mut __p = (*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*CurrentObject_25_get_mut()),
                                        0,
                                    )
                                }));
                                if !__p.is_null() {
                                    ObjectClass::operator_delete(__p as *mut c_void)
                                }
                            };
                            (unsafe { MapEditClass::Popup_Controls(this) });
                        }
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*HiddenPage_29_get_mut()),
                            )
                        });
                        (unsafe { Flag_To_Redraw(true) });
                        (*this).Changed = 1;
                    } else {
                        if ((*this).CurrentCell != 0) {
                            if ((*(unsafe {
                                let _cell: i32 = (*this).CurrentCell;
                                MapClass::operator_index(&raw mut (*(this as *mut MapClass)), _cell)
                            }))
                            .IsTrigger
                                != 0)
                            {
                                (*(unsafe {
                                    let _cell: i32 = (*this).CurrentCell;
                                    MapClass::operator_index(&raw mut (*(this as *mut MapClass)), _cell)
                                }))
                                .IsTrigger = 0;
                                (*CellTriggers_22_get_mut())
                                    [((*this).CurrentCell) as usize] = std::ptr::null_mut();
                                (unsafe {
                                    GraphicBufferClass::Clear(
                                        &raw mut (*HiddenPage_29_get_mut()),
                                    )
                                });
                                (unsafe { Flag_To_Redraw(true) });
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
                                    &raw mut (*CurrentObject_25_get_mut()),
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
                                            &raw mut (*CurrentObject_25_get_mut()),
                                            0,
                                        )
                                    }))
                                    .cast_const()),
                                )
                            }),
                            (*Buttons_34_get_mut()),
                            (anon_17_POPUP_GDI as i32),
                        )
                    });
                    (unsafe {
                        GraphicBufferClass::Clear(
                            &raw mut (*HiddenPage_29_get_mut()),
                        )
                    });
                    (unsafe { Flag_To_Redraw(true) });
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((anon_17_POPUP_MISSIONLIST as i32) | (32768)) => {
                    if (unsafe {
                        ObjectClass::Is_Techno(
                            &raw const (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) {
                        mission = (*MapEditMissions_36_get_mut())[(unsafe {
                            ListClass::Current_Index(&raw mut (*(*this).MissionList))
                        }) as usize];
                        if ((unsafe {
                            ObjectClass::Get_Mission(
                                &raw const (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*CurrentObject_25_get_mut()),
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
                                            &raw mut (*CurrentObject_25_get_mut()),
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
                    (unsafe { Flag_To_Redraw(true) });
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((anon_17_POPUP_HEALTHGAUGE as i32) | (32768)) => {
                    if (unsafe {
                        ObjectClass::Is_Techno(
                            &raw const (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) {
                        strength = ((unsafe {
                            Fixed_To_Cardinal(
                                ((*(unsafe {
                                    ObjectClass::Class_Of(
                                        &raw mut (*(*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*CurrentObject_25_get_mut()),
                                                0,
                                            )
                                        }))),
                                    )
                                }))
                                .MaxStrength as u32),
                                ((unsafe {
                                    GadgetClass::Get_Value(&raw mut (*((*this).HealthGauge as *mut GadgetClass)))
                                }) as u32),
                            )
                        }) as i32);
                        if ((strength) <= (0)) {
                            strength = 1;
                        }
                        if ((strength)
                            != ((*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            })))
                            .Strength))
                        {
                            (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            })))
                            .Strength = strength;
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*HiddenPage_29_get_mut()),
                                )
                            });
                            (unsafe { Flag_To_Redraw(true) });
                            (*this).Changed = 1;
                        }
                        (unsafe {
                            cnc_sprintf(
                                (*HealthBuf_35_get_mut())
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
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            }))
                            .cast_const()),
                        )
                    }) {
                        if ((unsafe { GadgetClass::Get_Direction(&raw mut (*((*this).FacingDial as *mut GadgetClass))) })
                            != (unsafe {
                                FacingClass::Get(
                                    &raw const (*((*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*CurrentObject_25_get_mut()),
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
                                            &raw mut (*CurrentObject_25_get_mut()),
                                            0,
                                        )
                                    }))
                                        as *mut TechnoClass))
                                        .PrimaryFacing,
                                    (unsafe {
                                        GadgetClass::Get_Direction(&raw mut (*((*this).FacingDial as *mut GadgetClass)))
                                    }),
                                )
                            });
                            if ((unsafe {
                                ObjectClass::What_Am_I(
                                    &raw const (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*CurrentObject_25_get_mut()),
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
                                                &raw mut (*CurrentObject_25_get_mut()),
                                                0,
                                            )
                                        }))
                                            as *mut UnitClass))
                                            .SecondaryFacing,
                                        (unsafe {
                                            GadgetClass::Get_Direction(&raw mut (*((*this).FacingDial as *mut GadgetClass)),
                                            )
                                        }),
                                    )
                                });
                            }
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*HiddenPage_29_get_mut()),
                                )
                            });
                            (unsafe { Flag_To_Redraw(true) });
                            (*this).Changed = 1;
                        }
                    }
                    (*input) = 0;
                    break 'switch;
                }
                __v if __v == ((anon_17_POPUP_BASEPERCENT as i32) | (32768)) => {
                    if ((unsafe { GadgetClass::Get_Value(&raw mut (*((*this).BaseGauge as *mut GadgetClass))) })
                        != ((*this).BasePercent))
                    {
                        (*this).BasePercent =
                            (unsafe { GadgetClass::Get_Value(&raw mut (*((*this).BaseGauge as *mut GadgetClass))) });
                        (unsafe {
                            let _percent: i32 = (*this).BasePercent;
                            MapEditClass::Build_Base_To(this, _percent)
                        });
                        (unsafe {
                            GraphicBufferClass::Clear(
                                &raw mut (*HiddenPage_29_get_mut()),
                            )
                        });
                        (unsafe { Flag_To_Redraw(true) });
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
        (unsafe { MouseClass::AI(this as *mut MouseClass, input, x, y) });
    }
pub unsafe fn Draw_It(this: *mut Self, mut forced: bool) {
        let mut label: *const c_char = std::ptr::null();
        let mut buf: [c_char; 40] = [(0 as c_char); 40];
        let mut tptr: *const c_char = std::ptr::null();
        (unsafe { MouseClass::Draw_It(this as *mut MouseClass, forced) });
        if !(*Debug_Map_40_get_mut()) {
            return;
        }
        (unsafe {
            GraphicViewPortClass::Fill_Rect(
                &raw mut (*(*LogicPage_30_get_mut())),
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
                (*CC_GREEN_26_get_mut()),
                0,
                (((4) | (8)) | (16)),
                (*this).TotalValue,
            )
        });
        if !(!(*Buttons_34_get_mut()).is_null()) {
            return;
        }
        if forced {
            if ((unsafe {
                SelectedObjectsType::Count(
                    &raw const (*CurrentObject_25_get_mut()),
                )
            }) != 0)
            {
                label = (unsafe {
                    Text_String(
                        (unsafe {
                            ObjectClass::Full_Name(
                                &raw const (*(*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*CurrentObject_25_get_mut()),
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
                            CrtArg::Str((tptr)),
                            (unsafe {
                                ObjectClass::As_Target(
                                    &raw mut (*(*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*CurrentObject_25_get_mut()),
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
                        (*CC_TAN_27_get_mut()),
                        0,
                        ((((1) | (16)) | (4)) | (8)),
                    )
                });
            }
        }
    }
pub unsafe fn Mouse_Moved(this: *mut Self) -> bool {
        let mut objtype: *const ObjectTypeClass = std::ptr::null();
        let mut retcode: bool = false;
        if ((*old_mx_131_get_mut())
            == (unsafe { Get_Mouse_X() }))
            && ((*old_my_132_get_mut())
                == (unsafe { Get_Mouse_Y() }))
        {
            return (false);
        }
        if !((*this).PendingObject).is_null() {
            objtype = (*this).PendingObject;
        } else {
            if !((*this).GrabbedObject).is_null() {
                objtype = (unsafe { ObjectClass::Class_Of(&raw mut (*(*this).GrabbedObject)) }) as *const ObjectTypeClass;
            } else {
                (*old_mx_131_get_mut()) =
                    (unsafe { Get_Mouse_X() });
                (*old_my_132_get_mut()) =
                    (unsafe { Get_Mouse_Y() });
                (*old_zonecell_133_get_mut()) =
                    (*this).ZoneCell;
                return (false);
            }
        }
        if ((unsafe { ObjectTypeClass::What_Am_I(&raw const (*objtype) as *const ObjectTypeClass) })
            == (anon_20_RTTI_INFANTRYTYPE as i32))
        {
            retcode = true;
        } else {
            if ((*old_zonecell_133_get_mut())
                != ((*this).ZoneCell))
            {
                retcode = true;
            } else {
                retcode = false;
            }
        }
        (*old_mx_131_get_mut()) =
            (unsafe { Get_Mouse_X() });
        (*old_my_132_get_mut()) =
            (unsafe { Get_Mouse_Y() });
        (*old_zonecell_133_get_mut()) = (*this).ZoneCell;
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
        (unsafe { Override_Mouse_Shape(0) });
        process = true;
        'loop_: while process {
            (unsafe { Call_Back() });
            (unsafe { Hide_Mouse() });
            selection = (unsafe {
                Do_Menu(
                    (&mut _menus[(0) as usize] as *mut *const c_char),
                    true,
                )
            });
            (unsafe { Show_Mouse() });
            if (((*UnknownKey_39_get_mut()) == (27))
                || ((*UnknownKey_39_get_mut()) == (513)))
                || ((*UnknownKey_39_get_mut()) == (514))
            {
                break;
            }
            'switch: {
                match { selection } {
                    __v if __v == 0 => {
                        if ((*this).Changed != 0) {
                            rc = (unsafe {
                                CCMessageBoxClass::Process(
                                    &raw mut (*(unsafe { CCMessageBox() })),
                                    c"Save Changes?".as_ptr(),
                                    200,
                                    201,
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*HiddenPage_29_get_mut()),
                                )
                            });
                            (unsafe { Flag_To_Redraw(true) });
                            (unsafe { MouseClass::Render(this as *mut MouseClass) });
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
                                    &raw mut (*(unsafe { CCMessageBox() })),
                                    c"Save Changes?".as_ptr(),
                                    200,
                                    201,
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*HiddenPage_29_get_mut()),
                                )
                            });
                            (unsafe { Flag_To_Redraw(true) });
                            (unsafe { MouseClass::Render(this as *mut MouseClass) });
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
                                (*MapCellX_45_get_mut()),
                                (*MapCellY_46_get_mut()),
                                (*MapCellWidth_47_get_mut()),
                                (*MapCellHeight_48_get_mut()),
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
                                    &raw mut (*(unsafe { CCMessageBox() })),
                                    c"Save Changes?".as_ptr(),
                                    200,
                                    201,
                                )
                            });
                            (unsafe {
                                GraphicBufferClass::Clear(
                                    &raw mut (*HiddenPage_29_get_mut()),
                                )
                            });
                            (unsafe { Flag_To_Redraw(true) });
                            (unsafe { MouseClass::Render(this as *mut MouseClass) });
                            if ((rc) == (0)) {
                                if ((unsafe { MapEditClass::Save_Scenario(this) }) != (0)) {
                                    break 'switch;
                                } else {
                                    (*this).Changed = 0;
                                }
                            }
                        }
                        (*this).Changed = 0;
                        (*Debug_Map_40_get_mut()) = false;
                        (unsafe {
                            Start_Scenario(
                                ((*ScenarioName_44_get_mut())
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
                &raw mut (*HiddenPage_29_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
    }
pub unsafe fn AI_Menu(this: *mut Self) {
        let mut selection: i32 = 0_i32;
        let mut process: bool = false;
        let mut _menus: [*const c_char; 7] = [std::ptr::null(); 7];
        _menus[(0) as usize] = c"Pre-Build a Base".as_ptr();
        _menus[(1) as usize] = c"Import Triggers".as_ptr();
        _menus[(2) as usize] = c"Edit Triggers".as_ptr();
        _menus[(3) as usize] = c"Import Teams".as_ptr();
        _menus[(4) as usize] = c"Edit Teams".as_ptr();
        _menus[(5) as usize] = std::ptr::null();
        (unsafe { Override_Mouse_Shape(0) });
        process = true;
        'loop_: while process {
            (unsafe { Call_Back() });
            (unsafe { Hide_Mouse() });
            selection = (unsafe {
                Do_Menu(
                    (&mut _menus[(0) as usize] as *mut *const c_char),
                    true,
                )
            });
            (unsafe { Show_Mouse() });
            if (((*UnknownKey_39_get_mut()) == (27))
                || ((*UnknownKey_39_get_mut()) == (513)))
                || ((*UnknownKey_39_get_mut()) == (514))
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
pub unsafe fn Verify_House(
        this: *mut Self,
        mut house: i32,
        mut objtype: *const ObjectTypeClass,
    ) -> bool {
        return ((((unsafe { ObjectTypeClass::Get_Ownable(&raw const (*objtype)) }) as i32)
            & ((1) << (house)))
            != (0));
    }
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
pub unsafe fn Fatal(this: *mut Self, mut txt: i32) {
        (unsafe { Prog_End() });
        (unsafe { cnc_printf(c"%s\n".as_ptr(), (txt)) });
        if !(*RunningAsDLL_43_get_mut()) {
            cpp2rust_exit(1);
        }
    }
pub unsafe fn Scroll_Map(
        this: *mut Self,
        mut facing: i32,
        distance: *mut i32,
        mut really: bool,
    ) -> bool {
        if (*Debug_Map_40_get_mut()) {
            if really {
                (unsafe { Flag_To_Redraw(true) });
            }
        }
        return (unsafe { MouseClass::Scroll_Map(this as *mut MouseClass, facing, distance, really) });
    }
pub unsafe fn Detach(this: *mut Self, mut object: *mut ObjectClass) {
        if (((*this).GrabbedObject) == (object)) {
            (*this).GrabbedObject = std::ptr::null_mut();
        }
    }
pub unsafe fn Select_Object(this: *mut Self) -> i32 {
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut cell: i32 = 0_i32;
        let mut rc: i32 = 0;
        x = (*(*_Kbd_31_get_mut())).MouseQX;
        y = (*(*_Kbd_31_get_mut())).MouseQY;
        cell = (unsafe { Click_Cell_Calc(x, y) });
        x = (((x) - ((*this).TacPixelX)) % (24));
        y = (((y) - ((*this).TacPixelY)) % (24));
        object = (unsafe { Cell_Object(cell, x, y) });
        if !(!(object).is_null()) {
            if ((unsafe {
                SelectedObjectsType::Count(
                    &raw const (*CurrentObject_25_get_mut()),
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
                    &raw const (*CurrentObject_25_get_mut()),
                )
            }) != 0))
                || (((unsafe {
                    SelectedObjectsType::Count(
                        &raw const (*CurrentObject_25_get_mut()),
                    )
                }) != 0)
                    && ((object)
                        != (*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*CurrentObject_25_get_mut()),
                                0,
                            )
                        }))))
            {
                (unsafe { MouseClass::Unselect_All(this as *mut MouseClass) });
                (unsafe { ObjectClass::Select(&raw mut (*object)) });
                (unsafe { Set_Default_Mouse(0) });
                (unsafe { Override_Mouse_Shape(0) });
                (unsafe { MapEditClass::Popup_Controls(this) });
            }
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_29_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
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
                &raw mut (*Map_33_get_mut()),
                (*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_25_get_mut()),
                        0,
                    )
                })),
            )
        });
        if !(obj).is_null() {
            (unsafe { MouseClass::Unselect_All(this as *mut MouseClass) });
            (unsafe { ObjectClass::Select(&raw mut (*obj)) });
        }
        (unsafe { Set_Default_Mouse(0) });
        (unsafe { Override_Mouse_Shape(0) });
        (unsafe { MapEditClass::Popup_Controls(this) });
        smap_w = (unsafe { Lepton_To_Cell((*this).TacLeptonWidth) });
        smap_h = (unsafe { Lepton_To_Cell((*this).TacLeptonHeight) });
        obj_cell = (unsafe {
            Coord_Cell(
                (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_25_get_mut()),
                        0,
                    )
                })))
                .Coord,
            )
        });
        cell_x = (unsafe { Cell_X(obj_cell) });
        cell_y = (unsafe { Cell_Y(obj_cell) });
        tcell_x = (unsafe { Coord_XCell((*this).TacticalCoord) });
        tcell_y = (unsafe { Coord_YCell((*this).TacticalCoord) });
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
        (*ScenarioInit_37_get_mut()).postfix_inc();
        (unsafe {
            MouseClass::Set_Tactical_Position(this as *mut MouseClass,
                (unsafe {
                    let _x: i16 = (unsafe { Cell_To_Lepton(tcell_x) });
                    let _y: i16 = (unsafe { Cell_To_Lepton(tcell_y) });
                    XY_Coord(_x, _y)
                }),
            )
        });
        (*ScenarioInit_37_get_mut()).postfix_dec();
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_29_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
    }
pub unsafe fn Popup_Controls(this: *mut Self) {
        let mut objtype: *const TechnoTypeClass = std::ptr::null();
        let mut owner: i32 = 0_i32;
        let mut mission_index: i32 = 0_i32;
        let mut strength: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        (unsafe { Remove_A_Button(&mut (*((*this).GDIButton as *mut GadgetClass))) });
        (unsafe { Remove_A_Button(&mut (*((*this).NODButton as *mut GadgetClass))) });
        (unsafe { Remove_A_Button(&mut (*((*this).NeutralButton as *mut GadgetClass))) });
        (unsafe { Remove_A_Button(&mut (*((*this).Multi1Button as *mut GadgetClass))) });
        (unsafe { Remove_A_Button(&mut (*((*this).Multi2Button as *mut GadgetClass))) });
        (unsafe { Remove_A_Button(&mut (*((*this).Multi3Button as *mut GadgetClass))) });
        (unsafe { Remove_A_Button(&mut (*((*this).Multi4Button as *mut GadgetClass))) });
        (unsafe { Remove_A_Button(&mut (*((*this).MissionList as *mut GadgetClass))) });
        (unsafe { Remove_A_Button(&mut (*((*this).HealthGauge as *mut GadgetClass))) });
        (unsafe { Remove_A_Button(&mut (*((*this).HealthText as *mut GadgetClass))) });
        (unsafe { Remove_A_Button(&mut (*((*this).FacingDial as *mut GadgetClass))) });
        (unsafe { Remove_A_Button(&mut (*((*this).BaseGauge as *mut GadgetClass))) });
        (unsafe { Remove_A_Button(&mut (*((*this).BaseLabel as *mut GadgetClass))) });
        (unsafe { Remove_A_Button(&mut (*((*this).MapArea as *mut GadgetClass))) });
        if !((unsafe {
            SelectedObjectsType::Count(
                &raw const (*CurrentObject_25_get_mut()),
            )
        }) != 0)
        {
            (unsafe { Add_A_Button(&mut (*((*this).BaseGauge as *mut GadgetClass))) });
            (unsafe { Add_A_Button(&mut (*((*this).BaseLabel as *mut GadgetClass))) });
            (unsafe { Add_A_Button(&mut (*((*this).MapArea as *mut GadgetClass))) });
            return;
        }
        if !(unsafe {
            ObjectClass::Is_Techno(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_25_get_mut()),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) {
            (unsafe { Add_A_Button(&mut (*((*this).BaseGauge as *mut GadgetClass))) });
            (unsafe { Add_A_Button(&mut (*((*this).BaseLabel as *mut GadgetClass))) });
            (unsafe { Add_A_Button(&mut (*((*this).MapArea as *mut GadgetClass))) });
            return;
        }
        objtype = ((unsafe {
            ObjectClass::Class_Of(
                &raw mut (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_25_get_mut()),
                        0,
                    )
                }))),
            )
        }) as *const TechnoTypeClass);
        owner = (unsafe {
            ObjectClass::Owner(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_25_get_mut()),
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
                                &raw mut (*CurrentObject_25_get_mut()),
                                0,
                            )
                        }))
                        .cast_const()),
                    )
                }) == ((*MapEditMissions_36_get_mut())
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
                        &raw mut (*CurrentObject_25_get_mut()),
                        0,
                    )
                }))
                .cast_const()),
            )
        });
        if (((*ScenPlayer_19_get_mut()) as i32)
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
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            }))),
                        )
                    }) as *const ObjectTypeClass,
                )
            }) {
                (unsafe { Add_A_Button(&mut (*((*this).NeutralButton as *mut GadgetClass))) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    (anon_18_HOUSE_MULTI1 as i32),
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            }))),
                        )
                    }) as *const ObjectTypeClass,
                )
            }) {
                (unsafe { Add_A_Button(&mut (*((*this).Multi1Button as *mut GadgetClass))) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    (anon_18_HOUSE_MULTI2 as i32),
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            }))),
                        )
                    }) as *const ObjectTypeClass,
                )
            }) {
                (unsafe { Add_A_Button(&mut (*((*this).Multi2Button as *mut GadgetClass))) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    (anon_18_HOUSE_MULTI3 as i32),
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            }))),
                        )
                    }) as *const ObjectTypeClass,
                )
            }) {
                (unsafe { Add_A_Button(&mut (*((*this).Multi3Button as *mut GadgetClass))) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    (anon_18_HOUSE_MULTI4 as i32),
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            }))),
                        )
                    }) as *const ObjectTypeClass,
                )
            }) {
                (unsafe { Add_A_Button(&mut (*((*this).Multi4Button as *mut GadgetClass))) });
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
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            }))),
                        )
                    }) as *const ObjectTypeClass,
                )
            }) {
                (unsafe { Add_A_Button(&mut (*((*this).NeutralButton as *mut GadgetClass))) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    (anon_18_HOUSE_BAD as i32),
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            }))),
                        )
                    }) as *const ObjectTypeClass,
                )
            }) {
                (unsafe { Add_A_Button(&mut (*((*this).NODButton as *mut GadgetClass))) });
            }
            if (unsafe {
                MapEditClass::Verify_House(
                    this,
                    (anon_18_HOUSE_GOOD as i32),
                    (unsafe {
                        ObjectClass::Class_Of(
                            &raw mut (*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            }))),
                        )
                    }) as *const ObjectTypeClass,
                )
            }) {
                (unsafe { Add_A_Button(&mut (*((*this).GDIButton as *mut GadgetClass))) });
            }
        }
        if !(*Buttons_34_get_mut()).is_null() {
            (unsafe {
                MapEditClass::Set_House_Buttons(
                    this,
                    owner,
                    (*Buttons_34_get_mut()),
                    (anon_17_POPUP_GDI as i32),
                )
            });
        }
        'switch: {
            match { (unsafe { ObjectTypeClass::What_Am_I(&raw const (*objtype) as *const ObjectTypeClass) }) } {
                __v if __v == (anon_20_RTTI_UNITTYPE as i32)
                    || __v == (anon_20_RTTI_INFANTRYTYPE as i32)
                    || __v == (anon_20_RTTI_AIRCRAFTTYPE as i32) =>
                {
                    (unsafe {
                        GadgetClass::Set_Selected_Index(&raw mut (*((*this).MissionList as *mut GadgetClass)),
                            mission_index,
                        )
                    });
                    (unsafe { GadgetClass::Set_Value(&raw mut (*((*this).HealthGauge as *mut GadgetClass)), strength) });
                    (unsafe {
                        cnc_sprintf(
                            (*HealthBuf_35_get_mut())
                                .as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([((*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            })))
                            .Strength)
                                .into()]),
                        )
                    });
                    (unsafe {
                        GadgetClass::Set_Direction(&raw mut (*((*this).FacingDial as *mut GadgetClass)),
                            (unsafe {
                                FacingClass::to_i32(
                                    &raw const (*((*(unsafe {
                                        SelectedObjectsType::operator_index(
                                            &raw mut (*CurrentObject_25_get_mut()),
                                            0,
                                        )
                                    }))
                                        as *mut TechnoClass))
                                        .PrimaryFacing,
                                )
                            }),
                        )
                    });
                    (unsafe { Add_A_Button(&mut (*((*this).MissionList as *mut GadgetClass))) });
                    (unsafe { Add_A_Button(&mut (*((*this).HealthGauge as *mut GadgetClass))) });
                    (unsafe { Add_A_Button(&mut (*((*this).HealthText as *mut GadgetClass))) });
                    (unsafe { Add_A_Button(&mut (*((*this).FacingDial as *mut GadgetClass))) });
                    break 'switch;
                }
                __v if __v == (anon_20_RTTI_BUILDINGTYPE as i32) => {
                    (unsafe { GadgetClass::Set_Value(&raw mut (*((*this).HealthGauge as *mut GadgetClass)), strength) });
                    (unsafe {
                        cnc_sprintf(
                            (*HealthBuf_35_get_mut())
                                .as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([((*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_25_get_mut()),
                                    0,
                                )
                            })))
                            .Strength)
                                .into()]),
                        )
                    });
                    (unsafe { Add_A_Button(&mut (*((*this).HealthGauge as *mut GadgetClass))) });
                    (unsafe { Add_A_Button(&mut (*((*this).HealthText as *mut GadgetClass))) });
                    if (*objtype).IsTurretEquipped {
                        (unsafe {
                            GadgetClass::Set_Direction(&raw mut (*((*this).FacingDial as *mut GadgetClass)),
                                (unsafe {
                                    FacingClass::to_i32(
                                        &raw const (*((*(unsafe {
                                            SelectedObjectsType::operator_index(
                                                &raw mut (*CurrentObject_25_get_mut()),
                                                0,
                                            )
                                        }))
                                            as *mut TechnoClass))
                                            .PrimaryFacing,
                                    )
                                }),
                            )
                        });
                        (unsafe { Add_A_Button(&mut (*((*this).FacingDial as *mut GadgetClass))) });
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        (unsafe { Add_A_Button(&mut (*((*this).BaseGauge as *mut GadgetClass))) });
        (unsafe { Add_A_Button(&mut (*((*this).BaseLabel as *mut GadgetClass))) });
        (unsafe { Add_A_Button(&mut (*((*this).MapArea as *mut GadgetClass))) });
    }
pub unsafe fn Grab_Object(this: *mut Self) {
        let mut cell: i32 = 0_i32;
        if ((unsafe {
            SelectedObjectsType::Count(
                &raw const (*CurrentObject_25_get_mut()),
            )
        }) != 0)
        {
            (*this).GrabbedObject = (*(unsafe {
                SelectedObjectsType::operator_index(
                    &raw mut (*CurrentObject_25_get_mut()),
                    0,
                )
            }));
            cell = (unsafe { Coord_Cell((*(*this).GrabbedObject).Coord) });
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
                Is_Spot_Free(
                    (unsafe {
                        Pixel_To_Coord(
                            (unsafe { Get_Mouse_X() }),
                            (unsafe { Get_Mouse_Y() }),
                        )
                    }),
                )
            }) {
                new_coord = (unsafe {
                    Closest_Free_Spot(
                        (unsafe {
                            Pixel_To_Coord(
                                (unsafe { Get_Mouse_X() }),
                                (unsafe { Get_Mouse_Y() }),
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
            new_coord = (unsafe { Cell_Coord((((*this).ZoneCell) + ((*this).GrabOffset))) });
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
                    (unsafe { Coord_Cell(new_coord) }),
                )
            }) != (0))
            {
                new_coord = Default::default();
            }
        }
        if ((new_coord) != 0) {
            if ((unsafe {
                ObjectClass::What_Am_I(&raw const (*((*this).GrabbedObject).cast_const()))
            }) == (anon_20_RTTI_BUILDING as i32))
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
        (unsafe { Set_Default_Mouse(0) });
        (unsafe { Override_Mouse_Shape(0) });
        (unsafe { Flag_To_Redraw(true) });
        return (retval);
    }
pub unsafe fn Change_House(this: *mut Self, mut newhouse: i32) -> bool {
        let mut tp: *mut TechnoClass = std::ptr::null_mut();
        if !((unsafe {
            SelectedObjectsType::Count(
                &raw const (*CurrentObject_25_get_mut()),
            )
        }) != 0)
        {
            return (false);
        }
        if !(unsafe {
            ObjectClass::Is_Techno(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_25_get_mut()),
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
                        &raw mut (*CurrentObject_25_get_mut()),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) == (anon_20_RTTI_BUILDING as i32))
            && (unsafe {
                BaseClass::Is_Node(
                    &raw mut (*Base_24_get_mut()),
                    ((*(unsafe {
                        SelectedObjectsType::operator_index(
                            &raw mut (*CurrentObject_25_get_mut()),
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
                                &raw mut (*CurrentObject_25_get_mut()),
                                0,
                            )
                        }))),
                    )
                }) as *const ObjectTypeClass,
            )
        }) {
            return (false);
        }
        tp = ((*(unsafe {
            SelectedObjectsType::operator_index(
                &raw mut (*CurrentObject_25_get_mut()),
                0,
            )
        })) as *mut TechnoClass);
        (*tp).House = (unsafe { HouseClass::As_Pointer(newhouse) });
        return (true);
    }
}

pub unsafe fn CNC_MAPEDIT_TD_Record_Get() -> *mut MapeditTdStubRecord {
    return (&raw mut (*record_28_get_mut())
        as *mut MapeditTdStubRecord);
}
pub unsafe fn CNC_MAPEDIT_TD_Record_Reset() {
    {
        let mut byte_0 = ((&raw mut (*record_28_get_mut())
            as *mut MapeditTdStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapeditTdStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_28_get_mut())
            as *mut MapeditTdStubRecord) as *mut c_void)
    };
    {
        let mut byte_0 = ((*TypeTable_49_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TechnoTypeClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TypeTable_49_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*PooledObjects_50_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[UnitClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*PooledObjects_50_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*HouseTable_51_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTable_51_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*TriggerTable_52_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TriggerClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TriggerTable_52_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*CellTable_23_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[CellClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*CellTable_23_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*CellTriggers_22_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut TriggerClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*CellTriggers_22_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 =
            ((&raw mut (*KeyboardInstance_53_get_mut())
                as *mut KeyboardClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*KeyboardInstance_53_get_mut())
            as *mut KeyboardClass) as *mut c_void)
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
    {
        let mut byte_0 = ((&raw mut (*CurrentObject_25_get_mut())
            as *mut SelectedObjectsType) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SelectedObjectsType>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*CurrentObject_25_get_mut())
            as *mut SelectedObjectsType) as *mut c_void)
    };
    {
        let mut byte_0 = ((*ScenarioName_44_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[c_char; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*ScenarioName_44_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*TypeTable_49_get_mut())[(i) as usize].Idx =
                    i;
                (*TypeTable_49_get_mut())[(i) as usize]
                    .OwnableMask = 3;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*PooledObjects_50_get_mut())[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*HouseTable_51_get_mut())[(i) as usize].Idx =
                    i;
                (*HouseTable_51_get_mut())[(i) as usize]
                    .FlagHome = -1_i32;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*TriggerTable_52_get_mut())[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*CellTable_23_get_mut())[(i) as usize]
                    .Trigger = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    (*PlayerPtr_21_get_mut()) = std::ptr::null_mut();
    (*Buttons_34_get_mut()) = std::ptr::null_mut();
    (*ScenPlayer_19_get_mut()) =
        ScenarioPlayerType_SCEN_PLAYER_GDI;
    (*ScenarioInit_37_get_mut()) = 0;
    (*Frame_38_get_mut()) = 0;
    (*UnknownKey_39_get_mut()) = 0;
    (*Debug_Map_40_get_mut()) = false;
    (*Debug_Flag_41_get_mut()) = false;
    (*Debug_Passable_42_get_mut()) = false;
    (*RunningAsDLL_43_get_mut()) = false;
    (*MapCellX_45_get_mut()) = 0;
    (*MapCellY_46_get_mut()) = 0;
    (*MapCellWidth_47_get_mut()) = 32;
    (*MapCellHeight_48_get_mut()) = 32;
    (*record_28_get_mut()).HouseCount = 16;
    (*record_28_get_mut()).SpotFreeResult = 1;
    (*record_28_get_mut()).ClickCellResult = -1_i32;
    (*record_28_get_mut()).CellObjectResult = -1_i32;
    (*record_28_get_mut()).ListIndexOverride = -1_i32;
    (*record_28_get_mut()).TickValue = 0_i64;
}
pub unsafe fn CNC_MAPEDIT_TD_Object_Set(mut idx: i32, mut field: i32, mut value: i64) {
    let mut o: *mut UnitClass =
        (&mut (*PooledObjects_50_get_mut())[(idx) as usize]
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
                (*o).TypePtr = (&mut (*TypeTable_49_get_mut())
                    [(value) as usize] as *mut TechnoTypeClass);
                break 'switch;
            }
            __v if __v == 9 => {
                (*o).Trigger = if ((value) < (0_i64)) {
                    std::ptr::null_mut()
                } else {
                    (&mut (*TriggerTable_52_get_mut())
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
                    (&mut (*HouseTable_51_get_mut())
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
pub unsafe fn CNC_MAPEDIT_TD_Object_Name_Set(mut idx: i32, mut name: *const c_char) {}
pub unsafe fn CNC_MAPEDIT_TD_Type_Set(mut idx: i32, mut field: i32, mut value: i64) {
    let mut t: *mut TechnoTypeClass =
        (&mut (*TypeTable_49_get_mut())[(idx) as usize]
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
pub unsafe fn CNC_MAPEDIT_TD_TypeName_Set(mut idx: i32, mut name: *const c_char) {
    if ((!(name).is_null()) && ((idx) >= (0))) && ((idx) < (64)) {
        (unsafe {
            cnc_sprintf((*TypeTable_49_get_mut())[(idx) as usize]
                    .IniName
                    .as_mut_ptr() as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((name))]))
        });
    }
}
pub unsafe fn CNC_MAPEDIT_TD_Cell_Set(mut cell: i32, mut field: i32, mut value: i64) {
    let mut c: *mut CellClass = (&mut (*CellTable_23_get_mut())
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
                    (&mut (*TriggerTable_52_get_mut())
                        [(value) as usize] as *mut TriggerClass)
                };
                break 'switch;
            }
            __v if __v == 8 => {
                (*c).Occupier = if ((value) < (0_i64)) {
                    std::ptr::null_mut()
                } else {
                    (&raw mut (*PooledObjects_50_get_mut())[(value) as usize] as *mut ObjectClass)
                };
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDIT_TD_CellTrigger_Set(mut cell: i32, mut tidx: i32) {
    (*CellTriggers_22_get_mut())[(cell) as usize] =
        if ((tidx) < (0)) {
            std::ptr::null_mut()
        } else {
            (&mut (*TriggerTable_52_get_mut())[(tidx) as usize]
                as *mut TriggerClass)
        };
}
pub unsafe fn CNC_MAPEDIT_TD_Trigger_Set(mut idx: i32, mut attaches: i32) {
    (*TriggerTable_52_get_mut())[(idx) as usize].Idx = idx;
}
pub unsafe fn CNC_MAPEDIT_TD_House_Set(mut idx: i32, mut field: i32, mut value: i64) {
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*HouseTable_51_get_mut())[(idx) as usize]
                    .FlagHome = (value as i32);
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDIT_TD_HouseCount_Set(mut value: i32) {
    (*record_28_get_mut()).HouseCount = value;
}
pub unsafe fn CNC_MAPEDIT_TD_BaseNode_Set(mut pos: i32, mut pooled_idx: i32, mut coord: i64) {
    if ((pos) < (0)) || ((pos) >= (4)) {
        return;
    }
    (*Base_24_get_mut())
        .Nodes
        .Items[(pos) as usize]
        .Building = if ((pooled_idx) < (0)) {
        std::ptr::null_mut()
    } else {
        (&raw mut (*PooledObjects_50_get_mut())[(pooled_idx) as usize] as *mut BuildingClass)
    };
    (*Base_24_get_mut())
        .Nodes
        .Items[(pos) as usize]
        .Coord = (coord as i32);
    if (((pos) + (1))
        > ((*Base_24_get_mut())
            .Nodes
            .Count_))
    {
        (*Base_24_get_mut())
            .Nodes
            .Count_ = ((pos) + (1));
    }
}
pub unsafe fn CNC_MAPEDIT_TD_Mouse_Set(mut x: i32, mut y: i32) {
    (*KeyboardInstance_53_get_mut()).MouseQX = x;
    (*KeyboardInstance_53_get_mut()).MouseQY = y;
}
pub unsafe fn CNC_MAPEDIT_TD_Tick_Set(mut value: i64) {
    (*record_28_get_mut()).TickValue = value;
}
pub unsafe fn CNC_MAPEDIT_TD_Frame_Set(mut value: i32) {
    (*Frame_38_get_mut()) = value;
}
pub unsafe fn CNC_MAPEDIT_TD_UnknownKey_Set(mut value: i32) {
    (*UnknownKey_39_get_mut()) = value;
}
pub unsafe fn CNC_MAPEDIT_TD_Debug_Set(mut which: i32, mut value: i32) {
    if ((which) == (0)) {
        (*Debug_Map_40_get_mut()) = ((value) != (0));
    } else if ((which) == (1)) {
        (*Debug_Flag_41_get_mut()) = ((value) != (0));
    } else if ((which) == (2)) {
        (*Debug_Passable_42_get_mut()) = ((value) != (0));
    }
}
pub unsafe fn CNC_MAPEDIT_TD_ScenPlayer_Set(mut value: i32) {
    (*ScenPlayer_19_get_mut()) =
        ((value) as ScenarioPlayerType);
}
pub unsafe fn CNC_MAPEDIT_TD_ScenarioInit_Set(mut value: i32) {
    (*ScenarioInit_37_get_mut()) = value;
}
pub unsafe fn CNC_MAPEDIT_TD_DoMenu_Set(mut pos: i32, mut result: i32) {
    if ((pos) >= (0)) && ((pos) < (16)) {
        (*record_28_get_mut()).DoMenuSeq[(pos) as usize] =
            result;
        if (((pos) + (1))
            > ((*record_28_get_mut()).DoMenuSeqLen))
        {
            (*record_28_get_mut()).DoMenuSeqLen =
                ((pos) + (1));
        }
    }
}
pub unsafe fn CNC_MAPEDIT_TD_MessageBox_Set(mut result: i32) {
    (*record_28_get_mut()).MessageBoxResult = result;
}
pub unsafe fn CNC_MAPEDIT_TD_WWGetProfile_Set(mut result: i32) {
    (*record_28_get_mut()).WWGetProfileResult = result;
}
pub unsafe fn CNC_MAPEDIT_TD_KeyboardDown_Set(mut result: i32) {
    (*record_28_get_mut()).KeyboardDownResult = result;
}
pub unsafe fn CNC_MAPEDIT_TD_ClickCell_Set(mut value: i32) {
    (*record_28_get_mut()).ClickCellResult = value;
}
pub unsafe fn CNC_MAPEDIT_TD_CellObject_Set(mut value: i32) {
    (*record_28_get_mut()).CellObjectResult = value;
}
pub unsafe fn CNC_MAPEDIT_TD_PixelCoord_Set(mut value: i64) {
    (*record_28_get_mut()).PixelCoordResult = value;
}
pub unsafe fn CNC_MAPEDIT_TD_SpotFree_Set(mut result: i32) {
    (*record_28_get_mut()).SpotFreeResult = result;
}
pub unsafe fn CNC_MAPEDIT_TD_ClosestSpot_Set(mut value: i64) {
    (*record_28_get_mut()).ClosestResult = value;
}
pub unsafe fn CNC_MAPEDIT_TD_CanEnter_Set(mut result: i32) {
    (*record_28_get_mut()).CanEnterResult = result;
}
pub unsafe fn CNC_MAPEDIT_TD_ListIndex_Set(mut value: i32) {
    (*record_28_get_mut()).ListIndexOverride = value;
}
pub unsafe fn CNC_MAPEDIT_TD_MapCell_Set(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*MapCellX_45_get_mut()) = x;
    (*MapCellY_46_get_mut()) = y;
    (*MapCellWidth_47_get_mut()) = w;
    (*MapCellHeight_48_get_mut()) = h;
}
pub unsafe fn CNC_MAPEDIT_TD_ScenarioName_Set(mut name: *const c_char) {
    (unsafe {
        cnc_sprintf((*ScenarioName_44_get_mut()).as_mut_ptr()
                as *mut c_char, c"%s".as_ptr(), Box::new([CrtArg::Str((if !(name).is_null() {
                name
            } else {
                c"".as_ptr()
            }))]))
    });
}
pub unsafe fn CNC_MAPEDIT_TD_Result_Set(mut which: i32, mut result: i32) {
    'switch: {
        match { which } {
            __v if __v == 0 => {
                (*record_28_get_mut()).PlacementDialogResult =
                    result;
                break 'switch;
            }
            __v if __v == 1 => {
                (*record_28_get_mut()).PlaceObjectResult =
                    result;
                break 'switch;
            }
            __v if __v == 2 => {
                (*record_28_get_mut()).NewScenarioResult =
                    result;
                break 'switch;
            }
            __v if __v == 3 => {
                (*record_28_get_mut()).LoadScenarioResult =
                    result;
                break 'switch;
            }
            __v if __v == 4 => {
                (*record_28_get_mut()).SaveScenarioResult =
                    result;
                break 'switch;
            }
            __v if __v == 5 => {
                (*record_28_get_mut()).SizeMapResult = result;
                break 'switch;
            }
            __v if __v == 6 => {
                (*record_28_get_mut()).ScenarioDialogResult =
                    result;
                break 'switch;
            }
            __v if __v == 7 => {
                (*record_28_get_mut()).SelectTriggerResult =
                    result;
                break 'switch;
            }
            __v if __v == 8 => {
                (*record_28_get_mut()).EditTriggerResult =
                    result;
                break 'switch;
            }
            __v if __v == 9 => {
                (*record_28_get_mut()).ImportTriggersResult =
                    result;
                break 'switch;
            }
            __v if __v == 10 => {
                (*record_28_get_mut()).ImportTeamsResult =
                    result;
                break 'switch;
            }
            __v if __v == 11 => {
                (*record_28_get_mut()).SelectTeamResult =
                    result;
                break 'switch;
            }
            __v if __v == 12 => {
                (*record_28_get_mut()).EditTeamResult = result;
                break 'switch;
            }
            __v if __v == 13 => {
                (*record_28_get_mut()).TeamMembersResult =
                    result;
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDIT_TD_CurrentObject_Set(mut idx: i32, mut count: i32) {
    (*CurrentObject_25_get_mut()).Count_ = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*CurrentObject_25_get_mut()).Items
                    [(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
    if ((count) > (0)) && ((idx) >= (0)) {
        (*CurrentObject_25_get_mut()).Items[(0) as usize] = (&raw mut (*PooledObjects_50_get_mut())[(idx) as usize] as *mut ObjectClass);
        (*CurrentObject_25_get_mut()).Count_ = count;
    }
}
pub unsafe fn CNC_MAPEDIT_TD_Pooled_Ptr(mut idx: i32) -> *mut ObjectClass {
    return (&raw mut (*PooledObjects_50_get_mut())[(idx) as usize] as *mut ObjectClass);
}
pub unsafe fn CNC_MAPEDIT_TD_Type_Ptr(mut idx: i32) -> *mut ObjectTypeClass {
    return (&raw mut (*TypeTable_49_get_mut())[(idx) as usize] as *mut ObjectTypeClass);
}
pub unsafe fn CNC_MAPEDIT_TD_House_Ptr(mut idx: i32) -> *mut HouseClass {
    return (&raw mut (*HouseTable_51_get_mut())[(idx) as usize] as *mut HouseClass);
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
struct MapEditMissions_36_SyncCell<T>(T);
impl<T> std::ops::Deref for MapEditMissions_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapEditMissions_36_SyncCell<T> {}
unsafe impl<T> Send for MapEditMissions_36_SyncCell<T> {}

unsafe fn __static_init_MapEditMissions_36() -> MapEditMissions_36_SyncCell<[MissionType; 8]> {
    MapEditMissions_36_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static MapEditMissions_36: std::sync::OnceLock<MapEditMissions_36_SyncCell<[MissionType; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapEditMissions_36_get() -> &'static [MissionType; 8] {
    &MapEditMissions_36.get_or_init(|| unsafe { __static_init_MapEditMissions_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapEditMissions_36_get_mut() -> &'static mut [MissionType; 8] {
    let cell = MapEditMissions_36.get_or_init(|| unsafe { __static_init_MapEditMissions_36() });
    &mut (*(cell as *const MapEditMissions_36_SyncCell<[MissionType; 8]> as *mut MapEditMissions_36_SyncCell<[MissionType; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HealthBuf_35_SyncCell<T>(T);
impl<T> std::ops::Deref for HealthBuf_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HealthBuf_35_SyncCell<T> {}
unsafe impl<T> Send for HealthBuf_35_SyncCell<T> {}

unsafe fn __static_init_HealthBuf_35() -> HealthBuf_35_SyncCell<[c_char; 20]> {
    HealthBuf_35_SyncCell(unsafe {  [(0 as c_char); 20]
    })
}

/// The static, initialised exactly once.
pub static HealthBuf_35: std::sync::OnceLock<HealthBuf_35_SyncCell<[c_char; 20]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HealthBuf_35_get() -> &'static [c_char; 20] {
    &HealthBuf_35.get_or_init(|| unsafe { __static_init_HealthBuf_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HealthBuf_35_get_mut() -> &'static mut [c_char; 20] {
    let cell = HealthBuf_35.get_or_init(|| unsafe { __static_init_HealthBuf_35() });
    &mut (*(cell as *const HealthBuf_35_SyncCell<[c_char; 20]> as *mut HealthBuf_35_SyncCell<[c_char; 20]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct old_mx_131_SyncCell<T>(T);
impl<T> std::ops::Deref for old_mx_131_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for old_mx_131_SyncCell<T> {}
unsafe impl<T> Send for old_mx_131_SyncCell<T> {}

unsafe fn __static_init_old_mx_131() -> old_mx_131_SyncCell<i32> {
    old_mx_131_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static old_mx_131: std::sync::OnceLock<old_mx_131_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn old_mx_131_get() -> &'static i32 {
    &old_mx_131.get_or_init(|| unsafe { __static_init_old_mx_131() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn old_mx_131_get_mut() -> &'static mut i32 {
    let cell = old_mx_131.get_or_init(|| unsafe { __static_init_old_mx_131() });
    &mut (*(cell as *const old_mx_131_SyncCell<i32> as *mut old_mx_131_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct old_my_132_SyncCell<T>(T);
impl<T> std::ops::Deref for old_my_132_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for old_my_132_SyncCell<T> {}
unsafe impl<T> Send for old_my_132_SyncCell<T> {}

unsafe fn __static_init_old_my_132() -> old_my_132_SyncCell<i32> {
    old_my_132_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static old_my_132: std::sync::OnceLock<old_my_132_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn old_my_132_get() -> &'static i32 {
    &old_my_132.get_or_init(|| unsafe { __static_init_old_my_132() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn old_my_132_get_mut() -> &'static mut i32 {
    let cell = old_my_132.get_or_init(|| unsafe { __static_init_old_my_132() });
    &mut (*(cell as *const old_my_132_SyncCell<i32> as *mut old_my_132_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct old_zonecell_133_SyncCell<T>(T);
impl<T> std::ops::Deref for old_zonecell_133_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for old_zonecell_133_SyncCell<T> {}
unsafe impl<T> Send for old_zonecell_133_SyncCell<T> {}

unsafe fn __static_init_old_zonecell_133() -> old_zonecell_133_SyncCell<i32> {
    old_zonecell_133_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static old_zonecell_133: std::sync::OnceLock<old_zonecell_133_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn old_zonecell_133_get() -> &'static i32 {
    &old_zonecell_133.get_or_init(|| unsafe { __static_init_old_zonecell_133() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn old_zonecell_133_get_mut() -> &'static mut i32 {
    let cell = old_zonecell_133.get_or_init(|| unsafe { __static_init_old_zonecell_133() });
    &mut (*(cell as *const old_zonecell_133_SyncCell<i32> as *mut old_zonecell_133_SyncCell<i32>)).0
}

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
    *TypeTable_49_get();
    *PooledObjects_50_get();
    *HouseTable_51_get();
    *TriggerTable_52_get();
    *KeyboardInstance_53_get();
    *LogicPageInstance_54_get();
    *messageBox_55_get();
    *GreenInstance_56_get();
    *TanInstance_57_get();
    *SeenBuffStorage_58_get();
    *TextStringBuf_59_get();
    *PlayerPtr_21_get();
    *Base_24_get();
    *CurrentObject_25_get();
    *Map_33_get();
    *CellTable_23_get();
    *CellTriggers_22_get();
    *HiddenPage_29_get();
    *LogicPage_30_get();
    *_Kbd_31_get();
    *CC_GREEN_26_get();
    *CC_TAN_27_get();
    *TickCount_32_get();
    *Buttons_34_get();
    *ScenPlayer_19_get();
    *ScenarioInit_37_get();
    *Frame_38_get();
    *UnknownKey_39_get();
    *Debug_Map_40_get();
    *Debug_Flag_41_get();
    *Debug_Passable_42_get();
    *RunningAsDLL_43_get();
    *ScenarioName_44_get();
    *MapCellX_45_get();
    *MapCellY_46_get();
    *MapCellWidth_47_get();
    *MapCellHeight_48_get();
    *MapEditMissions_36_get();
    *HealthBuf_35_get();
}

pub unsafe fn cpp2rust_exit(code: i32) {
    std::process::exit(code);
}
