use std::ffi::{c_char, c_void};
pub type ShapeFlags_Type = u32;
pub const ShapeFlags_Type_SHAPE_NORMAL: ShapeFlags_Type = 0;
pub const ShapeFlags_Type_SHAPE_WIN_REL: ShapeFlags_Type = 16;
pub const ShapeFlags_Type_SHAPE_CENTER: ShapeFlags_Type = 32;
pub const ShapeFlags_Type_SHAPE_GHOST: ShapeFlags_Type = 4096;
pub unsafe fn operator_bitor_0(mut a: ShapeFlags_Type, mut b: ShapeFlags_Type) -> ShapeFlags_Type {
    return (((a as i32) | (b as i32)) as ShapeFlags_Type);
}
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_LAST: WindowNumberType = 2;
pub type HousesType = c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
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
pub type OverlayType = c_char;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_SANDBAG_WALL: OverlayType = 0;
pub const OverlayType_OVERLAY_CYCLONE_WALL: OverlayType = 1;
pub const OverlayType_OVERLAY_BRICK_WALL: OverlayType = 2;
pub const OverlayType_OVERLAY_BARBWIRE_WALL: OverlayType = 3;
pub const OverlayType_OVERLAY_WOOD_WALL: OverlayType = 4;
pub const OverlayType_OVERLAY_GOLD1: OverlayType = 5;
pub const OverlayType_OVERLAY_GOLD2: OverlayType = 6;
pub const OverlayType_OVERLAY_GOLD3: OverlayType = 7;
pub const OverlayType_OVERLAY_GOLD4: OverlayType = 8;
pub const OverlayType_OVERLAY_GEMS1: OverlayType = 9;
pub const OverlayType_OVERLAY_GEMS2: OverlayType = 10;
pub const OverlayType_OVERLAY_GEMS3: OverlayType = 11;
pub const OverlayType_OVERLAY_GEMS4: OverlayType = 12;
pub const OverlayType_OVERLAY_V12: OverlayType = 13;
pub const OverlayType_OVERLAY_V13: OverlayType = 14;
pub const OverlayType_OVERLAY_V14: OverlayType = 15;
pub const OverlayType_OVERLAY_V15: OverlayType = 16;
pub const OverlayType_OVERLAY_V16: OverlayType = 17;
pub const OverlayType_OVERLAY_V17: OverlayType = 18;
pub const OverlayType_OVERLAY_V18: OverlayType = 19;
pub const OverlayType_OVERLAY_FLAG_SPOT: OverlayType = 20;
pub const OverlayType_OVERLAY_WOOD_CRATE: OverlayType = 21;
pub const OverlayType_OVERLAY_STEEL_CRATE: OverlayType = 22;
pub const OverlayType_OVERLAY_FENCE: OverlayType = 23;
pub const OverlayType_OVERLAY_WATER_CRATE: OverlayType = 24;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 25;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub const ArmorType_ARMOR_FIRST: ArmorType = 0;
pub type LandType = c_char;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_ROUGH: LandType = 7;
pub const LandType_LAND_RIVER: LandType = 8;
pub const LandType_LAND_COUNT: LandType = 9;
pub const LandType_LAND_NONE: LandType = -1;
pub const LandType_LAND_FIRST: LandType = 0;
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
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        (&raw mut (*this).FullName).write(0_i32);
        (*this).RTTI = rtti;
        (*this).ID = id;
        (*this).FullName = name;
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 24]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
    pub unsafe fn Name_Of(this: *const Self) -> *const c_char {
        return ((*this).IniName).as_ptr();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectTypeClass {
    // `TYPE.H:50-107`, the flattened `AbstractTypeClass` prefix.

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
        mut name: i32,
        mut ini: *const c_char,
    ) {
        AbstractTypeClass::construct(this.cast(), rtti, id, name, ini);

        (&raw mut (*this).GraphicName).write([(0 as c_char); 256]);
        (&raw mut (*this).IsCrushable).write(0_u32);
        (&raw mut (*this).IsStealthy).write(0_u32);
        (&raw mut (*this).IsSelectable).write(0_u32);
        (&raw mut (*this).IsLegalTarget).write(0_u32);
        (&raw mut (*this).IsInsignificant).write(0_u32);
        (&raw mut (*this).IsImmune).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).IsFootprint).write(0_u32);
        (&raw mut (*this).Armor).write(0_u8);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).DimensionData).write(std::ptr::null_mut());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
        (*this).IsCrushable = (false as u32);
        (*this).IsStealthy = (is_stealthy as u32);
        (*this).IsSelectable = (is_selectable as u32);
        (*this).IsLegalTarget = (is_legal_target as u32);
        (*this).IsInsignificant = (is_insignificant as u32);
        (*this).IsImmune = (is_immune as u32);
        (*this).IsSentient = (is_sentient as u32);
        (*this).IsFootprint = (is_footprint as u32);
        (*this).Armor = ArmorType_ARMOR_NONE;
        (*this).MaxStrength = 0_u16;
        (*this).ImageData = std::ptr::null();
        (*this).RadarIcon = std::ptr::null();
        (*this).DimensionData = std::ptr::null_mut();
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return ((*this).ImageData);
    }
    pub unsafe fn Get_Radar_Data(this: *const Self) -> *const c_void {
        return ((*this).RadarIcon);
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub type anon_3 = u32;
pub const anon_3_OVERLAY_HEAP_CAPACITY: anon_3 = 32;
pub const anon_3_OVERLAY_HEAP_SLOT: anon_3 = 1024;
#[repr(C)]
#[derive(Copy, Clone)]
pub union OverlayHeapStorage {
    pub Bytes: [u8; 32768],
    pub Alignment: *mut c_void,
}
impl Default for OverlayHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass {
    Storage: OverlayHeapStorage,
    FreeFlag: [bool; 32],
    ActivePointers: [*mut OverlayTypeClass; 32],
    ActiveCount: i32,
}
impl TFixedIHeapClass {
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut OverlayTypeClass {
        return ((*this).ActivePointers[(index) as usize]);
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
pub unsafe fn Alloc(this: *mut Self) -> *mut OverlayTypeClass {
        if (((*this).ActiveCount) < (anon_3_OVERLAY_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_3_OVERLAY_HEAP_CAPACITY as i32)) {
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
                let mut pointer: *mut OverlayTypeClass = (((*this)
                    .Storage
                    .Bytes
                    .as_mut_ptr()
                    .offset(((index) * (anon_3_OVERLAY_HEAP_SLOT as i32)) as isize))
                    as *mut OverlayTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                (unsafe { CNC_Overlay_Heap_Alloc_5() });
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Free(this: *mut Self, mut pointer: *mut OverlayTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 = ((((((pointer as *mut u8) as usize
                - (*this).Storage.Bytes.as_mut_ptr() as usize)
                / ::std::mem::size_of::<u8>()) as i64)
                / (anon_3_OVERLAY_HEAP_SLOT as i64)) as i32);
            if ((index) >= (0)) && ((index) < (anon_3_OVERLAY_HEAP_CAPACITY as i32)) {
                if (*this).FreeFlag[(index) as usize] {
                    let mut oldcount: i32 = (*this).ActiveCount;
                    (*this).ActiveCount.postfix_dec();
                    (*this).FreeFlag[(index) as usize] = false;
                    (unsafe { CNC_Overlay_Heap_Free_6() });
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
#[derive(Copy, Clone)]
pub struct OverlayTypeClass {
    // `TYPE.H:50-310`, the flattened base prefix.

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
    pub Type: OverlayType,
    pub Land: LandType,
    pub DamageLevels: i32,
    pub DamagePoints: i32,
    pub IsTheater: u32,
    pub IsWall: u32,
    pub IsHigh: u32,
    pub IsTiberium: u32,
    pub IsWooden: u32,
    pub IsCrate: u32,
    pub IsRadarVisible: u32,
}
impl OverlayTypeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut iconset: OverlayType,
        mut ininame: *const c_char,
        mut fullname: i32,
        mut ground: LandType,
        mut damagelevels: i32,
        mut damagepoints: i32,
        mut isradarvisible: bool,
        mut iswooden: bool,
        mut istarget: bool,
        mut iscrushable: bool,
        mut istiberium: bool,
        mut high: bool,
        mut theater: bool,
        mut walltype: bool,
        mut iscrate: bool,
    ) {
        ObjectTypeClass::construct(
            this.cast(),
            RTTIType_RTTI_OVERLAYTYPE,
            (iconset as i32),
            false,
            true,
            false,
            istarget,
            true,
            false,
            false,
            fullname,
            ininame,
        );

        (&raw mut (*this).Type).write(iconset);
        (&raw mut (*this).Land).write(ground);
        (&raw mut (*this).DamageLevels).write(damagelevels);
        (&raw mut (*this).DamagePoints).write(damagepoints);
        (&raw mut (*this).IsTheater).write((theater as u32));
        (&raw mut (*this).IsWall).write((walltype as u32));
        (&raw mut (*this).IsHigh).write((high as u32));
        (&raw mut (*this).IsTiberium).write((istiberium as u32));
        (&raw mut (*this).IsWooden).write((iswooden as u32));
        (&raw mut (*this).IsCrate).write((iscrate as u32));
        (&raw mut (*this).IsRadarVisible).write((isradarvisible as u32));
        (*this).IsCrushable = (iscrushable as u32);
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*OverlayTypes_4_get_mut()),
            )
        }) as *mut c_void);
    }
pub unsafe fn operator_delete(mut pointer: *mut c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*OverlayTypes_4_get_mut()),
                (pointer as *mut OverlayTypeClass),
            )
        });
    }
pub unsafe fn Init_Heap() {
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *Sandbag_11_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *Cyclone_12_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *Brick_13_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *Barbwire_14_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *Wood_15_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *Gold1_17_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *Gold2_18_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *Gold3_19_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *Gold4_20_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *Gems1_21_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *Gems2_22_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *Gems3_23_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *Gems4_24_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *V12_25_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *V13_26_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *V14_27_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *V15_28_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *V16_29_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *V17_30_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *V18_31_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *FlagSpot_32_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *WoodCrate_33_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *SteelCrate_35_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *Fence_16_get_mut();
        let __p = OverlayTypeClass::operator_new(::std::mem::size_of::<OverlayTypeClass>()) as *mut OverlayTypeClass;
        *__p = *WaterCrate_34_get_mut();
}
pub unsafe fn One_Time() {}
pub unsafe fn From_Name(mut name: *const c_char) -> OverlayType {
        if !((name).is_null()) {
            {
                let mut index: OverlayType = OverlayType_OVERLAY_FIRST;
                'loop_: while ((index as i32) < (OverlayType_OVERLAY_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_36(
                                ((*(unsafe { OverlayTypeClass::As_Reference(index) }))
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
                    index = (((index as i32) + (1)) as OverlayType);
                }
            }
        }
        return (OverlayType_OVERLAY_NONE);
    }
pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        return ((*_simple_37_get_mut()).as_mut_ptr())
            .cast_const();
    }
pub unsafe fn Radar_Icon(this: *const Self, mut data: i32) -> *mut u8 {
        let mut icon: *mut u8 = ((unsafe { ObjectTypeClass::Get_Radar_Data(this.cast()) }) as *mut u8);
        if !((icon).is_null()) {
            icon = (icon).wrapping_add((((data) * (9)) + (2)) as usize);
        }
        return (icon);
    }
pub unsafe fn Create_And_Place(this: *const Self, mut cell: i16, mut _a1: HousesType) -> bool {
        if !({
            let mut __p: *mut OverlayClass = Box::leak(Box::new(std::mem::zeroed()));
            OverlayClass::construct(__p, (*this).Type, cell, HousesType_HOUSE_NONE);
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
            let mut __p: *mut OverlayClass = Box::leak(Box::new(std::mem::zeroed()));
            OverlayClass::construct(__p, (*this).Type, (-1_i32 as i16), HousesType_HOUSE_NONE);
            __p.cast()
        });
    }
pub unsafe fn Draw_It(this: *const Self, mut x: i32, mut y: i32, mut data: i32) {
        (*IsTheaterShape_8_get_mut()) =
            ((*this).IsTheater != 0);
        (unsafe {
            let _x: i32 = ((((*Map_9_get_mut()).TacPixelX)
                + (x))
                + ((24) >> (1)));
            let _y: i32 = ((((*Map_9_get_mut()).TacPixelY)
                + (y))
                + ((24) >> (1)));
            let _ghostdata: *const c_void =
                ((*Map_9_get_mut())
                    .UnitShadow
                    .as_mut_ptr() as *const c_void);
            CC_Draw_Shape_38(
                (unsafe { ObjectTypeClass::Get_Image_Data(this.cast()) }),
                data,
                _x,
                _y,
                WindowNumberType_WINDOW_MAIN,
                (unsafe {
                    let _a: ShapeFlags_Type = (unsafe {
                        operator_bitor_0(
                            ShapeFlags_Type_SHAPE_CENTER,
                            ShapeFlags_Type_SHAPE_WIN_REL,
                        )
                    });
                    operator_bitor_0(_a, ShapeFlags_Type_SHAPE_GHOST)
                }),
                std::ptr::null(),
                _ghostdata,
            )
        });
        (*IsTheaterShape_8_get_mut()) = false;
    }
pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*LastTheater_7_get_mut()) as i32))
        {
            {
                let mut index: OverlayType = OverlayType_OVERLAY_FIRST;
                'loop_: while ((index as i32) < (OverlayType_OVERLAY_COUNT as i32)) {
                    'for_body: {
                        let overlay: *mut OverlayTypeClass =
                            (unsafe { OverlayTypeClass::As_Reference(index) });
                        let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                        if ((*overlay).IsTheater != 0) {
                            (unsafe {
                                _makepath_39(
                                    fullname.as_mut_ptr(),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                    ((*overlay).IniName.as_mut_ptr()).cast_const(),
                                    (*Theaters_1_get_mut())
                                        [(theater) as usize]
                                        .Suffix
                                        .as_ptr(),
                                )
                            });
                        } else {
                            (unsafe {
                                _makepath_39(
                                    fullname.as_mut_ptr(),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                    ((*overlay).IniName.as_mut_ptr()).cast_const(),
                                    c".SHP".as_ptr(),
                                )
                            });
                        }
                        (*overlay).ImageData =
                            (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                        (*IsTheaterShape_8_get_mut()) =
                            ((*overlay).IsTheater != 0);
                        if !(((*overlay).RadarIcon).is_null()) {
                            {
                                let mut __p = ((*overlay).RadarIcon as *mut c_char);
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
                        (*overlay).RadarIcon = (unsafe {
                            Get_Radar_Icon_40(
                                (unsafe { ObjectTypeClass::Get_Image_Data((&raw const (*overlay)).cast()) }),
                                0,
                                -1_i32,
                                3,
                            )
                        });
                        (*IsTheaterShape_8_get_mut()) = false;
                    }
                    index = (((index as i32) + (1)) as OverlayType);
                }
            }
        }
    }
pub unsafe fn As_Reference(mut type_: OverlayType) -> *mut OverlayTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*OverlayTypes_4_get_mut()),
                (type_ as i32),
            )
        }));
    }
pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return (unsafe { Coord_Whole_10(coord) });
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
pub struct OverlayClass {
    pub Type: OverlayType,
    pub Cell: i16,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub UnitShadow: [u8; 256],
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub unsafe fn Coord_Whole_10(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32)) as u32);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_Overlay_Record {
    pub RetrieveCalls: i32,
    pub RetrieveName: [c_char; 128],
    pub RetrieveNames: [[c_char; 128]; 32],
    pub RadarIconCalls: i32,
    pub RadarShape: i32,
    pub RadarFrame: i32,
    pub RadarFrames: i32,
    pub RadarZoom: i32,
    pub DrawCalls: i32,
    pub DrawShape: i32,
    pub DrawFrame: i32,
    pub DrawX: i32,
    pub DrawY: i32,
    pub DrawFlags: i32,
    pub OverlayConstructed: i32,
    pub OverlayType: i32,
    pub OverlayCell: i32,
    pub HeapAllocCalls: i32,
    pub HeapFreeCalls: i32,
}
impl Default for CNC_Overlay_Record {
    fn default() -> Self {
        unsafe {
            CNC_Overlay_Record {
                RetrieveCalls: 0_i32,
                RetrieveName: [(0 as c_char); 128],
                RetrieveNames: [[(0 as c_char); 128]; 32],
                RadarIconCalls: 0_i32,
                RadarShape: 0_i32,
                RadarFrame: 0_i32,
                RadarFrames: 0_i32,
                RadarZoom: 0_i32,
                DrawCalls: 0_i32,
                DrawShape: 0_i32,
                DrawFrame: 0_i32,
                DrawX: 0_i32,
                DrawY: 0_i32,
                DrawFlags: 0_i32,
                OverlayConstructed: 0_i32,
                OverlayType: 0_i32,
                OverlayCell: 0_i32,
                HeapAllocCalls: 0_i32,
                HeapFreeCalls: 0_i32,
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Sandbag_11_SyncCell<T>(T);
impl<T> std::ops::Deref for Sandbag_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Sandbag_11_SyncCell<T> {}
unsafe impl<T> Send for Sandbag_11_SyncCell<T> {}

unsafe fn __static_init_Sandbag_11() -> Sandbag_11_SyncCell<OverlayTypeClass> {
    Sandbag_11_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_SANDBAG_WALL,
                c"SBAG".as_ptr(),
                132,
                LandType_LAND_WALL,
                1,
                20,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Sandbag_11: std::sync::OnceLock<Sandbag_11_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Sandbag_11_get() -> &'static OverlayTypeClass {
    &Sandbag_11.get_or_init(|| unsafe { __static_init_Sandbag_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Sandbag_11_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Sandbag_11.get_or_init(|| unsafe { __static_init_Sandbag_11() });
    &mut (*(cell as *const Sandbag_11_SyncCell<OverlayTypeClass> as *mut Sandbag_11_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Cyclone_12_SyncCell<T>(T);
impl<T> std::ops::Deref for Cyclone_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Cyclone_12_SyncCell<T> {}
unsafe impl<T> Send for Cyclone_12_SyncCell<T> {}

unsafe fn __static_init_Cyclone_12() -> Cyclone_12_SyncCell<OverlayTypeClass> {
    Cyclone_12_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_CYCLONE_WALL,
                c"CYCL".as_ptr(),
                133,
                LandType_LAND_WALL,
                2,
                10,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Cyclone_12: std::sync::OnceLock<Cyclone_12_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Cyclone_12_get() -> &'static OverlayTypeClass {
    &Cyclone_12.get_or_init(|| unsafe { __static_init_Cyclone_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Cyclone_12_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Cyclone_12.get_or_init(|| unsafe { __static_init_Cyclone_12() });
    &mut (*(cell as *const Cyclone_12_SyncCell<OverlayTypeClass> as *mut Cyclone_12_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brick_13_SyncCell<T>(T);
impl<T> std::ops::Deref for Brick_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brick_13_SyncCell<T> {}
unsafe impl<T> Send for Brick_13_SyncCell<T> {}

unsafe fn __static_init_Brick_13() -> Brick_13_SyncCell<OverlayTypeClass> {
    Brick_13_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_BRICK_WALL,
                c"BRIK".as_ptr(),
                134,
                LandType_LAND_WALL,
                3,
                70,
                true,
                false,
                true,
                false,
                false,
                true,
                false,
                true,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Brick_13: std::sync::OnceLock<Brick_13_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brick_13_get() -> &'static OverlayTypeClass {
    &Brick_13.get_or_init(|| unsafe { __static_init_Brick_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brick_13_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Brick_13.get_or_init(|| unsafe { __static_init_Brick_13() });
    &mut (*(cell as *const Brick_13_SyncCell<OverlayTypeClass> as *mut Brick_13_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Barbwire_14_SyncCell<T>(T);
impl<T> std::ops::Deref for Barbwire_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Barbwire_14_SyncCell<T> {}
unsafe impl<T> Send for Barbwire_14_SyncCell<T> {}

unsafe fn __static_init_Barbwire_14() -> Barbwire_14_SyncCell<OverlayTypeClass> {
    Barbwire_14_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_BARBWIRE_WALL,
                c"BARB".as_ptr(),
                135,
                LandType_LAND_WALL,
                1,
                2,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Barbwire_14: std::sync::OnceLock<Barbwire_14_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Barbwire_14_get() -> &'static OverlayTypeClass {
    &Barbwire_14.get_or_init(|| unsafe { __static_init_Barbwire_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Barbwire_14_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Barbwire_14.get_or_init(|| unsafe { __static_init_Barbwire_14() });
    &mut (*(cell as *const Barbwire_14_SyncCell<OverlayTypeClass> as *mut Barbwire_14_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Wood_15_SyncCell<T>(T);
impl<T> std::ops::Deref for Wood_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Wood_15_SyncCell<T> {}
unsafe impl<T> Send for Wood_15_SyncCell<T> {}

unsafe fn __static_init_Wood_15() -> Wood_15_SyncCell<OverlayTypeClass> {
    Wood_15_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_WOOD_WALL,
                c"WOOD".as_ptr(),
                136,
                LandType_LAND_WALL,
                1,
                2,
                true,
                true,
                true,
                true,
                false,
                false,
                false,
                true,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Wood_15: std::sync::OnceLock<Wood_15_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Wood_15_get() -> &'static OverlayTypeClass {
    &Wood_15.get_or_init(|| unsafe { __static_init_Wood_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Wood_15_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Wood_15.get_or_init(|| unsafe { __static_init_Wood_15() });
    &mut (*(cell as *const Wood_15_SyncCell<OverlayTypeClass> as *mut Wood_15_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Fence_16_SyncCell<T>(T);
impl<T> std::ops::Deref for Fence_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Fence_16_SyncCell<T> {}
unsafe impl<T> Send for Fence_16_SyncCell<T> {}

unsafe fn __static_init_Fence_16() -> Fence_16_SyncCell<OverlayTypeClass> {
    Fence_16_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_FENCE,
                c"FENC".as_ptr(),
                403,
                LandType_LAND_WALL,
                2,
                10,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                true,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Fence_16: std::sync::OnceLock<Fence_16_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Fence_16_get() -> &'static OverlayTypeClass {
    &Fence_16.get_or_init(|| unsafe { __static_init_Fence_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Fence_16_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Fence_16.get_or_init(|| unsafe { __static_init_Fence_16() });
    &mut (*(cell as *const Fence_16_SyncCell<OverlayTypeClass> as *mut Fence_16_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Gold1_17_SyncCell<T>(T);
impl<T> std::ops::Deref for Gold1_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Gold1_17_SyncCell<T> {}
unsafe impl<T> Send for Gold1_17_SyncCell<T> {}

unsafe fn __static_init_Gold1_17() -> Gold1_17_SyncCell<OverlayTypeClass> {
    Gold1_17_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_GOLD1,
                c"GOLD01".as_ptr(),
                460,
                LandType_LAND_TIBERIUM,
                0,
                0,
                true,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Gold1_17: std::sync::OnceLock<Gold1_17_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Gold1_17_get() -> &'static OverlayTypeClass {
    &Gold1_17.get_or_init(|| unsafe { __static_init_Gold1_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Gold1_17_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Gold1_17.get_or_init(|| unsafe { __static_init_Gold1_17() });
    &mut (*(cell as *const Gold1_17_SyncCell<OverlayTypeClass> as *mut Gold1_17_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Gold2_18_SyncCell<T>(T);
impl<T> std::ops::Deref for Gold2_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Gold2_18_SyncCell<T> {}
unsafe impl<T> Send for Gold2_18_SyncCell<T> {}

unsafe fn __static_init_Gold2_18() -> Gold2_18_SyncCell<OverlayTypeClass> {
    Gold2_18_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_GOLD2,
                c"GOLD02".as_ptr(),
                460,
                LandType_LAND_TIBERIUM,
                0,
                0,
                true,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Gold2_18: std::sync::OnceLock<Gold2_18_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Gold2_18_get() -> &'static OverlayTypeClass {
    &Gold2_18.get_or_init(|| unsafe { __static_init_Gold2_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Gold2_18_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Gold2_18.get_or_init(|| unsafe { __static_init_Gold2_18() });
    &mut (*(cell as *const Gold2_18_SyncCell<OverlayTypeClass> as *mut Gold2_18_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Gold3_19_SyncCell<T>(T);
impl<T> std::ops::Deref for Gold3_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Gold3_19_SyncCell<T> {}
unsafe impl<T> Send for Gold3_19_SyncCell<T> {}

unsafe fn __static_init_Gold3_19() -> Gold3_19_SyncCell<OverlayTypeClass> {
    Gold3_19_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_GOLD3,
                c"GOLD03".as_ptr(),
                460,
                LandType_LAND_TIBERIUM,
                0,
                0,
                true,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Gold3_19: std::sync::OnceLock<Gold3_19_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Gold3_19_get() -> &'static OverlayTypeClass {
    &Gold3_19.get_or_init(|| unsafe { __static_init_Gold3_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Gold3_19_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Gold3_19.get_or_init(|| unsafe { __static_init_Gold3_19() });
    &mut (*(cell as *const Gold3_19_SyncCell<OverlayTypeClass> as *mut Gold3_19_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Gold4_20_SyncCell<T>(T);
impl<T> std::ops::Deref for Gold4_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Gold4_20_SyncCell<T> {}
unsafe impl<T> Send for Gold4_20_SyncCell<T> {}

unsafe fn __static_init_Gold4_20() -> Gold4_20_SyncCell<OverlayTypeClass> {
    Gold4_20_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_GOLD4,
                c"GOLD04".as_ptr(),
                460,
                LandType_LAND_TIBERIUM,
                0,
                0,
                true,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Gold4_20: std::sync::OnceLock<Gold4_20_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Gold4_20_get() -> &'static OverlayTypeClass {
    &Gold4_20.get_or_init(|| unsafe { __static_init_Gold4_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Gold4_20_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Gold4_20.get_or_init(|| unsafe { __static_init_Gold4_20() });
    &mut (*(cell as *const Gold4_20_SyncCell<OverlayTypeClass> as *mut Gold4_20_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Gems1_21_SyncCell<T>(T);
impl<T> std::ops::Deref for Gems1_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Gems1_21_SyncCell<T> {}
unsafe impl<T> Send for Gems1_21_SyncCell<T> {}

unsafe fn __static_init_Gems1_21() -> Gems1_21_SyncCell<OverlayTypeClass> {
    Gems1_21_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_GEMS1,
                c"GEM01".as_ptr(),
                461,
                LandType_LAND_TIBERIUM,
                0,
                0,
                true,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Gems1_21: std::sync::OnceLock<Gems1_21_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Gems1_21_get() -> &'static OverlayTypeClass {
    &Gems1_21.get_or_init(|| unsafe { __static_init_Gems1_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Gems1_21_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Gems1_21.get_or_init(|| unsafe { __static_init_Gems1_21() });
    &mut (*(cell as *const Gems1_21_SyncCell<OverlayTypeClass> as *mut Gems1_21_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Gems2_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Gems2_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Gems2_22_SyncCell<T> {}
unsafe impl<T> Send for Gems2_22_SyncCell<T> {}

unsafe fn __static_init_Gems2_22() -> Gems2_22_SyncCell<OverlayTypeClass> {
    Gems2_22_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_GEMS2,
                c"GEM02".as_ptr(),
                461,
                LandType_LAND_TIBERIUM,
                0,
                0,
                true,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Gems2_22: std::sync::OnceLock<Gems2_22_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Gems2_22_get() -> &'static OverlayTypeClass {
    &Gems2_22.get_or_init(|| unsafe { __static_init_Gems2_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Gems2_22_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Gems2_22.get_or_init(|| unsafe { __static_init_Gems2_22() });
    &mut (*(cell as *const Gems2_22_SyncCell<OverlayTypeClass> as *mut Gems2_22_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Gems3_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Gems3_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Gems3_23_SyncCell<T> {}
unsafe impl<T> Send for Gems3_23_SyncCell<T> {}

unsafe fn __static_init_Gems3_23() -> Gems3_23_SyncCell<OverlayTypeClass> {
    Gems3_23_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_GEMS3,
                c"GEM03".as_ptr(),
                461,
                LandType_LAND_TIBERIUM,
                0,
                0,
                true,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Gems3_23: std::sync::OnceLock<Gems3_23_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Gems3_23_get() -> &'static OverlayTypeClass {
    &Gems3_23.get_or_init(|| unsafe { __static_init_Gems3_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Gems3_23_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Gems3_23.get_or_init(|| unsafe { __static_init_Gems3_23() });
    &mut (*(cell as *const Gems3_23_SyncCell<OverlayTypeClass> as *mut Gems3_23_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Gems4_24_SyncCell<T>(T);
impl<T> std::ops::Deref for Gems4_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Gems4_24_SyncCell<T> {}
unsafe impl<T> Send for Gems4_24_SyncCell<T> {}

unsafe fn __static_init_Gems4_24() -> Gems4_24_SyncCell<OverlayTypeClass> {
    Gems4_24_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_GEMS4,
                c"GEM04".as_ptr(),
                461,
                LandType_LAND_TIBERIUM,
                0,
                0,
                true,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Gems4_24: std::sync::OnceLock<Gems4_24_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Gems4_24_get() -> &'static OverlayTypeClass {
    &Gems4_24.get_or_init(|| unsafe { __static_init_Gems4_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Gems4_24_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Gems4_24.get_or_init(|| unsafe { __static_init_Gems4_24() });
    &mut (*(cell as *const Gems4_24_SyncCell<OverlayTypeClass> as *mut Gems4_24_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct V12_25_SyncCell<T>(T);
impl<T> std::ops::Deref for V12_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for V12_25_SyncCell<T> {}
unsafe impl<T> Send for V12_25_SyncCell<T> {}

unsafe fn __static_init_V12_25() -> V12_25_SyncCell<OverlayTypeClass> {
    V12_25_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_V12,
                c"V12".as_ptr(),
                97,
                LandType_LAND_ROCK,
                0,
                0,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static V12_25: std::sync::OnceLock<V12_25_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn V12_25_get() -> &'static OverlayTypeClass {
    &V12_25.get_or_init(|| unsafe { __static_init_V12_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn V12_25_get_mut() -> &'static mut OverlayTypeClass {
    let cell = V12_25.get_or_init(|| unsafe { __static_init_V12_25() });
    &mut (*(cell as *const V12_25_SyncCell<OverlayTypeClass> as *mut V12_25_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct V13_26_SyncCell<T>(T);
impl<T> std::ops::Deref for V13_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for V13_26_SyncCell<T> {}
unsafe impl<T> Send for V13_26_SyncCell<T> {}

unsafe fn __static_init_V13_26() -> V13_26_SyncCell<OverlayTypeClass> {
    V13_26_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_V13,
                c"V13".as_ptr(),
                98,
                LandType_LAND_ROCK,
                0,
                0,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static V13_26: std::sync::OnceLock<V13_26_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn V13_26_get() -> &'static OverlayTypeClass {
    &V13_26.get_or_init(|| unsafe { __static_init_V13_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn V13_26_get_mut() -> &'static mut OverlayTypeClass {
    let cell = V13_26.get_or_init(|| unsafe { __static_init_V13_26() });
    &mut (*(cell as *const V13_26_SyncCell<OverlayTypeClass> as *mut V13_26_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct V14_27_SyncCell<T>(T);
impl<T> std::ops::Deref for V14_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for V14_27_SyncCell<T> {}
unsafe impl<T> Send for V14_27_SyncCell<T> {}

unsafe fn __static_init_V14_27() -> V14_27_SyncCell<OverlayTypeClass> {
    V14_27_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_V14,
                c"V14".as_ptr(),
                99,
                LandType_LAND_ROCK,
                0,
                0,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static V14_27: std::sync::OnceLock<V14_27_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn V14_27_get() -> &'static OverlayTypeClass {
    &V14_27.get_or_init(|| unsafe { __static_init_V14_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn V14_27_get_mut() -> &'static mut OverlayTypeClass {
    let cell = V14_27.get_or_init(|| unsafe { __static_init_V14_27() });
    &mut (*(cell as *const V14_27_SyncCell<OverlayTypeClass> as *mut V14_27_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct V15_28_SyncCell<T>(T);
impl<T> std::ops::Deref for V15_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for V15_28_SyncCell<T> {}
unsafe impl<T> Send for V15_28_SyncCell<T> {}

unsafe fn __static_init_V15_28() -> V15_28_SyncCell<OverlayTypeClass> {
    V15_28_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_V15,
                c"V15".as_ptr(),
                100,
                LandType_LAND_ROCK,
                0,
                0,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static V15_28: std::sync::OnceLock<V15_28_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn V15_28_get() -> &'static OverlayTypeClass {
    &V15_28.get_or_init(|| unsafe { __static_init_V15_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn V15_28_get_mut() -> &'static mut OverlayTypeClass {
    let cell = V15_28.get_or_init(|| unsafe { __static_init_V15_28() });
    &mut (*(cell as *const V15_28_SyncCell<OverlayTypeClass> as *mut V15_28_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct V16_29_SyncCell<T>(T);
impl<T> std::ops::Deref for V16_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for V16_29_SyncCell<T> {}
unsafe impl<T> Send for V16_29_SyncCell<T> {}

unsafe fn __static_init_V16_29() -> V16_29_SyncCell<OverlayTypeClass> {
    V16_29_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_V16,
                c"V16".as_ptr(),
                101,
                LandType_LAND_ROCK,
                0,
                0,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static V16_29: std::sync::OnceLock<V16_29_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn V16_29_get() -> &'static OverlayTypeClass {
    &V16_29.get_or_init(|| unsafe { __static_init_V16_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn V16_29_get_mut() -> &'static mut OverlayTypeClass {
    let cell = V16_29.get_or_init(|| unsafe { __static_init_V16_29() });
    &mut (*(cell as *const V16_29_SyncCell<OverlayTypeClass> as *mut V16_29_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct V17_30_SyncCell<T>(T);
impl<T> std::ops::Deref for V17_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for V17_30_SyncCell<T> {}
unsafe impl<T> Send for V17_30_SyncCell<T> {}

unsafe fn __static_init_V17_30() -> V17_30_SyncCell<OverlayTypeClass> {
    V17_30_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_V17,
                c"V17".as_ptr(),
                102,
                LandType_LAND_ROCK,
                0,
                0,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static V17_30: std::sync::OnceLock<V17_30_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn V17_30_get() -> &'static OverlayTypeClass {
    &V17_30.get_or_init(|| unsafe { __static_init_V17_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn V17_30_get_mut() -> &'static mut OverlayTypeClass {
    let cell = V17_30.get_or_init(|| unsafe { __static_init_V17_30() });
    &mut (*(cell as *const V17_30_SyncCell<OverlayTypeClass> as *mut V17_30_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct V18_31_SyncCell<T>(T);
impl<T> std::ops::Deref for V18_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for V18_31_SyncCell<T> {}
unsafe impl<T> Send for V18_31_SyncCell<T> {}

unsafe fn __static_init_V18_31() -> V18_31_SyncCell<OverlayTypeClass> {
    V18_31_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_V18,
                c"V18".as_ptr(),
                103,
                LandType_LAND_ROCK,
                0,
                0,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static V18_31: std::sync::OnceLock<V18_31_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn V18_31_get() -> &'static OverlayTypeClass {
    &V18_31.get_or_init(|| unsafe { __static_init_V18_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn V18_31_get_mut() -> &'static mut OverlayTypeClass {
    let cell = V18_31.get_or_init(|| unsafe { __static_init_V18_31() });
    &mut (*(cell as *const V18_31_SyncCell<OverlayTypeClass> as *mut V18_31_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FlagSpot_32_SyncCell<T>(T);
impl<T> std::ops::Deref for FlagSpot_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FlagSpot_32_SyncCell<T> {}
unsafe impl<T> Send for FlagSpot_32_SyncCell<T> {}

unsafe fn __static_init_FlagSpot_32() -> FlagSpot_32_SyncCell<OverlayTypeClass> {
    FlagSpot_32_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_FLAG_SPOT,
                c"FPLS".as_ptr(),
                178,
                LandType_LAND_CLEAR,
                0,
                0,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static FlagSpot_32: std::sync::OnceLock<FlagSpot_32_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FlagSpot_32_get() -> &'static OverlayTypeClass {
    &FlagSpot_32.get_or_init(|| unsafe { __static_init_FlagSpot_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FlagSpot_32_get_mut() -> &'static mut OverlayTypeClass {
    let cell = FlagSpot_32.get_or_init(|| unsafe { __static_init_FlagSpot_32() });
    &mut (*(cell as *const FlagSpot_32_SyncCell<OverlayTypeClass> as *mut FlagSpot_32_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WoodCrate_33_SyncCell<T>(T);
impl<T> std::ops::Deref for WoodCrate_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WoodCrate_33_SyncCell<T> {}
unsafe impl<T> Send for WoodCrate_33_SyncCell<T> {}

unsafe fn __static_init_WoodCrate_33() -> WoodCrate_33_SyncCell<OverlayTypeClass> {
    WoodCrate_33_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_WOOD_CRATE,
                c"WCRATE".as_ptr(),
                176,
                LandType_LAND_CLEAR,
                0,
                0,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WoodCrate_33: std::sync::OnceLock<WoodCrate_33_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WoodCrate_33_get() -> &'static OverlayTypeClass {
    &WoodCrate_33.get_or_init(|| unsafe { __static_init_WoodCrate_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WoodCrate_33_get_mut() -> &'static mut OverlayTypeClass {
    let cell = WoodCrate_33.get_or_init(|| unsafe { __static_init_WoodCrate_33() });
    &mut (*(cell as *const WoodCrate_33_SyncCell<OverlayTypeClass> as *mut WoodCrate_33_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WaterCrate_34_SyncCell<T>(T);
impl<T> std::ops::Deref for WaterCrate_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WaterCrate_34_SyncCell<T> {}
unsafe impl<T> Send for WaterCrate_34_SyncCell<T> {}

unsafe fn __static_init_WaterCrate_34() -> WaterCrate_34_SyncCell<OverlayTypeClass> {
    WaterCrate_34_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_WATER_CRATE,
                c"WWCRATE".as_ptr(),
                177,
                LandType_LAND_WATER,
                0,
                0,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static WaterCrate_34: std::sync::OnceLock<WaterCrate_34_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WaterCrate_34_get() -> &'static OverlayTypeClass {
    &WaterCrate_34.get_or_init(|| unsafe { __static_init_WaterCrate_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WaterCrate_34_get_mut() -> &'static mut OverlayTypeClass {
    let cell = WaterCrate_34.get_or_init(|| unsafe { __static_init_WaterCrate_34() });
    &mut (*(cell as *const WaterCrate_34_SyncCell<OverlayTypeClass> as *mut WaterCrate_34_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SteelCrate_35_SyncCell<T>(T);
impl<T> std::ops::Deref for SteelCrate_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SteelCrate_35_SyncCell<T> {}
unsafe impl<T> Send for SteelCrate_35_SyncCell<T> {}

unsafe fn __static_init_SteelCrate_35() -> SteelCrate_35_SyncCell<OverlayTypeClass> {
    SteelCrate_35_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_STEEL_CRATE,
                c"SCRATE".as_ptr(),
                175,
                LandType_LAND_CLEAR,
                0,
                0,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static SteelCrate_35: std::sync::OnceLock<SteelCrate_35_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SteelCrate_35_get() -> &'static OverlayTypeClass {
    &SteelCrate_35.get_or_init(|| unsafe { __static_init_SteelCrate_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SteelCrate_35_get_mut() -> &'static mut OverlayTypeClass {
    let cell = SteelCrate_35.get_or_init(|| unsafe { __static_init_SteelCrate_35() });
    &mut (*(cell as *const SteelCrate_35_SyncCell<OverlayTypeClass> as *mut SteelCrate_35_SyncCell<OverlayTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _simple_37_SyncCell<T>(T);
impl<T> std::ops::Deref for _simple_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _simple_37_SyncCell<T> {}
unsafe impl<T> Send for _simple_37_SyncCell<T> {}

unsafe fn __static_init__simple_37() -> _simple_37_SyncCell<[i16; 2]> {
    _simple_37_SyncCell(unsafe {  [0_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _simple_37: std::sync::OnceLock<_simple_37_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _simple_37_get() -> &'static [i16; 2] {
    &_simple_37.get_or_init(|| unsafe { __static_init__simple_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _simple_37_get_mut() -> &'static mut [i16; 2] {
    let cell = _simple_37.get_or_init(|| unsafe { __static_init__simple_37() });
    &mut (*(cell as *const _simple_37_SyncCell<[i16; 2]> as *mut _simple_37_SyncCell<[i16; 2]>)).0
}

impl OverlayClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut type_: OverlayType,
        mut pos: i16,
        mut house: HousesType,
    ) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Cell).write(pos);
        (*Record_41_get_mut())
            .OverlayConstructed
            .postfix_inc();
        (*Record_41_get_mut()).OverlayType = (type_ as i32);
        (*Record_41_get_mut()).OverlayCell = (pos as i32);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Record_41_SyncCell<T>(T);
impl<T> std::ops::Deref for Record_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Record_41_SyncCell<T> {}
unsafe impl<T> Send for Record_41_SyncCell<T> {}

unsafe fn __static_init_Record_41() -> Record_41_SyncCell<CNC_Overlay_Record> {
    Record_41_SyncCell(unsafe {  <CNC_Overlay_Record>::default() 
    })
}

/// The static, initialised exactly once.
pub static Record_41: std::sync::OnceLock<Record_41_SyncCell<CNC_Overlay_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Record_41_get() -> &'static CNC_Overlay_Record {
    &Record_41.get_or_init(|| unsafe { __static_init_Record_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Record_41_get_mut() -> &'static mut CNC_Overlay_Record {
    let cell = Record_41.get_or_init(|| unsafe { __static_init_Record_41() });
    &mut (*(cell as *const Record_41_SyncCell<CNC_Overlay_Record> as *mut Record_41_SyncCell<CNC_Overlay_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Radar_Data_42_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Radar_Data_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Radar_Data_42_SyncCell<T> {}
unsafe impl<T> Send for CNC_Radar_Data_42_SyncCell<T> {}

unsafe fn __static_init_CNC_Radar_Data_42() -> CNC_Radar_Data_42_SyncCell<[u8; 64]> {
    CNC_Radar_Data_42_SyncCell(unsafe {  [0_u8; 64] 
    })
}

/// The static, initialised exactly once.
pub static CNC_Radar_Data_42: std::sync::OnceLock<CNC_Radar_Data_42_SyncCell<[u8; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Radar_Data_42_get() -> &'static [u8; 64] {
    &CNC_Radar_Data_42.get_or_init(|| unsafe { __static_init_CNC_Radar_Data_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Radar_Data_42_get_mut() -> &'static mut [u8; 64] {
    let cell = CNC_Radar_Data_42.get_or_init(|| unsafe { __static_init_CNC_Radar_Data_42() });
    &mut (*(cell as *const CNC_Radar_Data_42_SyncCell<[u8; 64]> as *mut CNC_Radar_Data_42_SyncCell<[u8; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theaters_1_SyncCell<T>(T);
impl<T> std::ops::Deref for Theaters_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theaters_1_SyncCell<T> {}
unsafe impl<T> Send for Theaters_1_SyncCell<T> {}

unsafe fn __static_init_Theaters_1() -> Theaters_1_SyncCell<[TheaterDataType; 3]> {
    Theaters_1_SyncCell(unsafe { 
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
pub static Theaters_1: std::sync::OnceLock<Theaters_1_SyncCell<[TheaterDataType; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_1_get() -> &'static [TheaterDataType; 3] {
    &Theaters_1.get_or_init(|| unsafe { __static_init_Theaters_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_1_get_mut() -> &'static mut [TheaterDataType; 3] {
    let cell = Theaters_1.get_or_init(|| unsafe { __static_init_Theaters_1() });
    &mut (*(cell as *const Theaters_1_SyncCell<[TheaterDataType; 3]> as *mut Theaters_1_SyncCell<[TheaterDataType; 3]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_7_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_7_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_7_SyncCell<T> {}

unsafe fn __static_init_LastTheater_7() -> LastTheater_7_SyncCell<TheaterType> {
    LastTheater_7_SyncCell(unsafe {  TheaterType_THEATER_NONE 
    })
}

/// The static, initialised exactly once.
pub static LastTheater_7: std::sync::OnceLock<LastTheater_7_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_7_get() -> &'static TheaterType {
    &LastTheater_7.get_or_init(|| unsafe { __static_init_LastTheater_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_7_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_7.get_or_init(|| unsafe { __static_init_LastTheater_7() });
    &mut (*(cell as *const LastTheater_7_SyncCell<TheaterType> as *mut LastTheater_7_SyncCell<TheaterType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsTheaterShape_8_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTheaterShape_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTheaterShape_8_SyncCell<T> {}
unsafe impl<T> Send for IsTheaterShape_8_SyncCell<T> {}

unsafe fn __static_init_IsTheaterShape_8() -> IsTheaterShape_8_SyncCell<bool> {
    IsTheaterShape_8_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsTheaterShape_8: std::sync::OnceLock<IsTheaterShape_8_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_8_get() -> &'static bool {
    &IsTheaterShape_8.get_or_init(|| unsafe { __static_init_IsTheaterShape_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_8_get_mut() -> &'static mut bool {
    let cell = IsTheaterShape_8.get_or_init(|| unsafe { __static_init_IsTheaterShape_8() });
    &mut (*(cell as *const IsTheaterShape_8_SyncCell<bool> as *mut IsTheaterShape_8_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_9_SyncCell<T> {}
unsafe impl<T> Send for Map_9_SyncCell<T> {}

unsafe fn __static_init_Map_9() -> Map_9_SyncCell<MapClass> {
    Map_9_SyncCell(unsafe { 
    {
        let mut __v: MapClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_9: std::sync::OnceLock<Map_9_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_9_get() -> &'static MapClass {
    &Map_9.get_or_init(|| unsafe { __static_init_Map_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_9_get_mut() -> &'static mut MapClass {
    let cell = Map_9.get_or_init(|| unsafe { __static_init_Map_9() });
    &mut (*(cell as *const Map_9_SyncCell<MapClass> as *mut Map_9_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlayTypes_4_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlayTypes_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlayTypes_4_SyncCell<T> {}
unsafe impl<T> Send for OverlayTypes_4_SyncCell<T> {}

unsafe fn __static_init_OverlayTypes_4() -> OverlayTypes_4_SyncCell<TFixedIHeapClass> {
    OverlayTypes_4_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static OverlayTypes_4: std::sync::OnceLock<OverlayTypes_4_SyncCell<TFixedIHeapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypes_4_get() -> &'static TFixedIHeapClass {
    &OverlayTypes_4.get_or_init(|| unsafe { __static_init_OverlayTypes_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlayTypes_4_get_mut() -> &'static mut TFixedIHeapClass {
    let cell = OverlayTypes_4.get_or_init(|| unsafe { __static_init_OverlayTypes_4() });
    &mut (*(cell as *const OverlayTypes_4_SyncCell<TFixedIHeapClass> as *mut OverlayTypes_4_SyncCell<TFixedIHeapClass>)).0
}
pub unsafe fn CNC_Overlay_Record_Get_43() -> *const CNC_Overlay_Record {
    return (&raw mut (*Record_41_get_mut())
        as *mut CNC_Overlay_Record)
        .cast_const();
}
pub unsafe fn CNC_Overlay_Record_Reset_44() {
    {
        let mut byte_0 = ((&raw mut (*Record_41_get_mut())
            as *mut CNC_Overlay_Record) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_Overlay_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Record_41_get_mut())
            as *mut CNC_Overlay_Record) as *mut c_void)
    };
}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        (*Record_41_get_mut())
            .RetrieveCalls
            .postfix_inc();
        if !(filename).is_null() {
            (unsafe {
                let ___dest: *mut c_char =
                    (*Record_41_get_mut())
                        .RetrieveName
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize);
                cnc_strncpy(___dest, filename, ___n)
            });
            (*Record_41_get_mut()).RetrieveName
                [((::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize))] =
                (0 as c_char);
            if (((*Record_41_get_mut()).RetrieveCalls) <= (32))
            {
                (unsafe {
                    let ___dest: *mut c_char =
                        (*Record_41_get_mut()).RetrieveNames
                            [(((*Record_41_get_mut())
                                .RetrieveCalls)
                                - (1)) as usize]
                            .as_mut_ptr();
                    let ___n: usize = (::std::mem::size_of::<[c_char; 128]>() as usize)
                        .wrapping_sub(1_usize);
                    cnc_strncpy(___dest, filename, ___n)
                });
                (*Record_41_get_mut()).RetrieveNames
                    [(((*Record_41_get_mut()).RetrieveCalls)
                        - (1)) as usize][((::std::mem::size_of::<[c_char; 128]>(
                ) as usize)
                    .wrapping_sub(1_usize))] = (0 as c_char);
            }
        }
        return ((*CNC_Radar_Data_42_get_mut()).as_mut_ptr()
            as *const c_void);
    }
}
pub unsafe fn Get_Radar_Icon_40(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut frames: i32,
    mut zoomfactor: i32,
) -> *const c_void {
    (*Record_41_get_mut())
        .RadarIconCalls
        .postfix_inc();
    (*Record_41_get_mut()).RadarShape =
        ((shapefile as usize) as i32);
    (*Record_41_get_mut()).RadarFrame = shapenum;
    (*Record_41_get_mut()).RadarFrames = frames;
    (*Record_41_get_mut()).RadarZoom = zoomfactor;
    return std::ptr::null();
}
pub unsafe fn CC_Draw_Shape_38(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: ShapeFlags_Type,
    mut fadingdata: *const c_void,
    mut ghostdata: *const c_void,
) {
    (*Record_41_get_mut())
        .DrawCalls
        .postfix_inc();
    (*Record_41_get_mut()).DrawShape =
        ((shapefile as usize) as i32);
    (*Record_41_get_mut()).DrawFrame = shapenum;
    (*Record_41_get_mut()).DrawX = x;
    (*Record_41_get_mut()).DrawY = y;
    (*Record_41_get_mut()).DrawFlags = (flags as i32);
}
pub unsafe fn _makepath_39(
    mut buffer: *mut c_char,
    mut drive: *const c_char,
    mut dir: *const c_char,
    mut fname: *const c_char,
    mut ext: *const c_char,
) {
    let mut p: *mut c_char = buffer;
    if (!(drive).is_null()) && ((*drive) != 0) {
        'loop_: while ((*drive) != 0) {
            (*p.postfix_inc()) = (*drive.postfix_inc());
        }
        (*p.postfix_inc()) = (':' as c_char);
    }
    if (!(dir).is_null()) && ((*dir) != 0) {
        'loop_: while ((*dir) != 0) {
            (*p.postfix_inc()) = (*dir.postfix_inc());
        }
        (*p.postfix_inc()) = ('\\' as c_char);
    }
    if !(fname).is_null() {
        'loop_: while ((*fname) != 0) {
            (*p.postfix_inc()) = (*fname.postfix_inc());
        }
    }
    if !(ext).is_null() {
        'loop_: while ((*ext) != 0) {
            (*p.postfix_inc()) = (*ext.postfix_inc());
        }
    }
    (*p) = (0 as c_char);
}
pub unsafe fn stricmp_36(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
pub unsafe fn CNC_Overlay_Heap_Alloc_5() {
    (*Record_41_get_mut())
        .HeapAllocCalls
        .postfix_inc();
}
pub unsafe fn CNC_Overlay_Heap_Free_6() {
    (*Record_41_get_mut())
        .HeapFreeCalls
        .postfix_inc();
}
#[derive(Clone, Copy, Default)]
pub struct Rect;
#[derive(Clone, Copy, Default)]
pub struct HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    let _ = Sandbag_11_get();
    let _ = Cyclone_12_get();
    let _ = Brick_13_get();
    let _ = Barbwire_14_get();
    let _ = Wood_15_get();
    let _ = Fence_16_get();
    let _ = Gold1_17_get();
    let _ = Gold2_18_get();
    let _ = Gold3_19_get();
    let _ = Gold4_20_get();
    let _ = Gems1_21_get();
    let _ = Gems2_22_get();
    let _ = Gems3_23_get();
    let _ = Gems4_24_get();
    let _ = V12_25_get();
    let _ = V13_26_get();
    let _ = V14_27_get();
    let _ = V15_28_get();
    let _ = V16_29_get();
    let _ = V17_30_get();
    let _ = V18_31_get();
    let _ = FlagSpot_32_get();
    let _ = WoodCrate_33_get();
    let _ = WaterCrate_34_get();
    let _ = SteelCrate_35_get();
    let _ = Record_41_get();
    let _ = CNC_Radar_Data_42_get();
    let _ = Theaters_1_get();
    let _ = LastTheater_7_get();
    let _ = IsTheaterShape_8_get();
    let _ = Map_9_get();
    let _ = OverlayTypes_4_get();
}
