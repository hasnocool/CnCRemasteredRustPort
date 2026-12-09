extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub struct ObjectClass {
    pub IsActive: u32,
    pub IsTechno: u32,
    pub TargetCoord: u32,
    pub DockingCoord: u32,
    pub IsTechnoCalls: i32,
    pub TargetCoordCalls: i32,
    pub DockingCoordCalls: i32,
}
impl ObjectClass {
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        (*(&raw const (*this).IsTechnoCalls).cast_mut()).postfix_inc();
        return (((*this).IsTechno) != (0_u32));
    }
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
pub struct TriggerClass {
    pub IsActive: u32,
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
pub struct TeamClass {
    pub IsActive: u32,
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
pub struct TeamTypeClass {
    pub IsActive: u32,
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
pub unsafe fn IsBadReadPtr_10(mut pointer: *const ::libc::c_void, mut size: usize) -> i32 {
    return (0);
}
pub unsafe fn Coord_Cell_11(mut coord: u32) -> i16 {
    let mut eax: u32 = (coord as u32);
    let mut ebx: u32 = eax;
    eax >>= 16;
    eax &= 4294967040_u32;
    eax >>= 2;
    eax |= (((ebx) >> (8)) & (255_u32));
    return (((eax) & (65535_u32)) as i16);
}
pub unsafe fn Cell_Coord_12(mut cell: i16) -> u32 {
    return ((((((((cell as i32) & (4032)) << (2)) | (128)) as i32) << (16))
        | ((((((((cell as i32) & (63)) << (1)) + (1)) << (7)) as i64) & (65535_i64)) as i32))
        as u32);
}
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
pub unsafe fn Target_Kind_13(mut a: u16) -> KindType {
    return (((a as u32) >> (12)) as KindType);
}
pub unsafe fn Target_Value_14(mut a: u16) -> u32 {
    return ((a as u32) & ((!((!0) << (12))) as u32));
}
pub unsafe fn Is_Target_Team_15(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_13(a) }) as i32) == (KindType_KIND_TEAM as i32));
}
pub unsafe fn Is_Target_TeamType_16(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_13(a) }) as i32) == (KindType_KIND_TEAMTYPE as i32));
}
pub unsafe fn Is_Target_Trigger_17(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_13(a) }) as i32) == (KindType_KIND_TRIGGER as i32));
}
pub unsafe fn Is_Target_Infantry_18(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_13(a) }) as i32) == (KindType_KIND_INFANTRY as i32));
}
pub unsafe fn Is_Target_Bullet_19(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_13(a) }) as i32) == (KindType_KIND_BULLET as i32));
}
pub unsafe fn Is_Target_Terrain_20(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_13(a) }) as i32) == (KindType_KIND_TERRAIN as i32));
}
pub unsafe fn Is_Target_Cell_21(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_13(a) }) as i32) == (KindType_KIND_CELL as i32));
}
pub unsafe fn Is_Target_Unit_22(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_13(a) }) as i32) == (KindType_KIND_UNIT as i32));
}
pub unsafe fn Is_Target_Building_23(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_13(a) }) as i32) == (KindType_KIND_BUILDING as i32));
}
pub unsafe fn Is_Target_Template_24(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_13(a) }) as i32) == (KindType_KIND_TEMPLATE as i32));
}
pub unsafe fn Is_Target_Aircraft_25(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_13(a) }) as i32) == (KindType_KIND_AIRCRAFT as i32));
}
pub unsafe fn Is_Target_Animation_26(mut a: u16) -> bool {
    return (((unsafe { Target_Kind_13(a) }) as i32) == (KindType_KIND_ANIMATION as i32));
}
pub unsafe fn Build_Target_27(mut kind: KindType, mut value: i32) -> u16 {
    return ((((kind as u32) << (12)) | (value as u32)) as u16);
}
pub unsafe fn As_Target_28(mut cell: i16) -> u16 {
    return ((((KindType_KIND_CELL as u32) << (12)) | (cell as u32)) as u16);
}
pub unsafe fn As_Trigger_29(mut target: u16, mut check_active: bool) -> *mut TriggerClass {
    let mut trigger: *mut TriggerClass = if (unsafe { Is_Target_Trigger_17(target) }) {
        (unsafe {
            TFixedIHeapClass_TriggerClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_7)),
                ((unsafe { Target_Value_14(target) }) as i32),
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
pub unsafe fn As_Team_30(mut target: u16, mut check_active: bool) -> *mut TeamClass {
    let mut team: *mut TeamClass = if (unsafe { Is_Target_Team_15(target) }) {
        (unsafe {
            TFixedIHeapClass_TeamClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_9)),
                ((unsafe { Target_Value_14(target) }) as i32),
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
pub unsafe fn As_TeamType_31(mut target: u16) -> *mut TeamTypeClass {
    return (if (unsafe { Is_Target_TeamType_16(target) }) {
        (unsafe {
            TFixedIHeapClass_TeamTypeClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_8)),
                ((unsafe { Target_Value_14(target) }) as i32),
            )
        })
    } else {
        std::ptr::null_mut()
    });
}
pub unsafe fn As_Animation_32(mut target: u16, mut check_active: bool) -> *mut AnimClass {
    let mut anim: *mut AnimClass = if (unsafe { Is_Target_Animation_26(target) }) {
        (unsafe {
            TFixedIHeapClass_AnimClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_5)),
                ((unsafe { Target_Value_14(target) }) as i32),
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
pub unsafe fn As_Bullet_33(mut target: u16, mut check_active: bool) -> *mut BulletClass {
    let mut bullet: *mut BulletClass = if (unsafe { Is_Target_Bullet_19(target) }) {
        (unsafe {
            TFixedIHeapClass_BulletClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_3)),
                ((unsafe { Target_Value_14(target) }) as i32),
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
pub unsafe fn As_Aircraft_34(mut target: u16, mut check_active: bool) -> *mut AircraftClass {
    let mut aircraft: *mut AircraftClass = if (unsafe { Is_Target_Aircraft_25(target) }) {
        (unsafe {
            TFixedIHeapClass_AircraftClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_6)),
                ((unsafe { Target_Value_14(target) }) as i32),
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
pub unsafe fn As_Techno_35(mut target: u16, mut check_active: bool) -> *mut TechnoClass {
    let mut obj: *mut ObjectClass = (unsafe { As_Object_36(target, check_active) });
    if (!(obj).is_null()) && (unsafe { ObjectClass::Is_Techno(&raw const (*(obj).cast_const())) }) {
        return (obj as *mut TechnoClass);
    }
    return std::ptr::null_mut();
}
pub unsafe fn As_Object_36(mut target: u16, mut check_active: bool) -> *mut ObjectClass {
    let mut val: i32 = ((unsafe { Target_Value_14(target) }) as i32);
    let mut object: *mut ObjectClass = std::ptr::null_mut();
    'switch: {
        match { ((unsafe { Target_Kind_13(target) }) as i32) } {
            __v if __v == (KindType_KIND_INFANTRY as i32) => {
                object = (unsafe {
                    TFixedIHeapClass_InfantryClass_::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_2)),
                        val,
                    )
                });
                break 'switch;
            }
            __v if __v == (KindType_KIND_UNIT as i32) => {
                object = (unsafe {
                    TFixedIHeapClass_UnitClass_::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_0)),
                        val,
                    )
                });
                break 'switch;
            }
            __v if __v == (KindType_KIND_BUILDING as i32) => {
                object = (unsafe {
                    TFixedIHeapClass_BuildingClass_::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_4)),
                        val,
                    )
                });
                break 'switch;
            }
            __v if __v == (KindType_KIND_AIRCRAFT as i32) => {
                object = (unsafe {
                    TFixedIHeapClass_AircraftClass_::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_6)),
                        val,
                    )
                });
                break 'switch;
            }
            __v if __v == (KindType_KIND_TERRAIN as i32) => {
                object = (unsafe {
                    TFixedIHeapClass_TerrainClass_::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_1)),
                        val,
                    )
                });
                break 'switch;
            }
            __v if __v == (KindType_KIND_BULLET as i32) => {
                object = (unsafe {
                    TFixedIHeapClass_BulletClass_::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_3)),
                        val,
                    )
                });
                break 'switch;
            }
            __v if __v == (KindType_KIND_ANIMATION as i32) => {
                object = (unsafe {
                    TFixedIHeapClass_AnimClass_::Raw_Ptr(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_5)),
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
pub unsafe fn As_Unit_37(mut target: u16, mut check_active: bool) -> *mut UnitClass {
    let mut unit: *mut UnitClass = if (unsafe { Is_Target_Unit_22(target) }) {
        (unsafe {
            TFixedIHeapClass_UnitClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_0)),
                ((unsafe { Target_Value_14(target) }) as i32),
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
pub unsafe fn As_Infantry_38(mut target: u16, mut check_active: bool) -> *mut InfantryClass {
    let mut infantry: *mut InfantryClass = if (unsafe { Is_Target_Infantry_18(target) }) {
        (unsafe {
            TFixedIHeapClass_InfantryClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_2)),
                ((unsafe { Target_Value_14(target) }) as i32),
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
pub unsafe fn As_Building_39(mut target: u16, mut check_active: bool) -> *mut BuildingClass {
    let mut building: *mut BuildingClass = if (unsafe { Is_Target_Building_23(target) }) {
        (unsafe {
            TFixedIHeapClass_BuildingClass_::Raw_Ptr(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_4)),
                ((unsafe { Target_Value_14(target) }) as i32),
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
pub unsafe fn Target_Legal_40(mut target: u16) -> bool {
    if ((target as i32) == ((0_u16) as i32)) {
        return (false);
    }
    let mut obj: *mut ObjectClass = (unsafe { As_Object_36(target, false) });
    if !(obj).is_null() {
        return (((*obj).IsActive) != 0);
    }
    return (true);
}
pub unsafe fn As_Cell_41(mut target: u16) -> i16 {
    return (unsafe { Coord_Cell_11((unsafe { As_Coord_42(target) })) });
}
pub unsafe fn As_Coord_42(mut target: u16) -> u32 {
    if (unsafe { Target_Legal_40(target) }) {
        if (unsafe { Is_Target_Cell_21(target) }) {
            return (unsafe { Cell_Coord_12(((unsafe { Target_Value_14(target) }) as i16)) });
        }
        let mut obj: *mut ObjectClass = (unsafe { As_Object_36(target, true) });
        if !(obj).is_null() {
            if ((unsafe {
                IsBadReadPtr_10(
                    (obj as *mut ::libc::c_void).cast_const(),
                    ::std::mem::size_of::<ObjectClass>(),
                )
            }) != 0)
                || (!((*obj).IsActive != 0))
            {
                return ((0_i64) as u32);
            }
            return (unsafe { ObjectClass::Target_Coord(&raw const (*(obj).cast_const())) });
        }
    }
    return ((0_i64) as u32);
}
pub unsafe fn As_Movement_Coord_43(mut target: u16) -> u32 {
    if (unsafe { Target_Legal_40(target) }) {
        if (unsafe { Is_Target_Cell_21(target) }) {
            return (unsafe { Cell_Coord_12(((unsafe { Target_Value_14(target) }) as i16)) });
        }
        let mut obj: *mut ObjectClass = (unsafe { As_Object_36(target, true) });
        if !(obj).is_null() {
            return (unsafe { ObjectClass::Docking_Coord(&raw const (*(obj).cast_const())) });
        }
    }
    return ((0_i64) as u32);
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
impl DefaultConstructibleUnsafe for TFixedIHeapClass_UnitClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TFixedIHeapClass_UnitClass_::default_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
