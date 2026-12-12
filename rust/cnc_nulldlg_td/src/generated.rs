use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SpecialClass {
    pub IsMonoEnabled: u32,
}
pub unsafe fn Smart_Printf_3(mut format: *mut c_char, __args: Box<[VaArg]>) {
    let mut arglist: *const VaArg = ::std::ptr::null();
    let mut buf: [c_char; 501] = [(0 as c_char); 501];
    arglist = __args.as_ptr();
    (unsafe { cnc_vsprintf(buf.as_mut_ptr(), (format).cast_const(), arglist) });
    if (*(&raw mut Debug_Smart_Print_1)) {
        if ((*(&raw mut Special_2)).IsMonoEnabled != 0) {
            (unsafe { Mono_Printf_5(c"%s".as_ptr(), Box::new([(buf.as_mut_ptr()).into()])) });
        } else {
            (unsafe { cnc_printf_s(c"%s".as_ptr() as *const c_char, (buf.as_mut_ptr())) });
        }
    } else {
        if (*(&raw mut Debug_Heap_Dump_0)) {
            (unsafe { cnc_printf_s(c"%s".as_ptr() as *const c_char, (buf.as_mut_ptr())) });
        }
    }
}
pub unsafe fn Hex_Dump_Data_6(mut buffer: *mut c_char, mut length: i32) {
    let mut i: i32 = 0_i32;
    let mut offset: i32 = 0;
    let mut buff: [c_char; 10] = [(0 as c_char); 10];
    let mut ptr: [c_char; 16] = [(0 as c_char); 16];
    let mut c: c_char = (0 as c_char);
    'loop_: while ((length) >= (16)) {
        {
            let mut __tmp_0 = { (ptr.as_mut_ptr() as *mut c_void) };
            let mut __tmp_1 = { ((buffer.offset((offset) as isize)) as *const c_void) };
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
        'loop__2: while ((i) < (16)) {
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
        'loop__3: while ((i) < (16)) {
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
            let mut __tmp_2 = { (ptr.as_mut_ptr() as *mut c_void) };
            let mut __tmp_3 = { ((buffer.offset((offset) as isize)) as *const c_void) };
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
pub unsafe fn itoh_7(mut i: i32, mut s: *mut c_char) {
    let mut nibble: i32 = 0_i32;
    let mut loop_: i32 = 0_i32;
    if ((i) == (0)) {
        (*s.postfix_inc()) = ('0' as c_char);
        (*s.postfix_inc()) = ('0' as c_char);
    } else {
        loop_ = 1;
        'loop_: while ((loop_) >= (0)) {
            'for_body: {
                nibble = (((i) >> ((loop_) << (2))) & (15));
                if ((nibble) < (10)) {
                    (*s.postfix_inc()) =
                        (((('0' as c_char) as i32) + (nibble)) as c_char);
                } else {
                    (*s.postfix_inc()) =
                        (((('A' as c_char) as i32) + ((nibble) - (10))) as c_char);
                }
            }
            loop_.postfix_dec();
        }
    }
    (*s) = (0 as c_char);
}
pub unsafe fn __cpp2rust_init_globals() {}

// The closure globals, bound to the plain symbol names the C++
// extraction object and harness TU reference; the Rust root owns
// the storage (`cnc_getcpu` precedent).
unsafe extern "C" {
    #[link_name = "Debug_Smart_Print"]
    static mut Debug_Smart_Print_1: bool;
    #[link_name = "Debug_Heap_Dump"]
    static mut Debug_Heap_Dump_0: bool;
    #[link_name = "Special"]
    static mut Special_2: SpecialClass;
}

extern "C" {
    fn printf(fmt: *const c_char, ...) -> i32;
}

/// `printf(%s, string)`, the only form the shipped bodies reach,
/// on the C heap's own stdio.
pub unsafe fn cnc_printf_s(fmt: *const c_char, string: *const c_char) {
    unsafe {
        printf(fmt, string);
    }
}

/// The variadic `Mono_Printf` (`MONOC.H:179`): formats through the
/// crate-local `cnc_vsprintf` shim and forwards the text to the mono
/// recorder, exactly as the C++ stub TU does with `vsnprintf`.
pub unsafe fn Mono_Printf_5(fmt: *const c_char, args: Box<[VaArg]>) -> i32 {
    let mut buf: [c_char; 512] = [0 as c_char; 512];
    unsafe { cnc_vsprintf(buf.as_mut_ptr(), fmt, args.as_ptr()) };
    unsafe { crate::cnc_nulldlg_td_mono_printf_text(buf.as_ptr()) }
}
