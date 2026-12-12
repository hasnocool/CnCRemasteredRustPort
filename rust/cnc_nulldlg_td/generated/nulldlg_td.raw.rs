extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
pub struct SpecialClass {
    pub IsMonoEnabled: u32,
}
pub unsafe fn Smart_Printf_3(mut format: *mut libc::c_char, __args: Box<[VaArg]>) {
    let mut arglist: *const VaArg = ::std::ptr::null();
    let mut buf: [libc::c_char; 501] = [(0 as libc::c_char); 501];
    arglist = __args.as_ptr();
    (unsafe { vsprintf_4(buf.as_mut_ptr(), (format).cast_const(), arglist) });
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Smart_Print_1)) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_2)).IsMonoEnabled != 0) {
            (unsafe { Mono_Printf_5(c"%s".as_ptr(), Box::new([(buf.as_mut_ptr()).into()])) });
        } else {
            (unsafe { libc::printf(c"%s".as_ptr() as *const libc::c_char, (buf.as_mut_ptr())) });
        }
    } else {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Heap_Dump_0)) {
            (unsafe { libc::printf(c"%s".as_ptr() as *const libc::c_char, (buf.as_mut_ptr())) });
        }
    }
}
pub unsafe fn Hex_Dump_Data_6(mut buffer: *mut libc::c_char, mut length: i32) {
    let mut i: i32 = 0_i32;
    let mut offset: i32 = 0;
    let mut buff: [libc::c_char; 10] = [(0 as libc::c_char); 10];
    let mut ptr: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    let mut c: libc::c_char = (0 as libc::c_char);
    'loop_: while ((length) >= (16)) {
        {
            let mut __tmp_0 = { (ptr.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_1 = { ((buffer.offset((offset) as isize)) as *const ::libc::c_void) };
            if 16_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, 16_usize)
            }
            __tmp_0
        };
        (unsafe {
            Smart_Printf_3(
                (c"%05lX  ".as_ptr()).cast_mut(),
                Box::new([(offset).into()]),
            )
        });
        i = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                c = ptr[(i) as usize];
                (unsafe { itoh_7((c as i32), buff.as_mut_ptr()) });
                if (!(((i) & (3)) != 0)) && (i != 0) {
                    (unsafe { Smart_Printf_3((c"\xb3 ".as_ptr()).cast_mut(), Box::new([])) });
                }
                (unsafe {
                    Smart_Printf_3(
                        (c"%s ".as_ptr()).cast_mut(),
                        Box::new([(buff.as_mut_ptr()).into()]),
                    )
                });
            }
            i.postfix_inc();
        }
        (unsafe { Smart_Printf_3((c"  ".as_ptr()).cast_mut(), Box::new([])) });
        i = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                c = ptr[(i) as usize];
                if ((c != 0) && (((c as i32) < (7)) || ((c as i32) > (11)))) && ((c as i32) != (13))
                {
                    (unsafe {
                        Smart_Printf_3((c"%c".as_ptr()).cast_mut(), Box::new([(c as i32).into()]))
                    });
                } else {
                    (unsafe { Smart_Printf_3((c".".as_ptr()).cast_mut(), Box::new([])) });
                }
            }
            i.postfix_inc();
        }
        (unsafe { Smart_Printf_3((c"\n".as_ptr()).cast_mut(), Box::new([])) });
        offset += 16;
        length -= 16;
    }
    if (length != 0) {
        {
            let mut __tmp_2 = { (ptr.as_mut_ptr() as *mut ::libc::c_void) };
            let mut __tmp_3 = { ((buffer.offset((offset) as isize)) as *const ::libc::c_void) };
            if 16_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, 16_usize)
            }
            __tmp_2
        };
        (unsafe {
            Smart_Printf_3(
                (c"%05lX  ".as_ptr()).cast_mut(),
                Box::new([(offset).into()]),
            )
        });
        i = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                if ((i) < (length)) {
                    c = ptr[(i) as usize];
                    (unsafe { itoh_7((c as i32), buff.as_mut_ptr()) });
                    if (!(((i) & (3)) != 0)) && (i != 0) {
                        (unsafe { Smart_Printf_3((c"\xb3 ".as_ptr()).cast_mut(), Box::new([])) });
                    }
                    (unsafe {
                        Smart_Printf_3(
                            (c"%s ".as_ptr()).cast_mut(),
                            Box::new([(buff.as_mut_ptr()).into()]),
                        )
                    });
                } else {
                    if (!(((i) & (3)) != 0)) && (i != 0) {
                        (unsafe { Smart_Printf_3((c"  ".as_ptr()).cast_mut(), Box::new([])) });
                    }
                    (unsafe { Smart_Printf_3((c"   ".as_ptr()).cast_mut(), Box::new([])) });
                }
            }
            i.postfix_inc();
        }
        (unsafe { Smart_Printf_3((c"  ".as_ptr()).cast_mut(), Box::new([])) });
        i = 0;
        'loop_: while ((i) < (length)) {
            'for_body: {
                c = ptr[(i) as usize];
                if ((c != 0) && (((c as i32) < (7)) || ((c as i32) > (11)))) && ((c as i32) != (13))
                {
                    (unsafe {
                        Smart_Printf_3((c"%c".as_ptr()).cast_mut(), Box::new([(c as i32).into()]))
                    });
                } else {
                    (unsafe { Smart_Printf_3((c".".as_ptr()).cast_mut(), Box::new([])) });
                }
            }
            i.postfix_inc();
        }
        (unsafe { Smart_Printf_3((c"\n".as_ptr()).cast_mut(), Box::new([])) });
    }
}
pub unsafe fn itoh_7(mut i: i32, mut s: *mut libc::c_char) {
    let mut nibble: i32 = 0_i32;
    let mut loop_: i32 = 0_i32;
    if ((i) == (0)) {
        (*s.postfix_inc()) = ('0' as libc::c_char);
        (*s.postfix_inc()) = ('0' as libc::c_char);
    } else {
        loop_ = 1;
        'loop_: while ((loop_) >= (0)) {
            'for_body: {
                nibble = (((i) >> ((loop_) << (2))) & (15));
                if ((nibble) < (10)) {
                    (*s.postfix_inc()) =
                        (((('0' as libc::c_char) as i32) + (nibble)) as libc::c_char);
                } else {
                    (*s.postfix_inc()) =
                        (((('A' as libc::c_char) as i32) + ((nibble) - (10))) as libc::c_char);
                }
            }
            loop_.postfix_dec();
        }
    }
    (*s) = (0 as libc::c_char);
}
pub unsafe fn __cpp2rust_init_globals() {}
