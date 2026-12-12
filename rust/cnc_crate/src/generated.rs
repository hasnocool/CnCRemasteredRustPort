const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type SpeedType = i8;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type OverlayType = i8;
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_0_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_0_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_0_SyncCell<T> {}

unsafe fn __static_init_PRECISION_0() -> PRECISION_0_SyncCell<u32> {
    PRECISION_0_SyncCell(unsafe {  (((1) << (16)) as u32)
    })
}

/// The static, initialised exactly once.
pub static PRECISION_0: std::sync::OnceLock<PRECISION_0_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_0_get() -> &'static u32 {
    &PRECISION_0.get_or_init(|| unsafe { __static_init_PRECISION_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_0_get_mut() -> &'static mut u32 {
    let cell = PRECISION_0.get_or_init(|| unsafe { __static_init_PRECISION_0() });
    &mut (*(cell as *const PRECISION_0_SyncCell<u32> as *mut PRECISION_0_SyncCell<u32>)).0
}
pub unsafe fn operator_mul_1(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_0: fixed = std::mem::zeroed();
        ((unsafe {
            fixed::to_u32(
                &(unsafe {
                    fixed::operator_mul_5(
                        &(*{
                            fixed::construct_1(&raw mut __tmp_0, lvalue);
                            &mut __tmp_0
                        }),
                        rvalue,
                    )
                }),
            )
        }) as i32)
    };
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fixed {
    Raw: u32,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write(((value as u32) << (16)));
    }
    pub unsafe fn construct_2(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        if ((denominator) == (0)) {
            (*this).Raw = 0_u32;
        } else {
            (*this).Raw = ((((numerator as u64).wrapping_mul(
                ((*PRECISION_0_get_mut()) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*PRECISION_0_get_mut()) >> (1)) as u64),
        ))
        .wrapping_div(((*PRECISION_0_get_mut()) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_5(this: *const Self, rvalue: *const fixed) -> fixed {
        let mut result: fixed = std::mem::zeroed();
        result.Raw = (((((*this).Raw as u64).wrapping_mul(((*rvalue).Raw as u64)))
            .wrapping_div(((*PRECISION_0_get_mut()) as u64)))
            as u32);
        return (result);
    }
    pub unsafe fn operator_mul_6(this: *const Self, mut rvalue: i32) -> i32 {
        let mut result: fixed = (*this);
        result.Raw = (result.Raw).wrapping_mul((rvalue as u32));
        return ((unsafe { fixed::to_u32(&raw const result) }) as i32);
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RulesClass {
    pub CrateTime: fixed,
    pub WaterCrateChance: fixed,
}
impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FrameTimerClass {}
impl FrameTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_4)) as i32);
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_4)) as i32);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CDTimerClass_FrameTimerClass_ {
    Timer: FrameTimerClass,
    pub DelayTime: u32,
    pub Started: u32,
    pub WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).DelayTime).write((set as u32));
        (&raw mut (*this).Started)
            .write(((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32));
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, mut x: *const NoInitClass) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).DelayTime).write(0_u32);
        (&raw mut (*this).Started).write(4294967295_u32);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((*this).Started) != (4294967295_u32)) {
            let mut value: u32 =
                (((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) })
                    - ((*this).Started as i32)) as u32);
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            } else {
                return ((0) as u32);
            }
        }
        return (remain);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (unsafe { CDTimerClass_FrameTimerClass_::Value(this) });
    }
    pub unsafe fn Stop(this: *mut Self) {
        if (((*this).Started) != (4294967295_u32)) {
            (*this).DelayTime =
                (unsafe { CDTimerClass_FrameTimerClass_::Value((this).cast_const()) });
            (*this).Started = 4294967295_u32;
        }
    }
    pub unsafe fn Start(this: *mut Self) {
        (*this).WasStarted = true;
        if (((*this).Started) == (4294967295_u32)) {
            (*this).Started =
                ((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32);
        }
    }
}
pub unsafe fn Crate_Random_Next_6() -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RandomSeed_5)) =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut RandomSeed_5))
            .wrapping_mul((1664525_u32 as u32)))
        .wrapping_add((1013904223_u32 as u32));
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut RandomSeed_5)) >> (8));
}
pub unsafe fn Random_Pick_7(mut a: i32, mut b: i32) -> i32 {
    if ((b) < (a)) {
        let mut t: i32 = a;
        a = b;
        b = t;
    }
    return ((a)
        + (((unsafe { Crate_Random_Next_6() }).wrapping_rem(((((b) - (a)) + (1)) as u32)))
            as i32));
}
pub unsafe fn Percent_Chance_8(mut percent: i32) -> bool {
    return ((((unsafe { Crate_Random_Next_6() }).wrapping_rem((100_u32 as u32))) as i32)
        < (percent));
}
pub unsafe fn Cell_X_9(mut cell: i16) -> i32 {
    return ((((cell as u16) as u32) & (127_u32)) as i32);
}
pub unsafe fn Cell_Y_10(mut cell: i16) -> i32 {
    return ((((((cell as u16) as i32) >> (7)) as u32) & (127_u32)) as i32);
}
pub unsafe fn XY_Cell_11(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub Overlay: OverlayType,
    pub OverlayData: u8,
    pub Smudge: u8,
    pub IsFlagged: u8,
    pub ClearFoot: u8,
    pub ClearFloat: u8,
    pub RedrawCount: i32,
}
impl CellClass {
    pub unsafe fn Is_Clear_To_Build(this: *const Self, mut loco: SpeedType) -> bool {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_2)) != 0) {
            return (true);
        }
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            return (false);
        }
        if ((loco as i32) == (SpeedType_SPEED_FLOAT as i32)) {
            return (((*this).ClearFloat as i32) != (0));
        }
        return (((*this).ClearFoot as i32) != (0));
    }
    pub unsafe fn Is_Clear_To_Move(
        this: *const Self,
        mut loco: SpeedType,
        mut ignoreinfantry: bool,
        mut ignorevehicles: bool,
        mut zone: i32,
        mut check: i32,
    ) -> bool {
        if (((*this).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32)) {
            return (false);
        }
        if ((loco as i32) == (SpeedType_SPEED_FLOAT as i32)) {
            return (((*this).ClearFloat as i32) != (0));
        }
        return (((*this).ClearFoot as i32) != (0));
    }
    pub unsafe fn Redraw_Objects(this: *mut Self, mut forced: bool) {
        (*this).RedrawCount.postfix_inc();
    }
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
pub struct MapClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
    pub PickRandomCalls: i32,
    pub NearbyCalls: i32,
    pub Cells: [CellClass; 16384],
}
impl MapClass {
    pub unsafe fn In_Radar(this: *const Self, mut cell: i16) -> bool {
        if ((cell as u32) > (((128) * (128)) as u32)) {
            return (false);
        }
        if ((((unsafe { Cell_X_9(cell) }) - ((*this).MapCellX)) as u32)
            >= ((*this).MapCellWidth as u32))
        {
            return (false);
        }
        if ((((unsafe { Cell_Y_10(cell) }) - ((*this).MapCellY)) as u32)
            >= ((*this).MapCellHeight as u32))
        {
            return (false);
        }
        return (true);
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Cells[(cell as u16) as usize]);
    }
    pub unsafe fn operator_index_4(this: *const Self, mut cell: i16) -> *const CellClass {
        return &((*this).Cells[(cell as u16) as usize]);
    }
    pub unsafe fn Pick_Random_Location(this: *mut Self) -> i16 {
        (*this).PickRandomCalls.postfix_inc();
        let mut x: i32 =
            (((*this).MapCellX) + (unsafe { Random_Pick_7(0, (((*this).MapCellWidth) - (1))) }));
        let mut y: i32 =
            (((*this).MapCellY) + (unsafe { Random_Pick_7(0, (((*this).MapCellHeight) - (1))) }));
        return (unsafe { XY_Cell_11(x, y) });
    }
    pub unsafe fn Nearby_Location(
        this: *mut Self,
        mut cell: i16,
        mut speed: SpeedType,
        mut zone: i32,
        mut check: i32,
        mut checkflagged: bool,
        mut locationmod: i32,
    ) -> i16 {
        (*this).NearbyCalls.postfix_inc();
        let mut topten: [i16; 10] = [0_i16; 10];
        let mut count: i32 = 0;
        let mut xx: i32 = (unsafe { Cell_X_9(cell) });
        let mut yy: i32 = (unsafe { Cell_Y_10(cell) });
        let mut left: i32 = (*this).MapCellX;
        let mut right: i32 = ((((*this).MapCellX) + ((*this).MapCellWidth)) - (1));
        let mut top: i32 = (*this).MapCellY;
        let mut bottom: i32 = ((((*this).MapCellY) + ((*this).MapCellHeight)) - (1));
        {
            let mut radius: i32 = 0;
            'loop_: while ((radius) < (128)) {
                'for_body: {
                    let mut newcell: i16 = 0_i16;
                    let mut cellptr: *const CellClass = std::ptr::null();
                    {
                        let mut x: i32 = ((xx) - (radius));
                        'loop__2: while ((x) <= ((xx) + (radius))) {
                            'for_body_2: {
                                if ((x) >= (left)) && ((x) <= (right)) {
                                    let mut y: i32 = ((yy) - (radius));
                                    if ((y) >= (top)) {
                                        newcell = (unsafe { XY_Cell_11(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            MapClass::operator_index_3(&raw mut (*this), newcell)
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if ((unsafe {
                                            MapClass::In_Radar((this).cast_const(), newcell)
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move(
                                                &raw const (*cellptr),
                                                speed,
                                                false,
                                                false,
                                                zone,
                                                check,
                                            )
                                        })) && ((!(checkflagged))
                                            || (!((*cellptr).IsFlagged != 0)))
                                        {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count) == (10)) {
                                        break 'loop__2;
                                    }
                                    y = ((yy) + (radius));
                                    if ((y) <= (bottom)) {
                                        newcell = (unsafe { XY_Cell_11(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            MapClass::operator_index_3(&raw mut (*this), newcell)
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if ((unsafe {
                                            MapClass::In_Radar((this).cast_const(), newcell)
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move(
                                                &raw const (*cellptr),
                                                speed,
                                                false,
                                                false,
                                                zone,
                                                check,
                                            )
                                        })) && ((!(checkflagged))
                                            || (!((*cellptr).IsFlagged != 0)))
                                        {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count) == (10)) {
                                        break 'loop__2;
                                    }
                                }
                            }
                            x.postfix_inc();
                        }
                    }
                    if ((count) == (10)) {
                        break 'loop_;
                    }
                    {
                        let mut y: i32 = ((yy) - (radius));
                        'loop__3: while ((y) <= ((yy) + (radius))) {
                            'for_body_3: {
                                if ((y) >= (top)) && ((y) <= (bottom)) {
                                    let mut x: i32 = ((xx) - (radius));
                                    if ((x) >= (left)) {
                                        newcell = (unsafe { XY_Cell_11(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            MapClass::operator_index_3(&raw mut (*this), newcell)
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if ((unsafe {
                                            MapClass::In_Radar((this).cast_const(), newcell)
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move(
                                                &raw const (*cellptr),
                                                speed,
                                                false,
                                                false,
                                                zone,
                                                check,
                                            )
                                        })) && ((!(checkflagged))
                                            || (!((*cellptr).IsFlagged != 0)))
                                        {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count) == (10)) {
                                        break 'loop__3;
                                    }
                                    x = ((xx) + (radius));
                                    if ((x) <= (right)) {
                                        newcell = (unsafe { XY_Cell_11(x, y) });
                                        cellptr = (&mut (*(unsafe {
                                            MapClass::operator_index_3(&raw mut (*this), newcell)
                                        }))
                                            as *mut CellClass)
                                            .cast_const();
                                        if ((unsafe {
                                            MapClass::In_Radar((this).cast_const(), newcell)
                                        }) && (unsafe {
                                            CellClass::Is_Clear_To_Move(
                                                &raw const (*cellptr),
                                                speed,
                                                false,
                                                false,
                                                zone,
                                                check,
                                            )
                                        })) && ((!(checkflagged))
                                            || (!((*cellptr).IsFlagged != 0)))
                                        {
                                            topten[(count.postfix_inc()) as usize] = newcell;
                                        }
                                    }
                                    if ((count) == (10)) {
                                        break 'loop__3;
                                    }
                                }
                            }
                            y.postfix_inc();
                        }
                    }
                    if ((count) > (0)) {
                        break 'loop_;
                    }
                }
                radius.postfix_inc();
            }
        }
        if ((count) > (0)) {
            return (topten[(((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_4))
                + (locationmod))
                % (count)) as usize]);
        }
        return ((0) as i16);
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
#[derive(Copy, Clone, Default)]
pub struct OverlayClass {}
impl OverlayClass {
    pub unsafe fn construct(this: *mut Self, mut type_: OverlayType, mut pos: i16) {
        if ((pos as i32) != (-1_i32)) {
            let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                MapClass::operator_index_3(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_12)),
                    pos,
                )
            })) as *mut CellClass);
            let mut clear: bool = false;
            if !((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_2)) != 0) {
                if ((type_ as i32) == (OverlayType_OVERLAY_WATER_CRATE as i32)) {
                    clear = (unsafe {
                        CellClass::Is_Clear_To_Move(
                            &raw const (*(cellptr).cast_const()),
                            SpeedType_SPEED_FLOAT,
                            false,
                            false,
                            -1_i32,
                            0,
                        )
                    });
                } else {
                    if ((type_ as i32) == (OverlayType_OVERLAY_STEEL_CRATE as i32))
                        || ((type_ as i32) == (OverlayType_OVERLAY_WOOD_CRATE as i32))
                    {
                        clear = (unsafe {
                            CellClass::Is_Clear_To_Move(
                                &raw const (*(cellptr).cast_const()),
                                SpeedType_SPEED_TRACK,
                                false,
                                false,
                                -1_i32,
                                0,
                            )
                        });
                    } else {
                        clear = (unsafe {
                            CellClass::Is_Clear_To_Move(
                                &raw const (*(cellptr).cast_const()),
                                SpeedType_SPEED_TRACK,
                                true,
                                true,
                                -1_i32,
                                0,
                            )
                        });
                    }
                }
            } else {
                clear = true;
            }
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_2)) != 0)
                || (((*cellptr).Overlay as i32) == (OverlayType_OVERLAY_NONE as i32)))
                && (clear)
            {
                (*cellptr).Overlay = type_;
                (*cellptr).OverlayData = 0_u8;
                (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr), false) });
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CrateClass {
    pub Timer: CDTimerClass_FrameTimerClass_,
    pub Cell: i16,
}
impl CrateClass {
pub unsafe fn Init(this: *mut Self) {
        (unsafe { CrateClass::Make_Invalid(this) });
    }
pub unsafe fn Is_Here(this: *const Self, mut cell: i16) -> bool {
        return ((unsafe { CrateClass::Is_Valid(this) })
            && ((cell as i32) == ((*this).Cell as i32)));
    }
pub unsafe fn Is_Expired(this: *const Self) -> bool {
        return ((unsafe { CrateClass::Is_Valid(this) })
            && ((unsafe { CDTimerClass_FrameTimerClass_::to_u32(&raw const (*this).Timer) })
                == (0_u32)));
    }
pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (((*this).Cell as i32) != (-1_i32));
    }
unsafe fn Make_Invalid(this: *mut Self) {
        (*this).Cell = (-1_i32 as i16);
        (unsafe { CDTimerClass_FrameTimerClass_::Stop(&raw mut (*this).Timer) });
    }
pub unsafe fn Remove_It(this: *mut Self) -> bool {
        if (unsafe { CrateClass::Is_Valid((this).cast_const()) }) {
            (unsafe { CrateClass::Get_Crate((*this).Cell) });
            (unsafe { CrateClass::Make_Invalid(this) });
            return (true);
        }
        return (false);
    }
pub unsafe fn Create_Crate(this: *mut Self, mut cell: i16) -> bool {
        (unsafe { CrateClass::Remove_It(this) });
        if (unsafe { CrateClass::Put_Crate(&mut cell) }) {
            (*this).Cell = cell;
            (*this).Timer = {
                let mut __v: CDTimerClass_FrameTimerClass_ =
                    std::mem::zeroed();
                CDTimerClass_FrameTimerClass_::construct_1(
                    &raw mut __v,
                    ((unsafe {
                        let _a: i32 = (unsafe {
                            fixed::operator_mul_6(
                                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_3))
                                    .CrateTime,
                                (((15) * (60)) / (2)),
                            )
                        });
                        let _b: i32 = (unsafe {
                            fixed::operator_mul_6(
                                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_3))
                                    .CrateTime,
                                (((15) * (60)) * (2)),
                            )
                        });
                        Random_Pick_7(_a, _b)
                    }) as u32),
                );
                __v
            };
            (unsafe { CDTimerClass_FrameTimerClass_::Start(&raw mut (*this).Timer) });
            return (true);
        }
        return (false);
    }
unsafe fn Put_Crate(cell: *mut i16) -> bool {
        let mut old: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_2));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_2)) = 0;
        if (unsafe {
            MapClass::In_Radar(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_12)),
                (*cell),
            )
        }) {
            let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                MapClass::operator_index_3(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_12)),
                    (*cell),
                )
            })) as *mut CellClass);
            'loop_: while ((((*cellptr).Overlay as i32) != (OverlayType_OVERLAY_NONE as i32))
                && (!(unsafe {
                    CellClass::Is_Clear_To_Build(
                        &raw const (*(cellptr).cast_const()),
                        SpeedType_SPEED_FLOAT,
                    )
                })))
                && (!(unsafe {
                    CellClass::Is_Clear_To_Build(
                        &raw const (*(cellptr).cast_const()),
                        SpeedType_SPEED_FOOT,
                    )
                }))
            {
                (*cell) = (unsafe {
                    MapClass::Pick_Random_Location(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_12)),
                    )
                });
                if (unsafe {
                    Percent_Chance_8(
                        (unsafe {
                            operator_mul_1(
                                100,
                                &(*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_3))
                                    .WaterCrateChance,
                            )
                        }),
                    )
                }) {
                    (*cell) = (unsafe {
                        MapClass::Nearby_Location(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_12)),
                            (*cell),
                            SpeedType_SPEED_FLOAT,
                            -1_i32,
                            0,
                            false,
                            0,
                        )
                    });
                } else {
                    (*cell) = (unsafe {
                        MapClass::Nearby_Location(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_12)),
                            (*cell),
                            SpeedType_SPEED_TRACK,
                            -1_i32,
                            0,
                            false,
                            0,
                        )
                    });
                }
                cellptr = (&mut (*(unsafe {
                    MapClass::operator_index_3(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_12)),
                        (*cell),
                    )
                })) as *mut CellClass);
            }
            if (unsafe {
                CellClass::Is_Clear_To_Build(
                    &raw const (*(cellptr).cast_const()),
                    SpeedType_SPEED_FLOAT,
                )
            }) {
                {
                    let __p: *mut OverlayClass = Box::leak(Box::new(std::mem::zeroed()));
                    OverlayClass::construct(__p, OverlayType_OVERLAY_WATER_CRATE, (*cell));
                    __p
                };
            } else {
                {
                    let __p: *mut OverlayClass = Box::leak(Box::new(std::mem::zeroed()));
                    OverlayClass::construct(__p, OverlayType_OVERLAY_WOOD_CRATE, (*cell));
                    __p
                };
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_2)) = old;
            return (true);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_2)) = old;
        return (false);
    }
unsafe fn Get_Crate(mut cell: i16) -> bool {
        if (unsafe {
            MapClass::In_Radar(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_12)),
                cell,
            )
        }) {
            let mut cellptr: *mut CellClass = (&mut (*(unsafe {
                MapClass::operator_index_3(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_12)),
                    cell,
                )
            })) as *mut CellClass);
            if ((((*cellptr).Overlay as i32) == (OverlayType_OVERLAY_WOOD_CRATE as i32))
                || (((*cellptr).Overlay as i32) == (OverlayType_OVERLAY_STEEL_CRATE as i32)))
                || (((*cellptr).Overlay as i32) == (OverlayType_OVERLAY_WATER_CRATE as i32))
            {
                (*cellptr).Overlay = OverlayType_OVERLAY_NONE;
                (*cellptr).OverlayData = 0_u8;
                (unsafe { CellClass::Redraw_Objects(&raw mut (*cellptr), false) });
                return (true);
            }
        }
        return (false);
    }
}
impl Default for CrateClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CrateClass = std::mem::zeroed();

                __v
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The object-model globals the translation reaches but could not define.
//
// `CRATE.CPP` names `ScenarioInit`, `Rule`, `Frame`, `RandomSeed` and `Map`,
// and `function.h`/`GLOBALS.CPP` supply them in the shipped tree. They are
// defined here so the four shipped bodies keep their spelling; `lib.rs` drives
// them through the accessors below, and the C++ harness drives its own
// definitions from `cpp/extracted/crate/cratestub.cpp`.
// ---------------------------------------------------------------------------

fn crate_default_cell() -> CellClass {
    CellClass {
        Overlay: OverlayType_OVERLAY_NONE,
        OverlayData: 0,
        Smudge: 0,
        IsFlagged: 0,
        ClearFoot: 1,
        ClearFloat: 1,
        RedrawCount: 0,
    }
}

fn crate_default_map() -> MapClass {
    MapClass {
        MapCellX: 0,
        MapCellY: 0,
        MapCellWidth: 128,
        MapCellHeight: 128,
        PickRandomCalls: 0,
        NearbyCalls: 0,
        Cells: [crate_default_cell(); 16384],
    }
}

/// `RulesClass`'s two reached fields, with the shipped defaults:
/// `CrateTime(10)` (`RULES.CPP:203`) and `WaterCrateChance(".2")`
/// (`RULES.CPP:122`), the latter held at the shipped 16.16 value
/// `(1 << 16) / 5` = 13107.
fn crate_default_rule() -> RulesClass {
    RulesClass {
        CrateTime: fixed { Raw: 10u32 << 16 },
        WaterCrateChance: fixed { Raw: 13107u32 },
    }
}

/// `EXTERNS.H:315`'s `ScenarioInit`.
pub static mut ScenarioInit_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// `JSHELL.H`'s four-byte frame clock.
pub static mut Frame_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// The deterministic stand-in for `Scen.RandomNumber`.
pub static mut RandomSeed_5: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);

/// `RULES.H`'s global.
pub static mut Rule_3: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| crate_default_rule());

/// `EXTERNS.H`'s map, with every cell starting `OVERLAY_NONE`.
pub static mut Map_12: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| crate_default_map());

/// The scenario-init flag, as the shipped `int` global.
pub unsafe fn crate_scenario_init_mut() -> &'static mut i32 {
    std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_2)
}

/// The frame clock.
pub unsafe fn crate_frame_mut() -> &'static mut i32 {
    std::cell::LazyCell::force_mut(&mut *&raw mut Frame_4)
}

/// The random seed.
pub unsafe fn crate_random_seed_mut() -> &'static mut u32 {
    std::cell::LazyCell::force_mut(&mut *&raw mut RandomSeed_5)
}

/// The rules the crate reads.
pub unsafe fn crate_rule_mut() -> &'static mut RulesClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Rule_3)
}

/// The map the crate manages.
pub unsafe fn crate_map_mut() -> &'static mut MapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Map_12)
}

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_0_get();
}
