use std::ffi::{c_char, c_void};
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
pub type StructType = c_char;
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
#[derive(Copy, Clone)]
pub struct FileClass {
    pub Data: *mut u8,
    pub DataSize: i32,
    pub Length: i32,
    pub Position: i32,
}
impl FileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i32) -> i32 {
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
                    { ((*this).Data.offset(((*this).Position) as isize) as *const c_void) };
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
    pub unsafe fn Write(this: *mut Self, mut buffer: *const c_void, mut size: i32) -> i32 {
        if ((!(!((*this).Data).is_null())) || ((size) < (0))) || (((*this).Position) < (0)) {
            return (0);
        }
        if ((((*this).Position) + (size)) > ((*this).DataSize)) {
            return (0);
        }
        if ((size) > (0)) {
            {
                let mut __tmp_2 =
                    { ((*this).Data.offset(((*this).Position) as isize) as *mut c_void) };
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
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass {
    pub Type: StructType,
    pub IniName: *const c_char,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClass {
    pub IniName: *const c_char,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub Coord: u32,
    pub RTTI: RTTIType,
}
impl ObjectClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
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
pub struct BuildingClass {
    /* The `ObjectClass` prefix `Get_Building` casts back through; the
    ** translator dropped it because the class has no out-of-line body. */
    pub Coord: u32,
    pub RTTI: RTTIType,
    pub Class: *const BuildingTypeClass,
    pub Id: i32,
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
#[derive(Copy, Clone)]
pub struct CellClass {
    pub Overlapper: [*mut ObjectClass; 3],
    pub Building: *mut BuildingClass,
}
impl CellClass {
    pub unsafe fn Cell_Building(this: *const Self) -> *mut BuildingClass {
        return ((*this).Building);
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
#[derive(Copy, Clone)]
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
impl BuildingTypeClass {
pub unsafe fn From_Name(mut name: *const c_char) -> StructType {
        if !(name).is_null() {
            {
                let mut classid: i32 = (StructType_STRUCT_FIRST as i32);
                'loop_: while ((classid) < (StructType_STRUCT_COUNT as i32)) {
                    'for_body: {
                        let mut ini: *const c_char =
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
pub unsafe fn As_Reference(mut type_: StructType) -> *const BuildingTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_0))
            [(type_ as i32) as usize]);
    }
}

impl HouseTypeClass {
    pub unsafe fn From_Name(mut name: *const c_char) -> HousesType {
        if !(name).is_null() {
            {
                let mut house: i32 = (HousesType_HOUSE_FIRST as i32);
                'loop_: while ((house) < (HousesType_HOUSE_COUNT as i32)) {
                    'for_body: {
                        let mut ini: *const c_char =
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
#[derive(Copy, Clone)]
pub struct BaseNodeClass {
    pub Type: StructType,
    pub Coord: u32,
}
impl BaseNodeClass {
pub unsafe fn operator_eq(this: *mut Self, mut node: *const BaseNodeClass) -> i32 {
        return (((((*this).Type as i32) == ((*node).Type as i32))
            && (((*this).Coord) == ((*node).Coord))) as i32);
    }
pub unsafe fn operator_ne(this: *mut Self, mut node: *const BaseNodeClass) -> i32 {
        return (((((*this).Type as i32) != ((*node).Type as i32))
            || (((*this).Coord) != ((*node).Coord))) as i32);
    }
pub unsafe fn operator_gt(this: *mut Self, _a0: *const BaseNodeClass) -> i32 {
        return ((true) as i32);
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
#[derive(Clone)]
pub struct BaseClass {
    pub Nodes: DynamicVectorClass_BaseNodeClass_,
    pub House: HousesType,
}
impl BaseClass {
pub unsafe fn Init(this: *mut Self) {
        (unsafe { DynamicVectorClass_BaseNodeClass_::Clear(&raw mut (*this).Nodes) });
    }
pub unsafe fn INI_Name() -> *mut c_char {
        return (c"Base".as_ptr()).cast_mut();
    }
pub unsafe fn Get_Node_15(this: *mut Self, mut index: i32) -> *mut BaseNodeClass {
        return (&mut (*(unsafe {
            DynamicVectorClass_BaseNodeClass_::operator_index_5(&raw mut (*this).Nodes, index)
        })) as *mut BaseNodeClass);
    }
pub unsafe fn Read_INI(this: *mut Self, mut buffer: *mut c_char) {
        let mut buf: [c_char; 128] = [(0 as c_char); 128];
        let mut uname: [c_char; 10] = [(0 as c_char); 10];
        let mut node: BaseNodeClass = std::mem::zeroed();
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
                        cnc_sprintf(uname.as_mut_ptr(), c"%03d".as_ptr(), Box::new([(i).into()]))
                    });
                    (unsafe {
                        let _retbuffer: *mut c_char = buf.as_mut_ptr();
                        let _retlen: i32 =
                            (((::std::mem::size_of::<[c_char; 128]>() as usize)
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
pub unsafe fn Write_INI(this: *mut Self, mut buffer: *mut c_char) {
        let mut buf: [c_char; 128] = [(0 as c_char); 128];
        let mut uname: [c_char; 10] = [(0 as c_char); 10];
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
                        cnc_sprintf(uname.as_mut_ptr(), c"%03d".as_ptr(), Box::new([(i).into()]))
                    });
                    (unsafe {
                        cnc_sprintf(
                            buf.as_mut_ptr(),
                            c"%s,%d".as_ptr(),
                            Box::new([
                                CrtArg::Str(
                                    (*(unsafe {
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
                                    .IniName,
                                ),
                                CrtArg::Signed(
                                    ((*(unsafe {
                                        DynamicVectorClass_BaseNodeClass_::operator_index_5(
                                            &raw mut (*this).Nodes,
                                            i,
                                        )
                                    }))
                                    .Coord) as i64,
                                ),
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
pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        let mut num_struct: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut node: BaseNodeClass = std::mem::zeroed();
        if (((unsafe {
            let _buffer: *mut c_void = ((&mut i as *mut i32) as *mut c_void);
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
            let _buffer: *mut c_void =
                ((&mut (*this).House as *mut HousesType) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
            FileClass::Read(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<HousesType>()))
        {
            return (false);
        }
        if (((unsafe {
            let _buffer: *mut c_void =
                ((&mut num_struct as *mut i32) as *mut c_void);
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
                    let _buffer: *mut c_void =
                        ((&mut node as *mut BaseNodeClass) as *mut c_void);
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
pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        let mut num_struct: i32 = 0_i32;
        let mut i: i32 = 0_i32;
        let mut node: BaseNodeClass = std::mem::zeroed();
        i = (::std::mem::size_of::<BaseClass>() as i32);
        if (((unsafe {
            let _buffer: *const c_void = ((&mut i as *mut i32) as *const c_void);
            let _size: i32 = (::std::mem::size_of::<i32>() as i32);
            FileClass::Write(&raw mut (*file), _buffer, _size)
        }) as usize)
            != (::std::mem::size_of::<i32>()))
        {
            return (false);
        }
        if (((unsafe {
            let _buffer: *const c_void =
                ((&mut (*this).House as *mut HousesType) as *const c_void);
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
            let _buffer: *const c_void =
                ((&mut num_struct as *mut i32) as *const c_void);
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
                    let _buffer: *const c_void =
                        ((&mut node as *mut BaseNodeClass) as *const c_void);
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
pub unsafe fn Is_Built(this: *mut Self, mut index: i32) -> bool {
        if !((unsafe { BaseClass::Get_Building(this, index) }).is_null()) {
            return (true);
        } else {
            return (false);
        }
        panic!("ub: non-void function does not return a value")
    }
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
            ) as *mut ObjectClass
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
pub unsafe fn Is_Node(this: *mut Self, mut obj: *mut BuildingClass) -> bool {
        if !((unsafe { BaseClass::Get_Node_14(this, obj) }).is_null()) {
            return (true);
        } else {
            return (false);
        }
        panic!("ub: non-void function does not return a value")
    }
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

// ---------------------------------------------------------------------------
// The object-model state the translation reaches but could not define.
//
// `BASE.CPP` names the map, the building/house type tables and the four
// `WW*PrivateProfile*` entry points; `EXTERNS.H`, `BDATA.CPP`, `HDATA.CPP`
// and `PROFILE.CPP` supply them in the shipped tree. They are defined here so
// the shipped bodies keep their spelling; `lib.rs` drives them through the
// accessors below, and the C++ harness drives its own definitions from
// `cpp/extracted/base_td/basestub.cpp` and `cpp/extracted/profile_td/`.
// ---------------------------------------------------------------------------

/// `EXTERNS.H:123-125`'s map, every cell in the shipped constructor state.
pub static mut Map_2: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());

/// `BDATA.CPP`'s type table, every slot carrying its `StructType` and the
/// shipped short name.
pub static mut BuildingTypes_0: std::cell::LazyCell<[BuildingTypeClass; 65]> =
    std::cell::LazyCell::new(|| {
        let mut table: [BuildingTypeClass; 65] = [BuildingTypeClass::default(); 65];
        let mut index = 0;
        while index < 65 {
            table[index].Type = index as StructType;
            index += 1;
        }
        table[StructType_STRUCT_WEAP as usize].IniName = c"WEAP".as_ptr();
        table[StructType_STRUCT_GTOWER as usize].IniName = c"GTWR".as_ptr();
        table[StructType_STRUCT_ATOWER as usize].IniName = c"ATWR".as_ptr();
        table[StructType_STRUCT_OBELISK as usize].IniName = c"OBLI".as_ptr();
        table[StructType_STRUCT_RADAR as usize].IniName = c"HQ".as_ptr();
        table[StructType_STRUCT_TURRET as usize].IniName = c"GUN".as_ptr();
        table[StructType_STRUCT_CONST as usize].IniName = c"FACT".as_ptr();
        table[StructType_STRUCT_REFINERY as usize].IniName = c"PROC".as_ptr();
        table[StructType_STRUCT_STORAGE as usize].IniName = c"SILO".as_ptr();
        table[StructType_STRUCT_HELIPAD as usize].IniName = c"HPAD".as_ptr();
        table[StructType_STRUCT_SAM as usize].IniName = c"SAM".as_ptr();
        table[StructType_STRUCT_AIRSTRIP as usize].IniName = c"AFLD".as_ptr();
        table[StructType_STRUCT_POWER as usize].IniName = c"NUKE".as_ptr();
        table[StructType_STRUCT_ADVANCED_POWER as usize].IniName = c"NUK2".as_ptr();
        table[StructType_STRUCT_HOSPITAL as usize].IniName = c"HOSP".as_ptr();
        table[StructType_STRUCT_BARRACKS as usize].IniName = c"PYLE".as_ptr();
        table[StructType_STRUCT_TANKER as usize].IniName = c"ARCO".as_ptr();
        table[StructType_STRUCT_REPAIR as usize].IniName = c"FIX".as_ptr();
        table[StructType_STRUCT_BIO_LAB as usize].IniName = c"BIO".as_ptr();
        table[StructType_STRUCT_HAND as usize].IniName = c"HAND".as_ptr();
        table[StructType_STRUCT_TEMPLE as usize].IniName = c"TMPL".as_ptr();
        table[StructType_STRUCT_EYE as usize].IniName = c"EYE".as_ptr();
        table[StructType_STRUCT_MISSION as usize].IniName = c"MISS".as_ptr();
        table
    });

/// `HDATA.CPP`'s house table, every slot carrying its shipped `IniName`.
pub static mut HouseTypes_1: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| {
        let mut table: [HouseTypeClass; 10] = [HouseTypeClass::default(); 10];
        table[HousesType_HOUSE_GOOD as usize].IniName = c"GoodGuy".as_ptr();
        table[HousesType_HOUSE_BAD as usize].IniName = c"BadGuy".as_ptr();
        table[HousesType_HOUSE_NEUTRAL as usize].IniName = c"Neutral".as_ptr();
        table[HousesType_HOUSE_JP as usize].IniName = c"Special".as_ptr();
        table[HousesType_HOUSE_MULTI1 as usize].IniName = c"Multi1".as_ptr();
        table[HousesType_HOUSE_MULTI2 as usize].IniName = c"Multi2".as_ptr();
        table[HousesType_HOUSE_MULTI3 as usize].IniName = c"Multi3".as_ptr();
        table[HousesType_HOUSE_MULTI4 as usize].IniName = c"Multi4".as_ptr();
        table[HousesType_HOUSE_MULTI5 as usize].IniName = c"Multi5".as_ptr();
        table[HousesType_HOUSE_MULTI6 as usize].IniName = c"Multi6".as_ptr();
        table
    });

/// The map, for the harness and the `Get_Building` body.
pub unsafe fn base_map_mut() -> &'static mut MapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Map_2)
}

/// The building type table.
pub unsafe fn base_building_types_mut() -> &'static mut [BuildingTypeClass; 65] {
    std::cell::LazyCell::force_mut(&mut *&raw mut BuildingTypes_0)
}

/// The house type table.
pub unsafe fn base_house_types_mut() -> &'static mut [HouseTypeClass; 10] {
    std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_1)
}

/// The MSVC CRT `char` case-insensitive compare both `From_Name` bodies call.
pub unsafe fn stricmp_4(a: *const c_char, b: *const c_char) -> i32 {
    cnc_strcasecmp(a, b)
}

/// `PROFILE.CPP`'s four entry points. The Rust side routes them at the
/// translated profile unit, so both sides parse the same buffer.
pub unsafe fn WWGetPrivateProfileString_5(
    section: *const c_char,
    entry: *const c_char,
    def: *const c_char,
    retbuffer: *mut c_char,
    retlen: i32,
    profile: *mut c_char,
) -> *mut c_char {
    cnc_profile_td::WWGetPrivateProfileString(
        section, entry, def, retbuffer, retlen, profile,
    )
}

pub unsafe fn WWGetPrivateProfileInt_6(
    section: *const c_char,
    entry: *const c_char,
    def: i32,
    profile: *mut c_char,
) -> i32 {
    cnc_profile_td::WWGetPrivateProfileInt(section, entry, def, profile)
}

pub unsafe fn WWWritePrivateProfileString_10(
    section: *const c_char,
    entry: *const c_char,
    string: *const c_char,
    profile: *mut c_char,
) -> bool {
    cnc_profile_td::WWWritePrivateProfileString(section, entry, string, profile)
}

pub unsafe fn WWWritePrivateProfileInt_11(
    section: *const c_char,
    entry: *const c_char,
    value: i32,
    profile: *mut c_char,
) -> bool {
    cnc_profile_td::WWWritePrivateProfileInt(section, entry, value, profile)
}

/// `strtok`: the C contract, including the `NULL` continuation call.
static mut STRTOK_NEXT_8: *mut c_char = std::ptr::null_mut();

pub unsafe fn strtok_8(text: *mut c_char, delim: *const c_char) -> *mut c_char {
    let mut start = if text.is_null() { STRTOK_NEXT_8 } else { text };
    if start.is_null() {
        return std::ptr::null_mut();
    }
    while *start != 0 && !cnc_strchr(delim, *start as i32).is_null() {
        start = start.add(1);
    }
    if *start == 0 {
        STRTOK_NEXT_8 = std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    let mut end = start;
    while *end != 0 && cnc_strchr(delim, *end as i32).is_null() {
        end = end.add(1);
    }
    if *end != 0 {
        *end = 0;
        STRTOK_NEXT_8 = end.add(1);
    } else {
        STRTOK_NEXT_8 = std::ptr::null_mut();
    }
    start
}

/// `atol` over the four-byte `long`.
pub unsafe fn atol_9(text: *const c_char) -> i32 {
    cnc_atoi(text)
}

pub unsafe fn __cpp2rust_init_globals() {}
