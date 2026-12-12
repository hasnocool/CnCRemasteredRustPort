use std::ffi::{c_char, c_void};
#[repr(C)]

pub struct Straw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,
        /// Dispatch tag: which implementation actually backs this segment.
    pub Kind: StrawKind,

    /// A source straw's buffer state; null for every other segment.
    pub Source: *mut c_void,
}
impl Straw {
pub unsafe fn Get_From_4(this: *mut Self, pipe: *mut Straw) {
        (unsafe { (*this).Get_From_3((pipe)) });
    }
unsafe fn Get_From_3(&mut self, straw: *mut Straw) {
        if ((self.ChainTo) != (straw)) {
            if (!((straw).is_null())) && (!(((*straw).ChainFrom).is_null())) {
                (unsafe { (*(*straw).ChainFrom).Get_From_3(std::ptr::null_mut()) });
                (*straw).ChainFrom = std::ptr::null_mut();
            }
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = std::ptr::null_mut();
            }
            self.ChainTo = straw;
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = (self as *mut Straw);
            }
        }
    }
unsafe fn Get(&mut self, mut source: *mut c_void, mut slen: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { straw_dispatch_Get((self.ChainTo), source, slen) });
        }
        return (0);
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]

pub struct Buffer {
    BufferPtr: *mut c_void,
    Size: i32,
    IsAllocated: bool,
}
impl Buffer {
pub unsafe fn to_pmutlibcc_void(this: *const Self) -> *mut c_void {
        return ((*this).BufferPtr);
    }
pub unsafe fn to_pmutlibcc_char(this: *const Self) -> *mut c_char {
        return ((*this).BufferPtr as *mut c_char);
    }
pub unsafe fn Get_Buffer(this: *const Self) -> *mut c_void {
        return ((*this).BufferPtr);
    }
pub unsafe fn Get_Size(this: *const Self) -> i32 {
        return ((*this).Size);
    }
pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).BufferPtr).is_null()));
    }
pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut c_char, mut size: i32) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
pub unsafe fn construct_3(this: *mut Self, mut buffer: *mut c_void, mut size: i32) {
        (&raw mut (*this).BufferPtr).write(buffer);
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
pub unsafe fn construct_4(this: *mut Self, mut buffer: *const c_void, mut size: i32) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
pub unsafe fn construct_1(this: *mut Self, mut size: i32) {
        (&raw mut (*this).BufferPtr).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
        if ((size) > (0)) {
            (*this).BufferPtr = (({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
            (*this).IsAllocated = true;
        }
    }
pub unsafe fn Reset(this: *mut Self) {
        if (*this).IsAllocated {
            {
                let mut __p = (*this).BufferPtr;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        ((*this).Size as usize),
                    )))
                }
            };
        }
        (*this).BufferPtr = std::ptr::null_mut();
        (*this).Size = 0;
        (*this).IsAllocated = false;
    }
}
#[repr(C)]

pub struct CacheStraw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,

    /// Dispatch tag (base prefix): which implementation actually backs this segment.
    pub Kind: StrawKind,

    BufferPtr: Buffer,
    Index: i32,
    Length: i32,
}
impl CacheStraw {
pub unsafe fn construct_1(this: *mut Self, buffer: *const Buffer) {
        std::ptr::copy(buffer, &raw mut (*this).BufferPtr, 1);;
        (&raw mut (*this).Index).write(0);
        (&raw mut (*this).Length).write(0);
    }
pub unsafe fn construct_2(this: *mut Self, mut length: i32) {
        Buffer::construct_1(&raw mut (*this).BufferPtr, length);
        (&raw mut (*this).Index).write(0);
        (&raw mut (*this).Length).write(0);
    }
pub unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
pub unsafe fn Get(&mut self, mut source: *mut c_void, mut slen: i32) -> i32 {
        let chain: *mut Straw = unsafe { std::ptr::from_mut(self).cast::<Straw>() };

        let mut total: i32 = 0;
        if ((unsafe { CacheStraw::Is_Valid((self as *mut CacheStraw)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            'loop_: while ((slen) > (0)) {
                if ((self.Length) > (0)) {
                    let tocopy: i32 = if ((self.Length) < (slen)) {
                        self.Length
                    } else {
                        slen
                    };
                    {
                        let mut __tmp_2 = {
                            (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                                as *mut c_char)
                                .offset((self.Index) as isize)
                                as *const c_void)
                        };
                        let mut __tmp_3 = { (tocopy as usize) };
                        if __tmp_3 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_2, source, __tmp_3)
                        }
                        source
                    };
                    slen -= tocopy;
                    self.Index += tocopy;
                    total += tocopy;
                    self.Length -= tocopy;
                    source = ((source as *mut c_char).offset((tocopy) as isize)
                        as *mut c_void);
                }
                if ((slen) == (0)) {
                    break;
                }
                self.Length = (unsafe {
                    let _buffer: *mut c_void =
                        (unsafe { Buffer::to_pmutlibcc_void(&raw const self.BufferPtr) });
                    let _slen: i32 = (unsafe { Buffer::Get_Size(&raw const self.BufferPtr) });
                    Straw::Get(&mut *chain, _buffer, _slen)
                });
                self.Index = 0;
                if ((self.Length) == (0)) {
                    break;
                }
            }
        }
        return (total);
    }

    /// Dispatch tag, installed by the wrapper's `new()`.
    pub unsafe fn set_kind_shim(this: *mut Self) {
        (&raw mut (*this).Kind).write(StrawKind::CacheStraw);
    }}

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]

pub struct BufferStraw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,

    BufferPtr: Buffer,
    Index: i32,
}
impl BufferStraw {
pub unsafe fn construct_1(this: *mut Self, buffer: *const Buffer) {
        std::ptr::copy(buffer, &raw mut (*this).BufferPtr, 1);;
        (&raw mut (*this).Index).write(0);
    }
pub unsafe fn construct_2(this: *mut Self, mut buffer: *const c_void, mut length: i32) {
        Buffer::construct_3(
            &raw mut (*this).BufferPtr,
            (buffer as *mut c_void),
            length,
        );
        (&raw mut (*this).Index).write(0);
    }
unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
unsafe fn Get(&mut self, mut source: *mut c_void, mut slen: i32) -> i32 {
        let mut total: i32 = 0;
        if ((unsafe { BufferStraw::Is_Valid((self as *mut BufferStraw)) })
            && (!((source).is_null())))
            && ((slen) > (0))
        {
            let mut len: i32 = slen;
            if ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) != (0)) {
                let theoretical_max: i32 =
                    ((unsafe { Buffer::Get_Size(&raw const self.BufferPtr) }) - (self.Index));
                len = if ((slen) < (theoretical_max)) {
                    slen
                } else {
                    theoretical_max
                };
            }
            if ((len) > (0)) {
                {
                    let mut __tmp_2 = {
                        (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                            as *mut c_char)
                            .offset((self.Index) as isize)
                            as *const c_void)
                    };
                    let mut __tmp_3 = { (len as usize) };
                    if __tmp_3 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_2, source, __tmp_3)
                    }
                    source
                };
            }
            self.Index += len;
            total += len;
        }
        return (total);
    }
}

/// Which implementation a Straw segment actually runs. Generated from
/// the derived types present in this closure; variant 0 is the base,
/// which is what a zero-initialised segment gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)]
pub enum StrawKind {
    Straw = 0,
    CacheStraw = 1,
    Source = 2,
}
impl Default for StrawKind {
    fn default() -> Self {
        StrawKind::Straw
    }
}

/// Virtual dispatch for `Straw::Get` through the chain.
/// Generated -- do not edit by hand.
#[allow(unused_variables)]
pub unsafe fn straw_dispatch_Get(p: *mut Straw, source: *mut c_void, length: i32) -> i32 {
    unsafe {
        match (*p).Kind {
            StrawKind::Straw => Straw::Get(&mut *(p as *mut Straw), source, length),
            StrawKind::CacheStraw => CacheStraw::Get_shim(&mut *(p as *mut CacheStraw), source, length),
            StrawKind::Source => crate::source_get(p, source, length),
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {}

impl CacheStraw {
    /// The dispatcher's entry into the derived `Get`.
    pub unsafe fn Get_shim(this: &mut Self, source: *mut c_void, slen: i32) -> i32 {
        Self::Get(this, source, slen)
    }

    /// `Straw::Get_From` through the base prefix (`Straw::Get_From_3`).
    pub unsafe fn get_from_shim(this: *mut Self, next: *mut Self) {
        let other: *mut Straw = if next.is_null() {
            std::ptr::null_mut()
        } else {
            next.cast::<Straw>()
        };
        Straw::Get_From_3(&mut *(this as *mut Straw), other)
    }

    /// The same, for a segment that is only borrowed through its base prefix.
    pub unsafe fn get_from_base_shim(this: *mut Self, next: *mut Straw) {
        Straw::Get_From_3(&mut *(this as *mut Straw), next)
    }

    /// `~CacheStraw`: the staging buffer the allocating constructor created.
    pub unsafe fn destroy_shim(this: &mut Self) {
        if !(this.BufferPtr.BufferPtr).is_null() && (this.BufferPtr.Size as usize) > 0 {
            drop(Vec::from_raw_parts(
                this.BufferPtr.BufferPtr as *mut std::ffi::c_char,
                this.BufferPtr.Size as usize,
                this.BufferPtr.Size as usize,
            ));
            this.BufferPtr.BufferPtr = std::ptr::null_mut();
        }
    }

    /// The staging capacity, in bytes.
    pub unsafe fn capacity(this: *const Self) -> i32 {
        Buffer::Get_Size(&(*this).BufferPtr)
    }

    /// The staged bytes still waiting to be served.
    pub unsafe fn staged(this: *const Self) -> i32 {
        (*this).Length
    }
}
