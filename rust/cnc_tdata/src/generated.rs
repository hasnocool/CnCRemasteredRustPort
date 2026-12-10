use std::ffi::{c_char, c_void};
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
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub const ArmorType_ARMOR_FIRST: ArmorType = 0;
pub type TerrainType = c_char;
pub const TerrainType_TERRAIN_NONE: TerrainType = -1;
pub const TerrainType_TERRAIN_TREE1: TerrainType = 0;
pub const TerrainType_TERRAIN_TREE2: TerrainType = 1;
pub const TerrainType_TERRAIN_TREE3: TerrainType = 2;
pub const TerrainType_TERRAIN_TREE5: TerrainType = 3;
pub const TerrainType_TERRAIN_TREE6: TerrainType = 4;
pub const TerrainType_TERRAIN_TREE7: TerrainType = 5;
pub const TerrainType_TERRAIN_TREE8: TerrainType = 6;
pub const TerrainType_TERRAIN_TREE10: TerrainType = 7;
pub const TerrainType_TERRAIN_TREE11: TerrainType = 8;
pub const TerrainType_TERRAIN_TREE12: TerrainType = 9;
pub const TerrainType_TERRAIN_TREE13: TerrainType = 10;
pub const TerrainType_TERRAIN_TREE14: TerrainType = 11;
pub const TerrainType_TERRAIN_TREE15: TerrainType = 12;
pub const TerrainType_TERRAIN_TREE16: TerrainType = 13;
pub const TerrainType_TERRAIN_TREE17: TerrainType = 14;
pub const TerrainType_TERRAIN_CLUMP1: TerrainType = 15;
pub const TerrainType_TERRAIN_CLUMP2: TerrainType = 16;
pub const TerrainType_TERRAIN_CLUMP3: TerrainType = 17;
pub const TerrainType_TERRAIN_CLUMP4: TerrainType = 18;
pub const TerrainType_TERRAIN_CLUMP5: TerrainType = 19;
pub const TerrainType_TERRAIN_ICE01: TerrainType = 20;
pub const TerrainType_TERRAIN_ICE02: TerrainType = 21;
pub const TerrainType_TERRAIN_ICE03: TerrainType = 22;
pub const TerrainType_TERRAIN_ICE04: TerrainType = 23;
pub const TerrainType_TERRAIN_ICE05: TerrainType = 24;
pub const TerrainType_TERRAIN_BOXES01: TerrainType = 25;
pub const TerrainType_TERRAIN_BOXES02: TerrainType = 26;
pub const TerrainType_TERRAIN_BOXES03: TerrainType = 27;
pub const TerrainType_TERRAIN_BOXES04: TerrainType = 28;
pub const TerrainType_TERRAIN_BOXES05: TerrainType = 29;
pub const TerrainType_TERRAIN_BOXES06: TerrainType = 30;
pub const TerrainType_TERRAIN_BOXES07: TerrainType = 31;
pub const TerrainType_TERRAIN_BOXES08: TerrainType = 32;
pub const TerrainType_TERRAIN_BOXES09: TerrainType = 33;
pub const TerrainType_TERRAIN_MINE: TerrainType = 34;
pub const TerrainType_TERRAIN_COUNT: TerrainType = 35;
pub const TerrainType_TERRAIN_FIRST: TerrainType = 0;
pub unsafe fn operator_inc_0(n: *mut TerrainType) -> TerrainType {
    (*n) = ((((*n) as i32) + (1)) as TerrainType);
    return (*n);
}
pub unsafe fn operator_post_inc_1(n: *mut TerrainType, mut _a1: i32) -> TerrainType {
    let mut old: TerrainType = (*n);
    (*n) = ((((*n) as i32) + (1)) as TerrainType);
    return old;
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
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TheaterDataType {
    pub Name: [c_char; 16],
    pub Root: [c_char; 10],
    pub Suffix: [c_char; 4],
}
pub unsafe fn Pixel_To_Lepton_5(mut pixel: i32) -> u16 {
    return ((((((pixel) * (256)) + ((24) / (2)))
        - (if ((pixel) < (0)) { ((24) - (1)) } else { 0 }))
        / (24)) as u16);
}
pub unsafe fn XY_Coord_6(mut x: u16, mut y: u16) -> u32 {
    return ((((y as u32) << (16)) | (x as u32)) as u32);
}
pub unsafe fn XYP_COORD_7(mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: u16 = (unsafe { Pixel_To_Lepton_5(x) });
        let _y: u16 = (unsafe { Pixel_To_Lepton_5(y) });
        XY_Coord_6(_x, _y)
    });
}
pub unsafe fn Coord_Whole_8(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32)) as u32);
}
pub unsafe fn _makepath_9(
    mut path: *mut c_char,
    mut _a1: *const c_char,
    mut _a2: *const c_char,
    mut name: *const c_char,
    mut ext: *const c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as c_char);
    (unsafe { cnc_strncat(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(cnc_strlen((path).cast_const()))).wrapping_sub(1_usize);
            cnc_strncat(___dest, ext, ___n)
        });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        let mut hash: u32 = 2166136261_u32;
        'loop_: while ((*filename) != 0) {
            hash ^= (((*filename) as u8) as u32);
            hash = (hash).wrapping_mul((16777619_u32 as u32));
            filename.postfix_inc();
        }
        return ((((hash) | (1_u32)) as usize) as *const c_void);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {}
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
#[derive(Copy, Clone, Default)]
pub struct TerrainClass {
    pub Type: TerrainType,
    pub Cell: i16,
}
pub type anon_11 = u32;
pub const anon_11_TERRAIN_HEAP_CAPACITY: anon_11 = 64;
pub const anon_11_TERRAIN_HEAP_SLOT: anon_11 = 512;
#[repr(C)]
#[derive(Copy, Clone)]
pub union TerrainHeapStorage {
    pub Bytes: [u8; 32768],
    pub Alignment: *mut c_void,
}
impl Default for TerrainHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass {
    Storage: TerrainHeapStorage,
    FreeFlag: [bool; 64],
    ActivePointers: [*mut TerrainTypeClass; 64],
    ActiveCount: i32,
}
impl TFixedIHeapClass {
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut TerrainTypeClass {
        return ((*this).ActivePointers[(index) as usize]);
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
pub unsafe fn Alloc(this: *mut Self) -> *mut TerrainTypeClass {
        if (((*this).ActiveCount) < (anon_11_TERRAIN_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_11_TERRAIN_HEAP_CAPACITY as i32)) {
                    'for_body: {
                        if !((*this).FreeFlag[(scan) as usize]) {
                            index = scan;
                            break 'loop_;
                        }
                    }
                    scan.postfix_inc();
                }
            }
            if ((index) != (-1_i32)) {
                (*this).ActiveCount.postfix_inc();
                (*this).FreeFlag[(index) as usize] = true;
                let mut pointer: *mut TerrainTypeClass =
                    (((*this).Storage.Bytes.as_mut_ptr().offset(
                        ((index) * (::std::mem::size_of::<TerrainTypeClass>() as i32)) as isize,
                    )) as *mut TerrainTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Free(this: *mut Self, mut pointer: *mut TerrainTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 = ((((((pointer as *mut u8) as usize
                - (*this).Storage.Bytes.as_mut_ptr() as usize)
                / ::std::mem::size_of::<u8>()) as i64)
                / ((::std::mem::size_of::<TerrainTypeClass>() as i32) as i64))
                as i32);
            if ((index) >= (0)) && ((index) < (anon_11_TERRAIN_HEAP_CAPACITY as i32)) {
                if (*this).FreeFlag[(index) as usize] {
                    let mut oldcount: i32 = (*this).ActiveCount;
                    (*this).ActiveCount.postfix_dec();
                    (*this).FreeFlag[(index) as usize] = false;
                    {
                        let mut slot: i32 = 0;
                        'loop_: while ((slot) < (oldcount)) {
                            'for_body: {
                                if (((*this).ActivePointers[(slot) as usize]) == (pointer)) {
                                    {
                                        let mut shift: i32 = slot;
                                        'loop__2: while ((shift) < ((*this).ActiveCount)) {
                                            'for_body_2: {
                                                (*this).ActivePointers[(shift) as usize] = (*this)
                                                    .ActivePointers
                                                    [((shift) + (1)) as usize];
                                            }
                                            shift.postfix_inc();
                                        }
                                    }
                                    break 'loop_;
                                }
                            }
                            slot.postfix_inc();
                        }
                    }
                }
            }
        }
        return ((false) as i32);
    }
}
impl Default for TFixedIHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ini: *const c_char,
    ) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        (&raw mut (*this).FullName).write(name);
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 24]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
    pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName).as_ptr();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectTypeClass {
    // `TYPE.H:44-107`, the flattened `AbstractTypeClass` prefix.

    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub GraphicName: [c_char; 256],
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsSentient: u32,
    pub IsFootprint: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut is_sentient: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut is_footprint: bool,
        mut fullname: i32,
        mut name: *const c_char,
    ) {
        AbstractTypeClass::construct(this.cast(), rtti, id, fullname, name);

        (&raw mut (*this).GraphicName).write([(0 as c_char); 256]);
        (&raw mut (*this).IsCrushable).write((false as u32));
        (&raw mut (*this).IsStealthy).write((is_stealthy as u32));
        (&raw mut (*this).IsSelectable).write((is_selectable as u32));
        (&raw mut (*this).IsLegalTarget).write((is_legal_target as u32));
        (&raw mut (*this).IsInsignificant).write((is_insignificant as u32));
        (&raw mut (*this).IsImmune).write((is_immune as u32));
        (&raw mut (*this).IsSentient).write((is_sentient as u32));
        (&raw mut (*this).IsFootprint).write((is_footprint as u32));
        (&raw mut (*this).Armor).write(ArmorType_ARMOR_NONE);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).DimensionData).write(std::ptr::null_mut());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
        (*this).DimensionData = std::ptr::null_mut();
    }
    pub unsafe fn Graphic_Name(this: *const Self) -> *const c_char {
        if (((*this).GraphicName[(0) as usize] as i32) != (('\0' as c_char) as i32)) {
            return ((*this).GraphicName).as_ptr();
        }
        return (unsafe { AbstractTypeClass::Name(this.cast()) });
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return (*this).ImageData;
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TerrainTypeClass {
    // `TYPE.H:44-267`, the flattened base prefix.

    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
    pub GraphicName: [c_char; 256],
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsSentient: u32,
    pub IsFootprint: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const c_void,
    pub Type: TerrainType,
    pub CenterBase: u32,
    pub Theater: i32,
    pub IsWaterBased: u32,
    Occupy: *const i16,
    Overlap: *const i16,
}
impl TerrainTypeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut terrain: TerrainType,
        mut theater: i32,
        mut centerbase: u32,
        mut is_immune: bool,
        mut is_water: bool,
        mut ininame: *const c_char,
        mut fullname: i32,
        mut occupy: *const i16,
        mut overlap: *const i16,
    ) {
        ObjectTypeClass::construct(
            this.cast(),
            RTTIType_RTTI_TERRAINTYPE,
            terrain as i32,
            true,
            true,
            false,
            false,
            true,
            is_immune,
            true,
            fullname,
            ininame,
        );

        (&raw mut (*this).Type).write(terrain);
        (&raw mut (*this).CenterBase).write(centerbase);
        (&raw mut (*this).Theater).write(theater);
        (&raw mut (*this).IsWaterBased).write((is_water as u32));
        (&raw mut (*this).Occupy).write(occupy);
        (&raw mut (*this).Overlap).write(overlap);
        (*this).MaxStrength = 800_u16;
        (*this).Armor = ArmorType_ARMOR_WOOD;
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*TerrainTypes_12_get_mut()),
            )
        }) as *mut c_void);
    }
pub unsafe fn operator_delete(mut pointer: *mut c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*TerrainTypes_12_get_mut()),
                (pointer as *mut TerrainTypeClass),
            )
        });
    }
pub unsafe fn Init_Heap() {
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Tree1Class_57_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Tree2Class_58_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Tree3Class_59_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Tree5Class_60_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Tree6Class_61_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Tree7Class_62_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Tree8Class_63_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Tree10Class_64_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Tree11Class_65_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Tree12Class_66_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Tree13Class_67_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Tree14Class_68_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Tree15Class_69_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Tree16Class_70_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Tree17Class_71_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Clump1Class_72_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Clump2Class_73_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Clump3Class_74_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Clump4Class_75_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Clump5Class_76_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Ice01_52_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Ice02_53_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Ice03_54_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Ice04_55_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Ice05_56_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Boxes01_43_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Boxes02_44_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Boxes03_45_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Boxes04_46_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Boxes05_47_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Boxes06_48_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Boxes07_49_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Boxes08_50_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Boxes09_51_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *TerrainTypes_12_get_mut());
            if !__p.is_null() {
                *__p = *Mine_42_get_mut();
            }
        }
    }
pub unsafe fn One_Time() {}
pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*LastTheater_3_get_mut()) as i32))
        {
            {
                let mut index: TerrainType = TerrainType_TERRAIN_FIRST;
                'loop_: while ((index as i32) < (TerrainType_TERRAIN_COUNT as i32)) {
                    'for_body: {
                        let terrain: *const TerrainTypeClass =
                            (unsafe { TerrainTypeClass::As_Reference(index) });
                        let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                        (*(&raw const (*terrain).ImageData).cast_mut()) = std::ptr::null();
                        if ((((*terrain).Theater) & ((1) << (theater as i32))) != 0) {
                            (unsafe {
                                _makepath_9(
                                    fullname.as_mut_ptr(),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                    (*terrain).IniName.as_ptr(),
                                    (*Theaters_2_get_mut())
                                        [(theater) as usize]
                                        .Suffix
                                        .as_ptr(),
                                )
                            });
                            (*(&raw const (*terrain).ImageData).cast_mut()) =
                                (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                            (*IsTheaterShape_4_get_mut()) =
                                true;
                            if !(((*terrain).RadarIcon).is_null()) {
                                {
                                    let mut __p = ((*terrain).RadarIcon as *mut c_char);
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(
                                            ::std::slice::from_raw_parts_mut(
                                                __p,
                                                cnc_malloc_usable_size(
                                                    __p as *mut c_void,
                                                ) / ::std::mem::size_of::<c_char>(),
                                            ),
                                        ))
                                    }
                                };
                            }
                            (*(&raw const (*terrain).RadarIcon).cast_mut()) = (unsafe {
                                Get_Radar_Icon_77(
                                    (unsafe {
                                        ObjectTypeClass::Get_Image_Data((&raw const (*terrain)).cast())
                                    }),
                                    0,
                                    1,
                                    3,
                                )
                            });
                            (*IsTheaterShape_4_get_mut()) =
                                false;
                        }
                    }
                    (unsafe {
                        let _n: *mut TerrainType = &mut index;
                        operator_post_inc_1(_n, 0)
                    });
                }
            }
        }
    }
pub unsafe fn From_Name(mut name: *const c_char) -> TerrainType {
        let mut index: TerrainType = (0 as c_char);
        if !((name).is_null()) {
            index = TerrainType_TERRAIN_FIRST;
            'loop_: while ((index as i32) < (TerrainType_TERRAIN_COUNT as i32)) {
                'for_body: {
                    if ((unsafe {
                        stricmp_78(
                            name,
                            ((*(unsafe { TerrainTypeClass::As_Reference(index) }))
                                .IniName
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    }) == (0))
                    {
                        return (index);
                    }
                }
                (unsafe {
                    let _n: *mut TerrainType = &mut index;
                    operator_post_inc_1(_n, 0)
                });
            }
        }
        return (TerrainType_TERRAIN_NONE);
    }
pub unsafe fn Create_And_Place(this: *const Self, mut cell: i16, mut _a1: HousesType) -> bool {
        if !({
            let mut __p: *mut TerrainClass = Box::leak(Box::new(std::mem::zeroed()));
            TerrainClass::construct(__p, (*this).Type, cell);
            __p
        })
        .is_null()
        {
            return (true);
        }
        return (false);
    }
pub unsafe fn Create_One_Of(
        this: *const Self,
        mut _a0: *mut TerrainTypeClass_HouseClass,
    ) -> *mut ObjectClass {
        return ({
            let mut __p: *mut TerrainClass = Box::leak(Box::new(std::mem::zeroed()));
            TerrainClass::construct(__p, (*this).Type, (-1_i32 as i16));
            __p as *mut ObjectClass
        });
    }
pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        if !(((*this).Occupy).is_null()) {
            return ((*this).Occupy);
        };
        return (&(*_simple_79_get_mut())[(0) as usize]
            as *const i16);
    }
pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        if !(((*this).Overlap).is_null()) {
            return ((*this).Overlap);
        };
        return (&(*_simple_80_get_mut())[(0) as usize]
            as *const i16);
    }
pub unsafe fn As_Reference(mut type_: TerrainType) -> *mut TerrainTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*TerrainTypes_12_get_mut()),
                (type_ as i32),
            )
        }));
    }
pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return (unsafe { Coord_Whole_8(coord) });
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List000011101000_22_SyncCell<T>(T);
impl<T> std::ops::Deref for _List000011101000_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List000011101000_22_SyncCell<T> {}
unsafe impl<T> Send for _List000011101000_22_SyncCell<T> {}

unsafe fn __static_init__List000011101000_22() -> _List000011101000_22_SyncCell<[i16; 5]> {
    _List000011101000_22_SyncCell(unsafe { 
        [
            128_i16,
            (((128) + (1)) as i16),
            (((128) + (2)) as i16),
            (((128) * (2)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _List000011101000_22: std::sync::OnceLock<_List000011101000_22_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List000011101000_22_get() -> &'static [i16; 5] {
    &_List000011101000_22.get_or_init(|| unsafe { __static_init__List000011101000_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List000011101000_22_get_mut() -> &'static mut [i16; 5] {
    let cell = _List000011101000_22.get_or_init(|| unsafe { __static_init__List000011101000_22() });
    &mut (*(cell as *const _List000011101000_22_SyncCell<[i16; 5]> as *mut _List000011101000_22_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List000110_23_SyncCell<T>(T);
impl<T> std::ops::Deref for _List000110_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List000110_23_SyncCell<T> {}
unsafe impl<T> Send for _List000110_23_SyncCell<T> {}

unsafe fn __static_init__List000110_23() -> _List000110_23_SyncCell<[i16; 3]> {
    _List000110_23_SyncCell(unsafe {  [128_i16, (((128) + (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List000110_23: std::sync::OnceLock<_List000110_23_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List000110_23_get() -> &'static [i16; 3] {
    &_List000110_23.get_or_init(|| unsafe { __static_init__List000110_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List000110_23_get_mut() -> &'static mut [i16; 3] {
    let cell = _List000110_23.get_or_init(|| unsafe { __static_init__List000110_23() });
    &mut (*(cell as *const _List000110_23_SyncCell<[i16; 3]> as *mut _List000110_23_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List001011100110_24_SyncCell<T>(T);
impl<T> std::ops::Deref for _List001011100110_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List001011100110_24_SyncCell<T> {}
unsafe impl<T> Send for _List001011100110_24_SyncCell<T> {}

unsafe fn __static_init__List001011100110_24() -> _List001011100110_24_SyncCell<[i16; 7]> {
    _List001011100110_24_SyncCell(unsafe { 
        [
            2_i16,
            128_i16,
            (((128) + (1)) as i16),
            (((128) + (2)) as i16),
            ((((128) * (2)) + (1)) as i16),
            ((((128) * (2)) + (2)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _List001011100110_24: std::sync::OnceLock<_List001011100110_24_SyncCell<[i16; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List001011100110_24_get() -> &'static [i16; 7] {
    &_List001011100110_24.get_or_init(|| unsafe { __static_init__List001011100110_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List001011100110_24_get_mut() -> &'static mut [i16; 7] {
    let cell = _List001011100110_24.get_or_init(|| unsafe { __static_init__List001011100110_24() });
    &mut (*(cell as *const _List001011100110_24_SyncCell<[i16; 7]> as *mut _List001011100110_24_SyncCell<[i16; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List0010_25_SyncCell<T>(T);
impl<T> std::ops::Deref for _List0010_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List0010_25_SyncCell<T> {}
unsafe impl<T> Send for _List0010_25_SyncCell<T> {}

unsafe fn __static_init__List0010_25() -> _List0010_25_SyncCell<[i16; 2]> {
    _List0010_25_SyncCell(unsafe {  [128_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List0010_25: std::sync::OnceLock<_List0010_25_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List0010_25_get() -> &'static [i16; 2] {
    &_List0010_25.get_or_init(|| unsafe { __static_init__List0010_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List0010_25_get_mut() -> &'static mut [i16; 2] {
    let cell = _List0010_25.get_or_init(|| unsafe { __static_init__List0010_25() });
    &mut (*(cell as *const _List0010_25_SyncCell<[i16; 2]> as *mut _List0010_25_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List0011_26_SyncCell<T>(T);
impl<T> std::ops::Deref for _List0011_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List0011_26_SyncCell<T> {}
unsafe impl<T> Send for _List0011_26_SyncCell<T> {}

unsafe fn __static_init__List0011_26() -> _List0011_26_SyncCell<[i16; 3]> {
    _List0011_26_SyncCell(unsafe {  [128_i16, (((128) + (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List0011_26: std::sync::OnceLock<_List0011_26_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List0011_26_get() -> &'static [i16; 3] {
    &_List0011_26.get_or_init(|| unsafe { __static_init__List0011_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List0011_26_get_mut() -> &'static mut [i16; 3] {
    let cell = _List0011_26.get_or_init(|| unsafe { __static_init__List0011_26() });
    &mut (*(cell as *const _List0011_26_SyncCell<[i16; 3]> as *mut _List0011_26_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List001_27_SyncCell<T>(T);
impl<T> std::ops::Deref for _List001_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List001_27_SyncCell<T> {}
unsafe impl<T> Send for _List001_27_SyncCell<T> {}

unsafe fn __static_init__List001_27() -> _List001_27_SyncCell<[i16; 2]> {
    _List001_27_SyncCell(unsafe {  [2_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List001_27: std::sync::OnceLock<_List001_27_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List001_27_get() -> &'static [i16; 2] {
    &_List001_27.get_or_init(|| unsafe { __static_init__List001_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List001_27_get_mut() -> &'static mut [i16; 2] {
    let cell = _List001_27.get_or_init(|| unsafe { __static_init__List001_27() });
    &mut (*(cell as *const _List001_27_SyncCell<[i16; 2]> as *mut _List001_27_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List010110_28_SyncCell<T>(T);
impl<T> std::ops::Deref for _List010110_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List010110_28_SyncCell<T> {}
unsafe impl<T> Send for _List010110_28_SyncCell<T> {}

unsafe fn __static_init__List010110_28() -> _List010110_28_SyncCell<[i16; 4]> {
    _List010110_28_SyncCell(unsafe {  [1_i16, 128_i16, (((128) + (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List010110_28: std::sync::OnceLock<_List010110_28_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List010110_28_get() -> &'static [i16; 4] {
    &_List010110_28.get_or_init(|| unsafe { __static_init__List010110_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List010110_28_get_mut() -> &'static mut [i16; 4] {
    let cell = _List010110_28.get_or_init(|| unsafe { __static_init__List010110_28() });
    &mut (*(cell as *const _List010110_28_SyncCell<[i16; 4]> as *mut _List010110_28_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List01_29_SyncCell<T>(T);
impl<T> std::ops::Deref for _List01_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List01_29_SyncCell<T> {}
unsafe impl<T> Send for _List01_29_SyncCell<T> {}

unsafe fn __static_init__List01_29() -> _List01_29_SyncCell<[i16; 2]> {
    _List01_29_SyncCell(unsafe {  [1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List01_29: std::sync::OnceLock<_List01_29_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List01_29_get() -> &'static [i16; 2] {
    &_List01_29.get_or_init(|| unsafe { __static_init__List01_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List01_29_get_mut() -> &'static mut [i16; 2] {
    let cell = _List01_29.get_or_init(|| unsafe { __static_init__List01_29() });
    &mut (*(cell as *const _List01_29_SyncCell<[i16; 2]> as *mut _List01_29_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List11_30_SyncCell<T>(T);
impl<T> std::ops::Deref for _List11_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List11_30_SyncCell<T> {}
unsafe impl<T> Send for _List11_30_SyncCell<T> {}

unsafe fn __static_init__List11_30() -> _List11_30_SyncCell<[i16; 3]> {
    _List11_30_SyncCell(unsafe {  [0_i16, 1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List11_30: std::sync::OnceLock<_List11_30_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List11_30_get() -> &'static [i16; 3] {
    &_List11_30.get_or_init(|| unsafe { __static_init__List11_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List11_30_get_mut() -> &'static mut [i16; 3] {
    let cell = _List11_30.get_or_init(|| unsafe { __static_init__List11_30() });
    &mut (*(cell as *const _List11_30_SyncCell<[i16; 3]> as *mut _List11_30_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List1001_31_SyncCell<T>(T);
impl<T> std::ops::Deref for _List1001_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List1001_31_SyncCell<T> {}
unsafe impl<T> Send for _List1001_31_SyncCell<T> {}

unsafe fn __static_init__List1001_31() -> _List1001_31_SyncCell<[i16; 3]> {
    _List1001_31_SyncCell(unsafe {  [0_i16, (((128) + (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List1001_31: std::sync::OnceLock<_List1001_31_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List1001_31_get() -> &'static [i16; 3] {
    &_List1001_31.get_or_init(|| unsafe { __static_init__List1001_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List1001_31_get_mut() -> &'static mut [i16; 3] {
    let cell = _List1001_31.get_or_init(|| unsafe { __static_init__List1001_31() });
    &mut (*(cell as *const _List1001_31_SyncCell<[i16; 3]> as *mut _List1001_31_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List1010_32_SyncCell<T>(T);
impl<T> std::ops::Deref for _List1010_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List1010_32_SyncCell<T> {}
unsafe impl<T> Send for _List1010_32_SyncCell<T> {}

unsafe fn __static_init__List1010_32() -> _List1010_32_SyncCell<[i16; 3]> {
    _List1010_32_SyncCell(unsafe {  [0_i16, 128_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List1010_32: std::sync::OnceLock<_List1010_32_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List1010_32_get() -> &'static [i16; 3] {
    &_List1010_32.get_or_init(|| unsafe { __static_init__List1010_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List1010_32_get_mut() -> &'static mut [i16; 3] {
    let cell = _List1010_32.get_or_init(|| unsafe { __static_init__List1010_32() });
    &mut (*(cell as *const _List1010_32_SyncCell<[i16; 3]> as *mut _List1010_32_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List101001_33_SyncCell<T>(T);
impl<T> std::ops::Deref for _List101001_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List101001_33_SyncCell<T> {}
unsafe impl<T> Send for _List101001_33_SyncCell<T> {}

unsafe fn __static_init__List101001_33() -> _List101001_33_SyncCell<[i16; 4]> {
    _List101001_33_SyncCell(unsafe {  [0_i16, 2_i16, (((128) + (2)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List101001_33: std::sync::OnceLock<_List101001_33_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List101001_33_get() -> &'static [i16; 4] {
    &_List101001_33.get_or_init(|| unsafe { __static_init__List101001_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List101001_33_get_mut() -> &'static mut [i16; 4] {
    let cell = _List101001_33.get_or_init(|| unsafe { __static_init__List101001_33() });
    &mut (*(cell as *const _List101001_33_SyncCell<[i16; 4]> as *mut _List101001_33_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List10_34_SyncCell<T>(T);
impl<T> std::ops::Deref for _List10_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List10_34_SyncCell<T> {}
unsafe impl<T> Send for _List10_34_SyncCell<T> {}

unsafe fn __static_init__List10_34() -> _List10_34_SyncCell<[i16; 2]> {
    _List10_34_SyncCell(unsafe {  [0_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List10_34: std::sync::OnceLock<_List10_34_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List10_34_get() -> &'static [i16; 2] {
    &_List10_34.get_or_init(|| unsafe { __static_init__List10_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List10_34_get_mut() -> &'static mut [i16; 2] {
    let cell = _List10_34.get_or_init(|| unsafe { __static_init__List10_34() });
    &mut (*(cell as *const _List10_34_SyncCell<[i16; 2]> as *mut _List10_34_SyncCell<[i16; 2]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List110000011001_35_SyncCell<T>(T);
impl<T> std::ops::Deref for _List110000011001_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List110000011001_35_SyncCell<T> {}
unsafe impl<T> Send for _List110000011001_35_SyncCell<T> {}

unsafe fn __static_init__List110000011001_35() -> _List110000011001_35_SyncCell<[i16; 6]> {
    _List110000011001_35_SyncCell(unsafe { 
        [
            0_i16,
            1_i16,
            (((128) + (3)) as i16),
            (((128) * (2)) as i16),
            ((((128) * (2)) + (3)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _List110000011001_35: std::sync::OnceLock<_List110000011001_35_SyncCell<[i16; 6]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List110000011001_35_get() -> &'static [i16; 6] {
    &_List110000011001_35.get_or_init(|| unsafe { __static_init__List110000011001_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List110000011001_35_get_mut() -> &'static mut [i16; 6] {
    let cell = _List110000011001_35.get_or_init(|| unsafe { __static_init__List110000011001_35() });
    &mut (*(cell as *const _List110000011001_35_SyncCell<[i16; 6]> as *mut _List110000011001_35_SyncCell<[i16; 6]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List110001_36_SyncCell<T>(T);
impl<T> std::ops::Deref for _List110001_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List110001_36_SyncCell<T> {}
unsafe impl<T> Send for _List110001_36_SyncCell<T> {}

unsafe fn __static_init__List110001_36() -> _List110001_36_SyncCell<[i16; 4]> {
    _List110001_36_SyncCell(unsafe {  [0_i16, 1_i16, (((128) + (2)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List110001_36: std::sync::OnceLock<_List110001_36_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List110001_36_get() -> &'static [i16; 4] {
    &_List110001_36.get_or_init(|| unsafe { __static_init__List110001_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List110001_36_get_mut() -> &'static mut [i16; 4] {
    let cell = _List110001_36.get_or_init(|| unsafe { __static_init__List110001_36() });
    &mut (*(cell as *const _List110001_36_SyncCell<[i16; 4]> as *mut _List110001_36_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List1100_37_SyncCell<T>(T);
impl<T> std::ops::Deref for _List1100_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List1100_37_SyncCell<T> {}
unsafe impl<T> Send for _List1100_37_SyncCell<T> {}

unsafe fn __static_init__List1100_37() -> _List1100_37_SyncCell<[i16; 3]> {
    _List1100_37_SyncCell(unsafe {  [0_i16, 1_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List1100_37: std::sync::OnceLock<_List1100_37_SyncCell<[i16; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List1100_37_get() -> &'static [i16; 3] {
    &_List1100_37.get_or_init(|| unsafe { __static_init__List1100_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List1100_37_get_mut() -> &'static mut [i16; 3] {
    let cell = _List1100_37.get_or_init(|| unsafe { __static_init__List1100_37() });
    &mut (*(cell as *const _List1100_37_SyncCell<[i16; 3]> as *mut _List1100_37_SyncCell<[i16; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List110110_38_SyncCell<T>(T);
impl<T> std::ops::Deref for _List110110_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List110110_38_SyncCell<T> {}
unsafe impl<T> Send for _List110110_38_SyncCell<T> {}

unsafe fn __static_init__List110110_38() -> _List110110_38_SyncCell<[i16; 5]> {
    _List110110_38_SyncCell(unsafe { 
        [0_i16, 1_i16, 128_i16, (((128) + (1)) as i16), 32767_i16]
    
    })
}

/// The static, initialised exactly once.
pub static _List110110_38: std::sync::OnceLock<_List110110_38_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List110110_38_get() -> &'static [i16; 5] {
    &_List110110_38.get_or_init(|| unsafe { __static_init__List110110_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List110110_38_get_mut() -> &'static mut [i16; 5] {
    let cell = _List110110_38.get_or_init(|| unsafe { __static_init__List110110_38() });
    &mut (*(cell as *const _List110110_38_SyncCell<[i16; 5]> as *mut _List110110_38_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List1101_39_SyncCell<T>(T);
impl<T> std::ops::Deref for _List1101_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List1101_39_SyncCell<T> {}
unsafe impl<T> Send for _List1101_39_SyncCell<T> {}

unsafe fn __static_init__List1101_39() -> _List1101_39_SyncCell<[i16; 4]> {
    _List1101_39_SyncCell(unsafe {  [0_i16, 1_i16, (((128) + (1)) as i16), 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _List1101_39: std::sync::OnceLock<_List1101_39_SyncCell<[i16; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List1101_39_get() -> &'static [i16; 4] {
    &_List1101_39.get_or_init(|| unsafe { __static_init__List1101_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List1101_39_get_mut() -> &'static mut [i16; 4] {
    let cell = _List1101_39.get_or_init(|| unsafe { __static_init__List1101_39() });
    &mut (*(cell as *const _List1101_39_SyncCell<[i16; 4]> as *mut _List1101_39_SyncCell<[i16; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List1111_40_SyncCell<T>(T);
impl<T> std::ops::Deref for _List1111_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List1111_40_SyncCell<T> {}
unsafe impl<T> Send for _List1111_40_SyncCell<T> {}

unsafe fn __static_init__List1111_40() -> _List1111_40_SyncCell<[i16; 5]> {
    _List1111_40_SyncCell(unsafe { 
    [0_i16, 1_i16, 128_i16, (((128) + (1)) as i16), 32767_i16]

    })
}

/// The static, initialised exactly once.
pub static _List1111_40: std::sync::OnceLock<_List1111_40_SyncCell<[i16; 5]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List1111_40_get() -> &'static [i16; 5] {
    &_List1111_40.get_or_init(|| unsafe { __static_init__List1111_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List1111_40_get_mut() -> &'static mut [i16; 5] {
    let cell = _List1111_40.get_or_init(|| unsafe { __static_init__List1111_40() });
    &mut (*(cell as *const _List1111_40_SyncCell<[i16; 5]> as *mut _List1111_40_SyncCell<[i16; 5]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _List111000010110_41_SyncCell<T>(T);
impl<T> std::ops::Deref for _List111000010110_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _List111000010110_41_SyncCell<T> {}
unsafe impl<T> Send for _List111000010110_41_SyncCell<T> {}

unsafe fn __static_init__List111000010110_41() -> _List111000010110_41_SyncCell<[i16; 7]> {
    _List111000010110_41_SyncCell(unsafe { 
        [
            0_i16,
            1_i16,
            2_i16,
            (((128) + (3)) as i16),
            ((((128) * (2)) + (1)) as i16),
            ((((128) * (2)) + (2)) as i16),
            32767_i16,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _List111000010110_41: std::sync::OnceLock<_List111000010110_41_SyncCell<[i16; 7]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _List111000010110_41_get() -> &'static [i16; 7] {
    &_List111000010110_41.get_or_init(|| unsafe { __static_init__List111000010110_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _List111000010110_41_get_mut() -> &'static mut [i16; 7] {
    let cell = _List111000010110_41.get_or_init(|| unsafe { __static_init__List111000010110_41() });
    &mut (*(cell as *const _List111000010110_41_SyncCell<[i16; 7]> as *mut _List111000010110_41_SyncCell<[i16; 7]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Mine_42_SyncCell<T>(T);
impl<T> std::ops::Deref for Mine_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Mine_42_SyncCell<T> {}
unsafe impl<T> Send for Mine_42_SyncCell<T> {}

unsafe fn __static_init_Mine_42() -> Mine_42_SyncCell<TerrainTypeClass> {
    Mine_42_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_MINE,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"MINE".as_ptr(),
                505,
                (*_List10_34_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Mine_42: std::sync::OnceLock<Mine_42_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Mine_42_get() -> &'static TerrainTypeClass {
    &Mine_42.get_or_init(|| unsafe { __static_init_Mine_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Mine_42_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Mine_42.get_or_init(|| unsafe { __static_init_Mine_42() });
    &mut (*(cell as *const Mine_42_SyncCell<TerrainTypeClass> as *mut Mine_42_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boxes01_43_SyncCell<T>(T);
impl<T> std::ops::Deref for Boxes01_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boxes01_43_SyncCell<T> {}
unsafe impl<T> Send for Boxes01_43_SyncCell<T> {}

unsafe fn __static_init_Boxes01_43() -> Boxes01_43_SyncCell<TerrainTypeClass> {
    Boxes01_43_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES01,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES01".as_ptr(),
                220,
                (*_List10_34_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Boxes01_43: std::sync::OnceLock<Boxes01_43_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boxes01_43_get() -> &'static TerrainTypeClass {
    &Boxes01_43.get_or_init(|| unsafe { __static_init_Boxes01_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boxes01_43_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Boxes01_43.get_or_init(|| unsafe { __static_init_Boxes01_43() });
    &mut (*(cell as *const Boxes01_43_SyncCell<TerrainTypeClass> as *mut Boxes01_43_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boxes02_44_SyncCell<T>(T);
impl<T> std::ops::Deref for Boxes02_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boxes02_44_SyncCell<T> {}
unsafe impl<T> Send for Boxes02_44_SyncCell<T> {}

unsafe fn __static_init_Boxes02_44() -> Boxes02_44_SyncCell<TerrainTypeClass> {
    Boxes02_44_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES02,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES02".as_ptr(),
                220,
                (*_List10_34_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Boxes02_44: std::sync::OnceLock<Boxes02_44_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boxes02_44_get() -> &'static TerrainTypeClass {
    &Boxes02_44.get_or_init(|| unsafe { __static_init_Boxes02_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boxes02_44_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Boxes02_44.get_or_init(|| unsafe { __static_init_Boxes02_44() });
    &mut (*(cell as *const Boxes02_44_SyncCell<TerrainTypeClass> as *mut Boxes02_44_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boxes03_45_SyncCell<T>(T);
impl<T> std::ops::Deref for Boxes03_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boxes03_45_SyncCell<T> {}
unsafe impl<T> Send for Boxes03_45_SyncCell<T> {}

unsafe fn __static_init_Boxes03_45() -> Boxes03_45_SyncCell<TerrainTypeClass> {
    Boxes03_45_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES03,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES03".as_ptr(),
                220,
                (*_List10_34_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Boxes03_45: std::sync::OnceLock<Boxes03_45_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boxes03_45_get() -> &'static TerrainTypeClass {
    &Boxes03_45.get_or_init(|| unsafe { __static_init_Boxes03_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boxes03_45_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Boxes03_45.get_or_init(|| unsafe { __static_init_Boxes03_45() });
    &mut (*(cell as *const Boxes03_45_SyncCell<TerrainTypeClass> as *mut Boxes03_45_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boxes04_46_SyncCell<T>(T);
impl<T> std::ops::Deref for Boxes04_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boxes04_46_SyncCell<T> {}
unsafe impl<T> Send for Boxes04_46_SyncCell<T> {}

unsafe fn __static_init_Boxes04_46() -> Boxes04_46_SyncCell<TerrainTypeClass> {
    Boxes04_46_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES04,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES04".as_ptr(),
                220,
                (*_List10_34_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Boxes04_46: std::sync::OnceLock<Boxes04_46_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boxes04_46_get() -> &'static TerrainTypeClass {
    &Boxes04_46.get_or_init(|| unsafe { __static_init_Boxes04_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boxes04_46_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Boxes04_46.get_or_init(|| unsafe { __static_init_Boxes04_46() });
    &mut (*(cell as *const Boxes04_46_SyncCell<TerrainTypeClass> as *mut Boxes04_46_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boxes05_47_SyncCell<T>(T);
impl<T> std::ops::Deref for Boxes05_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boxes05_47_SyncCell<T> {}
unsafe impl<T> Send for Boxes05_47_SyncCell<T> {}

unsafe fn __static_init_Boxes05_47() -> Boxes05_47_SyncCell<TerrainTypeClass> {
    Boxes05_47_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES05,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES05".as_ptr(),
                220,
                (*_List10_34_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Boxes05_47: std::sync::OnceLock<Boxes05_47_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boxes05_47_get() -> &'static TerrainTypeClass {
    &Boxes05_47.get_or_init(|| unsafe { __static_init_Boxes05_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boxes05_47_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Boxes05_47.get_or_init(|| unsafe { __static_init_Boxes05_47() });
    &mut (*(cell as *const Boxes05_47_SyncCell<TerrainTypeClass> as *mut Boxes05_47_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boxes06_48_SyncCell<T>(T);
impl<T> std::ops::Deref for Boxes06_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boxes06_48_SyncCell<T> {}
unsafe impl<T> Send for Boxes06_48_SyncCell<T> {}

unsafe fn __static_init_Boxes06_48() -> Boxes06_48_SyncCell<TerrainTypeClass> {
    Boxes06_48_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES06,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES06".as_ptr(),
                220,
                (*_List10_34_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Boxes06_48: std::sync::OnceLock<Boxes06_48_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boxes06_48_get() -> &'static TerrainTypeClass {
    &Boxes06_48.get_or_init(|| unsafe { __static_init_Boxes06_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boxes06_48_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Boxes06_48.get_or_init(|| unsafe { __static_init_Boxes06_48() });
    &mut (*(cell as *const Boxes06_48_SyncCell<TerrainTypeClass> as *mut Boxes06_48_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boxes07_49_SyncCell<T>(T);
impl<T> std::ops::Deref for Boxes07_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boxes07_49_SyncCell<T> {}
unsafe impl<T> Send for Boxes07_49_SyncCell<T> {}

unsafe fn __static_init_Boxes07_49() -> Boxes07_49_SyncCell<TerrainTypeClass> {
    Boxes07_49_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES07,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES07".as_ptr(),
                220,
                (*_List10_34_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Boxes07_49: std::sync::OnceLock<Boxes07_49_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boxes07_49_get() -> &'static TerrainTypeClass {
    &Boxes07_49.get_or_init(|| unsafe { __static_init_Boxes07_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boxes07_49_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Boxes07_49.get_or_init(|| unsafe { __static_init_Boxes07_49() });
    &mut (*(cell as *const Boxes07_49_SyncCell<TerrainTypeClass> as *mut Boxes07_49_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boxes08_50_SyncCell<T>(T);
impl<T> std::ops::Deref for Boxes08_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boxes08_50_SyncCell<T> {}
unsafe impl<T> Send for Boxes08_50_SyncCell<T> {}

unsafe fn __static_init_Boxes08_50() -> Boxes08_50_SyncCell<TerrainTypeClass> {
    Boxes08_50_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES08,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES08".as_ptr(),
                220,
                (*_List10_34_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Boxes08_50: std::sync::OnceLock<Boxes08_50_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boxes08_50_get() -> &'static TerrainTypeClass {
    &Boxes08_50.get_or_init(|| unsafe { __static_init_Boxes08_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boxes08_50_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Boxes08_50.get_or_init(|| unsafe { __static_init_Boxes08_50() });
    &mut (*(cell as *const Boxes08_50_SyncCell<TerrainTypeClass> as *mut Boxes08_50_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Boxes09_51_SyncCell<T>(T);
impl<T> std::ops::Deref for Boxes09_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Boxes09_51_SyncCell<T> {}
unsafe impl<T> Send for Boxes09_51_SyncCell<T> {}

unsafe fn __static_init_Boxes09_51() -> Boxes09_51_SyncCell<TerrainTypeClass> {
    Boxes09_51_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES09,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES09".as_ptr(),
                220,
                (*_List10_34_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Boxes09_51: std::sync::OnceLock<Boxes09_51_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Boxes09_51_get() -> &'static TerrainTypeClass {
    &Boxes09_51.get_or_init(|| unsafe { __static_init_Boxes09_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Boxes09_51_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Boxes09_51.get_or_init(|| unsafe { __static_init_Boxes09_51() });
    &mut (*(cell as *const Boxes09_51_SyncCell<TerrainTypeClass> as *mut Boxes09_51_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ice01_52_SyncCell<T>(T);
impl<T> std::ops::Deref for Ice01_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ice01_52_SyncCell<T> {}
unsafe impl<T> Send for Ice01_52_SyncCell<T> {}

unsafe fn __static_init_Ice01_52() -> Ice01_52_SyncCell<TerrainTypeClass> {
    Ice01_52_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ICE01,
                ((1) << (TheaterType_THEATER_SNOW as i32)),
                (unsafe { XYP_COORD_7(24, 24) }),
                true,
                true,
                c"ICE01".as_ptr(),
                480,
                (*_List1111_40_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Ice01_52: std::sync::OnceLock<Ice01_52_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ice01_52_get() -> &'static TerrainTypeClass {
    &Ice01_52.get_or_init(|| unsafe { __static_init_Ice01_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ice01_52_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Ice01_52.get_or_init(|| unsafe { __static_init_Ice01_52() });
    &mut (*(cell as *const Ice01_52_SyncCell<TerrainTypeClass> as *mut Ice01_52_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ice02_53_SyncCell<T>(T);
impl<T> std::ops::Deref for Ice02_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ice02_53_SyncCell<T> {}
unsafe impl<T> Send for Ice02_53_SyncCell<T> {}

unsafe fn __static_init_Ice02_53() -> Ice02_53_SyncCell<TerrainTypeClass> {
    Ice02_53_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ICE02,
                ((1) << (TheaterType_THEATER_SNOW as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                true,
                c"ICE02".as_ptr(),
                480,
                (*_List1010_32_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Ice02_53: std::sync::OnceLock<Ice02_53_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ice02_53_get() -> &'static TerrainTypeClass {
    &Ice02_53.get_or_init(|| unsafe { __static_init_Ice02_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ice02_53_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Ice02_53.get_or_init(|| unsafe { __static_init_Ice02_53() });
    &mut (*(cell as *const Ice02_53_SyncCell<TerrainTypeClass> as *mut Ice02_53_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ice03_54_SyncCell<T>(T);
impl<T> std::ops::Deref for Ice03_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ice03_54_SyncCell<T> {}
unsafe impl<T> Send for Ice03_54_SyncCell<T> {}

unsafe fn __static_init_Ice03_54() -> Ice03_54_SyncCell<TerrainTypeClass> {
    Ice03_54_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ICE03,
                ((1) << (TheaterType_THEATER_SNOW as i32)),
                (unsafe { XYP_COORD_7(24, 12) }),
                true,
                true,
                c"ICE03".as_ptr(),
                480,
                (*_List11_30_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Ice03_54: std::sync::OnceLock<Ice03_54_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ice03_54_get() -> &'static TerrainTypeClass {
    &Ice03_54.get_or_init(|| unsafe { __static_init_Ice03_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ice03_54_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Ice03_54.get_or_init(|| unsafe { __static_init_Ice03_54() });
    &mut (*(cell as *const Ice03_54_SyncCell<TerrainTypeClass> as *mut Ice03_54_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ice04_55_SyncCell<T>(T);
impl<T> std::ops::Deref for Ice04_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ice04_55_SyncCell<T> {}
unsafe impl<T> Send for Ice04_55_SyncCell<T> {}

unsafe fn __static_init_Ice04_55() -> Ice04_55_SyncCell<TerrainTypeClass> {
    Ice04_55_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ICE04,
                ((1) << (TheaterType_THEATER_SNOW as i32)),
                (unsafe { XYP_COORD_7(12, 12) }),
                true,
                true,
                c"ICE04".as_ptr(),
                480,
                (*_List10_34_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Ice04_55: std::sync::OnceLock<Ice04_55_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ice04_55_get() -> &'static TerrainTypeClass {
    &Ice04_55.get_or_init(|| unsafe { __static_init_Ice04_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ice04_55_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Ice04_55.get_or_init(|| unsafe { __static_init_Ice04_55() });
    &mut (*(cell as *const Ice04_55_SyncCell<TerrainTypeClass> as *mut Ice04_55_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Ice05_56_SyncCell<T>(T);
impl<T> std::ops::Deref for Ice05_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Ice05_56_SyncCell<T> {}
unsafe impl<T> Send for Ice05_56_SyncCell<T> {}

unsafe fn __static_init_Ice05_56() -> Ice05_56_SyncCell<TerrainTypeClass> {
    Ice05_56_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ICE05,
                ((1) << (TheaterType_THEATER_SNOW as i32)),
                (unsafe { XYP_COORD_7(12, 12) }),
                true,
                true,
                c"ICE05".as_ptr(),
                480,
                (*_List10_34_get_mut()).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Ice05_56: std::sync::OnceLock<Ice05_56_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Ice05_56_get() -> &'static TerrainTypeClass {
    &Ice05_56.get_or_init(|| unsafe { __static_init_Ice05_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Ice05_56_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Ice05_56.get_or_init(|| unsafe { __static_init_Ice05_56() });
    &mut (*(cell as *const Ice05_56_SyncCell<TerrainTypeClass> as *mut Ice05_56_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree1Class_57_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree1Class_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree1Class_57_SyncCell<T> {}
unsafe impl<T> Send for Tree1Class_57_SyncCell<T> {}

unsafe fn __static_init_Tree1Class_57() -> Tree1Class_57_SyncCell<TerrainTypeClass> {
    Tree1Class_57_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE1,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(11, 41) }),
                false,
                false,
                c"T01".as_ptr(),
                24,
                (*_List0010_25_get_mut()).as_ptr(),
                (*_List1001_31_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree1Class_57: std::sync::OnceLock<Tree1Class_57_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree1Class_57_get() -> &'static TerrainTypeClass {
    &Tree1Class_57.get_or_init(|| unsafe { __static_init_Tree1Class_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree1Class_57_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree1Class_57.get_or_init(|| unsafe { __static_init_Tree1Class_57() });
    &mut (*(cell as *const Tree1Class_57_SyncCell<TerrainTypeClass> as *mut Tree1Class_57_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree2Class_58_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree2Class_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree2Class_58_SyncCell<T> {}
unsafe impl<T> Send for Tree2Class_58_SyncCell<T> {}

unsafe fn __static_init_Tree2Class_58() -> Tree2Class_58_SyncCell<TerrainTypeClass> {
    Tree2Class_58_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE2,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(11, 44) }),
                false,
                false,
                c"T02".as_ptr(),
                24,
                (*_List0010_25_get_mut()).as_ptr(),
                (*_List1001_31_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree2Class_58: std::sync::OnceLock<Tree2Class_58_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree2Class_58_get() -> &'static TerrainTypeClass {
    &Tree2Class_58.get_or_init(|| unsafe { __static_init_Tree2Class_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree2Class_58_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree2Class_58.get_or_init(|| unsafe { __static_init_Tree2Class_58() });
    &mut (*(cell as *const Tree2Class_58_SyncCell<TerrainTypeClass> as *mut Tree2Class_58_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree3Class_59_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree3Class_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree3Class_59_SyncCell<T> {}
unsafe impl<T> Send for Tree3Class_59_SyncCell<T> {}

unsafe fn __static_init_Tree3Class_59() -> Tree3Class_59_SyncCell<TerrainTypeClass> {
    Tree3Class_59_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE3,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(12, 45) }),
                false,
                false,
                c"T03".as_ptr(),
                24,
                (*_List0010_25_get_mut()).as_ptr(),
                (*_List1001_31_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree3Class_59: std::sync::OnceLock<Tree3Class_59_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree3Class_59_get() -> &'static TerrainTypeClass {
    &Tree3Class_59.get_or_init(|| unsafe { __static_init_Tree3Class_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree3Class_59_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree3Class_59.get_or_init(|| unsafe { __static_init_Tree3Class_59() });
    &mut (*(cell as *const Tree3Class_59_SyncCell<TerrainTypeClass> as *mut Tree3Class_59_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree5Class_60_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree5Class_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree5Class_60_SyncCell<T> {}
unsafe impl<T> Send for Tree5Class_60_SyncCell<T> {}

unsafe fn __static_init_Tree5Class_60() -> Tree5Class_60_SyncCell<TerrainTypeClass> {
    Tree5Class_60_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE5,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(15, 41) }),
                false,
                false,
                c"T05".as_ptr(),
                24,
                (*_List0010_25_get_mut()).as_ptr(),
                (*_List1001_31_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree5Class_60: std::sync::OnceLock<Tree5Class_60_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree5Class_60_get() -> &'static TerrainTypeClass {
    &Tree5Class_60.get_or_init(|| unsafe { __static_init_Tree5Class_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree5Class_60_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree5Class_60.get_or_init(|| unsafe { __static_init_Tree5Class_60() });
    &mut (*(cell as *const Tree5Class_60_SyncCell<TerrainTypeClass> as *mut Tree5Class_60_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree6Class_61_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree6Class_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree6Class_61_SyncCell<T> {}
unsafe impl<T> Send for Tree6Class_61_SyncCell<T> {}

unsafe fn __static_init_Tree6Class_61() -> Tree6Class_61_SyncCell<TerrainTypeClass> {
    Tree6Class_61_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE6,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(16, 37) }),
                false,
                false,
                c"T06".as_ptr(),
                24,
                (*_List0010_25_get_mut()).as_ptr(),
                (*_List1001_31_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree6Class_61: std::sync::OnceLock<Tree6Class_61_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree6Class_61_get() -> &'static TerrainTypeClass {
    &Tree6Class_61.get_or_init(|| unsafe { __static_init_Tree6Class_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree6Class_61_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree6Class_61.get_or_init(|| unsafe { __static_init_Tree6Class_61() });
    &mut (*(cell as *const Tree6Class_61_SyncCell<TerrainTypeClass> as *mut Tree6Class_61_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree7Class_62_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree7Class_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree7Class_62_SyncCell<T> {}
unsafe impl<T> Send for Tree7Class_62_SyncCell<T> {}

unsafe fn __static_init_Tree7Class_62() -> Tree7Class_62_SyncCell<TerrainTypeClass> {
    Tree7Class_62_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE7,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(15, 41) }),
                false,
                false,
                c"T07".as_ptr(),
                24,
                (*_List0010_25_get_mut()).as_ptr(),
                (*_List1001_31_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree7Class_62: std::sync::OnceLock<Tree7Class_62_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree7Class_62_get() -> &'static TerrainTypeClass {
    &Tree7Class_62.get_or_init(|| unsafe { __static_init_Tree7Class_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree7Class_62_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree7Class_62.get_or_init(|| unsafe { __static_init_Tree7Class_62() });
    &mut (*(cell as *const Tree7Class_62_SyncCell<TerrainTypeClass> as *mut Tree7Class_62_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree8Class_63_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree8Class_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree8Class_63_SyncCell<T> {}
unsafe impl<T> Send for Tree8Class_63_SyncCell<T> {}

unsafe fn __static_init_Tree8Class_63() -> Tree8Class_63_SyncCell<TerrainTypeClass> {
    Tree8Class_63_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE8,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(14, 22) }),
                false,
                false,
                c"T08".as_ptr(),
                24,
                (*_List10_34_get_mut()).as_ptr(),
                (*_List01_29_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree8Class_63: std::sync::OnceLock<Tree8Class_63_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree8Class_63_get() -> &'static TerrainTypeClass {
    &Tree8Class_63.get_or_init(|| unsafe { __static_init_Tree8Class_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree8Class_63_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree8Class_63.get_or_init(|| unsafe { __static_init_Tree8Class_63() });
    &mut (*(cell as *const Tree8Class_63_SyncCell<TerrainTypeClass> as *mut Tree8Class_63_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree10Class_64_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree10Class_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree10Class_64_SyncCell<T> {}
unsafe impl<T> Send for Tree10Class_64_SyncCell<T> {}

unsafe fn __static_init_Tree10Class_64() -> Tree10Class_64_SyncCell<TerrainTypeClass> {
    Tree10Class_64_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE10,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(25, 43) }),
                false,
                false,
                c"T10".as_ptr(),
                24,
                (*_List0011_26_get_mut()).as_ptr(),
                (*_List1100_37_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree10Class_64: std::sync::OnceLock<Tree10Class_64_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree10Class_64_get() -> &'static TerrainTypeClass {
    &Tree10Class_64.get_or_init(|| unsafe { __static_init_Tree10Class_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree10Class_64_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree10Class_64.get_or_init(|| unsafe { __static_init_Tree10Class_64() });
    &mut (*(cell as *const Tree10Class_64_SyncCell<TerrainTypeClass> as *mut Tree10Class_64_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree11Class_65_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree11Class_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree11Class_65_SyncCell<T> {}
unsafe impl<T> Send for Tree11Class_65_SyncCell<T> {}

unsafe fn __static_init_Tree11Class_65() -> Tree11Class_65_SyncCell<TerrainTypeClass> {
    Tree11Class_65_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE11,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(23, 44) }),
                false,
                false,
                c"T11".as_ptr(),
                24,
                (*_List0011_26_get_mut()).as_ptr(),
                (*_List1100_37_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree11Class_65: std::sync::OnceLock<Tree11Class_65_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree11Class_65_get() -> &'static TerrainTypeClass {
    &Tree11Class_65.get_or_init(|| unsafe { __static_init_Tree11Class_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree11Class_65_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree11Class_65.get_or_init(|| unsafe { __static_init_Tree11Class_65() });
    &mut (*(cell as *const Tree11Class_65_SyncCell<TerrainTypeClass> as *mut Tree11Class_65_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree12Class_66_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree12Class_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree12Class_66_SyncCell<T> {}
unsafe impl<T> Send for Tree12Class_66_SyncCell<T> {}

unsafe fn __static_init_Tree12Class_66() -> Tree12Class_66_SyncCell<TerrainTypeClass> {
    Tree12Class_66_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE12,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(14, 36) }),
                false,
                false,
                c"T12".as_ptr(),
                24,
                (*_List0010_25_get_mut()).as_ptr(),
                (*_List1001_31_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree12Class_66: std::sync::OnceLock<Tree12Class_66_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree12Class_66_get() -> &'static TerrainTypeClass {
    &Tree12Class_66.get_or_init(|| unsafe { __static_init_Tree12Class_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree12Class_66_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree12Class_66.get_or_init(|| unsafe { __static_init_Tree12Class_66() });
    &mut (*(cell as *const Tree12Class_66_SyncCell<TerrainTypeClass> as *mut Tree12Class_66_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree13Class_67_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree13Class_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree13Class_67_SyncCell<T> {}
unsafe impl<T> Send for Tree13Class_67_SyncCell<T> {}

unsafe fn __static_init_Tree13Class_67() -> Tree13Class_67_SyncCell<TerrainTypeClass> {
    Tree13Class_67_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE13,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(19, 40) }),
                false,
                false,
                c"T13".as_ptr(),
                24,
                (*_List0010_25_get_mut()).as_ptr(),
                (*_List1101_39_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree13Class_67: std::sync::OnceLock<Tree13Class_67_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree13Class_67_get() -> &'static TerrainTypeClass {
    &Tree13Class_67.get_or_init(|| unsafe { __static_init_Tree13Class_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree13Class_67_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree13Class_67.get_or_init(|| unsafe { __static_init_Tree13Class_67() });
    &mut (*(cell as *const Tree13Class_67_SyncCell<TerrainTypeClass> as *mut Tree13Class_67_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree14Class_68_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree14Class_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree14Class_68_SyncCell<T> {}
unsafe impl<T> Send for Tree14Class_68_SyncCell<T> {}

unsafe fn __static_init_Tree14Class_68() -> Tree14Class_68_SyncCell<TerrainTypeClass> {
    Tree14Class_68_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE14,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(19, 40) }),
                false,
                false,
                c"T14".as_ptr(),
                24,
                (*_List0011_26_get_mut()).as_ptr(),
                (*_List1100_37_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree14Class_68: std::sync::OnceLock<Tree14Class_68_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree14Class_68_get() -> &'static TerrainTypeClass {
    &Tree14Class_68.get_or_init(|| unsafe { __static_init_Tree14Class_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree14Class_68_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree14Class_68.get_or_init(|| unsafe { __static_init_Tree14Class_68() });
    &mut (*(cell as *const Tree14Class_68_SyncCell<TerrainTypeClass> as *mut Tree14Class_68_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree15Class_69_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree15Class_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree15Class_69_SyncCell<T> {}
unsafe impl<T> Send for Tree15Class_69_SyncCell<T> {}

unsafe fn __static_init_Tree15Class_69() -> Tree15Class_69_SyncCell<TerrainTypeClass> {
    Tree15Class_69_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE15,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(19, 40) }),
                false,
                false,
                c"T15".as_ptr(),
                24,
                (*_List0011_26_get_mut()).as_ptr(),
                (*_List1100_37_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree15Class_69: std::sync::OnceLock<Tree15Class_69_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree15Class_69_get() -> &'static TerrainTypeClass {
    &Tree15Class_69.get_or_init(|| unsafe { __static_init_Tree15Class_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree15Class_69_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree15Class_69.get_or_init(|| unsafe { __static_init_Tree15Class_69() });
    &mut (*(cell as *const Tree15Class_69_SyncCell<TerrainTypeClass> as *mut Tree15Class_69_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree16Class_70_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree16Class_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree16Class_70_SyncCell<T> {}
unsafe impl<T> Send for Tree16Class_70_SyncCell<T> {}

unsafe fn __static_init_Tree16Class_70() -> Tree16Class_70_SyncCell<TerrainTypeClass> {
    Tree16Class_70_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE16,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(13, 36) }),
                false,
                false,
                c"T16".as_ptr(),
                24,
                (*_List0010_25_get_mut()).as_ptr(),
                (*_List1001_31_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree16Class_70: std::sync::OnceLock<Tree16Class_70_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree16Class_70_get() -> &'static TerrainTypeClass {
    &Tree16Class_70.get_or_init(|| unsafe { __static_init_Tree16Class_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree16Class_70_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree16Class_70.get_or_init(|| unsafe { __static_init_Tree16Class_70() });
    &mut (*(cell as *const Tree16Class_70_SyncCell<TerrainTypeClass> as *mut Tree16Class_70_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tree17Class_71_SyncCell<T>(T);
impl<T> std::ops::Deref for Tree17Class_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tree17Class_71_SyncCell<T> {}
unsafe impl<T> Send for Tree17Class_71_SyncCell<T> {}

unsafe fn __static_init_Tree17Class_71() -> Tree17Class_71_SyncCell<TerrainTypeClass> {
    Tree17Class_71_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE17,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(18, 44) }),
                false,
                false,
                c"T17".as_ptr(),
                24,
                (*_List0010_25_get_mut()).as_ptr(),
                (*_List1001_31_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Tree17Class_71: std::sync::OnceLock<Tree17Class_71_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tree17Class_71_get() -> &'static TerrainTypeClass {
    &Tree17Class_71.get_or_init(|| unsafe { __static_init_Tree17Class_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tree17Class_71_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Tree17Class_71.get_or_init(|| unsafe { __static_init_Tree17Class_71() });
    &mut (*(cell as *const Tree17Class_71_SyncCell<TerrainTypeClass> as *mut Tree17Class_71_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Clump1Class_72_SyncCell<T>(T);
impl<T> std::ops::Deref for Clump1Class_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Clump1Class_72_SyncCell<T> {}
unsafe impl<T> Send for Clump1Class_72_SyncCell<T> {}

unsafe fn __static_init_Clump1Class_72() -> Clump1Class_72_SyncCell<TerrainTypeClass> {
    Clump1Class_72_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP1,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(28, 41) }),
                true,
                false,
                c"TC01".as_ptr(),
                24,
                (*_List000110_23_get_mut()).as_ptr(),
                (*_List110001_36_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Clump1Class_72: std::sync::OnceLock<Clump1Class_72_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Clump1Class_72_get() -> &'static TerrainTypeClass {
    &Clump1Class_72.get_or_init(|| unsafe { __static_init_Clump1Class_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Clump1Class_72_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Clump1Class_72.get_or_init(|| unsafe { __static_init_Clump1Class_72() });
    &mut (*(cell as *const Clump1Class_72_SyncCell<TerrainTypeClass> as *mut Clump1Class_72_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Clump2Class_73_SyncCell<T>(T);
impl<T> std::ops::Deref for Clump2Class_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Clump2Class_73_SyncCell<T> {}
unsafe impl<T> Send for Clump2Class_73_SyncCell<T> {}

unsafe fn __static_init_Clump2Class_73() -> Clump2Class_73_SyncCell<TerrainTypeClass> {
    Clump2Class_73_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP2,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(38, 41) }),
                true,
                false,
                c"TC02".as_ptr(),
                24,
                (*_List010110_28_get_mut()).as_ptr(),
                (*_List101001_33_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Clump2Class_73: std::sync::OnceLock<Clump2Class_73_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Clump2Class_73_get() -> &'static TerrainTypeClass {
    &Clump2Class_73.get_or_init(|| unsafe { __static_init_Clump2Class_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Clump2Class_73_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Clump2Class_73.get_or_init(|| unsafe { __static_init_Clump2Class_73() });
    &mut (*(cell as *const Clump2Class_73_SyncCell<TerrainTypeClass> as *mut Clump2Class_73_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Clump3Class_74_SyncCell<T>(T);
impl<T> std::ops::Deref for Clump3Class_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Clump3Class_74_SyncCell<T> {}
unsafe impl<T> Send for Clump3Class_74_SyncCell<T> {}

unsafe fn __static_init_Clump3Class_74() -> Clump3Class_74_SyncCell<TerrainTypeClass> {
    Clump3Class_74_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP3,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(33, 35) }),
                true,
                false,
                c"TC03".as_ptr(),
                24,
                (*_List110110_38_get_mut()).as_ptr(),
                (*_List001_27_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Clump3Class_74: std::sync::OnceLock<Clump3Class_74_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Clump3Class_74_get() -> &'static TerrainTypeClass {
    &Clump3Class_74.get_or_init(|| unsafe { __static_init_Clump3Class_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Clump3Class_74_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Clump3Class_74.get_or_init(|| unsafe { __static_init_Clump3Class_74() });
    &mut (*(cell as *const Clump3Class_74_SyncCell<TerrainTypeClass> as *mut Clump3Class_74_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Clump4Class_75_SyncCell<T>(T);
impl<T> std::ops::Deref for Clump4Class_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Clump4Class_75_SyncCell<T> {}
unsafe impl<T> Send for Clump4Class_75_SyncCell<T> {}

unsafe fn __static_init_Clump4Class_75() -> Clump4Class_75_SyncCell<TerrainTypeClass> {
    Clump4Class_75_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP4,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(44, 49) }),
                true,
                false,
                c"TC04".as_ptr(),
                24,
                (*_List000011101000_22_get_mut()).as_ptr(),
                (*_List111000010110_41_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Clump4Class_75: std::sync::OnceLock<Clump4Class_75_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Clump4Class_75_get() -> &'static TerrainTypeClass {
    &Clump4Class_75.get_or_init(|| unsafe { __static_init_Clump4Class_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Clump4Class_75_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Clump4Class_75.get_or_init(|| unsafe { __static_init_Clump4Class_75() });
    &mut (*(cell as *const Clump4Class_75_SyncCell<TerrainTypeClass> as *mut Clump4Class_75_SyncCell<TerrainTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Clump5Class_76_SyncCell<T>(T);
impl<T> std::ops::Deref for Clump5Class_76_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Clump5Class_76_SyncCell<T> {}
unsafe impl<T> Send for Clump5Class_76_SyncCell<T> {}

unsafe fn __static_init_Clump5Class_76() -> Clump5Class_76_SyncCell<TerrainTypeClass> {
    Clump5Class_76_SyncCell(unsafe { 
        {
            let mut __v: TerrainTypeClass = std::mem::zeroed();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP5,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(49, 58) }),
                true,
                false,
                c"TC05".as_ptr(),
                24,
                (*_List001011100110_24_get_mut()).as_ptr(),
                (*_List110000011001_35_get_mut()).as_ptr(),
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Clump5Class_76: std::sync::OnceLock<Clump5Class_76_SyncCell<TerrainTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Clump5Class_76_get() -> &'static TerrainTypeClass {
    &Clump5Class_76.get_or_init(|| unsafe { __static_init_Clump5Class_76() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Clump5Class_76_get_mut() -> &'static mut TerrainTypeClass {
    let cell = Clump5Class_76.get_or_init(|| unsafe { __static_init_Clump5Class_76() });
    &mut (*(cell as *const Clump5Class_76_SyncCell<TerrainTypeClass> as *mut Clump5Class_76_SyncCell<TerrainTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _simple_79_SyncCell<T>(T);
impl<T> std::ops::Deref for _simple_79_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _simple_79_SyncCell<T> {}
unsafe impl<T> Send for _simple_79_SyncCell<T> {}

unsafe fn __static_init__simple_79() -> _simple_79_SyncCell<[i16; 1]> {
    _simple_79_SyncCell(unsafe {  [32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _simple_79: std::sync::OnceLock<_simple_79_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _simple_79_get() -> &'static [i16; 1] {
    &_simple_79.get_or_init(|| unsafe { __static_init__simple_79() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _simple_79_get_mut() -> &'static mut [i16; 1] {
    let cell = _simple_79.get_or_init(|| unsafe { __static_init__simple_79() });
    &mut (*(cell as *const _simple_79_SyncCell<[i16; 1]> as *mut _simple_79_SyncCell<[i16; 1]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _simple_80_SyncCell<T>(T);
impl<T> std::ops::Deref for _simple_80_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _simple_80_SyncCell<T> {}
unsafe impl<T> Send for _simple_80_SyncCell<T> {}

unsafe fn __static_init__simple_80() -> _simple_80_SyncCell<[i16; 1]> {
    _simple_80_SyncCell(unsafe {  [32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _simple_80: std::sync::OnceLock<_simple_80_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _simple_80_get() -> &'static [i16; 1] {
    &_simple_80.get_or_init(|| unsafe { __static_init__simple_80() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _simple_80_get_mut() -> &'static mut [i16; 1] {
    let cell = _simple_80.get_or_init(|| unsafe { __static_init__simple_80() });
    &mut (*(cell as *const _simple_80_SyncCell<[i16; 1]> as *mut _simple_80_SyncCell<[i16; 1]>)).0
}

impl TerrainClass {
    pub unsafe fn construct(this: *mut Self, mut type_: TerrainType, mut cell: i16) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Cell).write(cell);
        let mut index: i32 = (*TdataCreateCalls_18_get_mut());
        if ((index) < (32)) {
            (*TdataCreateType_19_get_mut())
                [(index) as usize] = (type_ as i32);
            (*TdataCreateCell_20_get_mut())
                [(index) as usize] = (cell as i32);
        }
        (*TdataCreateCalls_18_get_mut()).postfix_inc();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TerrainTypes_12_SyncCell<T>(T);
impl<T> std::ops::Deref for TerrainTypes_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TerrainTypes_12_SyncCell<T> {}
unsafe impl<T> Send for TerrainTypes_12_SyncCell<T> {}

unsafe fn __static_init_TerrainTypes_12() -> TerrainTypes_12_SyncCell<TFixedIHeapClass> {
    TerrainTypes_12_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static TerrainTypes_12: std::sync::OnceLock<TerrainTypes_12_SyncCell<TFixedIHeapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TerrainTypes_12_get() -> &'static TFixedIHeapClass {
    &TerrainTypes_12.get_or_init(|| unsafe { __static_init_TerrainTypes_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TerrainTypes_12_get_mut() -> &'static mut TFixedIHeapClass {
    let cell = TerrainTypes_12.get_or_init(|| unsafe { __static_init_TerrainTypes_12() });
    &mut (*(cell as *const TerrainTypes_12_SyncCell<TFixedIHeapClass> as *mut TerrainTypes_12_SyncCell<TFixedIHeapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theaters_2_SyncCell<T>(T);
impl<T> std::ops::Deref for Theaters_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theaters_2_SyncCell<T> {}
unsafe impl<T> Send for Theaters_2_SyncCell<T> {}

unsafe fn __static_init_Theaters_2() -> Theaters_2_SyncCell<[TheaterDataType; 3]> {
    Theaters_2_SyncCell(unsafe { 
        [
            TheaterDataType {
                Name: std::mem::transmute(*b"TEMPERATE\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"TEMPERAT\0\0"),
                Suffix: std::mem::transmute(*b"TEM\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"SNOW\0\0\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"SNOW\0\0\0\0\0\0"),
                Suffix: std::mem::transmute(*b"SNO\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"INTERIOR\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"INTERIOR\0\0"),
                Suffix: std::mem::transmute(*b"INT\0"),
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Theaters_2: std::sync::OnceLock<Theaters_2_SyncCell<[TheaterDataType; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_2_get() -> &'static [TheaterDataType; 3] {
    &Theaters_2.get_or_init(|| unsafe { __static_init_Theaters_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_2_get_mut() -> &'static mut [TheaterDataType; 3] {
    let cell = Theaters_2.get_or_init(|| unsafe { __static_init_Theaters_2() });
    &mut (*(cell as *const Theaters_2_SyncCell<[TheaterDataType; 3]> as *mut Theaters_2_SyncCell<[TheaterDataType; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_3_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_3_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_3_SyncCell<T> {}

unsafe fn __static_init_LastTheater_3() -> LastTheater_3_SyncCell<TheaterType> {
    LastTheater_3_SyncCell(unsafe {  TheaterType_THEATER_NONE 
    })
}

/// The static, initialised exactly once.
pub static LastTheater_3: std::sync::OnceLock<LastTheater_3_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_3_get() -> &'static TheaterType {
    &LastTheater_3.get_or_init(|| unsafe { __static_init_LastTheater_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_3_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_3.get_or_init(|| unsafe { __static_init_LastTheater_3() });
    &mut (*(cell as *const LastTheater_3_SyncCell<TheaterType> as *mut LastTheater_3_SyncCell<TheaterType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsTheaterShape_4_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTheaterShape_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTheaterShape_4_SyncCell<T> {}
unsafe impl<T> Send for IsTheaterShape_4_SyncCell<T> {}

unsafe fn __static_init_IsTheaterShape_4() -> IsTheaterShape_4_SyncCell<bool> {
    IsTheaterShape_4_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsTheaterShape_4: std::sync::OnceLock<IsTheaterShape_4_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_4_get() -> &'static bool {
    &IsTheaterShape_4.get_or_init(|| unsafe { __static_init_IsTheaterShape_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_4_get_mut() -> &'static mut bool {
    let cell = IsTheaterShape_4.get_or_init(|| unsafe { __static_init_IsTheaterShape_4() });
    &mut (*(cell as *const IsTheaterShape_4_SyncCell<bool> as *mut IsTheaterShape_4_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataRadarCalls_13_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataRadarCalls_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataRadarCalls_13_SyncCell<T> {}
unsafe impl<T> Send for TdataRadarCalls_13_SyncCell<T> {}

unsafe fn __static_init_TdataRadarCalls_13() -> TdataRadarCalls_13_SyncCell<i32> {
    TdataRadarCalls_13_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static TdataRadarCalls_13: std::sync::OnceLock<TdataRadarCalls_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarCalls_13_get() -> &'static i32 {
    &TdataRadarCalls_13.get_or_init(|| unsafe { __static_init_TdataRadarCalls_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarCalls_13_get_mut() -> &'static mut i32 {
    let cell = TdataRadarCalls_13.get_or_init(|| unsafe { __static_init_TdataRadarCalls_13() });
    &mut (*(cell as *const TdataRadarCalls_13_SyncCell<i32> as *mut TdataRadarCalls_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataRadarShape_14_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataRadarShape_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataRadarShape_14_SyncCell<T> {}
unsafe impl<T> Send for TdataRadarShape_14_SyncCell<T> {}

unsafe fn __static_init_TdataRadarShape_14() -> TdataRadarShape_14_SyncCell<[i32; 32]> {
    TdataRadarShape_14_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static TdataRadarShape_14: std::sync::OnceLock<TdataRadarShape_14_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarShape_14_get() -> &'static [i32; 32] {
    &TdataRadarShape_14.get_or_init(|| unsafe { __static_init_TdataRadarShape_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarShape_14_get_mut() -> &'static mut [i32; 32] {
    let cell = TdataRadarShape_14.get_or_init(|| unsafe { __static_init_TdataRadarShape_14() });
    &mut (*(cell as *const TdataRadarShape_14_SyncCell<[i32; 32]> as *mut TdataRadarShape_14_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataRadarNum_15_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataRadarNum_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataRadarNum_15_SyncCell<T> {}
unsafe impl<T> Send for TdataRadarNum_15_SyncCell<T> {}

unsafe fn __static_init_TdataRadarNum_15() -> TdataRadarNum_15_SyncCell<[i32; 32]> {
    TdataRadarNum_15_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static TdataRadarNum_15: std::sync::OnceLock<TdataRadarNum_15_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarNum_15_get() -> &'static [i32; 32] {
    &TdataRadarNum_15.get_or_init(|| unsafe { __static_init_TdataRadarNum_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarNum_15_get_mut() -> &'static mut [i32; 32] {
    let cell = TdataRadarNum_15.get_or_init(|| unsafe { __static_init_TdataRadarNum_15() });
    &mut (*(cell as *const TdataRadarNum_15_SyncCell<[i32; 32]> as *mut TdataRadarNum_15_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataRadarFrames_16_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataRadarFrames_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataRadarFrames_16_SyncCell<T> {}
unsafe impl<T> Send for TdataRadarFrames_16_SyncCell<T> {}

unsafe fn __static_init_TdataRadarFrames_16() -> TdataRadarFrames_16_SyncCell<[i32; 32]> {
    TdataRadarFrames_16_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static TdataRadarFrames_16: std::sync::OnceLock<TdataRadarFrames_16_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarFrames_16_get() -> &'static [i32; 32] {
    &TdataRadarFrames_16.get_or_init(|| unsafe { __static_init_TdataRadarFrames_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarFrames_16_get_mut() -> &'static mut [i32; 32] {
    let cell = TdataRadarFrames_16.get_or_init(|| unsafe { __static_init_TdataRadarFrames_16() });
    &mut (*(cell as *const TdataRadarFrames_16_SyncCell<[i32; 32]> as *mut TdataRadarFrames_16_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataRadarZoom_17_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataRadarZoom_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataRadarZoom_17_SyncCell<T> {}
unsafe impl<T> Send for TdataRadarZoom_17_SyncCell<T> {}

unsafe fn __static_init_TdataRadarZoom_17() -> TdataRadarZoom_17_SyncCell<[i32; 32]> {
    TdataRadarZoom_17_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static TdataRadarZoom_17: std::sync::OnceLock<TdataRadarZoom_17_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarZoom_17_get() -> &'static [i32; 32] {
    &TdataRadarZoom_17.get_or_init(|| unsafe { __static_init_TdataRadarZoom_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataRadarZoom_17_get_mut() -> &'static mut [i32; 32] {
    let cell = TdataRadarZoom_17.get_or_init(|| unsafe { __static_init_TdataRadarZoom_17() });
    &mut (*(cell as *const TdataRadarZoom_17_SyncCell<[i32; 32]> as *mut TdataRadarZoom_17_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataCreateCalls_18_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataCreateCalls_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataCreateCalls_18_SyncCell<T> {}
unsafe impl<T> Send for TdataCreateCalls_18_SyncCell<T> {}

unsafe fn __static_init_TdataCreateCalls_18() -> TdataCreateCalls_18_SyncCell<i32> {
    TdataCreateCalls_18_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static TdataCreateCalls_18: std::sync::OnceLock<TdataCreateCalls_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataCreateCalls_18_get() -> &'static i32 {
    &TdataCreateCalls_18.get_or_init(|| unsafe { __static_init_TdataCreateCalls_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataCreateCalls_18_get_mut() -> &'static mut i32 {
    let cell = TdataCreateCalls_18.get_or_init(|| unsafe { __static_init_TdataCreateCalls_18() });
    &mut (*(cell as *const TdataCreateCalls_18_SyncCell<i32> as *mut TdataCreateCalls_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataCreateType_19_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataCreateType_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataCreateType_19_SyncCell<T> {}
unsafe impl<T> Send for TdataCreateType_19_SyncCell<T> {}

unsafe fn __static_init_TdataCreateType_19() -> TdataCreateType_19_SyncCell<[i32; 32]> {
    TdataCreateType_19_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static TdataCreateType_19: std::sync::OnceLock<TdataCreateType_19_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataCreateType_19_get() -> &'static [i32; 32] {
    &TdataCreateType_19.get_or_init(|| unsafe { __static_init_TdataCreateType_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataCreateType_19_get_mut() -> &'static mut [i32; 32] {
    let cell = TdataCreateType_19.get_or_init(|| unsafe { __static_init_TdataCreateType_19() });
    &mut (*(cell as *const TdataCreateType_19_SyncCell<[i32; 32]> as *mut TdataCreateType_19_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TdataCreateCell_20_SyncCell<T>(T);
impl<T> std::ops::Deref for TdataCreateCell_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TdataCreateCell_20_SyncCell<T> {}
unsafe impl<T> Send for TdataCreateCell_20_SyncCell<T> {}

unsafe fn __static_init_TdataCreateCell_20() -> TdataCreateCell_20_SyncCell<[i32; 32]> {
    TdataCreateCell_20_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static TdataCreateCell_20: std::sync::OnceLock<TdataCreateCell_20_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TdataCreateCell_20_get() -> &'static [i32; 32] {
    &TdataCreateCell_20.get_or_init(|| unsafe { __static_init_TdataCreateCell_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TdataCreateCell_20_get_mut() -> &'static mut [i32; 32] {
    let cell = TdataCreateCell_20.get_or_init(|| unsafe { __static_init_TdataCreateCell_20() });
    &mut (*(cell as *const TdataCreateCell_20_SyncCell<[i32; 32]> as *mut TdataCreateCell_20_SyncCell<[i32; 32]>)).0
}
pub unsafe fn Get_Radar_Icon_77(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut frames: i32,
    mut zoomfactor: i32,
) -> *const c_void {
    let mut index: i32 = (*TdataRadarCalls_13_get_mut());
    if ((index) < (32)) {
        (*TdataRadarShape_14_get_mut())[(index) as usize] =
            ((shapefile as usize) as i32);
        (*TdataRadarNum_15_get_mut())[(index) as usize] =
            shapenum;
        (*TdataRadarFrames_16_get_mut())[(index) as usize] =
            frames;
        (*TdataRadarZoom_17_get_mut())[(index) as usize] =
            zoomfactor;
    }
    (*TdataRadarCalls_13_get_mut()).postfix_inc();
    return std::ptr::null();
}
pub unsafe fn stricmp_78(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
#[derive(Clone, Copy, Default)]
pub struct Rect;
#[derive(Clone, Copy, Default)]
pub struct TerrainTypeClass_HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    *_List000011101000_22_get();
    *_List000110_23_get();
    *_List001011100110_24_get();
    *_List0010_25_get();
    *_List0011_26_get();
    *_List001_27_get();
    *_List010110_28_get();
    *_List01_29_get();
    *_List11_30_get();
    *_List1001_31_get();
    *_List1010_32_get();
    *_List101001_33_get();
    *_List10_34_get();
    *_List110000011001_35_get();
    *_List110001_36_get();
    *_List1100_37_get();
    *_List110110_38_get();
    *_List1101_39_get();
    *_List1111_40_get();
    *_List111000010110_41_get();
    *Mine_42_get();
    *Boxes01_43_get();
    *Boxes02_44_get();
    *Boxes03_45_get();
    *Boxes04_46_get();
    *Boxes05_47_get();
    *Boxes06_48_get();
    *Boxes07_49_get();
    *Boxes08_50_get();
    *Boxes09_51_get();
    *Ice01_52_get();
    *Ice02_53_get();
    *Ice03_54_get();
    *Ice04_55_get();
    *Ice05_56_get();
    *Tree1Class_57_get();
    *Tree2Class_58_get();
    *Tree3Class_59_get();
    *Tree5Class_60_get();
    *Tree6Class_61_get();
    *Tree7Class_62_get();
    *Tree8Class_63_get();
    *Tree10Class_64_get();
    *Tree11Class_65_get();
    *Tree12Class_66_get();
    *Tree13Class_67_get();
    *Tree14Class_68_get();
    *Tree15Class_69_get();
    *Tree16Class_70_get();
    *Tree17Class_71_get();
    *Clump1Class_72_get();
    *Clump2Class_73_get();
    *Clump3Class_74_get();
    *Clump4Class_75_get();
    *Clump5Class_76_get();
    *TerrainTypes_12_get();
    *Theaters_2_get();
    *LastTheater_3_get();
    *IsTheaterShape_4_get();
    *TdataRadarCalls_13_get();
    *TdataRadarShape_14_get();
    *TdataRadarNum_15_get();
    *TdataRadarFrames_16_get();
    *TdataRadarZoom_17_get();
    *TdataCreateCalls_18_get();
    *TdataCreateType_19_get();
    *TdataCreateCell_20_get();
}
