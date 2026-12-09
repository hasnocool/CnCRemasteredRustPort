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
pub type OverlayType = c_char;
pub const OverlayType_OVERLAY_NONE: OverlayType = -1;
pub const OverlayType_OVERLAY_CONCRETE: OverlayType = 0;
pub const OverlayType_OVERLAY_SANDBAG_WALL: OverlayType = 1;
pub const OverlayType_OVERLAY_CYCLONE_WALL: OverlayType = 2;
pub const OverlayType_OVERLAY_BRICK_WALL: OverlayType = 3;
pub const OverlayType_OVERLAY_BARBWIRE_WALL: OverlayType = 4;
pub const OverlayType_OVERLAY_WOOD_WALL: OverlayType = 5;
pub const OverlayType_OVERLAY_TIBERIUM1: OverlayType = 6;
pub const OverlayType_OVERLAY_TIBERIUM2: OverlayType = 7;
pub const OverlayType_OVERLAY_TIBERIUM3: OverlayType = 8;
pub const OverlayType_OVERLAY_TIBERIUM4: OverlayType = 9;
pub const OverlayType_OVERLAY_TIBERIUM5: OverlayType = 10;
pub const OverlayType_OVERLAY_TIBERIUM6: OverlayType = 11;
pub const OverlayType_OVERLAY_TIBERIUM7: OverlayType = 12;
pub const OverlayType_OVERLAY_TIBERIUM8: OverlayType = 13;
pub const OverlayType_OVERLAY_TIBERIUM9: OverlayType = 14;
pub const OverlayType_OVERLAY_TIBERIUM10: OverlayType = 15;
pub const OverlayType_OVERLAY_TIBERIUM11: OverlayType = 16;
pub const OverlayType_OVERLAY_TIBERIUM12: OverlayType = 17;
pub const OverlayType_OVERLAY_ROAD: OverlayType = 18;
pub const OverlayType_OVERLAY_SQUISH: OverlayType = 19;
pub const OverlayType_OVERLAY_V12: OverlayType = 20;
pub const OverlayType_OVERLAY_V13: OverlayType = 21;
pub const OverlayType_OVERLAY_V14: OverlayType = 22;
pub const OverlayType_OVERLAY_V15: OverlayType = 23;
pub const OverlayType_OVERLAY_V16: OverlayType = 24;
pub const OverlayType_OVERLAY_V17: OverlayType = 25;
pub const OverlayType_OVERLAY_V18: OverlayType = 26;
pub const OverlayType_OVERLAY_FLAG_SPOT: OverlayType = 27;
pub const OverlayType_OVERLAY_WOOD_CRATE: OverlayType = 28;
pub const OverlayType_OVERLAY_STEEL_CRATE: OverlayType = 29;
pub const OverlayType_OVERLAY_COUNT: OverlayType = 30;
pub const OverlayType_OVERLAY_FIRST: OverlayType = 0;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub type LandType = u8;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_COUNT: LandType = 7;
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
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
    pub IniName: [c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct(this: *mut Self, mut name: i32, mut ini: *const c_char) {
        (&raw mut (*this).IniName).write([(0 as c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
        (*this).Name = name;
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 9]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
    pub unsafe fn Name_Of(this: *const Self) -> *const c_char {
        return ((*this).IniName).as_ptr();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectTypeClass {
    // `TYPE.H:232-270`, the flattened `AbstractTypeClass` prefix.

    pub IniName: [c_char; 9],
    pub Name: i32,
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut is_sentient: bool,
        mut is_flammable: bool,
        mut is_crushable: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut name: i32,
        mut ini: *const c_char,
        mut armor: ArmorType,
        mut strength: u16,
    ) {
        AbstractTypeClass::construct(this.cast(), name, ini);

        (&raw mut (*this).IsCrushable).write(0_u32);
        (&raw mut (*this).IsStealthy).write(0_u32);
        (&raw mut (*this).IsSelectable).write(0_u32);
        (&raw mut (*this).IsLegalTarget).write(0_u32);
        (&raw mut (*this).IsInsignificant).write(0_u32);
        (&raw mut (*this).IsImmune).write(0_u32);
        (&raw mut (*this).IsFlammable).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).Armor).write(0_u8);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
        (*this).IsSentient = (is_sentient as u32);
        (*this).IsFlammable = (is_flammable as u32);
        (*this).IsCrushable = (is_crushable as u32);
        (*this).IsStealthy = (is_stealthy as u32);
        (*this).IsSelectable = (is_selectable as u32);
        (*this).IsLegalTarget = (is_legal_target as u32);
        (*this).IsInsignificant = (is_insignificant as u32);
        (*this).IsImmune = (is_immune as u32);
        (*this).Armor = armor;
        (*this).MaxStrength = strength;
        (*this).ImageData = std::ptr::null();
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return ((*this).ImageData);
    }
    pub unsafe fn Get_Radar_Data(this: *const Self) -> *const c_void {
        return ((*this).RadarIcon);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayTypeClass {
    // `TYPE.H:232-365`, the flattened base prefix.

    pub IniName: [c_char; 9],
    pub Name: i32,
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const c_void,
    pub RadarIcon: *const c_void,
    pub Type: OverlayType,
    pub FullName: i32,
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
            false,
            false,
            iscrushable,
            true,
            false,
            istarget,
            true,
            false,
            fullname,
            ininame,
            ArmorType_ARMOR_NONE,
            0,
        );

        (&raw mut (*this).Type).write((0 as c_char));
        (&raw mut (*this).FullName).write(0_i32);
        (&raw mut (*this).Land).write(0_u8);
        (&raw mut (*this).DamageLevels).write(0_i32);
        (&raw mut (*this).DamagePoints).write(0_i32);
        (&raw mut (*this).IsTheater).write(0_u32);
        (&raw mut (*this).IsWall).write(0_u32);
        (&raw mut (*this).IsHigh).write(0_u32);
        (&raw mut (*this).IsTiberium).write(0_u32);
        (&raw mut (*this).IsWooden).write(0_u32);
        (&raw mut (*this).IsCrate).write(0_u32);
        (&raw mut (*this).IsRadarVisible).write(0_u32);
        (*this).IsRadarVisible = (isradarvisible as u32);
        (*this).IsCrate = (iscrate as u32);
        (*this).IsWooden = (iswooden as u32);
        (*this).IsHigh = (high as u32);
        (*this).IsTheater = (theater as u32);
        (*this).IsTiberium = (istiberium as u32);
        (*this).Type = iconset;
        (*this).Land = ground;
        (*this).IsWall = (walltype as u32);
        (*this).DamageLevels = damagelevels;
        (*this).DamagePoints = damagepoints;
    }
pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &(*(*Pointers_3_get_mut())[(type_) as usize]);
    }
pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return (((coord as i64) & (4278255360_i64)) as u32);
    }
pub unsafe fn One_Time() {}
pub unsafe fn From_Name(mut name: *const c_char) -> OverlayType {
        if !(name).is_null() {
            {
                let mut index: OverlayType = OverlayType_OVERLAY_FIRST;
                'loop_: while ((index as i32) < (OverlayType_OVERLAY_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_37(
                                (*(unsafe { OverlayTypeClass::As_Reference(index) }))
                                    .IniName
                                    .as_ptr(),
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
        return ((*_simple_38_get_mut()).as_mut_ptr())
            .cast_const();
    }
pub unsafe fn Radar_Icon(this: *const Self, mut data: i32) -> *mut u8 {
        let mut icon: *mut u8 = ((unsafe { ObjectTypeClass::Get_Radar_Data(this.cast()) }) as *mut u8);
        icon = (icon).wrapping_add((((data) * (9)) + (2)) as usize);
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
        (unsafe {
            let _x: i32 = ((((*Map_6_get_mut()).TacPixelX)
                + (x))
                + ((24) >> (1)));
            let _y: i32 = ((((*Map_6_get_mut()).TacPixelY)
                + (y))
                + ((24) >> (1)));
            let _ghostdata: *const c_void =
                ((*Map_6_get_mut())
                    .UnitShadow
                    .as_mut_ptr() as *const c_void);
            CC_Draw_Shape_39(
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
    }
pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*LastTheater_4_get_mut()) as i32))
        {
            {
                let mut index: OverlayType = OverlayType_OVERLAY_FIRST;
                'loop_: while ((index as i32) < (OverlayType_OVERLAY_COUNT as i32)) {
                    'for_body: {
                        let overlay: *const OverlayTypeClass =
                            (unsafe { OverlayTypeClass::As_Reference(index) });
                        let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                        if ((*overlay).IsTheater != 0) {
                            (unsafe {
                                _makepath_40(
                                    fullname.as_mut_ptr(),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                    (*overlay).IniName.as_ptr(),
                                    (*Theaters_1_get_mut())
                                        [(theater) as usize]
                                        .Suffix
                                        .as_ptr(),
                                )
                            });
                        } else {
                            (unsafe {
                                _makepath_40(
                                    fullname.as_mut_ptr(),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                    (*overlay).IniName.as_ptr(),
                                    c".SHP".as_ptr(),
                                )
                            });
                        }
                        (*(&raw const (*overlay).ImageData).cast_mut()) = (unsafe {
                            MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const())
                        });
                        (*IsTheaterShape_5_get_mut()) =
                            ((*overlay).IsTheater != 0);
                        if !((*overlay).RadarIcon).is_null() {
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
                        (*(&raw const (*overlay).RadarIcon).cast_mut()) = (unsafe {
                            Get_Radar_Icon_41(
                                (unsafe { ObjectTypeClass::Get_Image_Data((&raw const (*overlay)).cast()) }),
                                0,
                                -1_i32,
                                3,
                            )
                        });
                        (*IsTheaterShape_5_get_mut()) = false;
                    }
                    index = (((index as i32) + (1)) as OverlayType);
                }
            }
        }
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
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
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Road_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Road_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Road_7_SyncCell<T> {}
unsafe impl<T> Send for Road_7_SyncCell<T> {}

unsafe fn __static_init_Road_7() -> Road_7_SyncCell<OverlayTypeClass> {
    Road_7_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_ROAD,
                c"ROAD".as_ptr(),
                163,
                LandType_LAND_ROAD,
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
pub static Road_7: std::sync::OnceLock<Road_7_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Road_7_get() -> &'static OverlayTypeClass {
    &Road_7.get_or_init(|| unsafe { __static_init_Road_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Road_7_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Road_7.get_or_init(|| unsafe { __static_init_Road_7() });
    &mut (*(cell as *const Road_7_SyncCell<OverlayTypeClass> as *mut Road_7_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Concrete_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Concrete_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Concrete_8_SyncCell<T> {}
unsafe impl<T> Send for Concrete_8_SyncCell<T> {}

unsafe fn __static_init_Concrete_8() -> Concrete_8_SyncCell<OverlayTypeClass> {
    Concrete_8_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_CONCRETE,
                c"CONC".as_ptr(),
                163,
                LandType_LAND_ROAD,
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
pub static Concrete_8: std::sync::OnceLock<Concrete_8_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Concrete_8_get() -> &'static OverlayTypeClass {
    &Concrete_8.get_or_init(|| unsafe { __static_init_Concrete_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Concrete_8_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Concrete_8.get_or_init(|| unsafe { __static_init_Concrete_8() });
    &mut (*(cell as *const Concrete_8_SyncCell<OverlayTypeClass> as *mut Concrete_8_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Sandbag_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Sandbag_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Sandbag_9_SyncCell<T> {}
unsafe impl<T> Send for Sandbag_9_SyncCell<T> {}

unsafe fn __static_init_Sandbag_9() -> Sandbag_9_SyncCell<OverlayTypeClass> {
    Sandbag_9_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_SANDBAG_WALL,
                c"SBAG".as_ptr(),
                166,
                LandType_LAND_WALL,
                1,
                20,
                true,
                false,
                true,
                false,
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
pub static Sandbag_9: std::sync::OnceLock<Sandbag_9_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Sandbag_9_get() -> &'static OverlayTypeClass {
    &Sandbag_9.get_or_init(|| unsafe { __static_init_Sandbag_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Sandbag_9_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Sandbag_9.get_or_init(|| unsafe { __static_init_Sandbag_9() });
    &mut (*(cell as *const Sandbag_9_SyncCell<OverlayTypeClass> as *mut Sandbag_9_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Cyclone_10_SyncCell<T>(T);
impl<T> std::ops::Deref for Cyclone_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Cyclone_10_SyncCell<T> {}
unsafe impl<T> Send for Cyclone_10_SyncCell<T> {}

unsafe fn __static_init_Cyclone_10() -> Cyclone_10_SyncCell<OverlayTypeClass> {
    Cyclone_10_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_CYCLONE_WALL,
                c"CYCL".as_ptr(),
                167,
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
pub static Cyclone_10: std::sync::OnceLock<Cyclone_10_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Cyclone_10_get() -> &'static OverlayTypeClass {
    &Cyclone_10.get_or_init(|| unsafe { __static_init_Cyclone_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Cyclone_10_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Cyclone_10.get_or_init(|| unsafe { __static_init_Cyclone_10() });
    &mut (*(cell as *const Cyclone_10_SyncCell<OverlayTypeClass> as *mut Cyclone_10_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Brick_11_SyncCell<T>(T);
impl<T> std::ops::Deref for Brick_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Brick_11_SyncCell<T> {}
unsafe impl<T> Send for Brick_11_SyncCell<T> {}

unsafe fn __static_init_Brick_11() -> Brick_11_SyncCell<OverlayTypeClass> {
    Brick_11_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_BRICK_WALL,
                c"BRIK".as_ptr(),
                168,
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
pub static Brick_11: std::sync::OnceLock<Brick_11_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Brick_11_get() -> &'static OverlayTypeClass {
    &Brick_11.get_or_init(|| unsafe { __static_init_Brick_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Brick_11_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Brick_11.get_or_init(|| unsafe { __static_init_Brick_11() });
    &mut (*(cell as *const Brick_11_SyncCell<OverlayTypeClass> as *mut Brick_11_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Barbwire_12_SyncCell<T>(T);
impl<T> std::ops::Deref for Barbwire_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Barbwire_12_SyncCell<T> {}
unsafe impl<T> Send for Barbwire_12_SyncCell<T> {}

unsafe fn __static_init_Barbwire_12() -> Barbwire_12_SyncCell<OverlayTypeClass> {
    Barbwire_12_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_BARBWIRE_WALL,
                c"BARB".as_ptr(),
                169,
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
pub static Barbwire_12: std::sync::OnceLock<Barbwire_12_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Barbwire_12_get() -> &'static OverlayTypeClass {
    &Barbwire_12.get_or_init(|| unsafe { __static_init_Barbwire_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Barbwire_12_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Barbwire_12.get_or_init(|| unsafe { __static_init_Barbwire_12() });
    &mut (*(cell as *const Barbwire_12_SyncCell<OverlayTypeClass> as *mut Barbwire_12_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Wood_13_SyncCell<T>(T);
impl<T> std::ops::Deref for Wood_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Wood_13_SyncCell<T> {}
unsafe impl<T> Send for Wood_13_SyncCell<T> {}

unsafe fn __static_init_Wood_13() -> Wood_13_SyncCell<OverlayTypeClass> {
    Wood_13_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_WOOD_WALL,
                c"WOOD".as_ptr(),
                170,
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
pub static Wood_13: std::sync::OnceLock<Wood_13_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Wood_13_get() -> &'static OverlayTypeClass {
    &Wood_13.get_or_init(|| unsafe { __static_init_Wood_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Wood_13_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Wood_13.get_or_init(|| unsafe { __static_init_Wood_13() });
    &mut (*(cell as *const Wood_13_SyncCell<OverlayTypeClass> as *mut Wood_13_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tiberium1_14_SyncCell<T>(T);
impl<T> std::ops::Deref for Tiberium1_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tiberium1_14_SyncCell<T> {}
unsafe impl<T> Send for Tiberium1_14_SyncCell<T> {}

unsafe fn __static_init_Tiberium1_14() -> Tiberium1_14_SyncCell<OverlayTypeClass> {
    Tiberium1_14_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_TIBERIUM1,
                c"TI1".as_ptr(),
                66,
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
pub static Tiberium1_14: std::sync::OnceLock<Tiberium1_14_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tiberium1_14_get() -> &'static OverlayTypeClass {
    &Tiberium1_14.get_or_init(|| unsafe { __static_init_Tiberium1_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tiberium1_14_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Tiberium1_14.get_or_init(|| unsafe { __static_init_Tiberium1_14() });
    &mut (*(cell as *const Tiberium1_14_SyncCell<OverlayTypeClass> as *mut Tiberium1_14_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tiberium2_15_SyncCell<T>(T);
impl<T> std::ops::Deref for Tiberium2_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tiberium2_15_SyncCell<T> {}
unsafe impl<T> Send for Tiberium2_15_SyncCell<T> {}

unsafe fn __static_init_Tiberium2_15() -> Tiberium2_15_SyncCell<OverlayTypeClass> {
    Tiberium2_15_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_TIBERIUM2,
                c"TI2".as_ptr(),
                66,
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
pub static Tiberium2_15: std::sync::OnceLock<Tiberium2_15_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tiberium2_15_get() -> &'static OverlayTypeClass {
    &Tiberium2_15.get_or_init(|| unsafe { __static_init_Tiberium2_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tiberium2_15_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Tiberium2_15.get_or_init(|| unsafe { __static_init_Tiberium2_15() });
    &mut (*(cell as *const Tiberium2_15_SyncCell<OverlayTypeClass> as *mut Tiberium2_15_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tiberium3_16_SyncCell<T>(T);
impl<T> std::ops::Deref for Tiberium3_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tiberium3_16_SyncCell<T> {}
unsafe impl<T> Send for Tiberium3_16_SyncCell<T> {}

unsafe fn __static_init_Tiberium3_16() -> Tiberium3_16_SyncCell<OverlayTypeClass> {
    Tiberium3_16_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_TIBERIUM3,
                c"TI3".as_ptr(),
                66,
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
pub static Tiberium3_16: std::sync::OnceLock<Tiberium3_16_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tiberium3_16_get() -> &'static OverlayTypeClass {
    &Tiberium3_16.get_or_init(|| unsafe { __static_init_Tiberium3_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tiberium3_16_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Tiberium3_16.get_or_init(|| unsafe { __static_init_Tiberium3_16() });
    &mut (*(cell as *const Tiberium3_16_SyncCell<OverlayTypeClass> as *mut Tiberium3_16_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tiberium4_17_SyncCell<T>(T);
impl<T> std::ops::Deref for Tiberium4_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tiberium4_17_SyncCell<T> {}
unsafe impl<T> Send for Tiberium4_17_SyncCell<T> {}

unsafe fn __static_init_Tiberium4_17() -> Tiberium4_17_SyncCell<OverlayTypeClass> {
    Tiberium4_17_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_TIBERIUM4,
                c"TI4".as_ptr(),
                66,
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
pub static Tiberium4_17: std::sync::OnceLock<Tiberium4_17_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tiberium4_17_get() -> &'static OverlayTypeClass {
    &Tiberium4_17.get_or_init(|| unsafe { __static_init_Tiberium4_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tiberium4_17_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Tiberium4_17.get_or_init(|| unsafe { __static_init_Tiberium4_17() });
    &mut (*(cell as *const Tiberium4_17_SyncCell<OverlayTypeClass> as *mut Tiberium4_17_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tiberium5_18_SyncCell<T>(T);
impl<T> std::ops::Deref for Tiberium5_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tiberium5_18_SyncCell<T> {}
unsafe impl<T> Send for Tiberium5_18_SyncCell<T> {}

unsafe fn __static_init_Tiberium5_18() -> Tiberium5_18_SyncCell<OverlayTypeClass> {
    Tiberium5_18_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_TIBERIUM5,
                c"TI5".as_ptr(),
                66,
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
pub static Tiberium5_18: std::sync::OnceLock<Tiberium5_18_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tiberium5_18_get() -> &'static OverlayTypeClass {
    &Tiberium5_18.get_or_init(|| unsafe { __static_init_Tiberium5_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tiberium5_18_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Tiberium5_18.get_or_init(|| unsafe { __static_init_Tiberium5_18() });
    &mut (*(cell as *const Tiberium5_18_SyncCell<OverlayTypeClass> as *mut Tiberium5_18_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tiberium6_19_SyncCell<T>(T);
impl<T> std::ops::Deref for Tiberium6_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tiberium6_19_SyncCell<T> {}
unsafe impl<T> Send for Tiberium6_19_SyncCell<T> {}

unsafe fn __static_init_Tiberium6_19() -> Tiberium6_19_SyncCell<OverlayTypeClass> {
    Tiberium6_19_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_TIBERIUM6,
                c"TI6".as_ptr(),
                66,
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
pub static Tiberium6_19: std::sync::OnceLock<Tiberium6_19_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tiberium6_19_get() -> &'static OverlayTypeClass {
    &Tiberium6_19.get_or_init(|| unsafe { __static_init_Tiberium6_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tiberium6_19_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Tiberium6_19.get_or_init(|| unsafe { __static_init_Tiberium6_19() });
    &mut (*(cell as *const Tiberium6_19_SyncCell<OverlayTypeClass> as *mut Tiberium6_19_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tiberium7_20_SyncCell<T>(T);
impl<T> std::ops::Deref for Tiberium7_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tiberium7_20_SyncCell<T> {}
unsafe impl<T> Send for Tiberium7_20_SyncCell<T> {}

unsafe fn __static_init_Tiberium7_20() -> Tiberium7_20_SyncCell<OverlayTypeClass> {
    Tiberium7_20_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_TIBERIUM7,
                c"TI7".as_ptr(),
                66,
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
pub static Tiberium7_20: std::sync::OnceLock<Tiberium7_20_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tiberium7_20_get() -> &'static OverlayTypeClass {
    &Tiberium7_20.get_or_init(|| unsafe { __static_init_Tiberium7_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tiberium7_20_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Tiberium7_20.get_or_init(|| unsafe { __static_init_Tiberium7_20() });
    &mut (*(cell as *const Tiberium7_20_SyncCell<OverlayTypeClass> as *mut Tiberium7_20_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tiberium8_21_SyncCell<T>(T);
impl<T> std::ops::Deref for Tiberium8_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tiberium8_21_SyncCell<T> {}
unsafe impl<T> Send for Tiberium8_21_SyncCell<T> {}

unsafe fn __static_init_Tiberium8_21() -> Tiberium8_21_SyncCell<OverlayTypeClass> {
    Tiberium8_21_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_TIBERIUM8,
                c"TI8".as_ptr(),
                66,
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
pub static Tiberium8_21: std::sync::OnceLock<Tiberium8_21_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tiberium8_21_get() -> &'static OverlayTypeClass {
    &Tiberium8_21.get_or_init(|| unsafe { __static_init_Tiberium8_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tiberium8_21_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Tiberium8_21.get_or_init(|| unsafe { __static_init_Tiberium8_21() });
    &mut (*(cell as *const Tiberium8_21_SyncCell<OverlayTypeClass> as *mut Tiberium8_21_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tiberium9_22_SyncCell<T>(T);
impl<T> std::ops::Deref for Tiberium9_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tiberium9_22_SyncCell<T> {}
unsafe impl<T> Send for Tiberium9_22_SyncCell<T> {}

unsafe fn __static_init_Tiberium9_22() -> Tiberium9_22_SyncCell<OverlayTypeClass> {
    Tiberium9_22_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_TIBERIUM9,
                c"TI9".as_ptr(),
                66,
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
pub static Tiberium9_22: std::sync::OnceLock<Tiberium9_22_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tiberium9_22_get() -> &'static OverlayTypeClass {
    &Tiberium9_22.get_or_init(|| unsafe { __static_init_Tiberium9_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tiberium9_22_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Tiberium9_22.get_or_init(|| unsafe { __static_init_Tiberium9_22() });
    &mut (*(cell as *const Tiberium9_22_SyncCell<OverlayTypeClass> as *mut Tiberium9_22_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tiberium10_23_SyncCell<T>(T);
impl<T> std::ops::Deref for Tiberium10_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tiberium10_23_SyncCell<T> {}
unsafe impl<T> Send for Tiberium10_23_SyncCell<T> {}

unsafe fn __static_init_Tiberium10_23() -> Tiberium10_23_SyncCell<OverlayTypeClass> {
    Tiberium10_23_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_TIBERIUM10,
                c"TI10".as_ptr(),
                66,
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
pub static Tiberium10_23: std::sync::OnceLock<Tiberium10_23_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tiberium10_23_get() -> &'static OverlayTypeClass {
    &Tiberium10_23.get_or_init(|| unsafe { __static_init_Tiberium10_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tiberium10_23_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Tiberium10_23.get_or_init(|| unsafe { __static_init_Tiberium10_23() });
    &mut (*(cell as *const Tiberium10_23_SyncCell<OverlayTypeClass> as *mut Tiberium10_23_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tiberium11_24_SyncCell<T>(T);
impl<T> std::ops::Deref for Tiberium11_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tiberium11_24_SyncCell<T> {}
unsafe impl<T> Send for Tiberium11_24_SyncCell<T> {}

unsafe fn __static_init_Tiberium11_24() -> Tiberium11_24_SyncCell<OverlayTypeClass> {
    Tiberium11_24_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_TIBERIUM11,
                c"TI11".as_ptr(),
                66,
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
pub static Tiberium11_24: std::sync::OnceLock<Tiberium11_24_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tiberium11_24_get() -> &'static OverlayTypeClass {
    &Tiberium11_24.get_or_init(|| unsafe { __static_init_Tiberium11_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tiberium11_24_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Tiberium11_24.get_or_init(|| unsafe { __static_init_Tiberium11_24() });
    &mut (*(cell as *const Tiberium11_24_SyncCell<OverlayTypeClass> as *mut Tiberium11_24_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Tiberium12_25_SyncCell<T>(T);
impl<T> std::ops::Deref for Tiberium12_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Tiberium12_25_SyncCell<T> {}
unsafe impl<T> Send for Tiberium12_25_SyncCell<T> {}

unsafe fn __static_init_Tiberium12_25() -> Tiberium12_25_SyncCell<OverlayTypeClass> {
    Tiberium12_25_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_TIBERIUM12,
                c"TI12".as_ptr(),
                66,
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
pub static Tiberium12_25: std::sync::OnceLock<Tiberium12_25_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Tiberium12_25_get() -> &'static OverlayTypeClass {
    &Tiberium12_25.get_or_init(|| unsafe { __static_init_Tiberium12_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Tiberium12_25_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Tiberium12_25.get_or_init(|| unsafe { __static_init_Tiberium12_25() });
    &mut (*(cell as *const Tiberium12_25_SyncCell<OverlayTypeClass> as *mut Tiberium12_25_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Squish_26_SyncCell<T>(T);
impl<T> std::ops::Deref for Squish_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Squish_26_SyncCell<T> {}
unsafe impl<T> Send for Squish_26_SyncCell<T> {}

unsafe fn __static_init_Squish_26() -> Squish_26_SyncCell<OverlayTypeClass> {
    Squish_26_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_SQUISH,
                c"SQUISH".as_ptr(),
                69,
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
                false,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Squish_26: std::sync::OnceLock<Squish_26_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Squish_26_get() -> &'static OverlayTypeClass {
    &Squish_26.get_or_init(|| unsafe { __static_init_Squish_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Squish_26_get_mut() -> &'static mut OverlayTypeClass {
    let cell = Squish_26.get_or_init(|| unsafe { __static_init_Squish_26() });
    &mut (*(cell as *const Squish_26_SyncCell<OverlayTypeClass> as *mut Squish_26_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct V12_27_SyncCell<T>(T);
impl<T> std::ops::Deref for V12_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for V12_27_SyncCell<T> {}
unsafe impl<T> Send for V12_27_SyncCell<T> {}

unsafe fn __static_init_V12_27() -> V12_27_SyncCell<OverlayTypeClass> {
    V12_27_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_V12,
                c"V12".as_ptr(),
                129,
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
pub static V12_27: std::sync::OnceLock<V12_27_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn V12_27_get() -> &'static OverlayTypeClass {
    &V12_27.get_or_init(|| unsafe { __static_init_V12_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn V12_27_get_mut() -> &'static mut OverlayTypeClass {
    let cell = V12_27.get_or_init(|| unsafe { __static_init_V12_27() });
    &mut (*(cell as *const V12_27_SyncCell<OverlayTypeClass> as *mut V12_27_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct V13_28_SyncCell<T>(T);
impl<T> std::ops::Deref for V13_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for V13_28_SyncCell<T> {}
unsafe impl<T> Send for V13_28_SyncCell<T> {}

unsafe fn __static_init_V13_28() -> V13_28_SyncCell<OverlayTypeClass> {
    V13_28_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_V13,
                c"V13".as_ptr(),
                130,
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
pub static V13_28: std::sync::OnceLock<V13_28_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn V13_28_get() -> &'static OverlayTypeClass {
    &V13_28.get_or_init(|| unsafe { __static_init_V13_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn V13_28_get_mut() -> &'static mut OverlayTypeClass {
    let cell = V13_28.get_or_init(|| unsafe { __static_init_V13_28() });
    &mut (*(cell as *const V13_28_SyncCell<OverlayTypeClass> as *mut V13_28_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct V14_29_SyncCell<T>(T);
impl<T> std::ops::Deref for V14_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for V14_29_SyncCell<T> {}
unsafe impl<T> Send for V14_29_SyncCell<T> {}

unsafe fn __static_init_V14_29() -> V14_29_SyncCell<OverlayTypeClass> {
    V14_29_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_V14,
                c"V14".as_ptr(),
                131,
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
pub static V14_29: std::sync::OnceLock<V14_29_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn V14_29_get() -> &'static OverlayTypeClass {
    &V14_29.get_or_init(|| unsafe { __static_init_V14_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn V14_29_get_mut() -> &'static mut OverlayTypeClass {
    let cell = V14_29.get_or_init(|| unsafe { __static_init_V14_29() });
    &mut (*(cell as *const V14_29_SyncCell<OverlayTypeClass> as *mut V14_29_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct V15_30_SyncCell<T>(T);
impl<T> std::ops::Deref for V15_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for V15_30_SyncCell<T> {}
unsafe impl<T> Send for V15_30_SyncCell<T> {}

unsafe fn __static_init_V15_30() -> V15_30_SyncCell<OverlayTypeClass> {
    V15_30_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_V15,
                c"V15".as_ptr(),
                132,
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
pub static V15_30: std::sync::OnceLock<V15_30_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn V15_30_get() -> &'static OverlayTypeClass {
    &V15_30.get_or_init(|| unsafe { __static_init_V15_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn V15_30_get_mut() -> &'static mut OverlayTypeClass {
    let cell = V15_30.get_or_init(|| unsafe { __static_init_V15_30() });
    &mut (*(cell as *const V15_30_SyncCell<OverlayTypeClass> as *mut V15_30_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct V16_31_SyncCell<T>(T);
impl<T> std::ops::Deref for V16_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for V16_31_SyncCell<T> {}
unsafe impl<T> Send for V16_31_SyncCell<T> {}

unsafe fn __static_init_V16_31() -> V16_31_SyncCell<OverlayTypeClass> {
    V16_31_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_V16,
                c"V16".as_ptr(),
                133,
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
pub static V16_31: std::sync::OnceLock<V16_31_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn V16_31_get() -> &'static OverlayTypeClass {
    &V16_31.get_or_init(|| unsafe { __static_init_V16_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn V16_31_get_mut() -> &'static mut OverlayTypeClass {
    let cell = V16_31.get_or_init(|| unsafe { __static_init_V16_31() });
    &mut (*(cell as *const V16_31_SyncCell<OverlayTypeClass> as *mut V16_31_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct V17_32_SyncCell<T>(T);
impl<T> std::ops::Deref for V17_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for V17_32_SyncCell<T> {}
unsafe impl<T> Send for V17_32_SyncCell<T> {}

unsafe fn __static_init_V17_32() -> V17_32_SyncCell<OverlayTypeClass> {
    V17_32_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_V17,
                c"V17".as_ptr(),
                134,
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
pub static V17_32: std::sync::OnceLock<V17_32_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn V17_32_get() -> &'static OverlayTypeClass {
    &V17_32.get_or_init(|| unsafe { __static_init_V17_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn V17_32_get_mut() -> &'static mut OverlayTypeClass {
    let cell = V17_32.get_or_init(|| unsafe { __static_init_V17_32() });
    &mut (*(cell as *const V17_32_SyncCell<OverlayTypeClass> as *mut V17_32_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct V18_33_SyncCell<T>(T);
impl<T> std::ops::Deref for V18_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for V18_33_SyncCell<T> {}
unsafe impl<T> Send for V18_33_SyncCell<T> {}

unsafe fn __static_init_V18_33() -> V18_33_SyncCell<OverlayTypeClass> {
    V18_33_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_V18,
                c"V18".as_ptr(),
                135,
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
pub static V18_33: std::sync::OnceLock<V18_33_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn V18_33_get() -> &'static OverlayTypeClass {
    &V18_33.get_or_init(|| unsafe { __static_init_V18_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn V18_33_get_mut() -> &'static mut OverlayTypeClass {
    let cell = V18_33.get_or_init(|| unsafe { __static_init_V18_33() });
    &mut (*(cell as *const V18_33_SyncCell<OverlayTypeClass> as *mut V18_33_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FlagSpot_34_SyncCell<T>(T);
impl<T> std::ops::Deref for FlagSpot_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FlagSpot_34_SyncCell<T> {}
unsafe impl<T> Send for FlagSpot_34_SyncCell<T> {}

unsafe fn __static_init_FlagSpot_34() -> FlagSpot_34_SyncCell<OverlayTypeClass> {
    FlagSpot_34_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_FLAG_SPOT,
                c"FPLS".as_ptr(),
                240,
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
pub static FlagSpot_34: std::sync::OnceLock<FlagSpot_34_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FlagSpot_34_get() -> &'static OverlayTypeClass {
    &FlagSpot_34.get_or_init(|| unsafe { __static_init_FlagSpot_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FlagSpot_34_get_mut() -> &'static mut OverlayTypeClass {
    let cell = FlagSpot_34.get_or_init(|| unsafe { __static_init_FlagSpot_34() });
    &mut (*(cell as *const FlagSpot_34_SyncCell<OverlayTypeClass> as *mut FlagSpot_34_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WoodCrate_35_SyncCell<T>(T);
impl<T> std::ops::Deref for WoodCrate_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WoodCrate_35_SyncCell<T> {}
unsafe impl<T> Send for WoodCrate_35_SyncCell<T> {}

unsafe fn __static_init_WoodCrate_35() -> WoodCrate_35_SyncCell<OverlayTypeClass> {
    WoodCrate_35_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_WOOD_CRATE,
                c"WCRATE".as_ptr(),
                239,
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
pub static WoodCrate_35: std::sync::OnceLock<WoodCrate_35_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WoodCrate_35_get() -> &'static OverlayTypeClass {
    &WoodCrate_35.get_or_init(|| unsafe { __static_init_WoodCrate_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WoodCrate_35_get_mut() -> &'static mut OverlayTypeClass {
    let cell = WoodCrate_35.get_or_init(|| unsafe { __static_init_WoodCrate_35() });
    &mut (*(cell as *const WoodCrate_35_SyncCell<OverlayTypeClass> as *mut WoodCrate_35_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SteelCrate_36_SyncCell<T>(T);
impl<T> std::ops::Deref for SteelCrate_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SteelCrate_36_SyncCell<T> {}
unsafe impl<T> Send for SteelCrate_36_SyncCell<T> {}

unsafe fn __static_init_SteelCrate_36() -> SteelCrate_36_SyncCell<OverlayTypeClass> {
    SteelCrate_36_SyncCell(unsafe { 
        {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            OverlayTypeClass::construct(
                &raw mut __v,
                OverlayType_OVERLAY_STEEL_CRATE,
                c"SCRATE".as_ptr(),
                238,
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
pub static SteelCrate_36: std::sync::OnceLock<SteelCrate_36_SyncCell<OverlayTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SteelCrate_36_get() -> &'static OverlayTypeClass {
    &SteelCrate_36.get_or_init(|| unsafe { __static_init_SteelCrate_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SteelCrate_36_get_mut() -> &'static mut OverlayTypeClass {
    let cell = SteelCrate_36.get_or_init(|| unsafe { __static_init_SteelCrate_36() });
    &mut (*(cell as *const SteelCrate_36_SyncCell<OverlayTypeClass> as *mut SteelCrate_36_SyncCell<OverlayTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pointers_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Pointers_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pointers_3_SyncCell<T> {}
unsafe impl<T> Send for Pointers_3_SyncCell<T> {}

unsafe fn __static_init_Pointers_3() -> Pointers_3_SyncCell<[*const OverlayTypeClass; 30]> {
    Pointers_3_SyncCell(unsafe { 
        [
            (&raw const (*Concrete_8_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Sandbag_9_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Cyclone_10_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Brick_11_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Barbwire_12_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Wood_13_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Tiberium1_14_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Tiberium2_15_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Tiberium3_16_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Tiberium4_17_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Tiberium5_18_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Tiberium6_19_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Tiberium7_20_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Tiberium8_21_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Tiberium9_22_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Tiberium10_23_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Tiberium11_24_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Tiberium12_25_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Road_7_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*Squish_26_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*V12_27_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*V13_28_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*V14_29_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*V15_30_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*V16_31_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*V17_32_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*V18_33_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*FlagSpot_34_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*WoodCrate_35_get_mut())
                as *const OverlayTypeClass),
            (&raw const (*SteelCrate_36_get_mut())
                as *const OverlayTypeClass),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Pointers_3: std::sync::OnceLock<Pointers_3_SyncCell<[*const OverlayTypeClass; 30]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pointers_3_get() -> &'static [*const OverlayTypeClass; 30] {
    &Pointers_3.get_or_init(|| unsafe { __static_init_Pointers_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pointers_3_get_mut() -> &'static mut [*const OverlayTypeClass; 30] {
    let cell = Pointers_3.get_or_init(|| unsafe { __static_init_Pointers_3() });
    &mut (*(cell as *const Pointers_3_SyncCell<[*const OverlayTypeClass; 30]> as *mut Pointers_3_SyncCell<[*const OverlayTypeClass; 30]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _simple_38_SyncCell<T>(T);
impl<T> std::ops::Deref for _simple_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _simple_38_SyncCell<T> {}
unsafe impl<T> Send for _simple_38_SyncCell<T> {}

unsafe fn __static_init__simple_38() -> _simple_38_SyncCell<[i16; 2]> {
    _simple_38_SyncCell(unsafe {  [0_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _simple_38: std::sync::OnceLock<_simple_38_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _simple_38_get() -> &'static [i16; 2] {
    &_simple_38.get_or_init(|| unsafe { __static_init__simple_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _simple_38_get_mut() -> &'static mut [i16; 2] {
    let cell = _simple_38.get_or_init(|| unsafe { __static_init__simple_38() });
    &mut (*(cell as *const _simple_38_SyncCell<[i16; 2]> as *mut _simple_38_SyncCell<[i16; 2]>)).0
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
        (*Record_42_get_mut())
            .OverlayConstructed
            .postfix_inc();
        (*Record_42_get_mut()).OverlayType = (type_ as i32);
        (*Record_42_get_mut()).OverlayCell = (pos as i32);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Record_42_SyncCell<T>(T);
impl<T> std::ops::Deref for Record_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Record_42_SyncCell<T> {}
unsafe impl<T> Send for Record_42_SyncCell<T> {}

unsafe fn __static_init_Record_42() -> Record_42_SyncCell<CNC_Overlay_Record> {
    Record_42_SyncCell(unsafe {  <CNC_Overlay_Record>::default() 
    })
}

/// The static, initialised exactly once.
pub static Record_42: std::sync::OnceLock<Record_42_SyncCell<CNC_Overlay_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Record_42_get() -> &'static CNC_Overlay_Record {
    &Record_42.get_or_init(|| unsafe { __static_init_Record_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Record_42_get_mut() -> &'static mut CNC_Overlay_Record {
    let cell = Record_42.get_or_init(|| unsafe { __static_init_Record_42() });
    &mut (*(cell as *const Record_42_SyncCell<CNC_Overlay_Record> as *mut Record_42_SyncCell<CNC_Overlay_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Radar_Data_43_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Radar_Data_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Radar_Data_43_SyncCell<T> {}
unsafe impl<T> Send for CNC_Radar_Data_43_SyncCell<T> {}

unsafe fn __static_init_CNC_Radar_Data_43() -> CNC_Radar_Data_43_SyncCell<[u8; 64]> {
    CNC_Radar_Data_43_SyncCell(unsafe {  [0_u8; 64] 
    })
}

/// The static, initialised exactly once.
pub static CNC_Radar_Data_43: std::sync::OnceLock<CNC_Radar_Data_43_SyncCell<[u8; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Radar_Data_43_get() -> &'static [u8; 64] {
    &CNC_Radar_Data_43.get_or_init(|| unsafe { __static_init_CNC_Radar_Data_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Radar_Data_43_get_mut() -> &'static mut [u8; 64] {
    let cell = CNC_Radar_Data_43.get_or_init(|| unsafe { __static_init_CNC_Radar_Data_43() });
    &mut (*(cell as *const CNC_Radar_Data_43_SyncCell<[u8; 64]> as *mut CNC_Radar_Data_43_SyncCell<[u8; 64]>)).0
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

unsafe fn __static_init_Theaters_1() -> Theaters_1_SyncCell<[TheaterDataType; 4]> {
    Theaters_1_SyncCell(unsafe { 
        [
            TheaterDataType {
                Name: std::mem::transmute(*b"DESERT\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"DESERT\0\0\0\0"),
                Suffix: std::mem::transmute(*b"DES\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"JUNGLE\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"JUNGLE\0\0\0\0"),
                Suffix: std::mem::transmute(*b"JUN\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"TEMPERATE\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"TEMPERAT\0\0"),
                Suffix: std::mem::transmute(*b"TEM\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"WINTER\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"WINTER\0\0\0\0"),
                Suffix: std::mem::transmute(*b"WIN\0"),
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Theaters_1: std::sync::OnceLock<Theaters_1_SyncCell<[TheaterDataType; 4]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theaters_1_get() -> &'static [TheaterDataType; 4] {
    &Theaters_1.get_or_init(|| unsafe { __static_init_Theaters_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theaters_1_get_mut() -> &'static mut [TheaterDataType; 4] {
    let cell = Theaters_1.get_or_init(|| unsafe { __static_init_Theaters_1() });
    &mut (*(cell as *const Theaters_1_SyncCell<[TheaterDataType; 4]> as *mut Theaters_1_SyncCell<[TheaterDataType; 4]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastTheater_4_SyncCell<T>(T);
impl<T> std::ops::Deref for LastTheater_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastTheater_4_SyncCell<T> {}
unsafe impl<T> Send for LastTheater_4_SyncCell<T> {}

unsafe fn __static_init_LastTheater_4() -> LastTheater_4_SyncCell<TheaterType> {
    LastTheater_4_SyncCell(unsafe {  TheaterType_THEATER_NONE 
    })
}

/// The static, initialised exactly once.
pub static LastTheater_4: std::sync::OnceLock<LastTheater_4_SyncCell<TheaterType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_4_get() -> &'static TheaterType {
    &LastTheater_4.get_or_init(|| unsafe { __static_init_LastTheater_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastTheater_4_get_mut() -> &'static mut TheaterType {
    let cell = LastTheater_4.get_or_init(|| unsafe { __static_init_LastTheater_4() });
    &mut (*(cell as *const LastTheater_4_SyncCell<TheaterType> as *mut LastTheater_4_SyncCell<TheaterType>)).0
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
struct Map_6_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_6_SyncCell<T> {}
unsafe impl<T> Send for Map_6_SyncCell<T> {}

unsafe fn __static_init_Map_6() -> Map_6_SyncCell<MapClass> {
    Map_6_SyncCell(unsafe { 
    {
        let mut __v: MapClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_6: std::sync::OnceLock<Map_6_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_6_get() -> &'static MapClass {
    &Map_6.get_or_init(|| unsafe { __static_init_Map_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_6_get_mut() -> &'static mut MapClass {
    let cell = Map_6.get_or_init(|| unsafe { __static_init_Map_6() });
    &mut (*(cell as *const Map_6_SyncCell<MapClass> as *mut Map_6_SyncCell<MapClass>)).0
}
pub unsafe fn CNC_Overlay_Record_Get_44() -> *const CNC_Overlay_Record {
    return (&raw mut (*Record_42_get_mut())
        as *mut CNC_Overlay_Record)
        .cast_const();
}
pub unsafe fn CNC_Overlay_Record_Reset_45() {
    {
        let mut byte_0 = ((&raw mut (*Record_42_get_mut())
            as *mut CNC_Overlay_Record) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_Overlay_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Record_42_get_mut())
            as *mut CNC_Overlay_Record) as *mut c_void)
    };
}
impl MixFileClass {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        (*Record_42_get_mut())
            .RetrieveCalls
            .postfix_inc();
        if !(filename).is_null() {
            (unsafe {
                let ___dest: *mut c_char =
                    (*Record_42_get_mut())
                        .RetrieveName
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize);
                cnc_strncpy(___dest, filename, ___n)
            });
            (*Record_42_get_mut()).RetrieveName
                [((::std::mem::size_of::<[c_char; 128]>() as usize).wrapping_sub(1_usize))] =
                (0 as c_char);
            if (((*Record_42_get_mut()).RetrieveCalls) <= (32))
            {
                (unsafe {
                    let ___dest: *mut c_char =
                        (*Record_42_get_mut()).RetrieveNames
                            [(((*Record_42_get_mut())
                                .RetrieveCalls)
                                - (1)) as usize]
                            .as_mut_ptr();
                    let ___n: usize = (::std::mem::size_of::<[c_char; 128]>() as usize)
                        .wrapping_sub(1_usize);
                    cnc_strncpy(___dest, filename, ___n)
                });
                (*Record_42_get_mut()).RetrieveNames
                    [(((*Record_42_get_mut()).RetrieveCalls)
                        - (1)) as usize][((::std::mem::size_of::<[c_char; 128]>(
                ) as usize)
                    .wrapping_sub(1_usize))] = (0 as c_char);
            }
        }
        return ((*CNC_Radar_Data_43_get_mut()).as_mut_ptr()
            as *const c_void);
    }
}
pub unsafe fn Get_Radar_Icon_41(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut frames: i32,
    mut zoomfactor: i32,
) -> *const c_void {
    (*Record_42_get_mut())
        .RadarIconCalls
        .postfix_inc();
    (*Record_42_get_mut()).RadarShape =
        ((shapefile as usize) as i32);
    (*Record_42_get_mut()).RadarFrame = shapenum;
    (*Record_42_get_mut()).RadarFrames = frames;
    (*Record_42_get_mut()).RadarZoom = zoomfactor;
    return std::ptr::null();
}
pub unsafe fn CC_Draw_Shape_39(
    mut shapefile: *const c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: ShapeFlags_Type,
    mut fadingdata: *const c_void,
    mut ghostdata: *const c_void,
) {
    (*Record_42_get_mut())
        .DrawCalls
        .postfix_inc();
    (*Record_42_get_mut()).DrawShape =
        ((shapefile as usize) as i32);
    (*Record_42_get_mut()).DrawFrame = shapenum;
    (*Record_42_get_mut()).DrawX = x;
    (*Record_42_get_mut()).DrawY = y;
    (*Record_42_get_mut()).DrawFlags = (flags as i32);
}
pub unsafe fn _makepath_40(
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
pub unsafe fn stricmp_37(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
pub struct HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    let _ = Road_7_get();
    let _ = Concrete_8_get();
    let _ = Sandbag_9_get();
    let _ = Cyclone_10_get();
    let _ = Brick_11_get();
    let _ = Barbwire_12_get();
    let _ = Wood_13_get();
    let _ = Tiberium1_14_get();
    let _ = Tiberium2_15_get();
    let _ = Tiberium3_16_get();
    let _ = Tiberium4_17_get();
    let _ = Tiberium5_18_get();
    let _ = Tiberium6_19_get();
    let _ = Tiberium7_20_get();
    let _ = Tiberium8_21_get();
    let _ = Tiberium9_22_get();
    let _ = Tiberium10_23_get();
    let _ = Tiberium11_24_get();
    let _ = Tiberium12_25_get();
    let _ = Squish_26_get();
    let _ = V12_27_get();
    let _ = V13_28_get();
    let _ = V14_29_get();
    let _ = V15_30_get();
    let _ = V16_31_get();
    let _ = V17_32_get();
    let _ = V18_33_get();
    let _ = FlagSpot_34_get();
    let _ = WoodCrate_35_get();
    let _ = SteelCrate_36_get();
    let _ = Pointers_3_get();
    let _ = Record_42_get();
    let _ = CNC_Radar_Data_43_get();
    let _ = Theaters_1_get();
    let _ = LastTheater_4_get();
    let _ = IsTheaterShape_5_get();
    let _ = Map_6_get();
}
