extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
static mut PRECISION_0: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
pub unsafe fn operator_mul_1(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_0: fixed = <fixed>::zero_init();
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
#[cpp_into(u32, to_u32)]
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
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_5(this: *const Self, rvalue: *const fixed) -> fixed {
        object_unsafe!(result, fixed);
        result.Raw = (((((*this).Raw as u64).wrapping_mul(((*rvalue).Raw as u64)))
            .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64)))
            as u32);
        return (result);
    }
    pub unsafe fn operator_mul_6(this: *const Self, mut rvalue: i32) -> i32 {
        let mut result: fixed = (*this);
        result.Raw = (result.Raw).wrapping_mul((rvalue as u32));
        return ((unsafe { fixed::to_u32(&raw const result) }) as i32);
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Raw).write(0_u32);
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = <fixed>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RulesClass {
    pub CrateTime: fixed,
    pub WaterCrateChance: fixed,
}
impl DefaultConstructibleUnsafe for RulesClass {
    unsafe fn default_constructor(this: *mut Self) {
        fixed::construct_1(&raw mut (*this).CrateTime, 10);
        fixed::construct_2(&raw mut (*this).WaterCrateChance, 1, 5);
    }
}
impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesClass = <RulesClass>::zero_init();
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_into(i32, to_i32)]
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(u32, construct_1, value)]
#[cpp_from(NoInitClass, construct_2, ptr)]
#[cpp_into(u32, to_u32)]
pub struct CDTimerClass_FrameTimerClass_ {
    Timer: FrameTimerClass,
    DelayTime: u32,
    Started: u32,
    WasStarted: bool,
}
impl CDTimerClass_FrameTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(<FrameTimerClass>::default());
        (&raw mut (*this).DelayTime).write((set as u32));
        (&raw mut (*this).Started)
            .write(((unsafe { FrameTimerClass::operator_call(&raw const (*this).Timer) }) as u32));
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, x: *const NoInitClass) {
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Overlay).write(OverlayType_OVERLAY_NONE);
        (&raw mut (*this).OverlayData).write(0_u8);
        (&raw mut (*this).Smudge).write(0_u8);
        (&raw mut (*this).IsFlagged).write(0_u8);
        (&raw mut (*this).ClearFoot).write(1_u8);
        (&raw mut (*this).ClearFloat).write(1_u8);
        (&raw mut (*this).RedrawCount).write(0);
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
                        'loop_: while ((x) <= ((xx) + (radius))) {
                            'for_body: {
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
                                        break 'loop_;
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
                                        break 'loop_;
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
                        'loop_: while ((y) <= ((yy) + (radius))) {
                            'for_body: {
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
                                        break 'loop_;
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
                                        break 'loop_;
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
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MapCellX).write(0);
        (&raw mut (*this).MapCellY).write(0);
        (&raw mut (*this).MapCellWidth).write(128);
        (&raw mut (*this).MapCellHeight).write(128);
        (&raw mut (*this).PickRandomCalls).write(0);
        (&raw mut (*this).NearbyCalls).write(0);
        (&raw mut (*this).Cells).write(std::array::from_fn::<_, 16384, _>(|_| {
            let mut __v: CellClass = <CellClass>::zero_init();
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CrateClass {
    Timer: CDTimerClass_FrameTimerClass_,
    Cell: i16,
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
}
impl DefaultConstructibleUnsafe for CrateClass {
    unsafe fn default_constructor(this: *mut Self) {
        {
            let mut __tmp_1: NoInitClass = <NoInitClass>::default();
            CDTimerClass_FrameTimerClass_::construct_2(&raw mut (*this).Timer, &mut __tmp_1)
        };
        (&raw mut (*this).Cell).write((-1_i32 as i16));
    }
}
impl Default for CrateClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CrateClass = <CrateClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl CrateClass {
    pub unsafe fn Remove_It(this: *mut Self) -> bool {
        if (unsafe { CrateClass::Is_Valid((this).cast_const()) }) {
            (unsafe { CrateClass::Get_Crate((*this).Cell) });
            (unsafe { CrateClass::Make_Invalid(this) });
            return (true);
        }
        return (false);
    }
}
impl CrateClass {
    pub unsafe fn Create_Crate(this: *mut Self, mut cell: i16) -> bool {
        (unsafe { CrateClass::Remove_It(this) });
        if (unsafe { CrateClass::Put_Crate(&mut cell) }) {
            (*this).Cell = cell;
            (*this).Timer = {
                let mut __v: CDTimerClass_FrameTimerClass_ =
                    <CDTimerClass_FrameTimerClass_>::zero_init();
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
}
impl CrateClass {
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
                    let __p: *mut OverlayClass = Box::leak(Box::new(<OverlayClass>::zero_init()));
                    OverlayClass::construct(__p, OverlayType_OVERLAY_WATER_CRATE, (*cell));
                    __p
                };
            } else {
                {
                    let __p: *mut OverlayClass = Box::leak(Box::new(<OverlayClass>::zero_init()));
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
}
impl CrateClass {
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_0);
}
