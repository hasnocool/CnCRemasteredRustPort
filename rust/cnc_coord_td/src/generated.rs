use std::ffi::{c_char};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
pub unsafe fn XY_Coord_0(mut x: i32, mut y: i32) -> u32 {
    return (((((y) as i32) << (16)) | ((((x) as i64) & (65535_i64)) as i32)) as u32);
}
pub unsafe fn Coord_X_1(mut coord: u32) -> i32 {
    return (((((((coord) as i32) as i64) & (65535_i64)) as u16) as i16) as i32);
}
pub unsafe fn Coord_Y_2(mut coord: u32) -> i32 {
    return (((((coord) as u32) >> (16)) as i16) as i32);
}
pub unsafe fn Coord_XLepton_3(mut coord: u32) -> i16 {
    return ((*((&mut coord as *mut u32) as *mut u8)) as i16);
}
pub unsafe fn Coord_YLepton_4(mut coord: u32) -> i16 {
    return ((*(((&mut coord as *mut u32) as *mut u8).offset((2) as isize))) as i16);
}
pub unsafe fn Coord_Snap_5(mut coord: u32) -> u32 {
    return ((((((((*(((&mut coord as *mut u32) as *mut u16).offset((1) as isize))) as i32)
        & (65280))
        | (128)) as i32)
        << (16))
        | (((((((*((&mut coord as *mut u32) as *mut u16)) as i32) & (65280)) | (128)) as i64)
            & (65535_i64)) as i32)) as u32);
}
pub unsafe fn Fixed_To_Cardinal_6(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base as u32).wrapping_mul((fixed as u32));
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return (65535_u32);
    }
    return (((product) >> (8)) as u32);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pixel2Lepton_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Pixel2Lepton_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pixel2Lepton_7_SyncCell<T> {}
unsafe impl<T> Send for Pixel2Lepton_7_SyncCell<T> {}

unsafe fn __static_init_Pixel2Lepton_7() -> Pixel2Lepton_7_SyncCell<[u8; 24]> {
    Pixel2Lepton_7_SyncCell(unsafe {
        [
            0_u8, 11_u8, 21_u8, 32_u8, 43_u8, 53_u8, 64_u8, 75_u8, 85_u8, 96_u8, 107_u8, 117_u8,
            128_u8, 139_u8, 149_u8, 160_u8, 171_u8, 181_u8, 192_u8, 203_u8, 213_u8, 224_u8, 235_u8,
            245_u8,
        ]

    })
}

/// The static, initialised exactly once.
pub static Pixel2Lepton_7: std::sync::OnceLock<Pixel2Lepton_7_SyncCell<[u8; 24]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_7_get() -> &'static [u8; 24] {
    &Pixel2Lepton_7.get_or_init(|| unsafe { __static_init_Pixel2Lepton_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_7_get_mut() -> &'static mut [u8; 24] {
    let cell = Pixel2Lepton_7.get_or_init(|| unsafe { __static_init_Pixel2Lepton_7() });
    &mut (*(cell as *const Pixel2Lepton_7_SyncCell<[u8; 24]> as *mut Pixel2Lepton_7_SyncCell<[u8; 24]>)).0
}
pub unsafe fn Random_Pick_8(mut low: DirType, mut high: DirType) -> DirType {
    return (low);
}
pub unsafe fn Coord_Spillage_List_9(mut coord: u32, mut maxsize: i32) -> *const i16 {
    let mut index: i32 = 0;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    if ((maxsize) > ((24) * (2))) {
        return (&(*_gigundo_13_get_mut())[(0) as usize]
            as *const i16);
    }
    if ((maxsize) > (24)) {
        maxsize = ((if ((maxsize) < ((24) * (2))) {
            (maxsize)
        } else {
            ((24) * (2))
        }) / (2));
        x = ((unsafe { Fixed_To_Cardinal_6(24_u32, ((unsafe { Coord_XLepton_3(coord) }) as u32)) })
            as i32);
        y = ((unsafe { Fixed_To_Cardinal_6(24_u32, ((unsafe { Coord_YLepton_4(coord) }) as u32)) })
            as i32);
        let mut left: i32 = ((x) - (maxsize));
        let mut right: i32 = ((x) + (maxsize));
        let mut top: i32 = ((y) - (maxsize));
        let mut bottom: i32 = ((y) + (maxsize));
        (*_manual_11_get_mut())
            [(index.postfix_inc()) as usize] = 0_i16;
        if ((left) < (0)) {
            (*_manual_11_get_mut())
                [(index.postfix_inc()) as usize] = (-1_i32 as i16);
        }
        if ((right) >= (24)) {
            (*_manual_11_get_mut())
                [(index.postfix_inc()) as usize] = 1_i16;
        }
        if ((top) < (0)) {
            (*_manual_11_get_mut())
                [(index.postfix_inc()) as usize] = (-((1) << (6)) as i16);
        }
        if ((bottom) >= (24)) {
            (*_manual_11_get_mut())
                [(index.postfix_inc()) as usize] = (((1) << (6)) as i16);
        }
        if ((left) < (0)) && ((top) < (0)) {
            (*_manual_11_get_mut())
                [(index.postfix_inc()) as usize] = (-(((1) << (6)) + (1)) as i16);
        }
        if ((right) >= (24)) && ((bottom) >= (24)) {
            (*_manual_11_get_mut())
                [(index.postfix_inc()) as usize] = ((((1) << (6)) + (1)) as i16);
        }
        if ((left) < (0)) && ((bottom) >= (24)) {
            (*_manual_11_get_mut())
                [(index.postfix_inc()) as usize] = ((((1) << (6)) - (1)) as i16);
        }
        if ((right) >= (24)) && ((top) < (0)) {
            (*_manual_11_get_mut())
                [(index.postfix_inc()) as usize] = (-(((1) << (6)) - (1)) as i16);
        }
        (*_manual_11_get_mut())[(index) as usize] = 32767_i16;
        return (&mut (*_manual_11_get_mut())[(0) as usize]
            as *mut i16)
            .cast_const();
    }
    let mut posval: i32 = ((*Pixel2Lepton_7_get_mut())
        [(((24) - (maxsize)) / (2)) as usize] as i32);
    x = (((unsafe { Coord_XLepton_3(coord) }) as i32) - (128));
    y = (((unsafe { Coord_YLepton_4(coord) }) as i32) - (128));
    if ((y) > (posval)) {
        index |= 8;
    }
    if ((y) < (-posval)) {
        index |= 4;
    }
    if ((x) > (posval)) {
        index |= 2;
    }
    if ((x) < (-posval)) {
        index |= 1;
    }
    return (&(*_MoveSpillage_10_get_mut())
        [((*_SpillTable_12_get_mut())[(index) as usize])
            as usize][(0) as usize] as *const i16);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _MoveSpillage_10_SyncCell<T>(T);
impl<T> std::ops::Deref for _MoveSpillage_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _MoveSpillage_10_SyncCell<T> {}
unsafe impl<T> Send for _MoveSpillage_10_SyncCell<T> {}

unsafe fn __static_init__MoveSpillage_10() -> _MoveSpillage_10_SyncCell<[[i16; 5]; 9]> {
    _MoveSpillage_10_SyncCell(unsafe {
        [
            [0_i16, (-((1) << (6)) as i16), 32767_i16, 0_i16, 0_i16],
            [
                0_i16,
                (-((1) << (6)) as i16),
                1_i16,
                (-(((1) << (6)) - (1)) as i16),
                32767_i16,
            ],
            [0_i16, 1_i16, 32767_i16, 0_i16, 0_i16],
            [
                0_i16,
                1_i16,
                (((1) << (6)) as i16),
                ((((1) << (6)) + (1)) as i16),
                32767_i16,
            ],
            [0_i16, (((1) << (6)) as i16), 32767_i16, 0_i16, 0_i16],
            [
                0_i16,
                (-1_i32 as i16),
                (((1) << (6)) as i16),
                ((((1) << (6)) - (1)) as i16),
                32767_i16,
            ],
            [0_i16, (-1_i32 as i16), 32767_i16, 0_i16, 0_i16],
            [
                0_i16,
                (-1_i32 as i16),
                (-((1) << (6)) as i16),
                (-(((1) << (6)) + (1)) as i16),
                32767_i16,
            ],
            [0_i16, 32767_i16, 0_i16, 0_i16, 0_i16],
        ]

    })
}

/// The static, initialised exactly once.
pub static _MoveSpillage_10: std::sync::OnceLock<_MoveSpillage_10_SyncCell<[[i16; 5]; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _MoveSpillage_10_get() -> &'static [[i16; 5]; 9] {
    &_MoveSpillage_10.get_or_init(|| unsafe { __static_init__MoveSpillage_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _MoveSpillage_10_get_mut() -> &'static mut [[i16; 5]; 9] {
    let cell = _MoveSpillage_10.get_or_init(|| unsafe { __static_init__MoveSpillage_10() });
    &mut (*(cell as *const _MoveSpillage_10_SyncCell<[[i16; 5]; 9]> as *mut _MoveSpillage_10_SyncCell<[[i16; 5]; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _manual_11_SyncCell<T>(T);
impl<T> std::ops::Deref for _manual_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _manual_11_SyncCell<T> {}
unsafe impl<T> Send for _manual_11_SyncCell<T> {}

unsafe fn __static_init__manual_11() -> _manual_11_SyncCell<[i16; 10]> {
    _manual_11_SyncCell(unsafe {  [0_i16; 10]
    })
}

/// The static, initialised exactly once.
pub static _manual_11: std::sync::OnceLock<_manual_11_SyncCell<[i16; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _manual_11_get() -> &'static [i16; 10] {
    &_manual_11.get_or_init(|| unsafe { __static_init__manual_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _manual_11_get_mut() -> &'static mut [i16; 10] {
    let cell = _manual_11.get_or_init(|| unsafe { __static_init__manual_11() });
    &mut (*(cell as *const _manual_11_SyncCell<[i16; 10]> as *mut _manual_11_SyncCell<[i16; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _SpillTable_12_SyncCell<T>(T);
impl<T> std::ops::Deref for _SpillTable_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _SpillTable_12_SyncCell<T> {}
unsafe impl<T> Send for _SpillTable_12_SyncCell<T> {}

unsafe fn __static_init__SpillTable_12() -> _SpillTable_12_SyncCell<[c_char; 16]> {
    _SpillTable_12_SyncCell(unsafe {
        [
            (8 as c_char),
            (6 as c_char),
            (2 as c_char),
            (-1_i32 as c_char),
            (0 as c_char),
            (7 as c_char),
            (1 as c_char),
            (-1_i32 as c_char),
            (4 as c_char),
            (5 as c_char),
            (3 as c_char),
            (-1_i32 as c_char),
            (-1_i32 as c_char),
            (-1_i32 as c_char),
            (-1_i32 as c_char),
            (-1_i32 as c_char),
        ]

    })
}

/// The static, initialised exactly once.
pub static _SpillTable_12: std::sync::OnceLock<_SpillTable_12_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _SpillTable_12_get() -> &'static [c_char; 16] {
    &_SpillTable_12.get_or_init(|| unsafe { __static_init__SpillTable_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _SpillTable_12_get_mut() -> &'static mut [c_char; 16] {
    let cell = _SpillTable_12.get_or_init(|| unsafe { __static_init__SpillTable_12() });
    &mut (*(cell as *const _SpillTable_12_SyncCell<[c_char; 16]> as *mut _SpillTable_12_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _gigundo_13_SyncCell<T>(T);
impl<T> std::ops::Deref for _gigundo_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _gigundo_13_SyncCell<T> {}
unsafe impl<T> Send for _gigundo_13_SyncCell<T> {}

unsafe fn __static_init__gigundo_13() -> _gigundo_13_SyncCell<[i16; 26]> {
    _gigundo_13_SyncCell(unsafe {
    [
        (-(((2) * ((1) << (6))) - (2)) as i16),
        (-(((2) * ((1) << (6))) - (1)) as i16),
        (-((2) * ((1) << (6))) as i16),
        (-(((2) * ((1) << (6))) + (1)) as i16),
        (-(((2) * ((1) << (6))) + (2)) as i16),
        (-(((1) * ((1) << (6))) - (2)) as i16),
        (-(((1) * ((1) << (6))) - (1)) as i16),
        (-((1) * ((1) << (6))) as i16),
        (-(((1) * ((1) << (6))) + (1)) as i16),
        (-(((1) * ((1) << (6))) + (2)) as i16),
        (-(((0) * ((1) << (6))) - (2)) as i16),
        (-(((0) * ((1) << (6))) - (1)) as i16),
        (-((0) * ((1) << (6))) as i16),
        (-(((0) * ((1) << (6))) + (1)) as i16),
        (-(((0) * ((1) << (6))) + (2)) as i16),
        ((((1) * ((1) << (6))) - (2)) as i16),
        ((((1) * ((1) << (6))) - (1)) as i16),
        (((1) * ((1) << (6))) as i16),
        ((((1) * ((1) << (6))) + (1)) as i16),
        ((((1) * ((1) << (6))) + (2)) as i16),
        ((((2) * ((1) << (6))) - (2)) as i16),
        ((((2) * ((1) << (6))) - (1)) as i16),
        (((2) * ((1) << (6))) as i16),
        ((((2) * ((1) << (6))) + (1)) as i16),
        ((((2) * ((1) << (6))) + (2)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static _gigundo_13: std::sync::OnceLock<_gigundo_13_SyncCell<[i16; 26]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _gigundo_13_get() -> &'static [i16; 26] {
    &_gigundo_13.get_or_init(|| unsafe { __static_init__gigundo_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _gigundo_13_get_mut() -> &'static mut [i16; 26] {
    let cell = _gigundo_13.get_or_init(|| unsafe { __static_init__gigundo_13() });
    &mut (*(cell as *const _gigundo_13_SyncCell<[i16; 26]> as *mut _gigundo_13_SyncCell<[i16; 26]>)).0
}
pub unsafe fn Coord_Move_14(mut start: u32, mut dir: DirType, mut distance: u16) -> u32 {
    let mut x: i16 = ((unsafe { Coord_X_1(start) }) as i16);
    let mut y: i16 = ((unsafe { Coord_Y_2(start) }) as i16);
    (unsafe { Move_Point_15(&mut x, &mut y, dir, distance) });
    return (unsafe { XY_Coord_0((x as i32), (y as i32)) });
}
pub unsafe fn Coord_Scatter_16(mut coord: u32, mut distance: u32, mut lock: bool) -> u32 {
    let mut newcoord: u32 = 0_u32;
    newcoord = (unsafe {
        Coord_Move_14(
            coord,
            (unsafe { Random_Pick_8(DirType_DIR_N, DirType_DIR_MAX) }),
            (distance as u16),
        )
    });
    if (((newcoord as i64) & (3221274624_i64)) != 0) {
        newcoord = coord;
    }
    if lock {
        newcoord = (unsafe { Coord_Snap_5(newcoord) });
    }
    return (newcoord);
}
pub unsafe fn calcx_17(mut param1: i16, mut distance: i16) -> i32 {
    let mut ax: u32 = ((param1 as u16) as u32);
    let mut prod: u32 = ((param1 as i32) as u32).wrapping_mul(((distance as i32) as u32));
    let mut dx: u32 = (((prod) >> (16)) & (65535_u32));
    let mut cf: u32 = (((prod) & (65535_u32)) >> (15));
    ax = (((prod) << (1)) & (65535_u32));
    dx = ((((dx) << (1)) | (cf)) & (65535_u32));
    ax = (((((dx) & (255_u32)) << (8)) | (((ax) >> (8)) & (255_u32))) & (65535_u32));
    let mut result: i32 = (ax as i32);
    return (result);
}
pub unsafe fn calcy_18(mut param1: i16, mut distance: i16) -> i32 {
    let mut ax: u32 = ((param1 as u16) as u32);
    let mut prod: u32 = ((param1 as i32) as u32).wrapping_mul(((distance as i32) as u32));
    let mut dx: u32 = (((prod) >> (16)) & (65535_u32));
    let mut cf: u32 = (((prod) & (65535_u32)) >> (15));
    ax = (((prod) << (1)) & (65535_u32));
    dx = ((((dx) << (1)) | (cf)) & (65535_u32));
    ax = (((((dx) & (255_u32)) << (8)) | (((ax) >> (8)) & (255_u32))) & (65535_u32));
    let mut result: i32 = (ax as i32);
    result = -result;
    return (result);
}
pub unsafe fn Move_Point_15(mut x: *mut i16, mut y: *mut i16, mut dir: DirType, mut distance: u16) {
    distance = distance;
    let mut cos_table: *mut c_char = ((&(*CosTable_19_get_mut())[(0) as usize] as *const u8) as *const u8
        as *mut c_char);
    {
        let mut __tmp_0 = (unsafe {
            calcx_17(
                ((*cos_table.offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*x) = (((*x) as i32) + __tmp_0) as i16
    };
    let mut sin_table: *mut c_char = ((&(*SinTable_20_get_mut())[(0) as usize] as *const u8) as *const u8
        as *mut c_char);
    {
        let mut __tmp_1 = (unsafe {
            calcy_18(
                ((*sin_table.offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*y) = (((*y) as i32) + __tmp_1) as i16
    };
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CosTable_19_SyncCell<T>(T);
impl<T> std::ops::Deref for CosTable_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CosTable_19_SyncCell<T> {}
unsafe impl<T> Send for CosTable_19_SyncCell<T> {}

unsafe fn __static_init_CosTable_19() -> CosTable_19_SyncCell<[u8; 256]> {
    CosTable_19_SyncCell(unsafe {
    [
        0_u8, 3_u8, 6_u8, 9_u8, 12_u8, 15_u8, 18_u8, 21_u8, 24_u8, 27_u8, 30_u8, 33_u8, 36_u8,
        39_u8, 42_u8, 45_u8, 48_u8, 51_u8, 54_u8, 57_u8, 59_u8, 62_u8, 65_u8, 67_u8, 70_u8, 73_u8,
        75_u8, 78_u8, 80_u8, 82_u8, 85_u8, 87_u8, 89_u8, 91_u8, 94_u8, 96_u8, 98_u8, 100_u8,
        101_u8, 103_u8, 105_u8, 107_u8, 108_u8, 110_u8, 111_u8, 113_u8, 114_u8, 116_u8, 117_u8,
        118_u8, 119_u8, 120_u8, 121_u8, 122_u8, 123_u8, 123_u8, 124_u8, 125_u8, 125_u8, 126_u8,
        126_u8, 126_u8, 126_u8, 126_u8, 127_u8, 126_u8, 126_u8, 126_u8, 126_u8, 126_u8, 125_u8,
        125_u8, 124_u8, 123_u8, 123_u8, 122_u8, 121_u8, 120_u8, 119_u8, 118_u8, 117_u8, 116_u8,
        114_u8, 113_u8, 112_u8, 110_u8, 108_u8, 107_u8, 105_u8, 103_u8, 102_u8, 100_u8, 98_u8,
        96_u8, 94_u8, 91_u8, 89_u8, 87_u8, 85_u8, 82_u8, 80_u8, 78_u8, 75_u8, 73_u8, 70_u8, 67_u8,
        65_u8, 62_u8, 59_u8, 57_u8, 54_u8, 51_u8, 48_u8, 45_u8, 42_u8, 39_u8, 36_u8, 33_u8, 30_u8,
        27_u8, 24_u8, 21_u8, 18_u8, 15_u8, 12_u8, 9_u8, 6_u8, 3_u8, 0_u8, 253_u8, 250_u8, 247_u8,
        244_u8, 241_u8, 238_u8, 235_u8, 232_u8, 229_u8, 226_u8, 223_u8, 220_u8, 217_u8, 214_u8,
        211_u8, 208_u8, 205_u8, 202_u8, 199_u8, 197_u8, 194_u8, 191_u8, 189_u8, 186_u8, 183_u8,
        181_u8, 178_u8, 176_u8, 174_u8, 171_u8, 169_u8, 167_u8, 165_u8, 162_u8, 160_u8, 158_u8,
        156_u8, 154_u8, 153_u8, 151_u8, 149_u8, 148_u8, 146_u8, 145_u8, 143_u8, 142_u8, 140_u8,
        139_u8, 138_u8, 137_u8, 136_u8, 135_u8, 134_u8, 133_u8, 133_u8, 132_u8, 131_u8, 131_u8,
        130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8,
        131_u8, 131_u8, 132_u8, 133_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8,
        140_u8, 142_u8, 143_u8, 144_u8, 146_u8, 148_u8, 149_u8, 151_u8, 153_u8, 154_u8, 156_u8,
        158_u8, 160_u8, 162_u8, 165_u8, 167_u8, 169_u8, 171_u8, 174_u8, 176_u8, 178_u8, 181_u8,
        183_u8, 186_u8, 189_u8, 191_u8, 194_u8, 197_u8, 199_u8, 202_u8, 205_u8, 208_u8, 211_u8,
        214_u8, 217_u8, 220_u8, 223_u8, 226_u8, 229_u8, 232_u8, 235_u8, 238_u8, 241_u8, 244_u8,
        247_u8, 250_u8, 253_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static CosTable_19: std::sync::OnceLock<CosTable_19_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CosTable_19_get() -> &'static [u8; 256] {
    &CosTable_19.get_or_init(|| unsafe { __static_init_CosTable_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CosTable_19_get_mut() -> &'static mut [u8; 256] {
    let cell = CosTable_19.get_or_init(|| unsafe { __static_init_CosTable_19() });
    &mut (*(cell as *const CosTable_19_SyncCell<[u8; 256]> as *mut CosTable_19_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SinTable_20_SyncCell<T>(T);
impl<T> std::ops::Deref for SinTable_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SinTable_20_SyncCell<T> {}
unsafe impl<T> Send for SinTable_20_SyncCell<T> {}

unsafe fn __static_init_SinTable_20() -> SinTable_20_SyncCell<[u8; 256]> {
    SinTable_20_SyncCell(unsafe {
    [
        127_u8, 126_u8, 126_u8, 126_u8, 126_u8, 126_u8, 125_u8, 125_u8, 124_u8, 123_u8, 123_u8,
        122_u8, 121_u8, 120_u8, 119_u8, 118_u8, 117_u8, 116_u8, 114_u8, 113_u8, 112_u8, 110_u8,
        108_u8, 107_u8, 105_u8, 103_u8, 102_u8, 100_u8, 98_u8, 96_u8, 94_u8, 91_u8, 89_u8, 87_u8,
        85_u8, 82_u8, 80_u8, 78_u8, 75_u8, 73_u8, 70_u8, 67_u8, 65_u8, 62_u8, 59_u8, 57_u8, 54_u8,
        51_u8, 48_u8, 45_u8, 42_u8, 39_u8, 36_u8, 33_u8, 30_u8, 27_u8, 24_u8, 21_u8, 18_u8, 15_u8,
        12_u8, 9_u8, 6_u8, 3_u8, 0_u8, 253_u8, 250_u8, 247_u8, 244_u8, 241_u8, 238_u8, 235_u8,
        232_u8, 229_u8, 226_u8, 223_u8, 220_u8, 217_u8, 214_u8, 211_u8, 208_u8, 205_u8, 202_u8,
        199_u8, 197_u8, 194_u8, 191_u8, 189_u8, 186_u8, 183_u8, 181_u8, 178_u8, 176_u8, 174_u8,
        171_u8, 169_u8, 167_u8, 165_u8, 162_u8, 160_u8, 158_u8, 156_u8, 154_u8, 153_u8, 151_u8,
        149_u8, 148_u8, 146_u8, 145_u8, 143_u8, 142_u8, 140_u8, 139_u8, 138_u8, 137_u8, 136_u8,
        135_u8, 134_u8, 133_u8, 133_u8, 132_u8, 131_u8, 131_u8, 130_u8, 130_u8, 130_u8, 130_u8,
        130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 130_u8, 131_u8, 131_u8, 132_u8, 133_u8,
        133_u8, 134_u8, 135_u8, 136_u8, 137_u8, 138_u8, 139_u8, 140_u8, 142_u8, 143_u8, 144_u8,
        146_u8, 148_u8, 149_u8, 151_u8, 153_u8, 154_u8, 156_u8, 158_u8, 160_u8, 162_u8, 165_u8,
        167_u8, 169_u8, 171_u8, 174_u8, 176_u8, 178_u8, 181_u8, 183_u8, 186_u8, 189_u8, 191_u8,
        194_u8, 197_u8, 199_u8, 202_u8, 205_u8, 208_u8, 211_u8, 214_u8, 217_u8, 220_u8, 223_u8,
        226_u8, 229_u8, 232_u8, 235_u8, 238_u8, 241_u8, 244_u8, 247_u8, 250_u8, 253_u8, 0_u8, 3_u8,
        6_u8, 9_u8, 12_u8, 15_u8, 18_u8, 21_u8, 24_u8, 27_u8, 30_u8, 33_u8, 36_u8, 39_u8, 42_u8,
        45_u8, 48_u8, 51_u8, 54_u8, 57_u8, 59_u8, 62_u8, 65_u8, 67_u8, 70_u8, 73_u8, 75_u8, 78_u8,
        80_u8, 82_u8, 85_u8, 87_u8, 89_u8, 91_u8, 94_u8, 96_u8, 98_u8, 100_u8, 101_u8, 103_u8,
        105_u8, 107_u8, 108_u8, 110_u8, 111_u8, 113_u8, 114_u8, 116_u8, 117_u8, 118_u8, 119_u8,
        120_u8, 121_u8, 122_u8, 123_u8, 123_u8, 124_u8, 125_u8, 125_u8, 126_u8, 126_u8, 126_u8,
        126_u8, 126_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static SinTable_20: std::sync::OnceLock<SinTable_20_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SinTable_20_get() -> &'static [u8; 256] {
    &SinTable_20.get_or_init(|| unsafe { __static_init_SinTable_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SinTable_20_get_mut() -> &'static mut [u8; 256] {
    let cell = SinTable_20.get_or_init(|| unsafe { __static_init_SinTable_20() });
    &mut (*(cell as *const SinTable_20_SyncCell<[u8; 256]> as *mut SinTable_20_SyncCell<[u8; 256]>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *Pixel2Lepton_7_get();
}
