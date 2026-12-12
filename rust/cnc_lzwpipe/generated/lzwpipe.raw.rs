extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, MoveAssignableUnsafe)]
pub struct Pipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,
}
impl Pipe {
    pub unsafe fn Put_To_6(this: *mut Self, pipe: *mut Pipe) {
        (unsafe { (*this).Put_To_5((pipe)) });
    }
}
impl DefaultConstructibleUnsafe for Pipe {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).ChainFrom).write(std::ptr::null_mut());
    }
}
pub type LZWPipe_CompControl = u32;
pub const LZWPipe_CompControl_COMPRESS: LZWPipe_CompControl = 0;
pub const LZWPipe_CompControl_DECOMPRESS: LZWPipe_CompControl = 1;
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
struct anon_0 {
    pub CompCount: u16,
    pub UncompCount: u16,
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, MoveAssignableUnsafe)]
pub struct LZWPipe {
    Control: LZWPipe_CompControl,
    Counter: i32,
    Buffer: *mut libc::c_char,
    Buffer2: *mut libc::c_char,
    BlockSize: i32,
    SafetyMargin: i32,
    BlockHeader: anon_0,
}
impl LZWPipe {
    pub unsafe fn construct(this: *mut Self, mut control: LZWPipe_CompControl, mut blocksize: i32) {
        (&raw mut (*this).Control).write(control);
        (&raw mut (*this).Counter).write(0);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Buffer2).write(std::ptr::null_mut());
        (&raw mut (*this).BlockSize).write(blocksize);
        (&raw mut (*this).SafetyMargin).write(0_i32);
        (&raw mut (*this).BlockHeader).write(<anon_0>::default());
        (*this).SafetyMargin = (*this).BlockSize;
        (*this).Buffer = Box::leak(
            (0..((((*this).BlockSize) + ((*this).SafetyMargin)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        );
        (*this).Buffer2 = Box::leak(
            (0..((((*this).BlockSize) + ((*this).SafetyMargin)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        );
        (*this).BlockHeader.CompCount = 65535_u16;
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[cpp_into(*mut ::libc::c_void , to_pmutlibcc_void)]
#[cpp_into(*mut libc::c_char , to_pmutlibcc_char)]
pub struct Buffer {
    BufferPtr: *mut ::libc::c_void,
    Size: i32,
    IsAllocated: bool,
}
impl Buffer {
    pub unsafe fn to_pmutlibcc_void(this: *const Self) -> *mut ::libc::c_void {
        return ((*this).BufferPtr);
    }
    pub unsafe fn to_pmutlibcc_char(this: *const Self) -> *mut libc::c_char {
        return ((*this).BufferPtr as *mut libc::c_char);
    }
    pub unsafe fn Get_Buffer(this: *const Self) -> *mut ::libc::c_void {
        return ((*this).BufferPtr);
    }
    pub unsafe fn Get_Size(this: *const Self) -> i32 {
        return ((*this).Size);
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (!(((*this).BufferPtr).is_null()));
    }
}
pub type anon_3 = u32;
pub const anon_3_BITS: anon_3 = 12;
pub const anon_3_MAX_CODE: anon_3 = 4095;
pub const anon_3_FIRST_CODE: anon_3 = 257;
pub const anon_3_END_OF_STREAM: anon_3 = 256;
pub const anon_3_TABLE_SIZE: anon_3 = 5021;
pub type anon_4 = i32;
pub const anon_4_UNUSED: anon_4 = -1;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
struct LZWEngine_CodeClass {
    pub CodeValue: i16,
    pub ParentCode: i16,
    pub CharValue: libc::c_char,
}
impl LZWEngine_CodeClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut code: i16,
        mut parent: i16,
        mut c: libc::c_char,
    ) {
        (&raw mut (*this).CodeValue).write(code);
        (&raw mut (*this).ParentCode).write(parent);
        (&raw mut (*this).CharValue).write(c);
    }
    pub unsafe fn Make_Unused(this: *mut Self) {
        (*this).CodeValue = (anon_4_UNUSED as i16);
    }
    pub unsafe fn Is_Unused(this: *const Self) -> bool {
        return (((*this).CodeValue as i32) == (anon_4_UNUSED as i32));
    }
    pub unsafe fn Is_Matching(this: *const Self, mut code: i16, mut c: libc::c_char) -> bool {
        return ((((*this).ParentCode as i32) == (code as i32))
            && (((*this).CharValue as i32) == (c as i32)));
    }
}
impl DefaultConstructibleUnsafe for LZWEngine_CodeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).CodeValue).write(0_i16);
        (&raw mut (*this).ParentCode).write(0_i16);
        (&raw mut (*this).CharValue).write((0 as libc::c_char));
    }
}
impl Default for LZWEngine_CodeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LZWEngine_CodeClass = <LZWEngine_CodeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct LZWEngine {
    dict: [LZWEngine_CodeClass; 5021],
    decode_stack: [libc::c_char; 5021],
}
impl Default for LZWEngine {
    fn default() -> Self {
        unsafe {
            LZWEngine {
                dict: [<LZWEngine_CodeClass>::default(); 5021],
                decode_stack: [(0 as libc::c_char); 5021],
            }
        }
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl LZWPipe {}
impl DestructibleUnsafe for LZWPipe {
    unsafe fn destroy(this: *mut Self) {
        {
            let __p = (*this).Buffer;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
        (*this).Buffer = std::ptr::null_mut();
        {
            let __p = (*this).Buffer2;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<libc::c_char>(),
                )))
            }
        };
        (*this).Buffer2 = std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, MoveAssignableUnsafe)]
pub struct Straw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,
}
impl Straw {
    pub unsafe fn Get_From_4(this: *mut Self, pipe: *mut Straw) {
        (unsafe { (*this).Get_From_3((pipe)) });
    }
}
impl DefaultConstructibleUnsafe for Straw {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).ChainFrom).write(std::ptr::null_mut());
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    MoveAssignableUnsafe,
)]
#[cpp_from(Buffer, construct_1, ptr)]
pub struct BufferStraw {
    #[destroy]
    BufferPtr: Buffer,
    Index: i32,
}
impl BufferStraw {
    pub unsafe fn construct_1(this: *mut Self, buffer: *const Buffer) {
        ConstructFromUnsafe::construct_from(&raw mut (*this).BufferPtr, buffer);
        (&raw mut (*this).Index).write(0);
    }
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *const ::libc::c_void, mut length: i32) {
        Buffer::construct_2(
            &raw mut (*this).BufferPtr,
            (buffer as *mut ::libc::c_void),
            length,
        );
        (&raw mut (*this).Index).write(0);
    }
    unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    MoveAssignableUnsafe,
)]
#[cpp_from(Buffer, construct_1, ptr)]
pub struct BufferPipe {
    #[destroy]
    BufferPtr: Buffer,
    Index: i32,
}
impl BufferPipe {
    pub unsafe fn construct_1(this: *mut Self, buffer: *const Buffer) {
        ConstructFromUnsafe::construct_from(&raw mut (*this).BufferPtr, buffer);
        (&raw mut (*this).Index).write(0);
    }
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut ::libc::c_void, mut length: i32) {
        Buffer::construct_2(&raw mut (*this).BufferPtr, buffer, length);
        (&raw mut (*this).Index).write(0);
    }
    unsafe fn Is_Valid(this: *mut Self) -> bool {
        return (unsafe { Buffer::Is_Valid(&raw const (*this).BufferPtr) });
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl DefaultConstructibleUnsafe for LZWEngine {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).dict).write(std::array::from_fn::<_, 5021, _>(|_| {
            let mut __v: LZWEngine_CodeClass = <LZWEngine_CodeClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).decode_stack).write([(0 as libc::c_char); 5021]);
        (unsafe { LZWEngine::Reset(this) });
    }
}
impl LZWEngine {
    pub unsafe fn Reset(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (anon_3_TABLE_SIZE as i32)) {
                'for_body: {
                    (unsafe {
                        LZWEngine_CodeClass::Make_Unused(&raw mut (*this).dict[(i) as usize])
                    });
                }
                i.postfix_inc();
            }
        }
    }
}
impl LZWEngine {
    pub unsafe fn Compress(this: *mut Self, input: *const Buffer, output: *const Buffer) -> i32 {
        object_unsafe!(instraw, BufferStraw::construct_1(input));
        object_unsafe!(outpipe, BufferPipe::construct_1(output));
        let mut outcount: i32 = 0;
        let mut string_code: i16 = (anon_3_END_OF_STREAM as i16);
        let mut next_code: i16 = (anon_3_FIRST_CODE as i16);
        string_code = 0_i16;
        if ((unsafe {
            instraw.Get(
                ((&mut string_code as *mut i16) as *mut ::libc::c_void),
                (::std::mem::size_of::<libc::c_char>() as i32),
            )
        }) == (0))
        {
            string_code = (anon_3_END_OF_STREAM as i16);
        }
        'loop_: while true {
            let mut character: u8 = 0_u8;
            if ((unsafe {
                let _source: *mut ::libc::c_void =
                    ((&mut character as *mut u8) as *mut ::libc::c_void);
                let _slen: i32 = (::std::mem::size_of::<u8>() as i32);
                instraw.Get(_source, _slen)
            }) == (0))
            {
                break;
            }
            let mut index: i32 = (unsafe {
                LZWEngine::Find_Child_Node(this, string_code, (character as libc::c_char))
            });
            if ((index) != (-1_i32))
                && (((*this).dict[(index) as usize].CodeValue as i32) != (-1_i32))
            {
                string_code = (*this).dict[(index) as usize].CodeValue;
            } else {
                if ((index) != (-1_i32)) && ((next_code as i32) <= (anon_3_MAX_CODE as i32)) {
                    (*this).dict[(index) as usize] = {
                        let mut __v: LZWEngine_CodeClass = <LZWEngine_CodeClass>::zero_init();
                        LZWEngine_CodeClass::construct_1(
                            &raw mut __v,
                            next_code,
                            string_code,
                            (character as libc::c_char),
                        );
                        __v
                    };
                    next_code.postfix_inc();
                }
                outcount += (unsafe {
                    let _source: *const ::libc::c_void =
                        ((&mut string_code as *mut i16) as *const ::libc::c_void);
                    let _slen: i32 = (::std::mem::size_of::<i16>() as i32);
                    outpipe.Put(_source, _slen)
                });
                string_code = (character as i16);
            };
        }
        outcount += (unsafe {
            let _source: *const ::libc::c_void =
                ((&mut string_code as *mut i16) as *const ::libc::c_void);
            let _slen: i32 = (::std::mem::size_of::<i16>() as i32);
            outpipe.Put(_source, _slen)
        });
        if ((string_code as i32) != (anon_3_END_OF_STREAM as i32)) {
            string_code = (anon_3_END_OF_STREAM as i16);
            outcount += (unsafe {
                let _source: *const ::libc::c_void =
                    ((&mut string_code as *mut i16) as *const ::libc::c_void);
                let _slen: i32 = (::std::mem::size_of::<i16>() as i32);
                outpipe.Put(_source, _slen)
            });
        }
        return (outcount);
    }
}
impl LZWEngine {
    pub unsafe fn Uncompress(this: *mut Self, input: *const Buffer, output: *const Buffer) -> i32 {
        let mut outcount: i32 = 0;
        object_unsafe!(instraw, BufferStraw::construct_1(input));
        object_unsafe!(outpipe, BufferPipe::construct_1(output));
        let mut old_code: i16 = 0_i16;
        if ((unsafe {
            let _source: *mut ::libc::c_void = ((&mut old_code as *mut i16) as *mut ::libc::c_void);
            let _slen: i32 = (::std::mem::size_of::<i16>() as i32);
            instraw.Get(_source, _slen)
        }) == (0))
        {
            return (outcount);
        }
        let mut character: u8 = (old_code as u8);
        outcount += (unsafe {
            let _source: *const ::libc::c_void =
                ((&mut character as *mut u8) as *const ::libc::c_void);
            let _slen: i32 = (::std::mem::size_of::<u8>() as i32);
            outpipe.Put(_source, _slen)
        });
        let mut count: u32 = 0_u32;
        let mut new_code: i16 = 0_i16;
        let mut next_code: i16 = (anon_3_FIRST_CODE as i16);
        'loop_: while true {
            if ((unsafe {
                let _source: *mut ::libc::c_void =
                    ((&mut new_code as *mut i16) as *mut ::libc::c_void);
                let _slen: i32 = (::std::mem::size_of::<i16>() as i32);
                instraw.Get(_source, _slen)
            }) == (0))
            {
                break;
            }
            if ((new_code as i32) == (anon_3_END_OF_STREAM as i32)) {
                break;
            }
            if ((new_code as i32) >= (next_code as i32)) {
                (*this).decode_stack[(0) as usize] = (character as libc::c_char);
                count = 1_u32;
                count = (count).wrapping_add(
                    ((unsafe {
                        let _ptr: *mut libc::c_char =
                            (&mut (*this).decode_stack[(1) as usize] as *mut libc::c_char);
                        LZWEngine::Decode_String(this, _ptr, old_code)
                    }) as u32),
                );
            } else {
                count = ((unsafe {
                    let _ptr: *mut libc::c_char = (*this).decode_stack.as_mut_ptr();
                    LZWEngine::Decode_String(this, _ptr, new_code)
                }) as u32);
            }
            character = ((*this).decode_stack[((count).wrapping_sub(1_u32)) as usize] as u8);
            'loop_: while ((count) > (0_u32)) {
                count.prefix_dec();
                outcount += (unsafe {
                    let _source: *const ::libc::c_void =
                        ((&mut (*this).decode_stack[(count) as usize] as *mut libc::c_char)
                            as *const ::libc::c_void);
                    let _slen: i32 = (::std::mem::size_of::<libc::c_char>() as i32);
                    outpipe.Put(_source, _slen)
                });
            }
            if ((next_code as i32) <= (anon_3_MAX_CODE as i32)) {
                (*this).dict[(next_code) as usize] = {
                    let mut __v: LZWEngine_CodeClass = <LZWEngine_CodeClass>::zero_init();
                    LZWEngine_CodeClass::construct_1(
                        &raw mut __v,
                        next_code,
                        old_code,
                        (character as libc::c_char),
                    );
                    __v
                };
                next_code.postfix_inc();
            }
            old_code = new_code;
        }
        return (outcount);
    }
}
impl LZWEngine {
    unsafe fn Make_LZW_Hash(mut code: i16, mut character: libc::c_char) -> i32 {
        return ((((character as u8) as i32) << ((anon_3_BITS as i32) - (8))) ^ (code as i32));
    }
}
impl LZWEngine {
    unsafe fn Find_Child_Node(
        this: *mut Self,
        mut parent_code: i16,
        mut child_character: libc::c_char,
    ) -> i32 {
        let mut hash_index: i32 =
            (unsafe { LZWEngine::Make_LZW_Hash(parent_code, child_character) });
        let mut offset: i32 = 1;
        if ((hash_index) != (0)) {
            offset = ((anon_3_TABLE_SIZE as i32) - (hash_index));
        }
        let mut initial: i32 = hash_index;
        'loop_: while !(unsafe {
            LZWEngine_CodeClass::Is_Matching(
                &raw const (*this).dict[(hash_index) as usize],
                parent_code,
                child_character,
            )
        }) {
            if (unsafe {
                LZWEngine_CodeClass::Is_Unused(&raw const (*this).dict[(hash_index) as usize])
            }) {
                break;
            }
            hash_index -= offset;
            if ((hash_index) < (0)) {
                hash_index += (anon_3_TABLE_SIZE as i32);
            }
            if ((initial) == (hash_index)) {
                hash_index = -1_i32;
                break;
            }
        }
        return (hash_index);
    }
}
impl LZWEngine {
    unsafe fn Decode_String(this: *mut Self, mut ptr: *mut libc::c_char, mut code: i16) -> i32 {
        let mut count: i32 = 0;
        'loop_: while ((code as i32) > (255)) {
            (*ptr.postfix_inc()) = (*this).dict[(code) as usize].CharValue;
            count.postfix_inc();
            code = (*this).dict[(code) as usize].ParentCode;
        }
        (*ptr) = (code as libc::c_char);
        count.postfix_inc();
        return (count);
    }
}
pub unsafe fn LZW_Uncompress_2(inbuff: *const Buffer, outbuff: *const Buffer) -> i32 {
    object_unsafe!(lzw, LZWEngine);
    return (unsafe { LZWEngine::Uncompress(&raw mut lzw, inbuff, outbuff) });
}
pub unsafe fn LZW_Compress_1(inbuff: *const Buffer, outbuff: *const Buffer) -> i32 {
    object_unsafe!(lzw, LZWEngine);
    return (unsafe { LZWEngine::Compress(&raw mut lzw, inbuff, outbuff) });
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl Buffer {
    pub unsafe fn construct_1(this: *mut Self, mut buffer: *mut libc::c_char, mut size: i32) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut ::libc::c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) {
        (&raw mut (*this).BufferPtr).write(buffer);
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
    pub unsafe fn construct_3(this: *mut Self, mut buffer: *const ::libc::c_void, mut size: i32) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut ::libc::c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
    pub unsafe fn construct_4(this: *mut Self, mut size: i32) {
        (&raw mut (*this).BufferPtr).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
        if ((size) > (0)) {
            (*this).BufferPtr = (Box::leak(
                (0..(size as usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            ) as *mut ::libc::c_void);
            (*this).IsAllocated = true;
        }
    }
}
impl CopyConstructibleUnsafe for Buffer {
    unsafe fn copy_constructor(this: *mut Self, buffer: *const Buffer) {
        (&raw mut (*this).BufferPtr).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).IsAllocated).write(false);
        (*this).BufferPtr = (*buffer).BufferPtr;
        (*this).Size = (*buffer).Size;
    }
}
impl Buffer {}
impl Buffer {}
impl Buffer {}
impl Buffer {}
impl CopyAssignableUnsafe for Buffer {
    unsafe fn copy_assign(this: *mut Self, buffer: *const Buffer) -> *mut Buffer {
        if ((unsafe { Buffer::to_pmutlibcc_void(&raw const (*buffer)) })
            != (this as *mut ::libc::c_void))
        {
            if (*this).IsAllocated {
                {
                    let __p = (*this).BufferPtr;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<()>(),
                        )))
                    }
                };
            }
            (*this).IsAllocated = false;
            (*this).BufferPtr = (*buffer).BufferPtr;
            (*this).Size = (*buffer).Size;
        }
        return &mut (*this);
    }
}
impl DestructibleUnsafe for Buffer {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { Buffer::Reset(this) });
    }
}
impl Buffer {
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).IsAllocated {
            {
                let __p = (*this).BufferPtr;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<()>(),
                    )))
                }
            };
        }
        (*this).BufferPtr = std::ptr::null_mut();
        (*this).Size = 0;
        (*this).IsAllocated = false;
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl DestructibleUnsafe for Straw {
    unsafe fn destroy(this: *mut Self) {
        if !(((*this).ChainTo).is_null()) {
            (*(*this).ChainTo).ChainFrom = (*this).ChainFrom;
        }
        if !(((*this).ChainFrom).is_null()) {
            (unsafe {
                let _pipe: *mut Straw = (*this).ChainTo;
                (*(*this).ChainFrom).Get_From_3(_pipe)
            });
        }
        (*this).ChainFrom = std::ptr::null_mut();
        (*this).ChainTo = std::ptr::null_mut();
    }
}
impl Straw {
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
}
impl Straw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Get(source, slen) });
        }
        return (0);
    }
}
impl DestructibleUnsafe for Pipe {
    unsafe fn destroy(this: *mut Self) {
        if !(((*this).ChainTo).is_null()) {
            (*(*this).ChainTo).ChainFrom = (*this).ChainFrom;
        }
        if !(((*this).ChainFrom).is_null()) {
            (unsafe {
                let _pipe: *mut Pipe = (*this).ChainTo;
                (*(*this).ChainFrom).Put_To_5(_pipe)
            });
        }
        (*this).ChainFrom = std::ptr::null_mut();
        (*this).ChainTo = std::ptr::null_mut();
    }
}
impl Pipe {
    unsafe fn Put_To_5(&mut self, pipe: *mut Pipe) {
        if ((self.ChainTo) != (pipe)) {
            if (!((pipe).is_null())) && (!(((*pipe).ChainFrom).is_null())) {
                (unsafe { (*(*pipe).ChainFrom).Put_To_5(std::ptr::null_mut()) });
                (*pipe).ChainFrom = std::ptr::null_mut();
            }
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = std::ptr::null_mut();
                (unsafe { (*self.ChainTo).Flush() });
            }
            self.ChainTo = pipe;
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = (self as *mut Pipe);
            }
        }
    }
}
impl Pipe {
    unsafe fn Put(&mut self, source: *const ::libc::c_void, length: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Put(source, length) });
        }
        return (length);
    }
}
impl Pipe {
    unsafe fn Flush(&mut self) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Flush() });
        }
        return (0);
    }
}
impl CopyAssignableUnsafe for BufferPipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("BufferPipe::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for BufferStraw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("BufferStraw::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for LZWPipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("LZWPipe::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Pipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Pipe::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Straw {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Straw::copy_assign is never defined")
    }
}
unsafe impl Pipe for BufferPipe {
    unsafe fn Put(&mut self, source: *const ::libc::c_void, slen: i32) -> i32 {
        let total: i32 = 0;
        if ((unsafe { BufferPipe::Is_Valid((self as *mut BufferPipe)) }) && (!((source).is_null())))
            && ((slen) > (0))
        {
            let len: i32 = slen;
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
                    let mut __tmp_0 = {
                        (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                            as *mut libc::c_char)
                            .offset((self.Index) as isize)
                            as *mut ::libc::c_void)
                    };
                    let mut __tmp_1 = { (len as usize) };
                    if __tmp_1 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_0, __tmp_1)
                    }
                    __tmp_0
                };
            }
            self.Index += len;
            total += len;
        }
        return (total);
    }
}
unsafe impl Pipe for LZWPipe {
    unsafe fn Flush(&mut self) -> i32 {
        assert!(!((self.Buffer).is_null()));
        let total: i32 = 0;
        if ((self.Counter) > (0)) {
            if ((self.Control as i32) == (LZWPipe_CompControl_DECOMPRESS as i32)) {
                if ((self.BlockHeader.CompCount as i32) == (65535)) {
                    total += (unsafe {
                        let _source: *const ::libc::c_void = (self.Buffer as *const ::libc::c_void);
                        let _slen: i32 = self.Counter;
                        self.Put(_source, _slen)
                    });
                    self.Counter = 0;
                }
                if ((self.Counter) > (0)) {
                    total += (unsafe {
                        let _source: *const ::libc::c_void =
                            ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                        let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                        self.Put(_source, _slen)
                    });
                    total += (unsafe {
                        let _source: *const ::libc::c_void = (self.Buffer as *const ::libc::c_void);
                        let _slen: i32 = self.Counter;
                        self.Put(_source, _slen)
                    });
                    self.Counter = 0;
                    self.BlockHeader.CompCount = 65535_u16;
                }
            } else {
                let len: i32 = (unsafe {
                    let mut _inbuff: Buffer = <Buffer>::zero_init();
                    Buffer::construct_1(&raw mut _inbuff, self.Buffer, self.Counter);
                    let mut _outbuff: Buffer = <Buffer>::zero_init();
                    Buffer::construct_1(&raw mut _outbuff, self.Buffer2, 0);
                    LZW_Compress_1(&mut _inbuff, &mut _outbuff)
                });
                self.BlockHeader.CompCount = (len as u16);
                self.BlockHeader.UncompCount = (self.Counter as u16);
                total += (unsafe {
                    let _source: *const ::libc::c_void =
                        ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                    let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                    self.Put(_source, _slen)
                });
                total += (unsafe {
                    let _source: *const ::libc::c_void = (self.Buffer2 as *const ::libc::c_void);
                    self.Put(_source, len)
                });
                self.Counter = 0;
            }
        }
        total += (unsafe { self.Flush() });
        return (total);
    }
    unsafe fn Put(&mut self, source: *const ::libc::c_void, slen: i32) -> i32 {
        if ((source).is_null()) || ((slen) < (1)) {
            return (unsafe { self.Put(source, slen) });
        }
        assert!(!((self.Buffer).is_null()));
        let total: i32 = 0;
        if ((self.Control as i32) == (LZWPipe_CompControl_DECOMPRESS as i32)) {
            'loop_: while ((slen) > (0)) {
                if ((self.BlockHeader.CompCount as i32) == (65535)) {
                    let len: i32 = (if ((slen)
                        < ((::std::mem::size_of::<anon_0>() as i32) - (self.Counter)))
                    {
                        (slen as usize)
                    } else {
                        ((::std::mem::size_of::<anon_0>() as usize)
                            .wrapping_sub((self.Counter as usize)))
                    } as i32);
                    {
                        let mut __tmp_0 = {
                            ((&mut (*self.Buffer.offset((self.Counter) as isize))
                                as *mut libc::c_char)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_1 = { (len as usize) };
                        if __tmp_1 != 0 {
                            ::std::ptr::copy_nonoverlapping(source, __tmp_0, __tmp_1)
                        }
                        __tmp_0
                    };
                    source = ((source as *mut libc::c_char).offset((len) as isize)
                        as *const ::libc::c_void);
                    slen -= len;
                    self.Counter += len;
                    if ((self.Counter as usize) == (::std::mem::size_of::<anon_0>())) {
                        {
                            let mut __tmp_2 =
                                { ((&mut self.BlockHeader as *mut anon_0) as *mut ::libc::c_void) };
                            let mut __tmp_3 = { (self.Buffer as *const ::libc::c_void) };
                            if ::std::mem::size_of::<anon_0>() != 0 {
                                ::std::ptr::copy_nonoverlapping(
                                    __tmp_3,
                                    __tmp_2,
                                    ::std::mem::size_of::<anon_0>(),
                                )
                            }
                            __tmp_2
                        };
                        self.Counter = 0;
                    }
                }
                if ((slen) > (0)) {
                    let len: i32 =
                        if ((slen) < ((self.BlockHeader.CompCount as i32) - (self.Counter))) {
                            slen
                        } else {
                            ((self.BlockHeader.CompCount as i32) - (self.Counter))
                        };
                    {
                        let mut __tmp_4 = {
                            ((&mut (*self.Buffer.offset((self.Counter) as isize))
                                as *mut libc::c_char)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_5 = { (len as usize) };
                        if __tmp_5 != 0 {
                            ::std::ptr::copy_nonoverlapping(source, __tmp_4, __tmp_5)
                        }
                        __tmp_4
                    };
                    slen -= len;
                    source = ((source as *mut libc::c_char).offset((len) as isize)
                        as *const ::libc::c_void);
                    self.Counter += len;
                    if ((self.Counter) == (self.BlockHeader.CompCount as i32)) {
                        (unsafe {
                            let mut _inbuff: Buffer = <Buffer>::zero_init();
                            Buffer::construct_1(&raw mut _inbuff, self.Buffer, 0);
                            let mut _outbuff: Buffer = <Buffer>::zero_init();
                            Buffer::construct_1(&raw mut _outbuff, self.Buffer2, 0);
                            LZW_Uncompress_2(&mut _inbuff, &mut _outbuff)
                        });
                        total += (unsafe {
                            let _source: *const ::libc::c_void =
                                (self.Buffer2 as *const ::libc::c_void);
                            let _slen: i32 = (self.BlockHeader.UncompCount as i32);
                            self.Put(_source, _slen)
                        });
                        self.Counter = 0;
                        self.BlockHeader.CompCount = 65535_u16;
                    }
                }
            }
        } else {
            if ((self.Counter) > (0)) {
                let tocopy: i32 = if ((slen) < ((self.BlockSize) - (self.Counter))) {
                    slen
                } else {
                    ((self.BlockSize) - (self.Counter))
                };
                {
                    let mut __tmp_6 = {
                        ((&mut (*self.Buffer.offset((self.Counter) as isize)) as *mut libc::c_char)
                            as *mut ::libc::c_void)
                    };
                    let mut __tmp_7 = { (tocopy as usize) };
                    if __tmp_7 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_6, __tmp_7)
                    }
                    __tmp_6
                };
                source = ((source as *mut libc::c_char).offset((tocopy) as isize)
                    as *const ::libc::c_void);
                slen -= tocopy;
                self.Counter += tocopy;
                if ((self.Counter) == (self.BlockSize)) {
                    let len: i32 = (unsafe {
                        let mut _inbuff: Buffer = <Buffer>::zero_init();
                        Buffer::construct_1(&raw mut _inbuff, self.Buffer, self.BlockSize);
                        let mut _outbuff: Buffer = <Buffer>::zero_init();
                        Buffer::construct_1(&raw mut _outbuff, self.Buffer2, 0);
                        LZW_Compress_1(&mut _inbuff, &mut _outbuff)
                    });
                    self.BlockHeader.CompCount = (len as u16);
                    self.BlockHeader.UncompCount = (self.BlockSize as u16);
                    total += (unsafe {
                        let _source: *const ::libc::c_void =
                            ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                        let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                        self.Put(_source, _slen)
                    });
                    total += (unsafe {
                        let _source: *const ::libc::c_void =
                            (self.Buffer2 as *const ::libc::c_void);
                        self.Put(_source, len)
                    });
                    self.Counter = 0;
                }
            }
            'loop_: while ((slen) >= (self.BlockSize)) {
                let len: i32 = (unsafe {
                    let mut _inbuff: Buffer = <Buffer>::zero_init();
                    Buffer::construct_2(
                        &raw mut _inbuff,
                        (source as *mut ::libc::c_void),
                        self.BlockSize,
                    );
                    let mut _outbuff: Buffer = <Buffer>::zero_init();
                    Buffer::construct_1(&raw mut _outbuff, self.Buffer2, 0);
                    LZW_Compress_1(&mut _inbuff, &mut _outbuff)
                });
                source = ((source as *mut libc::c_char).offset((self.BlockSize) as isize)
                    as *const ::libc::c_void);
                slen -= self.BlockSize;
                self.BlockHeader.CompCount = (len as u16);
                self.BlockHeader.UncompCount = (self.BlockSize as u16);
                total += (unsafe {
                    let _source: *const ::libc::c_void =
                        ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                    let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                    self.Put(_source, _slen)
                });
                total += (unsafe {
                    let _source: *const ::libc::c_void = (self.Buffer2 as *const ::libc::c_void);
                    self.Put(_source, len)
                });
            }
            if ((slen) > (0)) {
                {
                    let mut __tmp_8 = { (self.Buffer as *mut ::libc::c_void) };
                    let mut __tmp_9 = { (slen as usize) };
                    if __tmp_9 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_8, __tmp_9)
                    }
                    __tmp_8
                };
                self.Counter = slen;
            }
        }
        return (total);
    }
    unsafe fn Put(&mut self, source: *const ::libc::c_void, slen: i32) -> i32 {
        if ((source).is_null()) || ((slen) < (1)) {
            return (unsafe { self.Put(source, slen) });
        }
        assert!(!((self.Buffer).is_null()));
        let total: i32 = 0;
        if ((self.Control as i32) == (LZWPipe_CompControl_DECOMPRESS as i32)) {
            'loop_: while ((slen) > (0)) {
                if ((self.BlockHeader.CompCount as i32) == (65535)) {
                    let len: i32 = (if ((slen)
                        < ((::std::mem::size_of::<anon_0>() as i32) - (self.Counter)))
                    {
                        (slen as usize)
                    } else {
                        ((::std::mem::size_of::<anon_0>() as usize)
                            .wrapping_sub((self.Counter as usize)))
                    } as i32);
                    {
                        let mut __tmp_10 = {
                            ((&mut (*self.Buffer.offset((self.Counter) as isize))
                                as *mut libc::c_char)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_11 = { (len as usize) };
                        if __tmp_11 != 0 {
                            ::std::ptr::copy_nonoverlapping(source, __tmp_10, __tmp_11)
                        }
                        __tmp_10
                    };
                    source = ((source as *mut libc::c_char).offset((len) as isize)
                        as *const ::libc::c_void);
                    slen -= len;
                    self.Counter += len;
                    if ((self.Counter as usize) == (::std::mem::size_of::<anon_0>())) {
                        {
                            let mut __tmp_12 =
                                { ((&mut self.BlockHeader as *mut anon_0) as *mut ::libc::c_void) };
                            let mut __tmp_13 = { (self.Buffer as *const ::libc::c_void) };
                            if ::std::mem::size_of::<anon_0>() != 0 {
                                ::std::ptr::copy_nonoverlapping(
                                    __tmp_13,
                                    __tmp_12,
                                    ::std::mem::size_of::<anon_0>(),
                                )
                            }
                            __tmp_12
                        };
                        self.Counter = 0;
                    }
                }
                if ((slen) > (0)) {
                    let len: i32 =
                        if ((slen) < ((self.BlockHeader.CompCount as i32) - (self.Counter))) {
                            slen
                        } else {
                            ((self.BlockHeader.CompCount as i32) - (self.Counter))
                        };
                    {
                        let mut __tmp_14 = {
                            ((&mut (*self.Buffer.offset((self.Counter) as isize))
                                as *mut libc::c_char)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_15 = { (len as usize) };
                        if __tmp_15 != 0 {
                            ::std::ptr::copy_nonoverlapping(source, __tmp_14, __tmp_15)
                        }
                        __tmp_14
                    };
                    slen -= len;
                    source = ((source as *mut libc::c_char).offset((len) as isize)
                        as *const ::libc::c_void);
                    self.Counter += len;
                    if ((self.Counter) == (self.BlockHeader.CompCount as i32)) {
                        (unsafe {
                            let mut _inbuff: Buffer = <Buffer>::zero_init();
                            Buffer::construct_1(&raw mut _inbuff, self.Buffer, 0);
                            let mut _outbuff: Buffer = <Buffer>::zero_init();
                            Buffer::construct_1(&raw mut _outbuff, self.Buffer2, 0);
                            LZW_Uncompress_2(&mut _inbuff, &mut _outbuff)
                        });
                        total += (unsafe {
                            let _source: *const ::libc::c_void =
                                (self.Buffer2 as *const ::libc::c_void);
                            let _slen: i32 = (self.BlockHeader.UncompCount as i32);
                            self.Put(_source, _slen)
                        });
                        self.Counter = 0;
                        self.BlockHeader.CompCount = 65535_u16;
                    }
                }
            }
        } else {
            if ((self.Counter) > (0)) {
                let tocopy: i32 = if ((slen) < ((self.BlockSize) - (self.Counter))) {
                    slen
                } else {
                    ((self.BlockSize) - (self.Counter))
                };
                {
                    let mut __tmp_16 = {
                        ((&mut (*self.Buffer.offset((self.Counter) as isize)) as *mut libc::c_char)
                            as *mut ::libc::c_void)
                    };
                    let mut __tmp_17 = { (tocopy as usize) };
                    if __tmp_17 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_16, __tmp_17)
                    }
                    __tmp_16
                };
                source = ((source as *mut libc::c_char).offset((tocopy) as isize)
                    as *const ::libc::c_void);
                slen -= tocopy;
                self.Counter += tocopy;
                if ((self.Counter) == (self.BlockSize)) {
                    let len: i32 = (unsafe {
                        let mut _inbuff: Buffer = <Buffer>::zero_init();
                        Buffer::construct_1(&raw mut _inbuff, self.Buffer, self.BlockSize);
                        let mut _outbuff: Buffer = <Buffer>::zero_init();
                        Buffer::construct_1(&raw mut _outbuff, self.Buffer2, 0);
                        LZW_Compress_1(&mut _inbuff, &mut _outbuff)
                    });
                    self.BlockHeader.CompCount = (len as u16);
                    self.BlockHeader.UncompCount = (self.BlockSize as u16);
                    total += (unsafe {
                        let _source: *const ::libc::c_void =
                            ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                        let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                        self.Put(_source, _slen)
                    });
                    total += (unsafe {
                        let _source: *const ::libc::c_void =
                            (self.Buffer2 as *const ::libc::c_void);
                        self.Put(_source, len)
                    });
                    self.Counter = 0;
                }
            }
            'loop_: while ((slen) >= (self.BlockSize)) {
                let len: i32 = (unsafe {
                    let mut _inbuff: Buffer = <Buffer>::zero_init();
                    Buffer::construct_2(
                        &raw mut _inbuff,
                        (source as *mut ::libc::c_void),
                        self.BlockSize,
                    );
                    let mut _outbuff: Buffer = <Buffer>::zero_init();
                    Buffer::construct_1(&raw mut _outbuff, self.Buffer2, 0);
                    LZW_Compress_1(&mut _inbuff, &mut _outbuff)
                });
                source = ((source as *mut libc::c_char).offset((self.BlockSize) as isize)
                    as *const ::libc::c_void);
                slen -= self.BlockSize;
                self.BlockHeader.CompCount = (len as u16);
                self.BlockHeader.UncompCount = (self.BlockSize as u16);
                total += (unsafe {
                    let _source: *const ::libc::c_void =
                        ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                    let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                    self.Put(_source, _slen)
                });
                total += (unsafe {
                    let _source: *const ::libc::c_void = (self.Buffer2 as *const ::libc::c_void);
                    self.Put(_source, len)
                });
            }
            if ((slen) > (0)) {
                {
                    let mut __tmp_18 = { (self.Buffer as *mut ::libc::c_void) };
                    let mut __tmp_19 = { (slen as usize) };
                    if __tmp_19 != 0 {
                        ::std::ptr::copy_nonoverlapping(source, __tmp_18, __tmp_19)
                    }
                    __tmp_18
                };
                self.Counter = slen;
            }
        }
        return (total);
    }
    unsafe fn Flush(&mut self) -> i32 {
        assert!(!((self.Buffer).is_null()));
        let total: i32 = 0;
        if ((self.Counter) > (0)) {
            if ((self.Control as i32) == (LZWPipe_CompControl_DECOMPRESS as i32)) {
                if ((self.BlockHeader.CompCount as i32) == (65535)) {
                    total += (unsafe {
                        let _source: *const ::libc::c_void = (self.Buffer as *const ::libc::c_void);
                        let _slen: i32 = self.Counter;
                        self.Put(_source, _slen)
                    });
                    self.Counter = 0;
                }
                if ((self.Counter) > (0)) {
                    total += (unsafe {
                        let _source: *const ::libc::c_void =
                            ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                        let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                        self.Put(_source, _slen)
                    });
                    total += (unsafe {
                        let _source: *const ::libc::c_void = (self.Buffer as *const ::libc::c_void);
                        let _slen: i32 = self.Counter;
                        self.Put(_source, _slen)
                    });
                    self.Counter = 0;
                    self.BlockHeader.CompCount = 65535_u16;
                }
            } else {
                let len: i32 = (unsafe {
                    let mut _inbuff: Buffer = <Buffer>::zero_init();
                    Buffer::construct_1(&raw mut _inbuff, self.Buffer, self.Counter);
                    let mut _outbuff: Buffer = <Buffer>::zero_init();
                    Buffer::construct_1(&raw mut _outbuff, self.Buffer2, 0);
                    LZW_Compress_1(&mut _inbuff, &mut _outbuff)
                });
                self.BlockHeader.CompCount = (len as u16);
                self.BlockHeader.UncompCount = (self.Counter as u16);
                total += (unsafe {
                    let _source: *const ::libc::c_void =
                        ((&mut self.BlockHeader as *mut anon_0) as *const ::libc::c_void);
                    let _slen: i32 = (::std::mem::size_of::<anon_0>() as i32);
                    self.Put(_source, _slen)
                });
                total += (unsafe {
                    let _source: *const ::libc::c_void = (self.Buffer2 as *const ::libc::c_void);
                    self.Put(_source, len)
                });
                self.Counter = 0;
            }
        }
        total += (unsafe { self.Flush() });
        return (total);
    }
}
unsafe impl Straw for BufferStraw {
    unsafe fn Get(&mut self, source: *mut ::libc::c_void, slen: i32) -> i32 {
        let total: i32 = 0;
        if ((unsafe { BufferStraw::Is_Valid((self as *mut BufferStraw)) })
            && (!((source).is_null())))
            && ((slen) > (0))
        {
            let len: i32 = slen;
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
                    let mut __tmp_0 = {
                        (((unsafe { Buffer::Get_Buffer(&raw const self.BufferPtr) })
                            as *mut libc::c_char)
                            .offset((self.Index) as isize)
                            as *const ::libc::c_void)
                    };
                    let mut __tmp_1 = { (len as usize) };
                    if __tmp_1 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_0, source, __tmp_1)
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
pub unsafe fn __cpp2rust_init_globals() {}
