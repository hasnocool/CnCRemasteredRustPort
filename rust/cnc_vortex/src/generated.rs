use std::ffi::{c_char, c_void};
pub unsafe fn XY_Coord_0(mut x: i16, mut y: i16) -> i64 {
    return (((((y as u16) as i64) << (16)) | ((x as u16) as i64)) as i64);
}
pub unsafe fn Coord_X_1(mut coord: i64) -> i16 {
    return ((((coord) & (65535_i64)) as i16) as i16);
}
pub unsafe fn Coord_Y_2(mut coord: i64) -> i16 {
    return (((((coord) >> (16)) & (65535_i64)) as i16) as i16);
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
pub unsafe fn Coord_XCell_5(mut coord: i64) -> i16 {
    return ((((unsafe { Coord_X_1(coord) }) as i32) / (256)) as i16);
}
pub unsafe fn Coord_YCell_6(mut coord: i64) -> i16 {
    return ((((unsafe { Coord_Y_2(coord) }) as i32) / (256)) as i16);
}
pub unsafe fn Coord_Fraction_7(mut coord: i64) -> i64 {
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
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_SNOW: TheaterType = 4;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 5;
pub const TheaterType_THEATER_COUNT: TheaterType = 6;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type LayerType = c_char;
pub const LayerType_LAYER_NONE: LayerType = -1;
pub const LayerType_LAYER_SURFACE: LayerType = 0;
pub const LayerType_LAYER_GROUND: LayerType = 1;
pub const LayerType_LAYER_AIR: LayerType = 2;
pub const LayerType_LAYER_TOP: LayerType = 3;
pub const LayerType_LAYER_COUNT: LayerType = 4;
pub const LayerType_LAYER_FIRST: LayerType = 0;
pub type StructType = c_char;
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
pub const HousesType_HOUSE_COUNT: HousesType = 16;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Pipe {
    pub Buffer: [u8; 65536],
    pub Length: i32,
}
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Pipe = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Straw {
    pub Buffer: [u8; 65536],
    pub Length: i32,
    pub Pos: i32,
}
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Straw = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_ObjectClass_ptr_ {
    pub Items: [*mut ObjectClass; 64],
    pub Count_: i32,
}
impl Default for DynamicVectorClass_ObjectClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_ObjectClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for RGBClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RGBClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_9 = u32;
pub const anon_9_COLOR_COUNT: anon_9 = 256;
#[repr(C)]
#[derive(Copy, Clone)]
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
pub unsafe fn Set(this: *mut Self) {}
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
pub unsafe fn Get_Offset(this: *mut Self) -> *mut u8 {
        return if !((*this).Buffer).is_null() {
            (*(*this).Buffer).Data.as_mut_ptr()
        } else {
            std::ptr::null_mut()
        };
    }
pub unsafe fn Lock(this: *mut Self) -> bool {
        (*record_18_get_mut())
            .LockCalls
            .postfix_inc();
        return true;
    }
pub unsafe fn Unlock(this: *mut Self) {}
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicBufferClass {
    pub Buffer: *mut GraphicBufferClass,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Data: [u8; 65536],
}
impl GraphicBufferClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut width: i32,
        mut height: i32,
        mut data: *mut c_void,
    ) {
        (&raw mut (*this).Data).write([0_u8; 65536]);
        {
            let mut __tmp_1 = { ((*this).Data.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_1 as *mut u8;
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
pub unsafe fn Draw_Stamp(
        this: *mut Self,
        mut data: *const c_void,
        mut icon: i32,
        mut x: i32,
        mut y: i32,
        mut remap: *mut c_void,
        mut window: i32,
    ) {
        (*record_18_get_mut())
            .DrawStampCalls
            .postfix_inc();
    }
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
        (*record_18_get_mut())
            .BlitCalls
            .postfix_inc();
        (*record_18_get_mut()).LastBlitSX = sx;
        (*record_18_get_mut()).LastBlitSY = sy;
        (*record_18_get_mut()).LastBlitDX = dx;
        (*record_18_get_mut()).LastBlitDY = dy;
        (*record_18_get_mut()).LastBlitW = w;
        (*record_18_get_mut()).LastBlitH = h;
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BufferClass {
    pub Data: [u8; 65536],
    pub Size: i32,
}
impl BufferClass {
pub unsafe fn construct(this: *mut Self, mut size: i32) {
        (&raw mut (*this).Data).write([0_u8; 65536]);
        (&raw mut (*this).Size).write(size);
        {
            let mut __tmp_3 = { ((*this).Data.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_3 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 65536]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_3
        };
    }
pub unsafe fn Get_Buffer(this: *mut Self) -> *mut u8 {
        return (*this).Data.as_mut_ptr();
    }
pub unsafe fn To_Page(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
        page: *mut GraphicViewPortClass,
    ) {
        (*record_18_get_mut())
            .ToPageCalls
            .postfix_inc();
    }
}
impl Default for BufferClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub FileName: [c_char; 256],
}
impl CCFileClass {
pub unsafe fn construct_1(this: *mut Self, mut filename: *const c_char) {
        (&raw mut (*this).FileName).write([(0 as c_char); 256]);
        if !(filename).is_null() {
            (unsafe {
                cnc_sprintf(
                    (*this).FileName.as_mut_ptr() as *mut c_char,
                    c"%s".as_ptr(),
                    Box::new([CrtArg::Str(filename)]),
                )
            });
        } else {
            (*this).FileName[(0) as usize] = (0 as c_char);
        }
    }
pub unsafe fn Is_Available(this: *mut Self) -> bool {
        return (((*record_18_get_mut()).FileAvailable)
            != (0));
    }
pub unsafe fn Read(this: *mut Self, mut buffer: *mut c_void, mut size: i64) -> i64 {
        (*record_18_get_mut())
            .FileReadCalls
            .postfix_inc();
        let mut n: i64 = if ((size)
            < ((*record_18_get_mut()).FileFillLen as i64))
        {
            size
        } else {
            ((*record_18_get_mut()).FileFillLen as i64)
        };
        if (!(buffer).is_null()) && ((n) > (0_i64)) {
            {
                let mut __tmp_8 = { (n as usize) };
                if __tmp_8 != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        ((*record_18_get_mut())
                            .FileFill
                            .as_mut_ptr() as *const c_void),
                        buffer,
                        __tmp_8,
                    )
                }
                buffer
            };
        }
        return n;
    }
pub unsafe fn Write(this: *mut Self, mut buffer: *const c_void, mut size: i64) -> i64 {
        (*record_18_get_mut())
            .FileWriteCalls
            .postfix_inc();
        return size;
    }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TemplateTypeClass {
    pub TypeId: i32,
}
impl Default for TemplateTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SmudgeTypeClass {
    pub TypeId: i32,
}
impl Default for SmudgeTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OverlayTypeClass {
    pub IsTheater: bool,
    pub TypeId: i32,
}
impl Default for OverlayTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DisplayClass {}
#[repr(C)]
#[derive(Copy, Clone)]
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
pub struct ObjectClass {
    pub IsActive: bool,
    pub IsTechnoFlag: bool,
    pub Strength: i32,
    pub CenterCoord: i64,
    pub TargetValue: i64,
}
impl ObjectClass {
pub unsafe fn Is_Techno(this: *const Self) -> bool {
        return (*this).IsTechnoFlag;
    }
pub unsafe fn Center_Coord(this: *const Self) -> i64 {
        return (*this).CenterCoord;
    }
pub unsafe fn As_Target(this: *const Self) -> i64 {
        return (*this).TargetValue;
    }
pub unsafe fn Take_Damage(
        this: *mut Self,
        mut damage: i32,
        mut distance: i32,
        mut warhead: i32,
        mut attacker: *mut c_void,
        mut force: i32,
    ) {
        (*record_18_get_mut())
            .TakeDamageCalls
            .postfix_inc();
        (*record_18_get_mut()).LastDamage = damage;
        (*record_18_get_mut()).LastDamageDist = distance;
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
pub struct TechnoClass {
    pub IsActive: bool,
    pub IsTechnoFlag: bool,
    pub Strength: i32,
    pub CenterCoord: i64,
    pub TargetValue: i64,
    pub Coord: i64,
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingClass {
    pub IsActive: bool,
    pub IsTechnoFlag: bool,
    pub Strength: i32,
    pub CenterCoord: i64,
    pub TargetValue: i64,
    pub Coord: i64,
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
#[derive(Copy, Clone, Default)]
pub struct HouseClass {}
#[repr(C)]
#[derive(Copy, Clone)]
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
pub unsafe fn Coord_To_Pixel(this: *mut Self, mut coord: i64, mut x: *mut i32, mut y: *mut i32) {
        (*x) = (unsafe { Lepton_To_Pixel_3((unsafe { Coord_X_1(coord) })) });
        (*y) = (unsafe { Lepton_To_Pixel_3((unsafe { Coord_Y_2(coord) })) });
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self, mut redraw: bool) {
        (*record_18_get_mut())
            .FlagRedrawCalls
            .postfix_inc();
    }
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
#[derive(Copy, Clone)]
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
    pub LutFill: [i64; 64],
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
                LutFill: [0_i64; 64],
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct record_18_SyncCell<T>(T);
impl<T> std::ops::Deref for record_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for record_18_SyncCell<T> {}
unsafe impl<T> Send for record_18_SyncCell<T> {}

unsafe fn __static_init_record_18() -> record_18_SyncCell<VortexStubRecord> {
    record_18_SyncCell(unsafe {  <VortexStubRecord>::default() 
    })
}

/// The static, initialised exactly once.
pub static record_18: std::sync::OnceLock<record_18_SyncCell<VortexStubRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn record_18_get() -> &'static VortexStubRecord {
    &record_18.get_or_init(|| unsafe { __static_init_record_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn record_18_get_mut() -> &'static mut VortexStubRecord {
    let cell = record_18.get_or_init(|| unsafe { __static_init_record_18() });
    &mut (*(cell as *const record_18_SyncCell<VortexStubRecord> as *mut record_18_SyncCell<VortexStubRecord>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPageBuffer_19_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPageBuffer_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPageBuffer_19_SyncCell<T> {}
unsafe impl<T> Send for LogicPageBuffer_19_SyncCell<T> {}

unsafe fn __static_init_LogicPageBuffer_19() -> LogicPageBuffer_19_SyncCell<GraphicBufferClass> {
    LogicPageBuffer_19_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LogicPageBuffer_19: std::sync::OnceLock<LogicPageBuffer_19_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPageBuffer_19_get() -> &'static GraphicBufferClass {
    &LogicPageBuffer_19.get_or_init(|| unsafe { __static_init_LogicPageBuffer_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPageBuffer_19_get_mut() -> &'static mut GraphicBufferClass {
    let cell = LogicPageBuffer_19.get_or_init(|| unsafe { __static_init_LogicPageBuffer_19() });
    &mut (*(cell as *const LogicPageBuffer_19_SyncCell<GraphicBufferClass> as *mut LogicPageBuffer_19_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPageInstance_20_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPageInstance_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPageInstance_20_SyncCell<T> {}
unsafe impl<T> Send for LogicPageInstance_20_SyncCell<T> {}

unsafe fn __static_init_LogicPageInstance_20() -> LogicPageInstance_20_SyncCell<GraphicViewPortClass> {
    LogicPageInstance_20_SyncCell(unsafe { 
        {
            let mut __v: GraphicViewPortClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static LogicPageInstance_20: std::sync::OnceLock<LogicPageInstance_20_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_20_get() -> &'static GraphicViewPortClass {
    &LogicPageInstance_20.get_or_init(|| unsafe { __static_init_LogicPageInstance_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPageInstance_20_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = LogicPageInstance_20.get_or_init(|| unsafe { __static_init_LogicPageInstance_20() });
    &mut (*(cell as *const LogicPageInstance_20_SyncCell<GraphicViewPortClass> as *mut LogicPageInstance_20_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LutData_21_SyncCell<T>(T);
impl<T> std::ops::Deref for LutData_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LutData_21_SyncCell<T> {}
unsafe impl<T> Send for LutData_21_SyncCell<T> {}

unsafe fn __static_init_LutData_21() -> LutData_21_SyncCell<[u8; 65536]> {
    LutData_21_SyncCell(unsafe {  [0_u8; 65536] 
    })
}

/// The static, initialised exactly once.
pub static LutData_21: std::sync::OnceLock<LutData_21_SyncCell<[u8; 65536]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LutData_21_get() -> &'static [u8; 65536] {
    &LutData_21.get_or_init(|| unsafe { __static_init_LutData_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LutData_21_get_mut() -> &'static mut [u8; 65536] {
    let cell = LutData_21.get_or_init(|| unsafe { __static_init_LutData_21() });
    &mut (*(cell as *const LutData_21_SyncCell<[u8; 65536]> as *mut LutData_21_SyncCell<[u8; 65536]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TemplateTable_22_SyncCell<T>(T);
impl<T> std::ops::Deref for TemplateTable_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TemplateTable_22_SyncCell<T> {}
unsafe impl<T> Send for TemplateTable_22_SyncCell<T> {}

unsafe fn __static_init_TemplateTable_22() -> TemplateTable_22_SyncCell<[TemplateTypeClass; 256]> {
    TemplateTable_22_SyncCell(unsafe { 
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: TemplateTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static TemplateTable_22: std::sync::OnceLock<TemplateTable_22_SyncCell<[TemplateTypeClass; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TemplateTable_22_get() -> &'static [TemplateTypeClass; 256] {
    &TemplateTable_22.get_or_init(|| unsafe { __static_init_TemplateTable_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TemplateTable_22_get_mut() -> &'static mut [TemplateTypeClass; 256] {
    let cell = TemplateTable_22.get_or_init(|| unsafe { __static_init_TemplateTable_22() });
    &mut (*(cell as *const TemplateTable_22_SyncCell<[TemplateTypeClass; 256]> as *mut TemplateTable_22_SyncCell<[TemplateTypeClass; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SmudgeTable_23_SyncCell<T>(T);
impl<T> std::ops::Deref for SmudgeTable_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SmudgeTable_23_SyncCell<T> {}
unsafe impl<T> Send for SmudgeTable_23_SyncCell<T> {}

unsafe fn __static_init_SmudgeTable_23() -> SmudgeTable_23_SyncCell<[SmudgeTypeClass; 256]> {
    SmudgeTable_23_SyncCell(unsafe { 
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: SmudgeTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static SmudgeTable_23: std::sync::OnceLock<SmudgeTable_23_SyncCell<[SmudgeTypeClass; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTable_23_get() -> &'static [SmudgeTypeClass; 256] {
    &SmudgeTable_23.get_or_init(|| unsafe { __static_init_SmudgeTable_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SmudgeTable_23_get_mut() -> &'static mut [SmudgeTypeClass; 256] {
    let cell = SmudgeTable_23.get_or_init(|| unsafe { __static_init_SmudgeTable_23() });
    &mut (*(cell as *const SmudgeTable_23_SyncCell<[SmudgeTypeClass; 256]> as *mut SmudgeTable_23_SyncCell<[SmudgeTypeClass; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlayTable_24_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlayTable_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlayTable_24_SyncCell<T> {}
unsafe impl<T> Send for OverlayTable_24_SyncCell<T> {}

unsafe fn __static_init_OverlayTable_24() -> OverlayTable_24_SyncCell<[OverlayTypeClass; 256]> {
    OverlayTable_24_SyncCell(unsafe { 
        std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: OverlayTypeClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static OverlayTable_24: std::sync::OnceLock<OverlayTable_24_SyncCell<[OverlayTypeClass; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlayTable_24_get() -> &'static [OverlayTypeClass; 256] {
    &OverlayTable_24.get_or_init(|| unsafe { __static_init_OverlayTable_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlayTable_24_get_mut() -> &'static mut [OverlayTypeClass; 256] {
    let cell = OverlayTable_24.get_or_init(|| unsafe { __static_init_OverlayTable_24() });
    &mut (*(cell as *const OverlayTable_24_SyncCell<[OverlayTypeClass; 256]> as *mut OverlayTable_24_SyncCell<[OverlayTypeClass; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ObjectTable_25_SyncCell<T>(T);
impl<T> std::ops::Deref for ObjectTable_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ObjectTable_25_SyncCell<T> {}
unsafe impl<T> Send for ObjectTable_25_SyncCell<T> {}

unsafe fn __static_init_ObjectTable_25() -> ObjectTable_25_SyncCell<[ObjectClass; 64]> {
    ObjectTable_25_SyncCell(unsafe { 
        std::array::from_fn::<_, 64, _>(|_| {
            let mut __v: ObjectClass = std::mem::zeroed();
            
            __v
        })
    
    })
}

/// The static, initialised exactly once.
pub static ObjectTable_25: std::sync::OnceLock<ObjectTable_25_SyncCell<[ObjectClass; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ObjectTable_25_get() -> &'static [ObjectClass; 64] {
    &ObjectTable_25.get_or_init(|| unsafe { __static_init_ObjectTable_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ObjectTable_25_get_mut() -> &'static mut [ObjectClass; 64] {
    let cell = ObjectTable_25.get_or_init(|| unsafe { __static_init_ObjectTable_25() });
    &mut (*(cell as *const ObjectTable_25_SyncCell<[ObjectClass; 64]> as *mut ObjectTable_25_SyncCell<[ObjectClass; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HouseTable_26_SyncCell<T>(T);
impl<T> std::ops::Deref for HouseTable_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HouseTable_26_SyncCell<T> {}
unsafe impl<T> Send for HouseTable_26_SyncCell<T> {}

unsafe fn __static_init_HouseTable_26() -> HouseTable_26_SyncCell<[HouseClass; 32]> {
    HouseTable_26_SyncCell(unsafe {  [<HouseClass>::default(); 32] 
    })
}

/// The static, initialised exactly once.
pub static HouseTable_26: std::sync::OnceLock<HouseTable_26_SyncCell<[HouseClass; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_26_get() -> &'static [HouseClass; 32] {
    &HouseTable_26.get_or_init(|| unsafe { __static_init_HouseTable_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HouseTable_26_get_mut() -> &'static mut [HouseClass; 32] {
    let cell = HouseTable_26.get_or_init(|| unsafe { __static_init_HouseTable_26() });
    &mut (*(cell as *const HouseTable_26_SyncCell<[HouseClass; 32]> as *mut HouseTable_26_SyncCell<[HouseClass; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LutDummy_27_SyncCell<T>(T);
impl<T> std::ops::Deref for LutDummy_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LutDummy_27_SyncCell<T> {}
unsafe impl<T> Send for LutDummy_27_SyncCell<T> {}

unsafe fn __static_init_LutDummy_27() -> LutDummy_27_SyncCell<[c_char; 8]> {
    LutDummy_27_SyncCell(unsafe {  [(0 as c_char); 8] 
    })
}

/// The static, initialised exactly once.
pub static LutDummy_27: std::sync::OnceLock<LutDummy_27_SyncCell<[c_char; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LutDummy_27_get() -> &'static [c_char; 8] {
    &LutDummy_27.get_or_init(|| unsafe { __static_init_LutDummy_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LutDummy_27_get_mut() -> &'static mut [c_char; 8] {
    let cell = LutDummy_27.get_or_init(|| unsafe { __static_init_LutDummy_27() });
    &mut (*(cell as *const LutDummy_27_SyncCell<[c_char; 8]> as *mut LutDummy_27_SyncCell<[c_char; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_15_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_15_SyncCell<T> {}
unsafe impl<T> Send for Map_15_SyncCell<T> {}

unsafe fn __static_init_Map_15() -> Map_15_SyncCell<MapClass> {
    Map_15_SyncCell(unsafe { 
    {
        let mut __v: MapClass = std::mem::zeroed();
        
        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Map_15: std::sync::OnceLock<Map_15_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_15_get() -> &'static MapClass {
    &Map_15.get_or_init(|| unsafe { __static_init_Map_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_15_get_mut() -> &'static mut MapClass {
    let cell = Map_15.get_or_init(|| unsafe { __static_init_Map_15() });
    &mut (*(cell as *const Map_15_SyncCell<MapClass> as *mut Map_15_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GamePalette_10_SyncCell<T>(T);
impl<T> std::ops::Deref for GamePalette_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GamePalette_10_SyncCell<T> {}
unsafe impl<T> Send for GamePalette_10_SyncCell<T> {}

unsafe fn __static_init_GamePalette_10() -> GamePalette_10_SyncCell<PaletteClass> {
    GamePalette_10_SyncCell(unsafe { 
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static GamePalette_10: std::sync::OnceLock<GamePalette_10_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_10_get() -> &'static PaletteClass {
    &GamePalette_10.get_or_init(|| unsafe { __static_init_GamePalette_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GamePalette_10_get_mut() -> &'static mut PaletteClass {
    let cell = GamePalette_10.get_or_init(|| unsafe { __static_init_GamePalette_10() });
    &mut (*(cell as *const GamePalette_10_SyncCell<PaletteClass> as *mut GamePalette_10_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_11_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_11_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_11_SyncCell<T> {}

unsafe fn __static_init_LogicPage_11() -> LogicPage_11_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_11_SyncCell(unsafe { 
        (&raw mut (*LogicPageInstance_20_get_mut())
            as *mut GraphicViewPortClass)
    
    })
}

/// The static, initialised exactly once.
pub static LogicPage_11: std::sync::OnceLock<LogicPage_11_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_11_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_11.get_or_init(|| unsafe { __static_init_LogicPage_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_11_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_11.get_or_init(|| unsafe { __static_init_LogicPage_11() });
    &mut (*(cell as *const LogicPage_11_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_11_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_16_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_16_SyncCell<T> {}
unsafe impl<T> Send for WindowList_16_SyncCell<T> {}

unsafe fn __static_init_WindowList_16() -> WindowList_16_SyncCell<[[i32; 4]; 16]> {
    WindowList_16_SyncCell(unsafe {  [[0_i32; 4]; 16] 
    })
}

/// The static, initialised exactly once.
pub static WindowList_16: std::sync::OnceLock<WindowList_16_SyncCell<[[i32; 4]; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_16_get() -> &'static [[i32; 4]; 16] {
    &WindowList_16.get_or_init(|| unsafe { __static_init_WindowList_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_16_get_mut() -> &'static mut [[i32; 4]; 16] {
    let cell = WindowList_16.get_or_init(|| unsafe { __static_init_WindowList_16() });
    &mut (*(cell as *const WindowList_16_SyncCell<[[i32; 4]; 16]> as *mut WindowList_16_SyncCell<[[i32; 4]; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Frame_17_SyncCell<T>(T);
impl<T> std::ops::Deref for Frame_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Frame_17_SyncCell<T> {}
unsafe impl<T> Send for Frame_17_SyncCell<T> {}

unsafe fn __static_init_Frame_17() -> Frame_17_SyncCell<i32> {
    Frame_17_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static Frame_17: std::sync::OnceLock<Frame_17_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Frame_17_get() -> &'static i32 {
    &Frame_17.get_or_init(|| unsafe { __static_init_Frame_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Frame_17_get_mut() -> &'static mut i32 {
    let cell = Frame_17.get_or_init(|| unsafe { __static_init_Frame_17() });
    &mut (*(cell as *const Frame_17_SyncCell<i32> as *mut Frame_17_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsTheaterShape_12_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTheaterShape_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTheaterShape_12_SyncCell<T> {}
unsafe impl<T> Send for IsTheaterShape_12_SyncCell<T> {}

unsafe fn __static_init_IsTheaterShape_12() -> IsTheaterShape_12_SyncCell<bool> {
    IsTheaterShape_12_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static IsTheaterShape_12: std::sync::OnceLock<IsTheaterShape_12_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_12_get() -> &'static bool {
    &IsTheaterShape_12.get_or_init(|| unsafe { __static_init_IsTheaterShape_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTheaterShape_12_get_mut() -> &'static mut bool {
    let cell = IsTheaterShape_12.get_or_init(|| unsafe { __static_init_IsTheaterShape_12() });
    &mut (*(cell as *const IsTheaterShape_12_SyncCell<bool> as *mut IsTheaterShape_12_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlayerPtr_14_SyncCell<T>(T);
impl<T> std::ops::Deref for PlayerPtr_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlayerPtr_14_SyncCell<T> {}
unsafe impl<T> Send for PlayerPtr_14_SyncCell<T> {}

unsafe fn __static_init_PlayerPtr_14() -> PlayerPtr_14_SyncCell<*mut HouseClass> {
    PlayerPtr_14_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static PlayerPtr_14: std::sync::OnceLock<PlayerPtr_14_SyncCell<*mut HouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_14_get() -> &'static *mut HouseClass {
    &PlayerPtr_14.get_or_init(|| unsafe { __static_init_PlayerPtr_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlayerPtr_14_get_mut() -> &'static mut *mut HouseClass {
    let cell = PlayerPtr_14.get_or_init(|| unsafe { __static_init_PlayerPtr_14() });
    &mut (*(cell as *const PlayerPtr_14_SyncCell<*mut HouseClass> as *mut PlayerPtr_14_SyncCell<*mut HouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitShadow_13_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitShadow_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitShadow_13_SyncCell<T> {}
unsafe impl<T> Send for UnitShadow_13_SyncCell<T> {}

unsafe fn __static_init_UnitShadow_13() -> UnitShadow_13_SyncCell<i32> {
    UnitShadow_13_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static UnitShadow_13: std::sync::OnceLock<UnitShadow_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitShadow_13_get() -> &'static i32 {
    &UnitShadow_13.get_or_init(|| unsafe { __static_init_UnitShadow_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitShadow_13_get_mut() -> &'static mut i32 {
    let cell = UnitShadow_13.get_or_init(|| unsafe { __static_init_UnitShadow_13() });
    &mut (*(cell as *const UnitShadow_13_SyncCell<i32> as *mut UnitShadow_13_SyncCell<i32>)).0
}
pub unsafe fn Distance_28(mut coord1: i64, mut coord2: i64) -> i32 {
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
    (*record_18_get_mut())
        .RandomCalls
        .postfix_inc();
    let mut v: i32 = (*record_18_get_mut()).RandomValue;
    if ((v) < (min)) {
        v = min;
    }
    if ((v) > (max)) {
        v = max;
    }
    return v;
}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, mut source: *const c_void, mut size: i32) -> i32 {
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
                        as *mut c_void)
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
    pub unsafe fn Get(this: *mut Self, mut dest: *mut c_void, mut size: i32) -> i32 {
        let mut avail: i32 = (((*this).Length) - ((*this).Pos));
        let mut n: i32 = if ((size) < (avail)) { size } else { avail };
        if ((n) < (0)) {
            n = 0;
        }
        if ((n) > (0)) {
            {
                let mut __tmp_6 = {
                    ((*this).Buffer.as_mut_ptr().offset(((*this).Pos) as isize)
                        as *const c_void)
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

pub unsafe fn Set_Logic_Page_30(mut page: *mut GraphicBufferClass) -> *mut GraphicBufferClass {
    let mut old: *mut GraphicViewPortClass =
        (*LogicPage_11_get_mut());
    (*LogicPageInstance_20_get_mut()).Buffer = page;
    (*LogicPage_11_get_mut()) =
        (&raw mut (*LogicPageInstance_20_get_mut())
            as *mut GraphicViewPortClass);
    return (old as *mut GraphicBufferClass);
}
pub unsafe fn Set_Logic_Page_31(mut page: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    let mut old: *mut GraphicViewPortClass =
        (*LogicPage_11_get_mut());
    (*LogicPage_11_get_mut()) = page;
    return old;
}

impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        (*record_18_get_mut())
            .MFCDCalls
            .postfix_inc();
        if !((*record_18_get_mut()).MFCDPresent != 0) {
            return std::ptr::null();
        }
        {
            let mut byte_0 = ((*LutData_21_get_mut()).as_mut_ptr()
                as *mut c_void) as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 65536]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((*LutData_21_get_mut()).as_mut_ptr()
                as *mut c_void)
        };
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < ((*record_18_get_mut()).LutFillLen))
                && ((i) < (64))
            {
                'for_body: {
                    let mut v: i64 = (*record_18_get_mut())
                        .LutFill[(i) as usize];
                    (*LutData_21_get_mut())
                        [((i) * (3)) as usize] = (((v) & (255_i64)) as u8);
                    (*LutData_21_get_mut())
                        [(((i) * (3)) + (1)) as usize] = ((((v) >> (8)) & (255_i64)) as u8);
                    (*LutData_21_get_mut())
                        [(((i) * (3)) + (2)) as usize] = ((((v) >> (16)) & (255_i64)) as u8);
                }
                i.postfix_inc();
            }
        }
        return ((*LutData_21_get_mut()).as_mut_ptr()
            as *const c_void);
    }
}
impl TemplateTypeClass {
pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return if ((*record_18_get_mut()).TemplateImagePresent
            != 0)
        {
            ((*LutDummy_27_get_mut()).as_mut_ptr()
                as *const c_void)
        } else {
            std::ptr::null()
        };
    }
pub unsafe fn As_Reference(mut type_: i32) -> *const TemplateTypeClass {
        let mut idx: i32 = ((type_) & (255));
        (*TemplateTable_22_get_mut())[(idx) as usize].TypeId =
            type_;
        return &(*TemplateTable_22_get_mut())[(idx) as usize];
    }
}

impl SmudgeTypeClass {
pub unsafe fn Draw_It(this: *const Self, mut x: i32, mut y: i32, mut data: i32) {
        (*record_18_get_mut())
            .SmudgeDrawCalls
            .postfix_inc();
    }
pub unsafe fn As_Reference(mut type_: i32) -> *const SmudgeTypeClass {
        let mut idx: i32 = ((type_) & (255));
        (*SmudgeTable_23_get_mut())[(idx) as usize].TypeId =
            type_;
        return &(*SmudgeTable_23_get_mut())[(idx) as usize];
    }
}

impl OverlayTypeClass {
pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return ((*LutDummy_27_get_mut()).as_mut_ptr()
            as *const c_void);
    }
pub unsafe fn As_Reference(mut type_: i32) -> *const OverlayTypeClass {
        let mut idx: i32 = ((type_) & (255));
        (*OverlayTable_24_get_mut())[(idx) as usize].TypeId =
            type_;
        return &(*OverlayTable_24_get_mut())[(idx) as usize];
    }
}

pub unsafe fn CC_Draw_Shape_32(
    mut data: *const c_void,
    mut frame: i32,
    mut x: i32,
    mut y: i32,
    mut window: i32,
    mut flags: i32,
    mut remap: *const c_void,
    mut shadow: i32,
) {
    (*record_18_get_mut())
        .CCDrawShapeCalls
        .postfix_inc();
    (*record_18_get_mut()).LastShapeFrame = frame;
}
impl CellClass {
pub unsafe fn Clear_Icon(this: *const Self) -> i32 {
        return (*record_18_get_mut()).ClearIconValue;
    }
pub unsafe fn Redraw_Objects(this: *mut Self) {
        (*record_18_get_mut())
            .RedrawObjectsCalls
            .postfix_inc();
    }
}

impl TechnoClass {
    pub unsafe fn Electric_Zap(
        this: *mut Self,
        mut target: i64,
        mut distance: i32,
        mut window: i32,
        mut from: i64,
        mut remap: *mut u8,
    ) {
        (*record_18_get_mut())
            .ElectricZapCalls
            .postfix_inc();
    }
}
pub unsafe fn As_Target_33(mut coord: i64) -> i64 {
    return (coord as i64);
}
pub unsafe fn As_Object_34(mut target: i64) -> *mut ObjectClass {
    let mut idx: i64 = (((target as usize) as i64) % (64_i64));
    if ((idx) < (0_i64)) {
        idx += 64_i64;
    }
    return (&mut (*ObjectTable_25_get_mut())[(idx) as usize]
        as *mut ObjectClass);
}
pub unsafe fn Target_Legal_35(mut target: i64) -> bool {
    return ((target) != (0_i64));
}
pub unsafe fn Sound_Effect_36(mut sound: i32, mut coord: i64) {
    (*record_18_get_mut())
        .SoundCalls
        .postfix_inc();
    (*record_18_get_mut()).LastSound = sound;
    (*record_18_get_mut()).LastSoundCoord =
        ((coord as i64) as i32);
}
impl HouseClass {
pub unsafe fn Remap_Table(
        this: *mut Self,
        mut disc: bool,
        mut type_: i32,
    ) -> *mut c_void {
        return ((*LutDummy_27_get_mut()).as_mut_ptr()
            as *mut c_void);
    }
pub unsafe fn As_Pointer(mut house: HousesType) -> *mut HouseClass {
        let mut idx: i32 = (house as i32);
        if ((idx) < (0)) || ((idx) >= (32)) {
            return std::ptr::null_mut();
        }
        return (&mut (*HouseTable_26_get_mut())[(idx) as usize]
            as *mut HouseClass);
    }
}

pub unsafe fn CNC_VORTEX_Record_Get_37() -> *mut VortexStubRecord {
    return (&raw mut (*record_18_get_mut())
        as *mut VortexStubRecord);
}
pub unsafe fn CNC_VORTEX_Record_Reset_38() {
    {
        let mut byte_0 = ((&raw mut (*record_18_get_mut())
            as *mut VortexStubRecord) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<VortexStubRecord>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*record_18_get_mut())
            as *mut VortexStubRecord) as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*Map_15_get_mut())
            as *mut MapClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<MapClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Map_15_get_mut()) as *mut MapClass)
            as *mut c_void)
    };
    {
        let mut byte_0 = ((&raw mut (*GamePalette_10_get_mut())
            as *mut PaletteClass) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<PaletteClass>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*GamePalette_10_get_mut())
            as *mut PaletteClass) as *mut c_void)
    };
    {
        let mut byte_0 = ((*WindowList_16_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 4]; 16]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*WindowList_16_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*ObjectTable_25_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[ObjectClass; 64]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*ObjectTable_25_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*ObjectTable_25_get_mut())[(i) as usize]
                    .IsActive = true;
            }
            i.postfix_inc();
        }
    }
    {
        let mut byte_0 = ((*HouseTable_26_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[HouseClass; 32]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*HouseTable_26_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*Frame_17_get_mut()) = 0;
    (*PlayerPtr_14_get_mut()) = std::ptr::null_mut();
    (*IsTheaterShape_12_get_mut()) = false;
    (*LogicPageInstance_20_get_mut()).Buffer =
        (&raw mut (*LogicPageBuffer_19_get_mut())
            as *mut GraphicBufferClass);
    (*LogicPageInstance_20_get_mut()).X = 0;
    (*LogicPageInstance_20_get_mut()).Y = 0;
    (*LogicPageInstance_20_get_mut()).Width = 0;
    (*LogicPageInstance_20_get_mut()).Height = 0;
    (*LogicPage_11_get_mut()) =
        (&raw mut (*LogicPageInstance_20_get_mut())
            as *mut GraphicViewPortClass);
}
pub unsafe fn CNC_VORTEX_Random_Set_39(mut value: i32) {
    (*record_18_get_mut()).RandomValue = value;
}
pub unsafe fn CNC_VORTEX_Frame_Set_40(mut value: i32) {
    (*record_18_get_mut()).FrameValue = value;
    (*Frame_17_get_mut()) = value;
}
pub unsafe fn CNC_VORTEX_MFCD_Set_41(mut present: i32) {
    (*record_18_get_mut()).MFCDPresent = present;
}
pub unsafe fn CNC_VORTEX_TemplateImage_Set_42(mut present: i32) {
    (*record_18_get_mut()).TemplateImagePresent = present;
}
pub unsafe fn CNC_VORTEX_File_Set_43(mut available: i32, mut fill: *const u8, mut fill_len: i32) {
    (*record_18_get_mut()).FileAvailable = available;
    (*record_18_get_mut()).FileFillLen = 0;
    if (!(fill).is_null()) && ((fill_len) > (0)) {
        let mut n: i32 = if ((fill_len) > (4096)) {
            4096
        } else {
            fill_len
        };
        {
            let mut __tmp_9 = { (fill as *const c_void) };
            let mut __tmp_10 = { (n as usize) };
            if __tmp_10 != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_9,
                    ((*record_18_get_mut())
                        .FileFill
                        .as_mut_ptr() as *mut c_void),
                    __tmp_10,
                )
            }
            ((*record_18_get_mut())
                .FileFill
                .as_mut_ptr() as *mut c_void)
        };
        (*record_18_get_mut()).FileFillLen = n;
    }
}
pub unsafe fn CNC_VORTEX_ClearIcon_Set_44(mut value: i32) {
    (*record_18_get_mut()).ClearIconValue = value;
}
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
#[derive(Clone)]
pub struct ChronalVortexClass {
    pub Position: i64,
    pub AnimateDir: i32,
    pub AnimateFrame: i32,
    pub Animate: i32,
    pub State: ChronalVortexClass_AnimStateType,
    pub VortexRemapTables: [[u8; 256]; 16],
    pub LightningRemap: [u8; 256],
    pub VortexFlags: i32,
    pub Theater: TheaterType,
    pub LastAttackFrame: i32,
    pub ZapFrame: i32,
    pub TargetObject: i64,
    pub TargetDistance: i32,
    pub HiddenFrame: i32,
    pub XDir: i32,
    pub YDir: i32,
    pub DesiredXDir: i32,
    pub DesiredYDir: i32,
    pub Range: i32,
    pub Speed: i32,
    pub Damage: i32,
    pub RenderBuffer: *mut GraphicBufferClass,
}
impl ChronalVortexClass {
pub unsafe fn Is_Active(this: *mut Self) -> bool {
        return ((((((*this).VortexFlags << 31) >> 31))) != 0);
    }
pub unsafe fn Get_Position(this: *mut Self) -> i64 {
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
pub unsafe fn Appear(this: *mut Self, mut coordinate: i64) {
        if (((((*this).VortexFlags << 31) >> 31)) != 0) {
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
        (*this).VortexFlags = ((*this).VortexFlags & !1_i32) | (((((true as i32)) as i32) & 1) << 0);
        (*this).Animate = 0;
        (*this).VortexFlags = ((*this).VortexFlags & !2_i32) | (((((false as i32)) as i32) & 1) << 1);
        (*this).LastAttackFrame = (*Frame_17_get_mut());
        (*this).TargetObject = 0_i64;
        (*this).ZapFrame = 0;
        (*this).VortexFlags = ((*this).VortexFlags & !8_i32) | (((((false as i32)) as i32) & 1) << 3);
        (*this).VortexFlags = ((*this).VortexFlags & !4_i32) | (((((false as i32)) as i32) & 1) << 2);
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
pub unsafe fn Disappear(this: *mut Self) {
        if (((((*this).VortexFlags << 28) >> 31)) != 0) {
            (*this).VortexFlags = ((*this).VortexFlags & !1_i32) | (((((false as i32)) as i32) & 1) << 0);
        } else {
            (*this).VortexFlags = ((*this).VortexFlags & !2_i32) | (((((true as i32)) as i32) & 1) << 1);
        }
    }
pub unsafe fn Hide(this: *mut Self) {
        if !(((((*this).VortexFlags << 30) >> 31)) != 0) {
            (*this).VortexFlags = ((*this).VortexFlags & !4_i32) | (((((true as i32)) as i32) & 1) << 2);
        }
    }
pub unsafe fn Show(this: *mut Self) {
        if !(((((*this).VortexFlags << 30) >> 31)) != 0) {
            if (((((*this).VortexFlags << 28) >> 31)) != 0) {
                (*this).VortexFlags = ((*this).VortexFlags & !8_i32) | (((((false as i32)) as i32) & 1) << 3);
                (*this).VortexFlags = ((*this).VortexFlags & !4_i32) | (((((false as i32)) as i32) & 1) << 2);
                (*this).AnimateFrame = 0;
                (*this).State = ChronalVortexClass_AnimStateType_STATE_GROW;
                (*this).XDir = 0;
                (*this).YDir = 0;
            } else {
                (*this).VortexFlags = ((*this).VortexFlags & !4_i32) | (((((false as i32)) as i32) & 1) << 2);
                if (((*this).State as i32)
                    == (ChronalVortexClass_AnimStateType_STATE_SHRINK as i32))
                {
                    (*this).State = ChronalVortexClass_AnimStateType_STATE_GROW;
                    (*this).AnimateFrame = ((16) - ((*this).AnimateFrame));
                }
            }
        }
    }
pub unsafe fn Stop(this: *mut Self) {
        if (((((*this).VortexFlags << 31) >> 31)) != 0) {
            (*this).VortexFlags = ((*this).VortexFlags & !1_i32) | (((((false as i32)) as i32) & 1) << 0);
        }
    }
pub unsafe fn Load(this: *mut Self, file: *mut Straw) {
        if !((*this).RenderBuffer).is_null() {
            {
                let mut __p = (*this).RenderBuffer;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
        (unsafe {
            Straw::Get(
                &raw mut (*file),
                (this as *mut c_void),
                (::std::mem::size_of::<ChronalVortexClass>() as i32),
            )
        });
    }
pub unsafe fn Save(this: *mut Self, file: *mut Pipe) {
        let mut save_ptr: *mut GraphicBufferClass = std::ptr::null_mut();
        if !((*this).RenderBuffer).is_null() {
            save_ptr = (*this).RenderBuffer;
            (*this).RenderBuffer = std::ptr::null_mut();
        }
        (unsafe {
            Pipe::Put(
                &raw mut (*file),
                (this as *const c_void),
                (::std::mem::size_of::<ChronalVortexClass>() as i32),
            )
        });
        if !(save_ptr).is_null() {
            (*this).RenderBuffer = save_ptr;
        }
    }
pub unsafe fn AI(this: *mut Self) {
        let mut chance: i32 = 0_i32;
        if (((((*this).VortexFlags << 31) >> 31)) != 0) {
            (unsafe { ChronalVortexClass::Movement(this) });
            (unsafe { ChronalVortexClass::Zap_Target(this) });
            if (((((*this).VortexFlags << 28) >> 31)) != 0)
                && (((*Frame_17_get_mut())
                    - ((*this).HiddenFrame))
                    > (50))
            {
                chance = (unsafe { Random_Pick_29(0, 2000) });
                if ((chance)
                    <= ((*Frame_17_get_mut())
                        - ((*this).HiddenFrame)))
                {
                    (unsafe { ChronalVortexClass::Show(this) });
                }
            } else {
                if (((*this).Animate) == (0)) {
                    (*this).AnimateFrame += (*this).AnimateDir;
                    if (((*this).AnimateFrame) > (16)) {
                        (*this).AnimateFrame = 1;
                        if (((((*this).VortexFlags << 30) >> 31)) != 0) {
                            if (((*this).State as i32)
                                == (ChronalVortexClass_AnimStateType_STATE_SHRINK as i32))
                            {
                                (unsafe { ChronalVortexClass::Set_Redraw(this) });
                                (*this).VortexFlags = ((*this).VortexFlags & !1_i32) | (((((false as i32)) as i32) & 1) << 0);
                                (*this).AnimateFrame = 0;
                            } else {
                                (unsafe { ChronalVortexClass::Attack(this) });
                                (*this).State = ChronalVortexClass_AnimStateType_STATE_SHRINK;
                            }
                        } else {
                            if (((((*this).VortexFlags << 29) >> 31)) != 0) {
                                if (((*this).State as i32)
                                    == (ChronalVortexClass_AnimStateType_STATE_SHRINK as i32))
                                {
                                    (unsafe { ChronalVortexClass::Set_Redraw(this) });
                                    (*this).VortexFlags = ((*this).VortexFlags & !4_i32) | (((((false as i32)) as i32) & 1) << 2);
                                    (*this).VortexFlags = ((*this).VortexFlags & !8_i32) | (((((true as i32)) as i32) & 1) << 3);
                                    (*this).HiddenFrame =
                                        (*Frame_17_get_mut());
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
unsafe fn Movement(this: *mut Self) {
        let mut newpick: bool = true;
        let mut x: i16 = (unsafe { Coord_X_1((*this).Position) });
        let mut y: i16 = (unsafe { Coord_Y_2((*this).Position) });
        x = ((x as i32) + (*this).XDir) as i16;
        y = ((y as i32) + (*this).YDir) as i16;
        (*this).Position = (unsafe { XY_Coord_0(x, y) });
        if ((x as i32)
            > ((256)
                * ((((*Map_15_get_mut()).MapCellX)
                    + ((*Map_15_get_mut()).MapCellWidth))
                    - (4))))
        {
            newpick = false;
            if (((*this).DesiredXDir) > (0)) {
                (*this).DesiredXDir = -(*this).DesiredXDir;
            }
        }
        if ((y as i32)
            > ((256)
                * ((((*Map_15_get_mut()).MapCellY)
                    + ((*Map_15_get_mut()).MapCellHeight))
                    - (4))))
        {
            newpick = false;
            if (((*this).DesiredYDir) > (0)) {
                (*this).DesiredYDir = -(*this).DesiredYDir;
            }
        }
        if ((x as i32)
            < (((256) * ((*Map_15_get_mut()).MapCellX))
                + ((2) * (256))))
        {
            newpick = false;
            if (((*this).DesiredXDir) < (0)) {
                (*this).DesiredXDir = -(*this).DesiredXDir;
            }
        }
        if ((y as i32)
            < (((256) * ((*Map_15_get_mut()).MapCellY))
                + ((2) * (256))))
        {
            newpick = false;
            if (((*this).DesiredYDir) < (0)) {
                (*this).DesiredYDir = -(*this).DesiredYDir;
            }
        }
        if (((*this).State as i32) == (ChronalVortexClass_AnimStateType_STATE_ROTATE as i32))
            || (((((*this).VortexFlags << 28) >> 31)) != 0)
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
pub unsafe fn Set_Target(this: *mut Self, mut target: *mut ObjectClass) {
        if (((((*this).VortexFlags << 31) >> 31)) != 0) {
            (*this).ZapFrame = 0;
            (*this).TargetObject = 0_i64;
            if !((target).is_null()) {
                (*this).TargetObject =
                    (unsafe { ObjectClass::As_Target(&raw const (*(target).cast_const())) });
            }
            (*this).LastAttackFrame = (*Frame_17_get_mut());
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
unsafe fn Attack(this: *mut Self) {
        let mut distance: i32 = 0_i32;
        let mut x: i32 = (unsafe { Lepton_To_Pixel_3((unsafe { Coord_X_1((*this).Position) })) });
        let mut y: i32 = (unsafe { Lepton_To_Pixel_3((unsafe { Coord_Y_2((*this).Position) })) });
        x += 32;
        y += 12;
        let mut lx: i16 = (unsafe { Pixel_To_Lepton_4(x) });
        let mut ly: i16 = (unsafe { Pixel_To_Lepton_4(y) });
        let mut here: i64 = (unsafe { XY_Coord_0(lx, ly) });
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_ObjectClass_ptr_::Count(
                        &raw const (*Map_15_get_mut()).Layer
                            [(LayerType_LAYER_GROUND) as usize],
                    )
                }))
            {
                'for_body: {
                    let mut obj: *mut ObjectClass = (*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_4(
                            &raw mut (*Map_15_get_mut()).Layer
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
            > ((*Frame_17_get_mut())
                - ((*this).LastAttackFrame)))
        {
            return;
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (unsafe {
                    DynamicVectorClass_ObjectClass_ptr_::Count(
                        &raw const (*Map_15_get_mut()).Layer
                            [(LayerType_LAYER_GROUND) as usize],
                    )
                }))
            {
                'for_body: {
                    let mut obj: *mut ObjectClass = (*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_4(
                            &raw mut (*Map_15_get_mut()).Layer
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
unsafe fn Zap_Target(this: *mut Self) {
        if ((!(((((*this).VortexFlags << 28) >> 31)) != 0)) && (unsafe { Target_Legal_35((*this).TargetObject) }))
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
            let mut here: i64 = (unsafe { XY_Coord_0(lx, ly) });
            let mut temptech: *mut TechnoClass = {
                let mut __p: *mut BuildingClass = Box::leak(Box::new(std::mem::zeroed()));
                BuildingClass::construct(
                    __p,
                    (StructType_STRUCT_TESLA as i32),
                    HousesType_HOUSE_GOOD,
                );
                __p as *mut TechnoClass
            };
            if !((temptech).is_null()) {
                (*temptech).Coord = here;
                let mut obj: *mut ObjectClass = (unsafe { As_Object_34((*this).TargetObject) });
                let mut target: i64 = (unsafe {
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
                    let mut __p = temptech;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                (unsafe {
                    MapClass::Flag_To_Redraw(
                        &raw mut (*Map_15_get_mut()),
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
                    (*this).TargetObject = 0_i64;
                }
            }
            if ((unsafe { Random_Pick_29(0, 2) }) == (2)) {
                (unsafe { ChronalVortexClass::Hide(this) });
            }
        }
    }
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
        let mut destbuf: BufferClass = std::mem::zeroed();
    BufferClass::construct(&raw mut destbuf, ((width) * (height)));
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
                            'loop__2: while ((xx) < ((destx) + (dest_width))) {
                                'for_body_2: {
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
pub unsafe fn Render(this: *mut Self) {
        if (((((*this).VortexFlags << 31) >> 31)) != 0) && (!(((((*this).VortexFlags << 28) >> 31)) != 0)) {
            let mut fname: [c_char; 80] = [(0 as c_char); 80];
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
                cnc_sprintf(
                    fname.as_mut_ptr(),
                    c"HOLE%04d.lut".as_ptr(),
                    Box::new([(frame).into()]),
                )
            });
            let mut lut_ptr: *const c_void =
                (unsafe { MFCD::Retrieve((fname.as_mut_ptr()).cast_const()) });
            if !(lut_ptr).is_null() {
                if !(!((*this).RenderBuffer).is_null()) {
                    (*this).RenderBuffer = {
                        let mut __p: *mut GraphicBufferClass =
                            Box::leak(Box::new(std::mem::zeroed()));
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
                    (unsafe { Set_Logic_Page_30((*this).RenderBuffer) } as *mut GraphicViewPortClass);
                let mut wx: i32 = (*WindowList_16_get_mut())
                    [(2) as usize][(0) as usize];
                let mut wy: i32 = (*WindowList_16_get_mut())
                    [(2) as usize][(1) as usize];
                let mut ww: i32 = (*WindowList_16_get_mut())
                    [(2) as usize][(2) as usize];
                let mut wh: i32 = (*WindowList_16_get_mut())
                    [(2) as usize][(3) as usize];
                (*WindowList_16_get_mut())[(2) as usize]
                    [(0) as usize] = 0;
                (*WindowList_16_get_mut())[(2) as usize]
                    [(1) as usize] = 0;
                (*WindowList_16_get_mut())[(2) as usize]
                    [(2) as usize] = (unsafe {
                    GraphicBufferClass::Get_Width(&raw const (*((*this).RenderBuffer).cast_const()))
                });
                (*WindowList_16_get_mut())[(2) as usize]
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
                                'loop__3: while ((x) < (4)) {
                                    'for_body_3: {
                                        cell = (unsafe {
                                            XY_Cell_8(((xc as i32) + (x)), ((yc as i32) + (y)))
                                        });
                                        if ((cell as i32) != (-1_i32)) {
                                            cellptr = (&mut (*(unsafe {
                                                MapClass::operator_index_2(
                                                    &raw mut (*Map_15_get_mut()),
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
                                                (*IsTheaterShape_12_get_mut()) = (*otype).IsTheater;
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
                                                        (*UnitShadow_13_get_mut()),
                                                    )
                                                });
                                                (*IsTheaterShape_12_get_mut()) = false;
                                            }
                                            if (*cellptr).IsFlagged {
                                                let mut flag_remap: *const c_void =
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
                                                        ((*Frame_17_get_mut()) % (14)),
                                                        ((x) + ((24) / (2))),
                                                        ((y) + ((24) / (2))),
                                                        2,
                                                        (((1) | (4)) | (8)),
                                                        flag_remap,
                                                        (*UnitShadow_13_get_mut()),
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
                (*WindowList_16_get_mut())[(2) as usize]
                    [(0) as usize] = wx;
                (*WindowList_16_get_mut())[(2) as usize]
                    [(1) as usize] = wy;
                (*WindowList_16_get_mut())[(2) as usize]
                    [(2) as usize] = ww;
                (*WindowList_16_get_mut())[(2) as usize]
                    [(3) as usize] = wh;
                (unsafe {
                    let _inbuffer: *mut GraphicViewPortClass = ((*this).RenderBuffer as *mut GraphicViewPortClass);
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
                        (_inbuffer as *mut GraphicViewPortClass),
                        _x,
                        _y,
                        64,
                        64,
                        (lut_ptr as *mut u8),
                    )
                });
                let mut render_pos: i64 = (unsafe {
                    XY_Coord_0(
                        (((xc as i32) * (256)) as i16),
                        (((yc as i32) * (256)) as i16),
                    )
                });
                let mut x: i32 = 0_i32;
                let mut y: i32 = 0_i32;
                (unsafe {
                    MapClass::Coord_To_Pixel(
                        &raw mut (*Map_15_get_mut()),
                        render_pos,
                        &mut x,
                        &mut y,
                    )
                });
                let mut target: GraphicViewPortClass = std::mem::zeroed();
    GraphicViewPortClass::construct_1(&raw mut target, 
                        (unsafe {
                            GraphicViewPortClass::Get_Graphic_Buffer(
                                &raw mut (*(*LogicPage_11_get_mut())),
                            )
                        }),
                        0,
                        (unsafe {
                            GraphicViewPortClass::Get_YPos(
                                &raw const (*(*LogicPage_11_get_mut())
                                .cast_const()),
                            )
                        }),
                        (unsafe {
                            Lepton_To_Pixel_3(
                                ((*Map_15_get_mut())
                                    .TacLeptonWidth as i16),
                            )
                        }),
                        (unsafe {
                            Lepton_To_Pixel_3(
                                ((*Map_15_get_mut())
                                    .TacLeptonHeight as i16),
                            )
                        })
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
pub unsafe fn Set_Redraw(this: *mut Self) {
        if (((((*this).VortexFlags << 31) >> 31)) != 0) {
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
                            'loop__4: while ((x) < ((xc as i32) + (4))) {
                                'for_body_4: {
                                    cell = (unsafe { XY_Cell_8(x, y) });
                                    if ((cell as i32) != (-1_i32)) {
                                        (unsafe {
                                            CellClass::Redraw_Objects(
                                                &raw mut (*(unsafe {
                                                    MapClass::operator_index_2(
                                                        &raw mut (*Map_15_get_mut()),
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
pub unsafe fn Setup_Remap_Tables(this: *mut Self, mut theater: TheaterType) {
        let mut i: i32 = 0_i32;
        if ((theater as i32) != ((*this).Theater as i32)) {
            (*this).Theater = theater;
            let mut file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut file, 
                    ((*_remaps_47_get_mut())
                        [((*this).Theater as i32) as usize]
                        .as_mut_ptr())
                    .cast_const()
                );
            if (unsafe { CCFileClass::Is_Available(&raw mut file) }) {
                (unsafe {
                    CCFileClass::Read(
                        &raw mut file,
                        ((*this).VortexRemapTables.as_mut_ptr() as *mut c_void),
                        (((16) * (256)) as i64),
                    )
                });
            } else {
                i = 0;
                'loop_: while ((i) < (16)) {
                    'for_body: {
                        (unsafe {
                            let _dest: *mut c_void = ((&mut (*this).VortexRemapTables
                                [(i) as usize][(0) as usize]
                                as *mut u8)
                                as *mut c_void);
                            let _frac: i32 = ((240) - (((i) * (256)) / (16)));
                            ChronalVortexClass::Build_Fading_Table(
                                this,
                                &(*GamePalette_10_get_mut()),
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
                        ((*this).VortexRemapTables.as_mut_ptr() as *const c_void),
                        (((16) * (256)) as i64),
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
unsafe fn Build_Fading_Table(
        this: *mut Self,
        palette: *const PaletteClass,
        mut dest: *mut c_void,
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
                                'loop__5: while ((id) < (anon_9_COLOR_COUNT as i32)) {
                                    'for_body_5: {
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
pub unsafe fn Detach(this: *mut Self, mut target: i64) {
        if (unsafe { Target_Legal_35(target) }) && ((target) == ((*this).TargetObject)) {
            (unsafe { ChronalVortexClass::Set_Target(this, std::ptr::null_mut()) });
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ChronalVortex_45_SyncCell<T>(T);
impl<T> std::ops::Deref for ChronalVortex_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ChronalVortex_45_SyncCell<T> {}
unsafe impl<T> Send for ChronalVortex_45_SyncCell<T> {}

unsafe fn __static_init_ChronalVortex_45() -> ChronalVortex_45_SyncCell<ChronalVortexClass> {
    ChronalVortex_45_SyncCell(unsafe { 
        {
            let mut __static = {
                let mut __v: ChronalVortexClass = std::mem::zeroed();
                
                __v
            };
            register_static_destructor(|| {
                });
            __static
        }
    
    })
}

/// The static, initialised exactly once.
pub static ChronalVortex_45: std::sync::OnceLock<ChronalVortex_45_SyncCell<ChronalVortexClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ChronalVortex_45_get() -> &'static ChronalVortexClass {
    &ChronalVortex_45.get_or_init(|| unsafe { __static_init_ChronalVortex_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ChronalVortex_45_get_mut() -> &'static mut ChronalVortexClass {
    let cell = ChronalVortex_45.get_or_init(|| unsafe { __static_init_ChronalVortex_45() });
    &mut (*(cell as *const ChronalVortex_45_SyncCell<ChronalVortexClass> as *mut ChronalVortex_45_SyncCell<ChronalVortexClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _remaps_47_SyncCell<T>(T);
impl<T> std::ops::Deref for _remaps_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _remaps_47_SyncCell<T> {}
unsafe impl<T> Send for _remaps_47_SyncCell<T> {}

unsafe fn __static_init__remaps_47() -> _remaps_47_SyncCell<[[c_char; 13]; 3]> {
    _remaps_47_SyncCell(unsafe { 
        [
            std::mem::transmute(*b"TEMP_VTX.PAL\0"),
            std::mem::transmute(*b"SNOW_VTX.PAL\0"),
            std::mem::transmute(*b"INTR_VTX.PAL\0"),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _remaps_47: std::sync::OnceLock<_remaps_47_SyncCell<[[c_char; 13]; 3]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _remaps_47_get() -> &'static [[c_char; 13]; 3] {
    &_remaps_47.get_or_init(|| unsafe { __static_init__remaps_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _remaps_47_get_mut() -> &'static mut [[c_char; 13]; 3] {
    let cell = _remaps_47.get_or_init(|| unsafe { __static_init__remaps_47() });
    &mut (*(cell as *const _remaps_47_SyncCell<[[c_char; 13]; 3]> as *mut _remaps_47_SyncCell<[[c_char; 13]; 3]>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *record_18_get();
    *LogicPageBuffer_19_get();
    *LogicPageInstance_20_get();
    *LutData_21_get();
    *TemplateTable_22_get();
    *SmudgeTable_23_get();
    *OverlayTable_24_get();
    *ObjectTable_25_get();
    *HouseTable_26_get();
    *LutDummy_27_get();
    *Map_15_get();
    *GamePalette_10_get();
    *LogicPage_11_get();
    *WindowList_16_get();
    *Frame_17_get();
    *IsTheaterShape_12_get();
    *PlayerPtr_14_get();
    *UnitShadow_13_get();
    let _ = ChronalVortex_45_get();
}

pub fn register_static_destructor(_f: fn()) {}
