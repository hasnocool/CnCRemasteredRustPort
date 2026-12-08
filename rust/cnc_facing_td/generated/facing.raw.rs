extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub unsafe fn operator_add_0(mut f1: DirType, mut f2: DirType) -> DirType {
    return ((((f1 as i32) + (f2 as i32)) & (255)) as DirType);
}
pub unsafe fn operator_add_1(mut f1: DirType, mut f2: i32) -> DirType {
    return ((((f1 as i32) + (f2)) & (255)) as DirType);
}
pub unsafe fn operator_sub_2(mut f1: DirType, mut f2: DirType) -> DirType {
    return ((((f1 as i32) - (f2 as i32)) & (255)) as DirType);
}
pub unsafe fn operator_sub_3(mut f1: DirType, mut f2: i32) -> DirType {
    return ((((f1 as i32) - (f2)) & (255)) as DirType);
}
pub unsafe fn Facing_To_32_5(mut facing: DirType) -> i32 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Facing32_4))[(facing) as usize]
        as i32);
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(DirType, construct_1, value)]
#[cpp_into(DirType, to_DirType)]
pub struct FacingClass {
    CurrentFacing: DirType,
    DesiredFacing: DirType,
}
impl FacingClass {
    pub unsafe fn construct_1(this: *mut Self, mut dir: DirType) {
        (&raw mut (*this).CurrentFacing).write(0_u8);
        (&raw mut (*this).DesiredFacing).write(0_u8);
        (*this).CurrentFacing = {
            (*this).DesiredFacing = dir;
            (*this).DesiredFacing
        };
    }
    pub unsafe fn to_DirType(this: *const Self) -> DirType {
        return (*this).CurrentFacing;
    }
    pub unsafe fn Current(this: *const Self) -> DirType {
        return (*this).CurrentFacing;
    }
    pub unsafe fn Desired(this: *const Self) -> DirType {
        return (*this).DesiredFacing;
    }
    pub unsafe fn Set(this: *mut Self, mut facing: DirType) {
        (unsafe { FacingClass::Set_Current(this, facing) });
        (unsafe { FacingClass::Set_Desired(this, facing) });
    }
    pub unsafe fn Get(this: *const Self) -> DirType {
        return (*this).CurrentFacing;
    }
    pub unsafe fn Is_Rotating(this: *const Self) -> i32 {
        return ((((*this).DesiredFacing as i32) != ((*this).CurrentFacing as i32)) as i32);
    }
    pub unsafe fn Difference_11(this: *const Self) -> i32 {
        return (((((*((&(*this).DesiredFacing as *const DirType) as *mut u8)) as i32)
            - ((*((&(*this).CurrentFacing as *const DirType) as *mut u8)) as i32))
            as i8) as i32);
    }
    pub unsafe fn Difference_12(this: *const Self, mut facing: DirType) -> i32 {
        return (((((*((&mut facing as *mut DirType) as *mut i8)) as i32)
            - ((*((&(*this).CurrentFacing as *const DirType) as *mut i8)) as i32))
            as i8) as i32);
    }
}
impl DefaultConstructibleUnsafe for FacingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).CurrentFacing).write(0_u8);
        (&raw mut (*this).DesiredFacing).write(0_u8);
        (*this).CurrentFacing = DirType_DIR_N;
        (*this).DesiredFacing = DirType_DIR_N;
    }
}
impl Default for FacingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FacingClass = <FacingClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl FacingClass {
    pub unsafe fn Set_Desired(this: *mut Self, mut facing: DirType) -> i32 {
        if (((*this).DesiredFacing as i32) != (facing as i32)) {
            (*this).DesiredFacing = facing;
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl FacingClass {
    pub unsafe fn Set_Current(this: *mut Self, mut facing: DirType) -> i32 {
        if (((*this).CurrentFacing as i32) != (facing as i32)) {
            (*this).CurrentFacing = facing;
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl FacingClass {
    pub unsafe fn Rotation_Adjust(this: *mut Self, mut rate: i32) -> i32 {
        if ((unsafe { FacingClass::Is_Rotating((this).cast_const()) }) != 0) {
            rate = (if ((rate) < (127)) { (rate) } else { (127) });
            let mut oldfacing: DirType = (*this).CurrentFacing;
            let mut diff: i32 = (unsafe { FacingClass::Difference_11((this).cast_const()) });
            if ((if ((diff) < (0)) { -(diff) } else { (diff) }) < (rate)) {
                (*this).CurrentFacing = (*this).DesiredFacing;
            } else {
                if ((diff) < (0)) {
                    (*this).CurrentFacing = (unsafe {
                        let _f1: DirType = (*this).CurrentFacing;
                        operator_sub_2(_f1, ((rate) as DirType))
                    });
                } else {
                    (*this).CurrentFacing = (unsafe {
                        let _f1: DirType = (*this).CurrentFacing;
                        operator_add_0(_f1, ((rate) as DirType))
                    });
                }
            }
            return (((unsafe { Facing_To_32_5((*this).CurrentFacing) })
                != (unsafe { Facing_To_32_5(oldfacing) })) as i32);
        }
        return ((false) as i32);
    }
}
pub static mut Facing32_4: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8,
        2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
        3_u8, 3_u8, 3_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8,
        5_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8,
        8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 10_u8,
        10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8,
        12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8,
        13_u8, 13_u8, 13_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 15_u8,
        15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8,
        16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8,
        17_u8, 17_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 19_u8, 19_u8,
        19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8,
        20_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 22_u8, 22_u8, 22_u8, 22_u8, 22_u8,
        22_u8, 22_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 24_u8, 24_u8, 24_u8, 24_u8,
        24_u8, 24_u8, 24_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 26_u8, 26_u8, 26_u8,
        26_u8, 26_u8, 26_u8, 26_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 28_u8, 28_u8,
        28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8,
        29_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 31_u8, 31_u8, 31_u8,
        31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
    ]
});
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Facing32_4);
}
