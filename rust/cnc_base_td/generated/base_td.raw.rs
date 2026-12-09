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
pub type StructType = libc::c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_WEAP: StructType = 0;
pub const StructType_STRUCT_GTOWER: StructType = 1;
pub const StructType_STRUCT_ATOWER: StructType = 2;
pub const StructType_STRUCT_OBELISK: StructType = 3;
pub const StructType_STRUCT_RADAR: StructType = 4;
pub const StructType_STRUCT_TURRET: StructType = 5;
pub const StructType_STRUCT_CONST: StructType = 6;
pub const StructType_STRUCT_REFINERY: StructType = 7;
pub const StructType_STRUCT_STORAGE: StructType = 8;
pub const StructType_STRUCT_HELIPAD: StructType = 9;
pub const StructType_STRUCT_SAM: StructType = 10;
pub const StructType_STRUCT_AIRSTRIP: StructType = 11;
pub const StructType_STRUCT_POWER: StructType = 12;
pub const StructType_STRUCT_ADVANCED_POWER: StructType = 13;
pub const StructType_STRUCT_HOSPITAL: StructType = 14;
pub const StructType_STRUCT_BARRACKS: StructType = 15;
pub const StructType_STRUCT_TANKER: StructType = 16;
pub const StructType_STRUCT_REPAIR: StructType = 17;
pub const StructType_STRUCT_BIO_LAB: StructType = 18;
pub const StructType_STRUCT_HAND: StructType = 19;
pub const StructType_STRUCT_TEMPLE: StructType = 20;
pub const StructType_STRUCT_EYE: StructType = 21;
pub const StructType_STRUCT_MISSION: StructType = 22;
pub const StructType_STRUCT_V01: StructType = 23;
pub const StructType_STRUCT_V02: StructType = 24;
pub const StructType_STRUCT_V03: StructType = 25;
pub const StructType_STRUCT_V04: StructType = 26;
pub const StructType_STRUCT_V05: StructType = 27;
pub const StructType_STRUCT_V06: StructType = 28;
pub const StructType_STRUCT_V07: StructType = 29;
pub const StructType_STRUCT_V08: StructType = 30;
pub const StructType_STRUCT_V09: StructType = 31;
pub const StructType_STRUCT_V10: StructType = 32;
pub const StructType_STRUCT_V11: StructType = 33;
pub const StructType_STRUCT_V12: StructType = 34;
pub const StructType_STRUCT_V13: StructType = 35;
pub const StructType_STRUCT_V14: StructType = 36;
pub const StructType_STRUCT_V15: StructType = 37;
pub const StructType_STRUCT_V16: StructType = 38;
pub const StructType_STRUCT_V17: StructType = 39;
pub const StructType_STRUCT_V18: StructType = 40;
pub const StructType_STRUCT_PUMP: StructType = 41;
pub const StructType_STRUCT_V20: StructType = 42;
pub const StructType_STRUCT_V21: StructType = 43;
pub const StructType_STRUCT_V22: StructType = 44;
pub const StructType_STRUCT_V23: StructType = 45;
pub const StructType_STRUCT_V24: StructType = 46;
pub const StructType_STRUCT_V25: StructType = 47;
pub const StructType_STRUCT_V26: StructType = 48;
pub const StructType_STRUCT_V27: StructType = 49;
pub const StructType_STRUCT_V28: StructType = 50;
pub const StructType_STRUCT_V29: StructType = 51;
pub const StructType_STRUCT_V30: StructType = 52;
pub const StructType_STRUCT_V31: StructType = 53;
pub const StructType_STRUCT_V32: StructType = 54;
pub const StructType_STRUCT_V33: StructType = 55;
pub const StructType_STRUCT_V34: StructType = 56;
pub const StructType_STRUCT_V35: StructType = 57;
pub const StructType_STRUCT_V36: StructType = 58;
pub const StructType_STRUCT_V37: StructType = 59;
pub const StructType_STRUCT_SANDBAG_WALL: StructType = 60;
pub const StructType_STRUCT_CYCLONE_WALL: StructType = 61;
pub const StructType_STRUCT_BRICK_WALL: StructType = 62;
pub const StructType_STRUCT_BARBWIRE_WALL: StructType = 63;
pub const StructType_STRUCT_WOOD_WALL: StructType = 64;
pub const StructType_STRUCT_COUNT: StructType = 65;
pub const StructType_STRUCT_FIRST: StructType = 0;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FileClass {
    pub Data: *mut u8,
    pub DataSize: i32,
    pub Length: i32,
    pub Position: i32,
}
impl FileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut avail: i32 = (((*this).Length) - ((*this).Position));
        if ((avail) < (0)) {
            avail = 0;
        }
        if ((size) > (avail)) {
            size = avail;
        }
        if ((size) > (0)) && (!((*this).Data).is_null()) {
            {
                let mut __tmp_0 =
                    { ((*this).Data.offset(((*this).Position) as isize) as *const ::libc::c_void) };
                let mut __tmp_1 = { (size as usize) };
                if __tmp_1 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_0, buffer, __tmp_1)
                }
                buffer
            };
        }
        (*this).Position += size;
        return (size);
    }
    pub unsafe fn Write(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) -> i32 {
        if ((!(!((*this).Data).is_null())) || ((size) < (0))) || (((*this).Position) < (0)) {
            return (0);
        }
        if ((((*this).Position) + (size)) > ((*this).DataSize)) {
            return (0);
        }
        if ((size) > (0)) {
            {
                let mut __tmp_2 =
                    { ((*this).Data.offset(((*this).Position) as isize) as *mut ::libc::c_void) };
                let mut __tmp_3 = { (size as usize) };
                if __tmp_3 != 0 {
                    ::std::ptr::copy_nonoverlapping(buffer, __tmp_2, __tmp_3)
                }
                __tmp_2
            };
        }
        (*this).Position += size;
        if (((*this).Position) > ((*this).Length)) {
            (*this).Length = (*this).Position;
        }
        return (size);
    }
}
impl DefaultConstructibleUnsafe for FileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(std::ptr::null_mut());
        (&raw mut (*this).DataSize).write(0);
        (&raw mut (*this).Length).write(0);
        (&raw mut (*this).Position).write(0);
    }
}
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = <FileClass>::zero_init();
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
pub struct BuildingTypeClass {
    pub Type: StructType,
    pub IniName: *const libc::c_char,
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
    pub IniName: *const libc::c_char,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub Coord: u32,
    pub RTTI: RTTIType,
}
impl ObjectClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = <ObjectClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingClass {
    pub Class: *const BuildingTypeClass,
    pub Id: i32,
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Id).write(0);
        (*this).RTTI = RTTIType_RTTI_BUILDING;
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub Overlapper: [*mut ObjectClass; 3],
    pub Building: *mut BuildingClass,
}
impl CellClass {
    pub unsafe fn Cell_Building(this: *const Self) -> *mut BuildingClass {
        return ((*this).Building);
    }
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Overlapper).write([std::ptr::null_mut(); 3]);
        (&raw mut (*this).Building).write(std::ptr::null_mut());
        (*this).Overlapper[(0) as usize] = std::ptr::null_mut();
        (*this).Overlapper[(1) as usize] = std::ptr::null_mut();
        (*this).Overlapper[(2) as usize] = std::ptr::null_mut();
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
pub struct MapClass {
    pub Cells: [CellClass; 4096],
}
impl MapClass {
    pub unsafe fn operator_index_1(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Cells[(cell) as usize]);
    }
    pub unsafe fn operator_index_2(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*this).Cells[(cell) as usize]);
    }
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Cells).write(std::array::from_fn::<_, 4096, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            MapClass {
                Cells: [<CellClass>::default(); 4096],
            }
        }
    }
}
pub unsafe fn Coord_Cell_3(mut coord: u32) -> i16 {
    let mut value: u32 = coord;
    return (((((value) >> (8)) & (255_u32)) | (((value) >> (26)) & (63_u32))) as i16);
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
            return (-1_i32);
        }
        (*this).Items[((*this).ActiveCount) as usize] = (*object);
        return ((*this).ActiveCount.postfix_inc());
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ActiveCount = 0;
    }
    pub unsafe fn operator_index_5(this: *mut Self, mut index: i32) -> *mut BaseNodeClass {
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
impl BuildingTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> StructType {
        if !(name).is_null() {
            {
                let mut classid: i32 = (StructType_STRUCT_FIRST as i32);
                'loop_: while ((classid) < (StructType_STRUCT_COUNT as i32)) {
                    'for_body: {
                        let mut ini: *const libc::c_char =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_0))
                                [(classid) as usize]
                                .IniName;
                        if (!(ini).is_null()) && ((unsafe { stricmp_4(ini, name) }) == (0)) {
                            return ((classid) as StructType);
                        }
                    }
                    classid.postfix_inc();
                }
            }
        }
        return (StructType_STRUCT_NONE);
    }
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_0))
            [(type_ as i32) as usize]);
    }
}
impl HouseTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> HousesType {
        if !(name).is_null() {
            {
                let mut house: i32 = (HousesType_HOUSE_FIRST as i32);
                'loop_: while ((house) < (HousesType_HOUSE_COUNT as i32)) {
                    'for_body: {
                        let mut ini: *const libc::c_char =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_1))
                                [(house) as usize]
                                .IniName;
                        if (!(ini).is_null()) && ((unsafe { stricmp_4(ini, name) }) == (0)) {
                            return ((house) as HousesType);
                        }
                    }
                    house.postfix_inc();
                }
            }
        }
        return (HousesType_HOUSE_NONE);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BaseNodeClass {
    pub Type: StructType,
    pub Coord: u32,
}
impl BaseNodeClass {
    pub unsafe fn operator_eq(this: *mut Self, node: *const BaseNodeClass) -> i32 {
        return (((((*this).Type as i32) == ((*node).Type as i32))
            && (((*this).Coord) == ((*node).Coord))) as i32);
    }
    pub unsafe fn operator_ne(this: *mut Self, node: *const BaseNodeClass) -> i32 {
        return (((((*this).Type as i32) != ((*node).Type as i32))
            || (((*this).Coord) != ((*node).Coord))) as i32);
    }
    pub unsafe fn operator_gt(this: *mut Self, _a0: *const BaseNodeClass) -> i32 {
        return ((true) as i32);
    }
}
impl DefaultConstructibleUnsafe for BaseNodeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write((0 as libc::c_char));
        (&raw mut (*this).Coord).write(0_u32);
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
            && (((*this).Coord) == ((*node).Coord))) as i32);
    }
}
impl BaseNodeClass {
    pub unsafe fn operator_ne(this: *mut Self, node: *const BaseNodeClass) -> i32 {
        return (((((*this).Type as i32) != ((*node).Type as i32))
            || (((*this).Coord) != ((*node).Coord))) as i32);
    }
}
impl BaseNodeClass {
    pub unsafe fn operator_gt(this: *mut Self, _a0: *const BaseNodeClass) -> i32 {
        return ((true) as i32);
    }
}
impl BaseClass {
    pub unsafe fn Read_INI(this: *mut Self, mut buffer: *mut libc::c_char) {
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let mut uname: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        object_unsafe!(node, BaseNodeClass);
        (unsafe {
            WWGetPrivateProfileString_5(
                c"BASIC".as_ptr(),
                c"Player".as_ptr(),
                c"GoodGuy".as_ptr(),
                buf.as_mut_ptr(),
                20,
                buffer,
            )
        });
        if (((unsafe { HouseTypeClass::From_Name((buf.as_mut_ptr()).cast_const()) }) as i32)
            == (HousesType_HOUSE_GOOD as i32))
        {
            (*this).House = HousesType_HOUSE_BAD;
        } else {
            (*this).House = HousesType_HOUSE_GOOD;
        }
        let mut count: i32 = (unsafe {
            WWGetPrivateProfileInt_6(
                (unsafe { BaseClass::INI_Name() }).cast_const(),
                c"Count".as_ptr(),
                0,
                buffer,
            )
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (count)) {
                'for_body: {
                    (unsafe {
                        sprintf_7(uname.as_mut_ptr(), c"%03d".as_ptr(), Box::new([(i).into()]))
                    });
                    (unsafe {
                        let _retbuffer: *mut libc::c_char = buf.as_mut_ptr();
                        let _retlen: i32 =
                            (((::std::mem::size_of::<[libc::c_char; 128]>() as usize)
                                .wrapping_sub(1_usize)) as i32);
                        WWGetPrivateProfileString_5(
                            (unsafe { BaseClass::INI_Name() }).cast_const(),
                            (uname.as_mut_ptr()).cast_const(),
                            std::ptr::null(),
                            _retbuffer,
                            _retlen,
                            buffer,
                        )
                    });
                    node.Type = (unsafe {
                        BuildingTypeClass::From_Name(
                            (unsafe { strtok_8(buf.as_mut_ptr(), c",".as_ptr()) }).cast_const(),
                        )
                    });
                    node.Coord = ((unsafe {
                        atol_9(
                            (unsafe { strtok_8(std::ptr::null_mut(), c",".as_ptr()) }).cast_const(),
                        )
                    }) as u32);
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
    pub unsafe fn Write_INI(this: *mut Self, mut buffer: *mut libc::c_char) {
        let mut buf: [libc::c_char; 128] = [(0 as libc::c_char); 128];
        let mut uname: [libc::c_char; 10] = [(0 as libc::c_char); 10];
        (unsafe {
            WWWritePrivateProfileString_10(
                (unsafe { BaseClass::INI_Name() }).cast_const(),
                std::ptr::null(),
                std::ptr::null(),
                buffer,
            )
        });
        (unsafe {
            WWWritePrivateProfileInt_11(
                (unsafe { BaseClass::INI_Name() }).cast_const(),
                c"Count".as_ptr(),
                (unsafe { DynamicVectorClass_BaseNodeClass_::Count(&raw const (*this).Nodes) }),
                buffer,
            )
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe { DynamicVectorClass_BaseNodeClass_::Count(&raw const (*this).Nodes) }))
            {
                'for_body: {
                    (unsafe {
                        sprintf_7(uname.as_mut_ptr(), c"%03d".as_ptr(), Box::new([(i).into()]))
                    });
                    (unsafe {
                        sprintf_7(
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
                                .IniName)
                                    .into(),
                                ((*(unsafe {
                                    DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                        &raw mut (*this).Nodes,
                                        i,
                                    )
                                }))
                                .Coord)
                                    .into(),
                            ]),
                        )
                    });
                    (unsafe {
                        WWWritePrivateProfileString_10(
                            (unsafe { BaseClass::INI_Name() }).cast_const(),
                            (uname.as_mut_ptr()).cast_const(),
                            (buf.as_mut_ptr()).cast_const(),
                            buffer,
                        )
                    });
                }
                i.postfix_inc();
            }
        }
    }
}
impl BaseClass {
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        let mut num_struct: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        object_unsafe!(node, BaseNodeClass);
        if (((unsafe {
            let _buffer: *mut ::libc::c_void = ((&mut i as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Read(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return (false);
        }
        if ((i as usize) != (::std::mem::size_of::<BaseClass>())) {
            return (false);
        }
        if (((unsafe {
            let _buffer: *mut ::libc::c_void =
                ((&mut (*this).House as *mut HousesType) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
            FileClass::Read(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<HousesType>()))
        {
            return (false);
        }
        if (((unsafe {
            let _buffer: *mut ::libc::c_void =
                ((&mut num_struct as *mut i32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Read(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return (false);
        }
        i = 0;
        'loop_: while ((i) < (num_struct)) {
            'for_body: {
                if (((unsafe {
                    let _buffer: *mut ::libc::c_void =
                        ((&mut node as *mut BaseNodeClass) as *mut ::libc::c_void);
                    let _size: i32 = (::std::mem::size_of::<BaseNodeClass>() as i32);
                    FileClass::Read(&raw mut (*file), _buffer, _size)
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
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        let mut num_struct: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        object_unsafe!(node, BaseNodeClass);
        i = (::std::mem::size_of::<BaseClass>() as i32);
        if (((unsafe {
            let _buffer: *const ::libc::c_void = ((&mut i as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Write(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return (false);
        }
        if (((unsafe {
            let _buffer: *const ::libc::c_void =
                ((&mut (*this).House as *mut HousesType) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
            FileClass::Write(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<HousesType>()))
        {
            return (false);
        }
        num_struct =
            (unsafe { DynamicVectorClass_BaseNodeClass_::Count(&raw const (*this).Nodes) });
        if (((unsafe {
            let _buffer: *const ::libc::c_void =
                ((&mut num_struct as *mut i32) as *const ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Write(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return (false);
        }
        i = 0;
        'loop_: while ((i) < (num_struct)) {
            'for_body: {
                node = (*(unsafe {
                    DynamicVectorClass_BaseNodeClass_::operator_index_5(&raw mut (*this).Nodes, i)
                }));
                if (((unsafe {
                    let _buffer: *const ::libc::c_void =
                        ((&mut node as *mut BaseNodeClass) as *const ::libc::c_void);
                    let _size: i32 = (::std::mem::size_of::<BaseNodeClass>() as i32);
                    FileClass::Write(&raw mut (*file), _buffer, _size)
                }) as usize)
                    != (::std::mem::size_of::<BaseNodeClass>()))
                {
                    return (false);
                }
            }
            i.postfix_inc();
        }
        return (true);
    }
}
impl BaseClass {
    pub unsafe fn Is_Built(this: *mut Self, mut index: i32) -> bool {
        if !((unsafe { BaseClass::Get_Building(this, index) }).is_null()) {
            return (true);
        } else {
            return (false);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl BaseClass {
    pub unsafe fn Get_Building(this: *mut Self, mut index: i32) -> *mut BuildingClass {
        let mut bldg: *mut BuildingClass = std::ptr::null_mut();
        let mut obj: [*mut ObjectClass; 4] = [std::ptr::null_mut(); 4];
        let mut cell: i16 = (unsafe {
            Coord_Cell_3(
                (*(unsafe {
                    DynamicVectorClass_BaseNodeClass_::operator_index_5(
                        &raw mut (*this).Nodes,
                        index,
                    )
                }))
                .Coord,
            )
        });
        obj[(0) as usize] = (unsafe {
            CellClass::Cell_Building(
                &raw const (*(unsafe {
                    MapClass::operator_index_1(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_2)),
                        cell,
                    )
                })),
            )
        });
        obj[(1) as usize] = (*(unsafe {
            MapClass::operator_index_1(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_2)),
                cell,
            )
        }))
        .Overlapper[(0) as usize];
        obj[(2) as usize] = (*(unsafe {
            MapClass::operator_index_1(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_2)),
                cell,
            )
        }))
        .Overlapper[(1) as usize];
        obj[(3) as usize] = (*(unsafe {
            MapClass::operator_index_1(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_2)),
                cell,
            )
        }))
        .Overlapper[(2) as usize];
        bldg = std::ptr::null_mut();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (4)) {
                'for_body: {
                    if (((!(obj[(i) as usize]).is_null())
                        && (((*obj[(i) as usize]).Coord)
                            == ((*(unsafe {
                                DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                    &raw mut (*this).Nodes,
                                    index,
                                )
                            }))
                            .Coord)))
                        && (((unsafe {
                            ObjectClass::What_Am_I(&raw const (*(obj[(i) as usize]).cast_const()))
                        }) as i32)
                            == (RTTIType_RTTI_BUILDING as i32)))
                        && (((*(*(obj[(i) as usize] as *mut BuildingClass)).Class).Type as i32)
                            == ((*(unsafe {
                                DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                    &raw mut (*this).Nodes,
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
    pub unsafe fn Is_Node(this: *mut Self, mut obj: *mut BuildingClass) -> bool {
        if !((unsafe { BaseClass::Get_Node_14(this, obj) }).is_null()) {
            return (true);
        } else {
            return (false);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl BaseClass {
    pub unsafe fn Get_Node_14(this: *mut Self, mut obj: *mut BuildingClass) -> *mut BaseNodeClass {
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
                        && (((*obj).Coord)
                            == ((*(unsafe {
                                DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                    &raw mut (*this).Nodes,
                                    i,
                                )
                            }))
                            .Coord))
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
    pub unsafe fn Next_Buildable(this: *mut Self, mut type_: StructType) -> *mut BaseNodeClass {
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe { DynamicVectorClass_BaseNodeClass_::Count(&raw const (*this).Nodes) }))
            {
                'for_body: {
                    if ((type_ as i32) == (StructType_STRUCT_NONE as i32)) {
                        if !(unsafe { BaseClass::Is_Built(this, i) }) {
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
                            && (!(unsafe { BaseClass::Is_Built(this, i) }))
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
impl WeaklyEqualityComparableWithUnsafe for BaseNodeClass {
    unsafe fn not_equal(this: *const Self, node: *const Self) -> bool {
        ((BaseNodeClass::operator_ne(this.cast_mut(), node)) != 0)
    }
    unsafe fn equal(this: *const Self, node: *const Self) -> bool {
        ((BaseNodeClass::operator_eq(this.cast_mut(), node)) != 0)
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
