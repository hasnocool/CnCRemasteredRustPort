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
pub const DirType_DIR_SW_X1: DirType = 152;
pub const DirType_DIR_SW_X2: DirType = 144;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 254;
pub unsafe fn Coord_X_0(mut coord: u32) -> i32 {
    return ((((((coord) as i64) & (65535_i64)) as u16) as i16) as i32);
}
pub unsafe fn Coord_Y_1(mut coord: u32) -> i32 {
    return (((((coord) as u64) >> (16)) as i16) as i32);
}
pub unsafe fn Cell_X_2(mut cell: i16) -> i32 {
    return (((cell as u32) & (63_u32)) as i32);
}
pub unsafe fn Cell_Y_3(mut cell: i16) -> i32 {
    return (((cell as u32) >> (6)) as i32);
}
pub unsafe fn Coord_Cell_4(mut coord: u32) -> i16 {
    return ((((((*(((&mut coord as *mut u32) as *mut u16).offset((1) as isize))) as i32)
        & (65280))
        >> (2))
        | ((*(((&mut coord as *mut u32) as *mut u8).offset((1) as isize))) as i32))
        as i16);
}
pub unsafe fn Distance_5(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = ((unsafe { Coord_Y_1(coord1) }) - (unsafe { Coord_Y_1(coord2) }));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = ((unsafe { Coord_X_0(coord1) }) - (unsafe { Coord_X_0(coord2) }));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return ((diff1) + ((diff2) >> (1)));
    }
    return ((diff2) + ((diff1) >> (1)));
}
pub unsafe fn Distance_6(mut coord1: i16, mut coord2: i16) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = ((unsafe { Cell_Y_3(coord1) }) - (unsafe { Cell_Y_3(coord2) }));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = ((unsafe { Cell_X_2(coord1) }) - (unsafe { Cell_X_2(coord2) }));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return ((diff1) + ((diff2) >> (1)));
    }
    return ((diff2) + ((diff1) >> (1)));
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
    pub Size: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingClass {
    pub IsActive: u32,
    pub Class: *const BuildingTypeClass,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AbstractTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
pub unsafe fn construct_1(this: *mut Self, mut name: i32, mut ini: *const c_char) {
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
pub unsafe fn Set_Name(this: *const Self, mut buf: *const c_char) {
        (unsafe {
            let ___dest: *mut c_char = ((*this).IniName.as_ptr() as *mut c_char);
            let ___n: usize = ::std::mem::size_of::<[c_char; 9]>();
            cnc_strncpy(___dest, buf, ___n)
        });
        (*(&raw const (*this).IniName
            [((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))])
            .cast_mut()) = ('\0' as c_char);
    }
pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_ABSTRACTTYPE;
    }
pub unsafe fn Coord_Fixup(&self, mut coord: u32) -> u32 {
        return coord;
    }
pub unsafe fn Full_Name(&self) -> i32 {
        return self.Name;
    }
pub unsafe fn Get_Ownable(&self) -> u16 {
        return 65535_u16;
    }
}
impl Default for AbstractTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct AbstractClass {
    pub Coord: u32,
    pub IsActive: u32,
    pub IsRecentlyCreated: u32,
    pub SaveLoadPadding: [u8; 8],
}
impl AbstractClass {
pub unsafe fn Direction_6(this: *const Self, mut object: *const AbstractClass) -> DirType {
        return (unsafe {
            Direction_8(
                (unsafe { (*this).Center_Coord() }),
                (unsafe { (*object).Target_Coord() }),
            )
        });
    }
pub unsafe fn Direction_7(this: *const Self, mut coord: u32) -> DirType {
        return (unsafe { Direction_8((unsafe { (*this).Center_Coord() }), coord) });
    }
pub unsafe fn Direction_8(this: *const Self, mut target: u16) -> DirType {
        return (unsafe {
            Direction_8(
                (unsafe { (*this).Center_Coord() }),
                (unsafe { As_Coord_9(target) }),
            )
        });
    }
pub unsafe fn Direction_9(this: *const Self, mut cell: i16) -> DirType {
        return (unsafe {
            Direction_10(
                (unsafe { Coord_Cell_4((unsafe { (*this).Center_Coord() })) }),
                cell,
            )
        });
    }
pub unsafe fn Distance_11(this: *const Self, mut coord: u32) -> i32 {
        return (unsafe { Distance_5((unsafe { (*this).Center_Coord() }), coord) });
    }
pub unsafe fn Distance_12(this: *const Self, mut cell: i16) -> i32 {
        return (unsafe {
            Distance_6(
                (unsafe { Coord_Cell_4((unsafe { (*this).Center_Coord() })) }),
                cell,
            )
        });
    }
pub unsafe fn Distance_13(this: *const Self, mut object: *const AbstractClass) -> i32 {
        return (unsafe {
            Distance_5(
                (unsafe { (*this).Center_Coord() }),
                (unsafe { (*object).Target_Coord() }),
            )
        });
    }
pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = (true as u32);
        (*this).IsRecentlyCreated = (true as u32);
    }
pub unsafe fn Distance_10(this: *const Self, mut target: u16) -> i32 {
        let mut obj: *mut BuildingClass = (unsafe { As_Building_11(target, true) });
        let mut dist: i32 =
            (unsafe { AbstractClass::Distance_11(this, (unsafe { As_Coord_9(target) })) });
        if (!(obj).is_null()) && ((*obj).IsActive != 0) {
            dist -= (((unsafe { BuildingTypeClass::Width(&raw const (*(*obj).Class)) })
                + (unsafe { BuildingTypeClass::Height(&raw const (*(*obj).Class)) }))
                * ((256) / (4)));
            if ((dist) < (0)) {
                dist = 0;
            }
        }
        return (dist);
    }
pub unsafe fn Delete_This(this: *mut Self) {
        let mut this_ptr: *mut u32 = (this as *mut u32);
        let mut vtable_ptr: u32 = (*this_ptr);
        (unsafe { CNC_Abstract_Destruct_12((this as *mut c_void)) });
        (*this_ptr) = vtable_ptr;
    }
}

impl BuildingTypeClass {
pub unsafe fn Width(this: *const Self) -> i32 {
        return ((*width_13_get_mut())
            [((*this).Size) as usize]);
    }
pub unsafe fn Height(this: *const Self) -> i32 {
        return ((*height_14_get_mut())
            [((*this).Size) as usize]);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct width_13_SyncCell<T>(T);
impl<T> std::ops::Deref for width_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for width_13_SyncCell<T> {}
unsafe impl<T> Send for width_13_SyncCell<T> {}

unsafe fn __static_init_width_13() -> width_13_SyncCell<[i32; 9]> {
    width_13_SyncCell(unsafe {  [1, 2, 1, 2, 2, 3, 3, 4, 5] 
    })
}

/// The static, initialised exactly once.
pub static width_13: std::sync::OnceLock<width_13_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn width_13_get() -> &'static [i32; 9] {
    &width_13.get_or_init(|| unsafe { __static_init_width_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn width_13_get_mut() -> &'static mut [i32; 9] {
    let cell = width_13.get_or_init(|| unsafe { __static_init_width_13() });
    &mut (*(cell as *const width_13_SyncCell<[i32; 9]> as *mut width_13_SyncCell<[i32; 9]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct height_14_SyncCell<T>(T);
impl<T> std::ops::Deref for height_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for height_14_SyncCell<T> {}
unsafe impl<T> Send for height_14_SyncCell<T> {}

unsafe fn __static_init_height_14() -> height_14_SyncCell<[i32; 9]> {
    height_14_SyncCell(unsafe {  [1, 1, 2, 2, 3, 2, 3, 2, 5] 
    })
}

/// The static, initialised exactly once.
pub static height_14: std::sync::OnceLock<height_14_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn height_14_get() -> &'static [i32; 9] {
    &height_14.get_or_init(|| unsafe { __static_init_height_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn height_14_get_mut() -> &'static mut [i32; 9] {
    let cell = height_14.get_or_init(|| unsafe { __static_init_height_14() });
    &mut (*(cell as *const height_14_SyncCell<[i32; 9]> as *mut height_14_SyncCell<[i32; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SLOTS_15_SyncCell<T>(T);
impl<T> std::ops::Deref for SLOTS_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SLOTS_15_SyncCell<T> {}
unsafe impl<T> Send for SLOTS_15_SyncCell<T> {}

unsafe fn __static_init_SLOTS_15() -> SLOTS_15_SyncCell<i32> {
    SLOTS_15_SyncCell(unsafe {  4 
    })
}

/// The static, initialised exactly once.
pub static SLOTS_15: std::sync::OnceLock<SLOTS_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SLOTS_15_get() -> &'static i32 {
    &SLOTS_15.get_or_init(|| unsafe { __static_init_SLOTS_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SLOTS_15_get_mut() -> &'static mut i32 {
    let cell = SLOTS_15.get_or_init(|| unsafe { __static_init_SLOTS_15() });
    &mut (*(cell as *const SLOTS_15_SyncCell<i32> as *mut SLOTS_15_SyncCell<i32>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Fixture_16 {
    pub Target: [u16; 4],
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
struct World_17_SyncCell<T>(T);
impl<T> std::ops::Deref for World_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for World_17_SyncCell<T> {}
unsafe impl<T> Send for World_17_SyncCell<T> {}

unsafe fn __static_init_World_17() -> World_17_SyncCell<Fixture_16> {
    World_17_SyncCell(unsafe {  <Fixture_16>::default() 
    })
}

/// The static, initialised exactly once.
pub static World_17: std::sync::OnceLock<World_17_SyncCell<Fixture_16>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn World_17_get() -> &'static Fixture_16 {
    &World_17.get_or_init(|| unsafe { __static_init_World_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn World_17_get_mut() -> &'static mut Fixture_16 {
    let cell = World_17.get_or_init(|| unsafe { __static_init_World_17() });
    &mut (*(cell as *const World_17_SyncCell<Fixture_16> as *mut World_17_SyncCell<Fixture_16>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DestructCalls_18_SyncCell<T>(T);
impl<T> std::ops::Deref for DestructCalls_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DestructCalls_18_SyncCell<T> {}
unsafe impl<T> Send for DestructCalls_18_SyncCell<T> {}

unsafe fn __static_init_DestructCalls_18() -> DestructCalls_18_SyncCell<i32> {
    DestructCalls_18_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static DestructCalls_18: std::sync::OnceLock<DestructCalls_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DestructCalls_18_get() -> &'static i32 {
    &DestructCalls_18.get_or_init(|| unsafe { __static_init_DestructCalls_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DestructCalls_18_get_mut() -> &'static mut i32 {
    let cell = DestructCalls_18.get_or_init(|| unsafe { __static_init_DestructCalls_18() });
    &mut (*(cell as *const DestructCalls_18_SyncCell<i32> as *mut DestructCalls_18_SyncCell<i32>)).0
}
pub unsafe fn Clear_World_19() {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*SLOTS_15_get_mut())) {
            'for_body: {
                (*World_17_get_mut()).Target[(i) as usize] =
                    0_u16;
                (*World_17_get_mut()).Coord[(i) as usize] =
                    0_u32;
                (*World_17_get_mut()).Kind[(i) as usize] = 0;
                (*World_17_get_mut()).BuildingActive
                    [(i) as usize] = 0;
                (*World_17_get_mut()).BuildingSize
                    [(i) as usize] = 0;
                (*World_17_get_mut()).Buildings
                    [(i) as usize]
                    .IsActive = 0_u32;
                (*World_17_get_mut()).Buildings
                    [(i) as usize]
                    .Class = (&mut (*World_17_get_mut()).Types
                    [(i) as usize] as *mut BuildingTypeClass)
                    .cast_const();
                (*World_17_get_mut()).Types[(i) as usize]
                    .Size = 0;
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn As_Building_11(mut target: u16, mut check_active: bool) -> *mut BuildingClass {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*SLOTS_15_get_mut())) {
            'for_body: {
                if (((*World_17_get_mut()).Kind[(i) as usize])
                    == (2))
                    && (((*World_17_get_mut()).Target
                        [(i) as usize] as i32)
                        == (target as i32))
                {
                    let mut building: *mut BuildingClass =
                        (&mut (*World_17_get_mut()).Buildings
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
pub unsafe fn As_Coord_9(mut target: u16) -> u32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*SLOTS_15_get_mut())) {
            'for_body: {
                if (((*World_17_get_mut()).Target[(i) as usize]
                    as i32)
                    == (target as i32))
                    && (((*World_17_get_mut()).Kind
                        [(i) as usize])
                        != (0))
                {
                    return ((*World_17_get_mut()).Coord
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
pub unsafe fn CNC_Abstract_Destruct_12(mut object: *mut c_void) {
    (*DestructCalls_18_get_mut()).postfix_inc();
    (*(object as *mut u32)) = 1515870810_u32;
}
pub unsafe fn CNC_AbstractCpp_World_Reset_20() {
    (unsafe { Clear_World_19() });
}
pub unsafe fn CNC_AbstractCpp_Set_Coord_Target_21(mut slot: i32, mut target: u16, mut coord: u32) {
    if ((slot) < (0)) || ((slot) >= (*SLOTS_15_get_mut())) {
        return;
    }
    (*World_17_get_mut()).Target[(slot) as usize] = target;
    (*World_17_get_mut()).Coord[(slot) as usize] = coord;
    (*World_17_get_mut()).Kind[(slot) as usize] = 1;
}
pub unsafe fn CNC_AbstractCpp_Set_Building_Target_22(
    mut slot: i32,
    mut target: u16,
    mut active: i32,
    mut size: i32,
    mut coord: u32,
) {
    if ((slot) < (0)) || ((slot) >= (*SLOTS_15_get_mut())) {
        return;
    }
    (*World_17_get_mut()).Target[(slot) as usize] = target;
    (*World_17_get_mut()).Coord[(slot) as usize] = coord;
    (*World_17_get_mut()).Kind[(slot) as usize] = 2;
    (*World_17_get_mut()).BuildingActive[(slot) as usize] =
        active;
    (*World_17_get_mut()).BuildingSize[(slot) as usize] = size;
    (*World_17_get_mut()).Types[(slot) as usize].Size = size;
    (*World_17_get_mut()).Buildings[(slot) as usize]
        .IsActive = if (active != 0) { 1_u32 } else { 0_u32 };
    (*World_17_get_mut()).Buildings[(slot) as usize].Class =
        (&mut (*World_17_get_mut()).Types[(slot) as usize]
            as *mut BuildingTypeClass)
            .cast_const();
}
pub unsafe fn CNC_AbstractCpp_Destruct_Calls_23() -> i32 {
    return (*DestructCalls_18_get_mut());
}
pub unsafe fn CNC_AbstractCpp_Destruct_Reset_24() {
    (*DestructCalls_18_get_mut()) = 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    *SLOTS_15_get();
    *World_17_get();
    *DestructCalls_18_get();
}


// ---------------------------------------------------------------------------
// The module's own virtual members, de-virtualised as their shipped bodies.
// cpp2rust leaves a virtual inline member of the module's own class as a
// method call with no body; these are `ABSTRACT.H:86-104`'s bodies.
// ---------------------------------------------------------------------------

impl AbstractClass {
    /// `ABSTRACT.H:93`: the virtual centre coordinate is the object's `Coord`.
    pub unsafe fn Center_Coord(&self) -> u32 {
        self.Coord
    }

    /// `ABSTRACT.H:94`: the virtual target coordinate is the same point.
    pub unsafe fn Target_Coord(&self) -> u32 {
        self.Coord
    }

    /// `ABSTRACT.H:86`: the base owner is `HOUSE_NONE`.
    pub unsafe fn Owner(&self) -> HousesType {
        HousesType_HOUSE_NONE
    }

    /// `ABSTRACT.H:110`: the base refuses nothing.
    pub unsafe fn Can_Enter_Cell(&self, _cell: i16, _facing: FacingType) -> MoveType {
        MoveType_MOVE_OK
    }

    /// `ABSTRACT.H:115`: the base has no AI.
    pub unsafe fn AI(&mut self) {}
}

// ---------------------------------------------------------------------------
// Stable names for the lowered closure. cpp2rust numbers functions per
// translation unit, and the crate wrapper must not depend on those numbers.
// ---------------------------------------------------------------------------

pub unsafe fn cnc_world_reset() {
    CNC_AbstractCpp_World_Reset_20()
}

pub unsafe fn cnc_set_coord_target(slot: i32, target: u16, coord: u32) {
    CNC_AbstractCpp_Set_Coord_Target_21(slot, target, coord)
}

pub unsafe fn cnc_set_building_target(
    slot: i32,
    target: u16,
    active: i32,
    size: i32,
    coord: u32,
) {
    CNC_AbstractCpp_Set_Building_Target_22(slot, target, active, size, coord)
}

pub unsafe fn cnc_destruct_calls() -> i32 {
    CNC_AbstractCpp_Destruct_Calls_23()
}

pub unsafe fn cnc_destruct_reset() {
    CNC_AbstractCpp_Destruct_Reset_24()
}

pub unsafe fn cnc_distance_target(this: *const AbstractClass, target: u16) -> i32 {
    AbstractClass::Distance_10(this, target)
}

pub unsafe fn cnc_destroy_this(this: *mut AbstractClass) {
    AbstractClass::Delete_This(this)
}
