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
pub struct IPXHEADER {
    pub CheckSum: u16,
    pub Length: u16,
    pub TransportControl: u8,
    pub PacketType: u8,
    pub DestNetworkNumber: [u8; 4],
    pub DestNetworkNode: [u8; 6],
    pub DestNetworkSocket: u16,
    pub SourceNetworkNumber: [u8; 4],
    pub SourceNetworkNode: [u8; 6],
    pub SourceNetworkSocket: u16,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*mut IPXHEADER , construct_1, value)]
pub struct IPXAddressClass {
    NetworkNumber: [u8; 4],
    NodeAddress: [u8; 6],
}
impl IPXAddressClass {
    pub unsafe fn construct_2(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        (&raw mut (*this).NetworkNumber).write(<[u8; 4]>::default());
        (&raw mut (*this).NodeAddress).write(<[u8; 6]>::default());
        {
            let mut __tmp_0 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_1 = { (net as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, 4_usize)
            }
            __tmp_0
        };
        {
            let mut __tmp_2 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_3 = { (node as *const ::libc::c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, 6_usize)
            }
            __tmp_2
        };
    }
    pub unsafe fn construct_1(this: *mut Self, mut header: *mut IPXHEADER) {
        (&raw mut (*this).NetworkNumber).write(<[u8; 4]>::default());
        (&raw mut (*this).NodeAddress).write(<[u8; 6]>::default());
        {
            let mut __tmp_4 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_5 =
                { ((*header).SourceNetworkNumber.as_mut_ptr() as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, 4_usize)
            }
            __tmp_4
        };
        {
            let mut __tmp_6 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_7 =
                { ((*header).SourceNetworkNode.as_mut_ptr() as *const ::libc::c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_7, __tmp_6, 6_usize)
            }
            __tmp_6
        };
    }
    pub unsafe fn operator_eq(this: *mut Self, addr: *mut IPXAddressClass) -> i32 {
        if ((((((*this).NetworkNumber[(0) as usize] as i32) == (0))
            && (((*this).NetworkNumber[(1) as usize] as i32) == (0)))
            && (((*this).NetworkNumber[(2) as usize] as i32) == (0)))
            && (((*this).NetworkNumber[(3) as usize] as i32) == (0)))
            || ((((((*addr).NetworkNumber[(0) as usize] as i32) == (0))
                && (((*addr).NetworkNumber[(1) as usize] as i32) == (0)))
                && (((*addr).NetworkNumber[(2) as usize] as i32) == (0)))
                && (((*addr).NetworkNumber[(3) as usize] as i32) == (0)))
        {
            if (({
                let sa = core::slice::from_raw_parts(
                    ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let sb = core::slice::from_raw_parts(
                    ((*addr).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            }) == (0))
            {
                return ((true) as i32);
            } else {
                return ((false) as i32);
            }
        } else {
            if (({
                let sa = core::slice::from_raw_parts(
                    ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let sb = core::slice::from_raw_parts(
                    ((*addr).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            }) == (0))
                && (({
                    let sa = core::slice::from_raw_parts(
                        ((*this).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                        4_usize,
                    );
                    let sb = core::slice::from_raw_parts(
                        ((*addr).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                        4_usize,
                    );
                    let mut diff = 0_i32;
                    for (x, y) in sa.iter().zip(sb.iter()) {
                        if x != y {
                            diff = (*x as i32) - (*y as i32);
                            break;
                        }
                    }
                    diff
                }) == (0))
            {
                return ((true) as i32);
            } else {
                return ((false) as i32);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_ne(this: *mut Self, addr: *mut IPXAddressClass) -> i32 {
        if ((((((*this).NetworkNumber[(0) as usize] as i32) == (0))
            && (((*this).NetworkNumber[(1) as usize] as i32) == (0)))
            && (((*this).NetworkNumber[(2) as usize] as i32) == (0)))
            && (((*this).NetworkNumber[(3) as usize] as i32) == (0)))
            || ((((((*addr).NetworkNumber[(0) as usize] as i32) == (0))
                && (((*addr).NetworkNumber[(1) as usize] as i32) == (0)))
                && (((*addr).NetworkNumber[(2) as usize] as i32) == (0)))
                && (((*addr).NetworkNumber[(3) as usize] as i32) == (0)))
        {
            if (({
                let sa = core::slice::from_raw_parts(
                    ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let sb = core::slice::from_raw_parts(
                    ((*addr).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            }) == (0))
            {
                return ((false) as i32);
            } else {
                return ((true) as i32);
            }
        } else {
            if (({
                let sa = core::slice::from_raw_parts(
                    ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let sb = core::slice::from_raw_parts(
                    ((*addr).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            }) == (0))
                && (({
                    let sa = core::slice::from_raw_parts(
                        ((*this).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                        4_usize,
                    );
                    let sb = core::slice::from_raw_parts(
                        ((*addr).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                        4_usize,
                    );
                    let mut diff = 0_i32;
                    for (x, y) in sa.iter().zip(sb.iter()) {
                        if x != y {
                            diff = (*x as i32) - (*y as i32);
                            break;
                        }
                    }
                    diff
                }) == (0))
            {
                return ((false) as i32);
            } else {
                return ((true) as i32);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_gt(this: *mut Self, addr: *mut IPXAddressClass) -> i32 {
        return ((({
            let sa =
                core::slice::from_raw_parts((this as *const ::libc::c_void) as *const u8, 10_usize);
            let sb = core::slice::from_raw_parts(
                ((addr) as *const ::libc::c_void) as *const u8,
                10_usize,
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) > (0)) as i32);
    }
    pub unsafe fn operator_lt(this: *mut Self, addr: *mut IPXAddressClass) -> i32 {
        return ((({
            let sa =
                core::slice::from_raw_parts((this as *const ::libc::c_void) as *const u8, 10_usize);
            let sb = core::slice::from_raw_parts(
                ((addr) as *const ::libc::c_void) as *const u8,
                10_usize,
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) < (0)) as i32);
    }
    pub unsafe fn operator_ge(this: *mut Self, addr: *mut IPXAddressClass) -> i32 {
        return ((({
            let sa =
                core::slice::from_raw_parts((this as *const ::libc::c_void) as *const u8, 10_usize);
            let sb = core::slice::from_raw_parts(
                ((addr) as *const ::libc::c_void) as *const u8,
                10_usize,
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) >= (0)) as i32);
    }
    pub unsafe fn operator_le(this: *mut Self, addr: *mut IPXAddressClass) -> i32 {
        return ((({
            let sa =
                core::slice::from_raw_parts((this as *const ::libc::c_void) as *const u8, 10_usize);
            let sb = core::slice::from_raw_parts(
                ((addr) as *const ::libc::c_void) as *const u8,
                10_usize,
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) <= (0)) as i32);
    }
}
impl DefaultConstructibleUnsafe for IPXAddressClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).NetworkNumber).write(<[u8; 4]>::default());
        (&raw mut (*this).NodeAddress).write(<[u8; 6]>::default());
        (*this).NetworkNumber[(0) as usize] = 255_u8;
        (*this).NetworkNumber[(1) as usize] = 255_u8;
        (*this).NetworkNumber[(2) as usize] = 255_u8;
        (*this).NetworkNumber[(3) as usize] = 255_u8;
        (*this).NodeAddress[(0) as usize] = 255_u8;
        (*this).NodeAddress[(1) as usize] = 255_u8;
        (*this).NodeAddress[(2) as usize] = 255_u8;
        (*this).NodeAddress[(3) as usize] = 255_u8;
        (*this).NodeAddress[(4) as usize] = 255_u8;
        (*this).NodeAddress[(5) as usize] = 255_u8;
    }
}
impl LessThanComparableUnsafe for IPXAddressClass {
    unsafe fn less(this: *const Self, addr: *const Self) -> bool {
        ((IPXAddressClass::operator_lt(this.cast_mut(), addr.cast_mut())) != 0)
    }
}
impl Default for IPXAddressClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: IPXAddressClass = <IPXAddressClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl IPXAddressClass {}
impl IPXAddressClass {}
impl IPXAddressClass {
    pub unsafe fn Set_Address_4(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_8 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_9 = { (net as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_9, __tmp_8, 4_usize)
            }
            __tmp_8
        };
        {
            let mut __tmp_10 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_11 = { (node as *const ::libc::c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_11, __tmp_10, 6_usize)
            }
            __tmp_10
        };
    }
}
impl IPXAddressClass {
    pub unsafe fn Set_Address_5(this: *mut Self, mut header: *mut IPXHEADER) {
        if !(header).is_null() {
            {
                let mut __tmp_12 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
                let mut __tmp_13 =
                    { ((*header).SourceNetworkNumber.as_mut_ptr() as *const ::libc::c_void) };
                if 4_usize != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_13, __tmp_12, 4_usize)
                }
                __tmp_12
            };
            {
                let mut __tmp_14 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
                let mut __tmp_15 =
                    { ((*header).SourceNetworkNode.as_mut_ptr() as *const ::libc::c_void) };
                if 6_usize != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_15, __tmp_14, 6_usize)
                }
                __tmp_14
            };
        } else {
            {
                let mut __tmp_16 = { ((*this).NetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = __tmp_16 as *mut u8;
                for offset in 0..4_usize {
                    *byte_0.offset(offset as isize) = 1 as u8;
                }
                __tmp_16
            };
            {
                let mut __tmp_17 = { ((*this).NodeAddress.as_mut_ptr() as *mut ::libc::c_void) };
                let byte_0 = __tmp_17 as *mut u8;
                for offset in 0..6_usize {
                    *byte_0.offset(offset as isize) = 1 as u8;
                }
                __tmp_17
            };
        }
    }
}
impl IPXAddressClass {
    pub unsafe fn Get_Address_6(this: *mut Self, mut net: *mut u8, mut node: *mut u8) {
        {
            let mut __tmp_18 = { (net as *mut ::libc::c_void) };
            let mut __tmp_19 = { ((*this).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_19, __tmp_18, 4_usize)
            }
            __tmp_18
        };
        {
            let mut __tmp_20 = { (node as *mut ::libc::c_void) };
            let mut __tmp_21 = { ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_21, __tmp_20, 6_usize)
            }
            __tmp_20
        };
    }
}
impl IPXAddressClass {
    pub unsafe fn Get_Address_7(this: *mut Self, mut header: *mut IPXHEADER) {
        {
            let mut __tmp_22 =
                { ((*header).DestNetworkNumber.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_23 = { ((*this).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) };
            if 4_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_23, __tmp_22, 4_usize)
            }
            __tmp_22
        };
        {
            let mut __tmp_24 = { ((*header).DestNetworkNode.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_25 = { ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) };
            if 6_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_25, __tmp_24, 6_usize)
            }
            __tmp_24
        };
    }
}
impl IPXAddressClass {
    pub unsafe fn Is_Broadcast(this: *mut Self) -> bool {
        if (((((((((((*this).NetworkNumber[(0) as usize] as i32) == (255))
            && (((*this).NetworkNumber[(1) as usize] as i32) == (255)))
            && (((*this).NetworkNumber[(2) as usize] as i32) == (255)))
            && (((*this).NetworkNumber[(3) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(0) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(1) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(2) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(3) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(4) as usize] as i32) == (255)))
            && (((*this).NodeAddress[(5) as usize] as i32) == (255))
        {
            return (true);
        } else {
            return (false);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl IPXAddressClass {
    pub unsafe fn operator_eq(this: *mut Self, addr: *mut IPXAddressClass) -> i32 {
        if ((((((*this).NetworkNumber[(0) as usize] as i32) == (0))
            && (((*this).NetworkNumber[(1) as usize] as i32) == (0)))
            && (((*this).NetworkNumber[(2) as usize] as i32) == (0)))
            && (((*this).NetworkNumber[(3) as usize] as i32) == (0)))
            || ((((((*addr).NetworkNumber[(0) as usize] as i32) == (0))
                && (((*addr).NetworkNumber[(1) as usize] as i32) == (0)))
                && (((*addr).NetworkNumber[(2) as usize] as i32) == (0)))
                && (((*addr).NetworkNumber[(3) as usize] as i32) == (0)))
        {
            if (({
                let sa = core::slice::from_raw_parts(
                    ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let sb = core::slice::from_raw_parts(
                    ((*addr).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            }) == (0))
            {
                return ((true) as i32);
            } else {
                return ((false) as i32);
            }
        } else {
            if (({
                let sa = core::slice::from_raw_parts(
                    ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let sb = core::slice::from_raw_parts(
                    ((*addr).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            }) == (0))
                && (({
                    let sa = core::slice::from_raw_parts(
                        ((*this).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                        4_usize,
                    );
                    let sb = core::slice::from_raw_parts(
                        ((*addr).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                        4_usize,
                    );
                    let mut diff = 0_i32;
                    for (x, y) in sa.iter().zip(sb.iter()) {
                        if x != y {
                            diff = (*x as i32) - (*y as i32);
                            break;
                        }
                    }
                    diff
                }) == (0))
            {
                return ((true) as i32);
            } else {
                return ((false) as i32);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl IPXAddressClass {
    pub unsafe fn operator_ne(this: *mut Self, addr: *mut IPXAddressClass) -> i32 {
        if ((((((*this).NetworkNumber[(0) as usize] as i32) == (0))
            && (((*this).NetworkNumber[(1) as usize] as i32) == (0)))
            && (((*this).NetworkNumber[(2) as usize] as i32) == (0)))
            && (((*this).NetworkNumber[(3) as usize] as i32) == (0)))
            || ((((((*addr).NetworkNumber[(0) as usize] as i32) == (0))
                && (((*addr).NetworkNumber[(1) as usize] as i32) == (0)))
                && (((*addr).NetworkNumber[(2) as usize] as i32) == (0)))
                && (((*addr).NetworkNumber[(3) as usize] as i32) == (0)))
        {
            if (({
                let sa = core::slice::from_raw_parts(
                    ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let sb = core::slice::from_raw_parts(
                    ((*addr).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            }) == (0))
            {
                return ((false) as i32);
            } else {
                return ((true) as i32);
            }
        } else {
            if (({
                let sa = core::slice::from_raw_parts(
                    ((*this).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let sb = core::slice::from_raw_parts(
                    ((*addr).NodeAddress.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                    6_usize,
                );
                let mut diff = 0_i32;
                for (x, y) in sa.iter().zip(sb.iter()) {
                    if x != y {
                        diff = (*x as i32) - (*y as i32);
                        break;
                    }
                }
                diff
            }) == (0))
                && (({
                    let sa = core::slice::from_raw_parts(
                        ((*this).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                        4_usize,
                    );
                    let sb = core::slice::from_raw_parts(
                        ((*addr).NetworkNumber.as_mut_ptr() as *const ::libc::c_void) as *const u8,
                        4_usize,
                    );
                    let mut diff = 0_i32;
                    for (x, y) in sa.iter().zip(sb.iter()) {
                        if x != y {
                            diff = (*x as i32) - (*y as i32);
                            break;
                        }
                    }
                    diff
                }) == (0))
            {
                return ((false) as i32);
            } else {
                return ((true) as i32);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl IPXAddressClass {
    pub unsafe fn operator_gt(this: *mut Self, addr: *mut IPXAddressClass) -> i32 {
        return ((({
            let sa =
                core::slice::from_raw_parts((this as *const ::libc::c_void) as *const u8, 10_usize);
            let sb = core::slice::from_raw_parts(
                ((addr) as *const ::libc::c_void) as *const u8,
                10_usize,
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) > (0)) as i32);
    }
}
impl IPXAddressClass {
    pub unsafe fn operator_lt(this: *mut Self, addr: *mut IPXAddressClass) -> i32 {
        return ((({
            let sa =
                core::slice::from_raw_parts((this as *const ::libc::c_void) as *const u8, 10_usize);
            let sb = core::slice::from_raw_parts(
                ((addr) as *const ::libc::c_void) as *const u8,
                10_usize,
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) < (0)) as i32);
    }
}
impl IPXAddressClass {
    pub unsafe fn operator_ge(this: *mut Self, addr: *mut IPXAddressClass) -> i32 {
        return ((({
            let sa =
                core::slice::from_raw_parts((this as *const ::libc::c_void) as *const u8, 10_usize);
            let sb = core::slice::from_raw_parts(
                ((addr) as *const ::libc::c_void) as *const u8,
                10_usize,
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) >= (0)) as i32);
    }
}
impl IPXAddressClass {
    pub unsafe fn operator_le(this: *mut Self, addr: *mut IPXAddressClass) -> i32 {
        return ((({
            let sa =
                core::slice::from_raw_parts((this as *const ::libc::c_void) as *const u8, 10_usize);
            let sb = core::slice::from_raw_parts(
                ((addr) as *const ::libc::c_void) as *const u8,
                10_usize,
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) <= (0)) as i32);
    }
}
impl PartiallyOrderedWithUnsafe for IPXAddressClass {
    unsafe fn less(lhs: *const Self, rhs: *const Self) -> bool {
        <Self as LessThanComparableUnsafe>::less(lhs, rhs)
    }
    unsafe fn greater(lhs: *const Self, rhs: *const Self) -> bool {
        ((IPXAddressClass::operator_gt(lhs.cast_mut(), rhs.cast_mut())) != 0)
    }
    unsafe fn less_equal(lhs: *const Self, rhs: *const Self) -> bool {
        ((IPXAddressClass::operator_le(lhs.cast_mut(), rhs.cast_mut())) != 0)
    }
    unsafe fn greater_equal(lhs: *const Self, rhs: *const Self) -> bool {
        ((IPXAddressClass::operator_ge(lhs.cast_mut(), rhs.cast_mut())) != 0)
    }
}
impl WeaklyEqualityComparableWithUnsafe for IPXAddressClass {
    unsafe fn not_equal(this: *const Self, addr: *const Self) -> bool {
        ((IPXAddressClass::operator_ne(this.cast_mut(), addr.cast_mut())) != 0)
    }
    unsafe fn equal(this: *const Self, addr: *const Self) -> bool {
        ((IPXAddressClass::operator_eq(this.cast_mut(), addr.cast_mut())) != 0)
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
