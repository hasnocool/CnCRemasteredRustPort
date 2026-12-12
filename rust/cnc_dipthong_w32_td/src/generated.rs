use std::ffi::{c_char, c_void};
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Common_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Common_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Common_0_SyncCell<T> {}
unsafe impl<T> Send for Common_0_SyncCell<T> {}

unsafe fn __static_init_Common_0() -> Common_0_SyncCell<[c_char; 16]> {
    Common_0_SyncCell(unsafe {
        [
            (' ' as c_char),
            ('e' as c_char),
            ('t' as c_char),
            ('a' as c_char),
            ('i' as c_char),
            ('n' as c_char),
            ('o' as c_char),
            ('s' as c_char),
            ('r' as c_char),
            ('l' as c_char),
            ('h' as c_char),
            ('c' as c_char),
            ('d' as c_char),
            ('u' as c_char),
            ('p' as c_char),
            ('m' as c_char),
        ]

    })
}

/// The static, initialised exactly once.
pub static Common_0: std::sync::OnceLock<Common_0_SyncCell<[c_char; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Common_0_get() -> &'static [c_char; 16] {
    &Common_0.get_or_init(|| unsafe { __static_init_Common_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Common_0_get_mut() -> &'static mut [c_char; 16] {
    let cell = Common_0.get_or_init(|| unsafe { __static_init_Common_0() });
    &mut (*(cell as *const Common_0_SyncCell<[c_char; 16]> as *mut Common_0_SyncCell<[c_char; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Dipthong_1_SyncCell<T>(T);
impl<T> std::ops::Deref for Dipthong_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Dipthong_1_SyncCell<T> {}
unsafe impl<T> Send for Dipthong_1_SyncCell<T> {}

unsafe fn __static_init_Dipthong_1() -> Dipthong_1_SyncCell<[[c_char; 8]; 16]> {
    Dipthong_1_SyncCell(unsafe {
        [
            [
                ('t' as c_char),
                ('a' as c_char),
                ('s' as c_char),
                ('i' as c_char),
                ('o' as c_char),
                (' ' as c_char),
                ('w' as c_char),
                ('b' as c_char),
            ],
            [
                (' ' as c_char),
                ('r' as c_char),
                ('n' as c_char),
                ('s' as c_char),
                ('d' as c_char),
                ('a' as c_char),
                ('l' as c_char),
                ('m' as c_char),
            ],
            [
                ('h' as c_char),
                (' ' as c_char),
                ('i' as c_char),
                ('e' as c_char),
                ('o' as c_char),
                ('r' as c_char),
                ('a' as c_char),
                ('s' as c_char),
            ],
            [
                ('n' as c_char),
                ('r' as c_char),
                ('t' as c_char),
                ('l' as c_char),
                ('c' as c_char),
                (' ' as c_char),
                ('s' as c_char),
                ('y' as c_char),
            ],
            [
                ('n' as c_char),
                ('s' as c_char),
                ('t' as c_char),
                ('c' as c_char),
                ('l' as c_char),
                ('o' as c_char),
                ('e' as c_char),
                ('r' as c_char),
            ],
            [
                (' ' as c_char),
                ('d' as c_char),
                ('t' as c_char),
                ('g' as c_char),
                ('e' as c_char),
                ('s' as c_char),
                ('i' as c_char),
                ('o' as c_char),
            ],
            [
                ('n' as c_char),
                ('r' as c_char),
                (' ' as c_char),
                ('u' as c_char),
                ('f' as c_char),
                ('m' as c_char),
                ('s' as c_char),
                ('w' as c_char),
            ],
            [
                (' ' as c_char),
                ('t' as c_char),
                ('e' as c_char),
                ('p' as c_char),
                ('.' as c_char),
                ('i' as c_char),
                ('c' as c_char),
                ('a' as c_char),
            ],
            [
                ('e' as c_char),
                (' ' as c_char),
                ('o' as c_char),
                ('i' as c_char),
                ('a' as c_char),
                ('d' as c_char),
                ('u' as c_char),
                ('r' as c_char),
            ],
            [
                (' ' as c_char),
                ('l' as c_char),
                ('a' as c_char),
                ('e' as c_char),
                ('i' as c_char),
                ('y' as c_char),
                ('o' as c_char),
                ('d' as c_char),
            ],
            [
                ('e' as c_char),
                ('i' as c_char),
                ('a' as c_char),
                (' ' as c_char),
                ('o' as c_char),
                ('t' as c_char),
                ('r' as c_char),
                ('u' as c_char),
            ],
            [
                ('e' as c_char),
                ('t' as c_char),
                ('o' as c_char),
                ('a' as c_char),
                ('k' as c_char),
                ('h' as c_char),
                ('l' as c_char),
                ('r' as c_char),
            ],
            [
                (' ' as c_char),
                ('e' as c_char),
                ('i' as c_char),
                ('u' as c_char),
                (',' as c_char),
                ('.' as c_char),
                ('o' as c_char),
                ('a' as c_char),
            ],
            [
                ('n' as c_char),
                ('s' as c_char),
                ('r' as c_char),
                ('c' as c_char),
                ('t' as c_char),
                ('l' as c_char),
                ('a' as c_char),
                ('i' as c_char),
            ],
            [
                ('l' as c_char),
                ('e' as c_char),
                ('o' as c_char),
                ('i' as c_char),
                ('r' as c_char),
                ('a' as c_char),
                ('t' as c_char),
                ('p' as c_char),
            ],
            [
                ('e' as c_char),
                ('a' as c_char),
                ('o' as c_char),
                ('i' as c_char),
                ('p' as c_char),
                (' ' as c_char),
                ('b' as c_char),
                ('m' as c_char),
            ],
        ]

    })
}

/// The static, initialised exactly once.
pub static Dipthong_1: std::sync::OnceLock<Dipthong_1_SyncCell<[[c_char; 8]; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Dipthong_1_get() -> &'static [[c_char; 8]; 16] {
    &Dipthong_1.get_or_init(|| unsafe { __static_init_Dipthong_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Dipthong_1_get_mut() -> &'static mut [[c_char; 8]; 16] {
    let cell = Dipthong_1.get_or_init(|| unsafe { __static_init_Dipthong_1() });
    &mut (*(cell as *const Dipthong_1_SyncCell<[[c_char; 8]; 16]> as *mut Dipthong_1_SyncCell<[[c_char; 8]; 16]>)).0
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn Fixup_Text(mut source: *const c_char, mut dest: *mut c_char) {
    if (!(source).is_null()) && (!(dest).is_null()) {
        let mut src: *const c_char = std::ptr::null();
        let mut temp: c_char = (0 as c_char);
        src = source;
        'loop_: while ((*src) != 0) {
            if (((*src) as i32) == ((27) | (4096))) {
                src.postfix_inc();
                temp = (*src.postfix_inc());
                temp = ((temp as i32) + 127) as c_char;
                (*dest.postfix_inc()) = temp;
            } else {
                (*dest.postfix_inc()) = (*src.postfix_inc());
            }
        }
        (*dest) = ('\0' as c_char);
    }
}
pub unsafe fn Dip_Text(mut source: *const c_char, mut dest: *mut c_char) -> i32 {
    let mut first: u8 = 0_u8;
    let mut next: u8 = 0_u8;
    let mut common: i32 = 0_i32;
    let mut dipthong: i32 = 0_i32;
    let mut length: u32 = 0_u32;
    first = ((*source.postfix_inc()) as u8);
    next = ((*source) as u8);
    'loop_: while (first != 0) {
        if ((first as i32) > (127)) {
            (*dest.postfix_inc()) = (((27) | (4096)) as c_char);
            first = ((first as i32) - 127) as u8;
            length.postfix_inc();
        } else {
            common = 0;
            'loop__2: while ((common) < (16)) {
                'for_body: {
                    if (((*Common_0_get_mut())
                        [(common) as usize] as i32)
                        == (first as i32))
                    {
                        dipthong = 0;
                        'loop__3: while ((dipthong) < (8)) {
                            'for_body_2: {
                                if (((*Dipthong_1_get_mut())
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
        (*dest.postfix_inc()) = (first as c_char);
        length.postfix_inc();
        first = ((*source.postfix_inc()) as u8);
        next = ((*source) as u8);
    }
    (*dest) = ('\0' as c_char);
    return ((length) as i32);
}
pub unsafe fn UnDip_Text(mut source: *const c_char, mut dest: *mut c_char) -> i32 {
    let mut c: i32 = 0_i32;
    let mut common: i32 = 0_i32;
    let mut len: i32 = 0_i32;
    let mut src: *const c_char = std::ptr::null();
    len = 0;
    src = source;
    c = ((*src.postfix_inc()) as i32);
    'loop_: while (c != 0) {
        if (((c) & (128)) != 0) {
            c &= 127;
            common = (((c) & (120)) >> (3));
            (*dest.postfix_inc()) =
                (*Common_0_get_mut())[(common) as usize];
            len.postfix_inc();
            c = ((*Dipthong_1_get_mut())[(common) as usize]
                [((c) & (7)) as usize] as i32);
        }
        (*dest.postfix_inc()) = ((c as u8) as c_char);
        len.postfix_inc();
        c = ((*src.postfix_inc()) as i32);
    }
    (*dest.postfix_inc()) = ('\0' as c_char);
    return (len);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InternetTxt_5_SyncCell<T>(T);
impl<T> std::ops::Deref for InternetTxt_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InternetTxt_5_SyncCell<T> {}
unsafe impl<T> Send for InternetTxt_5_SyncCell<T> {}

unsafe fn __static_init_InternetTxt_5() -> InternetTxt_5_SyncCell<[[c_char; 40]; 22]> {
    InternetTxt_5_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static InternetTxt_5: std::sync::OnceLock<InternetTxt_5_SyncCell<[[c_char; 40]; 22]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InternetTxt_5_get() -> &'static [[c_char; 40]; 22] {
    &InternetTxt_5.get_or_init(|| unsafe { __static_init_InternetTxt_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InternetTxt_5_get_mut() -> &'static mut [[c_char; 40]; 22] {
    let cell = InternetTxt_5.get_or_init(|| unsafe { __static_init_InternetTxt_5() });
    &mut (*(cell as *const InternetTxt_5_SyncCell<[[c_char; 40]; 22]> as *mut InternetTxt_5_SyncCell<[[c_char; 40]; 22]>)).0
}
pub unsafe fn Extract_String(
    mut data: *const c_void,
    mut string: i32,
) -> *mut c_char {
    let mut ptr: *const u16 = std::ptr::null();
    if (!(!(data).is_null())) || ((string) < (0)) {
        return std::ptr::null_mut();
    }
    if ((string) >= (4567)) {
        return ((*InternetTxt_5_get_mut())
            [((string) - (4567)) as usize])
            .as_mut_ptr();
    }
    ptr = (data as *const u16);
    return ((data as *mut c_char)
        .offset(((*ptr.offset((string) as isize)) as i32) as isize));
}
pub unsafe fn __cpp2rust_init_globals() {
    *Common_0_get();
    *Dipthong_1_get();
    *InternetTxt_5_get();
}
