use std::ffi::{c_char};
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
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub type WarheadType = c_char;
pub const WarheadType_WARHEAD_NONE: WarheadType = -1;
pub const WarheadType_WARHEAD_SA: WarheadType = 0;
pub const WarheadType_WARHEAD_HE: WarheadType = 1;
pub const WarheadType_WARHEAD_AP: WarheadType = 2;
pub const WarheadType_WARHEAD_FIRE: WarheadType = 3;
pub const WarheadType_WARHEAD_LASER: WarheadType = 4;
pub const WarheadType_WARHEAD_PB: WarheadType = 5;
pub const WarheadType_WARHEAD_FIST: WarheadType = 6;
pub const WarheadType_WARHEAD_FOOT: WarheadType = 7;
pub const WarheadType_WARHEAD_HOLLOW_POINT: WarheadType = 8;
pub const WarheadType_WARHEAD_SPORE: WarheadType = 9;
pub const WarheadType_WARHEAD_HEADBUTT: WarheadType = 10;
pub const WarheadType_WARHEAD_FEEDME: WarheadType = 11;
pub const WarheadType_WARHEAD_COUNT: WarheadType = 12;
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
pub unsafe fn operator_post_inc_0(f: *mut FacingType, mut _a1: i32) -> FacingType {
    let mut old: FacingType = (*f);
    (*f) = ((((*f) as i32) + (1)) as FacingType);
    return (old);
}
pub type LandType = u8;
pub const LandType_LAND_CLEAR: LandType = 0;
pub const LandType_LAND_ROAD: LandType = 1;
pub const LandType_LAND_WATER: LandType = 2;
pub const LandType_LAND_ROCK: LandType = 3;
pub const LandType_LAND_WALL: LandType = 4;
pub const LandType_LAND_TIBERIUM: LandType = 5;
pub const LandType_LAND_BEACH: LandType = 6;
pub const LandType_LAND_COUNT: LandType = 7;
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
pub type HousesType = c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_COUNT: HousesType = 3;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub unsafe fn Coord_X_1(mut coord: u32) -> i32 {
    return (((((((coord) as i32) as i64) & (65535_i64)) as u16) as i16) as i32);
}
pub unsafe fn Coord_Y_2(mut coord: u32) -> i32 {
    return (((((coord) as u32) >> (16)) as i16) as i32);
}
pub unsafe fn Coord_Cell_3(mut coord: u32) -> i16 {
    return ((((((*(((&mut coord as *mut u32) as *mut u16).offset((1) as isize))) as i32)
        & (65280))
        >> (2))
        | ((*(((&mut coord as *mut u32) as *mut u8).offset((1) as isize))) as i32))
        as i16);
}
pub unsafe fn Distance_4(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = ((unsafe { Coord_Y_2(coord1) }) - (unsafe { Coord_Y_2(coord2) }));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = ((unsafe { Coord_X_1(coord1) }) - (unsafe { Coord_X_1(coord2) }));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return ((diff1) + ((diff2) >> (1)));
    }
    return ((diff2) + ((diff1) >> (1)));
}
pub unsafe fn Fixed_To_Cardinal_5(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base as u32).wrapping_mul((fixed as u32));
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return (65535_u32);
    }
    return (((product) >> (8)) as u32);
}
pub unsafe fn Bound_6(mut original: i32, mut minval: i32, mut maxval: i32) -> i32 {
    if ((minval) >= (maxval)) {
        let mut temp: i32 = minval;
        minval = maxval;
        maxval = temp;
    }
    if ((original) <= (minval)) {
        original = minval;
    }
    if ((original) >= (maxval)) {
        original = maxval;
    }
    return (original);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCell_7_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCell_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AdjacentCell_7_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCell_7_SyncCell<T> {}

unsafe fn __static_init_AdjacentCell_7() -> AdjacentCell_7_SyncCell<[i16; 8]> {
    AdjacentCell_7_SyncCell(unsafe { 
        [
            (-((1) << (6)) as i16),
            (-(((1) << (6)) - (1)) as i16),
            1_i16,
            ((((1) << (6)) + (1)) as i16),
            (((1) << (6)) as i16),
            ((((1) << (6)) - (1)) as i16),
            (-1_i32 as i16),
            (-(((1) << (6)) + (1)) as i16),
        ]
    
    })
}

/// The static, initialised exactly once.
pub static AdjacentCell_7: std::sync::OnceLock<AdjacentCell_7_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_7_get() -> &'static [i16; 8] {
    &AdjacentCell_7.get_or_init(|| unsafe { __static_init_AdjacentCell_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_7_get_mut() -> &'static mut [i16; 8] {
    let cell = AdjacentCell_7.get_or_init(|| unsafe { __static_init_AdjacentCell_7() });
    &mut (*(cell as *const AdjacentCell_7_SyncCell<[i16; 8]> as *mut AdjacentCell_7_SyncCell<[i16; 8]>)).0
}
pub unsafe fn Adjacent_Cell_8(mut cell: i16, mut dir: FacingType) -> i16 {
    return (((cell as i32)
        + ((*AdjacentCell_7_get_mut())[(dir) as usize] as i32))
        as i16);
}
pub unsafe fn Random_Pick_9(mut low: i32, mut high: i32) -> i32 {
    return (low);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WarheadTypeClass {
    pub SpreadFactor: i32,
    pub IsWallDestroyer: bool,
    pub IsWoodDestroyer: bool,
    pub IsTiberiumDestroyer: bool,
    pub Modifier: [u32; 5],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OverlayTypeClass {
    pub IsWall: u32,
    pub IsWooden: u32,
    pub DamagePoints: i32,
    pub DamageLevels: i32,
}
impl OverlayTypeClass {
    pub unsafe fn As_Reference(mut type_: OverlayType) -> *const OverlayTypeClass {
        return &((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_11))
            [(type_ as i32) as usize]);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SpecialClass {
    pub IsInert: u32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub RTTI: RTTIType,
    pub IsDown: u32,
    pub IsToDamage: u32,
    pub IsInLimbo: u32,
    pub IsActive: u32,
    pub Next: *mut ObjectClass,
    pub Center: u32,
    pub DamageCalls: i32,
    pub LastDamage: i32,
    pub LastDistance: i32,
    pub LastWarhead: WarheadType,
    pub LastSource: *mut TechnoClass,
}
impl ObjectClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((*this).RTTI);
    }
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return ((*this).Center);
    }
    pub unsafe fn Take_Damage(
        this: *mut Self,
        mut damage: *mut i32,
        mut distance: i32,
        mut warhead: WarheadType,
        mut source: *mut TechnoClass,
    ) -> i32 {
        (*this).DamageCalls.postfix_inc();
        (*this).LastDamage = (*damage);
        (*this).LastDistance = distance;
        (*this).LastWarhead = warhead;
        (*this).LastSource = source;
        return (0);
    }
    pub unsafe fn Detach_This_From_All(mut target: i32) {}
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = std::mem::zeroed();
                __v.RTTI = RTTIType_RTTI_NONE;
                __v.LastWarhead = WarheadType_WARHEAD_NONE;
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TechnoClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub OccupierPtr: *mut ObjectClass,
    pub Overlay: OverlayType,
    pub OverlayData: u8,
    pub Owner: HousesType,
    pub Land: LandType,
    pub RecalcCalls: i32,
    pub RedrawCalls: i32,
    pub WallUpdates: i32,
}
impl CellClass {
pub unsafe fn As_Target(this: *const Self) -> i32 {
        return ((unsafe { CellClass::Cell_Number(this) }) as i32);
    }
pub unsafe fn Recalc_Attributes(this: *mut Self) {
        (*this).RecalcCalls.postfix_inc();
    }
pub unsafe fn Redraw_Objects(this: *mut Self) {
        (*this).RedrawCalls.postfix_inc();
    }
pub unsafe fn Wall_Update(this: *mut Self) {
        (*this).WallUpdates.postfix_inc();
    }
pub unsafe fn Validate(this: *const Self) {}
pub unsafe fn Cell_Number(this: *const Self) -> i16 {
        return ((unsafe {
            MapClass::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)),
                this,
            )
        }) as i16);
    }
pub unsafe fn Cell_Occupier(this: *const Self) -> *mut ObjectClass {
        let mut ptr: *mut ObjectClass = (*this).OccupierPtr;
        'loop_: while (!(ptr).is_null()) && (!((*ptr).IsActive != 0)) {
            ptr = (*ptr).Next;
            (*(&raw const (*this).OccupierPtr).cast_mut()) = std::ptr::null_mut();
        }
        return (ptr);
    }
pub unsafe fn Adjacent_Cell(this: *mut Self, mut face: FacingType) -> *mut CellClass {
        (unsafe { CellClass::Validate((this).cast_const()) });
        if ((face as i32) == (FacingType_FACING_NONE as i32)) {
            return (this);
        }
        if ((face as u32) >= (FacingType_FACING_COUNT as u32)) {
            return std::ptr::null_mut();
        }
        let mut newcell: i16 = (unsafe {
            Adjacent_Cell_8(
                (unsafe { CellClass::Cell_Number((this).cast_const()) }),
                face,
            )
        });
        if ((newcell as u32) >= ((((1) << (6)) * ((1) << (6))) as u32)) {
            return std::ptr::null_mut();
        }
        return (&mut (*(unsafe {
            MapClass::operator_index(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)),
                (newcell as i32),
            )
        })) as *mut CellClass);
    }
pub unsafe fn Reduce_Tiberium(this: *mut Self, mut levels: i32) -> i32 {
        (unsafe { CellClass::Validate((this).cast_const()) });
        let mut reducer: i32 = 0;
        if (levels != 0) && (((*this).Land as i32) == (LandType_LAND_TIBERIUM as i32)) {
            if (((*this).OverlayData as i32) > (levels)) {
                (*this).OverlayData = (((*this).OverlayData as i32) - levels) as u8;
                reducer = levels;
            } else {
                (*this).Overlay = OverlayType_OVERLAY_NONE;
                reducer = ((*this).OverlayData as i32);
                (*this).OverlayData = 0_u8;
                (unsafe { CellClass::Recalc_Attributes(this) });
            }
        }
        return (reducer);
    }
pub unsafe fn Reduce_Wall(this: *mut Self, mut damage: i32) -> i32 {
        (unsafe { CellClass::Validate((this).cast_const()) });
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            let mut destroyed: bool = false;
            let wall: *const OverlayTypeClass =
                (unsafe { OverlayTypeClass::As_Reference((*this).Overlay) });
            if ((*wall).IsWall != 0) {
                if ((damage) >= ((*wall).DamagePoints)) {
                    destroyed = true;
                } else {
                    destroyed = ((unsafe { Random_Pick_9(0, (*wall).DamagePoints) }) < (damage));
                }
                if destroyed {
                    (*this).OverlayData = (((*this).OverlayData as i32) + 16) as u8;
                    if ((((*this).OverlayData as i32) >> (4)) >= ((*wall).DamageLevels)) {
                        (unsafe {
                            ObjectClass::Detach_This_From_All(
                                (unsafe { CellClass::As_Target((this).cast_const()) }),
                            )
                        });
                        (*this).Owner = HousesType_HOUSE_NONE;
                        (*this).Overlay = OverlayType_OVERLAY_NONE;
                        (*this).OverlayData = 0_u8;
                        (unsafe { CellClass::Recalc_Attributes(this) });
                        (unsafe { CellClass::Redraw_Objects(this) });
                        let mut ncell: *mut CellClass =
                            (unsafe { CellClass::Adjacent_Cell(this, FacingType_FACING_N) });
                        if !(ncell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*ncell)) });
                        }
                        let mut wcell: *mut CellClass =
                            (unsafe { CellClass::Adjacent_Cell(this, FacingType_FACING_W) });
                        if !(wcell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*wcell)) });
                        }
                        let mut scell: *mut CellClass =
                            (unsafe { CellClass::Adjacent_Cell(this, FacingType_FACING_S) });
                        if !(scell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*scell)) });
                        }
                        let mut ecell: *mut CellClass =
                            (unsafe { CellClass::Adjacent_Cell(this, FacingType_FACING_E) });
                        if !(ecell).is_null() {
                            (unsafe { CellClass::Wall_Update(&raw mut (*ecell)) });
                        }
                        return ((true) as i32);
                    }
                }
            }
        }
        return ((false) as i32);
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();
                __v.OccupierPtr = std::ptr::null_mut();
                __v.Overlay = OverlayType_OVERLAY_NONE;
                __v.OverlayData = 0;
                __v.Owner = HousesType_HOUSE_NONE;
                __v.Land = LandType_LAND_CLEAR;
                __v.RecalcCalls = 0;
                __v.RedrawCalls = 0;
                __v.WallUpdates = 0;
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
    pub unsafe fn operator_index(this: *mut Self, mut cell: i32) -> *mut CellClass {
        return &mut ((*this).Cells[(cell) as usize]);
    }
    pub unsafe fn ID(this: *const Self, mut cell: *const CellClass) -> i32 {
        return ((((cell as usize - (&(*this).Cells[(0) as usize] as *const CellClass) as usize)
            / ::std::mem::size_of::<CellClass>()) as i64) as i32);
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

pub unsafe fn Modify_Damage_14(
    mut damage: i32,
    mut warhead: WarheadType,
    mut armor: ArmorType,
    mut distance: i32,
) -> i32 {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12)).IsInert != 0)
        || (!(damage != 0)))
        || ((warhead as i32) == (WarheadType_WARHEAD_NONE as i32))
    {
        return (0);
    }
    let mut whead: *const WarheadTypeClass =
        (&(*std::cell::LazyCell::force_mut(&mut *&raw mut Warheads_10))[(warhead) as usize]
            as *const WarheadTypeClass);
    damage = ((unsafe { Fixed_To_Cardinal_5((damage as u32), (*whead).Modifier[(armor) as usize]) })
        as i32);
    if (damage != 0) {
        distance >>= (*whead).SpreadFactor;
        distance = (unsafe { Bound_6(distance, 0, 16) });
        damage >>= distance;
    }
    return (damage);
}
pub unsafe fn Explosion_Damage_15(
    mut coord: u32,
    mut strength: u32,
    mut source: *mut TechnoClass,
    mut warhead: WarheadType,
) {
    let mut cell: i16 = 0_i16;
    let mut object: *mut ObjectClass = std::ptr::null_mut();
    let mut objects: [*mut ObjectClass; 32] = [std::ptr::null_mut(); 32];
    let mut distance: i32 = 0_i32;
    let mut range: i32 = 0_i32;
    let mut index: i32 = 0_i32;
    let mut count: i32 = 0_i32;
    if ((!(strength != 0))
        || ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_12)).IsInert != 0))
        || ((warhead as i32) == (WarheadType_WARHEAD_NONE as i32))
    {
        return;
    }
    let mut whead: *const WarheadTypeClass =
        (&(*std::cell::LazyCell::force_mut(&mut *&raw mut Warheads_10))[(warhead) as usize]
            as *const WarheadTypeClass);
    range = ((256) + ((256) >> (1)));
    cell = (unsafe { Coord_Cell_3(coord) });
    if ((cell as u32) >= ((((1) << (6)) * ((1) << (6))) as u32)) {
        return;
    }
    let mut cellptr: *mut CellClass = (&mut (*(unsafe {
        MapClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)),
            (cell as i32),
        )
    })) as *mut CellClass);
    let mut impacto: *mut ObjectClass =
        (unsafe { CellClass::Cell_Occupier(&raw const (*(cellptr).cast_const())) });
    count = 0;
    {
        let mut i: FacingType = FacingType_FACING_NONE;
        'loop_: while ((i as i32) < (FacingType_FACING_COUNT as i32)) {
            'for_body: {
                if ((i as i32) != (FacingType_FACING_NONE as i32)) {
                    cellptr = (unsafe {
                        CellClass::Adjacent_Cell(
                            &raw mut (*(unsafe {
                                MapClass::operator_index(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Map_13,
                                    )),
                                    (cell as i32),
                                )
                            })),
                            i,
                        )
                    });
                    if !(!(cellptr).is_null()) {
                        break 'for_body;
                    }
                }
                object =
                    (unsafe { CellClass::Cell_Occupier(&raw const (*(cellptr).cast_const())) });
                'loop__2: while !(object).is_null() {
                    if (!((*object).IsToDamage != 0)) && ((object as *mut TechnoClass) != (source)) {
                        (*object).IsToDamage = (true as u32);
                        objects[(count.postfix_inc()) as usize] = object;
                        if ((count as usize)
                            >= ((::std::mem::size_of::<[*mut ObjectClass; 32]>() as usize)
                                .wrapping_div(
                                    (::std::mem::size_of::<*mut ObjectClass>() as usize),
                                )))
                        {
                            break;
                        }
                    }
                    object = (*object).Next;
                }
                if ((count as usize)
                    >= ((::std::mem::size_of::<[*mut ObjectClass; 32]>() as usize)
                        .wrapping_div((::std::mem::size_of::<*mut ObjectClass>() as usize))))
                {
                    break 'loop_;
                }
            }
            (unsafe {
                let _f: *mut FacingType = &mut i;
                operator_post_inc_0(_f, 0)
            });
        }
    }
    index = 0;
    'loop_: while ((index) < (count)) {
        'for_body: {
            object = objects[(index) as usize];
            (*object).IsToDamage = (false as u32);
            if (((unsafe { ObjectClass::What_Am_I(&raw const (*(object).cast_const())) }) as i32)
                == (RTTIType_RTTI_BUILDING as i32))
                && ((impacto) == (object))
            {
                distance = 0;
            } else {
                distance = (unsafe {
                    Distance_4(
                        coord,
                        (unsafe { ObjectClass::Center_Coord(&raw const (*(object).cast_const())) }),
                    )
                });
            }
            if (((*object).IsDown != 0) && (!((*object).IsInLimbo != 0))) && ((distance) < (range))
            {
                let mut damage: i32 = (strength as i32);
                if ((warhead as i32) == (WarheadType_WARHEAD_HE as i32))
                    && (((unsafe { ObjectClass::What_Am_I(&raw const (*(object).cast_const())) })
                        as i32)
                        == (RTTIType_RTTI_AIRCRAFT as i32))
                {
                    damage *= 2;
                }
                if (damage != 0) {
                    (unsafe {
                        ObjectClass::Take_Damage(
                            &raw mut (*object),
                            &mut damage,
                            distance,
                            warhead,
                            source,
                        )
                    });
                }
            }
        }
        index.postfix_inc();
    }
    cellptr = (&mut (*(unsafe {
        MapClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)),
            (cell as i32),
        )
    })) as *mut CellClass);
    (unsafe {
        CellClass::Reduce_Tiberium(
            &raw mut (*cellptr),
            (((strength).wrapping_div(10_u32)) as i32),
        )
    });
    if (((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
        let mut optr: *const OverlayTypeClass =
            (unsafe { OverlayTypeClass::As_Reference((*cellptr).Overlay) });
        if ((*optr).IsWall != 0) {
            if ((*whead).IsWallDestroyer) || (((*whead).IsWoodDestroyer) && ((*optr).IsWooden != 0))
            {
                (unsafe {
                    CellClass::Reduce_Wall(
                        &raw mut (*(unsafe {
                            MapClass::operator_index(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)),
                                (cell as i32),
                            )
                        })),
                        (strength as i32),
                    )
                });
            }
        }
    }
}


// ---------------------------------------------------------------------------
// The closure globals, defined here because `combatstub.h` only declares them.
// The C++ harness defines the same four in `combatstub.cpp`.
// ---------------------------------------------------------------------------

/// `CONST.CPP:111`'s warhead table, value for value.
pub static mut Warheads_10: std::cell::LazyCell<[WarheadTypeClass; 12]> =
    std::cell::LazyCell::new(|| [
        WarheadTypeClass { SpreadFactor: 2, IsWallDestroyer: false, IsWoodDestroyer: false, IsTiberiumDestroyer: false, Modifier: [0x100, 0x80, 0x90, 0x40, 0x40] },
        WarheadTypeClass { SpreadFactor: 6, IsWallDestroyer: true, IsWoodDestroyer: true, IsTiberiumDestroyer: true, Modifier: [0xE0, 0xC0, 0x90, 0x40, 0x100] },
        WarheadTypeClass { SpreadFactor: 6, IsWallDestroyer: true, IsWoodDestroyer: true, IsTiberiumDestroyer: false, Modifier: [0x40, 0xC0, 0xC0, 0x100, 0x80] },
        WarheadTypeClass { SpreadFactor: 8, IsWallDestroyer: false, IsWoodDestroyer: true, IsTiberiumDestroyer: true, Modifier: [0xE0, 0x100, 0xB0, 0x40, 0x80] },
        WarheadTypeClass { SpreadFactor: 4, IsWallDestroyer: false, IsWoodDestroyer: false, IsTiberiumDestroyer: false, Modifier: [0x100, 0x100, 0x100, 0x100, 0x100] },
        WarheadTypeClass { SpreadFactor: 7, IsWallDestroyer: true, IsWoodDestroyer: true, IsTiberiumDestroyer: true, Modifier: [0x100, 0x100, 0xC0, 0xC0, 0xC0] },
        WarheadTypeClass { SpreadFactor: 4, IsWallDestroyer: false, IsWoodDestroyer: false, IsTiberiumDestroyer: false, Modifier: [0x100, 0x20, 0x20, 0x10, 0x10] },
        WarheadTypeClass { SpreadFactor: 4, IsWallDestroyer: false, IsWoodDestroyer: false, IsTiberiumDestroyer: false, Modifier: [0x100, 0x20, 0x20, 0x10, 0x10] },
        WarheadTypeClass { SpreadFactor: 4, IsWallDestroyer: false, IsWoodDestroyer: false, IsTiberiumDestroyer: false, Modifier: [0x100, 0x8, 0x8, 0x8, 0x8] },
        WarheadTypeClass { SpreadFactor: 255, IsWallDestroyer: false, IsWoodDestroyer: false, IsTiberiumDestroyer: false, Modifier: [0x100, 0x1, 0x1, 0x1, 0x1] },
        WarheadTypeClass { SpreadFactor: 1, IsWallDestroyer: true, IsWoodDestroyer: true, IsTiberiumDestroyer: false, Modifier: [0x100, 0xC0, 0x80, 0x20, 0x8] },
        WarheadTypeClass { SpreadFactor: 1, IsWallDestroyer: true, IsWoodDestroyer: true, IsTiberiumDestroyer: false, Modifier: [0x100, 0xC0, 0x80, 0x20, 0x8] },
    ]);

/// The rules-loaded overlay table; no wall is configured until the harness
/// does so.
pub static mut OverlayTypes_11: std::cell::LazyCell<[OverlayTypeClass; 30]> =
    std::cell::LazyCell::new(|| [OverlayTypeClass::default(); 30]);

/// `EXTERNS.H:135`'s special flags, `IsInert` false.
pub static mut Special_12: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| SpecialClass { IsInert: 0 });

/// `EXTERNS.H`'s map, every cell in the shipped constructor state.
pub static mut Map_13: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass::default());

/// The warhead table, read only.
pub unsafe fn combat_warheads() -> &'static [WarheadTypeClass; 12] {
    std::cell::LazyCell::force_mut(&mut *&raw mut Warheads_10)
}

/// The overlay table, configured by the harness.
pub unsafe fn combat_overlays_mut() -> &'static mut [OverlayTypeClass; 30] {
    std::cell::LazyCell::force_mut(&mut *&raw mut OverlayTypes_11)
}

/// `Special.IsInert`.
pub unsafe fn combat_special_mut() -> &'static mut SpecialClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Special_12)
}

/// The cell map.
pub unsafe fn combat_map_mut() -> &'static mut MapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Map_13)
}

pub unsafe fn __cpp2rust_init_globals() {
    *AdjacentCell_7_get();
}
