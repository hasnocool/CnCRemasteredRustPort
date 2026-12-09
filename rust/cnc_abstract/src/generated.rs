use std::ffi::{c_char};
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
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
pub type MoveType = u8;
pub const MoveType_MOVE_OK: MoveType = 0;
pub const MoveType_MOVE_CLOAK: MoveType = 1;
pub const MoveType_MOVE_MOVING_BLOCK: MoveType = 2;
pub const MoveType_MOVE_DESTROYABLE: MoveType = 3;
pub const MoveType_MOVE_TEMP: MoveType = 4;
pub const MoveType_MOVE_NO: MoveType = 5;
pub const MoveType_MOVE_COUNT: MoveType = 6;
pub type FacingType = c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
pub type DirType = u8;
pub const DirType_DIR_MIN: DirType = 0;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 32;
pub const DirType_DIR_E: DirType = 64;
pub const DirType_DIR_SE: DirType = 96;
pub const DirType_DIR_S: DirType = 128;
pub const DirType_DIR_SW: DirType = 160;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 255;
pub unsafe fn Build_Target_0(mut kind: RTTIType, mut value: i32) -> i32 {
    return (((((kind as i32) << (24)) as u32) | (((value as i32) as u32) & (16777215_u32)))
        as i32);
}
pub unsafe fn Coord_X_1(mut coord: u32) -> u16 {
    return (((coord) & (65535_u32)) as u16);
}
pub unsafe fn Coord_Y_2(mut coord: u32) -> u16 {
    return (((coord) >> (16)) as u16);
}
pub unsafe fn Cell_X_3(mut cell: i16) -> i32 {
    return (((cell as u32) & (63_u32)) as i32);
}
pub unsafe fn Cell_Y_4(mut cell: i16) -> i32 {
    return (((cell as u32) >> (6)) as i32);
}
pub unsafe fn Coord_Cell_5(mut coord: u32) -> i16 {
    let mut x: u8 = ((((coord) >> (8)) & (255_u32)) as u8);
    let mut y: u8 = ((((coord) >> (24)) & (255_u32)) as u8);
    return (((((y as i32) & (127)) << (7)) | ((x as i32) & (127))) as i16);
}
pub unsafe fn Distance_6(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = (((unsafe { Coord_Y_2(coord1) }) as i32) - ((unsafe { Coord_Y_2(coord2) }) as i32));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = (((unsafe { Coord_X_1(coord1) }) as i32) - ((unsafe { Coord_X_1(coord2) }) as i32));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
}
pub type BSizeType = c_char;
pub const BSizeType_BSIZE_NONE: BSizeType = -1;
pub const BSizeType_BSIZE_11: BSizeType = 0;
pub const BSizeType_BSIZE_21: BSizeType = 1;
pub const BSizeType_BSIZE_12: BSizeType = 2;
pub const BSizeType_BSIZE_22: BSizeType = 3;
pub const BSizeType_BSIZE_23: BSizeType = 4;
pub const BSizeType_BSIZE_32: BSizeType = 5;
pub const BSizeType_BSIZE_33: BSizeType = 6;
pub const BSizeType_BSIZE_42: BSizeType = 7;
pub const BSizeType_BSIZE_55: BSizeType = 8;
pub const BSizeType_BSIZE_COUNT: BSizeType = 9;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingTypeClass {
    pub Size: BSizeType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingClass {
    pub IsActive: u32,
    pub Class: *const BuildingTypeClass,
}
#[repr(C)]
#[derive(Clone)]
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
}
impl AbstractTypeClass {
pub unsafe fn construct_2(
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
pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        (&raw mut (*this).FullName).write(0_i32);
    }
pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
    }
pub unsafe fn As_Target(this: *const Self) -> i32 {
        return (unsafe {
            let _kind: RTTIType = (*this).RTTI;
            let _value: i32 = (*this).ID;
            Build_Target_0(_kind, _value)
        });
    }
pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName).as_ptr();
    }
pub unsafe fn Set_Name(this: *const Self, mut buf: *const c_char) {
        (unsafe {
            let ___dest: *mut c_char = ((*this).IniName.as_ptr() as *mut c_char);
            let ___n: usize = ::std::mem::size_of::<[c_char; 24]>();
            cnc_strncpy(___dest, buf, ___n)
        });
        (*(&raw const (*this).IniName
            [((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))])
            .cast_mut()) = ('\0' as c_char);
    }
pub unsafe fn Code_Pointers(this: *mut Self) {}
pub unsafe fn Decode_Pointers(this: *mut Self) {}
pub unsafe fn Coord_Fixup(&self, coord: u32) -> u32 {
        return (coord);
    }
pub unsafe fn Full_Name(&self) -> i32 {
        return (self.FullName);
    }
pub unsafe fn Get_Ownable(&self) -> i32 {
        return (((((((((((1_i64) << (HousesType_HOUSE_ENGLAND as i32))
            | ((1_i64) << (HousesType_HOUSE_SPAIN as i32)))
            | ((1_i64) << (HousesType_HOUSE_GREECE as i32)))
            | ((1_i64) << (HousesType_HOUSE_GERMANY as i32)))
            | ((1_i64) << (HousesType_HOUSE_FRANCE as i32)))
            | ((1_i64) << (HousesType_HOUSE_TURKEY as i32)))
            | ((1_i64) << (HousesType_HOUSE_GOOD as i32)))
            | ((((1_i64) << (HousesType_HOUSE_USSR as i32))
                | ((1_i64) << (HousesType_HOUSE_UKRAINE as i32)))
                | ((1_i64) << (HousesType_HOUSE_BAD as i32))))
            | (((((((((((1_i64) << (HousesType_HOUSE_NEUTRAL as i32))
                | ((1_i64) << (HousesType_HOUSE_JP as i32)))
                | ((1_i64) << (HousesType_HOUSE_MULTI1 as i32)))
                | ((1_i64) << (HousesType_HOUSE_MULTI2 as i32)))
                | ((1_i64) << (HousesType_HOUSE_MULTI3 as i32)))
                | ((1_i64) << (HousesType_HOUSE_MULTI4 as i32)))
                | ((1_i64) << (HousesType_HOUSE_MULTI5 as i32)))
                | ((1_i64) << (HousesType_HOUSE_MULTI6 as i32)))
                | ((1_i64) << (HousesType_HOUSE_MULTI7 as i32)))
                | ((1_i64) << (HousesType_HOUSE_MULTI8 as i32)))) as i32);
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct AbstractClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub Coord: u32,
    pub Height: i32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
}
impl AbstractClass {
pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Coord).write(4294967295_u32);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
    }
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRecentlyCreated).write(0_u32);
        (unsafe { NoInitClass::operator_call(&raw const (*x)) });
    }
pub unsafe fn As_Target(this: *const Self) -> i32 {
        return (unsafe {
            let _kind: RTTIType = (*this).RTTI;
            let _value: i32 = (*this).ID;
            Build_Target_0(_kind, _value)
        });
    }
pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
    }
pub unsafe fn Direction_10(this: *const Self, mut object: *const AbstractClass) -> DirType {
        return (unsafe {
            Direction_8(
                (unsafe { (*this).Center_Coord() }),
                (unsafe { (*object).Target_Coord() }),
            )
        });
    }
pub unsafe fn Direction_11(this: *const Self, mut coord: u32) -> DirType {
        return (unsafe { Direction_8((unsafe { (*this).Center_Coord() }), coord) });
    }
pub unsafe fn Direction_12(this: *const Self, mut target: i32) -> DirType {
        return (unsafe {
            Direction_8(
                (unsafe { (*this).Center_Coord() }),
                (unsafe { As_Coord_9(target) }),
            )
        });
    }
pub unsafe fn Direction_13(this: *const Self, mut cell: i16) -> DirType {
        return (unsafe {
            Direction_10(
                (unsafe { Coord_Cell_5((unsafe { (*this).Center_Coord() })) }),
                cell,
            )
        });
    }
pub unsafe fn Distance_15(this: *const Self, mut coord: u32) -> i32 {
        return (unsafe { Distance_6((unsafe { (*this).Center_Coord() }), coord) });
    }
pub unsafe fn Distance_16(this: *const Self, mut object: *const AbstractClass) -> i32 {
        return (unsafe {
            Distance_6(
                (unsafe { (*this).Center_Coord() }),
                (unsafe { (*object).Target_Coord() }),
            )
        });
    }
pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = (true as u32);
        (*this).IsRecentlyCreated = (true as u32);
    }
pub unsafe fn Distance_14(this: *const Self, mut target: i32) -> i32 {
        let mut obj: *mut BuildingClass = (unsafe { As_Building_11(target, true) });
        let mut dist: i32 =
            (unsafe { AbstractClass::Distance_15(this, (unsafe { As_Coord_9(target) })) });
        if (!(obj).is_null()) && ((*obj).IsActive != 0) {
            dist -= (((unsafe { BuildingTypeClass::Width(&raw const (*(*obj).Class)) })
                + (unsafe { BuildingTypeClass::Height(&raw const (*(*obj).Class), false) }))
                * ((256) / (4)));
            if ((dist) < (0)) {
                dist = 0;
            }
        }
        return (dist);
    }
}

impl BuildingTypeClass {
pub unsafe fn Width(this: *const Self) -> i32 {
        return ((*width_12_get_mut())
            [((*this).Size) as usize]);
    }
pub unsafe fn Height(this: *const Self, mut bib: bool) -> i32 {
        return ((*height_13_get_mut())
            [((*this).Size) as usize]);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct width_12_SyncCell<T>(T);
impl<T> std::ops::Deref for width_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for width_12_SyncCell<T> {}
unsafe impl<T> Send for width_12_SyncCell<T> {}

unsafe fn __static_init_width_12() -> width_12_SyncCell<[i32; 9]> {
    width_12_SyncCell(unsafe {  [1, 2, 1, 2, 2, 3, 3, 4, 5] 
    })
}

/// The static, initialised exactly once.
pub static width_12: std::sync::OnceLock<width_12_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn width_12_get() -> &'static [i32; 9] {
    &width_12.get_or_init(|| unsafe { __static_init_width_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn width_12_get_mut() -> &'static mut [i32; 9] {
    let cell = width_12.get_or_init(|| unsafe { __static_init_width_12() });
    &mut (*(cell as *const width_12_SyncCell<[i32; 9]> as *mut width_12_SyncCell<[i32; 9]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct height_13_SyncCell<T>(T);
impl<T> std::ops::Deref for height_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for height_13_SyncCell<T> {}
unsafe impl<T> Send for height_13_SyncCell<T> {}

unsafe fn __static_init_height_13() -> height_13_SyncCell<[i32; 9]> {
    height_13_SyncCell(unsafe {  [1, 1, 2, 2, 3, 2, 3, 2, 5] 
    })
}

/// The static, initialised exactly once.
pub static height_13: std::sync::OnceLock<height_13_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn height_13_get() -> &'static [i32; 9] {
    &height_13.get_or_init(|| unsafe { __static_init_height_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn height_13_get_mut() -> &'static mut [i32; 9] {
    let cell = height_13.get_or_init(|| unsafe { __static_init_height_13() });
    &mut (*(cell as *const height_13_SyncCell<[i32; 9]> as *mut height_13_SyncCell<[i32; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SLOTS_14_SyncCell<T>(T);
impl<T> std::ops::Deref for SLOTS_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SLOTS_14_SyncCell<T> {}
unsafe impl<T> Send for SLOTS_14_SyncCell<T> {}

unsafe fn __static_init_SLOTS_14() -> SLOTS_14_SyncCell<i32> {
    SLOTS_14_SyncCell(unsafe {  4 
    })
}

/// The static, initialised exactly once.
pub static SLOTS_14: std::sync::OnceLock<SLOTS_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SLOTS_14_get() -> &'static i32 {
    &SLOTS_14.get_or_init(|| unsafe { __static_init_SLOTS_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SLOTS_14_get_mut() -> &'static mut i32 {
    let cell = SLOTS_14.get_or_init(|| unsafe { __static_init_SLOTS_14() });
    &mut (*(cell as *const SLOTS_14_SyncCell<i32> as *mut SLOTS_14_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Fixture_15 {
    pub Target: [i32; 4],
    pub Coord: [u32; 4],
    pub Kind: [i32; 4],
    pub BuildingActive: [i32; 4],
    pub BuildingSize: [i32; 4],
    pub Types: [BuildingTypeClass; 4],
    pub Buildings: [BuildingClass; 4],
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct World_16_SyncCell<T>(T);
impl<T> std::ops::Deref for World_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for World_16_SyncCell<T> {}
unsafe impl<T> Send for World_16_SyncCell<T> {}

unsafe fn __static_init_World_16() -> World_16_SyncCell<Fixture_15> {
    World_16_SyncCell(unsafe {  <Fixture_15>::default() 
    })
}

/// The static, initialised exactly once.
pub static World_16: std::sync::OnceLock<World_16_SyncCell<Fixture_15>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn World_16_get() -> &'static Fixture_15 {
    &World_16.get_or_init(|| unsafe { __static_init_World_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn World_16_get_mut() -> &'static mut Fixture_15 {
    let cell = World_16.get_or_init(|| unsafe { __static_init_World_16() });
    &mut (*(cell as *const World_16_SyncCell<Fixture_15> as *mut World_16_SyncCell<Fixture_15>)).0
}
pub unsafe fn Clear_World_17() {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*SLOTS_14_get_mut())) {
            'for_body: {
                (*World_16_get_mut()).Target[(i) as usize] = 0;
                (*World_16_get_mut()).Coord[(i) as usize] =
                    0_u32;
                (*World_16_get_mut()).Kind[(i) as usize] = 0;
                (*World_16_get_mut()).BuildingActive
                    [(i) as usize] = 0;
                (*World_16_get_mut()).BuildingSize
                    [(i) as usize] = 0;
                (*World_16_get_mut()).Buildings
                    [(i) as usize]
                    .IsActive = 0_u32;
                (*World_16_get_mut()).Buildings
                    [(i) as usize]
                    .Class = (&mut (*World_16_get_mut()).Types
                    [(i) as usize] as *mut BuildingTypeClass)
                    .cast_const();
                (*World_16_get_mut()).Types[(i) as usize]
                    .Size = BSizeType_BSIZE_11;
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn As_Building_11(mut target: i32, mut check_active: bool) -> *mut BuildingClass {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*SLOTS_14_get_mut())) {
            'for_body: {
                if (((*World_16_get_mut()).Kind[(i) as usize])
                    == (2))
                    && (((*World_16_get_mut()).Target
                        [(i) as usize])
                        == (target))
                {
                    let mut building: *mut BuildingClass =
                        (&mut (*World_16_get_mut()).Buildings
                            [(i) as usize] as *mut BuildingClass);
                    if (check_active) && (!((*building).IsActive != 0)) {
                        building = std::ptr::null_mut();
                    }
                    return (building);
                }
            }
            i.postfix_inc();
        }
    }
    return std::ptr::null_mut();
}
pub unsafe fn As_Coord_9(mut target: i32) -> u32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*SLOTS_14_get_mut())) {
            'for_body: {
                if (((*World_16_get_mut()).Target
                    [(i) as usize])
                    == (target))
                    && (((*World_16_get_mut()).Kind
                        [(i) as usize])
                        != (0))
                {
                    return ((*World_16_get_mut()).Coord
                        [(i) as usize]);
                }
            }
            i.postfix_inc();
        }
    }
    return ((0) as u32);
}
pub unsafe fn Direction_8(mut _a0: u32, mut _a1: u32) -> DirType {
    return (DirType_DIR_N);
}
pub unsafe fn Direction_10(mut _a0: i16, mut _a1: i16) -> DirType {
    return (DirType_DIR_N);
}
pub unsafe fn CNC_AbstractCpp_World_Reset_18() {
    (unsafe { Clear_World_17() });
}
pub unsafe fn CNC_AbstractCpp_Set_Coord_Target_19(mut slot: i32, mut target: i32, mut coord: u32) {
    if ((slot) < (0)) || ((slot) >= (*SLOTS_14_get_mut())) {
        return;
    }
    (*World_16_get_mut()).Target[(slot) as usize] = target;
    (*World_16_get_mut()).Coord[(slot) as usize] = coord;
    (*World_16_get_mut()).Kind[(slot) as usize] = 1;
}
pub unsafe fn CNC_AbstractCpp_Set_Building_Target_20(
    mut slot: i32,
    mut target: i32,
    mut active: i32,
    mut size: i32,
    mut coord: u32,
) {
    if ((slot) < (0)) || ((slot) >= (*SLOTS_14_get_mut())) {
        return;
    }
    (*World_16_get_mut()).Target[(slot) as usize] = target;
    (*World_16_get_mut()).Coord[(slot) as usize] = coord;
    (*World_16_get_mut()).Kind[(slot) as usize] = 2;
    (*World_16_get_mut()).BuildingActive[(slot) as usize] =
        active;
    (*World_16_get_mut()).BuildingSize[(slot) as usize] = size;
    (*World_16_get_mut()).Types[(slot) as usize].Size =
        ((size) as BSizeType);
    (*World_16_get_mut()).Buildings[(slot) as usize]
        .IsActive = if (active != 0) { 1_u32 } else { 0_u32 };
    (*World_16_get_mut()).Buildings[(slot) as usize].Class =
        (&mut (*World_16_get_mut()).Types[(slot) as usize]
            as *mut BuildingTypeClass)
            .cast_const();
}
pub unsafe fn __cpp2rust_init_globals() {
    *SLOTS_14_get();
    *World_16_get();
}


// ---------------------------------------------------------------------------
// The module's own virtual members, de-virtualised as their shipped bodies.
// cpp2rust leaves a virtual inline member of the module's own class as a
// method call with no body; these are `ABSTRACT.H:96-139`'s bodies.
// ---------------------------------------------------------------------------

impl AbstractClass {
    /// `ABSTRACT.H:96`: the virtual name is the empty string.
    pub unsafe fn Name(&self) -> *const c_char {
        b"\0".as_ptr() as *const c_char
    }

    /// `ABSTRACT.H:97`: the base owner is `HOUSE_NONE`.
    pub unsafe fn Owner(&self) -> HousesType {
        HousesType_HOUSE_NONE
    }

    /// `ABSTRACT.H:111`: the virtual centre coordinate is the object's `Coord`.
    pub unsafe fn Center_Coord(&self) -> u32 {
        self.Coord
    }

    /// `ABSTRACT.H:112`: the virtual target coordinate is the same point.
    pub unsafe fn Target_Coord(&self) -> u32 {
        self.Coord
    }

    /// `ABSTRACT.H:129`: the base refuses nothing.
    pub unsafe fn Can_Enter_Cell(&self, _cell: i16, _facing: FacingType) -> MoveType {
        MoveType_MOVE_OK
    }

    /// `ABSTRACT.H:134`: the base has no AI.
    pub unsafe fn AI(&mut self) {}
}

// ---------------------------------------------------------------------------
// Stable names for the lowered closure. cpp2rust numbers functions per
// translation unit, and the crate wrapper must not depend on those numbers.
// ---------------------------------------------------------------------------

pub unsafe fn cnc_world_reset() {
    CNC_AbstractCpp_World_Reset_18()
}

pub unsafe fn cnc_set_coord_target(slot: i32, target: i32, coord: u32) {
    CNC_AbstractCpp_Set_Coord_Target_19(slot, target, coord)
}

pub unsafe fn cnc_set_building_target(
    slot: i32,
    target: i32,
    active: i32,
    size: i32,
    coord: u32,
) {
    CNC_AbstractCpp_Set_Building_Target_20(slot, target, active, size, coord)
}

pub unsafe fn cnc_distance_target(this: *const AbstractClass, target: i32) -> i32 {
    AbstractClass::Distance_14(this, target)
}
