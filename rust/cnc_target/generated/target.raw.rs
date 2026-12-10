extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type RTTIType = u8;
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
pub struct anon_0 {
    pub Mantissa: u32,
    pub Exponent: u32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union TARGET_COMPOSITE {
    pub Target: i32,
    pub Sub: anon_0,
}
impl Default for TARGET_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub unsafe fn Build_Target_1(mut kind: RTTIType, mut value: i32) -> i32 {
    let mut target: TARGET_COMPOSITE = <TARGET_COMPOSITE>::default();
    target.Target = 0;
    target.Sub.Exponent = (kind as u32);
    target.Sub.Mantissa = (value as u32);
    return (target.Target);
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
pub struct anon_2 {
    pub Lepton: u8,
    pub Cell: u8,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union LEPTON_COMPOSITE {
    pub Raw: u16,
    pub Sub: anon_2,
}
impl Default for LEPTON_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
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
pub struct anon_3 {
    pub X: LEPTON_COMPOSITE,
    pub Y: LEPTON_COMPOSITE,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union COORD_COMPOSITE {
    pub Coord: u32,
    pub Sub: anon_3,
}
impl Default for COORD_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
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
pub struct anon_4 {
    pub X: u32,
    pub Y: u32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union CELL_COMPOSITE {
    pub Cell: i16,
    pub Sub: anon_4,
}
impl Default for CELL_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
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
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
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
pub struct AbstractClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub TargetCoord: u32,
    pub DockingCoord: u32,
    pub TargetCoordCalls: i32,
    pub DockingCoordCalls: i32,
}
impl AbstractClass {
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        (*(&raw const (*this).TargetCoordCalls).cast_mut()).postfix_inc();
        return ((*this).TargetCoord);
    }
    pub unsafe fn Docking_Coord(this: *const Self) -> u32 {
        (*(&raw const (*this).DockingCoordCalls).cast_mut()).postfix_inc();
        return ((*this).DockingCoord);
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
pub struct ObjectClass {}
impl ObjectClass {
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (((((((*this).RTTI as i32) == (RTTIType_RTTI_BUILDING as i32))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_UNIT as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_INFANTRY as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_VESSEL as i32)))
            || (((*this).RTTI as i32) == (RTTIType_RTTI_AIRCRAFT as i32)));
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
pub struct TechnoClass {}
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
pub struct InfantryClass {}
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
pub struct UnitClass {}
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
pub struct VesselClass {}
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
pub struct AircraftClass {}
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
pub struct TerrainClass {}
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
pub struct BulletClass {}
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
pub struct AnimClass {}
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
pub struct OverlayClass {}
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
pub struct SmudgeClass {}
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
pub struct TriggerClass {}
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
pub struct TeamClass {}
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
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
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
pub struct TeamTypeClass {}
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
pub struct TriggerTypeClass {}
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
pub struct TechnoTypeClass {}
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
pub struct InfantryTypeClass {}
impl InfantryTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut InfantryTypeClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut Slots_5))
            [((type_) & (63)) as usize]);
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
pub struct UnitTypeClass {}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut UnitTypeClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut Slots_6))
            [((type_) & (63)) as usize]);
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
pub struct VesselTypeClass {}
impl VesselTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut VesselTypeClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut Slots_7))
            [((type_) & (63)) as usize]);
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
pub struct AircraftTypeClass {}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut AircraftTypeClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut Slots_8))
            [((type_) & (63)) as usize]);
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
pub struct BuildingTypeClass {}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut BuildingTypeClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut Slots_9))
            [((type_) & (63)) as usize]);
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
pub struct BulletTypeClass {}
impl BulletTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut BulletTypeClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut Slots_10))
            [((type_) & (63)) as usize]);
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
pub struct OverlayTypeClass {}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut OverlayTypeClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut Slots_11))
            [((type_) & (63)) as usize]);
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
pub struct SmudgeTypeClass {}
impl SmudgeTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut SmudgeTypeClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut Slots_12))
            [((type_) & (63)) as usize]);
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
pub struct TerrainTypeClass {}
impl TerrainTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut TerrainTypeClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut Slots_13))
            [((type_) & (63)) as usize]);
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
pub struct AnimTypeClass {}
impl AnimTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *mut AnimTypeClass {
        return &mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut Slots_14))
            [((type_) & (63)) as usize]);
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
pub struct CellClass {
    pub ID: i16,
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
pub struct MapEditClass {
    pub Cells: [CellClass; 16384],
}
impl MapEditClass {
    pub unsafe fn operator_index(this: *mut Self, mut index: i16) -> *mut CellClass {
        return &mut ((*this).Cells[((index as i32) & (16383)) as usize]);
    }
}
impl Default for MapEditClass {
    fn default() -> Self {
        unsafe {
            MapEditClass {
                Cells: [<CellClass>::default(); 16384],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_AircraftClass_ {
    pub Slots: [AircraftClass; 64],
}
impl TFixedIHeapClass_AircraftClass_ {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut AircraftClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Slots[(index) as usize] as *mut AircraftClass);
    }
}
impl Default for TFixedIHeapClass_AircraftClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_AircraftClass_ {
                Slots: [<AircraftClass>::default(); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_AnimClass_ {
    pub Slots: [AnimClass; 64],
}
impl TFixedIHeapClass_AnimClass_ {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut AnimClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Slots[(index) as usize] as *mut AnimClass);
    }
}
impl Default for TFixedIHeapClass_AnimClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_AnimClass_ {
                Slots: [<AnimClass>::default(); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_BuildingClass_ {
    pub Slots: [BuildingClass; 64],
}
impl TFixedIHeapClass_BuildingClass_ {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Slots[(index) as usize] as *mut BuildingClass);
    }
}
impl Default for TFixedIHeapClass_BuildingClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_BuildingClass_ {
                Slots: [<BuildingClass>::default(); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_BulletClass_ {
    pub Slots: [BulletClass; 64],
}
impl TFixedIHeapClass_BulletClass_ {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut BulletClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Slots[(index) as usize] as *mut BulletClass);
    }
}
impl Default for TFixedIHeapClass_BulletClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_BulletClass_ {
                Slots: [<BulletClass>::default(); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_InfantryClass_ {
    pub Slots: [InfantryClass; 64],
}
impl TFixedIHeapClass_InfantryClass_ {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut InfantryClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Slots[(index) as usize] as *mut InfantryClass);
    }
}
impl Default for TFixedIHeapClass_InfantryClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_InfantryClass_ {
                Slots: [<InfantryClass>::default(); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_OverlayClass_ {
    pub Slots: [OverlayClass; 64],
}
impl TFixedIHeapClass_OverlayClass_ {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut OverlayClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Slots[(index) as usize] as *mut OverlayClass);
    }
}
impl Default for TFixedIHeapClass_OverlayClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_OverlayClass_ {
                Slots: [<OverlayClass>::default(); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_SmudgeClass_ {
    pub Slots: [SmudgeClass; 64],
}
impl TFixedIHeapClass_SmudgeClass_ {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut SmudgeClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Slots[(index) as usize] as *mut SmudgeClass);
    }
}
impl Default for TFixedIHeapClass_SmudgeClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_SmudgeClass_ {
                Slots: [<SmudgeClass>::default(); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TeamClass_ {
    pub Slots: [TeamClass; 64],
}
impl TFixedIHeapClass_TeamClass_ {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut TeamClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Slots[(index) as usize] as *mut TeamClass);
    }
}
impl Default for TFixedIHeapClass_TeamClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_TeamClass_ {
                Slots: [<TeamClass>::default(); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TeamTypeClass_ {
    pub Slots: [TeamTypeClass; 64],
}
impl TFixedIHeapClass_TeamTypeClass_ {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut TeamTypeClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Slots[(index) as usize] as *mut TeamTypeClass);
    }
}
impl Default for TFixedIHeapClass_TeamTypeClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_TeamTypeClass_ {
                Slots: [<TeamTypeClass>::default(); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TerrainClass_ {
    pub Slots: [TerrainClass; 64],
}
impl TFixedIHeapClass_TerrainClass_ {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut TerrainClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Slots[(index) as usize] as *mut TerrainClass);
    }
}
impl Default for TFixedIHeapClass_TerrainClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_TerrainClass_ {
                Slots: [<TerrainClass>::default(); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TriggerClass_ {
    pub Slots: [TriggerClass; 64],
}
impl TFixedIHeapClass_TriggerClass_ {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut TriggerClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Slots[(index) as usize] as *mut TriggerClass);
    }
}
impl Default for TFixedIHeapClass_TriggerClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_TriggerClass_ {
                Slots: [<TriggerClass>::default(); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_UnitClass_ {
    pub Slots: [UnitClass; 64],
}
impl TFixedIHeapClass_UnitClass_ {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut UnitClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Slots[(index) as usize] as *mut UnitClass);
    }
}
impl Default for TFixedIHeapClass_UnitClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_UnitClass_ {
                Slots: [<UnitClass>::default(); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_VesselClass_ {
    pub Slots: [VesselClass; 64],
}
impl TFixedIHeapClass_VesselClass_ {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut VesselClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Slots[(index) as usize] as *mut VesselClass);
    }
}
impl Default for TFixedIHeapClass_VesselClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_VesselClass_ {
                Slots: [<VesselClass>::default(); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass_TriggerTypeClass_ {
    pub Slots: [TriggerTypeClass; 64],
}
impl TFixedIHeapClass_TriggerTypeClass_ {
    pub unsafe fn Raw_Ptr(this: *mut Self, mut index: i32) -> *mut TriggerTypeClass {
        if ((index) < (0)) || ((index) >= (64)) {
            return std::ptr::null_mut();
        }
        return (&mut (*this).Slots[(index) as usize] as *mut TriggerTypeClass);
    }
}
impl Default for TFixedIHeapClass_TriggerTypeClass_ {
    fn default() -> Self {
        unsafe {
            TFixedIHeapClass_TriggerTypeClass_ {
                Slots: [<TriggerTypeClass>::default(); 64],
            }
        }
    }
}
pub unsafe fn XY_Coord_30(mut x: u16, mut y: u16) -> u32 {
    let mut coord: COORD_COMPOSITE = <COORD_COMPOSITE>::default();
    coord.Sub.X.Raw = x;
    coord.Sub.Y.Raw = y;
    return (coord.Coord);
}
pub unsafe fn Coord_X_31(mut coord: u32) -> u16 {
    return ((coord).Sub.X.Raw);
}
pub unsafe fn Coord_Y_32(mut coord: u32) -> u16 {
    return ((coord).Sub.Y.Raw);
}
pub unsafe fn Cell_X_33(mut cell: i16) -> i32 {
    return (((cell).Sub.X) as i32);
}
pub unsafe fn Cell_Y_34(mut cell: i16) -> i32 {
    return (((cell).Sub.Y) as i32);
}
pub unsafe fn Cell_Coord_35(mut cell: i16) -> u32 {
    let mut coord: COORD_COMPOSITE = <COORD_COMPOSITE>::default();
    coord.Sub.X.Sub.Cell = (((cell).Sub.X) as u8);
    coord.Sub.X.Sub.Lepton = (((256) / (2)) as u8);
    coord.Sub.Y.Sub.Cell = (((cell).Sub.Y) as u8);
    coord.Sub.Y.Sub.Lepton = (((256) / (2)) as u8);
    return (coord.Coord);
}
pub unsafe fn Coord_Cell_36(mut coord: u32) -> i16 {
    let mut cell: CELL_COMPOSITE = <CELL_COMPOSITE>::default();
    cell.Cell = 0_i16;
    cell.Sub.X = ((coord).Sub.X.Sub.Cell as u32);
    cell.Sub.Y = ((coord).Sub.Y.Sub.Cell as u32);
    return (cell.Cell);
}
pub unsafe fn Target_Kind_37(mut a: i32) -> RTTIType {
    return (((a).Sub.Exponent) as RTTIType);
}
pub unsafe fn Target_Value_38(mut a: i32) -> u32 {
    return ((a).Sub.Mantissa);
}
pub unsafe fn Is_Target_Team_39(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_TEAM as i32));
}
pub unsafe fn Is_Target_TeamType_40(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_TEAMTYPE as i32));
}
pub unsafe fn Is_Target_Trigger_41(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_TRIGGER as i32));
}
pub unsafe fn Is_Target_TriggerType_42(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_TRIGGERTYPE as i32));
}
pub unsafe fn Is_Target_Infantry_43(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_INFANTRY as i32));
}
pub unsafe fn Is_Target_Bullet_44(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_BULLET as i32));
}
pub unsafe fn Is_Target_Terrain_45(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_TERRAIN as i32));
}
pub unsafe fn Is_Target_Cell_46(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_CELL as i32));
}
pub unsafe fn Is_Target_Unit_47(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_UNIT as i32));
}
pub unsafe fn Is_Target_Vessel_48(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_VESSEL as i32));
}
pub unsafe fn Is_Target_Building_49(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_BUILDING as i32));
}
pub unsafe fn Is_Target_Template_50(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_TEMPLATE as i32));
}
pub unsafe fn Is_Target_Aircraft_51(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_AIRCRAFT as i32));
}
pub unsafe fn Is_Target_Animation_52(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_ANIM as i32));
}
pub unsafe fn Is_Target_Object_53(mut a: i32) -> bool {
    return ((((((((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_TERRAIN as i32))
        || (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_UNIT as i32)))
        || (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_VESSEL as i32)))
        || (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_INFANTRY as i32)))
        || (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_BUILDING as i32)))
        || (((unsafe { Target_Kind_37(a) }) as i32) == (RTTIType_RTTI_AIRCRAFT as i32)));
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
#[cpp_into(RTTIType, to_RTTIType)]
pub struct xTargetClass {
    Target: TARGET_COMPOSITE,
}
impl xTargetClass {
    pub unsafe fn to_RTTIType(this: *const Self) -> RTTIType {
        return (((*this).Target.Sub.Exponent) as RTTIType);
    }
    pub unsafe fn operator_eq(this: *mut Self, tgt: *mut xTargetClass) -> i32 {
        return (if (((*tgt).Target.Target) == ((*this).Target.Target)) {
            1
        } else {
            0
        });
    }
    pub unsafe fn As_TARGET(this: *const Self) -> i32 {
        return ((*this).Target.Target);
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        return ((*this).Target.Sub.Mantissa);
    }
    pub unsafe fn Invalidate(this: *mut Self) {
        (*this).Target.Sub.Exponent = (RTTIType_RTTI_NONE as u32);
        (*this).Target.Sub.Mantissa = (-1_i32 as u32);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (((*this).Target.Sub.Exponent as i32) != (RTTIType_RTTI_NONE as i32));
    }
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((*this).Target.Target);
    }
    pub unsafe fn As_TriggerType(this: *const Self) -> *mut TriggerTypeClass {
        if (((unsafe { xTargetClass::to_RTTIType(&raw const (*this)) }) as i32)
            == (RTTIType_RTTI_TRIGGERTYPE as i32))
        {
            return ((unsafe { xTargetClass::As_TypeClass(this) }) as *mut TriggerTypeClass);
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn As_TeamType(this: *const Self) -> *mut TeamTypeClass {
        if (((unsafe { xTargetClass::to_RTTIType(&raw const (*this)) }) as i32)
            == (RTTIType_RTTI_TEAMTYPE as i32))
        {
            return ((unsafe { xTargetClass::As_TypeClass(this) }) as *mut TeamTypeClass);
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn As_Terrain(this: *const Self, mut check_active: bool) -> *mut TerrainClass {
        if (((unsafe { xTargetClass::to_RTTIType(&raw const (*this)) }) as i32)
            == (RTTIType_RTTI_TERRAIN as i32))
        {
            return ((unsafe { xTargetClass::As_Abstract(this, check_active) })
                as *mut TerrainClass);
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn As_Bullet(this: *const Self, mut check_active: bool) -> *mut BulletClass {
        if (((unsafe { xTargetClass::to_RTTIType(&raw const (*this)) }) as i32)
            == (RTTIType_RTTI_BULLET as i32))
        {
            return ((unsafe { xTargetClass::As_Abstract(this, check_active) })
                as *mut BulletClass);
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn As_Anim(this: *const Self, mut check_active: bool) -> *mut AnimClass {
        if (((unsafe { xTargetClass::to_RTTIType(&raw const (*this)) }) as i32)
            == (RTTIType_RTTI_ANIM as i32))
        {
            return ((unsafe { xTargetClass::As_Abstract(this, check_active) }) as *mut AnimClass);
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn As_Team(this: *const Self, mut check_active: bool) -> *mut TeamClass {
        if (((unsafe { xTargetClass::to_RTTIType(&raw const (*this)) }) as i32)
            == (RTTIType_RTTI_TEAM as i32))
        {
            return ((unsafe { xTargetClass::As_Abstract(this, check_active) }) as *mut TeamClass);
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn As_Infantry(this: *const Self, mut check_active: bool) -> *mut InfantryClass {
        if (((unsafe { xTargetClass::to_RTTIType(&raw const (*this)) }) as i32)
            == (RTTIType_RTTI_INFANTRY as i32))
        {
            return ((unsafe { xTargetClass::As_Techno(this, check_active) })
                as *mut InfantryClass);
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn As_Unit(this: *const Self, mut check_active: bool) -> *mut UnitClass {
        if (((unsafe { xTargetClass::to_RTTIType(&raw const (*this)) }) as i32)
            == (RTTIType_RTTI_UNIT as i32))
        {
            return ((unsafe { xTargetClass::As_Techno(this, check_active) }) as *mut UnitClass);
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn As_Building(this: *const Self, mut check_active: bool) -> *mut BuildingClass {
        if (((unsafe { xTargetClass::to_RTTIType(&raw const (*this)) }) as i32)
            == (RTTIType_RTTI_BUILDING as i32))
        {
            return ((unsafe { xTargetClass::As_Techno(this, check_active) })
                as *mut BuildingClass);
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn As_Aircraft(this: *const Self, mut check_active: bool) -> *mut AircraftClass {
        if (((unsafe { xTargetClass::to_RTTIType(&raw const (*this)) }) as i32)
            == (RTTIType_RTTI_AIRCRAFT as i32))
        {
            return ((unsafe { xTargetClass::As_Techno(this, check_active) })
                as *mut AircraftClass);
        }
        return std::ptr::null_mut();
    }
    pub unsafe fn As_Vessel(this: *const Self, mut check_active: bool) -> *mut VesselClass {
        if (((unsafe { xTargetClass::to_RTTIType(&raw const (*this)) }) as i32)
            == (RTTIType_RTTI_VESSEL as i32))
        {
            return ((unsafe { xTargetClass::As_Techno(this, check_active) }) as *mut VesselClass);
        }
        return std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
#[cpp_from(i16, construct_2, value)]
#[cpp_from(i32, construct_3, value)]
#[cpp_from(*const AbstractClass , construct_4, value)]
#[cpp_from(*const AbstractTypeClass , construct_5, value)]
#[cpp_from(*const CellClass , construct_6, value)]
pub struct TargetClass {}
impl TargetClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {}
    pub unsafe fn construct_7(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (*this).Target.Sub.Exponent = (rtti as u32);
        (*this).Target.Sub.Mantissa = (id as u32);
    }
    pub unsafe fn construct_2(this: *mut Self, mut cell: i16) {
        (*this).Target.Sub.Exponent = (RTTIType_RTTI_CELL as u32);
        (*this).Target.Sub.Mantissa = (cell as u32);
    }
    pub unsafe fn construct_3(this: *mut Self, mut target: i32) {
        (*this).Target.Target = target;
    }
    pub unsafe fn construct_4(this: *mut Self, mut ptr: *const AbstractClass) {
        if !((ptr).is_null()) {
            (*this).Target.Sub.Exponent = ((*ptr).RTTI as u32);
            (*this).Target.Sub.Mantissa = ((*ptr).ID as u32);
        } else {
            (*this).Target.Sub.Exponent = (RTTIType_RTTI_NONE as u32);
        }
    }
    pub unsafe fn construct_5(this: *mut Self, mut ptr: *const AbstractTypeClass) {
        if !((ptr).is_null()) {
            (*this).Target.Sub.Exponent = ((*ptr).RTTI as u32);
            (*this).Target.Sub.Mantissa = ((*ptr).ID as u32);
        } else {
            (*this).Target.Sub.Exponent = (RTTIType_RTTI_NONE as u32);
        }
    }
    pub unsafe fn construct_6(this: *mut Self, mut ptr: *const CellClass) {
        if !((ptr).is_null()) {
            (*this).Target.Sub.Exponent = (RTTIType_RTTI_CELL as u32);
            (*this).Target.Sub.Mantissa = ((*ptr).ID as u32);
        } else {
            (*this).Target.Sub.Exponent = (RTTIType_RTTI_NONE as u32);
        }
    }
}
impl DefaultConstructibleUnsafe for TargetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (unsafe { xTargetClass::Invalidate(this) });
    }
}
impl Default for TargetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TargetClass = <TargetClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl TargetClass {}
impl TargetClass {}
impl TargetClass {}
impl TargetClass {}
impl xTargetClass {
    pub unsafe fn As_Cell(this: *const Self) -> *mut CellClass {
        if (((*this).Target.Sub.Exponent as i32) == (RTTIType_RTTI_CELL as i32)) {
            return (&mut (*(unsafe {
                MapEditClass::operator_index(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)),
                    ((*this).Target.Sub.Mantissa as i16),
                )
            })) as *mut CellClass);
        }
        return std::ptr::null_mut();
    }
}
pub unsafe fn As_Trigger_54(mut target: i32, mut check_active: bool) -> *mut TriggerClass {
    let mut trigger: *mut TriggerClass = if (unsafe { Is_Target_Trigger_41(target) }) {
        (unsafe {
            TFixedIHeapClass_TriggerClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_26)),
                ((unsafe { Target_Value_38(target) }) as i32),
            )
        })
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((trigger).is_null()))) && (!((*trigger).IsActive != 0)) {
        trigger = std::ptr::null_mut();
    }
    return (trigger);
}
pub unsafe fn As_Team_55(mut target: i32, mut check_active: bool) -> *mut TeamClass {
    let mut team: *mut TeamClass = if (unsafe { Is_Target_Team_39(target) }) {
        (unsafe {
            TFixedIHeapClass_TeamClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_23)),
                ((unsafe { Target_Value_38(target) }) as i32),
            )
        })
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((team).is_null()))) && (!((*team).IsActive != 0)) {
        team = std::ptr::null_mut();
    }
    return (team);
}
pub unsafe fn As_TeamType_56(mut target: i32) -> *mut TeamTypeClass {
    return (if (unsafe { Is_Target_TeamType_40(target) }) {
        (unsafe {
            TFixedIHeapClass_TeamTypeClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_24)),
                ((unsafe { Target_Value_38(target) }) as i32),
            )
        })
    } else {
        std::ptr::null_mut()
    });
}
pub unsafe fn As_Animation_57(mut target: i32, mut check_active: bool) -> *mut AnimClass {
    let mut anim: *mut AnimClass = if (unsafe { Is_Target_Animation_52(target) }) {
        (unsafe {
            TFixedIHeapClass_AnimClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_17)),
                ((unsafe { Target_Value_38(target) }) as i32),
            )
        })
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((anim).is_null()))) && (!((*anim).IsActive != 0)) {
        anim = std::ptr::null_mut();
    }
    return (anim);
}
pub unsafe fn As_Bullet_58(mut target: i32, mut check_active: bool) -> *mut BulletClass {
    let mut bullet: *mut BulletClass = if (unsafe { Is_Target_Bullet_44(target) }) {
        (unsafe {
            TFixedIHeapClass_BulletClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_19)),
                ((unsafe { Target_Value_38(target) }) as i32),
            )
        })
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((bullet).is_null()))) && (!((*bullet).IsActive != 0)) {
        bullet = std::ptr::null_mut();
    }
    return (bullet);
}
pub unsafe fn As_Aircraft_59(mut target: i32, mut check_active: bool) -> *mut AircraftClass {
    let mut aircraft: *mut AircraftClass = if (unsafe { Is_Target_Aircraft_51(target) }) {
        (unsafe {
            TFixedIHeapClass_AircraftClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_16)),
                ((unsafe { Target_Value_38(target) }) as i32),
            )
        })
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((aircraft).is_null()))) && (!((*aircraft).IsActive != 0)) {
        aircraft = std::ptr::null_mut();
    }
    return (aircraft);
}
pub unsafe fn As_Techno_60(mut target: i32, mut check_active: bool) -> *mut TechnoClass {
    let mut obj: *mut ObjectClass = (unsafe { As_Object_61(target, check_active) });
    if (!(obj).is_null()) && (unsafe { ObjectClass::Is_Techno(&raw const (*(obj).cast_const())) }) {
        return (obj as *mut TechnoClass);
    }
    return std::ptr::null_mut();
}
pub unsafe fn As_Object_61(mut target: i32, mut check_active: bool) -> *mut ObjectClass {
    let mut val: i32 = ((unsafe { Target_Value_38(target) }) as i32);
    let mut object: *mut ObjectClass = std::ptr::null_mut();
    'switch: {
        match { ((unsafe { Target_Kind_37(target) }) as i32) } {
            __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                object = (unsafe {
                    TFixedIHeapClass_InfantryClass_::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_20)),
                        val,
                    )
                });
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                object = (unsafe {
                    TFixedIHeapClass_UnitClass_::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_27)),
                        val,
                    )
                });
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_VESSEL as i32) => {
                object = (unsafe {
                    TFixedIHeapClass_VesselClass_::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_28)),
                        val,
                    )
                });
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                object = (unsafe {
                    TFixedIHeapClass_BuildingClass_::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_18)),
                        val,
                    )
                });
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                object = (unsafe {
                    TFixedIHeapClass_AircraftClass_::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_16)),
                        val,
                    )
                });
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_TERRAIN as i32) => {
                object = (unsafe {
                    TFixedIHeapClass_TerrainClass_::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_25)),
                        val,
                    )
                });
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_BULLET as i32) => {
                object = (unsafe {
                    TFixedIHeapClass_BulletClass_::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_19)),
                        val,
                    )
                });
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_ANIM as i32) => {
                object = (unsafe {
                    TFixedIHeapClass_AnimClass_::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_17)),
                        val,
                    )
                });
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    if ((check_active) && (!((object).is_null()))) && (!((*object).IsActive != 0)) {
        object = std::ptr::null_mut();
    }
    return (object);
}
pub unsafe fn As_Unit_62(mut target: i32, mut check_active: bool) -> *mut UnitClass {
    let mut unit: *mut UnitClass = if (unsafe { Is_Target_Unit_47(target) }) {
        (unsafe {
            TFixedIHeapClass_UnitClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_27)),
                ((unsafe { Target_Value_38(target) }) as i32),
            )
        })
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((unit).is_null()))) && (!((*unit).IsActive != 0)) {
        unit = std::ptr::null_mut();
    }
    return (unit);
}
pub unsafe fn As_Vessel_63(mut target: i32, mut check_active: bool) -> *mut VesselClass {
    let mut vessel: *mut VesselClass = if (unsafe { Is_Target_Vessel_48(target) }) {
        (unsafe {
            TFixedIHeapClass_VesselClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_28)),
                ((unsafe { Target_Value_38(target) }) as i32),
            )
        })
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((vessel).is_null()))) && (!((*vessel).IsActive != 0)) {
        vessel = std::ptr::null_mut();
    }
    return (vessel);
}
pub unsafe fn As_Infantry_64(mut target: i32, mut check_active: bool) -> *mut InfantryClass {
    let mut infantry: *mut InfantryClass = if (unsafe { Is_Target_Infantry_43(target) }) {
        (unsafe {
            TFixedIHeapClass_InfantryClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_20)),
                ((unsafe { Target_Value_38(target) }) as i32),
            )
        })
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((infantry).is_null()))) && (!((*infantry).IsActive != 0)) {
        infantry = std::ptr::null_mut();
    }
    return (infantry);
}
pub unsafe fn As_Building_65(mut target: i32, mut check_active: bool) -> *mut BuildingClass {
    let mut building: *mut BuildingClass = if (unsafe { Is_Target_Building_49(target) }) {
        (unsafe {
            TFixedIHeapClass_BuildingClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_18)),
                ((unsafe { Target_Value_38(target) }) as i32),
            )
        })
    } else {
        std::ptr::null_mut()
    };
    if ((check_active) && (!((building).is_null()))) && (!((*building).IsActive != 0)) {
        building = std::ptr::null_mut();
    }
    return (building);
}
pub unsafe fn Target_Legal_66(mut target: i32) -> bool {
    if ((target) == (0 as i32)) {
        return (false);
    }
    let mut obj: *mut ObjectClass = (unsafe { As_Object_61(target, false) });
    if !(obj).is_null() {
        return (((*obj).IsActive) != 0);
    }
    return (true);
}
pub unsafe fn As_Cell_67(mut target: i32) -> i16 {
    return (unsafe { Coord_Cell_36((unsafe { As_Coord_68(target) })) });
}
pub unsafe fn As_Coord_68(mut target: i32) -> u32 {
    if (unsafe { Target_Legal_66(target) }) {
        if (unsafe { Is_Target_Cell_46(target) }) {
            let mut v: i32 = ((unsafe { Target_Value_38(target) }) as i32);
            let mut x: i32 = ((((v) & (4095)) << (4)) + (8));
            let mut y: i32 = (((((v) >> (12)) & (4095)) << (4)) + (8));
            return (unsafe { XY_Coord_30((x as u16), (y as u16)) });
        }
        let mut obj: *mut ObjectClass = (unsafe { As_Object_61(target, true) });
        if !((obj).is_null()) {
            assert!(((*obj).IsActive != 0));
            return (unsafe { AbstractClass::Target_Coord(&raw const (*obj)) });
        }
    }
    return ((0_i64) as u32);
}
pub unsafe fn As_Movement_Coord_69(mut target: i32) -> u32 {
    if (unsafe { Target_Legal_66(target) }) {
        if (unsafe { Is_Target_Cell_46(target) }) {
            return (unsafe { Cell_Coord_35(((unsafe { Target_Value_38(target) }) as i16)) });
        }
        let mut obj: *mut ObjectClass = (unsafe { As_Object_61(target, true) });
        if !(obj).is_null() {
            return (unsafe { AbstractClass::Docking_Coord(&raw const (*obj)) });
        }
    }
    return ((0_i64) as u32);
}
impl xTargetClass {
    pub unsafe fn As_Abstract(this: *const Self, mut check_active: bool) -> *mut AbstractClass {
        let mut abst: *mut AbstractClass = std::ptr::null_mut();
        'switch: {
            match { ((unsafe { xTargetClass::to_RTTIType(&raw const (*this)) }) as i32) } {
                __v if __v == (RTTIType_RTTI_TEAM as i32) => {
                    abst = (unsafe {
                        TFixedIHeapClass_TeamClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_23)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BULLET as i32) => {
                    abst = (unsafe {
                        TFixedIHeapClass_BulletClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_19)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_OVERLAY as i32) => {
                    abst = (unsafe {
                        TFixedIHeapClass_OverlayClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_21)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_SMUDGE as i32) => {
                    abst = (unsafe {
                        TFixedIHeapClass_SmudgeClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_22)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                    abst = (unsafe {
                        TFixedIHeapClass_UnitClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_27)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_VESSEL as i32) => {
                    abst = (unsafe {
                        TFixedIHeapClass_VesselClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_28)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    abst = (unsafe {
                        TFixedIHeapClass_BuildingClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_18)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                    abst = (unsafe {
                        TFixedIHeapClass_InfantryClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_20)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                    abst = (unsafe {
                        TFixedIHeapClass_AircraftClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_16)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_TERRAIN as i32) => {
                    abst = (unsafe {
                        TFixedIHeapClass_TerrainClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_25)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_ANIM as i32) => {
                    abst = (unsafe {
                        TFixedIHeapClass_AnimClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_17)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        if ((check_active) && (!((abst).is_null()))) && (!((*abst).IsActive != 0)) {
            abst = std::ptr::null_mut();
        }
        return (abst);
    }
}
impl xTargetClass {
    pub unsafe fn As_TypeClass(this: *const Self) -> *mut AbstractTypeClass {
        'switch: {
            match { ((unsafe { xTargetClass::to_RTTIType(&raw const (*this)) }) as i32) } {
                __v if __v == (RTTIType_RTTI_TEAMTYPE as i32) => {
                    return (unsafe {
                        TFixedIHeapClass_TeamTypeClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_24)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                }
                __v if __v == (RTTIType_RTTI_TRIGGERTYPE as i32) => {
                    return (unsafe {
                        TFixedIHeapClass_TriggerTypeClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TriggerTypes_29,
                            )),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                }
                __v if __v == (RTTIType_RTTI_BULLETTYPE as i32) => {
                    return ((unsafe {
                        BulletTypeClass::As_Reference(
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    }) as *mut BulletTypeClass);
                }
                __v if __v == (RTTIType_RTTI_OVERLAY as i32) => {
                    return ((unsafe {
                        OverlayTypeClass::As_Reference(
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    }) as *mut OverlayTypeClass);
                }
                __v if __v == (RTTIType_RTTI_SMUDGE as i32) => {
                    return ((unsafe {
                        SmudgeTypeClass::As_Reference(
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    }) as *mut SmudgeTypeClass);
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                    return ((unsafe {
                        UnitTypeClass::As_Reference(((unsafe { xTargetClass::Value(this) }) as i32))
                    }) as *mut UnitTypeClass);
                }
                __v if __v == (RTTIType_RTTI_VESSEL as i32) => {
                    return ((unsafe {
                        VesselTypeClass::As_Reference(
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    }) as *mut VesselTypeClass);
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    return ((unsafe {
                        BuildingTypeClass::As_Reference(
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    }) as *mut BuildingTypeClass);
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                    return ((unsafe {
                        InfantryTypeClass::As_Reference(
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    }) as *mut InfantryTypeClass);
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                    return ((unsafe {
                        AircraftTypeClass::As_Reference(
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    }) as *mut AircraftTypeClass);
                }
                __v if __v == (RTTIType_RTTI_TERRAIN as i32) => {
                    return ((unsafe {
                        TerrainTypeClass::As_Reference(
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    }) as *mut TerrainTypeClass);
                }
                __v if __v == (RTTIType_RTTI_ANIM as i32) => {
                    return ((unsafe {
                        AnimTypeClass::As_Reference(((unsafe { xTargetClass::Value(this) }) as i32))
                    }) as *mut AnimTypeClass);
                }
                _ => {
                    break 'switch;
                }
            }
        };
        return std::ptr::null_mut();
    }
}
impl xTargetClass {
    pub unsafe fn As_Techno(this: *const Self, mut check_active: bool) -> *mut TechnoClass {
        let mut techno: *mut TechnoClass = std::ptr::null_mut();
        'switch: {
            match { ((unsafe { xTargetClass::to_RTTIType(&raw const (*this)) }) as i32) } {
                __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                    techno = (unsafe {
                        TFixedIHeapClass_UnitClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_27)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_VESSEL as i32) => {
                    techno = (unsafe {
                        TFixedIHeapClass_VesselClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_28)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    techno = (unsafe {
                        TFixedIHeapClass_BuildingClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_18)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                    techno = (unsafe {
                        TFixedIHeapClass_InfantryClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_20)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                    techno = (unsafe {
                        TFixedIHeapClass_AircraftClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_16)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        if ((check_active) && (!((techno).is_null()))) && (!((*techno).IsActive != 0)) {
            techno = std::ptr::null_mut();
        }
        return (techno);
    }
}
impl xTargetClass {
    pub unsafe fn As_Object(this: *const Self, mut check_active: bool) -> *mut ObjectClass {
        let mut object: *mut ObjectClass = std::ptr::null_mut();
        'switch: {
            match { ((unsafe { xTargetClass::to_RTTIType(&raw const (*this)) }) as i32) } {
                __v if __v == (RTTIType_RTTI_TERRAIN as i32) => {
                    object = (unsafe {
                        TFixedIHeapClass_TerrainClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_25)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_SMUDGE as i32) => {
                    object = (unsafe {
                        TFixedIHeapClass_SmudgeClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_22)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_OVERLAY as i32) => {
                    object = (unsafe {
                        TFixedIHeapClass_OverlayClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_21)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BULLET as i32) => {
                    object = (unsafe {
                        TFixedIHeapClass_BulletClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_19)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_ANIM as i32) => {
                    object = (unsafe {
                        TFixedIHeapClass_AnimClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_17)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                    object = (unsafe {
                        TFixedIHeapClass_UnitClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_27)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_VESSEL as i32) => {
                    object = (unsafe {
                        TFixedIHeapClass_VesselClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_28)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    object = (unsafe {
                        TFixedIHeapClass_BuildingClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_18)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                    object = (unsafe {
                        TFixedIHeapClass_InfantryClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_20)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                    object = (unsafe {
                        TFixedIHeapClass_AircraftClass_::Raw_Ptr(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_16)),
                            ((unsafe { xTargetClass::Value(this) }) as i32),
                        )
                    });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
        if ((check_active) && (!((object).is_null()))) && (!((*object).IsActive != 0)) {
            object = std::ptr::null_mut();
        }
        return (object);
    }
}
pub unsafe fn As_Target_70(mut cell: i16) -> i32 {
    let mut x: i32 = (unsafe { Cell_X_33(cell) });
    let mut y: i32 = (unsafe { Cell_Y_34(cell) });
    x <<= 4;
    y <<= 4;
    x += 8;
    y += 8;
    return (unsafe { Build_Target_1(RTTIType_RTTI_CELL, (((y) << (12)) | (x))) });
}
pub unsafe fn As_Target_71(mut coord: u32) -> i32 {
    let mut x: i32 = ((unsafe { Coord_X_31(coord) }) as i32);
    let mut y: i32 = ((unsafe { Coord_Y_32(coord) }) as i32);
    x >>= 4;
    y >>= 4;
    return (unsafe { Build_Target_1(RTTIType_RTTI_CELL, (((y) << (12)) | (x))) });
}
pub unsafe fn As_TechnoType_72(mut target: i32) -> *const TechnoTypeClass {
    let mut val: i32 = ((unsafe { Target_Value_38(target) }) as i32);
    'switch: {
        match { ((unsafe { Target_Kind_37(target) }) as i32) } {
            __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                return (unsafe { InfantryTypeClass::As_Reference(val) });
            }
            __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                return (unsafe { UnitTypeClass::As_Reference(val) });
            }
            __v if __v == (RTTIType_RTTI_VESSELTYPE as i32) => {
                return (unsafe { VesselTypeClass::As_Reference(val) });
            }
            __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                return (unsafe { AircraftTypeClass::As_Reference(val) });
            }
            __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                return (unsafe { BuildingTypeClass::As_Reference(val) });
            }
            _ => {}
        }
    };
    return std::ptr::null();
}
pub unsafe fn As_TriggerType_73(mut target: i32) -> *mut TriggerTypeClass {
    if (((unsafe { Target_Kind_37(target) }) as i32) == (RTTIType_RTTI_TRIGGERTYPE as i32)) {
        return (unsafe {
            TFixedIHeapClass_TriggerTypeClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_29)),
                ((unsafe { Target_Value_38(target) }) as i32),
            )
        });
    }
    return std::ptr::null_mut();
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_AircraftClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_AircraftClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_AnimClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_AnimClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_BuildingClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_BuildingClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_BulletClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_BulletClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_InfantryClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_InfantryClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_OverlayClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_OverlayClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_SmudgeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_SmudgeClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TeamClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_TeamClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TeamTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_TeamTypeClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TerrainClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_TerrainClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TriggerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_TriggerClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_TriggerTypeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_TriggerTypeClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_UnitClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_UnitClass_::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass_VesselClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_VesselClass_::default_constructor is never defined")
    }
}
impl WeaklyEqualityComparableWithUnsafe for xTargetClass {
    unsafe fn equal(this: *const Self, tgt: *const Self) -> bool {
        ((xTargetClass::operator_eq(this.cast_mut(), tgt.cast_mut())) != 0)
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
