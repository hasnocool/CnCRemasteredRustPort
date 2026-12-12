extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn XY_Coord_0(mut x: i16, mut y: i16) -> i32 {
    return (((((y as u16) as i32) << (16)) | ((x as u16) as i32)) as i32);
}
pub unsafe fn Coord_X_1(mut coord: i32) -> i16 {
    return ((((coord) & (65535)) as i16) as i16);
}
pub unsafe fn Coord_Y_2(mut coord: i32) -> i16 {
    return (((((coord) >> (16)) & (65535)) as i16) as i16);
}
pub unsafe fn Lepton_To_Pixel_3(mut lepton: i16) -> i32 {
    return ((((((lepton as i16) as i32) * (24)) + ((256) / (2)))
        - (if ((lepton as i32) < (0)) {
            ((256) - (1))
        } else {
            0
        }))
        / (256));
}
pub unsafe fn Pixel_To_Lepton_4(mut pixel: i32) -> i16 {
    return ((((((pixel) * (256)) + ((24) / (2)))
        - (if ((pixel) < (0)) { ((24) - (1)) } else { 0 }))
        / (24)) as i16);
}
pub unsafe fn Coord_XCell_5(mut coord: i32) -> i16 {
    return ((((unsafe { Coord_X_1(coord) }) as i32) / (256)) as i16);
}
pub unsafe fn Coord_YCell_6(mut coord: i32) -> i16 {
    return ((((unsafe { Coord_Y_2(coord) }) as i32) / (256)) as i16);
}
pub unsafe fn Coord_Fraction_7(mut coord: i32) -> i32 {
    return (unsafe {
        let _x: i16 = ((((unsafe { Coord_X_1(coord) }) as i32) & (255)) as i16);
        let _y: i16 = ((((unsafe { Coord_Y_2(coord) }) as i32) & (255)) as i16);
        XY_Coord_0(_x, _y)
    });
}
pub unsafe fn XY_Cell_8(mut x: i32, mut y: i32) -> i16 {
    if ((((x) < (0)) || ((y) < (0))) || ((x) >= (128))) || ((y) >= (128)) {
        return (-1_i32 as i16);
    }
    return ((((y) << (7)) | (x)) as i16);
}
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_SNOW: TheaterType = 4;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 5;
pub const TheaterType_THEATER_COUNT: TheaterType = 6;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type LayerType = libc::c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub const LayerType_LAYER_GROUND: LayerType = 1;
pub const LayerType_LAYER_AIR: LayerType = 2;
pub const LayerType_LAYER_TOP: LayerType = 3;
pub const LayerType_LAYER_COUNT: LayerType = 4;
pub const LayerType_LAYER_FIRST: LayerType = 0;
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
pub const StructType_STRUCT_TESLA: StructType = 30;
pub const StructType_STRUCT_COUNT: StructType = 31;
pub const StructType_STRUCT_FIRST: StructType = 0;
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
pub const HousesType_HOUSE_COUNT: HousesType = 16;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Pipe {
    pub Buffer: [u8; 65536],
    pub Length: i32,
}
impl DefaultConstructibleUnsafe for Pipe {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write([0_u8; 65536]);
        (&raw mut (*this).Length).write(0);
        (*this).Buffer[(0) as usize] = 0_u8;
    }
}
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Pipe = <Pipe>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Straw {
    pub Buffer: [u8; 65536],
    pub Length: i32,
    pub Pos: i32,
}
impl DefaultConstructibleUnsafe for Straw {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write([0_u8; 65536]);
        (&raw mut (*this).Length).write(0);
        (&raw mut (*this).Pos).write(0);
        (*this).Buffer[(0) as usize] = 0_u8;
    }
}
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Straw = <Straw>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_ObjectClass_ptr_ {
    pub Items: [*mut ObjectClass; 64],
    pub Count_: i32,
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_ObjectClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).Count_).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for DynamicVectorClass_ObjectClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_ObjectClass_ptr_ =
                    <DynamicVectorClass_ObjectClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RGBClass {
    pub R: u8,
    pub G: u8,
    pub B: u8,
}
impl RGBClass {
    pub unsafe fn construct_1(this: *mut Self, mut r: u8, mut g: u8, mut b: u8) {
        (&raw mut (*this).R).write(r);
        (&raw mut (*this).G).write(g);
        (&raw mut (*this).B).write(b);
    }
}
impl DefaultConstructibleUnsafe for RGBClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).R).write(0_u8);
        (&raw mut (*this).G).write(0_u8);
        (&raw mut (*this).B).write(0_u8);
    }
}
impl Default for RGBClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RGBClass = <RGBClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_9 = u32;
pub const anon_9_COLOR_COUNT: anon_9 = 256;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PaletteClass {
    pub Colors: [RGBClass; 256],
}
impl PaletteClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut index: i32) -> *mut RGBClass {
        return &mut (*this).Colors[(index) as usize];
    }
    pub unsafe fn operator_index_3(this: *const Self, mut index: i32) -> *const RGBClass {
        return &(*this).Colors[(index) as usize];
    }
}
impl DefaultConstructibleUnsafe for PaletteClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Colors).write(std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: RGBClass = <RGBClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        {
            let mut __tmp_0 = { ((*this).Colors.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[RGBClass; 256]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = <PaletteClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicViewPortClass {
    pub Buffer: *mut GraphicBufferClass,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut buffer: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
    ) {
        (&raw mut (*this).Buffer).write(buffer);
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
    }
    pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return (*this).Width;
    }
    pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return (*this).Height;
    }
    pub unsafe fn Get_XAdd(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Get_Pitch(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Get_YPos(this: *const Self) -> i32 {
        return (*this).Y;
    }
    pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut GraphicBufferClass {
        return (*this).Buffer;
    }
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).X).write(0);
        (&raw mut (*this).Y).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
    }
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicBufferClass {
    pub Data: [u8; 65536],
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut width: i32,
        mut height: i32,
        mut data: *mut ::libc::c_void,
    ) {
        (&raw mut (*this).Data).write([0_u8; 65536]);
        {
            let mut __tmp_1 = { ((*this).Data.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_1 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 65536]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
        };
    }
    pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return (*this).Width;
    }
    pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return (*this).Height;
    }
    pub unsafe fn Get_Offset_5(this: *mut Self) -> *mut u8 {
        return (*this).Data.as_mut_ptr();
    }
    pub unsafe fn Get_Offset_6(this: *const Self) -> *const u8 {
        return (*this).Data.as_ptr();
    }
    pub unsafe fn Get_XAdd(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Get_Pitch(this: *const Self) -> i32 {
        return 0;
    }
    pub unsafe fn Get_YPos(this: *const Self) -> i32 {
        return (*this).Y;
    }
    pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut GraphicBufferClass {
        return this;
    }
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write([0_u8; 65536]);
        {
            let mut __tmp_2 = { ((*this).Data.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_2 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 65536]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_2
        };
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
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
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct, value)]
pub struct BufferClass {
    pub Data: [u8; 65536],
    pub Size: i32,
}
impl BufferClass {
    pub unsafe fn construct(this: *mut Self, mut size: i32) {
        (&raw mut (*this).Data).write([0_u8; 65536]);
        (&raw mut (*this).Size).write(size);
        {
            let mut __tmp_3 = { ((*this).Data.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_3 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 65536]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_3
        };
    }
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut u8 {
        return (*this).Data.as_mut_ptr();
    }
}
impl Default for BufferClass {
    fn default() -> Self {
        unsafe { <BufferClass>::zero_init() }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*const libc::c_char , construct_1, value)]
pub struct CCFileClass {
    pub FileName: [libc::c_char; 256],
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut filename: *const libc::c_char) {
        (&raw mut (*this).FileName).write([(0 as libc::c_char); 256]);
        if !(filename).is_null() {
            (unsafe {
                libc::snprintf(
                    (*this).FileName.as_mut_ptr() as *mut libc::c_char,
                    ::std::mem::size_of::<[libc::c_char; 256]>() as usize,
                    c"%s".as_ptr() as *const libc::c_char,
                    (filename),
                )
            });
        } else {
            (*this).FileName[(0) as usize] = (0 as libc::c_char);
        }
    }
}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FileName).write([(0 as libc::c_char); 256]);
        (*this).FileName[(0) as usize] = (0 as libc::c_char);
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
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
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TemplateTypeClass {
    pub TypeId: i32,
}
impl DefaultConstructibleUnsafe for TemplateTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TypeId).write(0);
    }
}
impl Default for TemplateTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SmudgeTypeClass {
    pub TypeId: i32,
}
impl DefaultConstructibleUnsafe for SmudgeTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TypeId).write(0);
    }
}
impl Default for SmudgeTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OverlayTypeClass {
    pub IsTheater: bool,
    pub TypeId: i32,
}
impl DefaultConstructibleUnsafe for OverlayTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsTheater).write(false);
        (&raw mut (*this).TypeId).write(0);
    }
}
impl Default for OverlayTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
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
pub struct DisplayClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub TType: i32,
    pub TIcon: u8,
    pub Smudge: i32,
    pub SmudgeData: u8,
    pub Overlay: i32,
    pub OverlayData: u8,
    pub IsFlagged: bool,
    pub Owner: HousesType,
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TType).write(255);
        (&raw mut (*this).TIcon).write(0_u8);
        (&raw mut (*this).Smudge).write((-1_i32));
        (&raw mut (*this).SmudgeData).write(0_u8);
        (&raw mut (*this).Overlay).write((-1_i32));
        (&raw mut (*this).OverlayData).write(0_u8);
        (&raw mut (*this).IsFlagged).write(false);
        (&raw mut (*this).Owner).write(HousesType_HOUSE_NONE);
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
pub struct ObjectClass {
    pub IsActive: bool,
    pub IsTechnoFlag: bool,
    pub Strength: i32,
    pub CenterCoord: i32,
    pub TargetValue: i32,
}
impl ObjectClass {
    pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (*this).IsTechnoFlag;
    }
    pub unsafe fn Center_Coord(this: *const Self) -> i32 {
        return (*this).CenterCoord;
    }
    pub unsafe fn As_Target(this: *const Self) -> i32 {
        return (*this).TargetValue;
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsActive).write(true);
        (&raw mut (*this).IsTechnoFlag).write(false);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).CenterCoord).write(0);
        (&raw mut (*this).TargetValue).write(0);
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
pub struct TechnoClass {
    pub Coord: i32,
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Coord).write(0);
    }
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = <TechnoClass>::zero_init();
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
pub struct BuildingClass {
    pub TypeId: i32,
    pub HouseId: HousesType,
}
impl BuildingClass {
    pub unsafe fn construct(this: *mut Self, mut type_: i32, mut house: HousesType) {
        (&raw mut (*this).TypeId).write(type_);
        (&raw mut (*this).HouseId).write(house);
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
pub struct HouseClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub TacLeptonWidth: i32,
    pub TacLeptonHeight: i32,
    pub Cells: [CellClass; 16384],
    pub Layer: [DynamicVectorClass_ObjectClass_ptr_; 5],
}
impl MapClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut (*this).Cells[(cell) as usize];
    }
    pub unsafe fn operator_index_3(this: *const Self, mut cell: i32) -> *const CellClass {
        return &(*this).Cells[(cell) as usize];
    }
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MapCellX).write(0);
        (&raw mut (*this).MapCellY).write(0);
        (&raw mut (*this).MapCellWidth).write(0);
        (&raw mut (*this).MapCellHeight).write(0);
        (&raw mut (*this).TacLeptonWidth).write(0);
        (&raw mut (*this).TacLeptonHeight).write(0);
        (&raw mut (*this).Cells).write(std::array::from_fn::<_, 16384, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).Layer).write(std::array::from_fn::<_, 5, _>(|_| {
            let mut __v: DynamicVectorClass_ObjectClass_ptr_ =
                <DynamicVectorClass_ObjectClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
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
)]
pub struct VortexStubRecord {
    pub RandomCalls: i32,
    pub RandomValue: i32,
    pub FrameValue: i32,
    pub DrawStampCalls: i32,
    pub BlitCalls: i32,
    pub LastBlitSX: i32,
    pub LastBlitSY: i32,
    pub LastBlitDX: i32,
    pub LastBlitDY: i32,
    pub LastBlitW: i32,
    pub LastBlitH: i32,
    pub ToPageCalls: i32,
    pub FillRectCalls: i32,
    pub ClipTextCalls: i32,
    pub LockCalls: i32,
    pub MFCDCalls: i32,
    pub MFCDPresent: i32,
    pub TemplateImagePresent: i32,
    pub OverlayImagePresent: i32,
    pub CCDrawShapeCalls: i32,
    pub LastShapeFrame: i32,
    pub SmudgeDrawCalls: i32,
    pub RedrawObjectsCalls: i32,
    pub ClearIconValue: i32,
    pub TakeDamageCalls: i32,
    pub LastDamage: i32,
    pub LastDamageDist: i32,
    pub ElectricZapCalls: i32,
    pub SoundCalls: i32,
    pub LastSound: i32,
    pub LastSoundCoord: i32,
    pub LutFill: [i32; 64],
    pub LutFillLen: i32,
    pub FileReadCalls: i32,
    pub FileWriteCalls: i32,
    pub FileAvailable: i32,
    pub FileFill: [u8; 4096],
    pub FileFillLen: i32,
    pub FlagRedrawCalls: i32,
}
impl Default for VortexStubRecord {
    fn default() -> Self {
        unsafe {
            VortexStubRecord {
                RandomCalls: 0_i32,
                RandomValue: 0_i32,
                FrameValue: 0_i32,
                DrawStampCalls: 0_i32,
                BlitCalls: 0_i32,
                LastBlitSX: 0_i32,
                LastBlitSY: 0_i32,
                LastBlitDX: 0_i32,
                LastBlitDY: 0_i32,
                LastBlitW: 0_i32,
                LastBlitH: 0_i32,
                ToPageCalls: 0_i32,
                FillRectCalls: 0_i32,
                ClipTextCalls: 0_i32,
                LockCalls: 0_i32,
                MFCDCalls: 0_i32,
                MFCDPresent: 0_i32,
                TemplateImagePresent: 0_i32,
                OverlayImagePresent: 0_i32,
                CCDrawShapeCalls: 0_i32,
                LastShapeFrame: 0_i32,
                SmudgeDrawCalls: 0_i32,
                RedrawObjectsCalls: 0_i32,
                ClearIconValue: 0_i32,
                TakeDamageCalls: 0_i32,
                LastDamage: 0_i32,
                LastDamageDist: 0_i32,
                ElectricZapCalls: 0_i32,
                SoundCalls: 0_i32,
                LastSound: 0_i32,
                LastSoundCoord: 0_i32,
                LutFill: [0_i32; 64],
                LutFillLen: 0_i32,
                FileReadCalls: 0_i32,
                FileWriteCalls: 0_i32,
                FileAvailable: 0_i32,
                FileFill: [0_u8; 4096],
                FileFillLen: 0_i32,
                FlagRedrawCalls: 0_i32,
            }
        }
    }
}
pub static mut record_18: std::cell::LazyCell<VortexStubRecord> =
    std::cell::LazyCell::new(|| unsafe { <VortexStubRecord>::default() });
pub static mut LogicPageBuffer_19: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPageInstance_20: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LutData_21: std::cell::LazyCell<[u8; 65536]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 65536] });
pub static mut TemplateTable_22: std::cell::LazyCell<[TemplateTypeClass; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut SmudgeTable_23: std::cell::LazyCell<[SmudgeTypeClass; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut OverlayTable_24: std::cell::LazyCell<[OverlayTypeClass; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut ObjectTable_25: std::cell::LazyCell<[ObjectClass; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: ObjectClass = <ObjectClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut HouseTable_26: std::cell::LazyCell<[HouseClass; 32]> =
    std::cell::LazyCell::new(|| unsafe { [<HouseClass>::default(); 32] });
pub static mut LutDummy_27: std::cell::LazyCell<[libc::c_char; 8]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 8] });
pub static mut Map_15: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapClass = <MapClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut GamePalette_10: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut LogicPage_11: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_20))
            as *mut GraphicViewPortClass)
    });
pub static mut WindowList_16: std::cell::LazyCell<[[i32; 4]; 16]> =
    std::cell::LazyCell::new(|| unsafe { [[0_i32; 4]; 16] });
pub static mut Frame_17: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut IsTheaterShape_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut PlayerPtr_14: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut UnitShadow_13: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Distance_28(mut coord1: i32, mut coord2: i32) -> i32 {
    let mut dx: i32 =
        (((unsafe { Coord_X_1(coord1) }) as i32) - ((unsafe { Coord_X_1(coord2) }) as i32));
    let mut dy: i32 =
        (((unsafe { Coord_Y_2(coord1) }) as i32) - ((unsafe { Coord_Y_2(coord2) }) as i32));
    if ((dx) < (0)) {
        dx = -dx;
    }
    if ((dy) < (0)) {
        dy = -dy;
    }
    return if ((dx) > (dy)) {
        ((dx) + ((dy) / (2)))
    } else {
        ((dy) + ((dx) / (2)))
    };
}
pub unsafe fn Random_Pick_29(mut min: i32, mut max: i32) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
        .RandomCalls
        .postfix_inc();
    let mut v: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).RandomValue;
    if ((v) < (min)) {
        v = min;
    }
    if ((v) > (max)) {
        v = max;
    }
    return v;
}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut source: *const ::libc::c_void, mut size: i32) -> i32 {
        if ((size) < (0)) {
            size = 0;
        }
        if ((((*this).Length) + (size)) > (::std::mem::size_of::<[u8; 65536]>() as i32)) {
            size = ((::std::mem::size_of::<[u8; 65536]>() as i32) - ((*this).Length));
        }
        if ((size) > (0)) {
            {
                let mut __tmp_4 = {
                    ((*this)
                        .Buffer
                        .as_mut_ptr()
                        .offset(((*this).Length) as isize)
                        as *mut ::libc::c_void)
                };
                let mut __tmp_5 = { (size as usize) };
                if __tmp_5 != 0 {
                    ::std::ptr::copy_nonoverlapping(source, __tmp_4, __tmp_5)
                }
                __tmp_4
            };
        }
        (*this).Length += size;
        return size;
    }
}
impl Straw {
    pub unsafe fn Get(this: *mut Self, mut dest: *mut ::libc::c_void, mut size: i32) -> i32 {
        let mut avail: i32 = (((*this).Length) - ((*this).Pos));
        let mut n: i32 = if ((size) < (avail)) { size } else { avail };
        if ((n) < (0)) {
            n = 0;
        }
        if ((n) > (0)) {
            {
                let mut __tmp_6 = {
                    ((*this).Buffer.as_mut_ptr().offset(((*this).Pos) as isize)
                        as *const ::libc::c_void)
                };
                let mut __tmp_7 = { (n as usize) };
                if __tmp_7 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_6, dest, __tmp_7)
                }
                dest
            };
        }
        (*this).Pos += n;
        return n;
    }
}
impl RGBClass {
    pub unsafe fn Adjust(this: *mut Self, mut frac: i32, target: *const RGBClass) {
        let mut f: i32 = frac;
        if ((f) < (0)) {
            f = 0;
        }
        if ((f) > (256)) {
            f = 256;
        }
        (*this).R =
            ((((((*this).R as i32) * (f)) + (((*target).R as i32) * ((256) - (f)))) / (256)) as u8);
        (*this).G =
            ((((((*this).G as i32) * (f)) + (((*target).G as i32) * ((256) - (f)))) / (256)) as u8);
        (*this).B =
            ((((((*this).B as i32) * (f)) + (((*target).B as i32) * ((256) - (f)))) / (256)) as u8);
    }
}
impl RGBClass {
    pub unsafe fn Difference(this: *const Self, other: *const RGBClass) -> i32 {
        let mut dr: i32 = (((*this).R as i32) - ((*other).R as i32));
        let mut dg: i32 = (((*this).G as i32) - ((*other).G as i32));
        let mut db: i32 = (((*this).B as i32) - ((*other).B as i32));
        if ((dr) < (0)) {
            dr = -dr;
        }
        if ((dg) < (0)) {
            dg = -dg;
        }
        if ((db) < (0)) {
            db = -db;
        }
        return (((dr) + (dg)) + (db));
    }
}
impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {}
}
impl GraphicBufferClass {}
impl GraphicBufferClass {
    pub unsafe fn Draw_Stamp(
        this: *mut Self,
        mut data: *const ::libc::c_void,
        mut icon: i32,
        mut x: i32,
        mut y: i32,
        mut remap: *mut ::libc::c_void,
        mut window: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
            .DrawStampCalls
            .postfix_inc();
    }
}
impl GraphicBufferClass {
    pub unsafe fn Blit(
        this: *mut Self,
        source: *mut GraphicViewPortClass,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut w: i32,
        mut h: i32,
        mut transparent: bool,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
            .BlitCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).LastBlitSX = sx;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).LastBlitSY = sy;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).LastBlitDX = dx;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).LastBlitDY = dy;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).LastBlitW = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).LastBlitH = h;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Offset(this: *mut Self) -> *mut u8 {
        return if !((*this).Buffer).is_null() {
            (*(*this).Buffer).Data.as_mut_ptr()
        } else {
            std::ptr::null_mut()
        };
    }
}
impl GraphicViewPortClass {}
impl GraphicViewPortClass {
    pub unsafe fn Lock(this: *mut Self) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
            .LockCalls
            .postfix_inc();
        return true;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Unlock(this: *mut Self) {}
}
pub unsafe fn Set_Logic_Page_30(mut page: *mut GraphicBufferClass) -> *mut GraphicBufferClass {
    let mut old: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_11));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_20)).Buffer = page;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_11)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_20))
            as *mut GraphicViewPortClass);
    return (old as *mut GraphicBufferClass);
}
pub unsafe fn Set_Logic_Page_31(mut page: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    let mut old: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_11));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_11)) = page;
    return old;
}
impl BufferClass {}
impl BufferClass {
    pub unsafe fn To_Page(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
        page: *mut GraphicViewPortClass,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
            .ToPageCalls
            .postfix_inc();
    }
}
impl CCFileClass {}
impl CCFileClass {
    pub unsafe fn Is_Available(this: *mut Self) -> bool {
        return (((*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).FileAvailable)
            != (0));
    }
}
impl CCFileClass {
    pub unsafe fn Read(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
            .FileReadCalls
            .postfix_inc();
        let mut n: i32 = if ((size)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).FileFillLen))
        {
            size
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).FileFillLen
        };
        if (!(buffer).is_null()) && ((n) > (0)) {
            {
                let mut __tmp_8 = { (n as usize) };
                if __tmp_8 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
                            .FileFill
                            .as_mut_ptr() as *const ::libc::c_void),
                        buffer,
                        __tmp_8,
                    )
                }
                buffer
            };
        }
        return n;
    }
}
impl CCFileClass {
    pub unsafe fn Write(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
            .FileWriteCalls
            .postfix_inc();
        return size;
    }
}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
            .MFCDCalls
            .postfix_inc();
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).MFCDPresent != 0) {
            return std::ptr::null();
        }
        {
            let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut LutData_21)).as_mut_ptr()
                as *mut ::libc::c_void) as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 65536]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut LutData_21)).as_mut_ptr()
                as *mut ::libc::c_void)
        };
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).LutFillLen))
                && ((i) < (64))
            {
                'for_body: {
                    let mut v: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
                        .LutFill[(i) as usize];
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut LutData_21))
                        [((i) * (3)) as usize] = (((v) & (255)) as u8);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut LutData_21))
                        [(((i) * (3)) + (1)) as usize] = ((((v) >> (8)) & (255)) as u8);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut LutData_21))
                        [(((i) * (3)) + (2)) as usize] = ((((v) >> (16)) & (255)) as u8);
                }
                i.postfix_inc();
            }
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut LutData_21)).as_mut_ptr()
            as *const ::libc::c_void);
    }
}
impl TemplateTypeClass {
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return if ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).TemplateImagePresent
            != 0)
        {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut LutDummy_27)).as_mut_ptr()
                as *const ::libc::c_void)
        } else {
            std::ptr::null()
        };
    }
}
impl TemplateTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *const TemplateTypeClass {
        let mut idx: i32 = ((type_) & (255));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTable_22))[(idx) as usize].TypeId =
            type_;
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut TemplateTable_22))[(idx) as usize];
    }
}
impl SmudgeTypeClass {
    pub unsafe fn Draw_It(this: *const Self, mut x: i32, mut y: i32, mut data: i32) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
            .SmudgeDrawCalls
            .postfix_inc();
    }
}
impl SmudgeTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *const SmudgeTypeClass {
        let mut idx: i32 = ((type_) & (255));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTable_23))[(idx) as usize].TypeId =
            type_;
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTable_23))[(idx) as usize];
    }
}
impl OverlayTypeClass {
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut LutDummy_27)).as_mut_ptr()
            as *const ::libc::c_void);
    }
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: i32) -> *const OverlayTypeClass {
        let mut idx: i32 = ((type_) & (255));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTable_24))[(idx) as usize].TypeId =
            type_;
        return &(*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTable_24))[(idx) as usize];
    }
}
pub unsafe fn CC_Draw_Shape_32(
    mut data: *const ::libc::c_void,
    mut frame: i32,
    mut x: i32,
    mut y: i32,
    mut window: i32,
    mut flags: i32,
    mut remap: *const ::libc::c_void,
    mut shadow: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
        .CCDrawShapeCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).LastShapeFrame = frame;
}
impl CellClass {
    pub unsafe fn Clear_Icon(this: *const Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).ClearIconValue;
    }
}
impl CellClass {
    pub unsafe fn Redraw_Objects(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
            .RedrawObjectsCalls
            .postfix_inc();
    }
}
impl ObjectClass {
    pub unsafe fn Take_Damage(
        this: *mut Self,
        mut damage: i32,
        mut distance: i32,
        mut warhead: i32,
        mut attacker: *mut ::libc::c_void,
        mut force: i32,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
            .TakeDamageCalls
            .postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).LastDamage = damage;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).LastDamageDist = distance;
    }
}
impl TechnoClass {
    pub unsafe fn Electric_Zap(
        this: *mut Self,
        mut target: i32,
        mut distance: i32,
        mut window: i32,
        mut from: i32,
        mut remap: *mut u8,
    ) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
            .ElectricZapCalls
            .postfix_inc();
    }
}
impl BuildingClass {}
pub unsafe fn As_Target_33(mut coord: i32) -> i32 {
    return (coord as i32);
}
pub unsafe fn As_Object_34(mut target: i32) -> *mut ObjectClass {
    let mut idx: i32 = (((target as usize) as i32) % (64));
    if ((idx) < (0)) {
        idx += 64;
    }
    return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_25))[(idx) as usize]
        as *mut ObjectClass);
}
pub unsafe fn Target_Legal_35(mut target: i32) -> bool {
    return ((target) != (0));
}
pub unsafe fn Sound_Effect_36(mut sound: i32, mut coord: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
        .SoundCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).LastSound = sound;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).LastSoundCoord = (coord as i32);
}
impl HouseClass {
    pub unsafe fn Remap_Table(
        this: *mut Self,
        mut disc: bool,
        mut type_: i32,
    ) -> *mut ::libc::c_void {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut LutDummy_27)).as_mut_ptr()
            as *mut ::libc::c_void);
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        let mut idx: i32 = (house as i32);
        if ((idx) < (0)) || ((idx) >= (32)) {
            return std::ptr::null_mut();
        }
        return (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_26))[(idx) as usize]
            as *mut HouseClass);
    }
}
impl MapClass {
    pub unsafe fn Coord_To_Pixel(this: *mut Self, mut coord: i32, x: *mut i32, y: *mut i32) {
        (*x) = (unsafe { Lepton_To_Pixel_3((unsafe { Coord_X_1(coord) })) });
        (*y) = (unsafe { Lepton_To_Pixel_3((unsafe { Coord_Y_2(coord) })) });
    }
}
impl MapClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut redraw: bool) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
            .FlagRedrawCalls
            .postfix_inc();
    }
}
pub unsafe fn CNC_VORTEX_Record_Get_37() -> *mut VortexStubRecord {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
        as *mut VortexStubRecord);
}
pub unsafe fn CNC_VORTEX_Record_Reset_38() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
            as *mut VortexStubRecord) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<VortexStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
            as *mut VortexStubRecord) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15))
            as *mut MapClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)) as *mut MapClass)
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_10))
            as *mut PaletteClass) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<PaletteClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_10))
            as *mut PaletteClass) as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 4]; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_25)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[ObjectClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_25)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ObjectTable_25))[(i) as usize]
                    .IsActive = true;
            }
            i.postfix_inc();
        }
    }
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_26)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTable_26)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_17)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_14)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_12)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_20)).Buffer =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageBuffer_19))
            as *mut GraphicBufferClass);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_20)).X = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_20)).Y = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_20)).Width = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_20)).Height = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_11)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPageInstance_20))
            as *mut GraphicViewPortClass);
}
pub unsafe fn CNC_VORTEX_Random_Set_39(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).RandomValue = value;
}
pub unsafe fn CNC_VORTEX_Frame_Set_40(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).FrameValue = value;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_17)) = value;
}
pub unsafe fn CNC_VORTEX_MFCD_Set_41(mut present: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).MFCDPresent = present;
}
pub unsafe fn CNC_VORTEX_TemplateImage_Set_42(mut present: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).TemplateImagePresent = present;
}
pub unsafe fn CNC_VORTEX_File_Set_43(mut available: i32, mut fill: *const u8, mut fill_len: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).FileAvailable = available;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).FileFillLen = 0;
    if (!(fill).is_null()) && ((fill_len) > (0)) {
        let mut n: i32 = if ((fill_len) > (4096)) {
            4096
        } else {
            fill_len
        };
        {
            let mut __tmp_9 = { (fill as *const ::libc::c_void) };
            let mut __tmp_10 = { (n as usize) };
            if __tmp_10 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_9,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
                        .FileFill
                        .as_mut_ptr() as *mut ::libc::c_void),
                    __tmp_10,
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut record_18))
                .FileFill
                .as_mut_ptr() as *mut ::libc::c_void)
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).FileFillLen = n;
    }
}
pub unsafe fn CNC_VORTEX_ClearIcon_Set_44(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut record_18)).ClearIconValue = value;
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl DynamicVectorClass_ObjectClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).Count_;
    }
    pub unsafe fn operator_index_4(this: *mut Self, mut index: i32) -> *mut *mut ObjectClass {
        return &mut (*this).Items[(index) as usize];
    }
}
pub type ChronalVortexClass_AnimStateType = u8;
pub const ChronalVortexClass_AnimStateType_STATE_GROW: ChronalVortexClass_AnimStateType = 0;
pub const ChronalVortexClass_AnimStateType_STATE_ROTATE: ChronalVortexClass_AnimStateType = 1;
pub const ChronalVortexClass_AnimStateType_STATE_SHRINK: ChronalVortexClass_AnimStateType = 2;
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
pub struct ChronalVortexClass {
    Position: i32,
    AnimateDir: i32,
    AnimateFrame: i32,
    Animate: i32,
    State: ChronalVortexClass_AnimStateType,
    VortexRemapTables: [[u8; 256]; 16],
    LightningRemap: [u8; 256],
    Active: i32,
    StartShutdown: i32,
    StartHiding: i32,
    Hidden: i32,
    Theater: TheaterType,
    LastAttackFrame: i32,
    ZapFrame: i32,
    TargetObject: i32,
    TargetDistance: i32,
    HiddenFrame: i32,
    XDir: i32,
    YDir: i32,
    DesiredXDir: i32,
    DesiredYDir: i32,
    Range: i32,
    Speed: i32,
    Damage: i32,
    RenderBuffer: *mut GraphicBufferClass,
}
impl ChronalVortexClass {
    pub unsafe fn Is_Active(this: *mut Self) -> bool {
        return (((*this).Active) != 0);
    }
    pub unsafe fn Get_Position(this: *mut Self) -> i32 {
        return ((*this).Position);
    }
    pub unsafe fn Get_Range(this: *mut Self) -> i32 {
        return ((*this).Range);
    }
    pub unsafe fn Get_Speed(this: *mut Self) -> i32 {
        return ((*this).Speed);
    }
    pub unsafe fn Get_Damage(this: *mut Self) -> i32 {
        return ((*this).Damage);
    }
    pub unsafe fn Set_Range(this: *mut Self, mut range: i32) {
        (*this).Range = range;
    }
    pub unsafe fn Set_Speed(this: *mut Self, mut speed: i32) {
        (*this).Speed = speed;
    }
    pub unsafe fn Set_Damage(this: *mut Self, mut damage: i32) {
        (*this).Damage = damage;
    }
}
impl DefaultConstructibleUnsafe for ChronalVortexClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Position).write(0_i32);
        (&raw mut (*this).AnimateDir).write(0_i32);
        (&raw mut (*this).AnimateFrame).write(0_i32);
        (&raw mut (*this).Animate).write(0_i32);
        (&raw mut (*this).State).write(0_u8);
        (&raw mut (*this).VortexRemapTables).write([[0_u8; 256]; 16]);
        (&raw mut (*this).LightningRemap).write([0_u8; 256]);
        (&raw mut (*this).Active).write(0_i32);
        (&raw mut (*this).StartShutdown).write(0_i32);
        (&raw mut (*this).StartHiding).write(0_i32);
        (&raw mut (*this).Hidden).write(0_i32);
        (&raw mut (*this).Theater).write((0 as libc::c_char));
        (&raw mut (*this).LastAttackFrame).write(0_i32);
        (&raw mut (*this).ZapFrame).write(0_i32);
        (&raw mut (*this).TargetObject).write(0_i32);
        (&raw mut (*this).TargetDistance).write(0_i32);
        (&raw mut (*this).HiddenFrame).write(0_i32);
        (&raw mut (*this).XDir).write(0_i32);
        (&raw mut (*this).YDir).write(0_i32);
        (&raw mut (*this).DesiredXDir).write(0_i32);
        (&raw mut (*this).DesiredYDir).write(0_i32);
        (&raw mut (*this).Range).write(0_i32);
        (&raw mut (*this).Speed).write(0_i32);
        (&raw mut (*this).Damage).write(0_i32);
        (&raw mut (*this).RenderBuffer).write(std::ptr::null_mut());
        (*this).Active = 0;
        (*this).Theater = TheaterType_THEATER_NONE;
        (*this).Speed = 10;
        (*this).Range = 10;
        (*this).Damage = 200;
        (*this).RenderBuffer = std::ptr::null_mut();
    }
}
pub static mut ChronalVortex_45: std::cell::LazyCell<ChronalVortexClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: ChronalVortexClass = <ChronalVortexClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut ChronalVortex_45,
                ))
            });
            __static
        }
    });
impl DestructibleUnsafe for ChronalVortexClass {
    unsafe fn destroy(this: *mut Self) {
        if !((*this).RenderBuffer).is_null() {
            {
                let __p = (*this).RenderBuffer;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
        (*this).Active = 0;
    }
}
impl ChronalVortexClass {
    pub unsafe fn Appear(this: *mut Self, mut coordinate: i32) {
        if ((*this).Active != 0) {
            return;
        }
        let mut x: i32 = (unsafe { Lepton_To_Pixel_3((unsafe { Coord_X_1(coordinate) })) });
        let mut y: i32 = (unsafe { Lepton_To_Pixel_3((unsafe { Coord_Y_2(coordinate) })) });
        x -= 32;
        y -= 32;
        let mut lx: i16 = (unsafe { Pixel_To_Lepton_4(x) });
        let mut ly: i16 = (unsafe { Pixel_To_Lepton_4(y) });
        (*this).Position = (unsafe { XY_Coord_0(lx, ly) });
        (*this).AnimateDir = 1;
        (*this).AnimateFrame = 0;
        (*this).State = ChronalVortexClass_AnimStateType_STATE_GROW;
        (*this).Active = (true as i32);
        (*this).Animate = 0;
        (*this).StartShutdown = (false as i32);
        (*this).LastAttackFrame = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_17));
        (*this).TargetObject = 0;
        (*this).ZapFrame = 0;
        (*this).Hidden = (false as i32);
        (*this).StartHiding = (false as i32);
        (*this).XDir = 0;
        (*this).YDir = 0;
        (*this).DesiredXDir = (unsafe {
            let _min: i32 = -(*this).Speed;
            let _max: i32 = (*this).Speed;
            Random_Pick_29(_min, _max)
        });
        (*this).DesiredYDir = (unsafe {
            let _min: i32 = -(*this).Speed;
            let _max: i32 = (*this).Speed;
            Random_Pick_29(_min, _max)
        });
    }
}
impl ChronalVortexClass {
    pub unsafe fn Disappear(this: *mut Self) {
        if ((*this).Hidden != 0) {
            (*this).Active = (false as i32);
        } else {
            (*this).StartShutdown = (true as i32);
        }
    }
}
impl ChronalVortexClass {
    unsafe fn Hide(this: *mut Self) {
        if !((*this).StartShutdown != 0) {
            (*this).StartHiding = (true as i32);
        }
    }
}
impl ChronalVortexClass {
    unsafe fn Show(this: *mut Self) {
        if !((*this).StartShutdown != 0) {
            if ((*this).Hidden != 0) {
                (*this).Hidden = (false as i32);
                (*this).StartHiding = (false as i32);
                (*this).AnimateFrame = 0;
                (*this).State = ChronalVortexClass_AnimStateType_STATE_GROW;
                (*this).XDir = 0;
                (*this).YDir = 0;
            } else {
                (*this).StartHiding = (false as i32);
                if (((*this).State as i32)
                    == (ChronalVortexClass_AnimStateType_STATE_SHRINK as i32))
                {
                    (*this).State = ChronalVortexClass_AnimStateType_STATE_GROW;
                    (*this).AnimateFrame = ((16) - ((*this).AnimateFrame));
                }
            }
        }
    }
}
impl ChronalVortexClass {
    pub unsafe fn Stop(this: *mut Self) {
        if ((*this).Active != 0) {
            (*this).Active = (false as i32);
        }
    }
}
impl ChronalVortexClass {
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) {
        if !((*this).RenderBuffer).is_null() {
            {
                let __p = (*this).RenderBuffer;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
        (unsafe {
            Straw::Get(
                &raw mut (*file),
                (this as *mut ::libc::c_void),
                (::std::mem::size_of::<ChronalVortexClass>() as i32),
            )
        });
    }
}
impl ChronalVortexClass {
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) {
        let mut save_ptr: *mut GraphicBufferClass = std::ptr::null_mut();
        if !((*this).RenderBuffer).is_null() {
            save_ptr = (*this).RenderBuffer;
            (*this).RenderBuffer = std::ptr::null_mut();
        }
        (unsafe {
            Pipe::Put(
                &raw mut (*file),
                (this as *const ::libc::c_void),
                (::std::mem::size_of::<ChronalVortexClass>() as i32),
            )
        });
        if !(save_ptr).is_null() {
            (*this).RenderBuffer = save_ptr;
        }
    }
}
impl ChronalVortexClass {
    pub unsafe fn AI(this: *mut Self) {
        let mut chance: i32 = 0_i32;
        if ((*this).Active != 0) {
            (unsafe { ChronalVortexClass::Movement(this) });
            (unsafe { ChronalVortexClass::Zap_Target(this) });
            if ((*this).Hidden != 0)
                && (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_17))
                    - ((*this).HiddenFrame))
                    > (50))
            {
                chance = (unsafe { Random_Pick_29(0, 2000) });
                if ((chance)
                    <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_17))
                        - ((*this).HiddenFrame)))
                {
                    (unsafe { ChronalVortexClass::Show(this) });
                }
            } else {
                if (((*this).Animate) == (0)) {
                    (*this).AnimateFrame += (*this).AnimateDir;
                    if (((*this).AnimateFrame) > (16)) {
                        (*this).AnimateFrame = 1;
                        if ((*this).StartShutdown != 0) {
                            if (((*this).State as i32)
                                == (ChronalVortexClass_AnimStateType_STATE_SHRINK as i32))
                            {
                                (unsafe { ChronalVortexClass::Set_Redraw(this) });
                                (*this).Active = (false as i32);
                                (*this).AnimateFrame = 0;
                            } else {
                                (unsafe { ChronalVortexClass::Attack(this) });
                                (*this).State = ChronalVortexClass_AnimStateType_STATE_SHRINK;
                            }
                        } else {
                            if ((*this).StartHiding != 0) {
                                if (((*this).State as i32)
                                    == (ChronalVortexClass_AnimStateType_STATE_SHRINK as i32))
                                {
                                    (unsafe { ChronalVortexClass::Set_Redraw(this) });
                                    (*this).StartHiding = (false as i32);
                                    (*this).Hidden = (true as i32);
                                    (*this).HiddenFrame =
                                        (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_17));
                                    if ((unsafe { Random_Pick_29(0, 4) }) == (4)) {
                                        (unsafe { ChronalVortexClass::Disappear(this) });
                                    }
                                } else {
                                    (unsafe { ChronalVortexClass::Attack(this) });
                                    (*this).State = ChronalVortexClass_AnimStateType_STATE_SHRINK;
                                }
                            } else {
                                (unsafe { ChronalVortexClass::Attack(this) });
                                if (((*this).State as i32)
                                    == (ChronalVortexClass_AnimStateType_STATE_GROW as i32))
                                {
                                    (*this).State = ChronalVortexClass_AnimStateType_STATE_ROTATE;
                                } else {
                                }
                            }
                        }
                    } else {
                        if (((*this).AnimateFrame) == ((16) / (2))) {
                            (unsafe { ChronalVortexClass::Attack(this) });
                        }
                    }
                }
                (*this).Animate.postfix_inc();
                (*this).Animate &= 1;
            }
        }
    }
}
impl ChronalVortexClass {
    unsafe fn Movement(this: *mut Self) {
        let mut newpick: bool = true;
        let mut x: i16 = (unsafe { Coord_X_1((*this).Position) });
        let mut y: i16 = (unsafe { Coord_Y_2((*this).Position) });
        x = ((x as i32) + (*this).XDir) as i16;
        y = ((y as i32) + (*this).YDir) as i16;
        (*this).Position = (unsafe { XY_Coord_0(x, y) });
        if ((x as i32)
            > ((256)
                * ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)).MapCellX)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)).MapCellWidth))
                    - (4))))
        {
            newpick = false;
            if (((*this).DesiredXDir) > (0)) {
                (*this).DesiredXDir = -(*this).DesiredXDir;
            }
        }
        if ((y as i32)
            > ((256)
                * ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)).MapCellY)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)).MapCellHeight))
                    - (4))))
        {
            newpick = false;
            if (((*this).DesiredYDir) > (0)) {
                (*this).DesiredYDir = -(*this).DesiredYDir;
            }
        }
        if ((x as i32)
            < (((256) * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)).MapCellX))
                + ((2) * (256))))
        {
            newpick = false;
            if (((*this).DesiredXDir) < (0)) {
                (*this).DesiredXDir = -(*this).DesiredXDir;
            }
        }
        if ((y as i32)
            < (((256) * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)).MapCellY))
                + ((2) * (256))))
        {
            newpick = false;
            if (((*this).DesiredYDir) < (0)) {
                (*this).DesiredYDir = -(*this).DesiredYDir;
            }
        }
        if (((*this).State as i32) == (ChronalVortexClass_AnimStateType_STATE_ROTATE as i32))
            || ((*this).Hidden != 0)
        {
            if (((*this).XDir) < ((*this).DesiredXDir)) {
                (*this).XDir.postfix_inc();
            }
            if (((*this).XDir) > ((*this).DesiredXDir)) {
                (*this).XDir.postfix_dec();
            }
            if (((*this).YDir) < ((*this).DesiredYDir)) {
                (*this).YDir.postfix_inc();
            }
            if (((*this).YDir) > ((*this).DesiredYDir)) {
                (*this).YDir.postfix_dec();
            }
        } else {
            if (((*this).XDir) > (0)) {
                (*this).XDir -= (((*this).Speed) / (8));
            }
            if (((*this).XDir) < (0)) {
                (*this).XDir += (((*this).Speed) / (8));
            }
            if (((*this).YDir) > (0)) {
                (*this).YDir -= (((*this).Speed) / (8));
            }
            if (((*this).YDir) < (0)) {
                (*this).YDir += (((*this).Speed) / (8));
            }
        }
        if (newpick) && ((unsafe { Random_Pick_29(0, 100) }) == (100)) {
            (*this).DesiredXDir = (unsafe {
                let _min: i32 = -(*this).Speed;
                let _max: i32 = (*this).Speed;
                Random_Pick_29(_min, _max)
            });
            (*this).DesiredYDir = (unsafe {
                let _min: i32 = -(*this).Speed;
                let _max: i32 = (*this).Speed;
                Random_Pick_29(_min, _max)
            });
        }
    }
}
impl ChronalVortexClass {
    pub unsafe fn Set_Target(this: *mut Self, mut target: *mut ObjectClass) {
        if ((*this).Active != 0) {
            (*this).ZapFrame = 0;
            (*this).TargetObject = 0;
            if !((target).is_null()) {
                (*this).TargetObject =
                    (unsafe { ObjectClass::As_Target(&raw const (*(target).cast_const())) });
            }
            (*this).LastAttackFrame = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_17));
            (*this).TargetDistance = if (!((target).is_null())) {
                (unsafe {
                    Distance_28(
                        (unsafe { ObjectClass::Center_Coord(&raw const (*(target).cast_const())) }),
                        (*this).Position,
                    )
                })
            } else {
                0
            };
        }
    }
}
impl ChronalVortexClass {
    unsafe fn Attack(this: *mut Self) {
        let mut distance: i32 = 0_i32;
        let mut x: i32 = (unsafe { Lepton_To_Pixel_3((unsafe { Coord_X_1((*this).Position) })) });
        let mut y: i32 = (unsafe { Lepton_To_Pixel_3((unsafe { Coord_Y_2((*this).Position) })) });
        x += 32;
        y += 12;
        let mut lx: i16 = (unsafe { Pixel_To_Lepton_4(x) });
        let mut ly: i16 = (unsafe { Pixel_To_Lepton_4(y) });
        let mut here: i32 = (unsafe { XY_Coord_0(lx, ly) });
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_ObjectClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)).Layer
                            [(LayerType_LAYER_GROUND) as usize],
                    )
                }))
            {
                'for_body: {
                    let mut obj: *mut ObjectClass = (*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_4(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)).Layer
                                [(LayerType_LAYER_GROUND) as usize],
                            i,
                        )
                    }));
                    if (unsafe { ObjectClass::Is_Techno(&raw const (*(obj).cast_const())) })
                        && (((*obj).Strength) > (0))
                    {
                        distance = (unsafe {
                            Distance_28(
                                (unsafe {
                                    ObjectClass::Center_Coord(&raw const (*(obj).cast_const()))
                                }),
                                here,
                            )
                        });
                        if ((distance) <= ((256) * (2))) {
                            (unsafe { ChronalVortexClass::Set_Target(this, obj) });
                            break 'loop_;
                        }
                    }
                }
                i.postfix_inc();
            }
        }
        if !(unsafe { Target_Legal_35((*this).TargetObject) }) {
            return;
        }
        let mut chance: i32 = (unsafe { Random_Pick_29(0, 1000) });
        if ((chance)
            > ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_17))
                - ((*this).LastAttackFrame)))
        {
            return;
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_ObjectClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)).Layer
                            [(LayerType_LAYER_GROUND) as usize],
                    )
                }))
            {
                'for_body: {
                    let mut obj: *mut ObjectClass = (*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_4(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)).Layer
                                [(LayerType_LAYER_GROUND) as usize],
                            i,
                        )
                    }));
                    if (!(obj).is_null())
                        && (unsafe { ObjectClass::Is_Techno(&raw const (*(obj).cast_const())) })
                    {
                        distance = (unsafe {
                            Distance_28(
                                (unsafe {
                                    ObjectClass::Center_Coord(&raw const (*(obj).cast_const()))
                                }),
                                (*this).Position,
                            )
                        });
                        if ((distance) < ((256) * ((*this).Range))) {
                            chance = (unsafe { Random_Pick_29(0, distance) });
                            if ((chance) < (256)) {
                                (unsafe { ChronalVortexClass::Set_Target(this, obj) });
                                break 'loop_;
                            }
                        }
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl ChronalVortexClass {
    unsafe fn Zap_Target(this: *mut Self) {
        if ((!((*this).Hidden != 0)) && (unsafe { Target_Legal_35((*this).TargetObject) }))
            && (((*this).ZapFrame) < (1))
        {
            let mut x: i32 =
                (unsafe { Lepton_To_Pixel_3((unsafe { Coord_X_1((*this).Position) })) });
            let mut y: i32 =
                (unsafe { Lepton_To_Pixel_3((unsafe { Coord_Y_2((*this).Position) })) });
            x += 32;
            y += 12;
            let mut lx: i16 = (unsafe { Pixel_To_Lepton_4(x) });
            let mut ly: i16 = (unsafe { Pixel_To_Lepton_4(y) });
            let mut here: i32 = (unsafe { XY_Coord_0(lx, ly) });
            let mut temptech: *mut TechnoClass = {
                let __p: *mut BuildingClass = Box::leak(Box::new(<BuildingClass>::zero_init()));
                BuildingClass::construct(
                    __p,
                    (StructType_STRUCT_TESLA as i32),
                    HousesType_HOUSE_GOOD,
                );
                __p
            };
            if !((temptech).is_null()) {
                (*temptech).Coord = here;
                let mut obj: *mut ObjectClass = (unsafe { As_Object_34((*this).TargetObject) });
                let mut target: i32 = (unsafe {
                    As_Target_33(
                        (unsafe { ObjectClass::Center_Coord(&raw const (*(obj).cast_const())) }),
                    )
                });
                (unsafe {
                    Sound_Effect_36(
                        42,
                        (unsafe { ObjectClass::Center_Coord(&raw const (*(obj).cast_const())) }),
                    )
                });
                (unsafe {
                    TechnoClass::Electric_Zap(
                        &raw mut (*temptech),
                        target,
                        0,
                        2,
                        here,
                        (*this).LightningRemap.as_mut_ptr(),
                    )
                });
                {
                    let __p = temptech;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)),
                        true,
                    )
                });
                (*this).ZapFrame.postfix_inc();
                if (((*this).ZapFrame) == (1)) {
                    (*this).ZapFrame = 0;
                    let mut damage: i32 = (*this).Damage;
                    (unsafe {
                        ObjectClass::Take_Damage(
                            &raw mut (*obj),
                            damage,
                            (*this).TargetDistance,
                            3,
                            std::ptr::null_mut(),
                            1,
                        )
                    });
                    (*this).TargetObject = 0;
                }
            }
            if ((unsafe { Random_Pick_29(0, 2) }) == (2)) {
                (unsafe { ChronalVortexClass::Hide(this) });
            }
        }
    }
}
impl ChronalVortexClass {
    unsafe fn Coordinate_Remap(
        this: *mut Self,
        mut inbuffer: *mut GraphicViewPortClass,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
        mut remap_table: *mut u8,
    ) {
        let mut getx: u8 = 0_u8;
        let mut gety: u8 = 0_u8;
        let mut remap_color: u8 = 0_u8;
        let mut pixel_color: u8 = 0_u8;
        object_unsafe!(destbuf, BufferClass(((width) * (height))));
        let mut destptr: *mut u8 = (unsafe { BufferClass::Get_Buffer(&raw mut destbuf) });
        let mut destx: i32 = x;
        let mut desty: i32 = y;
        let mut dest_width: i32 = width;
        let mut dest_height: i32 = height;
        if (unsafe { GraphicViewPortClass::Lock(&raw mut (*inbuffer)) }) {
            let mut bufptr: *mut u8 =
                (unsafe { GraphicViewPortClass::Get_Offset(&raw mut (*inbuffer)) })
                    .offset((destx) as isize)
                    .offset(
                        ((desty)
                            * (((unsafe {
                                GraphicViewPortClass::Get_Width(
                                    &raw const (*(inbuffer).cast_const()),
                                )
                            }) + (unsafe {
                                GraphicViewPortClass::Get_XAdd(
                                    &raw const (*(inbuffer).cast_const()),
                                )
                            })) + (unsafe {
                                GraphicViewPortClass::Get_Pitch(
                                    &raw const (*(inbuffer).cast_const()),
                                )
                            }))) as isize,
                    );
            let mut modulo: i32 = (((unsafe {
                GraphicViewPortClass::Get_Pitch(&raw const (*(inbuffer).cast_const()))
            }) + (unsafe {
                GraphicViewPortClass::Get_XAdd(&raw const (*(inbuffer).cast_const()))
            })) + (unsafe {
                GraphicViewPortClass::Get_Width(&raw const (*(inbuffer).cast_const()))
            }));
            {
                let mut yy: i32 = desty;
                'loop_: while ((yy) < ((desty) + (dest_height))) {
                    'for_body: {
                        {
                            let mut xx: i32 = destx;
                            'loop_: while ((xx) < ((destx) + (dest_width))) {
                                'for_body: {
                                    getx = (*(remap_table.postfix_inc()));
                                    gety = (*(remap_table.postfix_inc()));
                                    remap_color = (*(remap_table.postfix_inc()));
                                    pixel_color = (*(bufptr
                                        .offset((getx as i32) as isize)
                                        .offset(((gety as i32) * (modulo)) as isize)));
                                    (*(destptr.postfix_inc())) = (*this).VortexRemapTables
                                        [(remap_color) as usize]
                                        [(pixel_color) as usize];
                                }
                                xx.postfix_inc();
                            }
                        }
                        remap_table =
                            (remap_table).wrapping_add(((3) * ((width) - (dest_width))) as usize);
                        destptr = (destptr).wrapping_add(((width) - (dest_width)) as usize);
                    }
                    yy.postfix_inc();
                }
            }
            (unsafe {
                BufferClass::To_Page(
                    &raw mut destbuf,
                    destx,
                    desty,
                    dest_width,
                    dest_height,
                    &mut (*inbuffer),
                )
            });
            (unsafe { GraphicViewPortClass::Unlock(&raw mut (*inbuffer)) });
        }
    }
}
impl ChronalVortexClass {
    pub unsafe fn Render(this: *mut Self) {
        if ((*this).Active != 0) && (!((*this).Hidden != 0)) {
            let mut fname: [libc::c_char; 80] = [(0 as libc::c_char); 80];
            let mut frame: i32 = 0_i32;
            'switch: {
                match { ((*this).State as i32) } {
                    __v if __v == (ChronalVortexClass_AnimStateType_STATE_GROW as i32) => {
                        frame = 0;
                        break 'switch;
                    }
                    __v if __v == (ChronalVortexClass_AnimStateType_STATE_ROTATE as i32) => {
                        frame = 16;
                        break 'switch;
                    }
                    __v if __v == (ChronalVortexClass_AnimStateType_STATE_SHRINK as i32) => {
                        frame = ((16) * (2));
                        break 'switch;
                    }
                    _ => {}
                }
            };
            frame += (*this).AnimateFrame;
            (unsafe {
                sprintf_46(
                    fname.as_mut_ptr(),
                    c"HOLE%04d.lut".as_ptr(),
                    Box::new([(frame).into()]),
                )
            });
            let mut lut_ptr: *const ::libc::c_void =
                (unsafe { MFCD::Retrieve((fname.as_mut_ptr()).cast_const()) });
            if !(lut_ptr).is_null() {
                if !(!((*this).RenderBuffer).is_null()) {
                    (*this).RenderBuffer = {
                        let __p: *mut GraphicBufferClass =
                            Box::leak(Box::new(<GraphicBufferClass>::zero_init()));
                        GraphicBufferClass::construct_1(
                            __p,
                            ((24) * (4)),
                            ((24) * (4)),
                            std::ptr::null_mut(),
                        );
                        __p
                    };
                }
                let mut xc: i16 = (unsafe { Coord_XCell_5((*this).Position) });
                let mut yc: i16 = (unsafe { Coord_YCell_6((*this).Position) });
                let mut cellptr: *mut CellClass = std::ptr::null_mut();
                let mut cell: i16 = 0_i16;
                let mut ttype: *const TemplateTypeClass = std::ptr::null();
                let mut icon: i32 = 0_i32;
                let mut oldpage: *mut GraphicViewPortClass =
                    (unsafe { Set_Logic_Page_30((*this).RenderBuffer) });
                let mut wx: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))
                    [(2) as usize][(0) as usize];
                let mut wy: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))
                    [(2) as usize][(1) as usize];
                let mut ww: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))
                    [(2) as usize][(2) as usize];
                let mut wh: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))
                    [(2) as usize][(3) as usize];
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))[(2) as usize]
                    [(0) as usize] = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))[(2) as usize]
                    [(1) as usize] = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))[(2) as usize]
                    [(2) as usize] = (unsafe {
                    GraphicBufferClass::Get_Width(&raw const (*((*this).RenderBuffer).cast_const()))
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))[(2) as usize]
                    [(3) as usize] = (unsafe {
                    GraphicBufferClass::Get_Height(
                        &raw const (*((*this).RenderBuffer).cast_const()),
                    )
                });
                {
                    let mut y: i32 = 0;
                    'loop_: while ((y) < (4)) {
                        'for_body: {
                            {
                                let mut x: i32 = 0;
                                'loop_: while ((x) < (4)) {
                                    'for_body: {
                                        cell = (unsafe {
                                            XY_Cell_8(((xc as i32) + (x)), ((yc as i32) + (y)))
                                        });
                                        if ((cell as i32) != (-1_i32)) {
                                            cellptr = (&mut (*(unsafe {
                                                MapClass::operator_index_2(
                                                    &raw mut (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut Map_15,
                                                    )),
                                                    (cell as i32),
                                                )
                                            }))
                                                as *mut CellClass);
                                            if ((((*cellptr).TType) != (255))
                                                && (((*cellptr).TType) != (254)))
                                                && (((*cellptr).TType) != (255))
                                            {
                                                ttype = (unsafe {
                                                    TemplateTypeClass::As_Reference(
                                                        (*cellptr).TType,
                                                    )
                                                });
                                                icon = ((*cellptr).TIcon as i32);
                                            } else {
                                                ttype = (unsafe {
                                                    TemplateTypeClass::As_Reference(254)
                                                });
                                                icon = (unsafe {
                                                    CellClass::Clear_Icon(
                                                        &raw const (*(cellptr).cast_const()),
                                                    )
                                                });
                                            }
                                            if !(unsafe {
                                                TemplateTypeClass::Get_Image_Data(
                                                    &raw const (*ttype),
                                                )
                                            })
                                            .is_null()
                                            {
                                                (unsafe {
                                                    GraphicBufferClass::Draw_Stamp(
                                                        &raw mut (*(*this).RenderBuffer),
                                                        (unsafe {
                                                            TemplateTypeClass::Get_Image_Data(
                                                                &raw const (*ttype),
                                                            )
                                                        }),
                                                        icon,
                                                        ((x) * (24)),
                                                        ((y) * (24)),
                                                        std::ptr::null_mut(),
                                                        0,
                                                    )
                                                });
                                            }
                                            if (((*cellptr).Smudge) != (-1_i32)) {
                                                (unsafe {
                                                    let _data: i32 = ((*cellptr).SmudgeData as i32);
                                                    SmudgeTypeClass::Draw_It(
                                                        &raw const (*(unsafe {
                                                            SmudgeTypeClass::As_Reference(
                                                                (*cellptr).Smudge,
                                                            )
                                                        })),
                                                        ((x) * (24)),
                                                        ((y) * (24)),
                                                        _data,
                                                    )
                                                });
                                            }
                                            if (((*cellptr).Overlay) != (-1_i32)) {
                                                let otype: *const OverlayTypeClass = (unsafe {
                                                    OverlayTypeClass::As_Reference(
                                                        (*cellptr).Overlay,
                                                    )
                                                });
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut IsTheaterShape_12,
                                                )) = (*otype).IsTheater;
                                                (unsafe {
                                                    CC_Draw_Shape_32(
                                                        (unsafe {
                                                            OverlayTypeClass::Get_Image_Data(
                                                                &raw const (*otype),
                                                            )
                                                        }),
                                                        ((*cellptr).OverlayData as i32),
                                                        (((x) * (24)) + ((24) >> (1))),
                                                        (((y) * (24)) + ((24) >> (1))),
                                                        2,
                                                        (((1) | (2)) | (4)),
                                                        std::ptr::null(),
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut UnitShadow_13,
                                                        )),
                                                    )
                                                });
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut IsTheaterShape_12,
                                                )) = false;
                                            }
                                            if (*cellptr).IsFlagged {
                                                let mut flag_remap: *const ::libc::c_void =
                                                    (unsafe {
                                                        HouseClass::Remap_Table(
                                                            &raw mut (*(unsafe {
                                                                HouseClass::As_Pointer(
                                                                    (*cellptr).Owner,
                                                                )
                                                            })),
                                                            false,
                                                            0,
                                                        )
                                                    })
                                                    .cast_const();
                                                (unsafe {
                                                    CC_Draw_Shape_32(
                                                        (unsafe {
                                                            MFCD::Retrieve(c"FLAGFLY.SHP".as_ptr())
                                                        }),
                                                        ((*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Frame_17,
                                                        )) % (14)),
                                                        ((x) + ((24) / (2))),
                                                        ((y) + ((24) / (2))),
                                                        2,
                                                        (((1) | (4)) | (8)),
                                                        flag_remap,
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut UnitShadow_13,
                                                        )),
                                                    )
                                                });
                                            }
                                        }
                                    }
                                    x.postfix_inc();
                                }
                            }
                        }
                        y.postfix_inc();
                    }
                }
                (unsafe { Set_Logic_Page_31(oldpage) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))[(2) as usize]
                    [(0) as usize] = wx;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))[(2) as usize]
                    [(1) as usize] = wy;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))[(2) as usize]
                    [(2) as usize] = ww;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_16))[(2) as usize]
                    [(3) as usize] = wh;
                (unsafe {
                    let _inbuffer: *mut GraphicViewPortClass = (*this).RenderBuffer;
                    let _x: i32 = (unsafe {
                        Lepton_To_Pixel_3(
                            (unsafe { Coord_X_1((unsafe { Coord_Fraction_7((*this).Position) })) }),
                        )
                    });
                    let _y: i32 = (unsafe {
                        Lepton_To_Pixel_3(
                            (unsafe { Coord_Y_2((unsafe { Coord_Fraction_7((*this).Position) })) }),
                        )
                    });
                    ChronalVortexClass::Coordinate_Remap(
                        this,
                        _inbuffer,
                        _x,
                        _y,
                        64,
                        64,
                        (lut_ptr as *mut u8),
                    )
                });
                let mut render_pos: i32 = (unsafe {
                    XY_Coord_0(
                        (((xc as i32) * (256)) as i16),
                        (((yc as i32) * (256)) as i16),
                    )
                });
                let mut x: i32 = 0_i32;
                let mut y: i32 = 0_i32;
                (unsafe {
                    MapClass::Coord_To_Pixel(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15)),
                        render_pos,
                        &mut x,
                        &mut y,
                    )
                });
                object_unsafe!(
                    target,
                    GraphicViewPortClass::construct_1(
                        (unsafe {
                            GraphicViewPortClass::Get_Graphic_Buffer(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_11,
                                ))),
                            )
                        }),
                        0,
                        (unsafe {
                            GraphicViewPortClass::Get_YPos(
                                &raw const (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_11,
                                ))
                                .cast_const()),
                            )
                        }),
                        (unsafe {
                            Lepton_To_Pixel_3(
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15))
                                    .TacLeptonWidth as i16),
                            )
                        }),
                        (unsafe {
                            Lepton_To_Pixel_3(
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_15))
                                    .TacLeptonHeight as i16),
                            )
                        })
                    )
                );
                let mut diff: i32 = 0_i32;
                let mut source_x: i32 = 0;
                let mut source_y: i32 = 0;
                let mut source_width: i32 = ((24) * (4));
                let mut source_height: i32 = ((24) * (4));
                let mut dest_x: i32 = x;
                let mut dest_y: i32 = y;
                let mut dest_width: i32 = source_width;
                let mut dest_height: i32 = source_height;
                if ((dest_x) < (0)) {
                    source_width += dest_x;
                    dest_width += dest_x;
                    source_x -= dest_x;
                    dest_x = 0;
                }
                if ((dest_y) < (0)) {
                    source_height += dest_y;
                    dest_height += dest_y;
                    source_y -= dest_y;
                    dest_y = 0;
                }
                if (((dest_x) + (dest_width))
                    > (unsafe { GraphicViewPortClass::Get_Width(&raw const target) }))
                {
                    diff = (((dest_x) + (dest_width))
                        - (unsafe { GraphicViewPortClass::Get_Width(&raw const target) }));
                    dest_width -= diff;
                    source_width -= diff;
                }
                if (((dest_y) + (dest_height))
                    > (unsafe { GraphicViewPortClass::Get_Height(&raw const target) }))
                {
                    diff = (((dest_y) + (dest_height))
                        - (unsafe { GraphicViewPortClass::Get_Height(&raw const target) }));
                    dest_height -= diff;
                    source_height -= diff;
                }
                if ((dest_width) > (0)) && ((dest_height) > (0)) {
                    (unsafe {
                        GraphicBufferClass::Blit(
                            &raw mut (*(*this).RenderBuffer),
                            &mut target,
                            source_x,
                            source_y,
                            dest_x,
                            dest_y,
                            dest_width,
                            dest_height,
                            false,
                        )
                    });
                }
            }
        }
    }
}
impl ChronalVortexClass {
    pub unsafe fn Set_Redraw(this: *mut Self) {
        if ((*this).Active != 0) {
            let mut xc: i16 = (unsafe { Coord_XCell_5((*this).Position) });
            let mut yc: i16 = (unsafe { Coord_YCell_6((*this).Position) });
            let mut cell: i16 = 0_i16;
            {
                let mut y: i32 = (if ((0) > ((yc as i32) - (1))) {
                    (0)
                } else {
                    ((yc as i32) - (1))
                });
                'loop_: while ((y) < ((yc as i32) + (4))) {
                    'for_body: {
                        {
                            let mut x: i32 = (if ((0) > ((xc as i32) - (1))) {
                                (0)
                            } else {
                                ((xc as i32) - (1))
                            });
                            'loop_: while ((x) < ((xc as i32) + (4))) {
                                'for_body: {
                                    cell = (unsafe { XY_Cell_8(x, y) });
                                    if ((cell as i32) != (-1_i32)) {
                                        (unsafe {
                                            CellClass::Redraw_Objects(
                                                &raw mut (*(unsafe {
                                                    MapClass::operator_index_2(
                                                        &raw mut (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut Map_15,
                                                        )),
                                                        (cell as i32),
                                                    )
                                                })),
                                            )
                                        });
                                    }
                                }
                                x.postfix_inc();
                            }
                        }
                    }
                    y.postfix_inc();
                }
            }
        }
    }
}
impl ChronalVortexClass {
    pub unsafe fn Setup_Remap_Tables(this: *mut Self, mut theater: TheaterType) {
        let mut i: i32 = 0_i32;
        if ((theater as i32) != ((*this).Theater as i32)) {
            (*this).Theater = theater;
            object_unsafe!(
                file,
                CCFileClass::construct_1(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut _remaps_47))
                        [((*this).Theater as i32) as usize]
                        .as_mut_ptr())
                    .cast_const()
                )
            );
            if (unsafe { CCFileClass::Is_Available(&raw mut file) }) {
                (unsafe {
                    CCFileClass::Read(
                        &raw mut file,
                        ((*this).VortexRemapTables.as_mut_ptr() as *mut ::libc::c_void),
                        ((16) * (256)),
                    )
                });
            } else {
                i = 0;
                'loop_: while ((i) < (16)) {
                    'for_body: {
                        (unsafe {
                            let _dest: *mut ::libc::c_void = ((&mut (*this).VortexRemapTables
                                [(i) as usize][(0) as usize]
                                as *mut u8)
                                as *mut ::libc::c_void);
                            let _frac: i32 = ((240) - (((i) * (256)) / (16)));
                            ChronalVortexClass::Build_Fading_Table(
                                this,
                                &(*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_10)),
                                _dest,
                                0,
                                _frac,
                            )
                        });
                    }
                    i.postfix_inc();
                }
                (unsafe {
                    CCFileClass::Write(
                        &raw mut file,
                        ((*this).VortexRemapTables.as_mut_ptr() as *const ::libc::c_void),
                        ((16) * (256)),
                    )
                });
            }
        }
        i = 0;
        'loop_: while ((i) < (256)) {
            'for_body: {
                (*this).LightningRemap[(i) as usize] = (i as u8);
            }
            i.postfix_inc();
        }
        (*this).LightningRemap[(192) as usize] = 208_u8;
        (*this).LightningRemap[(193) as usize] = 209_u8;
        (*this).LightningRemap[(194) as usize] = 210_u8;
        (*this).LightningRemap[(195) as usize] = 211_u8;
        (*this).LightningRemap[(196) as usize] = 212_u8;
        (*this).LightningRemap[(197) as usize] = 213_u8;
        (*this).LightningRemap[(198) as usize] = 214_u8;
        (*this).LightningRemap[(199) as usize] = 215_u8;
    }
}
static mut _remaps_47: std::cell::LazyCell<[[libc::c_char; 13]; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            std::mem::transmute(*b"TEMP_VTX.PAL\0"),
            std::mem::transmute(*b"SNOW_VTX.PAL\0"),
            std::mem::transmute(*b"INTR_VTX.PAL\0"),
        ]
    });
impl ChronalVortexClass {
    unsafe fn Build_Fading_Table(
        this: *mut Self,
        palette: *const PaletteClass,
        mut dest: *mut ::libc::c_void,
        mut color: i32,
        mut frac: i32,
    ) {
        if !(dest).is_null() {
            let mut ptr: *mut u8 = (dest as *mut u8);
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < (anon_9_COLOR_COUNT as i32)) {
                    'for_body: {
                        if ((((index) == (0))
                            || (((index) >= ((6) * (16))) && ((index) < (((6) * (16)) + (7)))))
                            || ((index) == (255)))
                            || ((index) == (((6) * (16)) + (7)))
                        {
                            (*ptr.postfix_inc()) = (index as u8);
                        } else {
                            let mut trycolor: RGBClass = (*(unsafe {
                                PaletteClass::operator_index_3(&raw const (*palette), index)
                            }));
                            (unsafe {
                                RGBClass::Adjust(
                                    &raw mut trycolor,
                                    frac,
                                    &(*(unsafe {
                                        PaletteClass::operator_index_3(&raw const (*palette), color)
                                    })),
                                )
                            });
                            let mut best: i32 = -1_i32;
                            let mut bvalue: i32 = 0;
                            {
                                let mut id: i32 = 0;
                                'loop_: while ((id) < (anon_9_COLOR_COUNT as i32)) {
                                    'for_body: {
                                        if ((((id) != (0))
                                            && (((id) < ((6) * (16)))
                                                || ((id) >= (((6) * (16)) + (7)))))
                                            && ((id) != (255)))
                                            && ((id) != (((6) * (16)) + (7)))
                                        {
                                            let mut diff: i32 = (unsafe {
                                                RGBClass::Difference(
                                                    &raw const (*(unsafe {
                                                        PaletteClass::operator_index_3(
                                                            &raw const (*palette),
                                                            id,
                                                        )
                                                    })),
                                                    &trycolor,
                                                )
                                            });
                                            if ((best) == (-1_i32)) || ((diff) < (bvalue)) {
                                                best = id;
                                                bvalue = diff;
                                            }
                                        }
                                    }
                                    id.postfix_inc();
                                }
                            }
                            (*ptr.postfix_inc()) = (best as u8);
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
    }
}
impl ChronalVortexClass {
    pub unsafe fn Detach(this: *mut Self, mut target: i32) {
        if (unsafe { Target_Legal_35(target) }) && ((target) == ((*this).TargetObject)) {
            (unsafe { ChronalVortexClass::Set_Target(this, std::ptr::null_mut()) });
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const record_18);
    std::cell::LazyCell::force(&*&raw const LogicPageBuffer_19);
    std::cell::LazyCell::force(&*&raw const LogicPageInstance_20);
    std::cell::LazyCell::force(&*&raw const LutData_21);
    std::cell::LazyCell::force(&*&raw const TemplateTable_22);
    std::cell::LazyCell::force(&*&raw const SmudgeTable_23);
    std::cell::LazyCell::force(&*&raw const OverlayTable_24);
    std::cell::LazyCell::force(&*&raw const ObjectTable_25);
    std::cell::LazyCell::force(&*&raw const HouseTable_26);
    std::cell::LazyCell::force(&*&raw const LutDummy_27);
    std::cell::LazyCell::force(&*&raw const Map_15);
    std::cell::LazyCell::force(&*&raw const GamePalette_10);
    std::cell::LazyCell::force(&*&raw const LogicPage_11);
    std::cell::LazyCell::force(&*&raw const WindowList_16);
    std::cell::LazyCell::force(&*&raw const Frame_17);
    std::cell::LazyCell::force(&*&raw const IsTheaterShape_12);
    std::cell::LazyCell::force(&*&raw const PlayerPtr_14);
    std::cell::LazyCell::force(&*&raw const UnitShadow_13);
    std::cell::LazyCell::force(&*&raw const ChronalVortex_45);
}
