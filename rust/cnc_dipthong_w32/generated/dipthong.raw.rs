extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut Common_0: std::cell::LazyCell<[libc::c_char; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (' ' as libc::c_char),
            ('e' as libc::c_char),
            ('t' as libc::c_char),
            ('a' as libc::c_char),
            ('i' as libc::c_char),
            ('n' as libc::c_char),
            ('o' as libc::c_char),
            ('s' as libc::c_char),
            ('r' as libc::c_char),
            ('l' as libc::c_char),
            ('h' as libc::c_char),
            ('c' as libc::c_char),
            ('d' as libc::c_char),
            ('u' as libc::c_char),
            ('p' as libc::c_char),
            ('m' as libc::c_char),
        ]
    });
pub static mut Dipthong_1: std::cell::LazyCell<[[libc::c_char; 8]; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [
                ('t' as libc::c_char),
                ('a' as libc::c_char),
                ('s' as libc::c_char),
                ('i' as libc::c_char),
                ('o' as libc::c_char),
                (' ' as libc::c_char),
                ('w' as libc::c_char),
                ('b' as libc::c_char),
            ],
            [
                (' ' as libc::c_char),
                ('r' as libc::c_char),
                ('n' as libc::c_char),
                ('s' as libc::c_char),
                ('d' as libc::c_char),
                ('a' as libc::c_char),
                ('l' as libc::c_char),
                ('m' as libc::c_char),
            ],
            [
                ('h' as libc::c_char),
                (' ' as libc::c_char),
                ('i' as libc::c_char),
                ('e' as libc::c_char),
                ('o' as libc::c_char),
                ('r' as libc::c_char),
                ('a' as libc::c_char),
                ('s' as libc::c_char),
            ],
            [
                ('n' as libc::c_char),
                ('r' as libc::c_char),
                ('t' as libc::c_char),
                ('l' as libc::c_char),
                ('c' as libc::c_char),
                (' ' as libc::c_char),
                ('s' as libc::c_char),
                ('y' as libc::c_char),
            ],
            [
                ('n' as libc::c_char),
                ('s' as libc::c_char),
                ('t' as libc::c_char),
                ('c' as libc::c_char),
                ('l' as libc::c_char),
                ('o' as libc::c_char),
                ('e' as libc::c_char),
                ('r' as libc::c_char),
            ],
            [
                (' ' as libc::c_char),
                ('d' as libc::c_char),
                ('t' as libc::c_char),
                ('g' as libc::c_char),
                ('e' as libc::c_char),
                ('s' as libc::c_char),
                ('i' as libc::c_char),
                ('o' as libc::c_char),
            ],
            [
                ('n' as libc::c_char),
                ('r' as libc::c_char),
                (' ' as libc::c_char),
                ('u' as libc::c_char),
                ('f' as libc::c_char),
                ('m' as libc::c_char),
                ('s' as libc::c_char),
                ('w' as libc::c_char),
            ],
            [
                (' ' as libc::c_char),
                ('t' as libc::c_char),
                ('e' as libc::c_char),
                ('p' as libc::c_char),
                ('.' as libc::c_char),
                ('i' as libc::c_char),
                ('c' as libc::c_char),
                ('a' as libc::c_char),
            ],
            [
                ('e' as libc::c_char),
                (' ' as libc::c_char),
                ('o' as libc::c_char),
                ('i' as libc::c_char),
                ('a' as libc::c_char),
                ('d' as libc::c_char),
                ('u' as libc::c_char),
                ('r' as libc::c_char),
            ],
            [
                (' ' as libc::c_char),
                ('l' as libc::c_char),
                ('a' as libc::c_char),
                ('e' as libc::c_char),
                ('i' as libc::c_char),
                ('y' as libc::c_char),
                ('o' as libc::c_char),
                ('d' as libc::c_char),
            ],
            [
                ('e' as libc::c_char),
                ('i' as libc::c_char),
                ('a' as libc::c_char),
                (' ' as libc::c_char),
                ('o' as libc::c_char),
                ('t' as libc::c_char),
                ('r' as libc::c_char),
                ('u' as libc::c_char),
            ],
            [
                ('e' as libc::c_char),
                ('t' as libc::c_char),
                ('o' as libc::c_char),
                ('a' as libc::c_char),
                ('k' as libc::c_char),
                ('h' as libc::c_char),
                ('l' as libc::c_char),
                ('r' as libc::c_char),
            ],
            [
                (' ' as libc::c_char),
                ('e' as libc::c_char),
                ('i' as libc::c_char),
                ('u' as libc::c_char),
                (',' as libc::c_char),
                ('.' as libc::c_char),
                ('o' as libc::c_char),
                ('a' as libc::c_char),
            ],
            [
                ('n' as libc::c_char),
                ('s' as libc::c_char),
                ('r' as libc::c_char),
                ('c' as libc::c_char),
                ('t' as libc::c_char),
                ('l' as libc::c_char),
                ('a' as libc::c_char),
                ('i' as libc::c_char),
            ],
            [
                ('l' as libc::c_char),
                ('e' as libc::c_char),
                ('o' as libc::c_char),
                ('i' as libc::c_char),
                ('r' as libc::c_char),
                ('a' as libc::c_char),
                ('t' as libc::c_char),
                ('p' as libc::c_char),
            ],
            [
                ('e' as libc::c_char),
                ('a' as libc::c_char),
                ('o' as libc::c_char),
                ('i' as libc::c_char),
                ('p' as libc::c_char),
                (' ' as libc::c_char),
                ('b' as libc::c_char),
                ('m' as libc::c_char),
            ],
        ]
    });
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn Fixup_Text_2(mut source: *const libc::c_char, mut dest: *mut libc::c_char) {
    if (!(source).is_null()) && (!(dest).is_null()) {
        let mut src: *const libc::c_char = std::ptr::null();
        let mut temp: libc::c_char = (0 as libc::c_char);
        src = source;
        'loop_: while ((*src) != 0) {
            if (((*src) as i32) == ((27) | (4096))) {
                src.postfix_inc();
                temp = (*src.postfix_inc());
                temp = ((temp as i32) + 127) as libc::c_char;
                (*dest.postfix_inc()) = temp;
            } else {
                (*dest.postfix_inc()) = (*src.postfix_inc());
            }
        }
        (*dest) = ('\0' as libc::c_char);
    }
}
pub unsafe fn Dip_Text_3(mut source: *const libc::c_char, mut dest: *mut libc::c_char) -> i32 {
    let mut first: u8 = 0_u8;
    let mut next: u8 = 0_u8;
    let mut common: i32 = 0_i32;
    let mut dipthong: i32 = 0_i32;
    let mut length: u32 = 0_u32;
    first = ((*source.postfix_inc()) as u8);
    next = ((*source) as u8);
    'loop_: while (first != 0) {
        if ((first as i32) > (127)) {
            (*dest.postfix_inc()) = (((27) | (4096)) as libc::c_char);
            first = ((first as i32) - 127) as u8;
            length.postfix_inc();
        } else {
            common = 0;
            'loop_: while ((common) < (16)) {
                'for_body: {
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Common_0))
                        [(common) as usize] as i32)
                        == (first as i32))
                    {
                        dipthong = 0;
                        'loop_: while ((dipthong) < (8)) {
                            'for_body: {
                                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Dipthong_1))
                                    [(common) as usize][(dipthong) as usize]
                                    as i32)
                                    == (next as i32))
                                {
                                    first = (((common) << (3)) as u8);
                                    first = ((first as i32) | ((dipthong as u8) as i32)) as u8;
                                    first = ((first as i32) | (128_u8 as i32)) as u8;
                                    source.postfix_inc();
                                }
                            }
                            dipthong.postfix_inc();
                        }
                    }
                }
                common.postfix_inc();
            }
        }
        (*dest.postfix_inc()) = (first as libc::c_char);
        length.postfix_inc();
        first = ((*source.postfix_inc()) as u8);
        next = ((*source) as u8);
    }
    (*dest) = ('\0' as libc::c_char);
    return ((length) as i32);
}
pub unsafe fn UnDip_Text_4(mut source: *const libc::c_char, mut dest: *mut libc::c_char) -> i32 {
    let mut c: i32 = 0_i32;
    let mut common: i32 = 0_i32;
    let mut len: i32 = 0_i32;
    let mut src: *const libc::c_char = std::ptr::null();
    len = 0;
    src = source;
    c = ((*src.postfix_inc()) as i32);
    'loop_: while (c != 0) {
        if (((c) & (128)) != 0) {
            c &= 127;
            common = (((c) & (120)) >> (3));
            (*dest.postfix_inc()) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Common_0))[(common) as usize];
            len.postfix_inc();
            c = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Dipthong_1))[(common) as usize]
                [((c) & (7)) as usize] as i32);
        }
        (*dest.postfix_inc()) = ((c as u8) as libc::c_char);
        len.postfix_inc();
        c = ((*src.postfix_inc()) as i32);
    }
    (*dest.postfix_inc()) = ('\0' as libc::c_char);
    return (len);
}
pub static mut InternetTxt_5: std::cell::LazyCell<[[libc::c_char; 40]; 22]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            std::mem::transmute(
                *b"Internet H2H\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            std::mem::transmute(*b"Host Internet Game\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            std::mem::transmute(*b"Join Internet Game\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            std::mem::transmute(
                *b"Guest\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            std::mem::transmute(
                *b"Login\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            std::mem::transmute(*b"Login to Planet Westwood\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            std::mem::transmute(*b"Planet Westwood Handle\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            std::mem::transmute(*b"Planet Westwood Password\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            std::mem::transmute(
                *b"Host Game\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            std::mem::transmute(
                *b"Join Game\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            std::mem::transmute(*b"Choose Type of Internet Game\0\0\0\0\0\0\0\0\0\0\0\0"),
            std::mem::transmute(*b"Join Internet Game\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            std::mem::transmute(
                *b"Address of Host\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            std::mem::transmute(
                *b"Connecting...\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            std::mem::transmute(
                *b"Connection Error!\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            std::mem::transmute(*b"Unable to connect to host!\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            std::mem::transmute(*b"Connecting to host...\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            std::mem::transmute(*b"Unable to resolve host address!\0\0\0\0\0\0\0\0\0"),
            std::mem::transmute(*b"Unable to accept client connection\0\0\0\0\0\0"),
            std::mem::transmute(*b"Unable to connect!\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            std::mem::transmute(
                *b"Connection lost!\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            std::mem::transmute(*b"Resolving address of host...\0\0\0\0\0\0\0\0\0\0\0\0"),
        ]
    });
pub unsafe fn Extract_String_6(
    mut data: *const ::libc::c_void,
    mut string: i32,
) -> *mut libc::c_char {
    let mut ptr: *const u16 = std::ptr::null();
    if (!(!(data).is_null())) || ((string) < (0)) {
        return std::ptr::null_mut();
    }
    if ((string) >= (4567)) {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut InternetTxt_5))
            [((string) - (4567)) as usize])
            .as_mut_ptr();
    }
    ptr = (data as *const u16);
    return ((data as *mut libc::c_char)
        .offset(((*ptr.offset((string) as isize)) as i32) as isize));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Common_0);
    std::cell::LazyCell::force(&*&raw const Dipthong_1);
    std::cell::LazyCell::force(&*&raw const InternetTxt_5);
}
