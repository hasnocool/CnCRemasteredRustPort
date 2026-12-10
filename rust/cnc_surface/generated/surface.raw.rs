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
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
#[cpp_into(*mut ::libc::c_void , to_pmutlibcc_void)]
#[cpp_into(*mut libc::c_char , to_pmutlibcc_char)]
pub struct Buffer {
    BufferPtr: *mut ::libc::c_void,
    Size: i32,
    IsAllocated: bool,
}
impl Buffer {
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) {
        (&raw mut (*this).BufferPtr).write(buffer);
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
    pub unsafe fn construct_3(this: *mut Self, mut buffer: *mut libc::c_char, mut size: i32) {
        (&raw mut (*this).BufferPtr).write((buffer as *mut ::libc::c_void));
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).IsAllocated).write(false);
    }
    pub unsafe fn construct_1(this: *mut Self, mut size: i32) {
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
impl CopyConstructibleUnsafe for Buffer {
    unsafe fn copy_constructor(this: *mut Self, buffer: *const Buffer) {
        (&raw mut (*this).BufferPtr).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).IsAllocated).write(false);
        (*this).BufferPtr = (*buffer).BufferPtr;
        (*this).Size = (*buffer).Size;
    }
}
impl DefaultConstructibleUnsafe for Buffer {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            Buffer::construct_2(this, std::ptr::null_mut(), 0);
        }
    }
}
impl Buffer {}
impl Buffer {}
impl Buffer {}
impl CopyAssignableUnsafe for Buffer {
    unsafe fn copy_assign(this: *mut Self, buffer: *const Buffer) -> *mut Buffer {
        if (((this).cast_const()) != (buffer)) {
            if (*this).IsAllocated {
                {
                    let __p = ((*this).BufferPtr as *mut libc::c_char);
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<libc::c_char>(),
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
                let __p = ((*this).BufferPtr as *mut libc::c_char);
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct Rect {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
}
impl Rect {
    pub unsafe fn construct(this: *mut Self, mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
    }
    pub unsafe fn Size(this: *const Self) -> i32 {
        return (((*this).Width) * ((*this).Height));
    }
}
impl DefaultConstructibleUnsafe for Rect {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            Rect::construct(this, 0, 0, 0, 0);
        }
    }
}
impl Default for Rect {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Rect = <Rect>::zero_init();
                Rect::construct(&raw mut __v, 0, 0, 0, 0);
                __v
            }
        }
    }
}
impl Rect {}
impl Rect {
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return ((((*this).Width) > (0)) && (((*this).Height) > (0)));
    }
}
impl Rect {
    pub unsafe fn Intersect(
        this: *const Self,
        rectangle: *const Rect,
        mut x: *mut i32,
        mut y: *mut i32,
    ) -> Rect {
        object_unsafe!(rect, Rect(0, 0, 0, 0));
        let mut r: Rect = (*rectangle);
        if (!(unsafe { Rect::Is_Valid(this) }))
            || (!(unsafe { Rect::Is_Valid(&raw const (*rectangle)) }))
        {
            return (rect);
        }
        if ((r.X) < ((*this).X)) {
            r.Width -= (((*this).X) - (r.X));
            r.X = (*this).X;
        }
        if ((r.Width) < (1)) {
            return (rect);
        }
        if ((r.Y) < ((*this).Y)) {
            r.Height -= (((*this).Y) - (r.Y));
            r.Y = (*this).Y;
        }
        if ((r.Height) < (1)) {
            return (rect);
        }
        if (((r.X) + (r.Width)) > (((*this).X) + ((*this).Width))) {
            r.Width -= (((r.X) + (r.Width)) - (((*this).X) + ((*this).Width)));
        }
        if ((r.Width) < (1)) {
            return (rect);
        }
        if (((r.Y) + (r.Height)) > (((*this).Y) + ((*this).Height))) {
            r.Height -= (((r.Y) + (r.Height)) - (((*this).Y) + ((*this).Height)));
        }
        if ((r.Height) < (1)) {
            return (rect);
        }
        if !((x).is_null()) {
            (*x) -= ((r.X) - ((*this).X));
        }
        if !((y).is_null()) {
            (*y) -= ((r.Y) - ((*this).Y));
        }
        return (r);
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_constructor, copy_assign)]
pub struct Surface {
    SurfaceData: Buffer,
    Width: i32,
    Height: i32,
    Pitch: i32,
}
impl Surface {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *const Buffer,
        mut pitch: i32,
    ) {
        Buffer::construct_4(&raw mut (*this).SurfaceData, std::ptr::null_mut(), 0);
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).Pitch).write(pitch);
        if !((buffer).is_null()) {
            assign_unsafe!((*this).SurfaceData = (*buffer));
            if ((unsafe { Buffer::Get_Size(&raw const (*buffer)) }) > (0))
                && ((unsafe { Surface::Get_Size((this).cast_const()) })
                    > (unsafe { Buffer::Get_Size(&raw const (*buffer)) }))
            {
                (*this).Height = ((unsafe { Buffer::Get_Size(&raw const (*buffer)) })
                    / (((*this).Width) + ((*this).Pitch)));
                if (((*this).Height) == (0)) {
                    (*this).Height = 1;
                    (*this).Width = (unsafe { Buffer::Get_Size(&raw const (*buffer)) });
                }
            }
        } else {
            {
                let __p: *mut Buffer = Box::leak(Box::new(<Buffer>::zero_init()));
                Buffer::construct_5(__p, (unsafe { Surface::Logical_Size((this).cast_const()) }));
                __p
            };
        }
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        surface: *const Surface,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        Buffer::construct_4(&raw mut (*this).SurfaceData, std::ptr::null_mut(), 0);
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).Pitch)
            .write(((unsafe { Surface::Bytes_Per_Line(&raw const (*surface)) }) % (w)));
        {
            let __p: *mut Buffer = Box::leak(Box::new(<Buffer>::zero_init()));
            Buffer::construct_6(
                __p,
                ((unsafe { Surface::Get_Buffer(&raw const (*surface)) }) as *mut libc::c_char)
                    .offset(
                        ((y) * (unsafe { Surface::Bytes_Per_Line(&raw const (*surface)) }))
                            as isize,
                    )
                    .offset((x) as isize),
                0,
            );
            __p
        };
    }
    pub unsafe fn Get_Buffer(this: *const Self) -> *mut ::libc::c_void {
        return (unsafe { Buffer::Get_Buffer(&raw const (*this).SurfaceData) });
    }
    pub unsafe fn Get_Size(this: *const Self) -> i32 {
        return ((unsafe { Surface::Bytes_Per_Line(this) }) * ((*this).Height));
    }
    pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return ((*this).Width);
    }
    pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return ((*this).Height);
    }
    pub unsafe fn Get_Pitch(this: *const Self) -> i32 {
        return ((*this).Pitch);
    }
    unsafe fn Bytes_Per_Line(this: *const Self) -> i32 {
        return (((*this).Width) + ((*this).Pitch));
    }
    unsafe fn Logical_Size(this: *const Self) -> i32 {
        return ((unsafe { Surface::Bytes_Per_Line(this) }) * ((*this).Height));
    }
}
impl DefaultConstructibleUnsafe for Surface {
    unsafe fn default_constructor(this: *mut Self) {
        Buffer::construct_4(&raw mut (*this).SurfaceData, std::ptr::null_mut(), 0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).Pitch).write(0);
    }
}
impl DestructibleUnsafe for Surface {
    unsafe fn destroy(this: *mut Self) {
        DestructibleUnsafe::destroy(&raw mut (*this).SurfaceData);
    }
}
impl Surface {}
impl Surface {}
impl Surface {
    pub unsafe fn Copy_To_7(
        this: *const Self,
        buffer: *mut Buffer,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        assert!((unsafe { Buffer::Is_Valid(&raw const (*buffer),) }));
        let mut width: i32 = w;
        if ((width) == (-1_i32)) {
            width = (*this).Width;
        }
        let mut height: i32 = h;
        if ((height) == (-1_i32)) {
            height = (*this).Height;
        }
        (unsafe {
            let mut _fromrect: Rect = <Rect>::zero_init();
            Rect::construct(&raw mut _fromrect, x, y, width, height);
            Surface::Copy_To_6(this, &mut _fromrect, buffer)
        });
    }
}
impl Surface {
    pub unsafe fn Copy_To_6(this: *const Self, fromrect: *const Rect, tobuffer: *mut Buffer) {
        assert!((unsafe { Rect::Is_Valid(&raw const (*fromrect),) }));
        assert!((unsafe { Buffer::Is_Valid(&raw const (*tobuffer),) }));
        let mut rect: Rect = (unsafe {
            let mut _rectangle: Rect = <Rect>::zero_init();
            Rect::construct(&raw mut _rectangle, 0, 0, (*this).Width, (*this).Height);
            Rect::Intersect(
                &raw const (*fromrect),
                &mut _rectangle,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        });
        let mut tocopy: i32 = (unsafe { Rect::Size(&raw const rect) });
        if ((unsafe { Buffer::Get_Size(&raw const (*tobuffer)) }) > (0))
            && ((unsafe { Buffer::Get_Size(&raw const (*tobuffer)) }) > (tocopy))
        {
            tocopy = (unsafe { Buffer::Get_Size(&raw const (*tobuffer)) });
        }
        let mut source: *mut libc::c_char = ((unsafe { Surface::Get_Buffer(this) })
            as *mut libc::c_char)
            .offset(((rect.Y) * (unsafe { Surface::Bytes_Per_Line(this) })) as isize)
            .offset((rect.X) as isize);
        let mut dest: *mut libc::c_char =
            (unsafe { Buffer::to_pmutlibcc_char(&raw const (*tobuffer)) });
        let mut pitch: i32 = ((unsafe { Surface::Bytes_Per_Line(this) }) % (rect.Width));
        if ((pitch) == (0)) {
            {
                let mut __tmp_0 = { (dest as *mut ::libc::c_void) };
                let mut __tmp_1 = { (source as *const ::libc::c_void) };
                let mut __tmp_2 = { (tocopy as usize) };
                if __tmp_2 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, __tmp_2)
                }
                __tmp_0
            };
        } else {
            {
                let mut y: i32 = 0;
                'loop_: while ((y) < (rect.Height)) {
                    'for_body: {
                        {
                            let mut __tmp_3 = { (dest as *mut ::libc::c_void) };
                            let mut __tmp_4 = { (source as *const ::libc::c_void) };
                            let mut __tmp_5 = { (rect.Width as usize) };
                            if __tmp_5 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, __tmp_5)
                            }
                            __tmp_3
                        };
                        dest = (dest).wrapping_add(rect.Width as usize);
                        source = (source).wrapping_add(((rect.Width) + (pitch)) as usize);
                    }
                    y.postfix_inc();
                }
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
