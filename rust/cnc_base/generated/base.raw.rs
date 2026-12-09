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
pub unsafe fn operator_inc_0(ht: *mut HousesType) -> HousesType {
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return (*ht);
}
pub unsafe fn operator_post_inc_1(ht: *mut HousesType, mut _a1: i32) -> HousesType {
    let mut old: HousesType = (*ht);
    (*ht) = ((((*ht) as i32) + (1)) as HousesType);
    return old;
}
pub type StructType = libc::c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_ADVANCED_TECH: StructType = 0;
pub const StructType_STRUCT_IRON_CURTAIN: StructType = 1;
pub const StructType_STRUCT_WEAP: StructType = 2;
pub const StructType_STRUCT_CHRONOSPHERE: StructType = 3;
pub const StructType_STRUCT_PILLBOX: StructType = 4;
pub const StructType_STRUCT_CAMOPILLBOX: StructType = 5;
pub const StructType_STRUCT_RADAR: StructType = 6;
pub const StructType_STRUCT_GAP: StructType = 7;
pub const StructType_STRUCT_TURRET: StructType = 8;
pub const StructType_STRUCT_AAGUN: StructType = 9;
pub const StructType_STRUCT_FLAME_TURRET: StructType = 10;
pub const StructType_STRUCT_CONST: StructType = 11;
pub const StructType_STRUCT_REFINERY: StructType = 12;
pub const StructType_STRUCT_STORAGE: StructType = 13;
pub const StructType_STRUCT_HELIPAD: StructType = 14;
pub const StructType_STRUCT_SAM: StructType = 15;
pub const StructType_STRUCT_AIRSTRIP: StructType = 16;
pub const StructType_STRUCT_POWER: StructType = 17;
pub const StructType_STRUCT_ADVANCED_POWER: StructType = 18;
pub const StructType_STRUCT_SOVIET_TECH: StructType = 19;
pub const StructType_STRUCT_HOSPITAL: StructType = 20;
pub const StructType_STRUCT_BARRACKS: StructType = 21;
pub const StructType_STRUCT_TENT: StructType = 22;
pub const StructType_STRUCT_KENNEL: StructType = 23;
pub const StructType_STRUCT_REPAIR: StructType = 24;
pub const StructType_STRUCT_BIO_LAB: StructType = 25;
pub const StructType_STRUCT_MISSION: StructType = 26;
pub const StructType_STRUCT_SHIP_YARD: StructType = 27;
pub const StructType_STRUCT_SUB_PEN: StructType = 28;
pub const StructType_STRUCT_MSLO: StructType = 29;
pub const StructType_STRUCT_FORWARD_COM: StructType = 30;
pub const StructType_STRUCT_TESLA: StructType = 31;
pub const StructType_STRUCT_FAKEWEAP: StructType = 32;
pub const StructType_STRUCT_FAKECONST: StructType = 33;
pub const StructType_STRUCT_FAKE_YARD: StructType = 34;
pub const StructType_STRUCT_FAKE_PEN: StructType = 35;
pub const StructType_STRUCT_FAKE_RADAR: StructType = 36;
pub const StructType_STRUCT_SANDBAG_WALL: StructType = 37;
pub const StructType_STRUCT_CYCLONE_WALL: StructType = 38;
pub const StructType_STRUCT_BRICK_WALL: StructType = 39;
pub const StructType_STRUCT_BARBWIRE_WALL: StructType = 40;
pub const StructType_STRUCT_WOOD_WALL: StructType = 41;
pub const StructType_STRUCT_FENCE: StructType = 42;
pub const StructType_STRUCT_AVMINE: StructType = 43;
pub const StructType_STRUCT_APMINE: StructType = 44;
pub const StructType_STRUCT_V01: StructType = 45;
pub const StructType_STRUCT_V02: StructType = 46;
pub const StructType_STRUCT_V03: StructType = 47;
pub const StructType_STRUCT_V04: StructType = 48;
pub const StructType_STRUCT_V05: StructType = 49;
pub const StructType_STRUCT_V06: StructType = 50;
pub const StructType_STRUCT_V07: StructType = 51;
pub const StructType_STRUCT_V08: StructType = 52;
pub const StructType_STRUCT_V09: StructType = 53;
pub const StructType_STRUCT_V10: StructType = 54;
pub const StructType_STRUCT_V11: StructType = 55;
pub const StructType_STRUCT_V12: StructType = 56;
pub const StructType_STRUCT_V13: StructType = 57;
pub const StructType_STRUCT_V14: StructType = 58;
pub const StructType_STRUCT_V15: StructType = 59;
pub const StructType_STRUCT_V16: StructType = 60;
pub const StructType_STRUCT_V17: StructType = 61;
pub const StructType_STRUCT_V18: StructType = 62;
pub const StructType_STRUCT_PUMP: StructType = 63;
pub const StructType_STRUCT_V20: StructType = 64;
pub const StructType_STRUCT_V21: StructType = 65;
pub const StructType_STRUCT_V22: StructType = 66;
pub const StructType_STRUCT_V23: StructType = 67;
pub const StructType_STRUCT_V24: StructType = 68;
pub const StructType_STRUCT_V25: StructType = 69;
pub const StructType_STRUCT_V26: StructType = 70;
pub const StructType_STRUCT_V27: StructType = 71;
pub const StructType_STRUCT_V28: StructType = 72;
pub const StructType_STRUCT_V29: StructType = 73;
pub const StructType_STRUCT_V30: StructType = 74;
pub const StructType_STRUCT_V31: StructType = 75;
pub const StructType_STRUCT_V32: StructType = 76;
pub const StructType_STRUCT_V33: StructType = 77;
pub const StructType_STRUCT_V34: StructType = 78;
pub const StructType_STRUCT_V35: StructType = 79;
pub const StructType_STRUCT_V36: StructType = 80;
pub const StructType_STRUCT_V37: StructType = 81;
pub const StructType_STRUCT_BARREL: StructType = 82;
pub const StructType_STRUCT_BARREL3: StructType = 83;
pub const StructType_STRUCT_COUNT: StructType = 84;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub unsafe fn operator_inc_2(n: *mut StructType) -> StructType {
    (*n) = ((((*n) as i32) + (1)) as StructType);
    return (*n);
}
pub unsafe fn operator_post_inc_3(n: *mut StructType, mut _a1: i32) -> StructType {
    let mut old: StructType = (*n);
    (*n) = ((((*n) as i32) + (1)) as StructType);
    return old;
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
pub struct Straw {
    pub Buffer: *mut u8,
    pub Length: i32,
    pub Offset: i32,
}
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut dest: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut avail: i32 = (((*this).Length) - ((*this).Offset));
        let mut count: i32 = if ((size) < (avail)) { size } else { avail };
        if ((count) > (0)) {
            {
                let mut __tmp_0 =
                    { ((*this).Buffer.offset(((*this).Offset) as isize) as *const ::libc::c_void) };
                let mut __tmp_1 = { (count as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_0, dest, __tmp_1)
                }
                dest
            };
            (*this).Offset += count;
        }
        return (count);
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
pub struct Pipe {
    pub Buffer: *mut u8,
    pub Capacity: i32,
    pub Length: i32,
}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut source: *const ::libc::c_void, mut size: i32) -> i32 {
        let mut avail: i32 = (((*this).Capacity) - ((*this).Length));
        let mut count: i32 = if ((size) < (avail)) { size } else { avail };
        if ((count) > (0)) {
            {
                let mut __tmp_2 =
                    { ((*this).Buffer.offset(((*this).Length) as isize) as *mut ::libc::c_void) };
                let mut __tmp_3 = { (count as usize) };
                if __tmp_3 != 0 {
                    ::std::ptr::copy_nonoverlapping(source, __tmp_2, __tmp_3)
                }
                __tmp_2
            };
            (*this).Length += count;
        }
        return (count);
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
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn operator_index_5(this: *mut Self, mut index: i32) -> *mut BaseNodeClass {
        return &mut ((*this).Items[(index) as usize]);
    }
    pub unsafe fn operator_index_6(this: *const Self, mut index: i32) -> *const BaseNodeClass {
        return &((*this).Items[(index) as usize]);
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_BaseNodeClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write(std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: BaseNodeClass = <BaseNodeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).ActiveCount).write(0_i32);
        (*this).ActiveCount = 0;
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
pub struct HouseTypeClass {
    pub House: HousesType,
    pub IniName: [libc::c_char; 24],
}
impl HouseTypeClass {
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
        return ((*this).IniName).as_ptr();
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
pub struct BuildingTypeClass {
    pub Type: StructType,
    pub IniName: [libc::c_char; 24],
}
impl BuildingTypeClass {
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
        return ((*this).IniName).as_ptr();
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
pub struct ObjectClass {
    pub Coord: u32,
    pub RTTI: RTTIType,
}
impl ObjectClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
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
pub struct BuildingClass {
    pub Coord: u32,
    pub RTTI: RTTIType,
    pub Class: *mut BuildingTypeClass,
}
impl BuildingClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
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
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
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
    pub OccupierPtr: *mut ObjectClass,
    pub Overlapper: [*mut ObjectClass; 6],
}
impl CellClass {
    pub unsafe fn Cell_Building(this: *const Self) -> *mut ObjectClass {
        if (!(((*this).OccupierPtr).is_null()))
            && (((unsafe {
                ObjectClass::What_Am_I(&raw const (*((*this).OccupierPtr).cast_const()))
            }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
        {
            return ((*this).OccupierPtr);
        }
        return std::ptr::null_mut();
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
pub struct MapClass {
    pub Array: *mut CellClass,
}
impl MapClass {
    pub unsafe fn operator_index_1(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut (*(*this).Array.offset((cell) as isize));
    }
    pub unsafe fn operator_index_2(this: *const Self, mut cell: i16) -> *const CellClass {
        return &(*(*this).Array.offset((cell) as isize));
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
pub struct CCINIClass {}
pub unsafe fn Coord_Cell_4(mut coord: u32) -> i16 {
    let mut x: u8 = ((((coord) >> (8)) & (255_u32)) as u8);
    let mut y: u8 = ((((coord) >> (24)) & (255_u32)) as u8);
    return (((((y as i32) & (127)) << (7)) | ((x as i32) & (127))) as i16);
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BaseNodeClass {
    pub Type: StructType,
    pub Cell: i16,
}
impl BaseNodeClass {
    pub unsafe fn construct_1(this: *mut Self, mut building: StructType, mut cell: i16) {
        (&raw mut (*this).Type).write(building);
        (&raw mut (*this).Cell).write(cell);
    }
    pub unsafe fn operator_eq(this: *mut Self, node: *const BaseNodeClass) -> i32 {
        return (((((*this).Type as i32) == ((*node).Type as i32))
            && (((*this).Cell as i32) == ((*node).Cell as i32))) as i32);
    }
    pub unsafe fn operator_ne(this: *mut Self, node: *const BaseNodeClass) -> i32 {
        return ((!((unsafe { BaseNodeClass::operator_eq(&raw mut (*this), node) }) != 0)) as i32);
    }
    pub unsafe fn operator_gt(this: *mut Self, _a0: *const BaseNodeClass) -> i32 {
        return ((true) as i32);
    }
}
impl DefaultConstructibleUnsafe for BaseNodeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write((0 as libc::c_char));
        (&raw mut (*this).Cell).write(0_i16);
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
pub struct BaseClass {
    pub Nodes: DynamicVectorClass_BaseNodeClass_,
    pub House: HousesType,
}
impl BaseClass {
    pub unsafe fn Init(this: *mut Self) {
        (*this).House = HousesType_HOUSE_NONE;
        (unsafe { DynamicVectorClass_BaseNodeClass_::Clear(&raw mut (*this).Nodes) });
    }
    pub unsafe fn INI_Name() -> *mut libc::c_char {
        return (c"Base".as_ptr()).cast_mut();
    }
    pub unsafe fn Get_Node_15(this: *mut Self, mut index: i32) -> *mut BaseNodeClass {
        return (&mut (*(unsafe {
            DynamicVectorClass_BaseNodeClass_::operator_index_5(&raw mut (*this).Nodes, index)
        })) as *mut BaseNodeClass);
    }
}
impl DefaultConstructibleUnsafe for BaseClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).Nodes);
        (&raw mut (*this).House).write((0 as libc::c_char));
    }
}
impl DestructibleUnsafe for BaseClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { DynamicVectorClass_BaseNodeClass_::Clear(&raw mut (*this).Nodes) });
    }
}
impl BaseNodeClass {
    pub unsafe fn operator_eq(this: *mut Self, node: *const BaseNodeClass) -> i32 {
        return (((((*this).Type as i32) == ((*node).Type as i32))
            && (((*this).Cell as i32) == ((*node).Cell as i32))) as i32);
    }
}
impl BaseNodeClass {
    pub unsafe fn operator_ne(this: *mut Self, node: *const BaseNodeClass) -> i32 {
        return ((!((unsafe { BaseNodeClass::operator_eq(&raw mut (*this), node) }) != 0)) as i32);
    }
}
impl BaseNodeClass {
    pub unsafe fn operator_gt(this: *mut Self, _a0: *const BaseNodeClass) -> i32 {
        return ((true) as i32);
    }
}
impl BaseClass {
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool {
        let mut num_struct: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        object_unsafe!(node, BaseNodeClass);
        if (((unsafe {
            let _dest: *mut ::libc::c_void = ((&mut i as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _dest, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return (false);
        }
        if ((i as usize) != (::std::mem::size_of::<BaseClass>())) {
            return (false);
        }
        if (((unsafe {
            let _dest: *mut ::libc::c_void =
                ((&mut (*this).House as *mut HousesType) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
            Straw::Get(&raw mut (*file), _dest, _size)
        }) as usize)
            != (::std::mem::size_of::<HousesType>()))
        {
            return (false);
        }
        if (((unsafe {
            let _dest: *mut ::libc::c_void = ((&mut num_struct as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Straw::Get(&raw mut (*file), _dest, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return (false);
        }
        i = 0;
        'loop_: while ((i) < (num_struct)) {
            'for_body: {
                if (((unsafe {
                    let _dest: *mut ::libc::c_void =
                        ((&mut node as *mut BaseNodeClass) as *mut ::libc::c_void);
                    let _size: i32 = (::std::mem::size_of::<BaseNodeClass>() as i32);
                    Straw::Get(&raw mut (*file), _dest, _size)
                }) as usize)
                    != (::std::mem::size_of::<BaseNodeClass>()))
                {
                    return (false);
                }
                (unsafe { DynamicVectorClass_BaseNodeClass_::Add(&raw mut (*this).Nodes, &node) });
            }
            i.postfix_inc();
        }
        return (true);
    }
}
impl BaseClass {
    pub unsafe fn Save(this: *const Self, file: *mut Pipe) -> bool {
        let mut num_struct: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        object_unsafe!(node, BaseNodeClass);
        i = (::std::mem::size_of::<BaseClass>() as i32);
        (unsafe {
            let _source: *const ::libc::c_void = ((&mut i as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _source, _size)
        });
        (unsafe {
            let _source: *const ::libc::c_void =
                ((&(*this).House as *const HousesType) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
            Pipe::Put(&raw mut (*file), _source, _size)
        });
        num_struct =
            (unsafe { DynamicVectorClass_BaseNodeClass_::Count(&raw const (*this).Nodes) });
        (unsafe {
            let _source: *const ::libc::c_void =
                ((&mut num_struct as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            Pipe::Put(&raw mut (*file), _source, _size)
        });
        i = 0;
        'loop_: while ((i) < (num_struct)) {
            'for_body: {
                node = (*(unsafe {
                    DynamicVectorClass_BaseNodeClass_::operator_index_6(&raw const (*this).Nodes, i)
                }));
                (unsafe {
                    let _source: *const ::libc::c_void =
                        ((&mut node as *mut BaseNodeClass) as *const ::libc::c_void);
                    let _size: i32 = (::std::mem::size_of::<BaseNodeClass>() as i32);
                    Pipe::Put(&raw mut (*file), _source, _size)
                });
            }
            i.postfix_inc();
        }
        return (true);
    }
}
impl BaseClass {
    pub unsafe fn Is_Built(this: *const Self, mut index: i32) -> bool {
        if !((unsafe { BaseClass::Get_Building(this, index) }).is_null()) {
            return (true);
        } else {
            return (false);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl BaseClass {
    pub unsafe fn Get_Building(this: *const Self, mut index: i32) -> *mut BuildingClass {
        let mut obj: [*mut ObjectClass; 7] = [std::ptr::null_mut(); 7];
        let mut cell: i16 = (*(unsafe {
            DynamicVectorClass_BaseNodeClass_::operator_index_6(&raw const (*this).Nodes, index)
        }))
        .Cell;
        obj[(0) as usize] = (unsafe {
            CellClass::Cell_Building(
                &raw const (*(unsafe {
                    MapClass::operator_index_1(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
                        cell,
                    )
                })),
            )
        });
        let mut count: i32 = 1;
        {
            let mut xindex: i32 = 0;
            'loop_: while ((xindex)
                < (((::std::mem::size_of::<[*mut ObjectClass; 6]>() as usize)
                    .wrapping_div((::std::mem::size_of::<*mut ObjectClass>() as usize)))
                    as i32))
            {
                'for_body: {
                    if !(((*(unsafe {
                        MapClass::operator_index_1(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
                            cell,
                        )
                    }))
                    .Overlapper[(xindex) as usize])
                        .is_null())
                    {
                        obj[(count.postfix_inc()) as usize] = (*(unsafe {
                            MapClass::operator_index_1(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
                                cell,
                            )
                        }))
                        .Overlapper[(xindex) as usize];
                    }
                }
                xindex.postfix_inc();
            }
        }
        let mut bldg: *mut BuildingClass = std::ptr::null_mut();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (count)) {
                'for_body: {
                    if (((!(obj[(i) as usize]).is_null())
                        && (((unsafe { Coord_Cell_4((*obj[(i) as usize]).Coord) }) as i32)
                            == ((*(unsafe {
                                DynamicVectorClass_BaseNodeClass_::operator_index_6(
                                    &raw const (*this).Nodes,
                                    index,
                                )
                            }))
                            .Cell as i32)))
                        && (((unsafe {
                            ObjectClass::What_Am_I(&raw const (*(obj[(i) as usize]).cast_const()))
                        }) as i32)
                            == (RTTIType_RTTI_BUILDING as i32)))
                        && (((*(*(obj[(i) as usize] as *mut BuildingClass)).Class).Type as i32)
                            == ((*(unsafe {
                                DynamicVectorClass_BaseNodeClass_::operator_index_6(
                                    &raw const (*this).Nodes,
                                    index,
                                )
                            }))
                            .Type as i32))
                    {
                        bldg = (obj[(i) as usize] as *mut BuildingClass);
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
        return (bldg);
    }
}
impl BaseClass {
    pub unsafe fn Is_Node(this: *mut Self, mut obj: *const BuildingClass) -> bool {
        if !((unsafe { BaseClass::Get_Node_14(this, obj) }).is_null()) {
            return (true);
        } else {
            return (false);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl BaseClass {
    pub unsafe fn Get_Node_14(
        this: *mut Self,
        mut obj: *const BuildingClass,
    ) -> *mut BaseNodeClass {
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe { DynamicVectorClass_BaseNodeClass_::Count(&raw const (*this).Nodes) }))
            {
                'for_body: {
                    if (((*(*obj).Class).Type as i32)
                        == ((*(unsafe {
                            DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                &raw mut (*this).Nodes,
                                i,
                            )
                        }))
                        .Type as i32))
                        && (((unsafe { Coord_Cell_4((*obj).Coord) }) as i32)
                            == ((*(unsafe {
                                DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                    &raw mut (*this).Nodes,
                                    i,
                                )
                            }))
                            .Cell as i32))
                    {
                        return (&mut (*(unsafe {
                            DynamicVectorClass_BaseNodeClass_::operator_index_5(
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
impl BaseClass {
    pub unsafe fn Get_Node_16(this: *mut Self, mut cell: i16) -> *mut BaseNodeClass {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe { DynamicVectorClass_BaseNodeClass_::Count(&raw const (*this).Nodes) }))
            {
                'for_body: {
                    if ((cell as i32)
                        == ((*(unsafe {
                            DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                &raw mut (*this).Nodes,
                                index,
                            )
                        }))
                        .Cell as i32))
                    {
                        return (&mut (*(unsafe {
                            DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                &raw mut (*this).Nodes,
                                index,
                            )
                        })) as *mut BaseNodeClass);
                    }
                }
                index.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}
impl BaseClass {
    pub unsafe fn Next_Buildable(this: *mut Self, mut type_: StructType) -> *mut BaseNodeClass {
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe { DynamicVectorClass_BaseNodeClass_::Count(&raw const (*this).Nodes) }))
            {
                'for_body: {
                    if ((type_ as i32) == (StructType_STRUCT_NONE as i32)) {
                        if !(unsafe { BaseClass::Is_Built((this).cast_const(), i) }) {
                            return (&mut (*(unsafe {
                                DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                    &raw mut (*this).Nodes,
                                    i,
                                )
                            })) as *mut BaseNodeClass);
                        }
                    } else {
                        if (((*(unsafe {
                            DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                &raw mut (*this).Nodes,
                                i,
                            )
                        }))
                        .Type as i32)
                            == (type_ as i32))
                            && (!(unsafe { BaseClass::Is_Built((this).cast_const(), i) }))
                        {
                            return (&mut (*(unsafe {
                                DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                    &raw mut (*this).Nodes,
                                    i,
                                )
                            })) as *mut BaseNodeClass);
                        }
                    }
                }
                i.postfix_inc();
            }
        }
        return std::ptr::null_mut();
    }
}
impl BaseClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) {
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let mut uname: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        object_unsafe!(node, BaseNodeClass);
        (unsafe { Mono_Clear_Screen_7() });
        (*this).House = (unsafe {
            CCINIClass::Get_HousesType(
                &raw const (*ini),
                (unsafe { BaseClass::INI_Name() }).cast_const(),
                c"Player".as_ptr(),
                (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6))).Class).House,
            )
        });
        let mut count: i32 = (unsafe {
            CCINIClass::Get_Int(
                &raw const (*ini),
                (unsafe { BaseClass::INI_Name() }).cast_const(),
                c"Count".as_ptr(),
                0,
            )
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (count)) {
                'for_body: {
                    (unsafe {
                        sprintf_8(uname.as_mut_ptr(), c"%03d".as_ptr(), Box::new([(i).into()]))
                    });
                    (unsafe {
                        let _buffer: *mut libc::c_char = buf.as_mut_ptr();
                        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 128]>() as i32);
                        CCINIClass::Get_String(
                            &raw const (*ini),
                            (unsafe { BaseClass::INI_Name() }).cast_const(),
                            (uname.as_mut_ptr()).cast_const(),
                            std::ptr::null(),
                            _buffer,
                            _size,
                        )
                    });
                    node.Type = (unsafe {
                        BuildingTypeClass::From_Name(
                            (unsafe { strtok_9(buf.as_mut_ptr(), c",".as_ptr()) }).cast_const(),
                        )
                    });
                    node.Cell = ((unsafe {
                        atoi_10(
                            (unsafe { strtok_9(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
                        )
                    }) as i16);
                    (unsafe {
                        DynamicVectorClass_BaseNodeClass_::Add(&raw mut (*this).Nodes, &node)
                    });
                }
                i.postfix_inc();
            }
        }
    }
}
impl BaseClass {
    pub unsafe fn Write_INI(this: *mut Self, ini: *mut CCINIClass) {
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (unsafe { BaseClass::INI_Name() }).cast_const(),
                std::ptr::null(),
            )
        });
        if (((*this).House as i32) != (HousesType_HOUSE_NONE as i32)) {
            (unsafe {
                CCINIClass::Put_HousesType(
                    &raw mut (*ini),
                    (unsafe { BaseClass::INI_Name() }).cast_const(),
                    c"Player".as_ptr(),
                    (*this).House,
                )
            });
            (unsafe {
                CCINIClass::Put_Int(
                    &raw mut (*ini),
                    (unsafe { BaseClass::INI_Name() }).cast_const(),
                    c"Count".as_ptr(),
                    (unsafe { DynamicVectorClass_BaseNodeClass_::Count(&raw const (*this).Nodes) }),
                    0,
                )
            });
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (unsafe {
                        DynamicVectorClass_BaseNodeClass_::Count(&raw const (*this).Nodes)
                    }))
                {
                    'for_body: {
                        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
                        let mut uname: [libc::c_char; 10] = [(0 as libc::c_char); 10];
                        (unsafe {
                            sprintf_8(uname.as_mut_ptr(), c"%03d".as_ptr(), Box::new([(i).into()]))
                        });
                        (unsafe {
                            sprintf_8(
                                buf.as_mut_ptr(),
                                c"%s,%d".as_ptr(),
                                Box::new([
                                    ((*(unsafe {
                                        BuildingTypeClass::As_Reference(
                                            (*(unsafe {
                                                DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                                    &raw mut (*this).Nodes,
                                                    i,
                                                )
                                            }))
                                            .Type,
                                        )
                                    }))
                                    .IniName
                                    .as_mut_ptr())
                                    .into(),
                                    ((*(unsafe {
                                        DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                            &raw mut (*this).Nodes,
                                            i,
                                        )
                                    }))
                                    .Cell as i32)
                                        .into(),
                                ]),
                            )
                        });
                        (unsafe {
                            CCINIClass::Put_String(
                                &raw mut (*ini),
                                (unsafe { BaseClass::INI_Name() }).cast_const(),
                                (uname.as_mut_ptr()).cast_const(),
                                (buf.as_mut_ptr()).cast_const(),
                            )
                        });
                    }
                    i.postfix_inc();
                }
            }
        }
    }
}
impl WeaklyEqualityComparableWithUnsafe for BaseNodeClass {
    unsafe fn not_equal(this: *const Self, node: *const Self) -> bool {
        ((BaseNodeClass::operator_ne(this.cast_mut(), node)) != 0)
    }
    unsafe fn equal(this: *const Self, node: *const Self) -> bool {
        ((BaseNodeClass::operator_eq(this.cast_mut(), node)) != 0)
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
