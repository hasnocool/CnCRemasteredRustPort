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
pub type SmudgeType = c_char;
pub const SmudgeType_SMUDGE_NONE: SmudgeType = -1;
pub const SmudgeType_SMUDGE_CRATER1: SmudgeType = 0;
pub const SmudgeType_SMUDGE_CRATER2: SmudgeType = 1;
pub const SmudgeType_SMUDGE_CRATER3: SmudgeType = 2;
pub const SmudgeType_SMUDGE_CRATER4: SmudgeType = 3;
pub const SmudgeType_SMUDGE_CRATER5: SmudgeType = 4;
pub const SmudgeType_SMUDGE_CRATER6: SmudgeType = 5;
pub const SmudgeType_SMUDGE_SCORCH1: SmudgeType = 6;
pub const SmudgeType_SMUDGE_SCORCH2: SmudgeType = 7;
pub const SmudgeType_SMUDGE_SCORCH3: SmudgeType = 8;
pub const SmudgeType_SMUDGE_SCORCH4: SmudgeType = 9;
pub const SmudgeType_SMUDGE_SCORCH5: SmudgeType = 10;
pub const SmudgeType_SMUDGE_SCORCH6: SmudgeType = 11;
pub const SmudgeType_SMUDGE_BIB1: SmudgeType = 12;
pub const SmudgeType_SMUDGE_BIB2: SmudgeType = 13;
pub const SmudgeType_SMUDGE_BIB3: SmudgeType = 14;
pub const SmudgeType_SMUDGE_COUNT: SmudgeType = 15;
pub const SmudgeType_SMUDGE_FIRST: SmudgeType = 0;
pub unsafe fn operator_inc_0(n: *mut SmudgeType) -> SmudgeType {
    (*n) = ((((*n) as i32) + (1)) as SmudgeType);
    return (*n);
}
pub unsafe fn operator_post_inc_1(n: *mut SmudgeType, mut _a1: i32) -> SmudgeType {
    let mut old: SmudgeType = (*n);
    (*n) = ((((*n) as i32) + (1)) as SmudgeType);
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
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_PARTIAL: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 7;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 8;
pub type anon_4 = u32;
pub const anon_4_SHAPE_WIN_REL: anon_4 = 16;
pub unsafe fn Cell_Coord_6(mut cell: i16) -> u32 {
    let mut x: u32 = ((cell as u32) & (127_u32));
    let mut y: u32 = (((cell as u32) >> (7)) & (127_u32));
    return (((((y) << (8)) | (128_u32)) << (16)) | (((x) << (8)) | (128_u32)));
}
pub unsafe fn _makepath_7(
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
pub struct SmudgeClass {
    pub Type: SmudgeType,
    pub Pos: u32,
}
pub type anon_9 = u32;
pub const anon_9_SMUDGE_HEAP_CAPACITY: anon_9 = 32;
pub const anon_9_SMUDGE_HEAP_SLOT: anon_9 = 512;
#[repr(C)]
#[derive(Copy, Clone)]
pub union SmudgeHeapStorage {
    pub Bytes: [u8; 16384],
    pub Alignment: *mut c_void,
}
impl Default for SmudgeHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass {
    Storage: SmudgeHeapStorage,
    FreeFlag: [bool; 32],
    ActivePointers: [*mut SmudgeTypeClass; 32],
    ActiveCount: i32,
}
impl TFixedIHeapClass {
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut SmudgeTypeClass {
        return ((*this).ActivePointers[(index) as usize]);
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
pub unsafe fn Alloc(this: *mut Self) -> *mut SmudgeTypeClass {
        if (((*this).ActiveCount) < (anon_9_SMUDGE_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_9_SMUDGE_HEAP_CAPACITY as i32)) {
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
                let mut pointer: *mut SmudgeTypeClass =
                    (((*this).Storage.Bytes.as_mut_ptr().offset(
                        ((index) * (::std::mem::size_of::<SmudgeTypeClass>() as i32)) as isize,
                    )) as *mut SmudgeTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Free(this: *mut Self, mut pointer: *mut SmudgeTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 = ((((((pointer as *mut u8) as usize
                - (*this).Storage.Bytes.as_mut_ptr() as usize)
                / ::std::mem::size_of::<u8>()) as i64)
                / ((::std::mem::size_of::<SmudgeTypeClass>() as i32) as i64))
                as i32);
            if ((index) >= (0)) && ((index) < (anon_9_SMUDGE_HEAP_CAPACITY as i32)) {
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
pub struct SmudgeTypeClass {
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
    pub Type: SmudgeType,
    pub Width: i32,
    pub Height: i32,
    pub IsCrater: u32,
    pub IsBib: u32,
}
impl SmudgeTypeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut smudge: SmudgeType,
        mut ininame: *const c_char,
        mut fullname: i32,
        mut width: i32,
        mut height: i32,
        mut isbib: bool,
        mut iscrater: bool,
    ) {
        ObjectTypeClass::construct(
            this.cast(),
            RTTIType_RTTI_SMUDGETYPE,
            smudge as i32,
            false,
            true,
            false,
            false,
            true,
            true,
            false,
            fullname,
            ininame,
        );

        (&raw mut (*this).Type).write(smudge);
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
        (&raw mut (*this).IsCrater).write((iscrater as u32));
        (&raw mut (*this).IsBib).write((isbib as u32));
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*SmudgeTypes_10_get_mut()),
            )
        }) as *mut c_void);
    }
pub unsafe fn operator_delete(mut pointer: *mut c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*SmudgeTypes_10_get_mut()),
                (pointer as *mut SmudgeTypeClass),
            )
        });
    }
pub unsafe fn Init_Heap() {
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *Crater1_23_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *Crater2_24_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *Crater3_25_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *Crater4_26_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *Crater5_27_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *Crater6_28_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *Scorch1_29_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *Scorch2_30_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *Scorch3_31_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *Scorch4_32_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *Scorch5_33_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *Scorch6_34_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *Bibx1_35_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *Bibx2_36_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*SmudgeTypes_10_get_mut()))
                as *mut SmudgeTypeClass;
            if !__p.is_null() {
                *__p = *Bibx3_37_get_mut();
            }
        }
    }
pub unsafe fn From_Name(mut name: *const c_char) -> SmudgeType {
        if !((name).is_null()) {
            {
                let mut index: SmudgeType = SmudgeType_SMUDGE_FIRST;
                'loop_: while ((index as i32) < (SmudgeType_SMUDGE_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_38(
                                ((*(unsafe { SmudgeTypeClass::As_Reference(index) }))
                                    .IniName
                                    .as_mut_ptr())
                                .cast_const(),
                                name,
                            )
                        }) == (0))
                        {
                            return (index);
                        }
                    }
                    (unsafe {
                        let _n: *mut SmudgeType = &mut index;
                        operator_post_inc_1(_n, 0)
                    });
                }
            }
        }
        return (SmudgeType_SMUDGE_NONE);
    }
pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        let mut ptr: *mut i16 = (&mut (*_occupy_39_get_mut())
            [(0) as usize] as *mut i16);
        {
            let mut x: i32 = 0;
            'loop_: while ((x) < ((*this).Width)) {
                'for_body: {
                    {
                        let mut y: i32 = 0;
                        'loop__3: while ((y) < ((*this).Height)) {
                            'for_body_3: {
                                (*ptr.postfix_inc()) = (((x) + ((y) * (128))) as i16);
                            }
                            y.postfix_inc();
                        }
                    }
                }
                x.postfix_inc();
            }
        }
        (*ptr) = 32767_i16;
        return ((*_occupy_39_get_mut()).as_mut_ptr())
            .cast_const();
    }
pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*LastTheater_3_get_mut()) as i32))
        {
            {
                let mut index: SmudgeType = SmudgeType_SMUDGE_FIRST;
                'loop_: while ((index as i32) < (SmudgeType_SMUDGE_COUNT as i32)) {
                    'for_body: {
                        let smudge: *const SmudgeTypeClass =
                            (unsafe { SmudgeTypeClass::As_Reference(index) });
                        let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                        (unsafe {
                            _makepath_7(
                                fullname.as_mut_ptr(),
                                std::ptr::null(),
                                std::ptr::null(),
                                (*smudge).IniName.as_ptr(),
                                (*Theaters_2_get_mut())
                                    [(theater) as usize]
                                    .Suffix
                                    .as_ptr(),
                            )
                        });
                        (*(&raw const (*smudge).ImageData).cast_mut()) =
                            (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    }
                    (unsafe {
                        let _n: *mut SmudgeType = &mut index;
                        operator_post_inc_1(_n, 0)
                    });
                }
            }
        }
    }
pub unsafe fn Create_And_Place(this: *const Self, mut cell: i16, mut _a1: HousesType) -> bool {
        if !({
            let __p: *mut SmudgeClass = Box::leak(Box::new(std::mem::zeroed()));
            SmudgeClass::construct(
                __p,
                (*this).Type,
                (unsafe { Cell_Coord_6(cell) }),
                HousesType_HOUSE_NONE,
            );
            __p
        })
        .is_null()
        {
            return (true);
        }
        return (false);
    }
pub unsafe fn Create_One_Of(this: *const Self, mut _a0: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let __p: *mut SmudgeClass = Box::leak(Box::new(std::mem::zeroed()));
            SmudgeClass::construct(__p, (*this).Type, (-1_i32 as u32), HousesType_HOUSE_NONE);
            __p as *mut ObjectClass
        });
    }
pub unsafe fn Draw_It(this: *const Self, mut x: i32, mut y: i32, mut data: i32) {
        let mut ptr: *const c_void = (unsafe { ObjectTypeClass::Get_Image_Data(this.cast()) });
        if !((ptr).is_null()) {
            (*IsTheaterShape_5_get_mut()) = true;
            (unsafe {
                CC_Draw_Shape_40(
                    ptr,
                    data,
                    x,
                    y,
                    WindowNumberType_WINDOW_TACTICAL,
                    (anon_4_SHAPE_WIN_REL as i32),
                    std::ptr::null(),
                )
            });
            (*IsTheaterShape_5_get_mut()) = false;
        }
    }
pub unsafe fn One_Time() {}
pub unsafe fn As_Reference(mut type_: SmudgeType) -> *mut SmudgeTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*SmudgeTypes_10_get_mut()),
                (type_ as i32),
            )
        }));
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Crater1_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Crater1_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Crater1_23_SyncCell<T> {}
unsafe impl<T> Send for Crater1_23_SyncCell<T> {}

unsafe fn __static_init_Crater1_23() -> Crater1_23_SyncCell<SmudgeTypeClass> {
    Crater1_23_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER1,
                c"CR1".as_ptr(),
                49,
                1,
                1,
                false,
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Crater1_23: std::sync::OnceLock<Crater1_23_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Crater1_23_get() -> &'static SmudgeTypeClass {
    &Crater1_23.get_or_init(|| unsafe { __static_init_Crater1_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Crater1_23_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Crater1_23.get_or_init(|| unsafe { __static_init_Crater1_23() });
    &mut (*(cell as *const Crater1_23_SyncCell<SmudgeTypeClass> as *mut Crater1_23_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Crater2_24_SyncCell<T>(T);
impl<T> std::ops::Deref for Crater2_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Crater2_24_SyncCell<T> {}
unsafe impl<T> Send for Crater2_24_SyncCell<T> {}

unsafe fn __static_init_Crater2_24() -> Crater2_24_SyncCell<SmudgeTypeClass> {
    Crater2_24_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER2,
                c"CR2".as_ptr(),
                49,
                1,
                1,
                false,
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Crater2_24: std::sync::OnceLock<Crater2_24_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Crater2_24_get() -> &'static SmudgeTypeClass {
    &Crater2_24.get_or_init(|| unsafe { __static_init_Crater2_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Crater2_24_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Crater2_24.get_or_init(|| unsafe { __static_init_Crater2_24() });
    &mut (*(cell as *const Crater2_24_SyncCell<SmudgeTypeClass> as *mut Crater2_24_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Crater3_25_SyncCell<T>(T);
impl<T> std::ops::Deref for Crater3_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Crater3_25_SyncCell<T> {}
unsafe impl<T> Send for Crater3_25_SyncCell<T> {}

unsafe fn __static_init_Crater3_25() -> Crater3_25_SyncCell<SmudgeTypeClass> {
    Crater3_25_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER3,
                c"CR3".as_ptr(),
                49,
                1,
                1,
                false,
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Crater3_25: std::sync::OnceLock<Crater3_25_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Crater3_25_get() -> &'static SmudgeTypeClass {
    &Crater3_25.get_or_init(|| unsafe { __static_init_Crater3_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Crater3_25_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Crater3_25.get_or_init(|| unsafe { __static_init_Crater3_25() });
    &mut (*(cell as *const Crater3_25_SyncCell<SmudgeTypeClass> as *mut Crater3_25_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Crater4_26_SyncCell<T>(T);
impl<T> std::ops::Deref for Crater4_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Crater4_26_SyncCell<T> {}
unsafe impl<T> Send for Crater4_26_SyncCell<T> {}

unsafe fn __static_init_Crater4_26() -> Crater4_26_SyncCell<SmudgeTypeClass> {
    Crater4_26_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER4,
                c"CR4".as_ptr(),
                49,
                1,
                1,
                false,
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Crater4_26: std::sync::OnceLock<Crater4_26_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Crater4_26_get() -> &'static SmudgeTypeClass {
    &Crater4_26.get_or_init(|| unsafe { __static_init_Crater4_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Crater4_26_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Crater4_26.get_or_init(|| unsafe { __static_init_Crater4_26() });
    &mut (*(cell as *const Crater4_26_SyncCell<SmudgeTypeClass> as *mut Crater4_26_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Crater5_27_SyncCell<T>(T);
impl<T> std::ops::Deref for Crater5_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Crater5_27_SyncCell<T> {}
unsafe impl<T> Send for Crater5_27_SyncCell<T> {}

unsafe fn __static_init_Crater5_27() -> Crater5_27_SyncCell<SmudgeTypeClass> {
    Crater5_27_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER5,
                c"CR5".as_ptr(),
                49,
                1,
                1,
                false,
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Crater5_27: std::sync::OnceLock<Crater5_27_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Crater5_27_get() -> &'static SmudgeTypeClass {
    &Crater5_27.get_or_init(|| unsafe { __static_init_Crater5_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Crater5_27_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Crater5_27.get_or_init(|| unsafe { __static_init_Crater5_27() });
    &mut (*(cell as *const Crater5_27_SyncCell<SmudgeTypeClass> as *mut Crater5_27_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Crater6_28_SyncCell<T>(T);
impl<T> std::ops::Deref for Crater6_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Crater6_28_SyncCell<T> {}
unsafe impl<T> Send for Crater6_28_SyncCell<T> {}

unsafe fn __static_init_Crater6_28() -> Crater6_28_SyncCell<SmudgeTypeClass> {
    Crater6_28_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER6,
                c"CR6".as_ptr(),
                49,
                1,
                1,
                false,
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Crater6_28: std::sync::OnceLock<Crater6_28_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Crater6_28_get() -> &'static SmudgeTypeClass {
    &Crater6_28.get_or_init(|| unsafe { __static_init_Crater6_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Crater6_28_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Crater6_28.get_or_init(|| unsafe { __static_init_Crater6_28() });
    &mut (*(cell as *const Crater6_28_SyncCell<SmudgeTypeClass> as *mut Crater6_28_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scorch1_29_SyncCell<T>(T);
impl<T> std::ops::Deref for Scorch1_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scorch1_29_SyncCell<T> {}
unsafe impl<T> Send for Scorch1_29_SyncCell<T> {}

unsafe fn __static_init_Scorch1_29() -> Scorch1_29_SyncCell<SmudgeTypeClass> {
    Scorch1_29_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH1,
                c"SC1".as_ptr(),
                50,
                1,
                1,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Scorch1_29: std::sync::OnceLock<Scorch1_29_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scorch1_29_get() -> &'static SmudgeTypeClass {
    &Scorch1_29.get_or_init(|| unsafe { __static_init_Scorch1_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scorch1_29_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Scorch1_29.get_or_init(|| unsafe { __static_init_Scorch1_29() });
    &mut (*(cell as *const Scorch1_29_SyncCell<SmudgeTypeClass> as *mut Scorch1_29_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scorch2_30_SyncCell<T>(T);
impl<T> std::ops::Deref for Scorch2_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scorch2_30_SyncCell<T> {}
unsafe impl<T> Send for Scorch2_30_SyncCell<T> {}

unsafe fn __static_init_Scorch2_30() -> Scorch2_30_SyncCell<SmudgeTypeClass> {
    Scorch2_30_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH2,
                c"SC2".as_ptr(),
                50,
                1,
                1,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Scorch2_30: std::sync::OnceLock<Scorch2_30_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scorch2_30_get() -> &'static SmudgeTypeClass {
    &Scorch2_30.get_or_init(|| unsafe { __static_init_Scorch2_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scorch2_30_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Scorch2_30.get_or_init(|| unsafe { __static_init_Scorch2_30() });
    &mut (*(cell as *const Scorch2_30_SyncCell<SmudgeTypeClass> as *mut Scorch2_30_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scorch3_31_SyncCell<T>(T);
impl<T> std::ops::Deref for Scorch3_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scorch3_31_SyncCell<T> {}
unsafe impl<T> Send for Scorch3_31_SyncCell<T> {}

unsafe fn __static_init_Scorch3_31() -> Scorch3_31_SyncCell<SmudgeTypeClass> {
    Scorch3_31_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH3,
                c"SC3".as_ptr(),
                50,
                1,
                1,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Scorch3_31: std::sync::OnceLock<Scorch3_31_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scorch3_31_get() -> &'static SmudgeTypeClass {
    &Scorch3_31.get_or_init(|| unsafe { __static_init_Scorch3_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scorch3_31_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Scorch3_31.get_or_init(|| unsafe { __static_init_Scorch3_31() });
    &mut (*(cell as *const Scorch3_31_SyncCell<SmudgeTypeClass> as *mut Scorch3_31_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scorch4_32_SyncCell<T>(T);
impl<T> std::ops::Deref for Scorch4_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scorch4_32_SyncCell<T> {}
unsafe impl<T> Send for Scorch4_32_SyncCell<T> {}

unsafe fn __static_init_Scorch4_32() -> Scorch4_32_SyncCell<SmudgeTypeClass> {
    Scorch4_32_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH4,
                c"SC4".as_ptr(),
                50,
                1,
                1,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Scorch4_32: std::sync::OnceLock<Scorch4_32_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scorch4_32_get() -> &'static SmudgeTypeClass {
    &Scorch4_32.get_or_init(|| unsafe { __static_init_Scorch4_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scorch4_32_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Scorch4_32.get_or_init(|| unsafe { __static_init_Scorch4_32() });
    &mut (*(cell as *const Scorch4_32_SyncCell<SmudgeTypeClass> as *mut Scorch4_32_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scorch5_33_SyncCell<T>(T);
impl<T> std::ops::Deref for Scorch5_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scorch5_33_SyncCell<T> {}
unsafe impl<T> Send for Scorch5_33_SyncCell<T> {}

unsafe fn __static_init_Scorch5_33() -> Scorch5_33_SyncCell<SmudgeTypeClass> {
    Scorch5_33_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH5,
                c"SC5".as_ptr(),
                50,
                1,
                1,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Scorch5_33: std::sync::OnceLock<Scorch5_33_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scorch5_33_get() -> &'static SmudgeTypeClass {
    &Scorch5_33.get_or_init(|| unsafe { __static_init_Scorch5_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scorch5_33_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Scorch5_33.get_or_init(|| unsafe { __static_init_Scorch5_33() });
    &mut (*(cell as *const Scorch5_33_SyncCell<SmudgeTypeClass> as *mut Scorch5_33_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scorch6_34_SyncCell<T>(T);
impl<T> std::ops::Deref for Scorch6_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scorch6_34_SyncCell<T> {}
unsafe impl<T> Send for Scorch6_34_SyncCell<T> {}

unsafe fn __static_init_Scorch6_34() -> Scorch6_34_SyncCell<SmudgeTypeClass> {
    Scorch6_34_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH6,
                c"SC6".as_ptr(),
                50,
                1,
                1,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Scorch6_34: std::sync::OnceLock<Scorch6_34_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scorch6_34_get() -> &'static SmudgeTypeClass {
    &Scorch6_34.get_or_init(|| unsafe { __static_init_Scorch6_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scorch6_34_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Scorch6_34.get_or_init(|| unsafe { __static_init_Scorch6_34() });
    &mut (*(cell as *const Scorch6_34_SyncCell<SmudgeTypeClass> as *mut Scorch6_34_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bibx1_35_SyncCell<T>(T);
impl<T> std::ops::Deref for Bibx1_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bibx1_35_SyncCell<T> {}
unsafe impl<T> Send for Bibx1_35_SyncCell<T> {}

unsafe fn __static_init_Bibx1_35() -> Bibx1_35_SyncCell<SmudgeTypeClass> {
    Bibx1_35_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_BIB1,
                c"BIB1".as_ptr(),
                171,
                4,
                2,
                true,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bibx1_35: std::sync::OnceLock<Bibx1_35_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bibx1_35_get() -> &'static SmudgeTypeClass {
    &Bibx1_35.get_or_init(|| unsafe { __static_init_Bibx1_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bibx1_35_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Bibx1_35.get_or_init(|| unsafe { __static_init_Bibx1_35() });
    &mut (*(cell as *const Bibx1_35_SyncCell<SmudgeTypeClass> as *mut Bibx1_35_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bibx2_36_SyncCell<T>(T);
impl<T> std::ops::Deref for Bibx2_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bibx2_36_SyncCell<T> {}
unsafe impl<T> Send for Bibx2_36_SyncCell<T> {}

unsafe fn __static_init_Bibx2_36() -> Bibx2_36_SyncCell<SmudgeTypeClass> {
    Bibx2_36_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_BIB2,
                c"BIB2".as_ptr(),
                171,
                3,
                2,
                true,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bibx2_36: std::sync::OnceLock<Bibx2_36_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bibx2_36_get() -> &'static SmudgeTypeClass {
    &Bibx2_36.get_or_init(|| unsafe { __static_init_Bibx2_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bibx2_36_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Bibx2_36.get_or_init(|| unsafe { __static_init_Bibx2_36() });
    &mut (*(cell as *const Bibx2_36_SyncCell<SmudgeTypeClass> as *mut Bibx2_36_SyncCell<SmudgeTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Bibx3_37_SyncCell<T>(T);
impl<T> std::ops::Deref for Bibx3_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Bibx3_37_SyncCell<T> {}
unsafe impl<T> Send for Bibx3_37_SyncCell<T> {}

unsafe fn __static_init_Bibx3_37() -> Bibx3_37_SyncCell<SmudgeTypeClass> {
    Bibx3_37_SyncCell(unsafe { 
        {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_BIB3,
                c"BIB3".as_ptr(),
                171,
                2,
                2,
                true,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Bibx3_37: std::sync::OnceLock<Bibx3_37_SyncCell<SmudgeTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Bibx3_37_get() -> &'static SmudgeTypeClass {
    &Bibx3_37.get_or_init(|| unsafe { __static_init_Bibx3_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Bibx3_37_get_mut() -> &'static mut SmudgeTypeClass {
    let cell = Bibx3_37.get_or_init(|| unsafe { __static_init_Bibx3_37() });
    &mut (*(cell as *const Bibx3_37_SyncCell<SmudgeTypeClass> as *mut Bibx3_37_SyncCell<SmudgeTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _occupy_39_SyncCell<T>(T);
impl<T> std::ops::Deref for _occupy_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _occupy_39_SyncCell<T> {}
unsafe impl<T> Send for _occupy_39_SyncCell<T> {}

unsafe fn __static_init__occupy_39() -> _occupy_39_SyncCell<[i16; 16]> {
    _occupy_39_SyncCell(unsafe {  [0_i16; 16] 
    })
}

/// The static, initialised exactly once.
pub static _occupy_39: std::sync::OnceLock<_occupy_39_SyncCell<[i16; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _occupy_39_get() -> &'static [i16; 16] {
    &_occupy_39.get_or_init(|| unsafe { __static_init__occupy_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _occupy_39_get_mut() -> &'static mut [i16; 16] {
    let cell = _occupy_39.get_or_init(|| unsafe { __static_init__occupy_39() });
    &mut (*(cell as *const _occupy_39_SyncCell<[i16; 16]> as *mut _occupy_39_SyncCell<[i16; 16]>)).0
}

impl SmudgeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut type_: SmudgeType,
        mut pos: u32,
        mut _a2: HousesType,
    ) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Pos).write(pos);
        let mut index: i32 = (*SdataCreateCalls_19_get_mut());
        if ((index) < (32)) {
            (*SdataCreateType_20_get_mut())
                [(index) as usize] = (type_ as i32);
            (*SdataCreateCoord_21_get_mut())
                [(index) as usize] = (pos as u32);
        }
        (*SdataCreateCalls_19_get_mut()).postfix_inc();
    }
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
struct IsTheaterShape_5_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTheaterShape_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTheaterShape_5_SyncCell<T> {}
unsafe impl<T> Send for IsTheaterShape_5_SyncCell<T> {}

unsafe fn __static_init_IsTheaterShape_5() -> IsTheaterShape_5_SyncCell<bool> {
    IsTheaterShape_5_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsTheaterShape_5: std::sync::OnceLock<IsTheaterShape_5_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_5_get() -> &'static bool {
    &IsTheaterShape_5.get_or_init(|| unsafe { __static_init_IsTheaterShape_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_5_get_mut() -> &'static mut bool {
    let cell = IsTheaterShape_5.get_or_init(|| unsafe { __static_init_IsTheaterShape_5() });
    &mut (*(cell as *const IsTheaterShape_5_SyncCell<bool> as *mut IsTheaterShape_5_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawCalls_11_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawCalls_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawCalls_11_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawCalls_11_SyncCell<T> {}

unsafe fn __static_init_SdataDrawCalls_11() -> SdataDrawCalls_11_SyncCell<i32> {
    SdataDrawCalls_11_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawCalls_11: std::sync::OnceLock<SdataDrawCalls_11_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawCalls_11_get() -> &'static i32 {
    &SdataDrawCalls_11.get_or_init(|| unsafe { __static_init_SdataDrawCalls_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawCalls_11_get_mut() -> &'static mut i32 {
    let cell = SdataDrawCalls_11.get_or_init(|| unsafe { __static_init_SdataDrawCalls_11() });
    &mut (*(cell as *const SdataDrawCalls_11_SyncCell<i32> as *mut SdataDrawCalls_11_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawShape_12_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawShape_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawShape_12_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawShape_12_SyncCell<T> {}

unsafe fn __static_init_SdataDrawShape_12() -> SdataDrawShape_12_SyncCell<[i32; 32]> {
    SdataDrawShape_12_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawShape_12: std::sync::OnceLock<SdataDrawShape_12_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawShape_12_get() -> &'static [i32; 32] {
    &SdataDrawShape_12.get_or_init(|| unsafe { __static_init_SdataDrawShape_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawShape_12_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataDrawShape_12.get_or_init(|| unsafe { __static_init_SdataDrawShape_12() });
    &mut (*(cell as *const SdataDrawShape_12_SyncCell<[i32; 32]> as *mut SdataDrawShape_12_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawNum_13_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawNum_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawNum_13_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawNum_13_SyncCell<T> {}

unsafe fn __static_init_SdataDrawNum_13() -> SdataDrawNum_13_SyncCell<[i32; 32]> {
    SdataDrawNum_13_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawNum_13: std::sync::OnceLock<SdataDrawNum_13_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawNum_13_get() -> &'static [i32; 32] {
    &SdataDrawNum_13.get_or_init(|| unsafe { __static_init_SdataDrawNum_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawNum_13_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataDrawNum_13.get_or_init(|| unsafe { __static_init_SdataDrawNum_13() });
    &mut (*(cell as *const SdataDrawNum_13_SyncCell<[i32; 32]> as *mut SdataDrawNum_13_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawX_14_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawX_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawX_14_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawX_14_SyncCell<T> {}

unsafe fn __static_init_SdataDrawX_14() -> SdataDrawX_14_SyncCell<[i32; 32]> {
    SdataDrawX_14_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawX_14: std::sync::OnceLock<SdataDrawX_14_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawX_14_get() -> &'static [i32; 32] {
    &SdataDrawX_14.get_or_init(|| unsafe { __static_init_SdataDrawX_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawX_14_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataDrawX_14.get_or_init(|| unsafe { __static_init_SdataDrawX_14() });
    &mut (*(cell as *const SdataDrawX_14_SyncCell<[i32; 32]> as *mut SdataDrawX_14_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawY_15_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawY_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawY_15_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawY_15_SyncCell<T> {}

unsafe fn __static_init_SdataDrawY_15() -> SdataDrawY_15_SyncCell<[i32; 32]> {
    SdataDrawY_15_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawY_15: std::sync::OnceLock<SdataDrawY_15_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawY_15_get() -> &'static [i32; 32] {
    &SdataDrawY_15.get_or_init(|| unsafe { __static_init_SdataDrawY_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawY_15_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataDrawY_15.get_or_init(|| unsafe { __static_init_SdataDrawY_15() });
    &mut (*(cell as *const SdataDrawY_15_SyncCell<[i32; 32]> as *mut SdataDrawY_15_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawWindow_16_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawWindow_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawWindow_16_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawWindow_16_SyncCell<T> {}

unsafe fn __static_init_SdataDrawWindow_16() -> SdataDrawWindow_16_SyncCell<[i32; 32]> {
    SdataDrawWindow_16_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawWindow_16: std::sync::OnceLock<SdataDrawWindow_16_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawWindow_16_get() -> &'static [i32; 32] {
    &SdataDrawWindow_16.get_or_init(|| unsafe { __static_init_SdataDrawWindow_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawWindow_16_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataDrawWindow_16.get_or_init(|| unsafe { __static_init_SdataDrawWindow_16() });
    &mut (*(cell as *const SdataDrawWindow_16_SyncCell<[i32; 32]> as *mut SdataDrawWindow_16_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawFlags_17_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawFlags_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawFlags_17_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawFlags_17_SyncCell<T> {}

unsafe fn __static_init_SdataDrawFlags_17() -> SdataDrawFlags_17_SyncCell<[i32; 32]> {
    SdataDrawFlags_17_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawFlags_17: std::sync::OnceLock<SdataDrawFlags_17_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawFlags_17_get() -> &'static [i32; 32] {
    &SdataDrawFlags_17.get_or_init(|| unsafe { __static_init_SdataDrawFlags_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawFlags_17_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataDrawFlags_17.get_or_init(|| unsafe { __static_init_SdataDrawFlags_17() });
    &mut (*(cell as *const SdataDrawFlags_17_SyncCell<[i32; 32]> as *mut SdataDrawFlags_17_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataDrawTheater_18_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataDrawTheater_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataDrawTheater_18_SyncCell<T> {}
unsafe impl<T> Send for SdataDrawTheater_18_SyncCell<T> {}

unsafe fn __static_init_SdataDrawTheater_18() -> SdataDrawTheater_18_SyncCell<[i32; 32]> {
    SdataDrawTheater_18_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataDrawTheater_18: std::sync::OnceLock<SdataDrawTheater_18_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawTheater_18_get() -> &'static [i32; 32] {
    &SdataDrawTheater_18.get_or_init(|| unsafe { __static_init_SdataDrawTheater_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataDrawTheater_18_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataDrawTheater_18.get_or_init(|| unsafe { __static_init_SdataDrawTheater_18() });
    &mut (*(cell as *const SdataDrawTheater_18_SyncCell<[i32; 32]> as *mut SdataDrawTheater_18_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataCreateCalls_19_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataCreateCalls_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataCreateCalls_19_SyncCell<T> {}
unsafe impl<T> Send for SdataCreateCalls_19_SyncCell<T> {}

unsafe fn __static_init_SdataCreateCalls_19() -> SdataCreateCalls_19_SyncCell<i32> {
    SdataCreateCalls_19_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static SdataCreateCalls_19: std::sync::OnceLock<SdataCreateCalls_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataCreateCalls_19_get() -> &'static i32 {
    &SdataCreateCalls_19.get_or_init(|| unsafe { __static_init_SdataCreateCalls_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataCreateCalls_19_get_mut() -> &'static mut i32 {
    let cell = SdataCreateCalls_19.get_or_init(|| unsafe { __static_init_SdataCreateCalls_19() });
    &mut (*(cell as *const SdataCreateCalls_19_SyncCell<i32> as *mut SdataCreateCalls_19_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataCreateType_20_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataCreateType_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataCreateType_20_SyncCell<T> {}
unsafe impl<T> Send for SdataCreateType_20_SyncCell<T> {}

unsafe fn __static_init_SdataCreateType_20() -> SdataCreateType_20_SyncCell<[i32; 32]> {
    SdataCreateType_20_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataCreateType_20: std::sync::OnceLock<SdataCreateType_20_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataCreateType_20_get() -> &'static [i32; 32] {
    &SdataCreateType_20.get_or_init(|| unsafe { __static_init_SdataCreateType_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataCreateType_20_get_mut() -> &'static mut [i32; 32] {
    let cell = SdataCreateType_20.get_or_init(|| unsafe { __static_init_SdataCreateType_20() });
    &mut (*(cell as *const SdataCreateType_20_SyncCell<[i32; 32]> as *mut SdataCreateType_20_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SdataCreateCoord_21_SyncCell<T>(T);
impl<T> std::ops::Deref for SdataCreateCoord_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SdataCreateCoord_21_SyncCell<T> {}
unsafe impl<T> Send for SdataCreateCoord_21_SyncCell<T> {}

unsafe fn __static_init_SdataCreateCoord_21() -> SdataCreateCoord_21_SyncCell<[u32; 32]> {
    SdataCreateCoord_21_SyncCell(unsafe {  [0_u32; 32] 
    })
}

/// The static, initialised exactly once.
pub static SdataCreateCoord_21: std::sync::OnceLock<SdataCreateCoord_21_SyncCell<[u32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SdataCreateCoord_21_get() -> &'static [u32; 32] {
    &SdataCreateCoord_21.get_or_init(|| unsafe { __static_init_SdataCreateCoord_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SdataCreateCoord_21_get_mut() -> &'static mut [u32; 32] {
    let cell = SdataCreateCoord_21.get_or_init(|| unsafe { __static_init_SdataCreateCoord_21() });
    &mut (*(cell as *const SdataCreateCoord_21_SyncCell<[u32; 32]> as *mut SdataCreateCoord_21_SyncCell<[u32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgeTypes_10_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgeTypes_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgeTypes_10_SyncCell<T> {}
unsafe impl<T> Send for SmudgeTypes_10_SyncCell<T> {}

unsafe fn __static_init_SmudgeTypes_10() -> SmudgeTypes_10_SyncCell<TFixedIHeapClass> {
    SmudgeTypes_10_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SmudgeTypes_10: std::sync::OnceLock<SmudgeTypes_10_SyncCell<TFixedIHeapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTypes_10_get() -> &'static TFixedIHeapClass {
    &SmudgeTypes_10.get_or_init(|| unsafe { __static_init_SmudgeTypes_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTypes_10_get_mut() -> &'static mut TFixedIHeapClass {
    let cell = SmudgeTypes_10.get_or_init(|| unsafe { __static_init_SmudgeTypes_10() });
    &mut (*(cell as *const SmudgeTypes_10_SyncCell<TFixedIHeapClass> as *mut SmudgeTypes_10_SyncCell<TFixedIHeapClass>)).0
}
pub unsafe fn CC_Draw_Shape_40(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut _a6: *const c_void,
) {
    let mut index: i32 = (*SdataDrawCalls_11_get_mut());
    if ((index) < (32)) {
        (*SdataDrawShape_12_get_mut())[(index) as usize] =
            ((shapefile as usize) as i32);
        (*SdataDrawNum_13_get_mut())[(index) as usize] =
            shapenum;
        (*SdataDrawX_14_get_mut())[(index) as usize] = x;
        (*SdataDrawY_15_get_mut())[(index) as usize] = y;
        (*SdataDrawWindow_16_get_mut())[(index) as usize] =
            (window as i32);
        (*SdataDrawFlags_17_get_mut())[(index) as usize] =
            flags;
        (*SdataDrawTheater_18_get_mut())[(index) as usize] =
            if (*IsTheaterShape_5_get_mut()) {
                1
            } else {
                0
            };
    }
    (*SdataDrawCalls_11_get_mut()).postfix_inc();
}
pub unsafe fn stricmp_38(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
pub struct HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    *Crater1_23_get();
    *Crater2_24_get();
    *Crater3_25_get();
    *Crater4_26_get();
    *Crater5_27_get();
    *Crater6_28_get();
    *Scorch1_29_get();
    *Scorch2_30_get();
    *Scorch3_31_get();
    *Scorch4_32_get();
    *Scorch5_33_get();
    *Scorch6_34_get();
    *Bibx1_35_get();
    *Bibx2_36_get();
    *Bibx3_37_get();
    *Theaters_2_get();
    *LastTheater_3_get();
    *IsTheaterShape_5_get();
    *SdataDrawCalls_11_get();
    *SdataDrawShape_12_get();
    *SdataDrawNum_13_get();
    *SdataDrawX_14_get();
    *SdataDrawY_15_get();
    *SdataDrawWindow_16_get();
    *SdataDrawFlags_17_get();
    *SdataDrawTheater_18_get();
    *SdataCreateCalls_19_get();
    *SdataCreateType_20_get();
    *SdataCreateCoord_21_get();
    *SmudgeTypes_10_get();
}
