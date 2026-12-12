use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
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
pub const HousesType_HOUSE_COUNT: HousesType = 13;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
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
pub type anon_13 = i32;
pub const anon_13_RTTI_NONE_STUB: anon_13 = -1;
pub const anon_13_RTTI_UNIT: anon_13 = 10;
pub const anon_13_RTTI_UNITTYPE: anon_13 = 11;
pub const anon_13_RTTI_INFANTRY: anon_13 = 20;
pub const anon_13_RTTI_INFANTRYTYPE: anon_13 = 21;
pub const anon_13_RTTI_VESSEL: anon_13 = 30;
pub const anon_13_RTTI_VESSELTYPE: anon_13 = 31;
pub const anon_13_RTTI_AIRCRAFT: anon_13 = 40;
pub const anon_13_RTTI_AIRCRAFTTYPE: anon_13 = 41;
pub const anon_13_RTTI_BUILDING: anon_13 = 50;
pub const anon_13_RTTI_BUILDINGTYPE: anon_13 = 51;
pub const anon_13_RTTI_TERRAIN: anon_13 = 60;
pub const anon_13_RTTI_TERRAINTYPE: anon_13 = 61;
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
pub struct ObjectTypeClass {
    pub RTTI: i32,
    pub IsTurretEquipped: bool,
}
impl ObjectTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> i32 {
        return (*this).RTTI;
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
pub struct TechnoTypeClass {
    pub RTTI: i32,
    pub IsTurretEquipped: bool,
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
    pub OwnerHouse: HousesType,
    pub TypePtr: *mut TechnoTypeClass,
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
pub unsafe fn Owner(this: *const Self) -> HousesType {
        return (*this).OwnerHouse;
    }
pub unsafe fn Get_Mission(this: *const Self) -> i32 {
        return (*this).Mission;
    }
pub unsafe fn Health_Ratio(this: *const Self) -> i32 {
        return (*this).HealthRatio;
    }
pub unsafe fn Select(this: *mut Self) {
        (*record_23_get_mut())
            .SelectCalls
            .postfix_inc();
        (*record_23_get_mut()).LastSelectedIdx = (*this).Idx;
        (unsafe {
            SelectedObjectsType::Add(
                &raw mut (*CurrentObject_16_get_mut()),
                this,
            )
        });
    }
pub unsafe fn Class_Of(this: *mut Self) -> *mut TechnoTypeClass {
        return &mut (*(*this).TypePtr);
    }
pub unsafe fn Mark(this: *mut Self, mut mark: i32) -> i32 {
        (*record_23_get_mut())
            .MarkCalls
            .postfix_inc();
        (*record_23_get_mut()).LastMark = mark;
        (*record_23_get_mut()).LastMarkIdx = (*this).Idx;
        return 0;
    }
pub unsafe fn Can_Enter_Cell(this: *mut Self, mut cell: i32) -> i32 {
        (*record_23_get_mut())
            .CanEnterCalls
            .postfix_inc();
        (*record_23_get_mut()).LastCanEnterCell = cell;
        return (*record_23_get_mut()).CanEnterResult;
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
    pub OwnerHouse: HousesType,
    pub TypePtr: *mut TechnoTypeClass,
    pub PrimaryFacing: i32,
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
    pub OwnerHouse: HousesType,
    pub TypePtr: *mut TechnoTypeClass,
    pub PrimaryFacing: i32,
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
    pub OwnerHouse: HousesType,
    pub TypePtr: *mut TechnoTypeClass,
    pub PrimaryFacing: i32,
    pub House: *mut HouseClass,
    pub IsOwnedByPlayer: bool,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BaseNode {
    pub Building: *mut BuildingClass,
    pub Cell: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BaseClass {
    pub Nodes: [BaseNode; 4],
    pub NodeCount: i32,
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
pub struct GadgetClass {
    pub Id: i32,
    pub SelectedIndex: i32,
    pub Value: i32,
    pub Direction: i32,
    pub OnOff: i32,
}
impl GadgetClass {
    pub unsafe fn Set_Selected_Index(this: *mut Self, mut index: i32) {
        (*this).SelectedIndex = index;
    }
    pub unsafe fn Set_Value(this: *mut Self, mut value: i32) {
        (*this).Value = value;
    }
    pub unsafe fn Set_Direction(this: *mut Self, mut dir: i32) {
        (*this).Direction = dir;
    }
    pub unsafe fn Turn_On(this: *mut Self) {
        (*this).OnOff = 1;
    }
    pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).OnOff = 0;
    }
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
pub struct GraphicBufferClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MouseClass {
    pub TacticalCoord: i32,
    pub ZoneCell: i32,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub TacLeptonWidth: i16,
    pub TacLeptonHeight: i16,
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
#[derive(Copy, Clone)]
pub struct MapEditClass {
    pub TacticalCoord: i32,
    pub ZoneCell: i32,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub TacLeptonWidth: i16,
    pub TacLeptonHeight: i16,
    pub GrabbedObject: *mut ObjectClass,
    pub GrabOffset: i32,
    pub HouseList: *mut GadgetClass,
    pub MissionList: *mut GadgetClass,
    pub HealthGauge: *mut GadgetClass,
    pub FacingDial: *mut GadgetClass,
    pub MapArea: *mut GadgetClass,
    pub HealthText: *mut GadgetClass,
    pub Sellable: *mut GadgetClass,
    pub Rebuildable: *mut GadgetClass,
    pub BaseGauge: *mut GadgetClass,
    pub BaseLabel: *mut GadgetClass,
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
#[derive(Copy, Clone, Default)]
pub struct MapClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapedselStubRecord {
    pub SelectCalls: i32,
    pub LastSelectedIdx: i32,
    pub UnselectCalls: i32,
    pub SetTacticalCalls: i32,
    pub LastTacticalCoord: i64,
    pub ScenarioInitAtTactical: i32,
    pub DefaultMouseCalls: i32,
    pub LastDefaultMouse: i32,
    pub OverrideMouseCalls: i32,
    pub LastOverrideMouse: i32,
    pub HidClearCalls: i32,
    pub FlagRedrawCalls: i32,
    pub LastFlagRedraw: i32,
    pub ClickCellCalcCalls: i32,
    pub LastClickX: i32,
    pub LastClickY: i32,
    pub CellObjectCalls: i32,
    pub NextObjectCalls: i32,
    pub AddButtonCalls: i32,
    pub AddSeq: [i32; 32],
    pub AddSeqLen: i32,
    pub RemoveButtonCalls: i32,
    pub RemoveSeq: [i32; 32],
    pub RemoveSeqLen: i32,
    pub MarkCalls: i32,
    pub LastMark: i32,
    pub LastMarkIdx: i32,
    pub CanEnterCalls: i32,
    pub LastCanEnterCell: i32,
    pub SpotFreeCalls: i32,
    pub ClosestCalls: i32,
    pub ClearOccupyCalls: i32,
    pub LastClearOccupyCoord: i64,
    pub SetOccupyCalls: i32,
    pub LastSetOccupyCoord: i64,
    pub PlayerHouseIdx: i32,
    pub HouseNullLast: i32,
    pub BaseIsNodeCalls: i32,
    pub BaseGetNodeCalls: i32,
    pub ClickCell: i32,
    pub CellObjectIdx: i32,
    pub NextObjectIdx: i32,
    pub SpotFreeResult: i32,
    pub ClosestSpot: i64,
    pub PixelCoord: i64,
    pub CanEnterResult: i32,
    pub HouseNull: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_23_SyncCell<T>(T);
impl<T> std::ops::Deref for record_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_23_SyncCell<T> {}
unsafe impl<T> Send for record_23_SyncCell<T> {}

unsafe fn __static_init_record_23() -> record_23_SyncCell<MapedselStubRecord> {
    record_23_SyncCell(unsafe {  <MapedselStubRecord>::default()
    })
}

/// The static, initialised exactly once.
pub static record_23: std::sync::OnceLock<record_23_SyncCell<MapedselStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_23_get() -> &'static MapedselStubRecord {
    &record_23.get_or_init(|| unsafe { __static_init_record_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_23_get_mut() -> &'static mut MapedselStubRecord {
    let cell = record_23.get_or_init(|| unsafe { __static_init_record_23() });
    &mut (*(cell as *const record_23_SyncCell<MapedselStubRecord> as *mut record_23_SyncCell<MapedselStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ObjectTable_24_SyncCell<T>(T);
impl<T> std::ops::Deref for ObjectTable_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ObjectTable_24_SyncCell<T> {}
unsafe impl<T> Send for ObjectTable_24_SyncCell<T> {}

unsafe fn __static_init_ObjectTable_24() -> ObjectTable_24_SyncCell<[BuildingClass; 16]> {
    ObjectTable_24_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: BuildingClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static ObjectTable_24: std::sync::OnceLock<ObjectTable_24_SyncCell<[BuildingClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ObjectTable_24_get() -> &'static [BuildingClass; 16] {
    &ObjectTable_24.get_or_init(|| unsafe { __static_init_ObjectTable_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ObjectTable_24_get_mut() -> &'static mut [BuildingClass; 16] {
    let cell = ObjectTable_24.get_or_init(|| unsafe { __static_init_ObjectTable_24() });
    &mut (*(cell as *const ObjectTable_24_SyncCell<[BuildingClass; 16]> as *mut ObjectTable_24_SyncCell<[BuildingClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TypeTable_25_SyncCell<T>(T);
impl<T> std::ops::Deref for TypeTable_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TypeTable_25_SyncCell<T> {}
unsafe impl<T> Send for TypeTable_25_SyncCell<T> {}

unsafe fn __static_init_TypeTable_25() -> TypeTable_25_SyncCell<[TechnoTypeClass; 16]> {
    TypeTable_25_SyncCell(unsafe {  [<TechnoTypeClass>::default(); 16]
    })
}

/// The static, initialised exactly once.
pub static TypeTable_25: std::sync::OnceLock<TypeTable_25_SyncCell<[TechnoTypeClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TypeTable_25_get() -> &'static [TechnoTypeClass; 16] {
    &TypeTable_25.get_or_init(|| unsafe { __static_init_TypeTable_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TypeTable_25_get_mut() -> &'static mut [TechnoTypeClass; 16] {
    let cell = TypeTable_25.get_or_init(|| unsafe { __static_init_TypeTable_25() });
    &mut (*(cell as *const TypeTable_25_SyncCell<[TechnoTypeClass; 16]> as *mut TypeTable_25_SyncCell<[TechnoTypeClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTable_26_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTable_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTable_26_SyncCell<T> {}
unsafe impl<T> Send for HouseTable_26_SyncCell<T> {}

unsafe fn __static_init_HouseTable_26() -> HouseTable_26_SyncCell<[HouseClass; 16]> {
    HouseTable_26_SyncCell(unsafe {
        std::array::from_fn::<_, 16, _>(|_| {
            let mut __v: HouseClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static HouseTable_26: std::sync::OnceLock<HouseTable_26_SyncCell<[HouseClass; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_26_get() -> &'static [HouseClass; 16] {
    &HouseTable_26.get_or_init(|| unsafe { __static_init_HouseTable_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_26_get_mut() -> &'static mut [HouseClass; 16] {
    let cell = HouseTable_26.get_or_init(|| unsafe { __static_init_HouseTable_26() });
    &mut (*(cell as *const HouseTable_26_SyncCell<[HouseClass; 16]> as *mut HouseTable_26_SyncCell<[HouseClass; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyboardInstance_27_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyboardInstance_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyboardInstance_27_SyncCell<T> {}
unsafe impl<T> Send for KeyboardInstance_27_SyncCell<T> {}

unsafe fn __static_init_KeyboardInstance_27() -> KeyboardInstance_27_SyncCell<KeyboardClass> {
    KeyboardInstance_27_SyncCell(unsafe {
        {
            let mut __v: KeyboardClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static KeyboardInstance_27: std::sync::OnceLock<KeyboardInstance_27_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_27_get() -> &'static KeyboardClass {
    &KeyboardInstance_27.get_or_init(|| unsafe { __static_init_KeyboardInstance_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_27_get_mut() -> &'static mut KeyboardClass {
    let cell = KeyboardInstance_27.get_or_init(|| unsafe { __static_init_KeyboardInstance_27() });
    &mut (*(cell as *const KeyboardInstance_27_SyncCell<KeyboardClass> as *mut KeyboardInstance_27_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_14_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_14_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_14_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_14() -> PlayerPtr_14_SyncCell<*mut HouseClass> {
    PlayerPtr_14_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_14: std::sync::OnceLock<PlayerPtr_14_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_14_get() -> &'static *mut HouseClass {
    &PlayerPtr_14.get_or_init(|| unsafe { __static_init_PlayerPtr_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_14_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_14.get_or_init(|| unsafe { __static_init_PlayerPtr_14() });
    &mut (*(cell as *const PlayerPtr_14_SyncCell<*mut HouseClass> as *mut PlayerPtr_14_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Base_15_SyncCell<T>(T);
impl<T> std::ops::Deref for Base_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Base_15_SyncCell<T> {}
unsafe impl<T> Send for Base_15_SyncCell<T> {}

unsafe fn __static_init_Base_15() -> Base_15_SyncCell<BaseClass> {
    Base_15_SyncCell(unsafe {
    {
        let mut __v: BaseClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Base_15: std::sync::OnceLock<Base_15_SyncCell<BaseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Base_15_get() -> &'static BaseClass {
    &Base_15.get_or_init(|| unsafe { __static_init_Base_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Base_15_get_mut() -> &'static mut BaseClass {
    let cell = Base_15.get_or_init(|| unsafe { __static_init_Base_15() });
    &mut (*(cell as *const Base_15_SyncCell<BaseClass> as *mut Base_15_SyncCell<BaseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentObject_16_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentObject_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentObject_16_SyncCell<T> {}
unsafe impl<T> Send for CurrentObject_16_SyncCell<T> {}

unsafe fn __static_init_CurrentObject_16() -> CurrentObject_16_SyncCell<SelectedObjectsType> {
    CurrentObject_16_SyncCell(unsafe {
        {
            let mut __v: SelectedObjectsType = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static CurrentObject_16: std::sync::OnceLock<CurrentObject_16_SyncCell<SelectedObjectsType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_16_get() -> &'static SelectedObjectsType {
    &CurrentObject_16.get_or_init(|| unsafe { __static_init_CurrentObject_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentObject_16_get_mut() -> &'static mut SelectedObjectsType {
    let cell = CurrentObject_16.get_or_init(|| unsafe { __static_init_CurrentObject_16() });
    &mut (*(cell as *const CurrentObject_16_SyncCell<SelectedObjectsType> as *mut CurrentObject_16_SyncCell<SelectedObjectsType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_17_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_17_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_17_SyncCell<T> {}

unsafe fn __static_init_Keyboard_17() -> Keyboard_17_SyncCell<*mut KeyboardClass> {
    Keyboard_17_SyncCell(unsafe {
        (&raw mut (*KeyboardInstance_27_get_mut())
            as *mut KeyboardClass)

    })
}

/// The static, initialised exactly once.
pub static Keyboard_17: std::sync::OnceLock<Keyboard_17_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_17_get() -> &'static *mut KeyboardClass {
    &Keyboard_17.get_or_init(|| unsafe { __static_init_Keyboard_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_17_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_17.get_or_init(|| unsafe { __static_init_Keyboard_17() });
    &mut (*(cell as *const Keyboard_17_SyncCell<*mut KeyboardClass> as *mut Keyboard_17_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_18_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_18_SyncCell<T> {}
unsafe impl<T> Send for HidPage_18_SyncCell<T> {}

unsafe fn __static_init_HidPage_18() -> HidPage_18_SyncCell<GraphicBufferClass> {
    HidPage_18_SyncCell(unsafe {  <GraphicBufferClass>::default()
    })
}

/// The static, initialised exactly once.
pub static HidPage_18: std::sync::OnceLock<HidPage_18_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_18_get() -> &'static GraphicBufferClass {
    &HidPage_18.get_or_init(|| unsafe { __static_init_HidPage_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_18_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_18.get_or_init(|| unsafe { __static_init_HidPage_18() });
    &mut (*(cell as *const HidPage_18_SyncCell<GraphicBufferClass> as *mut HidPage_18_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_21_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_21_SyncCell<T> {}
unsafe impl<T> Send for Map_21_SyncCell<T> {}

unsafe fn __static_init_Map_21() -> Map_21_SyncCell<MapClass> {
    Map_21_SyncCell(unsafe {  <MapClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Map_21: std::sync::OnceLock<Map_21_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_21_get() -> &'static MapClass {
    &Map_21.get_or_init(|| unsafe { __static_init_Map_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_21_get_mut() -> &'static mut MapClass {
    let cell = Map_21.get_or_init(|| unsafe { __static_init_Map_21() });
    &mut (*(cell as *const Map_21_SyncCell<MapClass> as *mut Map_21_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ScenarioInit_22_SyncCell<T>(T);
impl<T> std::ops::Deref for ScenarioInit_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ScenarioInit_22_SyncCell<T> {}
unsafe impl<T> Send for ScenarioInit_22_SyncCell<T> {}

unsafe fn __static_init_ScenarioInit_22() -> ScenarioInit_22_SyncCell<i32> {
    ScenarioInit_22_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ScenarioInit_22: std::sync::OnceLock<ScenarioInit_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_22_get() -> &'static i32 {
    &ScenarioInit_22.get_or_init(|| unsafe { __static_init_ScenarioInit_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ScenarioInit_22_get_mut() -> &'static mut i32 {
    let cell = ScenarioInit_22.get_or_init(|| unsafe { __static_init_ScenarioInit_22() });
    &mut (*(cell as *const ScenarioInit_22_SyncCell<i32> as *mut ScenarioInit_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HealthBuf_19_SyncCell<T>(T);
impl<T> std::ops::Deref for HealthBuf_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HealthBuf_19_SyncCell<T> {}
unsafe impl<T> Send for HealthBuf_19_SyncCell<T> {}

unsafe fn __static_init_HealthBuf_19() -> HealthBuf_19_SyncCell<[c_char; 20]> {
    HealthBuf_19_SyncCell(unsafe {  [0 as c_char; 20]
    })
}

/// The static, initialised exactly once.
pub static HealthBuf_19: std::sync::OnceLock<HealthBuf_19_SyncCell<[c_char; 20]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HealthBuf_19_get() -> &'static [c_char; 20] {
    &HealthBuf_19.get_or_init(|| unsafe { __static_init_HealthBuf_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HealthBuf_19_get_mut() -> &'static mut [c_char; 20] {
    let cell = HealthBuf_19.get_or_init(|| unsafe { __static_init_HealthBuf_19() });
    &mut (*(cell as *const HealthBuf_19_SyncCell<[c_char; 20]> as *mut HealthBuf_19_SyncCell<[c_char; 20]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapEditMissions_20_SyncCell<T>(T);
impl<T> std::ops::Deref for MapEditMissions_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapEditMissions_20_SyncCell<T> {}
unsafe impl<T> Send for MapEditMissions_20_SyncCell<T> {}

unsafe fn __static_init_MapEditMissions_20() -> MapEditMissions_20_SyncCell<[MissionType; 9]> {
    MapEditMissions_20_SyncCell(unsafe {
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
pub static MapEditMissions_20: std::sync::OnceLock<MapEditMissions_20_SyncCell<[MissionType; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapEditMissions_20_get() -> &'static [MissionType; 9] {
    &MapEditMissions_20.get_or_init(|| unsafe { __static_init_MapEditMissions_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapEditMissions_20_get_mut() -> &'static mut [MissionType; 9] {
    let cell = MapEditMissions_20.get_or_init(|| unsafe { __static_init_MapEditMissions_20() });
    &mut (*(cell as *const MapEditMissions_20_SyncCell<[MissionType; 9]> as *mut MapEditMissions_20_SyncCell<[MissionType; 9]>)).0
}

impl InfantryClass {
pub unsafe fn Clear_Occupy_Bit(this: *mut Self, mut coord: i32) {
        (*record_23_get_mut())
            .ClearOccupyCalls
            .postfix_inc();
        (*record_23_get_mut()).LastClearOccupyCoord =
            (coord as i64);
    }
pub unsafe fn Set_Occupy_Bit(this: *mut Self, mut coord: i32) {
        (*record_23_get_mut())
            .SetOccupyCalls
            .postfix_inc();
        (*record_23_get_mut()).LastSetOccupyCoord =
            (coord as i64);
    }
}

impl BaseClass {
pub unsafe fn Is_Node(this: *mut Self, mut building: *mut BuildingClass) -> bool {
        (*record_23_get_mut())
            .BaseIsNodeCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).NodeCount)) {
                'for_body: {
                    if (((*this).Nodes[(i) as usize].Building) == (building)) {
                        return true;
                    }
                }
                i.postfix_inc();
            }
        }
        return false;
    }
pub unsafe fn Get_Node(this: *mut Self, mut building: *mut BuildingClass) -> *mut BaseNode {
        (*record_23_get_mut())
            .BaseGetNodeCalls
            .postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).NodeCount)) {
                'for_body: {
                    if (((*this).Nodes[(i) as usize].Building) == (building)) {
                        return (&mut (*this).Nodes[(i) as usize] as *mut BaseNode);
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}

impl HouseClass {
    pub unsafe fn As_Pointer(mut house: i32) -> *mut HouseClass {
        (*record_23_get_mut()).PlayerHouseIdx = house;
        if (((*record_23_get_mut()).HouseNull != 0)
            || ((house) < (0)))
            || ((house) >= (16))
        {
            (*record_23_get_mut()).HouseNullLast = 1;
            return std::ptr::null_mut();
        }
        (*record_23_get_mut()).HouseNullLast = 0;
        return (&mut (*HouseTable_26_get_mut())
            [(house) as usize] as *mut HouseClass);
    }
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*record_23_get_mut())
            .HidClearCalls
            .postfix_inc();
    }
}
impl MouseClass {
pub unsafe fn Unselect_All(this: *mut Self) {
        (*record_23_get_mut())
            .UnselectCalls
            .postfix_inc();
        (unsafe {
            SelectedObjectsType::Clear(
                &raw mut (*CurrentObject_16_get_mut()),
            )
        });
    }
pub unsafe fn Set_Tactical_Position(this: *mut Self, mut coord: i32) {
        (*record_23_get_mut())
            .SetTacticalCalls
            .postfix_inc();
        (*record_23_get_mut()).LastTacticalCoord =
            (coord as i64);
        (*record_23_get_mut()).ScenarioInitAtTactical =
            (*ScenarioInit_22_get_mut());
        (*this).TacticalCoord = coord;
    }
}

impl MapClass {
    pub unsafe fn Next_Object(this: *mut Self, mut obj: *mut ObjectClass) -> *mut ObjectClass {
        (*record_23_get_mut())
            .NextObjectCalls
            .postfix_inc();
        if (((*record_23_get_mut()).NextObjectIdx) < (0))
            || (((*record_23_get_mut()).NextObjectIdx) >= (16))
        {
            return std::ptr::null_mut();
        }
        return (&raw mut (*ObjectTable_24_get_mut())[((*record_23_get_mut()).NextObjectIdx) as usize] as *mut ObjectClass);
    }
}
pub unsafe fn Click_Cell_Calc(mut x: i32, mut y: i32) -> i32 {
    (*record_23_get_mut())
        .ClickCellCalcCalls
        .postfix_inc();
    (*record_23_get_mut()).LastClickX = x;
    (*record_23_get_mut()).LastClickY = y;
    return (*record_23_get_mut()).ClickCell;
}
pub unsafe fn Cell_Object(mut cell: i32, mut x: i32, mut y: i32) -> *mut ObjectClass {
    (*record_23_get_mut())
        .CellObjectCalls
        .postfix_inc();
    if (((*record_23_get_mut()).CellObjectIdx) < (0))
        || (((*record_23_get_mut()).CellObjectIdx) >= (16))
    {
        return std::ptr::null_mut();
    }
    return (&raw mut (*ObjectTable_24_get_mut())[((*record_23_get_mut()).CellObjectIdx) as usize] as *mut ObjectClass);
}
pub unsafe fn Pixel_To_Coord(mut x: i32, mut y: i32) -> i32 {
    return ((*record_23_get_mut()).PixelCoord as i32);
}
pub unsafe fn Get_Mouse_X() -> i32 {
    return (*(*Keyboard_17_get_mut())).MouseQX;
}
pub unsafe fn Get_Mouse_Y() -> i32 {
    return (*(*Keyboard_17_get_mut())).MouseQY;
}
pub unsafe fn Is_Spot_Free(mut coord: i32) -> bool {
    (*record_23_get_mut())
        .SpotFreeCalls
        .postfix_inc();
    return (((*record_23_get_mut()).SpotFreeResult) != (0));
}
pub unsafe fn Closest_Free_Spot(mut coord: i32) -> i32 {
    (*record_23_get_mut())
        .ClosestCalls
        .postfix_inc();
    return ((*record_23_get_mut()).ClosestSpot as i32);
}
pub unsafe fn Set_Default_Mouse(mut shape: i32) {
    (*record_23_get_mut())
        .DefaultMouseCalls
        .postfix_inc();
    (*record_23_get_mut()).LastDefaultMouse = shape;
}
pub unsafe fn Override_Mouse_Shape(mut shape: i32) {
    (*record_23_get_mut())
        .OverrideMouseCalls
        .postfix_inc();
    (*record_23_get_mut()).LastOverrideMouse = shape;
}
pub unsafe fn Flag_To_Redraw(mut redraw: bool) {
    (*record_23_get_mut())
        .FlagRedrawCalls
        .postfix_inc();
    (*record_23_get_mut()).LastFlagRedraw =
        if redraw { 1 } else { 0 };
}
pub unsafe fn Add_A_Button(gadget: *mut GadgetClass) {
    (*record_23_get_mut())
        .AddButtonCalls
        .postfix_inc();
    if (((*record_23_get_mut()).AddSeqLen) < (32)) {
        (*record_23_get_mut()).AddSeq
            [((*record_23_get_mut())
                .AddSeqLen
                .postfix_inc()) as usize] = (*gadget).Id;
    }
}
pub unsafe fn Remove_A_Button(gadget: *mut GadgetClass) {
    (*record_23_get_mut())
        .RemoveButtonCalls
        .postfix_inc();
    if (((*record_23_get_mut()).RemoveSeqLen) < (32)) {
        (*record_23_get_mut()).RemoveSeq
            [((*record_23_get_mut())
                .RemoveSeqLen
                .postfix_inc()) as usize] = (*gadget).Id;
    }
}
pub unsafe fn CNC_MAPEDSEL_Record_Get() -> *mut MapedselStubRecord {
    return (&raw mut (*record_23_get_mut())
        as *mut MapedselStubRecord);
}
pub unsafe fn CNC_MAPEDSEL_Record_Reset() {
    {
        let mut byte_0 = ((&raw mut (*record_23_get_mut())
            as *mut MapedselStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapedselStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_23_get_mut())
            as *mut MapedselStubRecord) as *mut c_void)
    };
    (*record_23_get_mut()).CellObjectIdx = -1_i32;
    (*record_23_get_mut()).NextObjectIdx = -1_i32;
    {
        let mut byte_0 = ((*ObjectTable_24_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[BuildingClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*ObjectTable_24_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*TypeTable_25_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[TechnoTypeClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*TypeTable_25_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*HouseTable_26_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTable_26_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                (*ObjectTable_24_get_mut())[(i) as usize]
                    .Idx = i;
                (*ObjectTable_24_get_mut())[(i) as usize]
                    .TypePtr = (&mut (*TypeTable_25_get_mut())
                    [(i) as usize] as *mut TechnoTypeClass);
                (*TypeTable_25_get_mut())[(i) as usize].RTTI =
                    0;
                (*TypeTable_25_get_mut())[(i) as usize]
                    .IsTurretEquipped = false;
                (*HouseTable_26_get_mut())[(i) as usize].Idx =
                    i;
            }
            i.postfix_inc();
        }
    }
    {
        let mut byte_0 = ((&raw mut (*CurrentObject_16_get_mut())
            as *mut SelectedObjectsType) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<SelectedObjectsType>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*CurrentObject_16_get_mut())
            as *mut SelectedObjectsType) as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*Base_15_get_mut())
            as *mut BaseClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<BaseClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Base_15_get_mut()) as *mut BaseClass)
            as *mut c_void)
    };
    {
        let mut byte_0 =
            ((&raw mut (*KeyboardInstance_27_get_mut())
                as *mut KeyboardClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<KeyboardClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*KeyboardInstance_27_get_mut())
            as *mut KeyboardClass) as *mut c_void)
    };
    {
        let mut byte_0 = ((*HealthBuf_19_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[c_char; 20]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HealthBuf_19_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*ScenarioInit_22_get_mut()) = 0;
    (*PlayerPtr_14_get_mut()) = std::ptr::null_mut();
}
pub unsafe fn CNC_MAPEDSEL_Mouse_Set(mut x: i32, mut y: i32) {
    (*KeyboardInstance_27_get_mut()).MouseQX = x;
    (*KeyboardInstance_27_get_mut()).MouseQY = y;
}
pub unsafe fn CNC_MAPEDSEL_ClickCell_Set(mut cell: i32) {
    (*record_23_get_mut()).ClickCell = cell;
}
pub unsafe fn CNC_MAPEDSEL_CellObject_Set(mut idx: i32) {
    (*record_23_get_mut()).CellObjectIdx = idx;
}
pub unsafe fn CNC_MAPEDSEL_NextObject_Set(mut idx: i32) {
    (*record_23_get_mut()).NextObjectIdx = idx;
}
pub unsafe fn CNC_MAPEDSEL_SpotFree_Set(mut result: i32) {
    (*record_23_get_mut()).SpotFreeResult = result;
}
pub unsafe fn CNC_MAPEDSEL_ClosestSpot_Set(mut coord: i64) {
    (*record_23_get_mut()).ClosestSpot = coord;
}
pub unsafe fn CNC_MAPEDSEL_PixelCoord_Set(mut coord: i64) {
    (*record_23_get_mut()).PixelCoord = coord;
}
pub unsafe fn CNC_MAPEDSEL_CanEnter_Set(mut result: i32) {
    (*record_23_get_mut()).CanEnterResult = result;
}
pub unsafe fn CNC_MAPEDSEL_HouseNull_Set(mut value: i32) {
    (*record_23_get_mut()).HouseNull = value;
}
pub unsafe fn CNC_MAPEDSEL_ScenarioInit_Set(mut value: i32) {
    (*ScenarioInit_22_get_mut()) = value;
}
pub unsafe fn CNC_MAPEDSEL_Object_Set(mut idx: i32, mut field: i32, mut value: i64) {
    let mut o: *mut BuildingClass =
        (&mut (*ObjectTable_24_get_mut())[(idx) as usize]
            as *mut BuildingClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                (*o).Coord = (value as i32);
                break 'switch;
            }
            __v if __v == 1 => {
                (*o).Strength = (value as i32);
                break 'switch;
            }
            __v if __v == 2 => {
                (*o).RTTI = (value as i32);
                break 'switch;
            }
            __v if __v == 3 => {
                (*o).IsTechnoFlag = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 4 => {
                (*o).IsInfantryFlag = ((value) != (0_i64));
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
                (*o).OwnerHouse = ((value) as HousesType);
                break 'switch;
            }
            __v if __v == 8 => {
                (*o).PrimaryFacing = (value as i32);
                break 'switch;
            }
            __v if __v == 9 => {
                (*o).IsAllowedToSell = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 10 => {
                (*o).IsToRebuild = ((value) != (0_i64));
                break 'switch;
            }
            __v if __v == 11 => {
                (*(*o).TypePtr).RTTI = (value as i32);
                break 'switch;
            }
            __v if __v == 12 => {
                (*(*o).TypePtr).IsTurretEquipped = ((value) != (0_i64));
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
}
pub unsafe fn CNC_MAPEDSEL_Object_Get(mut idx: i32, mut field: i32) -> i64 {
    let mut o: *mut BuildingClass =
        (&mut (*ObjectTable_24_get_mut())[(idx) as usize]
            as *mut BuildingClass);
    'switch: {
        match { field } {
            __v if __v == 0 => {
                return ((*o).Coord as i64);
            }
            __v if __v == 1 => {
                return ((*o).Strength as i64);
            }
            __v if __v == 2 => {
                return ((*o).RTTI as i64);
            }
            __v if __v == 3 => {
                return (if (*o).IsTechnoFlag { 1 } else { 0 } as i64);
            }
            __v if __v == 4 => {
                return (if (*o).IsInfantryFlag { 1 } else { 0 } as i64);
            }
            __v if __v == 5 => {
                return ((*o).Mission as i64);
            }
            __v if __v == 6 => {
                return ((*o).HealthRatio as i64);
            }
            __v if __v == 7 => {
                return ((*o).OwnerHouse as i64);
            }
            __v if __v == 8 => {
                return ((*o).PrimaryFacing as i64);
            }
            __v if __v == 9 => {
                return (if (*o).IsAllowedToSell { 1 } else { 0 } as i64);
            }
            __v if __v == 10 => {
                return (if (*o).IsToRebuild { 1 } else { 0 } as i64);
            }
            __v if __v == 11 => {
                return ((*(*o).TypePtr).RTTI as i64);
            }
            __v if __v == 12 => {
                return (if (*(*o).TypePtr).IsTurretEquipped {
                    1
                } else {
                    0
                } as i64);
            }
            __v if __v == 13 => {
                return if !((*o).House).is_null() {
                    ((((*o).House as usize
                        - (*HouseTable_26_get_mut())
                            .as_mut_ptr() as usize)
                        / ::std::mem::size_of::<HouseClass>()) as i64)
                } else {
                    (-1_i32 as i64)
                };
            }
            __v if __v == 14 => {
                return (if (*o).IsOwnedByPlayer { 1 } else { 0 } as i64);
            }
            _ => {
                return 0_i64;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn CNC_MAPEDSEL_Current_Add(mut idx: i32) {
    (unsafe {
        SelectedObjectsType::Add(
            &raw mut (*CurrentObject_16_get_mut()),
            (&raw mut (*ObjectTable_24_get_mut())[(idx) as usize] as *mut ObjectClass),
        )
    });
}
pub unsafe fn CNC_MAPEDSEL_Base_Add_Node(mut obj_idx: i32, mut cell: i64) {
    if (((*Base_15_get_mut()).NodeCount) < (4)) {
        (*Base_15_get_mut()).Nodes
            [((*Base_15_get_mut()).NodeCount) as usize]
            .Building = (&mut (*ObjectTable_24_get_mut())
            [(obj_idx) as usize] as *mut BuildingClass);
        (*Base_15_get_mut()).Nodes
            [((*Base_15_get_mut()).NodeCount) as usize]
            .Cell = (cell as i32);
        (*Base_15_get_mut())
            .NodeCount
            .postfix_inc();
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl MapEditClass {
pub unsafe fn Select_Object(this: *mut Self) -> i32 {
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        let mut x: i32 = 0_i32;
        let mut y: i32 = 0_i32;
        let mut cell: i32 = 0_i32;
        let mut rc: i32 = 0;
        x = (*(*Keyboard_17_get_mut())).MouseQX;
        y = (*(*Keyboard_17_get_mut())).MouseQY;
        cell = (unsafe { Click_Cell_Calc(x, y) });
        x = (((x) - ((*this).TacPixelX)) % (24));
        y = (((y) - ((*this).TacPixelY)) % (24));
        object = (unsafe { Cell_Object(cell, x, y) });
        if !(!(object).is_null()) {
            if ((unsafe {
                SelectedObjectsType::Count(
                    &raw const (*CurrentObject_16_get_mut()),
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
                    &raw const (*CurrentObject_16_get_mut()),
                )
            }) != 0))
                || (((unsafe {
                    SelectedObjectsType::Count(
                        &raw const (*CurrentObject_16_get_mut()),
                    )
                }) != 0)
                    && ((object)
                        != (*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*CurrentObject_16_get_mut()),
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
                &raw mut (*HidPage_18_get_mut()),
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
                &raw mut (*Map_21_get_mut()),
                (*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_16_get_mut()),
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
                        &raw mut (*CurrentObject_16_get_mut()),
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
        (*ScenarioInit_22_get_mut()).postfix_inc();
        (unsafe {
            MouseClass::Set_Tactical_Position(
                this as *mut MouseClass,
                (unsafe {
                    let _x: i16 = (unsafe { Cell_To_Lepton(tcell_x) });
                    let _y: i16 = (unsafe { Cell_To_Lepton(tcell_y) });
                    XY_Coord(_x, _y)
                }),
            )
        });
        (*ScenarioInit_22_get_mut()).postfix_dec();
        (unsafe {
            GraphicBufferClass::Clear(
                &raw mut (*HidPage_18_get_mut()),
            )
        });
        (unsafe { Flag_To_Redraw(true) });
    }
pub unsafe fn Popup_Controls(this: *mut Self) {
        let mut objtype: *const TechnoTypeClass = std::ptr::null();
        let mut owner: HousesType = (0 as c_char);
        let mut mission_index: i32 = 0_i32;
        let mut strength: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        (unsafe { Remove_A_Button(&mut (*(*this).HouseList)) });
        (unsafe { Remove_A_Button(&mut (*(*this).MissionList)) });
        (unsafe { Remove_A_Button(&mut (*(*this).HealthGauge)) });
        (unsafe { Remove_A_Button(&mut (*(*this).HealthText)) });
        (unsafe { Remove_A_Button(&mut (*(*this).FacingDial)) });
        (unsafe { Remove_A_Button(&mut (*(*this).BaseGauge)) });
        (unsafe { Remove_A_Button(&mut (*(*this).BaseLabel)) });
        (unsafe { Remove_A_Button(&mut (*(*this).MapArea)) });
        (unsafe { Remove_A_Button(&mut (*(*this).Sellable)) });
        (unsafe { Remove_A_Button(&mut (*(*this).Rebuildable)) });
        if !((unsafe {
            SelectedObjectsType::Count(
                &raw const (*CurrentObject_16_get_mut()),
            )
        }) != 0)
        {
            (unsafe { Add_A_Button(&mut (*(*this).BaseGauge)) });
            (unsafe { Add_A_Button(&mut (*(*this).BaseLabel)) });
            (unsafe { Add_A_Button(&mut (*(*this).MapArea)) });
            return;
        }
        if !(unsafe {
            ObjectClass::Is_Techno(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_16_get_mut()),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) {
            (unsafe { Add_A_Button(&mut (*(*this).BaseGauge)) });
            (unsafe { Add_A_Button(&mut (*(*this).BaseLabel)) });
            (unsafe { Add_A_Button(&mut (*(*this).MapArea)) });
            return;
        }
        objtype = ((unsafe {
            ObjectClass::Class_Of(
                &raw mut (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_16_get_mut()),
                        0,
                    )
                }))),
            )
        }) as *const TechnoTypeClass);
        owner = (unsafe {
            ObjectClass::Owner(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_16_get_mut()),
                        0,
                    )
                }))
                .cast_const()),
            )
        });
        mission_index = 0;
        i = 0;
        'loop_: while ((i) < (9)) {
            'for_body: {
                if ((unsafe {
                    ObjectClass::Get_Mission(
                        &raw const (*(*(unsafe {
                            SelectedObjectsType::operator_index(
                                &raw mut (*CurrentObject_16_get_mut()),
                                0,
                            )
                        }))
                        .cast_const()),
                    )
                }) == ((*MapEditMissions_20_get_mut())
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
                        &raw mut (*CurrentObject_16_get_mut()),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) * (256));
        'switch: {
            match { (unsafe { ObjectTypeClass::What_Am_I(&raw const (*objtype) as *const ObjectTypeClass) }) } {
                __v if __v == (anon_13_RTTI_VESSELTYPE as i32)
                    || __v == (anon_13_RTTI_UNITTYPE as i32)
                    || __v == (anon_13_RTTI_INFANTRYTYPE as i32)
                    || __v == (anon_13_RTTI_AIRCRAFTTYPE as i32) =>
                {
                    (unsafe {
                        GadgetClass::Set_Selected_Index(
                            &raw mut (*(*this).MissionList),
                            mission_index,
                        )
                    });
                    (unsafe { GadgetClass::Set_Value(&raw mut (*(*this).HealthGauge), strength) });
                    (unsafe {
                        cnc_sprintf(
                            (*HealthBuf_19_get_mut())
                                .as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([((*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_16_get_mut()),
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
                            (*((*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_16_get_mut()),
                                    0,
                                )
                            })) as *mut TechnoClass))
                                .PrimaryFacing,
                        )
                    });
                    (unsafe { Add_A_Button(&mut (*(*this).HealthGauge)) });
                    (unsafe { Add_A_Button(&mut (*(*this).HouseList)) });
                    (unsafe {
                        GadgetClass::Set_Selected_Index(
                            &raw mut (*(*this).HouseList),
                            (owner as i32),
                        )
                    });
                    (unsafe { Add_A_Button(&mut (*(*this).MissionList)) });
                    (unsafe { Add_A_Button(&mut (*(*this).HealthText)) });
                    (unsafe { Add_A_Button(&mut (*(*this).FacingDial)) });
                    break 'switch;
                }
                __v if __v == (anon_13_RTTI_BUILDINGTYPE as i32) => {
                    (unsafe { GadgetClass::Set_Value(&raw mut (*(*this).HealthGauge), strength) });
                    (unsafe {
                        cnc_sprintf(
                            (*HealthBuf_19_get_mut())
                                .as_mut_ptr(),
                            c"%d".as_ptr(),
                            Box::new([((*(*(unsafe {
                                SelectedObjectsType::operator_index(
                                    &raw mut (*CurrentObject_16_get_mut()),
                                    0,
                                )
                            })))
                            .Strength)
                                .into()]),
                        )
                    });
                    (unsafe { Add_A_Button(&mut (*(*this).HealthGauge)) });
                    (unsafe { Add_A_Button(&mut (*(*this).HouseList)) });
                    (unsafe {
                        GadgetClass::Set_Selected_Index(
                            &raw mut (*(*this).HouseList),
                            (owner as i32),
                        )
                    });
                    (unsafe { Add_A_Button(&mut (*(*this).HealthText)) });
                    (unsafe { Add_A_Button(&mut (*(*this).Sellable)) });
                    if (*((*(unsafe {
                        SelectedObjectsType::operator_index(
                            &raw mut (*CurrentObject_16_get_mut()),
                            0,
                        )
                    })) as *mut BuildingClass))
                        .IsAllowedToSell
                    {
                        (unsafe { GadgetClass::Turn_On(&raw mut (*(*this).Sellable)) });
                    } else {
                        (unsafe { GadgetClass::Turn_Off(&raw mut (*(*this).Sellable)) });
                    }
                    (unsafe { Add_A_Button(&mut (*(*this).Rebuildable)) });
                    if (*((*(unsafe {
                        SelectedObjectsType::operator_index(
                            &raw mut (*CurrentObject_16_get_mut()),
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
                            GadgetClass::Set_Direction(
                                &raw mut (*(*this).FacingDial),
                                (*((*(unsafe {
                                    SelectedObjectsType::operator_index(
                                        &raw mut (*CurrentObject_16_get_mut()),
                                        0,
                                    )
                                })) as *mut TechnoClass))
                                    .PrimaryFacing,
                            )
                        });
                        (unsafe { Add_A_Button(&mut (*(*this).FacingDial)) });
                    }
                    break 'switch;
                }
                _ => {}
            }
        };
        (unsafe { Add_A_Button(&mut (*(*this).BaseGauge)) });
        (unsafe { Add_A_Button(&mut (*(*this).BaseLabel)) });
        (unsafe { Add_A_Button(&mut (*(*this).MapArea)) });
    }
pub unsafe fn Grab_Object(this: *mut Self) {
        let mut cell: i32 = 0_i32;
        if ((unsafe {
            SelectedObjectsType::Count(
                &raw const (*CurrentObject_16_get_mut()),
            )
        }) != 0)
        {
            (*this).GrabbedObject = (*(unsafe {
                SelectedObjectsType::operator_index(
                    &raw mut (*CurrentObject_16_get_mut()),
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
            }) == (anon_13_RTTI_BUILDING as i32))
                || ((unsafe {
                    ObjectClass::What_Am_I(&raw const (*((*this).GrabbedObject).cast_const()))
                }) == (anon_13_RTTI_TERRAIN as i32))
            {
                new_coord = (unsafe { Coord_Whole(new_coord) });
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
            }) == (anon_13_RTTI_BUILDING as i32))
                && (!(unsafe {
                    BaseClass::Get_Node(
                        &raw mut (*Base_15_get_mut()),
                        ((*this).GrabbedObject as *mut BuildingClass),
                    )
                })
                .is_null())
            {
                (*(unsafe {
                    BaseClass::Get_Node(
                        &raw mut (*Base_15_get_mut()),
                        ((*this).GrabbedObject as *mut BuildingClass),
                    )
                }))
                .Cell = (unsafe { Coord_Cell(new_coord) });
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
pub unsafe fn Change_House(this: *mut Self, mut newhouse: HousesType) -> bool {
        let mut tp: *mut TechnoClass = std::ptr::null_mut();
        if !((unsafe {
            SelectedObjectsType::Count(
                &raw const (*CurrentObject_16_get_mut()),
            )
        }) != 0)
        {
            return (false);
        }
        if !(unsafe {
            ObjectClass::Is_Techno(
                &raw const (*(*(unsafe {
                    SelectedObjectsType::operator_index(
                        &raw mut (*CurrentObject_16_get_mut()),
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
                        &raw mut (*CurrentObject_16_get_mut()),
                        0,
                    )
                }))
                .cast_const()),
            )
        }) == (anon_13_RTTI_BUILDING as i32))
            && (unsafe {
                BaseClass::Is_Node(
                    &raw mut (*Base_15_get_mut()),
                    ((*(unsafe {
                        SelectedObjectsType::operator_index(
                            &raw mut (*CurrentObject_16_get_mut()),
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
                &raw mut (*CurrentObject_16_get_mut()),
                0,
            )
        })) as *mut TechnoClass);
        (*tp).House = (unsafe { HouseClass::As_Pointer((newhouse as i32)) });
        (*tp).IsOwnedByPlayer = false;
        if (((*tp).House) == (*PlayerPtr_14_get_mut())) {
            (*tp).IsOwnedByPlayer = true;
        }
        return (true);
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *record_23_get();
    *ObjectTable_24_get();
    *TypeTable_25_get();
    *HouseTable_26_get();
    *KeyboardInstance_27_get();
    *PlayerPtr_14_get();
    *Base_15_get();
    *CurrentObject_16_get();
    *Keyboard_17_get();
    *HidPage_18_get();
    *Map_21_get();
    *ScenarioInit_22_get();
    *HealthBuf_19_get();
    *MapEditMissions_20_get();
}
