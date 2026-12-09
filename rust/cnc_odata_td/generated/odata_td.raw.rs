extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub type HousesType = libc::c_char;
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
pub type OverlayType = libc::c_char;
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
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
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
pub struct TheaterDataType {
    pub Name: [libc::c_char; 16],
    pub Root: [libc::c_char; 10],
    pub Suffix: [libc::c_char; 4],
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct AbstractTypeClass {
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct(this: *mut Self, mut name: i32, mut ini: *const libc::c_char) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
        (*this).Name = name;
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 9]>();
            strncpy_2(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as libc::c_char);
    }
    pub unsafe fn Name_Of(this: *const Self) -> *const libc::c_char {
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct ObjectTypeClass {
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
    pub ImageData: *const ::libc::c_void,
    pub RadarIcon: *const ::libc::c_void,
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
        mut ini: *const libc::c_char,
        mut armor: ArmorType,
        mut strength: u16,
    ) {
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
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return ((*this).ImageData);
    }
    pub unsafe fn Get_Radar_Data(this: *const Self) -> *const ::libc::c_void {
        return ((*this).RadarIcon);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct OverlayTypeClass {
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
        mut ininame: *const libc::c_char,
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
        (&raw mut (*this).Type).write((0 as libc::c_char));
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
        return &(*(*std::cell::LazyCell::force_mut(&mut *&raw mut Pointers_3))[(type_) as usize]);
    }
    pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return (((coord as i64) & (4278255360_i64)) as u32);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct OverlayClass {
    pub Type: OverlayType,
    pub Cell: i16,
}
impl OverlayClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub UnitShadow: [u8; 256],
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TacPixelX).write(0);
        (&raw mut (*this).TacPixelY).write(0);
        (&raw mut (*this).UnitShadow).write([0_u8; 256]);
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = <MapClass>::zero_init();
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
pub struct MixFileClass {}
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
pub struct CNC_Overlay_Record {
    pub RetrieveCalls: i32,
    pub RetrieveName: [libc::c_char; 128],
    pub RetrieveNames: [[libc::c_char; 128]; 32],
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
                RetrieveName: [(0 as libc::c_char); 128],
                RetrieveNames: [[(0 as libc::c_char); 128]; 32],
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
pub static mut Road_7: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Concrete_8: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Sandbag_9: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Cyclone_10: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Brick_11: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Barbwire_12: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Wood_13: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Tiberium1_14: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Tiberium2_15: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Tiberium3_16: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Tiberium4_17: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Tiberium5_18: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Tiberium6_19: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Tiberium7_20: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Tiberium8_21: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Tiberium9_22: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Tiberium10_23: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Tiberium11_24: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Tiberium12_25: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut Squish_26: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut V12_27: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut V13_28: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut V14_29: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut V15_30: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut V16_31: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut V17_32: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut V18_33: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut FlagSpot_34: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut WoodCrate_35: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
pub static mut SteelCrate_36: std::cell::LazyCell<OverlayTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
    });
static mut Pointers_3: std::cell::LazyCell<[*const OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Concrete_8))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Sandbag_9))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Cyclone_10))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Brick_11))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Barbwire_12))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Wood_13))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tiberium1_14))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tiberium2_15))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tiberium3_16))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tiberium4_17))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tiberium5_18))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tiberium6_19))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tiberium7_20))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tiberium8_21))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tiberium9_22))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tiberium10_23))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tiberium11_24))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Tiberium12_25))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Road_7))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Squish_26))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut V12_27))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut V13_28))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut V14_29))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut V15_30))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut V16_31))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut V17_32))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut V18_33))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut FlagSpot_34))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut WoodCrate_35))
                as *const OverlayTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SteelCrate_36))
                as *const OverlayTypeClass),
        ]
    });
impl OverlayTypeClass {}
impl OverlayTypeClass {
    pub unsafe fn One_Time() {}
}
impl OverlayTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> OverlayType {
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
}
impl OverlayTypeClass {
    pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _simple_38)).as_mut_ptr())
            .cast_const();
    }
}
static mut _simple_38: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
impl OverlayTypeClass {
    pub unsafe fn Radar_Icon(this: *const Self, mut data: i32) -> *mut u8 {
        let mut icon: *mut u8 = ((unsafe { ObjectTypeClass::Get_Radar_Data(this) }) as *mut u8);
        icon = (icon).wrapping_add((((data) * (9)) + (2)) as usize);
        return (icon);
    }
}
impl OverlayTypeClass {
    pub unsafe fn Create_And_Place(this: *const Self, mut cell: i16, mut _a1: HousesType) -> bool {
        if !({
            let __p: *mut OverlayClass = Box::leak(Box::new(<OverlayClass>::zero_init()));
            OverlayClass::construct(__p, (*this).Type, cell, HousesType_HOUSE_NONE);
            __p
        })
        .is_null()
        {
            return (true);
        }
        return (false);
    }
}
impl OverlayTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self, mut _a0: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let __p: *mut OverlayClass = Box::leak(Box::new(<OverlayClass>::zero_init()));
            OverlayClass::construct(__p, (*this).Type, (-1_i32 as i16), HousesType_HOUSE_NONE);
            __p
        });
    }
}
impl OverlayTypeClass {
    pub unsafe fn Draw_It(this: *const Self, mut x: i32, mut y: i32, mut data: i32) {
        (unsafe {
            let _x: i32 = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)).TacPixelX)
                + (x))
                + ((24) >> (1)));
            let _y: i32 = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)).TacPixelY)
                + (y))
                + ((24) >> (1)));
            let _ghostdata: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6))
                    .UnitShadow
                    .as_mut_ptr() as *const ::libc::c_void);
            CC_Draw_Shape_39(
                (unsafe { ObjectTypeClass::Get_Image_Data(this) }),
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
}
impl OverlayTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_4)) as i32))
        {
            {
                let mut index: OverlayType = OverlayType_OVERLAY_FIRST;
                'loop_: while ((index as i32) < (OverlayType_OVERLAY_COUNT as i32)) {
                    'for_body: {
                        let overlay: *const OverlayTypeClass =
                            (unsafe { OverlayTypeClass::As_Reference(index) });
                        let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                        if ((*overlay).IsTheater != 0) {
                            (unsafe {
                                _makepath_40(
                                    fullname.as_mut_ptr(),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                    (*overlay).IniName.as_ptr(),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_1))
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
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_5)) =
                            ((*overlay).IsTheater != 0);
                        if !((*overlay).RadarIcon).is_null() {
                            {
                                let __p = ((*overlay).RadarIcon as *mut libc::c_char);
                                if !__p.is_null() {
                                    ::std::mem::drop(Box::from_raw(
                                        ::std::slice::from_raw_parts_mut(
                                            __p,
                                            libcc2rs::malloc_usable_size(
                                                __p as *mut ::libc::c_void,
                                            ) / ::std::mem::size_of::<libc::c_char>(),
                                        ),
                                    ))
                                }
                            };
                        }
                        (*(&raw const (*overlay).RadarIcon).cast_mut()) = (unsafe {
                            Get_Radar_Icon_41(
                                (unsafe { ObjectTypeClass::Get_Image_Data(&raw const (*overlay)) }),
                                0,
                                -1_i32,
                                3,
                            )
                        });
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_5)) = false;
                    }
                    index = (((index as i32) + (1)) as OverlayType);
                }
            }
        }
    }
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42))
            .OverlayConstructed
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).OverlayType = (type_ as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).OverlayCell = (pos as i32);
    }
}
pub static mut Record_42: std::cell::LazyCell<CNC_Overlay_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_Overlay_Record>::default() });
pub static mut CNC_Radar_Data_43: std::cell::LazyCell<[u8; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 64] });
pub static mut Theaters_1: std::cell::LazyCell<[TheaterDataType; 4]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut LastTheater_4: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
pub static mut IsTheaterShape_5: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut Map_6: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub unsafe fn CNC_Overlay_Record_Get_44() -> *const CNC_Overlay_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42))
        as *mut CNC_Overlay_Record)
        .cast_const();
}
pub unsafe fn CNC_Overlay_Record_Reset_45() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42))
            as *mut CNC_Overlay_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_Overlay_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42))
            as *mut CNC_Overlay_Record) as *mut ::libc::c_void)
    };
}
impl MixFileClass {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42))
            .RetrieveCalls
            .postfix_inc();
        if !(filename).is_null() {
            (unsafe {
                let ___dest: *mut libc::c_char =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42))
                        .RetrieveName
                        .as_mut_ptr();
                let ___n: usize =
                    (::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize);
                strncpy_2(___dest, filename, ___n)
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).RetrieveName
                [((::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize))] =
                (0 as libc::c_char);
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).RetrieveCalls) <= (32))
            {
                (unsafe {
                    let ___dest: *mut libc::c_char =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).RetrieveNames
                            [(((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42))
                                .RetrieveCalls)
                                - (1)) as usize]
                            .as_mut_ptr();
                    let ___n: usize = (::std::mem::size_of::<[libc::c_char; 128]>() as usize)
                        .wrapping_sub(1_usize);
                    strncpy_2(___dest, filename, ___n)
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).RetrieveNames
                    [(((*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).RetrieveCalls)
                        - (1)) as usize][((::std::mem::size_of::<[libc::c_char; 128]>(
                ) as usize)
                    .wrapping_sub(1_usize))] = (0 as libc::c_char);
            }
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Radar_Data_43)).as_mut_ptr()
            as *const ::libc::c_void);
    }
}
pub unsafe fn Get_Radar_Icon_41(
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut frames: i32,
    mut zoomfactor: i32,
) -> *const ::libc::c_void {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42))
        .RadarIconCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).RadarShape =
        ((shapefile as usize) as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).RadarFrame = shapenum;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).RadarFrames = frames;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).RadarZoom = zoomfactor;
    return std::ptr::null();
}
pub unsafe fn CC_Draw_Shape_39(
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: ShapeFlags_Type,
    mut fadingdata: *const ::libc::c_void,
    mut ghostdata: *const ::libc::c_void,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42))
        .DrawCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).DrawShape =
        ((shapefile as usize) as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).DrawFrame = shapenum;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).DrawX = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).DrawY = y;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_42)).DrawFlags = (flags as i32);
}
pub unsafe fn _makepath_40(
    mut buffer: *mut libc::c_char,
    mut drive: *const libc::c_char,
    mut dir: *const libc::c_char,
    mut fname: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    let mut p: *mut libc::c_char = buffer;
    if (!(drive).is_null()) && ((*drive) != 0) {
        'loop_: while ((*drive) != 0) {
            (*p.postfix_inc()) = (*drive.postfix_inc());
        }
        (*p.postfix_inc()) = (':' as libc::c_char);
    }
    if (!(dir).is_null()) && ((*dir) != 0) {
        'loop_: while ((*dir) != 0) {
            (*p.postfix_inc()) = (*dir.postfix_inc());
        }
        (*p.postfix_inc()) = ('\\' as libc::c_char);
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
    (*p) = (0 as libc::c_char);
}
pub unsafe fn stricmp_37(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_46((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_46((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_46((((*a) as u8) as i32)) })
        - (unsafe { tolower_46((((*b) as u8) as i32)) }));
}
impl OverlayClass {}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Road_7);
    std::cell::LazyCell::force(&*&raw const Concrete_8);
    std::cell::LazyCell::force(&*&raw const Sandbag_9);
    std::cell::LazyCell::force(&*&raw const Cyclone_10);
    std::cell::LazyCell::force(&*&raw const Brick_11);
    std::cell::LazyCell::force(&*&raw const Barbwire_12);
    std::cell::LazyCell::force(&*&raw const Wood_13);
    std::cell::LazyCell::force(&*&raw const Tiberium1_14);
    std::cell::LazyCell::force(&*&raw const Tiberium2_15);
    std::cell::LazyCell::force(&*&raw const Tiberium3_16);
    std::cell::LazyCell::force(&*&raw const Tiberium4_17);
    std::cell::LazyCell::force(&*&raw const Tiberium5_18);
    std::cell::LazyCell::force(&*&raw const Tiberium6_19);
    std::cell::LazyCell::force(&*&raw const Tiberium7_20);
    std::cell::LazyCell::force(&*&raw const Tiberium8_21);
    std::cell::LazyCell::force(&*&raw const Tiberium9_22);
    std::cell::LazyCell::force(&*&raw const Tiberium10_23);
    std::cell::LazyCell::force(&*&raw const Tiberium11_24);
    std::cell::LazyCell::force(&*&raw const Tiberium12_25);
    std::cell::LazyCell::force(&*&raw const Squish_26);
    std::cell::LazyCell::force(&*&raw const V12_27);
    std::cell::LazyCell::force(&*&raw const V13_28);
    std::cell::LazyCell::force(&*&raw const V14_29);
    std::cell::LazyCell::force(&*&raw const V15_30);
    std::cell::LazyCell::force(&*&raw const V16_31);
    std::cell::LazyCell::force(&*&raw const V17_32);
    std::cell::LazyCell::force(&*&raw const V18_33);
    std::cell::LazyCell::force(&*&raw const FlagSpot_34);
    std::cell::LazyCell::force(&*&raw const WoodCrate_35);
    std::cell::LazyCell::force(&*&raw const SteelCrate_36);
    std::cell::LazyCell::force(&*&raw const Pointers_3);
    std::cell::LazyCell::force(&*&raw const Record_42);
    std::cell::LazyCell::force(&*&raw const CNC_Radar_Data_43);
    std::cell::LazyCell::force(&*&raw const Theaters_1);
    std::cell::LazyCell::force(&*&raw const LastTheater_4);
    std::cell::LazyCell::force(&*&raw const IsTheaterShape_5);
    std::cell::LazyCell::force(&*&raw const Map_6);
}
