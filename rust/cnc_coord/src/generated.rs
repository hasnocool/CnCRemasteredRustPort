use std::ffi::{c_char};
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_0 {
    pub Lepton: u8,
    pub Cell: u8,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union LEPTON_COMPOSITE {
    pub Raw: u16,
    pub Sub: anon_0,
}
impl Default for LEPTON_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_1 {
    pub X: LEPTON_COMPOSITE,
    pub Y: LEPTON_COMPOSITE,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union COORD_COMPOSITE {
    pub Coord: u32,
    pub Sub: anon_1,
}
impl Default for COORD_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// The shipped `CELL_COMPOSITE::Sub`: two 7-bit bitfields over one `u16`.
///
/// The shipped header spells them `unsigned X : 7; unsigned Y : 7;`, which packs
/// X into bits 0..6 and Y into bits 7..13. A Rust struct cannot declare a
/// bitfield, so the pair is packed by hand -- and the harness measures the
/// consequence of getting it wrong: `XY_Cell(0, 1)` answers 128, not 256.
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_2 {
    /// X in bits 0..6, Y in bits 7..13, and two bits unused.
    pub Bits: u16,
}

impl anon_2 {
    /// The X offset, in 0..127.
    #[inline]
    pub fn x(&self) -> u32 {
        ((self.Bits) & (0x7fu16)) as u32
    }

    /// The Y offset, in 0..127.
    #[inline]
    pub fn y(&self) -> u32 {
        (((self.Bits) >> (7)) & (0x7fu16)) as u32
    }

    /// Set the X offset, which is a 7-bit field.
    #[inline]
    pub fn set_x(&mut self, value: u32) {
        self.Bits = (((self.Bits) & (0xff80u16)) | ((value & 0x7fu32) as u16));
    }

    /// Set the Y offset, which is a 7-bit field.
    #[inline]
    pub fn set_y(&mut self, value: u32) {
        self.Bits = (((self.Bits) & (0x007fu16))
                     | (((value & 0x7fu32) as u16) << 7));
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union CELL_COMPOSITE {
    pub Cell: i16,
    pub Sub: anon_2,
}
impl Default for CELL_COMPOSITE {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub type anon_3 = u32;
pub const anon_3_DIR_MIN: anon_3 = 0;
pub const anon_3_DIR_N: anon_3 = 0;
pub const anon_3_DIR_NE: anon_3 = 32;
pub const anon_3_DIR_E: anon_3 = 64;
pub const anon_3_DIR_SE: anon_3 = 96;
pub const anon_3_DIR_S: anon_3 = 128;
pub const anon_3_DIR_SW: anon_3 = 160;
pub const anon_3_DIR_W: anon_3 = 192;
pub const anon_3_DIR_NW: anon_3 = 224;
pub const anon_3_DIR_MAX: anon_3 = 255;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TargetClass {
    Value: u32,
}
impl TargetClass {
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (*this).Value;
    }
}
impl Default for TargetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TargetClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_4 = u32;
pub const anon_4_FACING_COUNT: anon_4 = 8;
// cpp2rust flattens `COORDINATE` to `u32` and `CELL` to `i16`, but the shipped
// code spells both as *unions* -- `COORD_COMPOSITE` and `CELL_COMPOSITE` -- and
// reads their `Sub` fields directly. These two are the interpretive step the
// flattening dropped: they rebuild the union the shipped parameter already was,
// so every read below is the shipped read.
#[inline]
unsafe fn coord_bits(coord: u32) -> COORD_COMPOSITE {
    let mut u: COORD_COMPOSITE = <COORD_COMPOSITE>::default();
    u.Coord = coord;
    u
}

#[inline]
unsafe fn cell_bits(cell: i16) -> CELL_COMPOSITE {
    let mut u: CELL_COMPOSITE = <CELL_COMPOSITE>::default();
    u.Cell = cell;
    u
}

pub unsafe fn Coord_X_5(mut coord: u32) -> u16 {
    return (coord_bits(coord).Sub.X.Raw);
}
pub unsafe fn Coord_Y_6(mut coord: u32) -> u16 {
    return (coord_bits(coord).Sub.Y.Raw);
}
pub unsafe fn Coord_XCell_7(mut coord: u32) -> i16 {
    return ((coord_bits(coord).Sub.X.Sub.Cell) as i16);
}
pub unsafe fn Coord_YCell_8(mut coord: u32) -> i16 {
    return ((coord_bits(coord).Sub.Y.Sub.Cell) as i16);
}
pub unsafe fn Coord_XLepton_9(mut coord: u32) -> u16 {
    return ((coord_bits(coord).Sub.X.Sub.Lepton) as u16);
}
pub unsafe fn Coord_YLepton_10(mut coord: u32) -> u16 {
    return ((coord_bits(coord).Sub.Y.Sub.Lepton) as u16);
}
pub unsafe fn Cell_To_Lepton_11(mut cell_distance: i32) -> u16 {
    return (((cell_distance) * (256)) as u16);
}
pub unsafe fn Lepton_To_Cell_12(mut lepton_distance: u16) -> i16 {
    return (((lepton_distance as i32) >> (8)) as i16);
}
pub unsafe fn XY_Coord_13(mut x: u16, mut y: u16) -> u32 {
    let mut c: COORD_COMPOSITE = <COORD_COMPOSITE>::default();
    c.Coord = 0_u32;
    c.Sub.X.Raw = x;
    c.Sub.Y.Raw = y;
    return (c.Coord);
}
pub unsafe fn XY_Cell_14(mut x: i32, mut y: i32) -> i16 {
    let mut c: CELL_COMPOSITE = <CELL_COMPOSITE>::default();
    c.Cell = 0_i16;
    c.Sub.set_x(x as u32);
    c.Sub.set_y(y as u32);
    return (c.Cell);
}
pub unsafe fn As_Coord_15(mut target: TargetClass) -> u32 {
    return (unsafe { TargetClass::to_u32(&raw const target) });
}
pub unsafe fn Direction_16(mut coord1: u32, mut coord2: u32) -> u8 {
    let mut x: i32 = ((((unsafe { Coord_X_5(coord2) }) as i16) as i32)
        - (((unsafe { Coord_X_5(coord1) }) as i16) as i32));
    let mut y: i32 = ((((unsafe { Coord_Y_6(coord2) }) as i16) as i32)
        - (((unsafe { Coord_Y_6(coord1) }) as i16) as i32));
    if ((x) == (0)) && ((y) == (0)) {
        return (anon_3_DIR_N as u8);
    }
    if ((x) == (0)) {
        return (if ((y) > (0)) {
            anon_3_DIR_S
        } else {
            anon_3_DIR_N
        } as u8);
    }
    if ((y) == (0)) {
        return (if ((x) > (0)) {
            anon_3_DIR_E
        } else {
            anon_3_DIR_W
        } as u8);
    }
    if ((x) == (y)) {
        return (if ((x) > (0)) {
            anon_3_DIR_SE
        } else {
            anon_3_DIR_NW
        } as u8);
    }
    if ((x) == (-y)) {
        return (if ((x) > (0)) {
            anon_3_DIR_NE
        } else {
            anon_3_DIR_SW
        } as u8);
    }
    let mut ax: i32 = if ((x) < (0)) { -x } else { x };
    let mut ay: i32 = if ((y) < (0)) { -y } else { y };
    let mut bigger: i32 = if ((ax) > (ay)) { ax } else { ay };
    let mut smaller: i32 = if ((ax) > (ay)) { ay } else { ax };
    if (((smaller) * (2)) <= (bigger)) {
        return (if ((x) > (0)) {
            anon_3_DIR_E
        } else {
            anon_3_DIR_W
        } as u8);
    }
    if (((bigger) * (2)) <= (smaller)) {
        return (if ((y) > (0)) {
            anon_3_DIR_S
        } else {
            anon_3_DIR_N
        } as u8);
    }
    return (if ((x) > (0)) {
        (if ((y) > (0)) {
            anon_3_DIR_SE
        } else {
            anon_3_DIR_NE
        })
    } else {
        (if ((y) > (0)) {
            anon_3_DIR_SW
        } else {
            anon_3_DIR_NW
        })
    } as u8);
}
pub unsafe fn Direction_17(mut cell1: i16, mut cell2: i16) -> u8 {
    let mut x1: i32 = (cell_bits(cell2).Sub.x() as i32);
    let mut y1: i32 = (cell_bits(cell2).Sub.y() as i32);
    let mut x2: i32 = (cell_bits(cell1).Sub.x() as i32);
    let mut y2: i32 = (cell_bits(cell1).Sub.y() as i32);
    let mut x: i32 = ((x1) - (x2));
    let mut y: i32 = ((y1) - (y2));
    if ((x) == (0)) && ((y) == (0)) {
        return (anon_3_DIR_N as u8);
    }
    if ((x) == (0)) {
        return (if ((y) > (0)) {
            anon_3_DIR_S
        } else {
            anon_3_DIR_N
        } as u8);
    }
    if ((y) == (0)) {
        return (if ((x) > (0)) {
            anon_3_DIR_E
        } else {
            anon_3_DIR_W
        } as u8);
    }
    let mut ax: i32 = if ((x) < (0)) { -x } else { x };
    let mut ay: i32 = if ((y) < (0)) { -y } else { y };
    if ((ax) == (ay)) {
        return (if ((x) > (0)) {
            (if ((y) > (0)) {
                anon_3_DIR_SE
            } else {
                anon_3_DIR_NE
            })
        } else {
            (if ((y) > (0)) {
                anon_3_DIR_SW
            } else {
                anon_3_DIR_NW
            })
        } as u8);
    }
    if ((ax) > (ay)) {
        if (((ay) * (2)) <= (ax)) {
            return (if ((x) > (0)) {
                anon_3_DIR_E
            } else {
                anon_3_DIR_W
            } as u8);
        }
    } else {
        if (((ax) * (2)) <= (ay)) {
            return (if ((y) > (0)) {
                anon_3_DIR_S
            } else {
                anon_3_DIR_N
            } as u8);
        }
    }
    return (if ((x) > (0)) {
        (if ((y) > (0)) {
            anon_3_DIR_SE
        } else {
            anon_3_DIR_NE
        })
    } else {
        (if ((y) > (0)) {
            anon_3_DIR_SW
        } else {
            anon_3_DIR_NW
        })
    } as u8);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TRect_unsigned_short_ {
    pub X: u16,
    pub Y: u16,
    pub Width: u16,
    pub Height: u16,
}
impl TRect_unsigned_short_ {
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return ((((*this).Width as i32) > (0)) && (((*this).Height as i32) > (0)));
    }
}
pub unsafe fn Pixel_To_Lepton_18(mut pixel: i32) -> u16 {
    return ((((((pixel) * (256)) + ((24) / (2)))
        - (if ((pixel) < (0)) { ((24) - (1)) } else { 0 }))
        / (24)) as u16);
}
pub unsafe fn min_19(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) < (value2)) {
        return (value1);
    }
    return (value2);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Pixel2Lepton_20_SyncCell<T>(T);
impl<T> std::ops::Deref for Pixel2Lepton_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Pixel2Lepton_20_SyncCell<T> {}
unsafe impl<T> Send for Pixel2Lepton_20_SyncCell<T> {}

unsafe fn __static_init_Pixel2Lepton_20() -> Pixel2Lepton_20_SyncCell<[u8; 24]> {
    Pixel2Lepton_20_SyncCell(unsafe { 
        [
            0_u8, 11_u8, 21_u8, 32_u8, 43_u8, 53_u8, 64_u8, 75_u8, 85_u8, 96_u8, 107_u8, 117_u8,
            128_u8, 139_u8, 149_u8, 160_u8, 171_u8, 181_u8, 192_u8, 203_u8, 213_u8, 224_u8, 235_u8,
            245_u8,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Pixel2Lepton_20: std::sync::OnceLock<Pixel2Lepton_20_SyncCell<[u8; 24]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_20_get() -> &'static [u8; 24] {
    &Pixel2Lepton_20.get_or_init(|| unsafe { __static_init_Pixel2Lepton_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Pixel2Lepton_20_get_mut() -> &'static mut [u8; 24] {
    let cell = Pixel2Lepton_20.get_or_init(|| unsafe { __static_init_Pixel2Lepton_20() });
    &mut (*(cell as *const Pixel2Lepton_20_SyncCell<[u8; 24]> as *mut Pixel2Lepton_20_SyncCell<[u8; 24]>)).0
}
pub unsafe fn Random_Pick_21(mut low: i32, mut high: i32) -> i32 {
    return low;
}
pub unsafe fn Coord_Snap_22(mut coord: u32) -> u32 {
    return coord;
}
pub unsafe fn Coord_Cell_23(mut coord: u32) -> i16 {
    let mut cell: CELL_COMPOSITE = <CELL_COMPOSITE>::default();
    cell.Cell = 0_i16;
    cell.Sub.set_x(coord_bits(coord).Sub.X.Sub.Cell as u32);
    cell.Sub.set_y(coord_bits(coord).Sub.Y.Sub.Cell as u32);
    return (cell.Cell);
}
pub unsafe fn Distance_24(mut target1: TargetClass, mut target2: TargetClass) -> i32 {
    return (unsafe {
        let _coord1: u32 = (unsafe { As_Coord_15(target1) });
        let _coord2: u32 = (unsafe { As_Coord_15(target2) });
        Distance_25(_coord1, _coord2)
    });
}
pub unsafe fn Distance_25(mut coord1: u32, mut coord2: u32) -> i32 {
    let mut diff1: i32 = 0_i32;
    let mut diff2: i32 = 0_i32;
    diff1 = (((unsafe { Coord_Y_6(coord1) }) as i32) - ((unsafe { Coord_Y_6(coord2) }) as i32));
    if ((diff1) < (0)) {
        diff1 = -diff1;
    }
    diff2 = (((unsafe { Coord_X_5(coord1) }) as i32) - ((unsafe { Coord_X_5(coord2) }) as i32));
    if ((diff2) < (0)) {
        diff2 = -diff2;
    }
    if ((diff1) > (diff2)) {
        return (((diff1 as u32).wrapping_add(((diff2 as u32).wrapping_div(2_u32)))) as i32);
    }
    return (((diff2 as u32).wrapping_add(((diff1 as u32).wrapping_div(2_u32)))) as i32);
}
pub unsafe fn Coord_Spillage_List_26(mut coord: u32, mut maxsize: i32) -> *const i16 {
    let mut index: i32 = 0;
    let mut x: i32 = 0_i32;
    let mut y: i32 = 0_i32;
    if ((maxsize) > ((24) * (2))) {
        return (&(*_gigundo_30_get_mut())[(0) as usize]
            as *const i16);
    }
    if ((maxsize) > (24)) {
        maxsize = ((unsafe { min_19(maxsize, ((24) * (2))) }) / (2));
        x = (((24) * ((unsafe { Coord_XLepton_9(coord) }) as i32)) / (256));
        y = (((24) * ((unsafe { Coord_YLepton_10(coord) }) as i32)) / (256));
        let mut left: i32 = ((x) - (maxsize));
        let mut right: i32 = ((x) + (maxsize));
        let mut top: i32 = ((y) - (maxsize));
        let mut bottom: i32 = ((y) + (maxsize));
        (*_manual_28_get_mut())
            [(index.postfix_inc()) as usize] = 0_i16;
        if ((left) < (0)) {
            (*_manual_28_get_mut())
                [(index.postfix_inc()) as usize] = (-1_i32 as i16);
        }
        if ((right) >= (24)) {
            (*_manual_28_get_mut())
                [(index.postfix_inc()) as usize] = 1_i16;
        }
        if ((top) < (0)) {
            (*_manual_28_get_mut())
                [(index.postfix_inc()) as usize] = (-128_i32 as i16);
        }
        if ((bottom) >= (24)) {
            (*_manual_28_get_mut())
                [(index.postfix_inc()) as usize] = 128_i16;
        }
        if ((left) < (0)) && ((top) < (0)) {
            (*_manual_28_get_mut())
                [(index.postfix_inc()) as usize] = (-((128) + (1)) as i16);
        }
        if ((right) >= (24)) && ((bottom) >= (24)) {
            (*_manual_28_get_mut())
                [(index.postfix_inc()) as usize] = (((128) + (1)) as i16);
        }
        if ((left) < (0)) && ((bottom) >= (24)) {
            (*_manual_28_get_mut())
                [(index.postfix_inc()) as usize] = (((128) - (1)) as i16);
        }
        if ((right) >= (24)) && ((top) < (0)) {
            (*_manual_28_get_mut())
                [(index.postfix_inc()) as usize] = (-((128) - (1)) as i16);
        }
        (*_manual_28_get_mut())[(index) as usize] = 32767_i16;
        return (&mut (*_manual_28_get_mut())[(0) as usize]
            as *mut i16)
            .cast_const();
    }
    let mut posval: i32 = ((*Pixel2Lepton_20_get_mut())
        [(((24) - (maxsize)) / (2)) as usize] as i32);
    x = (((unsafe { Coord_XLepton_9(coord) }) as i32) - (128));
    y = (((unsafe { Coord_YLepton_10(coord) }) as i32) - (128));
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
    return (&(*_MoveSpillage_27_get_mut())
        [((*_SpillTable_29_get_mut())[(index) as usize])
            as usize][(0) as usize] as *const i16);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _MoveSpillage_27_SyncCell<T>(T);
impl<T> std::ops::Deref for _MoveSpillage_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _MoveSpillage_27_SyncCell<T> {}
unsafe impl<T> Send for _MoveSpillage_27_SyncCell<T> {}

unsafe fn __static_init__MoveSpillage_27() -> _MoveSpillage_27_SyncCell<[[i16; 5]; 9]> {
    _MoveSpillage_27_SyncCell(unsafe { 
        [
            [0_i16, (-128_i32 as i16), 32767_i16, 0_i16, 0_i16],
            [
                0_i16,
                (-128_i32 as i16),
                1_i16,
                (-((128) - (1)) as i16),
                32767_i16,
            ],
            [0_i16, 1_i16, 32767_i16, 0_i16, 0_i16],
            [0_i16, 1_i16, 128_i16, (((128) + (1)) as i16), 32767_i16],
            [0_i16, 128_i16, 32767_i16, 0_i16, 0_i16],
            [
                0_i16,
                (-1_i32 as i16),
                128_i16,
                (((128) - (1)) as i16),
                32767_i16,
            ],
            [0_i16, (-1_i32 as i16), 32767_i16, 0_i16, 0_i16],
            [
                0_i16,
                (-1_i32 as i16),
                (-128_i32 as i16),
                (-((128) + (1)) as i16),
                32767_i16,
            ],
            [0_i16, 32767_i16, 0_i16, 0_i16, 0_i16],
        ]
    
    })
}

/// The static, initialised exactly once.
pub static _MoveSpillage_27: std::sync::OnceLock<_MoveSpillage_27_SyncCell<[[i16; 5]; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _MoveSpillage_27_get() -> &'static [[i16; 5]; 9] {
    &_MoveSpillage_27.get_or_init(|| unsafe { __static_init__MoveSpillage_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _MoveSpillage_27_get_mut() -> &'static mut [[i16; 5]; 9] {
    let cell = _MoveSpillage_27.get_or_init(|| unsafe { __static_init__MoveSpillage_27() });
    &mut (*(cell as *const _MoveSpillage_27_SyncCell<[[i16; 5]; 9]> as *mut _MoveSpillage_27_SyncCell<[[i16; 5]; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _manual_28_SyncCell<T>(T);
impl<T> std::ops::Deref for _manual_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _manual_28_SyncCell<T> {}
unsafe impl<T> Send for _manual_28_SyncCell<T> {}

unsafe fn __static_init__manual_28() -> _manual_28_SyncCell<[i16; 10]> {
    _manual_28_SyncCell(unsafe {  [0_i16; 10] 
    })
}

/// The static, initialised exactly once.
pub static _manual_28: std::sync::OnceLock<_manual_28_SyncCell<[i16; 10]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _manual_28_get() -> &'static [i16; 10] {
    &_manual_28.get_or_init(|| unsafe { __static_init__manual_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _manual_28_get_mut() -> &'static mut [i16; 10] {
    let cell = _manual_28.get_or_init(|| unsafe { __static_init__manual_28() });
    &mut (*(cell as *const _manual_28_SyncCell<[i16; 10]> as *mut _manual_28_SyncCell<[i16; 10]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _SpillTable_29_SyncCell<T>(T);
impl<T> std::ops::Deref for _SpillTable_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _SpillTable_29_SyncCell<T> {}
unsafe impl<T> Send for _SpillTable_29_SyncCell<T> {}

unsafe fn __static_init__SpillTable_29() -> _SpillTable_29_SyncCell<[i8; 16]> {
    _SpillTable_29_SyncCell(unsafe { 
    [
        8_i8,
        6_i8,
        2_i8,
        (-1_i32 as i8),
        0_i8,
        7_i8,
        1_i8,
        (-1_i32 as i8),
        4_i8,
        5_i8,
        3_i8,
        (-1_i32 as i8),
        (-1_i32 as i8),
        (-1_i32 as i8),
        (-1_i32 as i8),
        (-1_i32 as i8),
    ]

    })
}

/// The static, initialised exactly once.
pub static _SpillTable_29: std::sync::OnceLock<_SpillTable_29_SyncCell<[i8; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _SpillTable_29_get() -> &'static [i8; 16] {
    &_SpillTable_29.get_or_init(|| unsafe { __static_init__SpillTable_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _SpillTable_29_get_mut() -> &'static mut [i8; 16] {
    let cell = _SpillTable_29.get_or_init(|| unsafe { __static_init__SpillTable_29() });
    &mut (*(cell as *const _SpillTable_29_SyncCell<[i8; 16]> as *mut _SpillTable_29_SyncCell<[i8; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _gigundo_30_SyncCell<T>(T);
impl<T> std::ops::Deref for _gigundo_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _gigundo_30_SyncCell<T> {}
unsafe impl<T> Send for _gigundo_30_SyncCell<T> {}

unsafe fn __static_init__gigundo_30() -> _gigundo_30_SyncCell<[i16; 26]> {
    _gigundo_30_SyncCell(unsafe { 
    [
        (-(((2) * (128)) - (2)) as i16),
        (-(((2) * (128)) - (1)) as i16),
        (-((2) * (128)) as i16),
        (-(((2) * (128)) + (1)) as i16),
        (-(((2) * (128)) + (2)) as i16),
        (-(((1) * (128)) - (2)) as i16),
        (-(((1) * (128)) - (1)) as i16),
        (-((1) * (128)) as i16),
        (-(((1) * (128)) + (1)) as i16),
        (-(((1) * (128)) + (2)) as i16),
        (-(((0) * (128)) - (2)) as i16),
        (-(((0) * (128)) - (1)) as i16),
        (-((0) * (128)) as i16),
        (-(((0) * (128)) + (1)) as i16),
        (-(((0) * (128)) + (2)) as i16),
        ((((1) * (128)) - (2)) as i16),
        ((((1) * (128)) - (1)) as i16),
        (((1) * (128)) as i16),
        ((((1) * (128)) + (1)) as i16),
        ((((1) * (128)) + (2)) as i16),
        ((((2) * (128)) - (2)) as i16),
        ((((2) * (128)) - (1)) as i16),
        (((2) * (128)) as i16),
        ((((2) * (128)) + (1)) as i16),
        ((((2) * (128)) + (2)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static _gigundo_30: std::sync::OnceLock<_gigundo_30_SyncCell<[i16; 26]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _gigundo_30_get() -> &'static [i16; 26] {
    &_gigundo_30.get_or_init(|| unsafe { __static_init__gigundo_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _gigundo_30_get_mut() -> &'static mut [i16; 26] {
    let cell = _gigundo_30.get_or_init(|| unsafe { __static_init__gigundo_30() });
    &mut (*(cell as *const _gigundo_30_SyncCell<[i16; 26]> as *mut _gigundo_30_SyncCell<[i16; 26]>)).0
}
pub unsafe fn Coord_Spillage_List_31(
    mut coord: u32,
    rect: *const TRect_unsigned_short_,
    mut nocenter: bool,
) -> *const i16 {
    if !(unsafe { TRect_unsigned_short_::Is_Valid(&raw const (*rect)) }) {
        return (*_list_32_get_mut()).as_ptr();
    }
    let mut coordcell: i16 = (unsafe { Coord_Cell_23(coord) });
    let mut x: u16 = (unsafe { Coord_X_5(coord) });
    let mut y: u16 = (unsafe { Coord_Y_6(coord) });
    let mut startx: LEPTON_COMPOSITE = <LEPTON_COMPOSITE>::default();
    let mut starty: LEPTON_COMPOSITE = <LEPTON_COMPOSITE>::default();
    let mut endx: LEPTON_COMPOSITE = <LEPTON_COMPOSITE>::default();
    let mut endy: LEPTON_COMPOSITE = <LEPTON_COMPOSITE>::default();
    startx.Raw = (((x as i32)
        + (((unsafe { Pixel_To_Lepton_18(((*rect).X as i32)) }) as i16) as i32))
        as u16);
    starty.Raw = (((y as i32)
        + (((unsafe { Pixel_To_Lepton_18(((*rect).Y as i32)) }) as i16) as i32))
        as u16);
    endx.Raw = (((startx.Raw as i32)
        + ((unsafe { Pixel_To_Lepton_18((((*rect).Width as i32) - (1))) }) as i32))
        as u16);
    endy.Raw = (((starty.Raw as i32)
        + ((unsafe { Pixel_To_Lepton_18((((*rect).Height as i32) - (1))) }) as i32))
        as u16);
    let mut cellx: i32 = (startx.Sub.Cell as i32);
    let mut cellx2: i32 = (endx.Sub.Cell as i32);
    let mut celly: i32 = (starty.Sub.Cell as i32);
    let mut celly2: i32 = (endy.Sub.Cell as i32);
    let mut count: i32 = 0;
    let mut ptr: *mut i16 =
        (*_spillagelist_33_get_mut()).as_mut_ptr();
    {
        let mut yy: i32 = celly;
        'loop_: while ((yy) <= (celly2)) {
            'for_body: {
                {
                    let mut xx: i32 = cellx;
                    'loop__2: while ((xx) <= (cellx2)) {
                        'for_body_2: {
                            let mut offset: i16 = ((((unsafe { XY_Cell_14(xx, yy) }) as i32)
                                - (coordcell as i32))
                                as i16);
                            if (!(nocenter)) || ((offset as i32) != (0)) {
                                (*ptr.postfix_inc()) = offset;
                                count.postfix_inc();
                                if ((((count) + (2)) as usize)
                                    >= ((::std::mem::size_of::<[i16; 128]>() as usize)
                                        .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                                {
                                    break 'loop__2;
                                }
                            }
                        }
                        xx.postfix_inc();
                    }
                }
                if ((((count) + (2)) as usize)
                    >= ((::std::mem::size_of::<[i16; 128]>() as usize)
                        .wrapping_div((::std::mem::size_of::<i16>() as usize))))
                {
                    break 'loop_;
                }
            }
            yy.postfix_inc();
        }
    }
    (*ptr) = 32767_i16;
    return ((*_spillagelist_33_get_mut()).as_mut_ptr())
        .cast_const();
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_32_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_32_SyncCell<T> {}
unsafe impl<T> Send for _list_32_SyncCell<T> {}

unsafe fn __static_init__list_32() -> _list_32_SyncCell<[i16; 1]> {
    _list_32_SyncCell(unsafe {  [32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _list_32: std::sync::OnceLock<_list_32_SyncCell<[i16; 1]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_32_get() -> &'static [i16; 1] {
    &_list_32.get_or_init(|| unsafe { __static_init__list_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_32_get_mut() -> &'static mut [i16; 1] {
    let cell = _list_32.get_or_init(|| unsafe { __static_init__list_32() });
    &mut (*(cell as *const _list_32_SyncCell<[i16; 1]> as *mut _list_32_SyncCell<[i16; 1]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _spillagelist_33_SyncCell<T>(T);
impl<T> std::ops::Deref for _spillagelist_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _spillagelist_33_SyncCell<T> {}
unsafe impl<T> Send for _spillagelist_33_SyncCell<T> {}

unsafe fn __static_init__spillagelist_33() -> _spillagelist_33_SyncCell<[i16; 128]> {
    _spillagelist_33_SyncCell(unsafe {  [0_i16; 128] 
    })
}

/// The static, initialised exactly once.
pub static _spillagelist_33: std::sync::OnceLock<_spillagelist_33_SyncCell<[i16; 128]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _spillagelist_33_get() -> &'static [i16; 128] {
    &_spillagelist_33.get_or_init(|| unsafe { __static_init__spillagelist_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _spillagelist_33_get_mut() -> &'static mut [i16; 128] {
    let cell = _spillagelist_33.get_or_init(|| unsafe { __static_init__spillagelist_33() });
    &mut (*(cell as *const _spillagelist_33_SyncCell<[i16; 128]> as *mut _spillagelist_33_SyncCell<[i16; 128]>)).0
}
pub unsafe fn Coord_Move_34(mut start: u32, mut dir: u8, mut distance: u16) -> u32 {
    (unsafe {
        let _x: *mut i16 = &mut (*((&mut start as *mut u32) as *mut i16));
        let _y: *mut i16 = &mut (*(((&mut start as *mut u32) as *mut i16).offset((1) as isize)));
        Move_Point_35(_x, _y, dir, distance)
    });
    return (start);
}
pub unsafe fn Coord_Scatter_36(mut coord: u32, mut distance: u32, mut lock: bool) -> u32 {
    let mut newcoord: u32 = 0_u32;
    newcoord = (unsafe {
        Coord_Move_34(
            coord,
            ((unsafe { Random_Pick_21((anon_3_DIR_N as i32), (anon_3_DIR_MAX as i32)) }) as u8),
            (distance as u16),
        )
    });
    if (((newcoord) & (4026531840_u32)) != 0) {
        newcoord = coord;
    }
    if lock {
        newcoord = (unsafe { Coord_Snap_22(newcoord) });
    }
    return (newcoord);
}
pub unsafe fn calcx_37(mut param1: i16, mut distance: i16) -> i32 {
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
pub unsafe fn calcy_38(mut param1: i16, mut distance: i16) -> i32 {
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
pub unsafe fn Move_Point_35(mut x: *mut i16, mut y: *mut i16, mut dir: u8, mut distance: u16) {
    distance = distance;
    {
        let mut __tmp_0 = (unsafe {
            calcx_37(
                ((*(*_cos_table_41_get_mut())
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*x) = (((*x) as i32) + __tmp_0) as i16
    };
    {
        let mut __tmp_1 = (unsafe {
            calcy_38(
                ((*(*_sin_table_42_get_mut())
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*y) = (((*y) as i32) + __tmp_1) as i16
    };
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CosTable_39_SyncCell<T>(T);
impl<T> std::ops::Deref for CosTable_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CosTable_39_SyncCell<T> {}
unsafe impl<T> Send for CosTable_39_SyncCell<T> {}

unsafe fn __static_init_CosTable_39() -> CosTable_39_SyncCell<[u8; 256]> {
    CosTable_39_SyncCell(unsafe { 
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
pub static CosTable_39: std::sync::OnceLock<CosTable_39_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CosTable_39_get() -> &'static [u8; 256] {
    &CosTable_39.get_or_init(|| unsafe { __static_init_CosTable_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CosTable_39_get_mut() -> &'static mut [u8; 256] {
    let cell = CosTable_39.get_or_init(|| unsafe { __static_init_CosTable_39() });
    &mut (*(cell as *const CosTable_39_SyncCell<[u8; 256]> as *mut CosTable_39_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SinTable_40_SyncCell<T>(T);
impl<T> std::ops::Deref for SinTable_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SinTable_40_SyncCell<T> {}
unsafe impl<T> Send for SinTable_40_SyncCell<T> {}

unsafe fn __static_init_SinTable_40() -> SinTable_40_SyncCell<[u8; 256]> {
    SinTable_40_SyncCell(unsafe { 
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
pub static SinTable_40: std::sync::OnceLock<SinTable_40_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SinTable_40_get() -> &'static [u8; 256] {
    &SinTable_40.get_or_init(|| unsafe { __static_init_SinTable_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SinTable_40_get_mut() -> &'static mut [u8; 256] {
    let cell = SinTable_40.get_or_init(|| unsafe { __static_init_SinTable_40() });
    &mut (*(cell as *const SinTable_40_SyncCell<[u8; 256]> as *mut SinTable_40_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _cos_table_41_SyncCell<T>(T);
impl<T> std::ops::Deref for _cos_table_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _cos_table_41_SyncCell<T> {}
unsafe impl<T> Send for _cos_table_41_SyncCell<T> {}

unsafe fn __static_init__cos_table_41() -> _cos_table_41_SyncCell<*const c_char> {
    _cos_table_41_SyncCell(unsafe { 
        ((&(*CosTable_39_get_mut())[(0) as usize] as *const u8)
            as *const u8 as *mut c_char)
            .cast_const()
    
    })
}

/// The static, initialised exactly once.
pub static _cos_table_41: std::sync::OnceLock<_cos_table_41_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _cos_table_41_get() -> &'static *const c_char {
    &_cos_table_41.get_or_init(|| unsafe { __static_init__cos_table_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _cos_table_41_get_mut() -> &'static mut *const c_char {
    let cell = _cos_table_41.get_or_init(|| unsafe { __static_init__cos_table_41() });
    &mut (*(cell as *const _cos_table_41_SyncCell<*const c_char> as *mut _cos_table_41_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _sin_table_42_SyncCell<T>(T);
impl<T> std::ops::Deref for _sin_table_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _sin_table_42_SyncCell<T> {}
unsafe impl<T> Send for _sin_table_42_SyncCell<T> {}

unsafe fn __static_init__sin_table_42() -> _sin_table_42_SyncCell<*const c_char> {
    _sin_table_42_SyncCell(unsafe { 
        ((&(*SinTable_40_get_mut())[(0) as usize] as *const u8)
            as *const u8 as *mut c_char)
            .cast_const()
    
    })
}

/// The static, initialised exactly once.
pub static _sin_table_42: std::sync::OnceLock<_sin_table_42_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _sin_table_42_get() -> &'static *const c_char {
    &_sin_table_42.get_or_init(|| unsafe { __static_init__sin_table_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _sin_table_42_get_mut() -> &'static mut *const c_char {
    let cell = _sin_table_42.get_or_init(|| unsafe { __static_init__sin_table_42() });
    &mut (*(cell as *const _sin_table_42_SyncCell<*const c_char> as *mut _sin_table_42_SyncCell<*const c_char>)).0
}
pub unsafe fn Normal_Move_Point_43(mut x: *mut i16, mut y: *mut i16, mut dir: u8, mut distance: u16) {
    distance = distance;
    {
        let mut __tmp_2 = (unsafe {
            calcx_37(
                ((*(*_cos_table_47_get_mut())
                    .offset((dir) as isize)) as i16),
                (distance as i16),
            )
        });
        (*x) = (((*x) as i32) + __tmp_2) as i16
    };
    {
        let mut __tmp_3 = (unsafe {
            calcy_38(
                ((((*(*_sin_table_46_get_mut())
                    .offset((dir) as isize)) as i32)
                    / (2)) as i16),
                (distance as i16),
            )
        });
        (*y) = (((*y) as i32) + __tmp_3) as i16
    };
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CosTable_44_SyncCell<T>(T);
impl<T> std::ops::Deref for CosTable_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CosTable_44_SyncCell<T> {}
unsafe impl<T> Send for CosTable_44_SyncCell<T> {}

unsafe fn __static_init_CosTable_44() -> CosTable_44_SyncCell<[u8; 256]> {
    CosTable_44_SyncCell(unsafe { 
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
pub static CosTable_44: std::sync::OnceLock<CosTable_44_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CosTable_44_get() -> &'static [u8; 256] {
    &CosTable_44.get_or_init(|| unsafe { __static_init_CosTable_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CosTable_44_get_mut() -> &'static mut [u8; 256] {
    let cell = CosTable_44.get_or_init(|| unsafe { __static_init_CosTable_44() });
    &mut (*(cell as *const CosTable_44_SyncCell<[u8; 256]> as *mut CosTable_44_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SinTable_45_SyncCell<T>(T);
impl<T> std::ops::Deref for SinTable_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SinTable_45_SyncCell<T> {}
unsafe impl<T> Send for SinTable_45_SyncCell<T> {}

unsafe fn __static_init_SinTable_45() -> SinTable_45_SyncCell<[u8; 256]> {
    SinTable_45_SyncCell(unsafe { 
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
pub static SinTable_45: std::sync::OnceLock<SinTable_45_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SinTable_45_get() -> &'static [u8; 256] {
    &SinTable_45.get_or_init(|| unsafe { __static_init_SinTable_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SinTable_45_get_mut() -> &'static mut [u8; 256] {
    let cell = SinTable_45.get_or_init(|| unsafe { __static_init_SinTable_45() });
    &mut (*(cell as *const SinTable_45_SyncCell<[u8; 256]> as *mut SinTable_45_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _sin_table_46_SyncCell<T>(T);
impl<T> std::ops::Deref for _sin_table_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _sin_table_46_SyncCell<T> {}
unsafe impl<T> Send for _sin_table_46_SyncCell<T> {}

unsafe fn __static_init__sin_table_46() -> _sin_table_46_SyncCell<*const c_char> {
    _sin_table_46_SyncCell(unsafe { 
        ((&(*SinTable_45_get_mut())[(0) as usize] as *const u8)
            as *const u8 as *mut c_char)
            .cast_const()
    
    })
}

/// The static, initialised exactly once.
pub static _sin_table_46: std::sync::OnceLock<_sin_table_46_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _sin_table_46_get() -> &'static *const c_char {
    &_sin_table_46.get_or_init(|| unsafe { __static_init__sin_table_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _sin_table_46_get_mut() -> &'static mut *const c_char {
    let cell = _sin_table_46.get_or_init(|| unsafe { __static_init__sin_table_46() });
    &mut (*(cell as *const _sin_table_46_SyncCell<*const c_char> as *mut _sin_table_46_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _cos_table_47_SyncCell<T>(T);
impl<T> std::ops::Deref for _cos_table_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _cos_table_47_SyncCell<T> {}
unsafe impl<T> Send for _cos_table_47_SyncCell<T> {}

unsafe fn __static_init__cos_table_47() -> _cos_table_47_SyncCell<*const c_char> {
    _cos_table_47_SyncCell(unsafe { 
        ((&(*CosTable_44_get_mut())[(0) as usize] as *const u8)
            as *const u8 as *mut c_char)
            .cast_const()
    
    })
}

/// The static, initialised exactly once.
pub static _cos_table_47: std::sync::OnceLock<_cos_table_47_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _cos_table_47_get() -> &'static *const c_char {
    &_cos_table_47.get_or_init(|| unsafe { __static_init__cos_table_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _cos_table_47_get_mut() -> &'static mut *const c_char {
    let cell = _cos_table_47.get_or_init(|| unsafe { __static_init__cos_table_47() });
    &mut (*(cell as *const _cos_table_47_SyncCell<*const c_char> as *mut _cos_table_47_SyncCell<*const c_char>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *Pixel2Lepton_20_get();
}


/// The packed widths, asserted: a coordinate is four bytes (a pair
/// of 16-bit leptons) and a cell is two (a pair of 7-bit offsets),
/// which is what the shipped DOS and Windows targets spell.
const _: () = {
    assert!(std::mem::size_of::<COORD_COMPOSITE>() == 4);
    assert!(std::mem::size_of::<CELL_COMPOSITE>() == 2);
    assert!(std::mem::size_of::<LEPTON_COMPOSITE>() == 2);
    assert!(std::mem::size_of::<anon_1>() == 4);
    assert!(std::mem::size_of::<anon_2>() == 2);
};
