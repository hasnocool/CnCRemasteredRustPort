extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut _pad_0: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"=".as_ptr() });
pub static mut _encoder_1: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe {
        c"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".as_ptr()
    });
pub static mut _decoder_2: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
    [
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 62_u8,
        254_u8, 254_u8, 254_u8, 63_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8,
        60_u8, 61_u8, 254_u8, 254_u8, 254_u8, 255_u8, 254_u8, 254_u8, 254_u8, 0_u8, 1_u8, 2_u8,
        3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8, 14_u8, 15_u8, 16_u8,
        17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8,
        35_u8, 36_u8, 37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8,
        48_u8, 49_u8, 50_u8, 51_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8, 254_u8,
        254_u8, 254_u8, 254_u8, 254_u8,
    ]
});
pub static mut PacketChars_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 4 });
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
pub struct anon_4 {
    pub C3: u8,
    pub C2: u8,
    pub C1: u8,
    pub pad: u8,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union PacketType {
    pub Char: anon_4,
    pub Raw: u32,
}
impl Default for PacketType {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
pub unsafe fn Base64_Encode_5(
    mut source: *const ::libc::c_void,
    mut slen: i32,
    mut dest: *mut ::libc::c_void,
    mut dlen: i32,
) -> i32 {
    if ((((source).is_null()) || ((slen) == (0))) || ((dest).is_null())) || ((dlen) == (0)) {
        return (0);
    }
    let mut total: i32 = 0;
    let mut sptr: *const u8 = (source as *const u8);
    let mut dptr: *mut u8 = (dest as *mut u8);
    'loop_: while ((slen) > (0))
        && ((dlen) >= (*std::cell::LazyCell::force_mut(&mut *&raw mut PacketChars_3)))
    {
        let mut packet: PacketType = <PacketType>::default();
        let mut pad: i32 = 0;
        packet.Raw = 0_u32;
        packet.Char.C1 = (*sptr.postfix_inc());
        slen.postfix_dec();
        if (slen != 0) {
            packet.Char.C2 = (*sptr.postfix_inc());
            slen.postfix_dec();
        } else {
            pad.postfix_inc();
        }
        if (slen != 0) {
            packet.Char.C3 = (*sptr.postfix_inc());
            slen.postfix_dec();
        } else {
            pad.postfix_inc();
        }
        (*dptr.postfix_inc()) = ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _encoder_1))
            .offset((((packet.Raw) >> (18)) & (63_u32)) as isize))
            as u8);
        (*dptr.postfix_inc()) = ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _encoder_1))
            .offset((((packet.Raw) >> (12)) & (63_u32)) as isize))
            as u8);
        if ((pad) < (2)) {
            (*dptr.postfix_inc()) = ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _encoder_1))
                .offset((((packet.Raw) >> (6)) & (63_u32)) as isize))
                as u8);
        } else {
            (*dptr.postfix_inc()) = ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _pad_0))
                .offset((0) as isize)) as u8);
        }
        if ((pad) < (1)) {
            (*dptr.postfix_inc()) = ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _encoder_1))
                .offset(((packet.Raw) & (63_u32)) as isize))
                as u8);
        } else {
            (*dptr.postfix_inc()) = ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut _pad_0))
                .offset((0) as isize)) as u8);
        }
        dlen -= (*std::cell::LazyCell::force_mut(&mut *&raw mut PacketChars_3));
        total += (*std::cell::LazyCell::force_mut(&mut *&raw mut PacketChars_3));
    }
    if ((dlen) > (0)) {
        (*dptr) = (('\0' as libc::c_char) as u8);
    }
    return (total);
}
pub unsafe fn Base64_Decode_6(
    mut source: *const ::libc::c_void,
    mut slen: i32,
    mut dest: *mut ::libc::c_void,
    mut dlen: i32,
) -> i32 {
    if ((((source).is_null()) || ((slen) == (0))) || ((dest).is_null())) || ((dlen) == (0)) {
        return (0);
    }
    let mut total: i32 = 0;
    let mut sptr: *const u8 = (source as *const u8);
    let mut dptr: *mut u8 = (dest as *mut u8);
    'loop_: while ((slen) > (0)) && ((dlen) > (0)) {
        let mut packet: PacketType = <PacketType>::default();
        packet.Raw = 0_u32;
        let mut pcount: i32 = 0;
        'loop_: while ((pcount) < (*std::cell::LazyCell::force_mut(&mut *&raw mut PacketChars_3)))
            && ((slen) > (0))
        {
            let mut c: u8 = (*sptr.postfix_inc());
            slen.postfix_dec();
            let mut code: u8 =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _decoder_2))[(c) as usize];
            if ((code as i32) == (254)) {
                continue 'loop_;
            }
            if ((code as i32) == (255)) {
                slen = 0;
                break;
            }
            'switch: {
                match { pcount } {
                    __v if __v == 0 => {
                        packet.Raw |= (((code as u32) & (63_u32)) << (18));
                        break 'switch;
                    }
                    __v if __v == 1 => {
                        packet.Raw |= (((code as u32) & (63_u32)) << (12));
                        break 'switch;
                    }
                    __v if __v == 2 => {
                        packet.Raw |= (((code as u32) & (63_u32)) << (6));
                        break 'switch;
                    }
                    __v if __v == 3 => {
                        packet.Raw |= ((code as u32) & (63_u32));
                        break 'switch;
                    }
                    _ => {}
                }
            };
            pcount.postfix_inc();
        }
        (*dptr.postfix_inc()) = packet.Char.C1;
        dlen.postfix_dec();
        total.postfix_inc();
        if ((dlen) > (0)) && ((pcount) > (2)) {
            (*dptr.postfix_inc()) = packet.Char.C2;
            dlen.postfix_dec();
            total.postfix_inc();
        }
        if ((dlen) > (0)) && ((pcount) > (3)) {
            (*dptr.postfix_inc()) = packet.Char.C3;
            dlen.postfix_dec();
            total.postfix_inc();
        }
    }
    return (total);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const _pad_0);
    std::cell::LazyCell::force(&*&raw const _encoder_1);
    std::cell::LazyCell::force(&*&raw const _decoder_2);
    std::cell::LazyCell::force(&*&raw const PacketChars_3);
}
