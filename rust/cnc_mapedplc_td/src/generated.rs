use std::ffi::{c_char, c_void};
pub unsafe fn XY_Coord_0(mut x: i16, mut y: i16) -> i64 {
    return (((((y as u16) as i64) << (16)) | ((x as u16) as i64)) as i64);
}
pub unsafe fn Coord_X_1(mut coord: i64) -> i16 {
    return ((((coord) & (65535_i64)) as i16) as i16);
}
pub unsafe fn Coord_Y_2(mut coord: i64) -> i16 {
    return (((((coord) >> (16)) & (65535_i64)) as i16) as i16);
}
pub unsafe fn XY_Cell_3(mut x: i32, mut y: i32) -> i32 {
    return ((((x) & (255)) | (((y) & (255)) << (8))) as i32);
}
pub unsafe fn Cell_X_4(mut cell: i32) -> i32 {
    return ((cell) & (255));
}
pub unsafe fn Cell_Y_5(mut cell: i32) -> i32 {
    return (((cell) >> (8)) & (255));
}
pub unsafe fn Cell_To_Lepton_6(mut cell_distance: i32) -> i16 {
    return ((((cell_distance) & (255)) << (8)) as i16);
}
pub unsafe fn Lepton_To_Cell_7(mut lepton_distance: i16) -> i32 {
    let mut cell: i32 = (((lepton_distance as i32) >> (8)) & (255));
    if (((lepton_distance as i32) & (255)) >= ((256) / (2))) {
        cell.postfix_inc();
    }
    return cell;
}
pub unsafe fn Coord_XCell_8(mut coord: i64) -> i32 {
    return (((((unsafe { Coord_X_1(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_YCell_9(mut coord: i64) -> i32 {
    return (((((unsafe { Coord_Y_2(coord) }) as i32) >> (8)) as u8) as i32);
}
pub unsafe fn Coord_Cell_10(mut coord: i64) -> i32 {
    return (unsafe {
        let _x: i32 = (unsafe { Coord_XCell_8(coord) });
        let _y: i32 = (unsafe { Coord_YCell_9(coord) });
        XY_Cell_3(_x, _y)
    });
}
pub unsafe fn Cell_Coord_11(mut cell: i32) -> i64 {
    return (unsafe {
        let _x: i16 = ((((unsafe { Cell_X_4(cell) }) << (8)) + ((256) / (2))) as i16);
        let _y: i16 = ((((unsafe { Cell_Y_5(cell) }) << (8)) + ((256) / (2))) as i16);
        XY_Coord_0(_x, _y)
    });
}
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
pub unsafe fn operator_inc_12(mut h: *mut HousesType) -> *mut HousesType {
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
pub unsafe fn operator_post_inc_13(mut h: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut o: HousesType = (*h);
    (unsafe {
        let _h: *mut HousesType = h;
        operator_inc_12(_h)
    });
    return (o);
}
pub type ScenarioPlayerType = c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type TextPrintType = u16;
pub const TextPrintType_TPF_CENTER_T: TextPrintType = 32768;
pub const TextPrintType_TPF_EFNT: TextPrintType = 9;
pub const TextPrintType_TPF_NOSHADOW: TextPrintType = 16;
pub const TextPrintType_TPF_6PT_GRAD: TextPrintType = 6;
pub const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;
pub const TextPrintType_TPF_MEDIUM_COLOR: TextPrintType = 4096;
pub const TextPrintType_TPF_BRIGHT_COLOR: TextPrintType = 8192;
pub unsafe fn operator_bitor_15(mut a: TextPrintType, mut b: TextPrintType) -> TextPrintType {
    return ((((a as u16) as i32) | ((b as u16) as i32)) as TextPrintType);
}
pub type anon_16 = i32;
pub const anon_16_RTTI_NONE_STUB: anon_16 = -1;
pub const anon_16_RTTI_TEMPLATETYPE: anon_16 = 11;
pub const anon_16_RTTI_OVERLAYTYPE: anon_16 = 21;
pub const anon_16_RTTI_SMUDGETYPE: anon_16 = 31;
pub const anon_16_RTTI_TERRAINTYPE: anon_16 = 41;
pub const anon_16_RTTI_UNITTYPE: anon_16 = 51;
pub const anon_16_RTTI_INFANTRYTYPE: anon_16 = 61;
pub const anon_16_RTTI_VESSELTYPE: anon_16 = 71;
pub const anon_16_RTTI_BUILDINGTYPE: anon_16 = 81;
pub const anon_16_RTTI_AIRCRAFTTYPE: anon_16 = 91;
pub const anon_16_RTTI_BUILDING: anon_16 = 50;
pub const anon_16_RTTI_INFANTRY: anon_16 = 20;
pub type AttachType = u32;
pub const AttachType_ATTACH_NONE: AttachType = 0;
pub const AttachType_ATTACH_OBJECT: AttachType = 1;
pub const AttachType_ATTACH_CELL: AttachType = 2;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Idx: i32,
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
}
impl ObjectTypeClass {
pub unsafe fn What_Am_I(this: *const Self) -> i32 {
        return ((*this).RTTI_);
    }
pub unsafe fn Occupy_List(this: *const Self) -> *const i16 {
        (*record_25_get_mut())
            .OccupyListCalls
            .postfix_inc();
        return ((*this).Occupy).as_ptr();
    }
pub unsafe fn Full_Name(this: *const Self) -> *const c_char {
        (*record_25_get_mut())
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
        (*record_25_get_mut())
            .DisplayCalls
            .postfix_inc();
        (*record_25_get_mut()).LastDisplayX = x;
        (*record_25_get_mut()).LastDisplayY = y;
        (*record_25_get_mut()).LastDisplayWindow = window;
        (*record_25_get_mut()).LastDisplayHouse =
            (house as i32);
    }
pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        (*record_25_get_mut())
            .CreateOneOfCalls
            .postfix_inc();
        (*record_25_get_mut()).LastCreateHouse =
            if !(house).is_null() {
                (*house).Idx
            } else {
                -1_i32
            };
        if ((*this).CreateFail != 0) {
            return std::ptr::null_mut();
        }
        let mut obj: *mut TechnoClass = {
            let mut __p: *mut TechnoClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        let mut t: i32 = (((*this).TemplateIdx) & (7));
        (*obj).Idx =
            (*PooledObjects_40_get_mut())[(t) as usize].Idx;
        (*obj).TemplateIdx = (*this).TemplateIdx;
        (*obj).IsTechnoFlag = (*PooledObjects_40_get_mut())
            [(t) as usize]
            .IsTechnoFlag;
        (*obj).Coord =
            (*PooledObjects_40_get_mut())[(t) as usize].Coord;
        (*obj).OwnerHouse = (*PooledObjects_40_get_mut())
            [(t) as usize]
            .OwnerHouse;
        (*obj).UnlimboResult = (*PooledObjects_40_get_mut())
            [(t) as usize]
            .UnlimboResult;
        return (obj as *mut ObjectClass);
    }
pub unsafe fn Prep_For_Add_Category(mut category: i32) {
        (*record_25_get_mut()).PrepForAddCalls
            [(category) as usize]
            .postfix_inc();
        let mut count: i32 = (*record_25_get_mut()).TypeCounts
            [(category) as usize];
        if !(*ActiveEditor_37_get_mut()).is_null() {
            (*(*ActiveEditor_37_get_mut())).NumType
                [(category) as usize] = count;
            {
                let mut k: i32 = 0;
                'loop_: while ((k) < (count)) {
                    'for_body: {
                        let mut idx: i32 =
                            (*(*ActiveEditor_37_get_mut()))
                                .ObjCount;
                        if ((idx) >= (0)) && ((idx) < (64)) {
                            (*(*ActiveEditor_37_get_mut()))
                                .Objects[(idx) as usize] = (&raw const (*ObjectTable_38_get_mut())[(*ObjectCursor_46_get_mut()) as usize] as *const ObjectTypeClass);
                            (*(*ActiveEditor_37_get_mut()))
                                .ObjCount
                                .postfix_inc();
                        }
                        (*ObjectCursor_46_get_mut())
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
}
impl VesselTypeClass {
    pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(6) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass {
    pub RTTI_: i32,
    pub Occupy: [i16; 16],
    pub FullNameBuf: [c_char; 32],
    pub Type: i32,
    pub Width: i32,
    pub IsTiberium: bool,
    pub CreateFail: i32,
    pub TemplateIdx: i32,
}
impl BuildingTypeClass {
pub unsafe fn Prep_For_Add() {
        (unsafe { ObjectTypeClass::Prep_For_Add_Category(7) });
    }
pub unsafe fn As_Reference(mut type_: i32) -> *mut BuildingTypeClass {
        let mut idx: i32 = ((type_) & (7));
        return &mut ((*BldgRefTable_39_get_mut())
            [(idx) as usize]);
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
    pub Event: i32,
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
#[derive(Clone)]
pub struct ObjectClass {
    pub Idx: i32,
    pub TemplateIdx: i32,
    pub IsTechnoFlag: bool,
    pub Coord: i64,
    pub OwnerHouse: HousesType,
    pub Trigger: *mut TriggerClass,
    pub UnlimboResult: i32,
}
impl Drop for ObjectClass {
    fn drop(&mut self) {
        unsafe {
            (*record_25_get_mut()).ObjectDeleteCalls += 1;
            (*record_25_get_mut()).LastDeletedTemplate = self.TemplateIdx;
        }
    }
}
impl Drop for TechnoClass {
    fn drop(&mut self) {
        unsafe {
            (*record_25_get_mut()).ObjectDeleteCalls += 1;
            (*record_25_get_mut()).LastDeletedTemplate = self.TemplateIdx;
        }
    }
}
impl Drop for BuildingClass {
    fn drop(&mut self) {
        unsafe {
            (*record_25_get_mut()).ObjectDeleteCalls += 1;
            (*record_25_get_mut()).LastDeletedTemplate = self.TemplateIdx;
        }
    }
}
impl Drop for InfantryClass {
    fn drop(&mut self) {
        unsafe {
            (*record_25_get_mut()).ObjectDeleteCalls += 1;
            (*record_25_get_mut()).LastDeletedTemplate = self.TemplateIdx;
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
pub unsafe fn Mark(this: *mut Self, mut mark: i32) -> i32 {
        (*record_25_get_mut())
            .MarkCalls
            .postfix_inc();
        (*record_25_get_mut()).LastMark = mark;
        (*record_25_get_mut()).LastMarkIdx = (*this).Idx;
        return (0);
    }
pub unsafe fn Can_Enter_Cell(this: *mut Self, mut cell: i32) -> i32 {
        (*record_25_get_mut())
            .CanEnterCalls
            .postfix_inc();
        (*record_25_get_mut()).LastCanEnterCell = cell;
        return ((*record_25_get_mut()).CanEnterResult);
    }
pub unsafe fn Unlimbo(this: *mut Self, mut coord: i64) -> bool {
        (*record_25_get_mut())
            .UnlimboCalls
            .postfix_inc();
        (*record_25_get_mut()).LastUnlimboCoord =
            (coord as i32);
        (*record_25_get_mut()).UnlimboScenarioInit =
            (*ScenarioInit_32_get_mut());
        return (((*this).UnlimboResult) != (0));
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TechnoClass {
    pub Idx: i32,
    pub TemplateIdx: i32,
    pub IsTechnoFlag: bool,
    pub Coord: i64,
    pub OwnerHouse: HousesType,
    pub Trigger: *mut TriggerClass,
    pub UnlimboResult: i32,
    pub House: *mut HouseClass,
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
#[derive(Clone, Default)]
pub struct BuildingClass {
    pub Idx: i32,
    pub TemplateIdx: i32,
    pub IsTechnoFlag: bool,
    pub Coord: i64,
    pub OwnerHouse: HousesType,
    pub Trigger: *mut TriggerClass,
    pub UnlimboResult: i32,
    pub House: *mut HouseClass,
}
#[repr(C)]
#[derive(Clone, Default)]
pub struct InfantryClass {
    pub Idx: i32,
    pub TemplateIdx: i32,
    pub IsTechnoFlag: bool,
    pub Coord: i64,
    pub OwnerHouse: HousesType,
    pub Trigger: *mut TriggerClass,
    pub UnlimboResult: i32,
    pub House: *mut HouseClass,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub TType: i32,
    pub TIcon: u8,
    pub Overlay: u8,
    pub OverlayData: i32,
    pub Smudge: u8,
    pub Trigger: *mut TriggerClass,
    pub Occupier: *mut ObjectClass,
    pub IsTrigger: i32,
}
impl CellClass {
pub unsafe fn Spot_Index(mut coord: i64) -> i32 {
        return (0);
    }
pub unsafe fn Cell_Occupier(this: *mut Self) -> *mut ObjectClass {
        (*record_25_get_mut())
            .CellOccupierCalls
            .postfix_inc();
        return ((*this).Occupier);
    }
pub unsafe fn Recalc_Attributes(this: *mut Self) {
        (*record_25_get_mut())
            .RecalcCalls
            .postfix_inc();
    }
pub unsafe fn Wall_Update(this: *mut Self) {
        (*record_25_get_mut())
            .WallUpdateCalls
            .postfix_inc();
    }
pub unsafe fn Concrete_Calc(this: *mut Self) {
        (*record_25_get_mut())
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
    pub Coord: i64,
}
impl BaseNodeClass {
    pub unsafe fn construct_1(this: *mut Self, mut type_: i32, mut coord: i64) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Coord).write(coord);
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
pub unsafe fn operator_index_5(this: *mut Self, mut index: i32) -> *mut BaseNodeClass {
        return &mut ((*this).Items[(index) as usize]);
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
        (*record_25_get_mut())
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
        (*record_25_get_mut())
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
        (*record_25_get_mut())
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
        (*record_25_get_mut())
            .ListAddItemCalls
            .postfix_inc();
    }
pub unsafe fn Current_Index(this: *mut Self) -> i32 {
        return ((*record_25_get_mut()).ListCurrentIndex);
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
#[derive(Copy, Clone)]
pub struct AllSurfacesType {
    pub SurfacesRestored: bool,
}
impl Default for AllSurfacesType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AllSurfacesType = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCMessageBox {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WWMessageBox {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MouseClass {
    pub TacticalCoord: i64,
    pub ZoneCell: i32,
    pub ZoneOffset: i16,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub TacLeptonWidth: i16,
    pub TacLeptonHeight: i16,
    pub PendingObjectPtr: *mut ObjectClass,
    pub PendingObject: *const ObjectTypeClass,
    pub PendingHouse: HousesType,
    pub TotalValue: i64,
}
impl MouseClass {
pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut ((*CellTable_20_get_mut())
            [((cell) & (255)) as usize]);
    }
pub unsafe fn Render(this: *mut Self) {
        (*record_25_get_mut())
            .RenderCalls
            .postfix_inc();
    }
pub unsafe fn Set_Cursor_Pos(this: *mut Self) {
        (*record_25_get_mut())
            .SetCursorPosCalls
            .postfix_inc();
    }
pub unsafe fn Set_Cursor_Shape(this: *mut Self, mut shape: *const i16) {
        (*record_25_get_mut())
            .SetCursorShapeCalls
            .postfix_inc();
        (*record_25_get_mut()).LastCursorShapeNull =
            if !(shape).is_null() { 0 } else { 1 };
        (*record_25_get_mut()).LastCursorShapeFirst =
            if !(shape).is_null() {
                ((*shape.offset((0) as isize)) as i32)
            } else {
                -99_i32
            };
    }
pub unsafe fn Overpass(this: *mut Self) -> i64 {
        (*record_25_get_mut())
            .OverpassCalls
            .postfix_inc();
        return (((*record_25_get_mut()).OverpassValue)
            as i64);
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
        return &mut ((*CellTable_20_get_mut())
            [((cell) & (255)) as usize]);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapEditClass {
    pub TacticalCoord: i64,
    pub ZoneCell: i32,
    pub ZoneOffset: i16,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub TacLeptonWidth: i16,
    pub TacLeptonHeight: i16,
    pub PendingObjectPtr: *mut ObjectClass,
    pub PendingObject: *const ObjectTypeClass,
    pub PendingHouse: HousesType,
    pub TotalValue: i64,
    pub Objects: [*const ObjectTypeClass; 64],
    pub ObjCount: i32,
    pub LastChoice: i32,
    pub LastHouse: HousesType,
    pub NumType: [i32; 9],
    pub TypeOffset: [i32; 9],
    pub CurTrigger: *mut TriggerClass,
    pub BaseBuilding: u32,
    pub BasePercent: i32,
    pub HouseList: *mut ListClass,
}
impl Default for MapEditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapEditClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapedplcTdStubRecord {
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
    pub LastDrawBoxStyle: i32,
    pub LastWindow: i32,
}
impl Default for MapedplcTdStubRecord {
    fn default() -> Self {
        unsafe {
            MapedplcTdStubRecord {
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
                LastDrawBoxStyle: 0_i32,
                LastWindow: 0_i32,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_25_SyncCell<T>(T);
impl<T> std::ops::Deref for record_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_25_SyncCell<T> {}
unsafe impl<T> Send for record_25_SyncCell<T> {}

unsafe fn __static_init_record_25() -> record_25_SyncCell<MapedplcTdStubRecord> {
    record_25_SyncCell(unsafe {  <MapedplcTdStubRecord>::default() 
    })
}

/// The static, initialised exactly once.
pub static record_25: std::sync::OnceLock<record_25_SyncCell<MapedplcTdStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_25_get() -> &'static MapedplcTdStubRecord {
    &record_25.get_or_init(|| unsafe { __static_init_record_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_25_get_mut() -> &'static mut MapedplcTdStubRecord {
    let cell = record_25.get_or_init(|| unsafe { __static_init_record_25() });
    &mut (*(cell as *const record_25_SyncCell<MapedplcTdStubRecord> as *mut record_25_SyncCell<MapedplcTdStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ObjectTable_38_SyncCell<T>(T);
impl<T> std::ops::Deref for ObjectTable_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ObjectTable_38_SyncCell<T> {}
unsafe impl<T> Send for ObjectTable_38_SyncCell<T> {}

unsafe fn __static_init_ObjectTable_38() -> ObjectTable_38_SyncCell<[TemplateTypeClass; 64]> {
    ObjectTable_38_SyncCell(unsafe {  [<TemplateTypeClass>::default(); 64] 
    })
}

/// The static, initialised exactly once.
pub static ObjectTable_38: std::sync::OnceLock<ObjectTable_38_SyncCell<[TemplateTypeClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ObjectTable_38_get() -> &'static [TemplateTypeClass; 64] {
    &ObjectTable_38.get_or_init(|| unsafe { __static_init_ObjectTable_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ObjectTable_38_get_mut() -> &'static mut [TemplateTypeClass; 64] {
    let cell = ObjectTable_38.get_or_init(|| unsafe { __static_init_ObjectTable_38() });
    &mut (*(cell as *const ObjectTable_38_SyncCell<[TemplateTypeClass; 64]> as *mut ObjectTable_38_SyncCell<[TemplateTypeClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BldgRefTable_39_SyncCell<T>(T);
impl<T> std::ops::Deref for BldgRefTable_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BldgRefTable_39_SyncCell<T> {}
unsafe impl<T> Send for BldgRefTable_39_SyncCell<T> {}

unsafe fn __static_init_BldgRefTable_39() -> BldgRefTable_39_SyncCell<[BuildingTypeClass; 8]> {
    BldgRefTable_39_SyncCell(unsafe {  [<BuildingTypeClass>::default(); 8] 
    })
}

/// The static, initialised exactly once.
pub static BldgRefTable_39: std::sync::OnceLock<BldgRefTable_39_SyncCell<[BuildingTypeClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BldgRefTable_39_get() -> &'static [BuildingTypeClass; 8] {
    &BldgRefTable_39.get_or_init(|| unsafe { __static_init_BldgRefTable_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BldgRefTable_39_get_mut() -> &'static mut [BuildingTypeClass; 8] {
    let cell = BldgRefTable_39.get_or_init(|| unsafe { __static_init_BldgRefTable_39() });
    &mut (*(cell as *const BldgRefTable_39_SyncCell<[BuildingTypeClass; 8]> as *mut BldgRefTable_39_SyncCell<[BuildingTypeClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PooledObjects_40_SyncCell<T>(T);
impl<T> std::ops::Deref for PooledObjects_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PooledObjects_40_SyncCell<T> {}
unsafe impl<T> Send for PooledObjects_40_SyncCell<T> {}

unsafe fn __static_init_PooledObjects_40() -> PooledObjects_40_SyncCell<[ObjectClass; 8]> {
    PooledObjects_40_SyncCell(unsafe { 
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: ObjectClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static PooledObjects_40: std::sync::OnceLock<PooledObjects_40_SyncCell<[ObjectClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PooledObjects_40_get() -> &'static [ObjectClass; 8] {
    &PooledObjects_40.get_or_init(|| unsafe { __static_init_PooledObjects_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PooledObjects_40_get_mut() -> &'static mut [ObjectClass; 8] {
    let cell = PooledObjects_40.get_or_init(|| unsafe { __static_init_PooledObjects_40() });
    &mut (*(cell as *const PooledObjects_40_SyncCell<[ObjectClass; 8]> as *mut PooledObjects_40_SyncCell<[ObjectClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTable_41_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTable_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTable_41_SyncCell<T> {}
unsafe impl<T> Send for HouseTable_41_SyncCell<T> {}

unsafe fn __static_init_HouseTable_41() -> HouseTable_41_SyncCell<[HouseClass; 32]> {
    HouseTable_41_SyncCell(unsafe { 
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTable_41: std::sync::OnceLock<HouseTable_41_SyncCell<[HouseClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_41_get() -> &'static [HouseClass; 32] {
    &HouseTable_41.get_or_init(|| unsafe { __static_init_HouseTable_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_41_get_mut() -> &'static mut [HouseClass; 32] {
    let cell = HouseTable_41.get_or_init(|| unsafe { __static_init_HouseTable_41() });
    &mut (*(cell as *const HouseTable_41_SyncCell<[HouseClass; 32]> as *mut HouseTable_41_SyncCell<[HouseClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyboardInstance_42_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyboardInstance_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyboardInstance_42_SyncCell<T> {}
unsafe impl<T> Send for KeyboardInstance_42_SyncCell<T> {}

unsafe fn __static_init_KeyboardInstance_42() -> KeyboardInstance_42_SyncCell<KeyboardClass> {
    KeyboardInstance_42_SyncCell(unsafe { 
        {
            let mut __v: KeyboardClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static KeyboardInstance_42: std::sync::OnceLock<KeyboardInstance_42_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_42_get() -> &'static KeyboardClass {
    &KeyboardInstance_42.get_or_init(|| unsafe { __static_init_KeyboardInstance_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_42_get_mut() -> &'static mut KeyboardClass {
    let cell = KeyboardInstance_42.get_or_init(|| unsafe { __static_init_KeyboardInstance_42() });
    &mut (*(cell as *const KeyboardInstance_42_SyncCell<KeyboardClass> as *mut KeyboardInstance_42_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenInstance_43_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenInstance_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenInstance_43_SyncCell<T> {}
unsafe impl<T> Send for SeenInstance_43_SyncCell<T> {}

unsafe fn __static_init_SeenInstance_43() -> SeenInstance_43_SyncCell<GraphicBufferClass> {
    SeenInstance_43_SyncCell(unsafe {  <GraphicBufferClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static SeenInstance_43: std::sync::OnceLock<SeenInstance_43_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenInstance_43_get() -> &'static GraphicBufferClass {
    &SeenInstance_43.get_or_init(|| unsafe { __static_init_SeenInstance_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenInstance_43_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenInstance_43.get_or_init(|| unsafe { __static_init_SeenInstance_43() });
    &mut (*(cell as *const SeenInstance_43_SyncCell<GraphicBufferClass> as *mut SeenInstance_43_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPageInstance_44_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPageInstance_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPageInstance_44_SyncCell<T> {}
unsafe impl<T> Send for LogicPageInstance_44_SyncCell<T> {}

unsafe fn __static_init_LogicPageInstance_44() -> LogicPageInstance_44_SyncCell<GraphicPageClass> {
    LogicPageInstance_44_SyncCell(unsafe {  <GraphicPageClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static LogicPageInstance_44: std::sync::OnceLock<LogicPageInstance_44_SyncCell<GraphicPageClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_44_get() -> &'static GraphicPageClass {
    &LogicPageInstance_44.get_or_init(|| unsafe { __static_init_LogicPageInstance_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_44_get_mut() -> &'static mut GraphicPageClass {
    let cell = LogicPageInstance_44.get_or_init(|| unsafe { __static_init_LogicPageInstance_44() });
    &mut (*(cell as *const LogicPageInstance_44_SyncCell<GraphicPageClass> as *mut LogicPageInstance_44_SyncCell<GraphicPageClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SchemeInstance_45_SyncCell<T>(T);
impl<T> std::ops::Deref for SchemeInstance_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SchemeInstance_45_SyncCell<T> {}
unsafe impl<T> Send for SchemeInstance_45_SyncCell<T> {}

unsafe fn __static_init_SchemeInstance_45() -> SchemeInstance_45_SyncCell<RemapControlType> {
    SchemeInstance_45_SyncCell(unsafe { 
        {
            let mut __v: RemapControlType = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SchemeInstance_45: std::sync::OnceLock<SchemeInstance_45_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SchemeInstance_45_get() -> &'static RemapControlType {
    &SchemeInstance_45.get_or_init(|| unsafe { __static_init_SchemeInstance_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SchemeInstance_45_get_mut() -> &'static mut RemapControlType {
    let cell = SchemeInstance_45.get_or_init(|| unsafe { __static_init_SchemeInstance_45() });
    &mut (*(cell as *const SchemeInstance_45_SyncCell<RemapControlType> as *mut SchemeInstance_45_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ObjectCursor_46_SyncCell<T>(T);
impl<T> std::ops::Deref for ObjectCursor_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ObjectCursor_46_SyncCell<T> {}
unsafe impl<T> Send for ObjectCursor_46_SyncCell<T> {}

unsafe fn __static_init_ObjectCursor_46() -> ObjectCursor_46_SyncCell<i32> {
    ObjectCursor_46_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ObjectCursor_46: std::sync::OnceLock<ObjectCursor_46_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ObjectCursor_46_get() -> &'static i32 {
    &ObjectCursor_46.get_or_init(|| unsafe { __static_init_ObjectCursor_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ObjectCursor_46_get_mut() -> &'static mut i32 {
    let cell = ObjectCursor_46.get_or_init(|| unsafe { __static_init_ObjectCursor_46() });
    &mut (*(cell as *const ObjectCursor_46_SyncCell<i32> as *mut ObjectCursor_46_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BaseBuiltTable_47_SyncCell<T>(T);
impl<T> std::ops::Deref for BaseBuiltTable_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BaseBuiltTable_47_SyncCell<T> {}
unsafe impl<T> Send for BaseBuiltTable_47_SyncCell<T> {}

unsafe fn __static_init_BaseBuiltTable_47() -> BaseBuiltTable_47_SyncCell<[i32; 16]> {
    BaseBuiltTable_47_SyncCell(unsafe {  [0_i32; 16] 
    })
}

/// The static, initialised exactly once.
pub static BaseBuiltTable_47: std::sync::OnceLock<BaseBuiltTable_47_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BaseBuiltTable_47_get() -> &'static [i32; 16] {
    &BaseBuiltTable_47.get_or_init(|| unsafe { __static_init_BaseBuiltTable_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BaseBuiltTable_47_get_mut() -> &'static mut [i32; 16] {
    let cell = BaseBuiltTable_47.get_or_init(|| unsafe { __static_init_BaseBuiltTable_47() });
    &mut (*(cell as *const BaseBuiltTable_47_SyncCell<[i32; 16]> as *mut BaseBuiltTable_47_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_17_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_17_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_17_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_17() -> PlayerPtr_17_SyncCell<*mut HouseClass> {
    PlayerPtr_17_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_17: std::sync::OnceLock<PlayerPtr_17_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_17_get() -> &'static *mut HouseClass {
    &PlayerPtr_17.get_or_init(|| unsafe { __static_init_PlayerPtr_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_17_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_17.get_or_init(|| unsafe { __static_init_PlayerPtr_17() });
    &mut (*(cell as *const PlayerPtr_17_SyncCell<*mut HouseClass> as *mut PlayerPtr_17_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTypeTable_18_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTypeTable_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTypeTable_18_SyncCell<T> {}
unsafe impl<T> Send for HouseTypeTable_18_SyncCell<T> {}

unsafe fn __static_init_HouseTypeTable_18() -> HouseTypeTable_18_SyncCell<[HouseTypeClass; 32]> {
    HouseTypeTable_18_SyncCell(unsafe { 
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: HouseTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static HouseTypeTable_18: std::sync::OnceLock<HouseTypeTable_18_SyncCell<[HouseTypeClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTypeTable_18_get() -> &'static [HouseTypeClass; 32] {
    &HouseTypeTable_18.get_or_init(|| unsafe { __static_init_HouseTypeTable_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTypeTable_18_get_mut() -> &'static mut [HouseTypeClass; 32] {
    let cell = HouseTypeTable_18.get_or_init(|| unsafe { __static_init_HouseTypeTable_18() });
    &mut (*(cell as *const HouseTypeTable_18_SyncCell<[HouseTypeClass; 32]> as *mut HouseTypeTable_18_SyncCell<[HouseTypeClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TriggerTable_19_SyncCell<T>(T);
impl<T> std::ops::Deref for TriggerTable_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TriggerTable_19_SyncCell<T> {}
unsafe impl<T> Send for TriggerTable_19_SyncCell<T> {}

unsafe fn __static_init_TriggerTable_19() -> TriggerTable_19_SyncCell<[TriggerClass; 8]> {
    TriggerTable_19_SyncCell(unsafe { 
        std::array::from_fn::<_, 8, _>(|_| {
            let mut __v: TriggerClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TriggerTable_19: std::sync::OnceLock<TriggerTable_19_SyncCell<[TriggerClass; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TriggerTable_19_get() -> &'static [TriggerClass; 8] {
    &TriggerTable_19.get_or_init(|| unsafe { __static_init_TriggerTable_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TriggerTable_19_get_mut() -> &'static mut [TriggerClass; 8] {
    let cell = TriggerTable_19.get_or_init(|| unsafe { __static_init_TriggerTable_19() });
    &mut (*(cell as *const TriggerTable_19_SyncCell<[TriggerClass; 8]> as *mut TriggerTable_19_SyncCell<[TriggerClass; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CellTable_20_SyncCell<T>(T);
impl<T> std::ops::Deref for CellTable_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CellTable_20_SyncCell<T> {}
unsafe impl<T> Send for CellTable_20_SyncCell<T> {}

unsafe fn __static_init_CellTable_20() -> CellTable_20_SyncCell<[CellClass; 256]> {
    CellTable_20_SyncCell(unsafe { 
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: CellClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static CellTable_20: std::sync::OnceLock<CellTable_20_SyncCell<[CellClass; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CellTable_20_get() -> &'static [CellClass; 256] {
    &CellTable_20.get_or_init(|| unsafe { __static_init_CellTable_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CellTable_20_get_mut() -> &'static mut [CellClass; 256] {
    let cell = CellTable_20.get_or_init(|| unsafe { __static_init_CellTable_20() });
    &mut (*(cell as *const CellTable_20_SyncCell<[CellClass; 256]> as *mut CellTable_20_SyncCell<[CellClass; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Base_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Base_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Base_22_SyncCell<T> {}
unsafe impl<T> Send for Base_22_SyncCell<T> {}

unsafe fn __static_init_Base_22() -> Base_22_SyncCell<BaseClass> {
    Base_22_SyncCell(unsafe { 
    {
        let mut __v: BaseClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Base_22: std::sync::OnceLock<Base_22_SyncCell<BaseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Base_22_get() -> &'static BaseClass {
    &Base_22.get_or_init(|| unsafe { __static_init_Base_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Base_22_get_mut() -> &'static mut BaseClass {
    let cell = Base_22.get_or_init(|| unsafe { __static_init_Base_22() });
    &mut (*(cell as *const Base_22_SyncCell<BaseClass> as *mut Base_22_SyncCell<BaseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scen_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Scen_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scen_23_SyncCell<T> {}
unsafe impl<T> Send for Scen_23_SyncCell<T> {}

unsafe fn __static_init_Scen_23() -> Scen_23_SyncCell<ScenarioClass> {
    Scen_23_SyncCell(unsafe { 
    {
        let mut __v: ScenarioClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Scen_23: std::sync::OnceLock<Scen_23_SyncCell<ScenarioClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scen_23_get() -> &'static ScenarioClass {
    &Scen_23.get_or_init(|| unsafe { __static_init_Scen_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scen_23_get_mut() -> &'static mut ScenarioClass {
    let cell = Scen_23.get_or_init(|| unsafe { __static_init_Scen_23() });
    &mut (*(cell as *const Scen_23_SyncCell<ScenarioClass> as *mut Scen_23_SyncCell<ScenarioClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GadgetTable_24_SyncCell<T>(T);
impl<T> std::ops::Deref for GadgetTable_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GadgetTable_24_SyncCell<T> {}
unsafe impl<T> Send for GadgetTable_24_SyncCell<T> {}

unsafe fn __static_init_GadgetTable_24() -> GadgetTable_24_SyncCell<[GadgetClass; 32]> {
    GadgetTable_24_SyncCell(unsafe { 
        std::array::from_fn::<_, 32, _>(|_| {
            let mut __v: GadgetClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static GadgetTable_24: std::sync::OnceLock<GadgetTable_24_SyncCell<[GadgetClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GadgetTable_24_get() -> &'static [GadgetClass; 32] {
    &GadgetTable_24.get_or_init(|| unsafe { __static_init_GadgetTable_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GadgetTable_24_get_mut() -> &'static mut [GadgetClass; 32] {
    let cell = GadgetTable_24.get_or_init(|| unsafe { __static_init_GadgetTable_24() });
    &mut (*(cell as *const GadgetTable_24_SyncCell<[GadgetClass; 32]> as *mut GadgetTable_24_SyncCell<[GadgetClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiddenPage_26_SyncCell<T>(T);
impl<T> std::ops::Deref for HiddenPage_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiddenPage_26_SyncCell<T> {}
unsafe impl<T> Send for HiddenPage_26_SyncCell<T> {}

unsafe fn __static_init_HiddenPage_26() -> HiddenPage_26_SyncCell<GraphicBufferClass> {
    HiddenPage_26_SyncCell(unsafe {  <GraphicBufferClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static HiddenPage_26: std::sync::OnceLock<HiddenPage_26_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_26_get() -> &'static GraphicBufferClass {
    &HiddenPage_26.get_or_init(|| unsafe { __static_init_HiddenPage_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_26_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HiddenPage_26.get_or_init(|| unsafe { __static_init_HiddenPage_26() });
    &mut (*(cell as *const HiddenPage_26_SyncCell<GraphicBufferClass> as *mut HiddenPage_26_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenPlayer_14_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenPlayer_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenPlayer_14_SyncCell<T> {}
unsafe impl<T> Send for ScenPlayer_14_SyncCell<T> {}

unsafe fn __static_init_ScenPlayer_14() -> ScenPlayer_14_SyncCell<ScenarioPlayerType> {
    ScenPlayer_14_SyncCell(unsafe {  ScenarioPlayerType_SCEN_PLAYER_GDI 
    })
}

/// The static, initialised exactly once.
pub static ScenPlayer_14: std::sync::OnceLock<ScenPlayer_14_SyncCell<ScenarioPlayerType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_14_get() -> &'static ScenarioPlayerType {
    &ScenPlayer_14.get_or_init(|| unsafe { __static_init_ScenPlayer_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenPlayer_14_get_mut() -> &'static mut ScenarioPlayerType {
    let cell = ScenPlayer_14.get_or_init(|| unsafe { __static_init_ScenPlayer_14() });
    &mut (*(cell as *const ScenPlayer_14_SyncCell<ScenarioPlayerType> as *mut ScenPlayer_14_SyncCell<ScenarioPlayerType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllSurfaces_31_SyncCell<T>(T);
impl<T> std::ops::Deref for AllSurfaces_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllSurfaces_31_SyncCell<T> {}
unsafe impl<T> Send for AllSurfaces_31_SyncCell<T> {}

unsafe fn __static_init_AllSurfaces_31() -> AllSurfaces_31_SyncCell<AllSurfacesType> {
    AllSurfaces_31_SyncCell(unsafe { 
        {
            let mut __v: AllSurfacesType = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static AllSurfaces_31: std::sync::OnceLock<AllSurfaces_31_SyncCell<AllSurfacesType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_31_get() -> &'static AllSurfacesType {
    &AllSurfaces_31.get_or_init(|| unsafe { __static_init_AllSurfaces_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_31_get_mut() -> &'static mut AllSurfacesType {
    let cell = AllSurfaces_31.get_or_init(|| unsafe { __static_init_AllSurfaces_31() });
    &mut (*(cell as *const AllSurfaces_31_SyncCell<AllSurfacesType> as *mut AllSurfaces_31_SyncCell<AllSurfacesType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GreenSchemeInstance_48_SyncCell<T>(T);
impl<T> std::ops::Deref for GreenSchemeInstance_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GreenSchemeInstance_48_SyncCell<T> {}
unsafe impl<T> Send for GreenSchemeInstance_48_SyncCell<T> {}

unsafe fn __static_init_GreenSchemeInstance_48() -> GreenSchemeInstance_48_SyncCell<RemapControlType> {
    GreenSchemeInstance_48_SyncCell(unsafe { 
        {
            let mut __v: RemapControlType = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GreenSchemeInstance_48: std::sync::OnceLock<GreenSchemeInstance_48_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GreenSchemeInstance_48_get() -> &'static RemapControlType {
    &GreenSchemeInstance_48.get_or_init(|| unsafe { __static_init_GreenSchemeInstance_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GreenSchemeInstance_48_get_mut() -> &'static mut RemapControlType {
    let cell = GreenSchemeInstance_48.get_or_init(|| unsafe { __static_init_GreenSchemeInstance_48() });
    &mut (*(cell as *const GreenSchemeInstance_48_SyncCell<RemapControlType> as *mut GreenSchemeInstance_48_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CC_GREEN_30_SyncCell<T>(T);
impl<T> std::ops::Deref for CC_GREEN_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CC_GREEN_30_SyncCell<T> {}
unsafe impl<T> Send for CC_GREEN_30_SyncCell<T> {}

unsafe fn __static_init_CC_GREEN_30() -> CC_GREEN_30_SyncCell<*mut RemapControlType> {
    CC_GREEN_30_SyncCell(unsafe { 
        (&raw mut (*GreenSchemeInstance_48_get_mut())
            as *mut RemapControlType)
    
    })
}

/// The static, initialised exactly once.
pub static CC_GREEN_30: std::sync::OnceLock<CC_GREEN_30_SyncCell<*mut RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CC_GREEN_30_get() -> &'static *mut RemapControlType {
    &CC_GREEN_30.get_or_init(|| unsafe { __static_init_CC_GREEN_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CC_GREEN_30_get_mut() -> &'static mut *mut RemapControlType {
    let cell = CC_GREEN_30.get_or_init(|| unsafe { __static_init_CC_GREEN_30() });
    &mut (*(cell as *const CC_GREEN_30_SyncCell<*mut RemapControlType> as *mut CC_GREEN_30_SyncCell<*mut RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CellTriggers_21_SyncCell<T>(T);
impl<T> std::ops::Deref for CellTriggers_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CellTriggers_21_SyncCell<T> {}
unsafe impl<T> Send for CellTriggers_21_SyncCell<T> {}

unsafe fn __static_init_CellTriggers_21() -> CellTriggers_21_SyncCell<[*mut TriggerClass; 1024]> {
    CellTriggers_21_SyncCell(unsafe {  [std::ptr::null_mut(); 1024] 
    })
}

/// The static, initialised exactly once.
pub static CellTriggers_21: std::sync::OnceLock<CellTriggers_21_SyncCell<[*mut TriggerClass; 1024]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CellTriggers_21_get() -> &'static [*mut TriggerClass; 1024] {
    &CellTriggers_21.get_or_init(|| unsafe { __static_init_CellTriggers_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CellTriggers_21_get_mut() -> &'static mut [*mut TriggerClass; 1024] {
    let cell = CellTriggers_21.get_or_init(|| unsafe { __static_init_CellTriggers_21() });
    &mut (*(cell as *const CellTriggers_21_SyncCell<[*mut TriggerClass; 1024]> as *mut CellTriggers_21_SyncCell<[*mut TriggerClass; 1024]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_27_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_27_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_27_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_27() -> SeenBuff_27_SyncCell<*mut GraphicBufferClass> {
    SeenBuff_27_SyncCell(unsafe { 
        (&raw mut (*SeenInstance_43_get_mut())
            as *mut GraphicBufferClass)
    
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_27: std::sync::OnceLock<SeenBuff_27_SyncCell<*mut GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_27_get() -> &'static *mut GraphicBufferClass {
    &SeenBuff_27.get_or_init(|| unsafe { __static_init_SeenBuff_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_27_get_mut() -> &'static mut *mut GraphicBufferClass {
    let cell = SeenBuff_27.get_or_init(|| unsafe { __static_init_SeenBuff_27() });
    &mut (*(cell as *const SeenBuff_27_SyncCell<*mut GraphicBufferClass> as *mut SeenBuff_27_SyncCell<*mut GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_28_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_28_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_28_SyncCell<T> {}

unsafe fn __static_init_LogicPage_28() -> LogicPage_28_SyncCell<*mut GraphicPageClass> {
    LogicPage_28_SyncCell(unsafe { 
        (&raw mut (*LogicPageInstance_44_get_mut())
            as *mut GraphicPageClass)
    
    })
}

/// The static, initialised exactly once.
pub static LogicPage_28: std::sync::OnceLock<LogicPage_28_SyncCell<*mut GraphicPageClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_28_get() -> &'static *mut GraphicPageClass {
    &LogicPage_28.get_or_init(|| unsafe { __static_init_LogicPage_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_28_get_mut() -> &'static mut *mut GraphicPageClass {
    let cell = LogicPage_28.get_or_init(|| unsafe { __static_init_LogicPage_28() });
    &mut (*(cell as *const LogicPage_28_SyncCell<*mut GraphicPageClass> as *mut LogicPage_28_SyncCell<*mut GraphicPageClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _Kbd_29_SyncCell<T>(T);
impl<T> std::ops::Deref for _Kbd_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _Kbd_29_SyncCell<T> {}
unsafe impl<T> Send for _Kbd_29_SyncCell<T> {}

unsafe fn __static_init__Kbd_29() -> _Kbd_29_SyncCell<*mut KeyboardClass> {
    _Kbd_29_SyncCell(unsafe { 
        (&raw mut (*KeyboardInstance_42_get_mut())
            as *mut KeyboardClass)
    
    })
}

/// The static, initialised exactly once.
pub static _Kbd_29: std::sync::OnceLock<_Kbd_29_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_29_get() -> &'static *mut KeyboardClass {
    &_Kbd_29.get_or_init(|| unsafe { __static_init__Kbd_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _Kbd_29_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = _Kbd_29.get_or_init(|| unsafe { __static_init__Kbd_29() });
    &mut (*(cell as *const _Kbd_29_SyncCell<*mut KeyboardClass> as *mut _Kbd_29_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_36_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_36_SyncCell<T> {}
unsafe impl<T> Send for Map_36_SyncCell<T> {}

unsafe fn __static_init_Map_36() -> Map_36_SyncCell<MapClass> {
    Map_36_SyncCell(unsafe {  <MapClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Map_36: std::sync::OnceLock<Map_36_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_36_get() -> &'static MapClass {
    &Map_36.get_or_init(|| unsafe { __static_init_Map_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_36_get_mut() -> &'static mut MapClass {
    let cell = Map_36.get_or_init(|| unsafe { __static_init_Map_36() });
    &mut (*(cell as *const Map_36_SyncCell<MapClass> as *mut Map_36_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ActiveEditor_37_SyncCell<T>(T);
impl<T> std::ops::Deref for ActiveEditor_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ActiveEditor_37_SyncCell<T> {}
unsafe impl<T> Send for ActiveEditor_37_SyncCell<T> {}

unsafe fn __static_init_ActiveEditor_37() -> ActiveEditor_37_SyncCell<*mut MapEditClass> {
    ActiveEditor_37_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ActiveEditor_37: std::sync::OnceLock<ActiveEditor_37_SyncCell<*mut MapEditClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ActiveEditor_37_get() -> &'static *mut MapEditClass {
    &ActiveEditor_37.get_or_init(|| unsafe { __static_init_ActiveEditor_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ActiveEditor_37_get_mut() -> &'static mut *mut MapEditClass {
    let cell = ActiveEditor_37.get_or_init(|| unsafe { __static_init_ActiveEditor_37() });
    &mut (*(cell as *const ActiveEditor_37_SyncCell<*mut MapEditClass> as *mut ActiveEditor_37_SyncCell<*mut MapEditClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_32_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_32_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_32_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_32() -> ScenarioInit_32_SyncCell<i32> {
    ScenarioInit_32_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_32: std::sync::OnceLock<ScenarioInit_32_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_32_get() -> &'static i32 {
    &ScenarioInit_32.get_or_init(|| unsafe { __static_init_ScenarioInit_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_32_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_32.get_or_init(|| unsafe { __static_init_ScenarioInit_32() });
    &mut (*(cell as *const ScenarioInit_32_SyncCell<i32> as *mut ScenarioInit_32_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_33_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_33_SyncCell<T> {}
unsafe impl<T> Send for WindowList_33_SyncCell<T> {}

unsafe fn __static_init_WindowList_33() -> WindowList_33_SyncCell<[[i32; 4]; 4]> {
    WindowList_33_SyncCell(unsafe {  [[0_i32; 4]; 4] 
    })
}

/// The static, initialised exactly once.
pub static WindowList_33: std::sync::OnceLock<WindowList_33_SyncCell<[[i32; 4]; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_33_get() -> &'static [[i32; 4]; 4] {
    &WindowList_33.get_or_init(|| unsafe { __static_init_WindowList_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_33_get_mut() -> &'static mut [[i32; 4]; 4] {
    let cell = WindowList_33.get_or_init(|| unsafe { __static_init_WindowList_33() });
    &mut (*(cell as *const WindowList_33_SyncCell<[[i32; 4]; 4]> as *mut WindowList_33_SyncCell<[[i32; 4]; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinW_34_SyncCell<T>(T);
impl<T> std::ops::Deref for WinW_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinW_34_SyncCell<T> {}
unsafe impl<T> Send for WinW_34_SyncCell<T> {}

unsafe fn __static_init_WinW_34() -> WinW_34_SyncCell<i32> {
    WinW_34_SyncCell(unsafe {  152 
    })
}

/// The static, initialised exactly once.
pub static WinW_34: std::sync::OnceLock<WinW_34_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinW_34_get() -> &'static i32 {
    &WinW_34.get_or_init(|| unsafe { __static_init_WinW_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinW_34_get_mut() -> &'static mut i32 {
    let cell = WinW_34.get_or_init(|| unsafe { __static_init_WinW_34() });
    &mut (*(cell as *const WinW_34_SyncCell<i32> as *mut WinW_34_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinH_35_SyncCell<T>(T);
impl<T> std::ops::Deref for WinH_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinH_35_SyncCell<T> {}
unsafe impl<T> Send for WinH_35_SyncCell<T> {}

unsafe fn __static_init_WinH_35() -> WinH_35_SyncCell<i32> {
    WinH_35_SyncCell(unsafe {  105 
    })
}

/// The static, initialised exactly once.
pub static WinH_35: std::sync::OnceLock<WinH_35_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinH_35_get() -> &'static i32 {
    &WinH_35.get_or_init(|| unsafe { __static_init_WinH_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinH_35_get_mut() -> &'static mut i32 {
    let cell = WinH_35.get_or_init(|| unsafe { __static_init_WinH_35() });
    &mut (*(cell as *const WinH_35_SyncCell<i32> as *mut WinH_35_SyncCell<i32>)).0
}
pub unsafe fn copy_str_49(mut dst: *mut c_char, mut src: *const c_char, mut size: i32) {
    if !(!(src).is_null()) {
        src = c"".as_ptr();
    }
    (unsafe { cnc_strncpy(dst, src, (((size) - (1)) as usize)) });
    (*dst.offset(((size) - (1)) as isize)) = (0 as c_char);
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        (*record_25_get_mut())
            .HouseAsPointerCalls
            .postfix_inc();
        (*record_25_get_mut()).LastHouseArg = house;
        if (((*record_25_get_mut()).HouseNull != 0)
            || ((house) < (0)))
            || ((house) >= (32))
        {
            return std::ptr::null_mut();
        }
        return (&mut (*HouseTable_41_get_mut())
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
        return &mut ((*HouseTypeTable_18_get_mut())
            [(idx) as usize]);
    }
}

impl TriggerClass {
pub unsafe fn Attaches_To(this: *mut Self) -> AttachType {
        (*record_25_get_mut())
            .AttachCalls
            .postfix_inc();
        return (((*this).Attaches) as AttachType);
    }
pub unsafe fn Event_Need_Object(mut event: i32) -> bool {
        (*record_25_get_mut())
            .AttachCalls
            .postfix_inc();
        return ((event) > (1000));
    }
}
pub unsafe fn Find_Or_Make_51(mut trigger: *mut TriggerClass) -> *mut TriggerClass {
    (*record_25_get_mut())
        .FindOrMakeCalls
        .postfix_inc();
    if ((*record_25_get_mut()).FindOrMakeNull != 0) {
        return std::ptr::null_mut();
    }
    if !(!(trigger).is_null()) {
        return std::ptr::null_mut();
    }
    return (&mut (*TriggerTable_19_get_mut())
        [(((*trigger).Idx) & (7)) as usize] as *mut TriggerClass);
}

impl InfantryClass {
    pub unsafe fn Set_Occupy_Bit(this: *mut Self, mut coord: i64) {
        (*record_25_get_mut())
            .SetOccupyBitCalls
            .postfix_inc();
        (*record_25_get_mut()).LastSetOccupyCoord = coord;
    }
}

impl BaseClass {
pub unsafe fn Is_Built(this: *mut Self, mut index: i32) -> bool {
        (*record_25_get_mut())
            .BaseIsBuiltCalls
            .postfix_inc();
        return ((((index) >= (0)) && ((index) < (16)))
            && (((*BaseBuiltTable_47_get_mut())
                [(index) as usize])
                != (0)));
    }
pub unsafe fn Get_Building(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        (*record_25_get_mut())
            .BaseGetBuildingCalls
            .postfix_inc();
        return (Box::leak(Box::new(<BuildingClass>::default())) as *mut BuildingClass);
    }
}

impl GadgetClass {
pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        (*record_25_get_mut())
            .GetColorSchemeCalls
            .postfix_inc();
        return (&raw mut (*SchemeInstance_45_get_mut())
            as *mut RemapControlType);
    }
pub unsafe fn Turn_On(this: *mut Self) {
        (*record_25_get_mut())
            .TurnOnCalls
            .postfix_inc();
        (*this).OnOff = 1;
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*record_25_get_mut())
            .TurnOffCalls
            .postfix_inc();
        (*this).OnOff = 0;
    }
pub unsafe fn Extract_Gadget(this: *mut Self, mut id: i32) -> *mut GadgetClass {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (32)) {
                'for_body: {
                    if (((*GadgetTable_24_get_mut())
                        [(i) as usize]
                        .Id)
                        == (id))
                    {
                        return (&mut (*GadgetTable_24_get_mut())[(i) as usize] as *mut GadgetClass);
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}

impl ControlClass {
pub unsafe fn Add_Tail(this: *mut Self, control: *mut ControlClass) {
        (*record_25_get_mut())
            .AddTailCalls
            .postfix_inc();
        (*this).Next = (control);
    }
pub unsafe fn Draw_All(this: *mut Self) {
        (*record_25_get_mut())
            .DrawAllCalls
            .postfix_inc();
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        (*record_25_get_mut())
            .InputCalls
            .postfix_inc();
        if (((*record_25_get_mut()).InputPos)
            < ((*record_25_get_mut()).InputLen))
        {
            return ((*record_25_get_mut()).InputQueue
                [((*record_25_get_mut())
                    .InputPos
                    .postfix_inc()) as usize]);
        }
        return (258);
    }
}

impl MFCD {
    pub unsafe fn Retrieve(mut name: *const c_char) -> *const c_void {
        (*record_25_get_mut())
            .MFCDRetrieveCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut c_char =
                (*record_25_get_mut())
                    .LastMFCDName
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 32]>() as i32);
            copy_str_49(_dst, name, _size)
        });
        return ((&raw mut (*dummy_52_get_mut()) as *mut i32)
            as *const c_void);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct dummy_52_SyncCell<T>(T);
impl<T> std::ops::Deref for dummy_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for dummy_52_SyncCell<T> {}
unsafe impl<T> Send for dummy_52_SyncCell<T> {}

unsafe fn __static_init_dummy_52() -> dummy_52_SyncCell<i32> {
    dummy_52_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static dummy_52: std::sync::OnceLock<dummy_52_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn dummy_52_get() -> &'static i32 {
    &dummy_52.get_or_init(|| unsafe { __static_init_dummy_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn dummy_52_get_mut() -> &'static mut i32 {
    let cell = dummy_52.get_or_init(|| unsafe { __static_init_dummy_52() });
    &mut (*(cell as *const dummy_52_SyncCell<i32> as *mut dummy_52_SyncCell<i32>)).0
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*record_25_get_mut())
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
        (*record_25_get_mut())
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
        (*record_25_get_mut())
            .DrawLineCalls
            .postfix_inc();
    }
}

impl WWMessageBox {
    pub unsafe fn Process(this: *mut Self, mut text: *const c_char) -> i32 {
        (*record_25_get_mut())
            .WWMessageBoxCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut c_char =
                (*record_25_get_mut())
                    .LastMessageBoxText
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            copy_str_49(_dst, text, _size)
        });
        return (0);
    }
}
pub unsafe fn Hide_Mouse_53() {
    (*record_25_get_mut())
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn Show_Mouse_54() {
    (*record_25_get_mut())
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn Call_Back_55() {
    (*record_25_get_mut())
        .CallBackCalls
        .postfix_inc();
}
pub unsafe fn Dialog_Box_56(mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    (*record_25_get_mut())
        .DialogBoxCalls
        .postfix_inc();
    (*record_25_get_mut()).LastDialogX = x;
    (*record_25_get_mut()).LastDialogY = y;
    (*record_25_get_mut()).LastDialogW = w;
    (*record_25_get_mut()).LastDialogH = h;
}
pub unsafe fn Draw_Caption_57(mut id: i32, mut x: i32, mut y: i32, mut w: i32) {
    (*record_25_get_mut())
        .DrawCaptionCalls
        .postfix_inc();
    (*record_25_get_mut()).LastCaptionId = id;
}
pub unsafe fn Draw_Box_58(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut style: i32,
    mut filled: bool,
) {
    (*record_25_get_mut())
        .DrawBoxCalls
        .postfix_inc();
    (*record_25_get_mut()).LastDrawBoxStyle = style;
}
pub unsafe fn Change_Window_59(mut window: i32) {
    (*record_25_get_mut())
        .ChangeWindowCalls
        .postfix_inc();
    (*record_25_get_mut()).LastWindow = window;
}
pub unsafe fn Set_Logic_Page_60(mut page: *mut GraphicBufferClass) {
    (*record_25_get_mut())
        .SetLogicPageCalls
        .postfix_inc();
}
pub unsafe fn Fancy_Text_Print_61(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut scheme: *mut RemapControlType,
    mut color: i32,
    mut flags: TextPrintType,
) {
    (*record_25_get_mut())
        .FancyTextCalls
        .postfix_inc();
    (unsafe {
        let _dst: *mut c_char = (*record_25_get_mut())
            .LastFancyText
            .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
        copy_str_49(_dst, text, _size)
    });
    (*record_25_get_mut()).LastFancyFlags = (flags as i32);
}
pub unsafe fn Flag_To_Redraw_62(mut redraw: bool) {
    (*record_25_get_mut())
        .FlagRedrawCalls
        .postfix_inc();
    (*record_25_get_mut()).LastFlagRedraw =
        if redraw { 1 } else { 0 };
}
pub unsafe fn Click_Cell_Calc_63(mut x: i32, mut y: i32) -> i32 {
    (*record_25_get_mut())
        .ClickCellCalcCalls
        .postfix_inc();
    return ((*record_25_get_mut()).ClickCell);
}
pub unsafe fn Cell_Object_64(mut cell: i32, mut x: i32, mut y: i32) -> *mut ObjectClass {
    (*record_25_get_mut())
        .CellObjectCalls
        .postfix_inc();
    if (((*record_25_get_mut()).CellObjectIdx) < (0))
        || (((*record_25_get_mut()).CellObjectIdx) >= (8))
    {
        return std::ptr::null_mut();
    }
    return (&mut (*PooledObjects_40_get_mut())
        [((*record_25_get_mut()).CellObjectIdx) as usize]
        as *mut ObjectClass);
}
pub unsafe fn Pixel_To_Coord_65(mut x: i32, mut y: i32) -> i64 {
    return ((*record_25_get_mut()).PixelCoord);
}
pub unsafe fn Get_Mouse_X_66() -> i32 {
    return ((*(*_Kbd_29_get_mut())).MouseQX);
}
pub unsafe fn Get_Mouse_Y_67() -> i32 {
    return ((*(*_Kbd_29_get_mut())).MouseQY);
}
pub unsafe fn Is_Spot_Free_68(mut coord: i64) -> bool {
    (*record_25_get_mut())
        .SpotFreeCalls
        .postfix_inc();
    return (((*record_25_get_mut()).SpotFreeResult) != (0));
}
pub unsafe fn Closest_Free_Spot_69(mut coord: i64) -> i64 {
    (*record_25_get_mut())
        .ClosestCalls
        .postfix_inc();
    return ((*record_25_get_mut()).ClosestSpot);
}
pub unsafe fn Set_Default_Mouse_70(mut shape: i32) {
    (*record_25_get_mut())
        .DefaultMouseCalls
        .postfix_inc();
    (*record_25_get_mut()).LastDefaultMouse = shape;
}
pub unsafe fn Override_Mouse_Shape_71(mut shape: i32) {
    (*record_25_get_mut())
        .OverrideMouseCalls
        .postfix_inc();
    (*record_25_get_mut()).LastOverrideMouse = shape;
}

impl MapEditClass {
pub unsafe fn Clear_List(this: *mut Self) {
        (*record_25_get_mut())
            .ClearListCalls
            .postfix_inc();
        (*this).ObjCount = 0;
        (*ObjectCursor_46_get_mut()) = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Objects[(i) as usize] = std::ptr::null();
                }
                i.postfix_inc();
            }
        }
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
pub unsafe fn Verify_House(
        this: *mut Self,
        mut house: HousesType,
        mut objtype: *const ObjectTypeClass,
    ) -> bool {
        (*record_25_get_mut())
            .VerifyHouseCalls
            .postfix_inc();
        (*record_25_get_mut()).LastVerifyHouse =
            (house as i32);
        return (((*record_25_get_mut()).VerifyHouseResult)
            != (0));
    }
pub unsafe fn Cycle_House(
        this: *mut Self,
        mut curhouse: HousesType,
        mut objtype: *const ObjectTypeClass,
    ) -> HousesType {
        (*record_25_get_mut())
            .CycleHouseCalls
            .postfix_inc();
        (*record_25_get_mut()).LastCycleHouse =
            (curhouse as i32);
        return (((*record_25_get_mut()).CycleHouseResult)
            as HousesType);
    }
pub unsafe fn Placement_Dialog(this: *mut Self) -> i32 {
        let mut house: HousesType = (0 as c_char);
        let mut display: RedrawType = 0_u32;
        let mut process: bool = false;
        let mut cancel: bool = false;
        let mut curobj: *const ObjectTypeClass = std::ptr::null();
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut input: i32 = 0_i32;
        let mut occupy: *const i16 = std::ptr::null();
        let mut cell: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut typeindex: i32 = 0_i32;
        let mut commands: *mut ControlClass = std::ptr::null_mut();
            let mut gdibtn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_2(&raw mut gdibtn, 
                (anon_104_BUTTON_GDI as i32),
                c"GDI".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_GDI_X as i32),
                (anon_102_D_GDI_Y as i32),
                (anon_102_D_GDI_W as i32),
                (anon_102_D_GDI_H as i32)
            )
        ;
            let mut nodbtn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_2(&raw mut nodbtn, 
                (anon_104_BUTTON_NOD as i32),
                c"NOD".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_NOD_X as i32),
                (anon_102_D_NOD_Y as i32),
                (anon_102_D_NOD_W as i32),
                (anon_102_D_NOD_H as i32)
            )
        ;
            let mut neutbtn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_2(&raw mut neutbtn, 
                (anon_104_BUTTON_NEUTRAL as i32),
                c"Neutral".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_NEUTRAL_X as i32),
                (anon_102_D_NEUTRAL_Y as i32),
                (anon_102_D_NEUTRAL_W as i32),
                (anon_102_D_NEUTRAL_H as i32)
            )
        ;
            let mut multi1btn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_2(&raw mut multi1btn, 
                (anon_104_BUTTON_MULTI1 as i32),
                c"M1".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_MULTI1_X as i32),
                (anon_102_D_MULTI1_Y as i32),
                (anon_102_D_MULTI1_W as i32),
                (anon_102_D_MULTI1_H as i32)
            )
        ;
            let mut multi2btn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_2(&raw mut multi2btn, 
                (anon_104_BUTTON_MULTI2 as i32),
                c"M2".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_MULTI2_X as i32),
                (anon_102_D_MULTI2_Y as i32),
                (anon_102_D_MULTI2_W as i32),
                (anon_102_D_MULTI2_H as i32)
            )
        ;
            let mut multi3btn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_2(&raw mut multi3btn, 
                (anon_104_BUTTON_MULTI3 as i32),
                c"M3".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_MULTI3_X as i32),
                (anon_102_D_MULTI3_Y as i32),
                (anon_102_D_MULTI3_W as i32),
                (anon_102_D_MULTI3_H as i32)
            )
        ;
            let mut multi4btn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_2(&raw mut multi4btn, 
                (anon_104_BUTTON_MULTI4 as i32),
                c"M4".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_MULTI4_X as i32),
                (anon_102_D_MULTI4_Y as i32),
                (anon_102_D_MULTI4_W as i32),
                (anon_102_D_MULTI4_H as i32)
            )
        ;
            let mut nextbtn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_1(&raw mut nextbtn, 
                (anon_104_BUTTON_NEXT as i32),
                901,
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_RIGHT_X as i32),
                (anon_102_D_RIGHT_Y as i32),
                (anon_102_D_RIGHT_W as i32),
                (anon_102_D_RIGHT_H as i32)
            )
        ;
            let mut prevbtn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_1(&raw mut prevbtn, 
                (anon_104_BUTTON_PREV as i32),
                902,
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_LEFT_X as i32),
                (anon_102_D_LEFT_Y as i32),
                (anon_102_D_LEFT_W as i32),
                (anon_102_D_LEFT_H as i32)
            )
        ;
            let mut okbtn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_1(&raw mut okbtn, 
                (anon_104_BUTTON_OK as i32),
                917,
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_OK_X as i32),
                (anon_102_D_OK_Y as i32),
                (anon_102_D_OK_W as i32),
                (anon_102_D_OK_H as i32)
            )
        ;
            let mut cancelbtn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_1(&raw mut cancelbtn, 
                (anon_104_BUTTON_CANCEL as i32),
                918,
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_CANCEL_X as i32),
                (anon_102_D_CANCEL_Y as i32),
                (anon_102_D_CANCEL_W as i32),
                (anon_102_D_CANCEL_H as i32)
            )
        ;
            let mut templatebtn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_2(&raw mut templatebtn, 
                (anon_104_BUTTON_TEMPLATE as i32),
                c"Template".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_TEMPLATE_X as i32),
                (anon_102_D_TEMPLATE_Y as i32),
                (anon_102_D_TEMPLATE_W as i32),
                (anon_102_D_TEMPLATE_H as i32)
            )
        ;
            let mut overlaybtn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_2(&raw mut overlaybtn, 
                (anon_104_BUTTON_OVERLAY as i32),
                c"Overlay".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_OVERLAY_X as i32),
                (anon_102_D_OVERLAY_Y as i32),
                (anon_102_D_OVERLAY_W as i32),
                (anon_102_D_OVERLAY_H as i32)
            )
        ;
            let mut smudgebtn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_2(&raw mut smudgebtn, 
                (anon_104_BUTTON_SMUDGE as i32),
                c"Smudge".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_SMUDGE_X as i32),
                (anon_102_D_SMUDGE_Y as i32),
                (anon_102_D_SMUDGE_W as i32),
                (anon_102_D_SMUDGE_H as i32)
            )
        ;
            let mut terrainbtn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_2(&raw mut terrainbtn, 
                (anon_104_BUTTON_TERRAIN as i32),
                c"Terrain".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_TERRAIN_X as i32),
                (anon_102_D_TERRAIN_Y as i32),
                (anon_102_D_TERRAIN_W as i32),
                (anon_102_D_TERRAIN_H as i32)
            )
        ;
            let mut unitbtn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_2(&raw mut unitbtn, 
                (anon_104_BUTTON_UNIT as i32),
                c"Unit".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_UNIT_X as i32),
                (anon_102_D_UNIT_Y as i32),
                (anon_102_D_UNIT_W as i32),
                (anon_102_D_UNIT_H as i32)
            )
        ;
            let mut infantrybtn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_2(&raw mut infantrybtn, 
                (anon_104_BUTTON_INFANTRY as i32),
                c"Infantry".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_INFANTRY_X as i32),
                (anon_102_D_INFANTRY_Y as i32),
                (anon_102_D_INFANTRY_W as i32),
                (anon_102_D_INFANTRY_H as i32)
            )
        ;
            let mut aircraftbtn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_2(&raw mut aircraftbtn, 
                (anon_104_BUTTON_AIRCRAFT as i32),
                c"Aircraft".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_AIRCRAFT_X as i32),
                (anon_102_D_AIRCRAFT_Y as i32),
                (anon_102_D_AIRCRAFT_W as i32),
                (anon_102_D_AIRCRAFT_H as i32)
            )
        ;
            let mut buildingbtn: TextButtonClass = unsafe { std::mem::zeroed() };
            TextButtonClass::construct_2(&raw mut buildingbtn, 
                (anon_104_BUTTON_BUILDING as i32),
                c"Building".as_ptr(),
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_15(
                                (TextPrintType_TPF_CENTER_T as TextPrintType),
                                TextPrintType_TPF_6PT_GRAD,
                            )
                        });
                        operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    });
                    operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                }),
                (anon_102_D_BUILDING_X as i32),
                (anon_102_D_BUILDING_Y as i32),
                (anon_102_D_BUILDING_W as i32),
                (anon_102_D_BUILDING_H as i32)
            )
        ;
        (unsafe { MapEditClass::Clear_List(this) });
        (unsafe { TemplateTypeClass::Prep_For_Add() });
        (unsafe { OverlayTypeClass::Prep_For_Add() });
        (unsafe { SmudgeTypeClass::Prep_For_Add() });
        (unsafe { TerrainTypeClass::Prep_For_Add() });
        (unsafe { UnitTypeClass::Prep_For_Add() });
        (unsafe { InfantryTypeClass::Prep_For_Add() });
        (unsafe { BuildingTypeClass::Prep_For_Add() });
        (*this).TypeOffset[(0) as usize] = 0;
        i = 1;
        'loop_: while ((i) < (9)) {
            'for_body: {
                (*this).TypeOffset[(i) as usize] = (((*this).TypeOffset[((i) - (1)) as usize])
                    + ((*this).NumType[((i) - (1)) as usize]));
            }
            i.postfix_inc();
        }
        if !((*this).ObjCount != 0) {
            return (-1_i32);
        }
        (unsafe {
            Set_Logic_Page_60((*SeenBuff_27_get_mut()))
        });
        if (((*this).LastChoice) >= ((*this).ObjCount)) {
            (*this).LastChoice = 0;
        }
        curobj = (*this).Objects[((*this).LastChoice) as usize];
        commands = ((&raw mut neutbtn) as *mut ControlClass);
        if (((*ScenPlayer_14_get_mut()) as i32)
            == (ScenarioPlayerType_SCEN_PLAYER_MPLAYER as i32))
        {
            (unsafe { ControlClass::Add_Tail((&raw mut multi1btn) as *mut ControlClass, &mut (*commands)) });
            (unsafe { ControlClass::Add_Tail((&raw mut multi2btn) as *mut ControlClass, &mut (*commands)) });
            (unsafe { ControlClass::Add_Tail((&raw mut multi3btn) as *mut ControlClass, &mut (*commands)) });
            (unsafe { ControlClass::Add_Tail((&raw mut multi4btn) as *mut ControlClass, &mut (*commands)) });
        } else {
            (unsafe { ControlClass::Add_Tail((&raw mut gdibtn) as *mut ControlClass, &mut (*commands)) });
            (unsafe { ControlClass::Add_Tail((&raw mut nodbtn) as *mut ControlClass, &mut (*commands)) });
        }
        (unsafe { ControlClass::Add_Tail((&raw mut nextbtn) as *mut ControlClass, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail((&raw mut prevbtn) as *mut ControlClass, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail((&raw mut okbtn) as *mut ControlClass, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail((&raw mut cancelbtn) as *mut ControlClass, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail((&raw mut templatebtn) as *mut ControlClass, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail((&raw mut overlaybtn) as *mut ControlClass, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail((&raw mut smudgebtn) as *mut ControlClass, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail((&raw mut terrainbtn) as *mut ControlClass, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail((&raw mut unitbtn) as *mut ControlClass, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail((&raw mut infantrybtn) as *mut ControlClass, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail((&raw mut aircraftbtn) as *mut ControlClass, &mut (*commands)) });
        (unsafe { ControlClass::Add_Tail((&raw mut buildingbtn) as *mut ControlClass, &mut (*commands)) });
        if !(unsafe {
            let _house: HousesType = (*this).LastHouse;
            MapEditClass::Verify_House(this, _house, curobj)
        }) {
            (*this).LastHouse = (unsafe {
                let _curhouse: HousesType = (*this).LastHouse;
                MapEditClass::Cycle_House(this, _curhouse, curobj)
            });
        }
        (unsafe {
            let _house: HousesType = (*this).LastHouse;
            MapEditClass::Set_House_Buttons(this, _house, (commands as *mut GadgetClass), (anon_104_BUTTON_GDI as i32))
        });
        display = RedrawType_REDRAW_ALL;
        process = true;
        'loop_: while process {
            if (*AllSurfaces_31_get_mut()).SurfacesRestored {
                (*AllSurfaces_31_get_mut()).SurfacesRestored =
                    false;
                display = RedrawType_REDRAW_ALL;
            }
            (unsafe { Call_Back_55() });
            if ((display as i32) > (RedrawType_REDRAW_NONE as i32)) {
                (unsafe { Hide_Mouse_53() });
                if ((display as i32) >= (RedrawType_REDRAW_BACKGROUND as i32)) {
                    (unsafe {
                        Dialog_Box_56(
                            (anon_102_D_DIALOG_X as i32),
                            (anon_102_D_DIALOG_Y as i32),
                            (anon_102_D_DIALOG_W as i32),
                            (anon_102_D_DIALOG_H as i32),
                        )
                    });
                    (unsafe {
                        Draw_Caption_57(
                            916,
                            (anon_102_D_DIALOG_X as i32),
                            (anon_102_D_DIALOG_Y as i32),
                            (anon_102_D_DIALOG_W as i32),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_OBJECT as i32)) {
                    (*WindowList_33_get_mut())[(0) as usize]
                        [(0) as usize] = ((anon_102_D_PICTURE_X as i32) >> (3));
                    (*WindowList_33_get_mut())[(0) as usize]
                        [(1) as usize] = (anon_102_D_PICTURE_Y as i32);
                    (*WindowList_33_get_mut())[(0) as usize]
                        [(2) as usize] = ((anon_102_D_PICTURE_W as i32) >> (3));
                    (*WindowList_33_get_mut())[(0) as usize]
                        [(3) as usize] = (anon_102_D_PICTURE_H as i32);
                    (unsafe { Change_Window_59(0) });
                    (unsafe {
                        Draw_Box_58(
                            (anon_102_D_PICTURE_X as i32),
                            (anon_102_D_PICTURE_Y as i32),
                            (anon_102_D_PICTURE_W as i32),
                            (anon_102_D_PICTURE_H as i32),
                            2,
                            true,
                        )
                    });
                    (unsafe {
                        ObjectTypeClass::Display(
                            &raw const (*curobj),
                            ((*WinW_34_get_mut()) << (2)),
                            ((*WinH_35_get_mut()) >> (1)),
                            0,
                            (*this).LastHouse,
                        )
                    });
                    (unsafe {
                        GraphicPageClass::Fill_Rect(
                            &raw mut (*(*LogicPage_28_get_mut())),
                            ((anon_103_D_GRID_X as i32) - ((anon_103_GRIDBLOCK_W as i32) * (2))),
                            (anon_103_D_GRID_Y as i32),
                            ((anon_103_D_GRID_X as i32)
                                + ((anon_103_GRIDSIZE as i32) * (anon_103_GRIDBLOCK_W as i32))),
                            ((anon_103_D_GRID_Y as i32)
                                + ((anon_103_GRIDSIZE as i32) * (anon_103_GRIDBLOCK_H as i32))),
                            0,
                        )
                    });
                    occupy = (unsafe { ObjectTypeClass::Occupy_List(&raw const (*curobj)) });
                    'loop__2: while (((*occupy) as i32) != (-1_i32)) {
                        cell = ((*occupy) as i32);
                        occupy.postfix_inc();
                        x = ((anon_103_D_GRID_X as i32)
                            + (((cell) % (64)) * (anon_103_GRIDBLOCK_W as i32)));
                        y = ((anon_103_D_GRID_Y as i32)
                            + (((cell) / (64)) * (anon_103_GRIDBLOCK_H as i32)));
                        (unsafe {
                            let _x1: i32 = x;
                            let _y1: i32 = y;
                            let _x2: i32 = (((x) + (anon_103_GRIDBLOCK_W as i32)) - (1));
                            let _y2: i32 = (((y) + (anon_103_GRIDBLOCK_H as i32)) - (1));
                            GraphicPageClass::Fill_Rect(
                                &raw mut (*(*LogicPage_28_get_mut())),
                                _x1,
                                _y1,
                                _x2,
                                _y2,
                                55,
                            )
                        });
                    }
                    y = 0;
                    'loop__3: while ((y) <= (anon_103_GRIDSIZE as i32)) {
                        'for_body: {
                            x = 0;
                            'loop__4: while ((x) <= (anon_103_GRIDSIZE as i32)) {
                                'for_body_2: {
                                    (unsafe {
                                        let _x1: i32 = ((anon_103_D_GRID_X as i32)
                                            + ((x) * (anon_103_GRIDBLOCK_W as i32)));
                                        let _x2: i32 = ((anon_103_D_GRID_X as i32)
                                            + ((x) * (anon_103_GRIDBLOCK_W as i32)));
                                        GraphicPageClass::Draw_Line(
                                            &raw mut (*(*LogicPage_28_get_mut())),
                                            _x1,
                                            (anon_103_D_GRID_Y as i32),
                                            _x2,
                                            ((anon_103_D_GRID_Y as i32)
                                                + ((anon_103_GRIDSIZE as i32)
                                                    * (anon_103_GRIDBLOCK_H as i32))),
                                            66,
                                        )
                                    });
                                }
                                x.postfix_inc();
                            }
                            (unsafe {
                                let _y1: i32 = ((anon_103_D_GRID_Y as i32)
                                    + ((y) * (anon_103_GRIDBLOCK_H as i32)));
                                let _y2: i32 = ((anon_103_D_GRID_Y as i32)
                                    + ((y) * (anon_103_GRIDBLOCK_H as i32)));
                                GraphicPageClass::Draw_Line(
                                    &raw mut (*(*LogicPage_28_get_mut())),
                                    (anon_103_D_GRID_X as i32),
                                    _y1,
                                    ((anon_103_D_GRID_X as i32)
                                        + ((anon_103_GRIDSIZE as i32)
                                            * (anon_103_GRIDBLOCK_W as i32))),
                                    _y2,
                                    66,
                                )
                            });
                        }
                        y.postfix_inc();
                    }
                    (unsafe {
                        Fancy_Text_Print_61(
                            (unsafe { ObjectTypeClass::Full_Name(&raw const (*curobj)) }),
                            (anon_102_D_PICTURE_CX as i32),
                            ((anon_102_D_PICTURE_Y as i32) + (anon_102_D_MARGIN as i32)),
                            (*CC_GREEN_30_get_mut()),
                            0,
                            (unsafe {
                                let _a: TextPrintType = (unsafe {
                                    let _a: TextPrintType = (unsafe {
                                        operator_bitor_15(
                                            (TextPrintType_TPF_CENTER_T as TextPrintType),
                                            TextPrintType_TPF_6PT_GRAD,
                                        )
                                    });
                                    operator_bitor_15(_a, TextPrintType_TPF_USE_GRAD_PAL)
                                });
                                operator_bitor_15(_a, TextPrintType_TPF_NOSHADOW)
                            }),
                        )
                    });
                }
                if ((display as i32) >= (RedrawType_REDRAW_BUTTONS as i32)) {
                    i = 0;
                    typeindex = 0;
                    'loop__5: while ((typeindex) < (9)) {
                        'for_body: {
                            i += (*this).NumType[(typeindex) as usize];
                            if (((*this).LastChoice) < (i)) {
                                break 'loop__5;
                            }
                        }
                        typeindex.postfix_inc();
                    }
                    (unsafe { GadgetClass::Turn_Off((&raw mut templatebtn) as *mut GadgetClass) });
                    (unsafe { GadgetClass::Turn_Off((&raw mut overlaybtn) as *mut GadgetClass) });
                    (unsafe { GadgetClass::Turn_Off((&raw mut smudgebtn) as *mut GadgetClass) });
                    (unsafe { GadgetClass::Turn_Off((&raw mut terrainbtn) as *mut GadgetClass) });
                    (unsafe { GadgetClass::Turn_Off((&raw mut unitbtn) as *mut GadgetClass) });
                    (unsafe { GadgetClass::Turn_Off((&raw mut infantrybtn) as *mut GadgetClass) });
                    (unsafe { GadgetClass::Turn_Off((&raw mut aircraftbtn) as *mut GadgetClass) });
                    (unsafe { GadgetClass::Turn_Off((&raw mut buildingbtn) as *mut GadgetClass) });
                    'switch: {
                        match { ((typeindex) + (anon_104_BUTTON_TEMPLATE as i32)) } {
                            __v if __v == (anon_104_BUTTON_TEMPLATE as i32) => {
                                (unsafe { GadgetClass::Turn_On((&raw mut templatebtn) as *mut GadgetClass) });
                                break 'switch;
                            }
                            __v if __v == (anon_104_BUTTON_OVERLAY as i32) => {
                                (unsafe { GadgetClass::Turn_On((&raw mut overlaybtn) as *mut GadgetClass) });
                                break 'switch;
                            }
                            __v if __v == (anon_104_BUTTON_SMUDGE as i32) => {
                                (unsafe { GadgetClass::Turn_On((&raw mut smudgebtn) as *mut GadgetClass) });
                                break 'switch;
                            }
                            __v if __v == (anon_104_BUTTON_TERRAIN as i32) => {
                                (unsafe { GadgetClass::Turn_On((&raw mut terrainbtn) as *mut GadgetClass) });
                                break 'switch;
                            }
                            __v if __v == (anon_104_BUTTON_UNIT as i32) => {
                                (unsafe { GadgetClass::Turn_On((&raw mut unitbtn) as *mut GadgetClass) });
                                break 'switch;
                            }
                            __v if __v == (anon_104_BUTTON_INFANTRY as i32) => {
                                (unsafe { GadgetClass::Turn_On((&raw mut infantrybtn) as *mut GadgetClass) });
                                break 'switch;
                            }
                            __v if __v == (anon_104_BUTTON_AIRCRAFT as i32) => {
                                (unsafe { GadgetClass::Turn_On((&raw mut aircraftbtn) as *mut GadgetClass) });
                                break 'switch;
                            }
                            __v if __v == (anon_104_BUTTON_BUILDING as i32) => {
                                (unsafe { GadgetClass::Turn_On((&raw mut buildingbtn) as *mut GadgetClass) });
                                break 'switch;
                            }
                            _ => {}
                        }
                    };
                }
                (unsafe { ControlClass::Draw_All(&raw mut (*commands)) });
                (unsafe { Show_Mouse_54() });
                display = RedrawType_REDRAW_NONE;
            }
            input = (unsafe { ControlClass::Input(&raw mut (*commands)) });
            'switch: {
                match { input } {
                    __v if __v == ((anon_104_BUTTON_GDI as i32) | (4096))
                        || __v == ((anon_104_BUTTON_NOD as i32) | (4096))
                        || __v == ((anon_104_BUTTON_NEUTRAL as i32) | (4096))
                        || __v == ((anon_104_BUTTON_MULTI1 as i32) | (4096))
                        || __v == ((anon_104_BUTTON_MULTI2 as i32) | (4096))
                        || __v == ((anon_104_BUTTON_MULTI3 as i32) | (4096))
                        || __v == ((anon_104_BUTTON_MULTI4 as i32) | (4096)) =>
                    {
                        house =
                            ((((input) & (!4096)) - (anon_104_BUTTON_GDI as i32)) as HousesType);
                        if !(unsafe { MapEditClass::Verify_House(this, house, curobj) }) {
                            (unsafe {
                                let _house: HousesType = (*this).LastHouse;
                                MapEditClass::Set_House_Buttons(
                                    this,
                                    _house,
                                    (commands as *mut GadgetClass),
                                    (anon_104_BUTTON_GDI as i32),
                                )
                            });
                            break 'switch;
                        }
                        (*this).LastHouse = house;
                        (unsafe {
                            let _house: HousesType = (*this).LastHouse;
                            MapEditClass::Set_House_Buttons(
                                this,
                                _house,
                                (commands as *mut GadgetClass),
                                (anon_104_BUTTON_GDI as i32),
                            )
                        });
                        display = RedrawType_REDRAW_OBJECT;
                        break 'switch;
                    }
                    __v if __v == (260) || __v == ((anon_104_BUTTON_NEXT as i32) | (4096)) => {
                        (*this).LastChoice.postfix_inc();
                        if (((*this).LastChoice) == ((*this).ObjCount)) {
                            (*this).LastChoice = 0;
                        }
                        curobj = (*this).Objects[((*this).LastChoice) as usize];
                        if !(unsafe {
                            let _house: HousesType = (*this).LastHouse;
                            MapEditClass::Verify_House(this, _house, curobj)
                        }) {
                            (*this).LastHouse = (unsafe {
                                let _curhouse: HousesType = (*this).LastHouse;
                                MapEditClass::Cycle_House(this, _curhouse, curobj)
                            });
                            (unsafe {
                                let _house: HousesType = (*this).LastHouse;
                                MapEditClass::Set_House_Buttons(
                                    this,
                                    _house,
                                    (commands as *mut GadgetClass),
                                    (anon_104_BUTTON_GDI as i32),
                                )
                            });
                        }
                        (unsafe { GadgetClass::Turn_Off((&raw mut nextbtn) as *mut GadgetClass) });
                        display = RedrawType_REDRAW_OBJECT;
                        break 'switch;
                    }
                    __v if __v == (259) || __v == ((anon_104_BUTTON_PREV as i32) | (4096)) => {
                        (*this).LastChoice.postfix_dec();
                        if (((*this).LastChoice) < (0)) {
                            (*this).LastChoice = (((*this).ObjCount) - (1));
                        }
                        curobj = (*this).Objects[((*this).LastChoice) as usize];
                        if !(unsafe {
                            let _house: HousesType = (*this).LastHouse;
                            MapEditClass::Verify_House(this, _house, curobj)
                        }) {
                            (*this).LastHouse = (unsafe {
                                let _curhouse: HousesType = (*this).LastHouse;
                                MapEditClass::Cycle_House(this, _curhouse, curobj)
                            });
                            (unsafe {
                                let _house: HousesType = (*this).LastHouse;
                                MapEditClass::Set_House_Buttons(
                                    this,
                                    _house,
                                    (commands as *mut GadgetClass),
                                    (anon_104_BUTTON_GDI as i32),
                                )
                            });
                        }
                        (unsafe { GadgetClass::Turn_Off((&raw mut prevbtn) as *mut GadgetClass) });
                        display = RedrawType_REDRAW_OBJECT;
                        break 'switch;
                    }
                    __v if __v == ((anon_104_BUTTON_TEMPLATE as i32) | (4096))
                        || __v == ((anon_104_BUTTON_OVERLAY as i32) | (4096))
                        || __v == ((anon_104_BUTTON_SMUDGE as i32) | (4096))
                        || __v == ((anon_104_BUTTON_TERRAIN as i32) | (4096))
                        || __v == ((anon_104_BUTTON_UNIT as i32) | (4096))
                        || __v == ((anon_104_BUTTON_INFANTRY as i32) | (4096))
                        || __v == ((anon_104_BUTTON_AIRCRAFT as i32) | (4096))
                        || __v == ((anon_104_BUTTON_BUILDING as i32) | (4096)) =>
                    {
                        typeindex = ((input) - ((anon_104_BUTTON_TEMPLATE as i32) | (4096)));
                        if (((*this).NumType[(typeindex) as usize]) == (0)) {
                            display = RedrawType_REDRAW_BUTTONS;
                            break 'switch;
                        }
                        (*this).LastChoice = (*this).TypeOffset[(typeindex) as usize];
                        curobj = (*this).Objects[((*this).LastChoice) as usize];
                        if !(unsafe {
                            let _house: HousesType = (*this).LastHouse;
                            MapEditClass::Verify_House(this, _house, curobj)
                        }) {
                            (*this).LastHouse = (unsafe {
                                let _curhouse: HousesType = (*this).LastHouse;
                                MapEditClass::Cycle_House(this, _curhouse, curobj)
                            });
                            (unsafe {
                                let _house: HousesType = (*this).LastHouse;
                                MapEditClass::Set_House_Buttons(
                                    this,
                                    _house,
                                    (commands as *mut GadgetClass),
                                    (anon_104_BUTTON_GDI as i32),
                                )
                            });
                        }
                        display = RedrawType_REDRAW_OBJECT;
                        break 'switch;
                    }
                    __v if __v == 262 => {
                        typeindex.postfix_inc();
                        if ((typeindex) == (9)) {
                            typeindex = 0;
                        }
                        (*this).LastChoice = (*this).TypeOffset[(typeindex) as usize];
                        curobj = (*this).Objects[((*this).LastChoice) as usize];
                        if !(unsafe {
                            let _house: HousesType = (*this).LastHouse;
                            MapEditClass::Verify_House(this, _house, curobj)
                        }) {
                            (*this).LastHouse = (unsafe {
                                let _curhouse: HousesType = (*this).LastHouse;
                                MapEditClass::Cycle_House(this, _curhouse, curobj)
                            });
                            (unsafe {
                                let _house: HousesType = (*this).LastHouse;
                                MapEditClass::Set_House_Buttons(
                                    this,
                                    _house,
                                    (commands as *mut GadgetClass),
                                    (anon_104_BUTTON_GDI as i32),
                                )
                            });
                        }
                        display = RedrawType_REDRAW_OBJECT;
                        break 'switch;
                    }
                    __v if __v == 261 => {
                        typeindex.postfix_dec();
                        if ((typeindex) < (0)) {
                            typeindex = ((9) - (1));
                        }
                        (*this).LastChoice = (*this).TypeOffset[(typeindex) as usize];
                        curobj = (*this).Objects[((*this).LastChoice) as usize];
                        if !(unsafe {
                            let _house: HousesType = (*this).LastHouse;
                            MapEditClass::Verify_House(this, _house, curobj)
                        }) {
                            (*this).LastHouse = (unsafe {
                                let _curhouse: HousesType = (*this).LastHouse;
                                MapEditClass::Cycle_House(this, _curhouse, curobj)
                            });
                            (unsafe {
                                let _house: HousesType = (*this).LastHouse;
                                MapEditClass::Set_House_Buttons(
                                    this,
                                    _house,
                                    (commands as *mut GadgetClass),
                                    (anon_104_BUTTON_GDI as i32),
                                )
                            });
                        }
                        display = RedrawType_REDRAW_OBJECT;
                        break 'switch;
                    }
                    __v if __v == 263 => {
                        (*this).LastChoice = 0;
                        curobj = (*this).Objects[((*this).LastChoice) as usize];
                        if !(unsafe {
                            let _house: HousesType = (*this).LastHouse;
                            MapEditClass::Verify_House(this, _house, curobj)
                        }) {
                            (*this).LastHouse = (unsafe {
                                let _curhouse: HousesType = (*this).LastHouse;
                                MapEditClass::Cycle_House(this, _curhouse, curobj)
                            });
                            (unsafe {
                                let _house: HousesType = (*this).LastHouse;
                                MapEditClass::Set_House_Buttons(
                                    this,
                                    _house,
                                    (commands as *mut GadgetClass),
                                    (anon_104_BUTTON_GDI as i32),
                                )
                            });
                        }
                        display = RedrawType_REDRAW_OBJECT;
                        break 'switch;
                    }
                    __v if __v == (257) || __v == ((anon_104_BUTTON_OK as i32) | (4096)) => {
                        cancel = false;
                        process = false;
                        break 'switch;
                    }
                    __v if __v == (258) || __v == ((anon_104_BUTTON_CANCEL as i32) | (4096)) => {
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
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_26_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
        if cancel {
            return (-1_i32);
        }
        return (0);
    }
pub unsafe fn Start_Placement(this: *mut Self) {
        let mut i: i32 = 0_i32;
        (unsafe { MapEditClass::Clear_List(this) });
        (unsafe { TemplateTypeClass::Prep_For_Add() });
        (unsafe { OverlayTypeClass::Prep_For_Add() });
        (unsafe { SmudgeTypeClass::Prep_For_Add() });
        (unsafe { TerrainTypeClass::Prep_For_Add() });
        (unsafe { UnitTypeClass::Prep_For_Add() });
        (unsafe { InfantryTypeClass::Prep_For_Add() });
        (unsafe { BuildingTypeClass::Prep_For_Add() });
        (*this).TypeOffset[(0) as usize] = 0;
        i = 1;
        'loop_: while ((i) < (9)) {
            'for_body: {
                (*this).TypeOffset[(i) as usize] = (((*this).TypeOffset[((i) - (1)) as usize])
                    + ((*this).NumType[((i) - (1)) as usize]));
            }
            i.postfix_inc();
        }
        if !((*this).BaseBuilding != 0) {
            if (((*this).LastChoice) >= ((*this).ObjCount)) {
                (*this).LastChoice = (((*this).ObjCount) - (1));
            }
            (*this).PendingObject = (*this).Objects[((*this).LastChoice) as usize];
            (*this).PendingHouse = (*this).LastHouse;
            (*this).PendingObjectPtr = (unsafe {
                let _house: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((*this).LastHouse as i32)) });
                ObjectTypeClass::Create_One_Of(&raw const (*(*this).PendingObject), _house)
            });
        } else {
            if (((*this).LastChoice) < ((*this).TypeOffset[(7) as usize])) {
                (*this).LastChoice = (*this).TypeOffset[(7) as usize];
            }
            if (((*this).LastChoice) >= ((*this).ObjCount)) {
                (*this).LastChoice = (((*this).ObjCount) - (1));
            }
            (*this).PendingObject = (*this).Objects[((*this).LastChoice) as usize];
            (*this).PendingHouse = {
                (*this).LastHouse = (*Base_22_get_mut()).House;
                (*this).LastHouse
            };
            (*this).PendingObjectPtr = (unsafe {
                let _house: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((*this).LastHouse as i32)) });
                ObjectTypeClass::Create_One_Of(&raw const (*(*this).PendingObject), _house)
            });
        }
        if !(!((*this).PendingObjectPtr).is_null()) {
            (unsafe {
                CCMessageBox::Process(
                    &mut <CCMessageBox>::default(),
                    c"No more objects of this type available.".as_ptr(),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*HiddenPage_26_get_mut()),
                )
            });
            (unsafe { Flag_To_Redraw_62(true) });
            (unsafe { MouseClass::Render(this as *mut MouseClass) });
            (*this).PendingObject = std::ptr::null();
            if ((*this).BaseBuilding != 0) {
                (unsafe { MapEditClass::Cancel_Base_Building(this) });
            };
            return;
        }
        (unsafe { MouseClass::Set_Cursor_Pos(this as *mut MouseClass) });
        (unsafe {
            let _shape: *const i16 =
                (unsafe { ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject)) });
            MouseClass::Set_Cursor_Shape(this as *mut MouseClass, _shape)
        });
    }
pub unsafe fn Place_Object(this: *mut Self) -> i32 {
        let mut template_cell: i32 = 0_i32;
        let mut obj_coord: i64 = 0_i64;
        let mut okflag: i32 = 0_i32;
        let mut occupy: *const i16 = std::ptr::null();
        let mut occupier: *mut ObjectClass = std::ptr::null_mut();
        let mut save_ttype: i32 = 0_i32;
        let mut save_ticon: u8 = 0_u8;
        let mut node: BaseNodeClass = std::mem::zeroed();
        if ((unsafe { ObjectTypeClass::What_Am_I(&raw const (*(*this).PendingObject)) })
            == (anon_16_RTTI_TEMPLATETYPE as i32))
        {
            okflag = (true as i32);
            occupy = (unsafe { ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject)) });
            'loop_: while (((*occupy) as i32) != (-1_i32)) {
                template_cell =
                    ((((*this).ZoneCell) + ((*this).ZoneOffset as i32)) + ((*occupy) as i32));
                if !(unsafe {
                    CellClass::Cell_Occupier(
                        &raw mut (*(unsafe {
                            MouseClass::operator_index(this as *mut MouseClass, template_cell)
                        })),
                    )
                })
                .is_null()
                {
                    occupier = (unsafe {
                        CellClass::Cell_Occupier(
                            &raw mut (*(unsafe {
                                MouseClass::operator_index(this as *mut MouseClass, template_cell)
                            })),
                        )
                    });
                    obj_coord = (*occupier).Coord;
                    (unsafe { ObjectClass::Mark(&raw mut (*occupier), 1) });
                    save_ttype =
                        (*(unsafe { MouseClass::operator_index(this as *mut MouseClass, template_cell) }))
                            .TType;
                    save_ticon =
                        (*(unsafe { MouseClass::operator_index(this as *mut MouseClass, template_cell) }))
                            .TIcon;
                    (*(unsafe { MouseClass::operator_index(this as *mut MouseClass, template_cell) }))
                        .TType = (*((*this).PendingObject as *mut TemplateTypeClass)).Type;
                    (*(unsafe { MouseClass::operator_index(this as *mut MouseClass, template_cell) }))
                        .TIcon = (((unsafe { Cell_X_4(((*occupy) as i32)) })
                        + ((unsafe { Cell_Y_5(((*occupy) as i32)) })
                            * ((*((*this).PendingObject as *mut TemplateTypeClass)).Width)))
                        as u8);
                    (unsafe {
                        CellClass::Recalc_Attributes(
                            &raw mut (*(unsafe {
                                MouseClass::operator_index(this as *mut MouseClass, template_cell)
                            })),
                        )
                    });
                    if ((unsafe {
                        ObjectClass::Can_Enter_Cell(
                            &raw mut (*occupier),
                            (unsafe { Coord_Cell_10(obj_coord) }),
                        )
                    }) != (0))
                    {
                        okflag = (false as i32);
                    }
                    (*(unsafe { MouseClass::operator_index(this as *mut MouseClass, template_cell) }))
                        .TType = save_ttype;
                    (*(unsafe { MouseClass::operator_index(this as *mut MouseClass, template_cell) }))
                        .TIcon = save_ticon;
                    (unsafe {
                        CellClass::Recalc_Attributes(
                            &raw mut (*(unsafe {
                                MouseClass::operator_index(this as *mut MouseClass, template_cell)
                            })),
                        )
                    });
                    (unsafe { ObjectClass::Mark(&raw mut (*occupier), 2) });
                }
                occupy.postfix_inc();
            }
            if (okflag != 0) {
                if (unsafe {
                    let _coord: i64 = (unsafe {
                        Cell_Coord_11((((*this).ZoneCell) + ((*this).ZoneOffset as i32)))
                    });
                    ObjectClass::Unlimbo(&raw mut (*(*this).PendingObjectPtr), _coord)
                }) {
                    occupy = (unsafe {
                        ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject))
                    });
                    'loop_: while (((*occupy) as i32) != (-1_i32)) {
                        template_cell = ((((*this).ZoneCell) + ((*this).ZoneOffset as i32))
                            + ((*occupy) as i32));
                        (*(unsafe {
                            MouseClass::operator_index(this as *mut MouseClass, template_cell)
                        }))
                        .Overlay = 0_u8;
                        (*(unsafe {
                            MouseClass::operator_index(this as *mut MouseClass, template_cell)
                        }))
                        .OverlayData = 0;
                        (*(unsafe {
                            MouseClass::operator_index(this as *mut MouseClass, template_cell)
                        }))
                        .Smudge = 0_u8;
                        (unsafe {
                            CellClass::Recalc_Attributes(
                                &raw mut (*(unsafe {
                                    MouseClass::operator_index(this as *mut MouseClass, template_cell)
                                })),
                            )
                        });
                        (unsafe {
                            CellClass::Wall_Update(
                                &raw mut (*(unsafe {
                                    MouseClass::operator_index(this as *mut MouseClass, template_cell)
                                })),
                            )
                        });
                        (unsafe {
                            CellClass::Concrete_Calc(
                                &raw mut (*(unsafe {
                                    MouseClass::operator_index(this as *mut MouseClass, template_cell)
                                })),
                            )
                        });
                        occupy.postfix_inc();
                    }
                    (*this).PendingObjectPtr = std::ptr::null_mut();
                    (*this).PendingObject = std::ptr::null();
                    (*this).PendingHouse = HousesType_HOUSE_NONE;
                    (unsafe { MouseClass::Set_Cursor_Shape(this as *mut MouseClass, std::ptr::null()) });
                    (*this).TotalValue = (unsafe { MouseClass::Overpass(this as *mut MouseClass) });
                    (unsafe { Flag_To_Redraw_62(false) });
                    return (0);
                }
                return (-1_i32);
            }
            return (-1_i32);
        }
        if ((unsafe { ObjectTypeClass::What_Am_I(&raw const (*(*this).PendingObject)) })
            == (anon_16_RTTI_INFANTRYTYPE as i32))
        {
            if (unsafe {
                Is_Spot_Free_68(
                    (unsafe {
                        Pixel_To_Coord_65(
                            (unsafe { Get_Mouse_X_66() }),
                            (unsafe { Get_Mouse_Y_67() }),
                        )
                    }),
                )
            }) {
                obj_coord = (unsafe {
                    Closest_Free_Spot_69(
                        (unsafe {
                            Pixel_To_Coord_65(
                                (unsafe { Get_Mouse_X_66() }),
                                (unsafe { Get_Mouse_Y_67() }),
                            )
                        }),
                    )
                });
            } else {
                obj_coord = Default::default();
            }
            if ((obj_coord) == 0) {
                return (-1_i32);
            }
            if (unsafe { ObjectClass::Unlimbo(&raw mut (*(*this).PendingObjectPtr), obj_coord) }) {
                (unsafe {
                    InfantryClass::Set_Occupy_Bit(
                        &raw mut (*((*this).PendingObjectPtr as *mut InfantryClass)),
                        obj_coord,
                    )
                });
                (*this).PendingObjectPtr = std::ptr::null_mut();
                (*this).PendingObject = std::ptr::null();
                (*this).PendingHouse = HousesType_HOUSE_NONE;
                (unsafe { MouseClass::Set_Cursor_Shape(this as *mut MouseClass, std::ptr::null()) });
                return (0);
            }
            return (-1_i32);
        }
        if (unsafe {
            let _coord: i64 =
                (unsafe { Cell_Coord_11((((*this).ZoneCell) + ((*this).ZoneOffset as i32))) });
            ObjectClass::Unlimbo(&raw mut (*(*this).PendingObjectPtr), _coord)
        }) {
            if ((unsafe { ObjectTypeClass::What_Am_I(&raw const (*(*this).PendingObject)) })
                == (anon_16_RTTI_OVERLAYTYPE as i32))
                && ((*((*this).PendingObject as *mut OverlayTypeClass)).IsTiberium)
            {
                (*this).TotalValue = (unsafe { MouseClass::Overpass(this as *mut MouseClass) });
                (unsafe { Flag_To_Redraw_62(false) });
            }
            if ((*this).BaseBuilding != 0)
                && ((unsafe { ObjectTypeClass::What_Am_I(&raw const (*(*this).PendingObject)) })
                    == (anon_16_RTTI_BUILDINGTYPE as i32))
            {
                node.Type = (*((*this).PendingObject as *mut BuildingTypeClass)).Type;
                node.Coord = (*(*this).PendingObjectPtr).Coord;
                (unsafe {
                    DynamicVectorClass_BaseNodeClass_::Add(
                        &raw mut (*Base_22_get_mut()).Nodes,
                        &node,
                    )
                });
            }
            (*this).PendingObjectPtr = std::ptr::null_mut();
            (*this).PendingObject = std::ptr::null();
            (*this).PendingHouse = HousesType_HOUSE_NONE;
            (unsafe { MouseClass::Set_Cursor_Shape(this as *mut MouseClass, std::ptr::null()) });
            return (0);
        }
        return (-1_i32);
    }
pub unsafe fn Cancel_Placement(this: *mut Self) {
        {
            let mut __p = (*this).PendingObjectPtr;
            if !__p.is_null() {
                
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).PendingObject = std::ptr::null();
        (*this).PendingObjectPtr = std::ptr::null_mut();
        (*this).PendingHouse = HousesType_HOUSE_NONE;
        (unsafe { MouseClass::Set_Cursor_Shape(this as *mut MouseClass, std::ptr::null()) });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_26_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
    }
pub unsafe fn Place_Next(this: *mut Self) {
        {
            let mut __p = (*this).PendingObjectPtr;
            if !__p.is_null() {
                
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).PendingObjectPtr = std::ptr::null_mut();
        (*this).PendingObject = std::ptr::null();
        'loop_: while !(!((*this).PendingObjectPtr).is_null()) {
            (*this).LastChoice.postfix_inc();
            if (((*this).LastChoice) == ((*this).ObjCount)) {
                if !((*this).BaseBuilding != 0) {
                    (*this).LastChoice = 0;
                } else {
                    (*this).LastChoice = (*this).TypeOffset[(7) as usize];
                }
            }
            if !(unsafe {
                let _house: HousesType = (*this).LastHouse;
                let _objtype: *const ObjectTypeClass =
                    (*this).Objects[((*this).LastChoice) as usize];
                MapEditClass::Verify_House(this, _house, _objtype)
            }) {
                if !((*this).BaseBuilding != 0) {
                    (*this).LastHouse = (unsafe {
                        let _curhouse: HousesType = (*this).LastHouse;
                        let _objtype: *const ObjectTypeClass =
                            (*this).Objects[((*this).LastChoice) as usize];
                        MapEditClass::Cycle_House(this, _curhouse, _objtype)
                    });
                } else {
                    continue 'loop_;
                }
            }
            (*this).PendingObject = (*this).Objects[((*this).LastChoice) as usize];
            (*this).PendingHouse = (*this).LastHouse;
            (*this).PendingObjectPtr = (unsafe {
                let _house: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((*this).PendingHouse as i32)) });
                ObjectTypeClass::Create_One_Of(&raw const (*(*this).PendingObject), _house)
            });
            if !(!((*this).PendingObjectPtr).is_null()) {
                (*this).PendingObject = std::ptr::null();
            }
        }
        (unsafe { MouseClass::Set_Cursor_Pos(this as *mut MouseClass) });
        (unsafe { MouseClass::Set_Cursor_Shape(this as *mut MouseClass, std::ptr::null()) });
        (unsafe {
            let _shape: *const i16 =
                (unsafe { ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject)) });
            MouseClass::Set_Cursor_Shape(this as *mut MouseClass, _shape)
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_26_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
    }
pub unsafe fn Place_Prev(this: *mut Self) {
        {
            let mut __p = (*this).PendingObjectPtr;
            if !__p.is_null() {
                
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).PendingObjectPtr = std::ptr::null_mut();
        (*this).PendingObject = std::ptr::null();
        'loop_: while !(!((*this).PendingObjectPtr).is_null()) {
            (*this).LastChoice.postfix_dec();
            if !((*this).BaseBuilding != 0) {
                if (((*this).LastChoice) < (0)) {
                    (*this).LastChoice = (((*this).ObjCount) - (1));
                }
            } else {
                if (((*this).LastChoice) < ((*this).TypeOffset[(7) as usize])) {
                    (*this).LastChoice = (((*this).ObjCount) - (1));
                }
            }
            if !(unsafe {
                let _house: HousesType = (*this).LastHouse;
                let _objtype: *const ObjectTypeClass =
                    (*this).Objects[((*this).LastChoice) as usize];
                MapEditClass::Verify_House(this, _house, _objtype)
            }) {
                if !((*this).BaseBuilding != 0) {
                    (*this).LastHouse = (unsafe {
                        let _curhouse: HousesType = (*this).LastHouse;
                        let _objtype: *const ObjectTypeClass =
                            (*this).Objects[((*this).LastChoice) as usize];
                        MapEditClass::Cycle_House(this, _curhouse, _objtype)
                    });
                } else {
                    continue 'loop_;
                }
            }
            (*this).PendingObject = (*this).Objects[((*this).LastChoice) as usize];
            (*this).PendingHouse = (*this).LastHouse;
            (*this).PendingObjectPtr = (unsafe {
                let _house: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((*this).PendingHouse as i32)) });
                ObjectTypeClass::Create_One_Of(&raw const (*(*this).PendingObject), _house)
            });
            if !(!((*this).PendingObjectPtr).is_null()) {
                (*this).PendingObject = std::ptr::null();
            }
        }
        (unsafe { MouseClass::Set_Cursor_Pos(this as *mut MouseClass) });
        (unsafe { MouseClass::Set_Cursor_Shape(this as *mut MouseClass, std::ptr::null()) });
        (unsafe {
            let _shape: *const i16 =
                (unsafe { ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject)) });
            MouseClass::Set_Cursor_Shape(this as *mut MouseClass, _shape)
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_26_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
    }
pub unsafe fn Place_Next_Category(this: *mut Self) {
        let mut i: i32 = 0_i32;
        if ((*this).BaseBuilding != 0) {
            return;
        }
        {
            let mut __p = (*this).PendingObjectPtr;
            if !__p.is_null() {
                
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).PendingObjectPtr = std::ptr::null_mut();
        (*this).PendingObject = std::ptr::null();
        i = (*this).LastChoice;
        'loop_: while ((unsafe {
            ObjectTypeClass::What_Am_I(&raw const (*(*this).Objects[(i) as usize]))
        }) == (unsafe {
            ObjectTypeClass::What_Am_I(&raw const (*(*this).Objects[((*this).LastChoice) as usize]))
        })) {
            i.postfix_inc();
            if ((i) == ((*this).ObjCount)) {
                i = 0;
            }
        }
        (*this).LastChoice = i;
        'loop_: while !(!((*this).PendingObjectPtr).is_null()) {
            if !(unsafe {
                let _house: HousesType = (*this).LastHouse;
                let _objtype: *const ObjectTypeClass =
                    (*this).Objects[((*this).LastChoice) as usize];
                MapEditClass::Verify_House(this, _house, _objtype)
            }) {
                (*this).LastHouse = (unsafe {
                    let _curhouse: HousesType = (*this).LastHouse;
                    let _objtype: *const ObjectTypeClass =
                        (*this).Objects[((*this).LastChoice) as usize];
                    MapEditClass::Cycle_House(this, _curhouse, _objtype)
                });
            }
            (*this).PendingObject = (*this).Objects[((*this).LastChoice) as usize];
            (*this).PendingHouse = (*this).LastHouse;
            (*this).PendingObjectPtr = (unsafe {
                let _house: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((*this).PendingHouse as i32)) });
                ObjectTypeClass::Create_One_Of(&raw const (*(*this).PendingObject), _house)
            });
            if !(!((*this).PendingObjectPtr).is_null()) {
                (*this).PendingObject = std::ptr::null();
                (*this).LastChoice.postfix_inc();
                if (((*this).LastChoice) == ((*this).ObjCount)) {
                    (*this).LastChoice = 0;
                }
            }
        }
        (unsafe { MouseClass::Set_Cursor_Pos(this as *mut MouseClass) });
        (unsafe { MouseClass::Set_Cursor_Shape(this as *mut MouseClass, std::ptr::null()) });
        (unsafe {
            let _shape: *const i16 =
                (unsafe { ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject)) });
            MouseClass::Set_Cursor_Shape(this as *mut MouseClass, _shape)
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_26_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
    }
pub unsafe fn Place_Prev_Category(this: *mut Self) {
        let mut i: i32 = 0_i32;
        if ((*this).BaseBuilding != 0) {
            return;
        }
        {
            let mut __p = (*this).PendingObjectPtr;
            if !__p.is_null() {
                
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).PendingObjectPtr = std::ptr::null_mut();
        (*this).PendingObject = std::ptr::null();
        i = (*this).LastChoice;
        'loop_: while ((unsafe {
            ObjectTypeClass::What_Am_I(&raw const (*(*this).Objects[(i) as usize]))
        }) == (unsafe {
            ObjectTypeClass::What_Am_I(&raw const (*(*this).Objects[((*this).LastChoice) as usize]))
        })) {
            i.postfix_dec();
            if ((i) < (0)) {
                i = (((*this).ObjCount) - (1));
            }
        }
        (*this).LastChoice = i;
        'loop_: while ((unsafe {
            ObjectTypeClass::What_Am_I(&raw const (*(*this).Objects[(i) as usize]))
        }) == (unsafe {
            ObjectTypeClass::What_Am_I(&raw const (*(*this).Objects[((*this).LastChoice) as usize]))
        })) {
            (*this).LastChoice = i;
            i.postfix_dec();
            if ((i) < (0)) {
                i = (((*this).ObjCount) - (1));
            }
        }
        'loop_: while !(!((*this).PendingObjectPtr).is_null()) {
            if !(unsafe {
                let _house: HousesType = (*this).LastHouse;
                let _objtype: *const ObjectTypeClass =
                    (*this).Objects[((*this).LastChoice) as usize];
                MapEditClass::Verify_House(this, _house, _objtype)
            }) {
                (*this).LastHouse = (unsafe {
                    let _curhouse: HousesType = (*this).LastHouse;
                    let _objtype: *const ObjectTypeClass =
                        (*this).Objects[((*this).LastChoice) as usize];
                    MapEditClass::Cycle_House(this, _curhouse, _objtype)
                });
            }
            (*this).PendingObject = (*this).Objects[((*this).LastChoice) as usize];
            (*this).PendingHouse = (*this).LastHouse;
            (*this).PendingObjectPtr = (unsafe {
                let _house: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((*this).PendingHouse as i32)) });
                ObjectTypeClass::Create_One_Of(&raw const (*(*this).PendingObject), _house)
            });
            if !(!((*this).PendingObjectPtr).is_null()) {
                (*this).PendingObject = std::ptr::null();
                (*this).LastChoice.postfix_dec();
                if (((*this).LastChoice) < (0)) {
                    (*this).LastChoice = (((*this).ObjCount) - (1));
                }
            }
        }
        (unsafe { MouseClass::Set_Cursor_Pos(this as *mut MouseClass) });
        (unsafe { MouseClass::Set_Cursor_Shape(this as *mut MouseClass, std::ptr::null()) });
        (unsafe {
            let _shape: *const i16 =
                (unsafe { ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject)) });
            MouseClass::Set_Cursor_Shape(this as *mut MouseClass, _shape)
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_26_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
    }
pub unsafe fn Place_Home(this: *mut Self) {
        {
            let mut __p = (*this).PendingObjectPtr;
            if !__p.is_null() {
                
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).PendingObjectPtr = std::ptr::null_mut();
        (*this).PendingObject = std::ptr::null();
        if ((*this).BaseBuilding != 0) {
            return;
        }
        (*this).LastChoice = 0;
        'loop_: while !(!((*this).PendingObjectPtr).is_null()) {
            if !(unsafe {
                let _house: HousesType = (*this).LastHouse;
                let _objtype: *const ObjectTypeClass =
                    (*this).Objects[((*this).LastChoice) as usize];
                MapEditClass::Verify_House(this, _house, _objtype)
            }) {
                (*this).LastHouse = (unsafe {
                    let _curhouse: HousesType = (*this).LastHouse;
                    let _objtype: *const ObjectTypeClass =
                        (*this).Objects[((*this).LastChoice) as usize];
                    MapEditClass::Cycle_House(this, _curhouse, _objtype)
                });
            }
            (*this).PendingObject = (*this).Objects[((*this).LastChoice) as usize];
            (*this).PendingHouse = (*this).LastHouse;
            (*this).PendingObjectPtr = (unsafe {
                let _house: *mut HouseClass =
                    (unsafe { HouseClass::As_Pointer(((*this).PendingHouse as i32)) });
                ObjectTypeClass::Create_One_Of(&raw const (*(*this).PendingObject), _house)
            });
            if !(!((*this).PendingObjectPtr).is_null()) {
                (*this).PendingObject = std::ptr::null();
                (*this).LastChoice.postfix_inc();
                if (((*this).LastChoice) == ((*this).ObjCount)) {
                    (*this).LastChoice = 0;
                }
            }
        }
        (unsafe { MouseClass::Set_Cursor_Pos(this as *mut MouseClass) });
        (unsafe { MouseClass::Set_Cursor_Shape(this as *mut MouseClass, std::ptr::null()) });
        (unsafe {
            let _shape: *const i16 =
                (unsafe { ObjectTypeClass::Occupy_List(&raw const (*(*this).PendingObject)) });
            MouseClass::Set_Cursor_Shape(this as *mut MouseClass, _shape)
        });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_26_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
        (unsafe { MouseClass::Render(this as *mut MouseClass) });
    }
pub unsafe fn Toggle_House(this: *mut Self) {
        let mut tp: *mut TechnoClass = std::ptr::null_mut();
        if ((*this).BaseBuilding != 0) {
            return;
        }
        if !(unsafe {
            ObjectClass::Is_Techno(&raw const (*((*this).PendingObjectPtr).cast_const()))
        }) {
            return;
        }
        (*this).LastHouse = (unsafe {
            let _curhouse: HousesType = (unsafe {
                ObjectClass::Owner(&raw const (*((*this).PendingObjectPtr).cast_const()))
            });
            let _objtype: *const ObjectTypeClass = (*this).PendingObject;
            MapEditClass::Cycle_House(this, _curhouse, _objtype)
        });
        tp = ((*this).PendingObjectPtr as *mut TechnoClass);
        (*tp).House = (unsafe { HouseClass::As_Pointer(((*this).LastHouse as i32)) });
        (*this).PendingHouse = (*this).LastHouse;
    }
pub unsafe fn Set_House_Buttons(
        this: *mut Self,
        mut house: HousesType,
        mut btnlist: *mut GadgetClass,
        mut base_id: i32,
    ) {
        let mut h: HousesType = (0 as c_char);
        let mut id: i32 = 0_i32;
        let mut btn: *mut TextButtonClass = std::ptr::null_mut();
        h = HousesType_HOUSE_FIRST;
        'loop_: while ((h as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                id = ((h as i32) + (base_id));
                btn = ((unsafe { GadgetClass::Extract_Gadget(&raw mut (*btnlist), id) })
                    as *mut TextButtonClass);
                if !(btn).is_null() {
                    if ((h as i32) == (house as i32)) {
                        (unsafe { GadgetClass::Turn_On((&raw mut (*btn)) as *mut GadgetClass) });
                    } else {
                        (unsafe { GadgetClass::Turn_Off((&raw mut (*btn)) as *mut GadgetClass) });
                    }
                }
            }
            (unsafe {
                let _h: *mut HousesType = &mut h;
                operator_post_inc_13(_h, 0)
            });
        }
    }
pub unsafe fn Start_Trigger_Placement(this: *mut Self) {
        (unsafe { Set_Default_Mouse_70(1) });
        (unsafe { Override_Mouse_Shape_71(1) });
    }
pub unsafe fn Stop_Trigger_Placement(this: *mut Self) {
        (*this).CurTrigger = std::ptr::null_mut();
        (unsafe { Set_Default_Mouse_70(0) });
        (unsafe { Override_Mouse_Shape_71(0) });
    }
pub unsafe fn Place_Trigger(this: *mut Self) {
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut cell: i32 = 0_i32;
        x = (*(*_Kbd_29_get_mut())).MouseQX;
        y = (*(*_Kbd_29_get_mut())).MouseQY;
        cell = (unsafe { Click_Cell_Calc_63(x, y) });
        x = (((x) - ((*this).TacPixelX)) % (24));
        y = (((y) - ((*this).TacPixelY)) % (24));
        object = (unsafe { Cell_Object_64(cell, x, y) });
        if (!(object).is_null())
            && (unsafe { TriggerClass::Event_Need_Object((*(*this).CurTrigger).Event) })
        {
            (*object).Trigger = (*this).CurTrigger;
        } else {
            if (((*(*this).CurTrigger).Event) <= (1000)) {
                (*(unsafe {
                    MapClass::operator_index(
                        &raw mut (*Map_36_get_mut()),
                        cell,
                    )
                }))
                .IsTrigger = 1;
                (*CellTriggers_21_get_mut())
                    [(cell) as usize] = (*this).CurTrigger;
            }
        }
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_26_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
    }
pub unsafe fn Start_Base_Building(this: *mut Self) {
        (unsafe { MapEditClass::Build_Base_To(this, 100) });
        (*this).BaseBuilding = 1_u32;
        (unsafe { MapEditClass::Start_Placement(this) });
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_26_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
    }
pub unsafe fn Cancel_Base_Building(this: *mut Self) {
        (unsafe {
            let _percent: i32 = (*this).BasePercent;
            MapEditClass::Build_Base_To(this, _percent)
        });
        (unsafe { MapEditClass::Cancel_Placement(this) });
        (*this).BaseBuilding = 0_u32;
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HiddenPage_26_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw_62(true) });
    }
pub unsafe fn Build_Base_To(this: *mut Self, mut percent: i32) {
        let mut i: i32 = 0_i32;
        let mut num_buildings: i32 = 0_i32;
        let mut objtype: *const BuildingTypeClass = std::ptr::null();
        let mut obj: *mut BuildingClass = std::ptr::null_mut();
        i = 0;
        'loop_: while ((i)
            < (unsafe {
                DynamicVectorClass_BaseNodeClass_::Count(
                    &raw const (*Base_22_get_mut()).Nodes,
                )
            }))
        {
            'for_body: {
                if (unsafe {
                    BaseClass::Is_Built(
                        &raw mut (*Base_22_get_mut()),
                        i,
                    )
                }) {
                    obj = (unsafe {
                        BaseClass::Get_Building(
                            &raw mut (*Base_22_get_mut()),
                            i,
                        )
                    });
                    {
                        let mut __p = obj;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                }
            }
            i.postfix_inc();
        }
        num_buildings = (((unsafe {
            DynamicVectorClass_BaseNodeClass_::Count(
                &raw const (*Base_22_get_mut()).Nodes,
            )
        }) * (percent))
            / (100));
        i = 0;
        'loop_: while ((i) < (num_buildings)) {
            'for_body: {
                objtype = (unsafe {
                    BuildingTypeClass::As_Reference(
                        (*(unsafe {
                            DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                &raw mut (*Base_22_get_mut())
                                    .Nodes,
                                i,
                            )
                        }))
                        .Type,
                    )
                })
                .cast_const();
                obj = ((unsafe {
                    ObjectTypeClass::Create_One_Of(
                        (&raw const (*objtype) as *const ObjectTypeClass),
                        (unsafe {
                            HouseClass::As_Pointer(
                                ((*Base_22_get_mut()).House
                                    as i32),
                            )
                        }),
                    )
                }) as *mut BuildingClass);
                if !(unsafe {
                    ObjectClass::Unlimbo(
                        (&raw mut (*obj) as *mut ObjectClass),
                        (*(unsafe {
                            DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                &raw mut (*Base_22_get_mut())
                                    .Nodes,
                                i,
                            )
                        }))
                        .Coord,
                    )
                }) {
                    {
                        let mut __p = obj;
                        if !__p.is_null() {
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    (unsafe {
                        CCMessageBox::Process(
                            &mut <CCMessageBox>::default(),
                            c"Unable to build base!".as_ptr(),
                        )
                    });
                    return;
                }
            }
            i.postfix_inc();
        }
    }
}

impl CCMessageBox {
    pub unsafe fn Process(this: *mut Self, mut text: *const c_char) -> i32 {
        (*record_25_get_mut())
            .WWMessageBoxCalls
            .postfix_inc();
        (unsafe {
            let _dst: *mut c_char =
                (*record_25_get_mut())
                    .LastMessageBoxText
                    .as_mut_ptr();
            let _size: i32 = (::std::mem::size_of::<[c_char; 64]>() as i32);
            copy_str_49(_dst, text, _size)
        });
        return (0);
    }
}
pub unsafe fn CNC_MAPEDPLC_TD_Record_Get() -> *mut MapedplcTdStubRecord {
    return (&raw mut (*record_25_get_mut())
        as *mut MapedplcTdStubRecord);
}
pub unsafe fn CNC_MAPEDPLC_TD_Record_Reset() {
    {
        let mut byte_0 = ((&raw mut (*record_25_get_mut())
            as *mut MapedplcTdStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapedplcTdStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_25_get_mut())
            as *mut MapedplcTdStubRecord) as *mut c_void)
    };
    {
        let mut byte_0 = ((*ObjectTable_38_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TemplateTypeClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*ObjectTable_38_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*ObjectTable_38_get_mut())[(i) as usize]
                    .TemplateIdx = i;
                {
                    let mut k: i32 = 0;
                    'loop__6: while ((k) < (16)) {
                        'for_body_3: {
                            (*ObjectTable_38_get_mut())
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
        let mut byte_0 = ((*BldgRefTable_39_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[BuildingTypeClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*BldgRefTable_39_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*BldgRefTable_39_get_mut())[(i) as usize]
                    .TemplateIdx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut byte_0 = ((*PooledObjects_40_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[ObjectClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*PooledObjects_40_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*PooledObjects_40_get_mut())[(i) as usize]
                    .Idx = i;
                (*PooledObjects_40_get_mut())[(i) as usize]
                    .TemplateIdx = i;
                (*PooledObjects_40_get_mut())[(i) as usize]
                    .UnlimboResult = 1;
            }
            i.postfix_inc();
        }
    }
    {
        let mut byte_0 = ((*HouseTable_41_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTable_41_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (*HouseTable_41_get_mut())[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut byte_0 =
            ((&raw mut (*KeyboardInstance_42_get_mut())
                as *mut KeyboardClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*KeyboardInstance_42_get_mut())
            as *mut KeyboardClass) as *mut c_void)
    };
    {
        let mut byte_0 = ((*CellTable_20_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[CellClass; 256]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*CellTable_20_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*Base_22_get_mut())
            as *mut BaseClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<BaseClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Base_22_get_mut()) as *mut BaseClass)
            as *mut c_void)
    };
    (*Base_22_get_mut()).House = HousesType_HOUSE_NONE;
    {
        let mut byte_0 = ((*BaseBuiltTable_47_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[i32; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*BaseBuiltTable_47_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*Scen_23_get_mut()).Percent = 100;
    {
        let mut byte_0 = ((*TriggerTable_19_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TriggerClass; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TriggerTable_19_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*TriggerTable_19_get_mut())[(i) as usize]
                    .Idx = i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut byte_0 = ((*GadgetTable_24_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[GadgetClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*GadgetTable_24_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*HouseTypeTable_18_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseTypeClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTypeTable_18_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (unsafe {
                    cnc_snprintf(
                        (*HouseTypeTable_18_get_mut())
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
    (*SchemeInstance_45_get_mut()).Bright = 55;
    (*SchemeInstance_45_get_mut()).Shadow = 77;
    (*ObjectCursor_46_get_mut()) = 0;
    (*ScenarioInit_32_get_mut()) = 0;
    (*PlayerPtr_17_get_mut()) = std::ptr::null_mut();
    (*ScenPlayer_14_get_mut()) =
        ScenarioPlayerType_SCEN_PLAYER_GDI;
    (*AllSurfaces_31_get_mut()).SurfacesRestored = false;
    {
        let mut byte_0 = ((*CellTriggers_21_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[*mut TriggerClass; 1024]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*CellTriggers_21_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*GreenSchemeInstance_48_get_mut()).Bright = 55;
    (*GreenSchemeInstance_48_get_mut()).Shadow = 77;
    (*WinW_34_get_mut()) = 152;
    (*WinH_35_get_mut()) = 105;
    {
        let mut byte_0 = ((*WindowList_33_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 4]; 4]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*WindowList_33_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    if !(*ActiveEditor_37_get_mut()).is_null() {
        (*(*ActiveEditor_37_get_mut())).ObjCount = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*(*ActiveEditor_37_get_mut())).Objects
                        [(i) as usize] = std::ptr::null();
                }
                i.postfix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (9)) {
                'for_body: {
                    (*(*ActiveEditor_37_get_mut())).NumType
                        [(i) as usize] = {
                        (*(*ActiveEditor_37_get_mut()))
                            .TypeOffset[(i) as usize] = 0;
                        (*(*ActiveEditor_37_get_mut()))
                            .TypeOffset[(i) as usize]
                    };
                }
                i.postfix_inc();
            }
        }
    }
}
pub unsafe fn CNC_MAPEDPLC_TD_TypeCount_Set(mut category: i32, mut count: i32) {
    if ((category) >= (0)) && ((category) < (9)) {
        (*record_25_get_mut()).TypeCounts
            [(category) as usize] = count;
    }
}
pub unsafe fn CNC_MAPEDPLC_TD_Object_Set(mut idx: i32, mut field: i32, mut value: i64) {
    if ((idx) < (0)) || ((idx) >= (64)) {
        return;
    }
    let mut o: *mut TemplateTypeClass =
        (&mut (*ObjectTable_38_get_mut())[(idx) as usize]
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
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDPLC_TD_Object_Occupy_Set(mut idx: i32, mut pos: i32, mut value: i64) {
    if ((((idx) < (0)) || ((idx) >= (64))) || ((pos) < (0))) || ((pos) >= (16)) {
        return;
    }
    (*ObjectTable_38_get_mut())[(idx) as usize].Occupy
        [(pos) as usize] = (value as i16);
}
pub unsafe fn CNC_MAPEDPLC_TD_Object_Name_Set(mut idx: i32, mut name: *const c_char) {
    if ((idx) < (0)) || ((idx) >= (64)) {
        return;
    }
    (unsafe {
        let _dst: *mut c_char =
            (*ObjectTable_38_get_mut())[(idx) as usize]
                .FullNameBuf
                .as_mut_ptr();
        let _size: i32 = (::std::mem::size_of::<[c_char; 32]>() as i32);
        copy_str_49(_dst, name, _size)
    });
}
pub unsafe fn CNC_MAPEDPLC_TD_Input_Set(mut pos: i32, mut key: i32) {
    if ((pos) < (0)) || ((pos) >= (32)) {
        return;
    }
    (*record_25_get_mut()).InputQueue[(pos) as usize] = key;
    if (((pos) + (1)) > ((*record_25_get_mut()).InputLen)) {
        (*record_25_get_mut()).InputLen = ((pos) + (1));
    }
}
pub unsafe fn CNC_MAPEDPLC_TD_ListIndex_Set(mut idx: i32) {
    (*record_25_get_mut()).ListCurrentIndex = idx;
}
pub unsafe fn CNC_MAPEDPLC_TD_Cell_Set(mut cell: i32, mut field: i32, mut value: i64) {
    if ((cell) < (0)) || ((cell) >= (256)) {
        return;
    }
    let mut c: *mut CellClass = (&mut (*CellTable_20_get_mut())
        [(cell) as usize] as *mut CellClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*c).Occupier = if (((value) >= (0_i64)) && ((value) < (8_i64))) {
                    (&mut (*PooledObjects_40_get_mut())
                        [(value) as usize] as *mut ObjectClass)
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
                (*c).Trigger = if (((value) >= (0_i64)) && ((value) < (8_i64))) {
                    (&mut (*TriggerTable_19_get_mut())
                        [(value) as usize] as *mut TriggerClass)
                } else {
                    std::ptr::null_mut()
                };
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDPLC_TD_Pooled_Set(mut idx: i32, mut field: i32, mut value: i64) {
    if ((idx) < (0)) || ((idx) >= (8)) {
        return;
    }
    let mut o: *mut ObjectClass =
        (&mut (*PooledObjects_40_get_mut())[(idx) as usize]
            as *mut ObjectClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*o).IsTechnoFlag = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 1 => {
                (*o).Coord = value;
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
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDPLC_TD_BaseNode_Set(mut pos: i32, mut type_: i32, mut cell: i64) {
    (unsafe {
        let mut _object: BaseNodeClass = std::mem::zeroed();
        BaseNodeClass::construct_1(&raw mut _object, type_, cell);
        DynamicVectorClass_BaseNodeClass_::Add(
            &raw mut (*Base_22_get_mut()).Nodes,
            &mut _object,
        )
    });
}
pub unsafe fn CNC_MAPEDPLC_TD_BaseHouse_Set(mut house: i32) {
    (*Base_22_get_mut()).House = ((house) as HousesType);
}
pub unsafe fn CNC_MAPEDPLC_TD_BaseBuilt_Set(mut pos: i32, mut built: i32) {
    if ((pos) >= (0)) && ((pos) < (16)) {
        (*BaseBuiltTable_47_get_mut())[(pos) as usize] = built;
    }
}
pub unsafe fn CNC_MAPEDPLC_TD_ScenPercent_Set(mut percent: i32) {
    (*Scen_23_get_mut()).Percent = percent;
}
pub unsafe fn CNC_MAPEDPLC_TD_VerifyHouse_Set(mut result: i32) {
    (*record_25_get_mut()).VerifyHouseResult = result;
}
pub unsafe fn CNC_MAPEDPLC_TD_CycleHouse_Set(mut result: i32) {
    (*record_25_get_mut()).CycleHouseResult = result;
}
pub unsafe fn CNC_MAPEDPLC_TD_HouseNull_Set(mut value: i32) {
    (*record_25_get_mut()).HouseNull = value;
}
pub unsafe fn CNC_MAPEDPLC_TD_CanEnter_Set(mut result: i32) {
    (*record_25_get_mut()).CanEnterResult = result;
}
pub unsafe fn CNC_MAPEDPLC_TD_SpotFree_Set(mut result: i32) {
    (*record_25_get_mut()).SpotFreeResult = result;
}
pub unsafe fn CNC_MAPEDPLC_TD_ClosestSpot_Set(mut coord: i64) {
    (*record_25_get_mut()).ClosestSpot = coord;
}
pub unsafe fn CNC_MAPEDPLC_TD_PixelCoord_Set(mut coord: i64) {
    (*record_25_get_mut()).PixelCoord = coord;
}
pub unsafe fn CNC_MAPEDPLC_TD_CellObject_Set(mut idx: i32) {
    (*record_25_get_mut()).CellObjectIdx = idx;
}
pub unsafe fn CNC_MAPEDPLC_TD_ClickCell_Set(mut cell: i32) {
    (*record_25_get_mut()).ClickCell = cell;
}
pub unsafe fn CNC_MAPEDPLC_TD_Mouse_Set(mut x: i32, mut y: i32) {
    (*KeyboardInstance_42_get_mut()).MouseQX = x;
    (*KeyboardInstance_42_get_mut()).MouseQY = y;
}
pub unsafe fn CNC_MAPEDPLC_TD_FindOrMake_Set(mut is_null: i32) {
    (*record_25_get_mut()).FindOrMakeNull = is_null;
}
pub unsafe fn CNC_MAPEDPLC_TD_Trigger_Set(mut idx: i32, mut attaches: i32) {
    if ((idx) >= (0)) && ((idx) < (8)) {
        (*TriggerTable_19_get_mut())[(idx) as usize]
            .Attaches = attaches;
        (*TriggerTable_19_get_mut())[(idx) as usize].Event =
            attaches;
    }
}
pub unsafe fn CNC_MAPEDPLC_TD_CurTrigger_Set(mut idx: i32) {
    if !(*ActiveEditor_37_get_mut()).is_null() {
        (*(*ActiveEditor_37_get_mut())).CurTrigger =
            if (((idx) >= (0)) && ((idx) < (8))) {
                (&mut (*TriggerTable_19_get_mut())
                    [(idx) as usize] as *mut TriggerClass)
            } else {
                std::ptr::null_mut()
            };
    }
}
pub unsafe fn CNC_MAPEDPLC_TD_Overpass_Set(mut value: i32) {
    (*record_25_get_mut()).OverpassValue = value;
}
pub unsafe fn CNC_MAPEDPLC_TD_ScenPlayer_Set(mut value: i32) {
    (*ScenPlayer_14_get_mut()) =
        ((value) as ScenarioPlayerType);
}
pub unsafe fn CNC_MAPEDPLC_TD_Gadget_Set(mut pos: i32, mut id: i32) {
    if ((pos) >= (0)) && ((pos) < (32)) {
        (*GadgetTable_24_get_mut())[(pos) as usize].Id = id;
        (*GadgetTable_24_get_mut())[(pos) as usize].OnOff = 0;
    }
}

pub type anon_102 = u32;
pub const anon_102_D_DIALOG_W: anon_102 = 480;
pub const anon_102_D_DIALOG_H: anon_102 = 360;
pub const anon_102_D_DIALOG_X: anon_102 = 80;
pub const anon_102_D_DIALOG_Y: anon_102 = 20;
pub const anon_102_D_DIALOG_CX: anon_102 = 320;
pub const anon_102_D_TXT8_H: anon_102 = 22;
pub const anon_102_D_MARGIN: anon_102 = 14;
pub const anon_102_D_PICTURE_W: anon_102 = 304;
pub const anon_102_D_PICTURE_H: anon_102 = 210;
pub const anon_102_D_PICTURE_X: anon_102 = 96;
pub const anon_102_D_PICTURE_Y: anon_102 = 70;
pub const anon_102_D_PICTURE_CX: anon_102 = 248;
pub const anon_102_D_GDI_W: anon_102 = 90;
pub const anon_102_D_GDI_H: anon_102 = 18;
pub const anon_102_D_GDI_X: anon_102 = 94;
pub const anon_102_D_GDI_Y: anon_102 = 34;
pub const anon_102_D_NOD_W: anon_102 = 90;
pub const anon_102_D_NOD_H: anon_102 = 18;
pub const anon_102_D_NOD_X: anon_102 = 184;
pub const anon_102_D_NOD_Y: anon_102 = 34;
pub const anon_102_D_NEUTRAL_W: anon_102 = 90;
pub const anon_102_D_NEUTRAL_H: anon_102 = 18;
pub const anon_102_D_NEUTRAL_X: anon_102 = 274;
pub const anon_102_D_NEUTRAL_Y: anon_102 = 34;
pub const anon_102_D_MULTI1_W: anon_102 = 44;
pub const anon_102_D_MULTI1_H: anon_102 = 18;
pub const anon_102_D_MULTI1_X: anon_102 = 94;
pub const anon_102_D_MULTI1_Y: anon_102 = 34;
pub const anon_102_D_MULTI2_W: anon_102 = 44;
pub const anon_102_D_MULTI2_H: anon_102 = 18;
pub const anon_102_D_MULTI2_X: anon_102 = 138;
pub const anon_102_D_MULTI2_Y: anon_102 = 34;
pub const anon_102_D_MULTI3_W: anon_102 = 44;
pub const anon_102_D_MULTI3_H: anon_102 = 18;
pub const anon_102_D_MULTI3_X: anon_102 = 182;
pub const anon_102_D_MULTI3_Y: anon_102 = 34;
pub const anon_102_D_MULTI4_W: anon_102 = 44;
pub const anon_102_D_MULTI4_H: anon_102 = 18;
pub const anon_102_D_MULTI4_X: anon_102 = 226;
pub const anon_102_D_MULTI4_Y: anon_102 = 34;
pub const anon_102_D_LEFT_W: anon_102 = 90;
pub const anon_102_D_LEFT_H: anon_102 = 18;
pub const anon_102_D_LEFT_X: anon_102 = 153;
pub const anon_102_D_LEFT_Y: anon_102 = 294;
pub const anon_102_D_RIGHT_W: anon_102 = 90;
pub const anon_102_D_RIGHT_H: anon_102 = 18;
pub const anon_102_D_RIGHT_X: anon_102 = 253;
pub const anon_102_D_RIGHT_Y: anon_102 = 294;
pub const anon_102_D_TEMPLATE_W: anon_102 = 140;
pub const anon_102_D_TEMPLATE_H: anon_102 = 18;
pub const anon_102_D_TEMPLATE_X: anon_102 = 406;
pub const anon_102_D_TEMPLATE_Y: anon_102 = 70;
pub const anon_102_D_OVERLAY_W: anon_102 = 140;
pub const anon_102_D_OVERLAY_H: anon_102 = 18;
pub const anon_102_D_OVERLAY_X: anon_102 = 406;
pub const anon_102_D_OVERLAY_Y: anon_102 = 88;
pub const anon_102_D_SMUDGE_W: anon_102 = 140;
pub const anon_102_D_SMUDGE_H: anon_102 = 18;
pub const anon_102_D_SMUDGE_X: anon_102 = 406;
pub const anon_102_D_SMUDGE_Y: anon_102 = 106;
pub const anon_102_D_TERRAIN_W: anon_102 = 140;
pub const anon_102_D_TERRAIN_H: anon_102 = 18;
pub const anon_102_D_TERRAIN_X: anon_102 = 406;
pub const anon_102_D_TERRAIN_Y: anon_102 = 124;
pub const anon_102_D_UNIT_W: anon_102 = 140;
pub const anon_102_D_UNIT_H: anon_102 = 18;
pub const anon_102_D_UNIT_X: anon_102 = 406;
pub const anon_102_D_UNIT_Y: anon_102 = 142;
pub const anon_102_D_INFANTRY_W: anon_102 = 140;
pub const anon_102_D_INFANTRY_H: anon_102 = 18;
pub const anon_102_D_INFANTRY_X: anon_102 = 406;
pub const anon_102_D_INFANTRY_Y: anon_102 = 160;
pub const anon_102_D_AIRCRAFT_W: anon_102 = 140;
pub const anon_102_D_AIRCRAFT_H: anon_102 = 18;
pub const anon_102_D_AIRCRAFT_X: anon_102 = 406;
pub const anon_102_D_AIRCRAFT_Y: anon_102 = 178;
pub const anon_102_D_BUILDING_W: anon_102 = 140;
pub const anon_102_D_BUILDING_H: anon_102 = 18;
pub const anon_102_D_BUILDING_X: anon_102 = 406;
pub const anon_102_D_BUILDING_Y: anon_102 = 196;
pub const anon_102_D_OK_W: anon_102 = 90;
pub const anon_102_D_OK_H: anon_102 = 18;
pub const anon_102_D_OK_X: anon_102 = 153;
pub const anon_102_D_OK_Y: anon_102 = 348;
pub const anon_102_D_CANCEL_W: anon_102 = 90;
pub const anon_102_D_CANCEL_H: anon_102 = 18;
pub const anon_102_D_CANCEL_X: anon_102 = 253;
pub const anon_102_D_CANCEL_Y: anon_102 = 348;
pub type anon_103 = u32;
pub const anon_103_GRIDSIZE: anon_103 = 10;
pub const anon_103_GRIDBLOCK_W: anon_103 = 6;
pub const anon_103_GRIDBLOCK_H: anon_103 = 6;
pub const anon_103_D_GRID_X: anon_103 = 486;
pub const anon_103_D_GRID_Y: anon_103 = 306;
pub type anon_104 = u32;
pub const anon_104_BUTTON_GDI: anon_104 = 100;
pub const anon_104_BUTTON_NOD: anon_104 = 101;
pub const anon_104_BUTTON_NEUTRAL: anon_104 = 102;
pub const anon_104_BUTTON_JP: anon_104 = 103;
pub const anon_104_BUTTON_MULTI1: anon_104 = 104;
pub const anon_104_BUTTON_MULTI2: anon_104 = 105;
pub const anon_104_BUTTON_MULTI3: anon_104 = 106;
pub const anon_104_BUTTON_MULTI4: anon_104 = 107;
pub const anon_104_BUTTON_NEXT: anon_104 = 108;
pub const anon_104_BUTTON_PREV: anon_104 = 109;
pub const anon_104_BUTTON_OK: anon_104 = 110;
pub const anon_104_BUTTON_CANCEL: anon_104 = 111;
pub const anon_104_BUTTON_TEMPLATE: anon_104 = 112;
pub const anon_104_BUTTON_OVERLAY: anon_104 = 113;
pub const anon_104_BUTTON_SMUDGE: anon_104 = 114;
pub const anon_104_BUTTON_TERRAIN: anon_104 = 115;
pub const anon_104_BUTTON_UNIT: anon_104 = 116;
pub const anon_104_BUTTON_INFANTRY: anon_104 = 117;
pub const anon_104_BUTTON_AIRCRAFT: anon_104 = 118;
pub const anon_104_BUTTON_BUILDING: anon_104 = 119;
pub type RedrawType = u32;
pub const RedrawType_REDRAW_NONE: RedrawType = 0;
pub const RedrawType_REDRAW_BUTTONS: RedrawType = 1;
pub const RedrawType_REDRAW_OBJECT: RedrawType = 2;
pub const RedrawType_REDRAW_BACKGROUND: RedrawType = 3;
pub const RedrawType_REDRAW_ALL: RedrawType = 3;

pub unsafe fn __cpp2rust_init_globals() {
    *record_25_get();
    *ObjectTable_38_get();
    *BldgRefTable_39_get();
    PooledObjects_40_get();
    *HouseTable_41_get();
    *KeyboardInstance_42_get();
    *SeenInstance_43_get();
    *LogicPageInstance_44_get();
    *SchemeInstance_45_get();
    *ObjectCursor_46_get();
    *BaseBuiltTable_47_get();
    *PlayerPtr_17_get();
    *HouseTypeTable_18_get();
    *TriggerTable_19_get();
    *CellTable_20_get();
    *Base_22_get();
    *Scen_23_get();
    *GadgetTable_24_get();
    *HiddenPage_26_get();
    *ScenPlayer_14_get();
    *AllSurfaces_31_get();
    *GreenSchemeInstance_48_get();
    *CC_GREEN_30_get();
    *CellTriggers_21_get();
    *SeenBuff_27_get();
    *LogicPage_28_get();
    *_Kbd_29_get();
    *Map_36_get();
    *ActiveEditor_37_get();
    *ScenarioInit_32_get();
    *WindowList_33_get();
    *WinW_34_get();
    *WinH_35_get();
}
