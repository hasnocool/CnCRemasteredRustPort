use std::ffi::{c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
pub struct DDSCAPS {
    pub dwCaps: u64,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DDSURFACEDESC {
    pub dwSize: u64,
    pub dwFlags: u64,
    pub dwHeight: u64,
    pub dwWidth: u64,
    pub lPitch: i64,
    pub lpSurface: *mut c_void,
    pub ddsCaps: DDSCAPS,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DirectDrawSurfaceStub {
    pub StubId: i32,
}
impl Default for DirectDrawSurfaceStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DirectDrawSurfaceStub = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DirectDrawStub {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
    pub Surface: [*mut DirectDrawSurfaceStub; 20],
    pub InFocus: i32,
}
impl Default for SurfaceMonitorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SurfaceMonitorClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub type GBC_Enum = u32;
pub const GBC_Enum_GBC_NONE: GBC_Enum = 0;
pub const GBC_Enum_GBC_VIDEOMEM: GBC_Enum = 1;
pub const GBC_Enum_GBC_VISIBLE: GBC_Enum = 2;
#[repr(C)]

pub struct BufferClass {
    pub Buffer: *mut c_void,
    pub Size: i64,
    pub Allocated: i32,
}
impl BufferClass {
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut c_void, mut size: i32) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i64);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Size = size as i64;
        if !(buffer).is_null() {
            (*this).Buffer = buffer;
            (*this).Allocated = 0;
        } else {
            (*this).Buffer = (({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
            (*this).Allocated = 1;
        }
    }
    pub unsafe fn construct_1(this: *mut Self, mut size: i32) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i64);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Size = size as i64;
        (*this).Buffer = (({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
        (*this).Allocated = 1;
    }
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut c_void {
        return ((*this).Buffer);
    }
    pub unsafe fn Get_Size(this: *mut Self) -> i64 {
        return ((*this).Size);
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct GraphicViewPortClass {
    pub Offset: i64,
    pub Width: i32,
    pub Height: i32,
    pub XAdd: i32,
    pub XPos: i32,
    pub YPos: i32,
    pub Pitch: i64,
    pub GraphicBuff: *mut GraphicBufferClass,
    pub IsDirectDraw: i32,
    pub LockCount: i32,
}
impl GraphicViewPortClass {
pub unsafe fn Get_Offset(this: *mut Self) -> i64 {
        return ((*this).Offset);
    }
pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return ((*this).Height);
    }
pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return ((*this).Width);
    }
pub unsafe fn Get_XAdd(this: *mut Self) -> i32 {
        return ((*this).XAdd);
    }
pub unsafe fn Get_XPos(this: *mut Self) -> i32 {
        return ((*this).XPos);
    }
pub unsafe fn Get_YPos(this: *mut Self) -> i32 {
        return ((*this).YPos);
    }
pub unsafe fn Get_Pitch(this: *mut Self) -> i64 {
        return ((*this).Pitch);
    }
pub unsafe fn Get_IsDirectDraw(this: *mut Self) -> i32 {
        return ((*this).IsDirectDraw);
    }
pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut GraphicBufferClass {
        return ((*this).GraphicBuff);
    }
pub unsafe fn Get_LockCount(this: *mut Self) -> i32 {
        return ((*this).LockCount);
    }
pub unsafe fn Lock(this: *mut Self) -> i32 {
        let mut lock: i32 = (unsafe { GraphicBufferClass::Lock(&raw mut (*(*this).GraphicBuff)) });
        if !(lock != 0) {
            return (0);
        }
        if ((this) != (((*this).GraphicBuff) as *mut GraphicViewPortClass)) {
            (unsafe {
                let _graphic_buff: *mut GraphicBufferClass = (*this).GraphicBuff;
                let _x: i32 = (*this).XPos;
                let _y: i32 = (*this).YPos;
                let _w: i32 = (*this).Width;
                let _h: i32 = (*this).Height;
                GraphicViewPortClass::Attach(this as *mut GraphicViewPortClass, _graphic_buff, _x, _y, _w, _h)
            });
        }
        return (1);
    }
pub unsafe fn Unlock(this: *mut Self) -> i32 {
        let mut unlock: i32 =
            (unsafe { GraphicBufferClass::Unlock(&raw mut (*(*this).GraphicBuff)) });
        if !(unlock != 0) {
            return (0);
        }
        if (((this) != (((*this).GraphicBuff) as *mut GraphicViewPortClass)) && ((*this).IsDirectDraw != 0))
            && (!((*(*this).GraphicBuff).LockCount != 0))
        {
            (*this).Offset = 0;
        }
        return (1);
    }
pub unsafe fn construct_1(
        this: *mut Self,
        mut gbuffer: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).Offset).write(0_i64);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).XAdd).write(0_i32);
        (&raw mut (*this).XPos).write(0_i32);
        (&raw mut (*this).YPos).write(0_i32);
        (&raw mut (*this).Pitch).write(0_i64);
        (&raw mut (*this).GraphicBuff).write(std::ptr::null_mut());
        (&raw mut (*this).IsDirectDraw).write(0_i32);
        (&raw mut (*this).LockCount).write(0);
        (unsafe { GraphicViewPortClass::Attach(this as *mut GraphicViewPortClass, gbuffer, x, y, w, h) });
    }
pub unsafe fn Attach(
        this: *mut Self,
        mut gbuffer: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        if ((this) == ((unsafe { GraphicViewPortClass::Get_Graphic_Buffer(this as *mut GraphicViewPortClass) }) as *mut GraphicViewPortClass)) {
            return;
        }
        if ((x) < (0)) {
            x = 0;
        }
        if ((x) >= (unsafe { GraphicViewPortClass::Get_Width(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) })) {
            x = ((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) }) - (1));
        }
        if ((y) < (0)) {
            y = 0;
        }
        if ((y) >= (unsafe { GraphicViewPortClass::Get_Height(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) })) {
            y = ((unsafe { GraphicViewPortClass::Get_Height(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) }) - (1));
        }
        if (((x) + (w)) > (unsafe { GraphicViewPortClass::Get_Width(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) })) {
            w = ((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) }) - (x));
        }
        if (((y) + (h)) > (unsafe { GraphicViewPortClass::Get_Height(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) })) {
            h = ((unsafe { GraphicViewPortClass::Get_Height(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) }) - (y));
        }
        (*this).Offset = (unsafe { GraphicViewPortClass::Get_Offset(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) }) + (((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) }) as i64) + (unsafe { GraphicViewPortClass::Get_Pitch(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) })) * (y as i64) + (x as i64);
        (*this).XPos = x;
        (*this).YPos = y;
        (*this).XAdd = ((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) }) - (w));
        (*this).Width = w;
        (*this).Height = h;
        (*this).Pitch = (unsafe { GraphicViewPortClass::Get_Pitch(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) });
        (*this).GraphicBuff = gbuffer;
        (*this).IsDirectDraw = (*gbuffer).IsDirectDraw;
    }
pub unsafe fn Change(this: *mut Self, mut x: i32, mut y: i32, mut w: i32, mut h: i32) -> i32 {
        if ((this) == ((unsafe { GraphicViewPortClass::Get_Graphic_Buffer(this as *mut GraphicViewPortClass) }) as *mut GraphicViewPortClass)) {
            return (0);
        }
        (unsafe {
            let _gbuffer: *mut GraphicBufferClass =
                (unsafe { GraphicViewPortClass::Get_Graphic_Buffer(this as *mut GraphicViewPortClass) });
            GraphicViewPortClass::Attach(this as *mut GraphicViewPortClass, _gbuffer, x, y, w, h)
        });
        return (1);
    }
pub unsafe fn DD_Linear_Blit_To_Linear(
        this: *mut Self,
        dest: *mut GraphicViewPortClass,
        mut source_x: i32,
        mut source_y: i32,
        mut dest_x: i32,
        mut dest_y: i32,
        mut width: i32,
        mut height: i32,
        mut mask: i32,
    ) -> i32 {
        let mut source_rectangle: tagRECT = unsafe { std::mem::zeroed::<tagRECT>() };
        let mut dest_rectangle: tagRECT = unsafe { std::mem::zeroed::<tagRECT>() };
        let mut key_source: i32 = 0;
        if (mask != 0) {
            key_source = 32768_i32;
        }
        source_rectangle.left = (source_x as i64);
        source_rectangle.top = (source_y as i64);
        source_rectangle.right = (((source_x) + (width)) as i64);
        source_rectangle.bottom = (((source_y) + (height)) as i64);
        dest_rectangle.left = (dest_x as i64);
        dest_rectangle.top = (dest_y as i64);
        dest_rectangle.right = (((dest_x) + (width)) as i64);
        dest_rectangle.bottom = (((dest_y) + (height)) as i64);
        return (unsafe {
            let _src_surface: *mut DirectDrawSurfaceStub =
                (unsafe { GraphicBufferClass::Get_DD_Surface(&raw mut (*(*this).GraphicBuff)) });
            DirectDrawSurfaceStub::Blt(
                &raw mut (*(unsafe {
                    GraphicBufferClass::Get_DD_Surface(&raw mut (*(*dest).GraphicBuff))
                })),
                (&mut dest_rectangle as *mut tagRECT),
                _src_surface,
                (&mut source_rectangle as *mut tagRECT),
                ((((key_source as i64) | (16777216_i64)) | (512_i64)) as u64),
                std::ptr::null_mut(),
            )
        });
    }
}
#[repr(C)]

pub struct GraphicBufferClass {
    pub Offset: i64,
    pub Width: i32,
    pub Height: i32,
    pub XAdd: i32,
    pub XPos: i32,
    pub YPos: i32,
    pub Pitch: i64,
    pub GraphicBuff: *mut GraphicBufferClass,
    pub IsDirectDraw: i32,
    pub LockCount: i32,
    pub Buffer: *mut c_void,
    pub Size: i64,
    pub Allocated: i32,
    pub VideoSurfacePtr: *mut DirectDrawSurfaceStub,
    pub VideoSurfaceDescription: DDSURFACEDESC,
}
impl GraphicBufferClass {
pub unsafe fn Get_DD_Surface(this: *mut Self) -> *mut DirectDrawSurfaceStub {
        return ((*this).VideoSurfacePtr);
    }
pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32, mut flags: GBC_Enum) {
        (&raw mut (*this).VideoSurfacePtr).write(std::ptr::null_mut());
        (&raw mut (*this).VideoSurfaceDescription).write(<DDSURFACEDESC>::default());
        (unsafe {
            let _w: i32 = w;
            let _h: i32 = h;
            let _size: i32 = ((w) * (h));
            GraphicBufferClass::Init(this, _w, _h, std::ptr::null_mut(), _size, flags)
        });
    }
pub unsafe fn construct_2(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut c_void,
        mut size: i32,
    ) {
        (&raw mut (*this).VideoSurfacePtr).write(std::ptr::null_mut());
        (&raw mut (*this).VideoSurfaceDescription).write(<DDSURFACEDESC>::default());
        (unsafe { GraphicBufferClass::Init(this, w, h, buffer, size, GBC_Enum_GBC_NONE) });
    }
pub unsafe fn construct_3(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut c_void,
    ) {
        (&raw mut (*this).VideoSurfacePtr).write(std::ptr::null_mut());
        (&raw mut (*this).VideoSurfaceDescription).write(<DDSURFACEDESC>::default());
        (unsafe {
            let _w: i32 = w;
            let _h: i32 = h;
            let _size: i32 = ((w) * (h));
            GraphicBufferClass::Init(this, _w, _h, buffer, _size, GBC_Enum_GBC_NONE)
        });
    }
pub unsafe fn DD_Init(this: *mut Self, mut flags: GBC_Enum) {
        {
            let mut __tmp_1 = {
                ((&mut (*this).VideoSurfaceDescription as *mut DDSURFACEDESC)
                    as *mut c_void)
            };
            let mut byte_0 = __tmp_1 as *mut u8;
            for offset in 0..::std::mem::size_of::<DDSURFACEDESC>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
        };
        (*this).VideoSurfaceDescription.dwSize = (::std::mem::size_of::<DDSURFACEDESC>() as u64);
        (*this).VideoSurfaceDescription.dwFlags = 1_u64;
        (*this).VideoSurfaceDescription.ddsCaps.dwCaps = 512_u64;
        if !(((flags as i32) & (GBC_Enum_GBC_VISIBLE as i32)) != 0) {
            (*this).VideoSurfaceDescription.ddsCaps.dwCaps = 64_u64;
            (*this).VideoSurfaceDescription.dwFlags |= (((2_i64) | (4_i64)) as u64);
            (*this).VideoSurfaceDescription.dwHeight = ((*this).Height as u64);
            (*this).VideoSurfaceDescription.dwWidth = ((*this).Width as u64);
        }
        if (((*this).Width) == (320)) {
            (*this).VideoSurfaceDescription.ddsCaps.dwCaps |= 2097152_u64;
        }
        (unsafe {
            let _desc: *mut DDSURFACEDESC =
                (&mut (*this).VideoSurfaceDescription as *mut DDSURFACEDESC);
            let _surface: *mut *mut DirectDrawSurfaceStub =
                (&mut (*this).VideoSurfacePtr as *mut *mut DirectDrawSurfaceStub);
            DirectDrawStub::CreateSurface(
                &raw mut (*(*DirectDrawObject_0_get_mut())),
                _desc,
                _surface,
                std::ptr::null_mut(),
            )
        });
        (unsafe {
            SurfaceMonitorClass::Add_DD_Surface(
                &raw mut (*AllSurfaces_2_get_mut()),
                (*this).VideoSurfacePtr,
            )
        });
        if (((GBC_Enum_GBC_VISIBLE as i32) & (flags as i32)) != 0) {
            (*PaletteSurface_1_get_mut()) =
                (*this).VideoSurfacePtr;
        }
        (*this).Allocated = 0;
        (*this).IsDirectDraw = 1;
        (*this).Offset = 0;
        (*this).LockCount = 0;
    }
pub unsafe fn Attach_DD_Surface(this: *mut Self, mut attach_buffer: *mut GraphicBufferClass) {
        (unsafe {
            DirectDrawSurfaceStub::AddAttachedSurface(
                &raw mut (*(*this).VideoSurfacePtr),
                (unsafe { GraphicBufferClass::Get_DD_Surface(&raw mut (*attach_buffer)) }),
            )
        });
    }
pub unsafe fn Init(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut c_void,
        mut size: i32,
        mut flags: GBC_Enum,
    ) {
        (*this).Size = size as i64;
        (*this).Width = w;
        (*this).Height = h;
        if (((flags as i32) & ((GBC_Enum_GBC_VIDEOMEM as i32) | (GBC_Enum_GBC_VISIBLE as i32)))
            != 0)
        {
            (unsafe { GraphicBufferClass::DD_Init(this, flags) });
        } else {
            if !(buffer).is_null() {
                (*this).Buffer = ((buffer as *mut u8) as *mut c_void);
                (*this).Allocated = 0;
            } else {
                if !((*this).Size != 0) {
                    (*this).Size = ((w) * (h)) as i64;
                }
                (*this).Buffer = (({ let mut __v: ::std::vec::Vec<u8> = ::std::vec::from_elem(0_u8, (0..((*this).Size as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p }) as *mut c_void);
                (*this).Allocated = 1;
            }
            (*this).Offset = ((*this).Buffer as i64).clone();
            (*this).IsDirectDraw = 0;
        }
        (*this).Pitch = 0;
        (*this).XAdd = 0;
        (*this).XPos = 0;
        (*this).YPos = 0;
        (*this).GraphicBuff = this;
    }
pub unsafe fn Un_Init(this: *mut Self) {
        if ((*this).IsDirectDraw != 0) {
            if !((*this).VideoSurfacePtr).is_null() {
                'loop_: while ((*this).LockCount != 0) {
                    if ((unsafe {
                        DirectDrawSurfaceStub::Unlock(
                            &raw mut (*(*this).VideoSurfacePtr),
                            std::ptr::null_mut(),
                        )
                    }) == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((450) as u32))
                        as i32))
                    {
                        if !(*Gbuffer_Focus_Loss_Function_3_get_mut())
                        .is_none()
                        {
                            (unsafe {
                                (*Gbuffer_Focus_Loss_Function_3_get_mut())
                                .unwrap()()
                            });
                        }
                        (unsafe {
                            SurfaceMonitorClass::Restore_Surfaces(
                                &raw mut (*AllSurfaces_2_get_mut()),
                            )
                        });
                    }
                }
                (unsafe {
                    SurfaceMonitorClass::Remove_DD_Surface(
                        &raw mut (*AllSurfaces_2_get_mut()),
                        (*this).VideoSurfacePtr,
                    )
                });
                (unsafe { DirectDrawSurfaceStub::Release(&raw mut (*(*this).VideoSurfacePtr)) });
                (*this).VideoSurfacePtr = std::ptr::null_mut();
            }
        }
    }
pub unsafe fn Lock(this: *mut Self) -> i32 {
        let mut result: i32 = 0_i32;
        let mut restore_attempts: i32 = 0;
        if !((*this).IsDirectDraw != 0) {
            return (1);
        }
        if !(!((*this).VideoSurfacePtr).is_null()) {
            return (0);
        }
        if !(*GameInFocus_4_get_mut()) {
            return (0);
        }
        (unsafe { Block_Mouse(this) });
        if ((*this).LockCount != 0) {
            (*this).LockCount.postfix_inc();
            (unsafe { Unblock_Mouse(this) });
            return (1);
        }
        if !((*this).VideoSurfacePtr).is_null() {
            'loop_: while (!((*this).LockCount != 0)) && ((restore_attempts) < (2)) {
                result = (unsafe {
                    let _desc: *mut DDSURFACEDESC =
                        (&mut ((*this).VideoSurfaceDescription) as *mut DDSURFACEDESC);
                    DirectDrawSurfaceStub::Lock(
                        &raw mut (*(*this).VideoSurfacePtr),
                        std::ptr::null_mut(),
                        _desc,
                        1_u64,
                        std::ptr::null_mut(),
                    )
                });
                'switch: {
                    match { result } {
                        __v if __v == 0 => {
                            (*this).Offset =
                                (((*this).VideoSurfaceDescription.lpSurface as u64) as i64);
                            (*this).Pitch = ((*this).VideoSurfaceDescription.lPitch as i64);
                            (*this).Pitch -= (*this).Width as i64;
                            (*this).LockCount.postfix_inc();
                            (*TotalLocks_67_get_mut())
                                .postfix_inc();
                            (unsafe { Unblock_Mouse(this) });
                            return (1);
                        }
                        __v if __v
                            == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((450) as u32))
                                as i32) =>
                        {
                            if !(*Gbuffer_Focus_Loss_Function_3_get_mut())
                            .is_none()
                            {
                                (unsafe {
                                    (*Gbuffer_Focus_Loss_Function_3_get_mut())
                                    .unwrap()()
                                });
                            }
                            (unsafe {
                                SurfaceMonitorClass::Restore_Surfaces(
                                    &raw mut (*AllSurfaces_2_get_mut()),
                                )
                            });
                            restore_attempts.postfix_inc();
                            break 'switch;
                        }
                        _ => {
                            (unsafe { Unblock_Mouse(this) });
                            return (0);
                        }
                    }
                };
            }
        }
        (unsafe { Unblock_Mouse(this) });
        return (0);
    }
pub unsafe fn Unlock(this: *mut Self) -> i32 {
        if !(((*this).LockCount != 0) && ((*this).IsDirectDraw != 0)) {
            return (1);
        }
        if (((*this).LockCount) == (1)) && (!((*this).VideoSurfacePtr).is_null()) {
            (unsafe { Block_Mouse(this) });
            if ((unsafe {
                DirectDrawSurfaceStub::Unlock(
                    &raw mut (*(*this).VideoSurfacePtr),
                    std::ptr::null_mut(),
                )
            }) != (0))
            {
                (unsafe { Unblock_Mouse(this) });
                return (0);
            } else {
                (*this).Offset = 0;
                (*this).LockCount.postfix_dec();
                (unsafe { Unblock_Mouse(this) });
                return (1);
            }
        }
        (*this).LockCount.postfix_dec();
        return (1);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubSurface_6_SyncCell<T>(T);
impl<T> std::ops::Deref for StubSurface_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubSurface_6_SyncCell<T> {}
unsafe impl<T> Send for StubSurface_6_SyncCell<T> {}

unsafe fn __static_init_StubSurface_6() -> StubSurface_6_SyncCell<DirectDrawSurfaceStub> {
    StubSurface_6_SyncCell(unsafe {
        {
            let mut __v: DirectDrawSurfaceStub = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static StubSurface_6: std::sync::OnceLock<StubSurface_6_SyncCell<DirectDrawSurfaceStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubSurface_6_get() -> &'static DirectDrawSurfaceStub {
    &StubSurface_6.get_or_init(|| unsafe { __static_init_StubSurface_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubSurface_6_get_mut() -> &'static mut DirectDrawSurfaceStub {
    let cell = StubSurface_6.get_or_init(|| unsafe { __static_init_StubSurface_6() });
    &mut (*(cell as *const StubSurface_6_SyncCell<DirectDrawSurfaceStub> as *mut StubSurface_6_SyncCell<DirectDrawSurfaceStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubDD_7_SyncCell<T>(T);
impl<T> std::ops::Deref for StubDD_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubDD_7_SyncCell<T> {}
unsafe impl<T> Send for StubDD_7_SyncCell<T> {}

unsafe fn __static_init_StubDD_7() -> StubDD_7_SyncCell<DirectDrawStub> {
    StubDD_7_SyncCell(unsafe {  <DirectDrawStub>::default()
    })
}

/// The static, initialised exactly once.
pub static StubDD_7: std::sync::OnceLock<StubDD_7_SyncCell<DirectDrawStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubDD_7_get() -> &'static DirectDrawStub {
    &StubDD_7.get_or_init(|| unsafe { __static_init_StubDD_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubDD_7_get_mut() -> &'static mut DirectDrawStub {
    let cell = StubDD_7.get_or_init(|| unsafe { __static_init_StubDD_7() });
    &mut (*(cell as *const StubDD_7_SyncCell<DirectDrawStub> as *mut StubDD_7_SyncCell<DirectDrawStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubLockResult_8_SyncCell<T>(T);
impl<T> std::ops::Deref for StubLockResult_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubLockResult_8_SyncCell<T> {}
unsafe impl<T> Send for StubLockResult_8_SyncCell<T> {}

unsafe fn __static_init_StubLockResult_8() -> StubLockResult_8_SyncCell<i32> {
    StubLockResult_8_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubLockResult_8: std::sync::OnceLock<StubLockResult_8_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubLockResult_8_get() -> &'static i32 {
    &StubLockResult_8.get_or_init(|| unsafe { __static_init_StubLockResult_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubLockResult_8_get_mut() -> &'static mut i32 {
    let cell = StubLockResult_8.get_or_init(|| unsafe { __static_init_StubLockResult_8() });
    &mut (*(cell as *const StubLockResult_8_SyncCell<i32> as *mut StubLockResult_8_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubUnlockResult_9_SyncCell<T>(T);
impl<T> std::ops::Deref for StubUnlockResult_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubUnlockResult_9_SyncCell<T> {}
unsafe impl<T> Send for StubUnlockResult_9_SyncCell<T> {}

unsafe fn __static_init_StubUnlockResult_9() -> StubUnlockResult_9_SyncCell<i32> {
    StubUnlockResult_9_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubUnlockResult_9: std::sync::OnceLock<StubUnlockResult_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubUnlockResult_9_get() -> &'static i32 {
    &StubUnlockResult_9.get_or_init(|| unsafe { __static_init_StubUnlockResult_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubUnlockResult_9_get_mut() -> &'static mut i32 {
    let cell = StubUnlockResult_9.get_or_init(|| unsafe { __static_init_StubUnlockResult_9() });
    &mut (*(cell as *const StubUnlockResult_9_SyncCell<i32> as *mut StubUnlockResult_9_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubBltResult_10_SyncCell<T>(T);
impl<T> std::ops::Deref for StubBltResult_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubBltResult_10_SyncCell<T> {}
unsafe impl<T> Send for StubBltResult_10_SyncCell<T> {}

unsafe fn __static_init_StubBltResult_10() -> StubBltResult_10_SyncCell<i32> {
    StubBltResult_10_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubBltResult_10: std::sync::OnceLock<StubBltResult_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubBltResult_10_get() -> &'static i32 {
    &StubBltResult_10.get_or_init(|| unsafe { __static_init_StubBltResult_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubBltResult_10_get_mut() -> &'static mut i32 {
    let cell = StubBltResult_10.get_or_init(|| unsafe { __static_init_StubBltResult_10() });
    &mut (*(cell as *const StubBltResult_10_SyncCell<i32> as *mut StubBltResult_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubSurfacePtr_11_SyncCell<T>(T);
impl<T> std::ops::Deref for StubSurfacePtr_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubSurfacePtr_11_SyncCell<T> {}
unsafe impl<T> Send for StubSurfacePtr_11_SyncCell<T> {}

unsafe fn __static_init_StubSurfacePtr_11() -> StubSurfacePtr_11_SyncCell<*mut c_void> {
    StubSurfacePtr_11_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static StubSurfacePtr_11: std::sync::OnceLock<StubSurfacePtr_11_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubSurfacePtr_11_get() -> &'static *mut c_void {
    &StubSurfacePtr_11.get_or_init(|| unsafe { __static_init_StubSurfacePtr_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubSurfacePtr_11_get_mut() -> &'static mut *mut c_void {
    let cell = StubSurfacePtr_11.get_or_init(|| unsafe { __static_init_StubSurfacePtr_11() });
    &mut (*(cell as *const StubSurfacePtr_11_SyncCell<*mut c_void> as *mut StubSurfacePtr_11_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubPitchValue_12_SyncCell<T>(T);
impl<T> std::ops::Deref for StubPitchValue_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubPitchValue_12_SyncCell<T> {}
unsafe impl<T> Send for StubPitchValue_12_SyncCell<T> {}

unsafe fn __static_init_StubPitchValue_12() -> StubPitchValue_12_SyncCell<i32> {
    StubPitchValue_12_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubPitchValue_12: std::sync::OnceLock<StubPitchValue_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubPitchValue_12_get() -> &'static i32 {
    &StubPitchValue_12.get_or_init(|| unsafe { __static_init_StubPitchValue_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubPitchValue_12_get_mut() -> &'static mut i32 {
    let cell = StubPitchValue_12.get_or_init(|| unsafe { __static_init_StubPitchValue_12() });
    &mut (*(cell as *const StubPitchValue_12_SyncCell<i32> as *mut StubPitchValue_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CreateCalls_13_SyncCell<T>(T);
impl<T> std::ops::Deref for CreateCalls_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CreateCalls_13_SyncCell<T> {}
unsafe impl<T> Send for CreateCalls_13_SyncCell<T> {}

unsafe fn __static_init_CreateCalls_13() -> CreateCalls_13_SyncCell<i32> {
    CreateCalls_13_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CreateCalls_13: std::sync::OnceLock<CreateCalls_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CreateCalls_13_get() -> &'static i32 {
    &CreateCalls_13.get_or_init(|| unsafe { __static_init_CreateCalls_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CreateCalls_13_get_mut() -> &'static mut i32 {
    let cell = CreateCalls_13.get_or_init(|| unsafe { __static_init_CreateCalls_13() });
    &mut (*(cell as *const CreateCalls_13_SyncCell<i32> as *mut CreateCalls_13_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CreateDescFlags_14_SyncCell<T>(T);
impl<T> std::ops::Deref for CreateDescFlags_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CreateDescFlags_14_SyncCell<T> {}
unsafe impl<T> Send for CreateDescFlags_14_SyncCell<T> {}

unsafe fn __static_init_CreateDescFlags_14() -> CreateDescFlags_14_SyncCell<u32> {
    CreateDescFlags_14_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static CreateDescFlags_14: std::sync::OnceLock<CreateDescFlags_14_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CreateDescFlags_14_get() -> &'static u32 {
    &CreateDescFlags_14.get_or_init(|| unsafe { __static_init_CreateDescFlags_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CreateDescFlags_14_get_mut() -> &'static mut u32 {
    let cell = CreateDescFlags_14.get_or_init(|| unsafe { __static_init_CreateDescFlags_14() });
    &mut (*(cell as *const CreateDescFlags_14_SyncCell<u32> as *mut CreateDescFlags_14_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CreateDescCaps_15_SyncCell<T>(T);
impl<T> std::ops::Deref for CreateDescCaps_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CreateDescCaps_15_SyncCell<T> {}
unsafe impl<T> Send for CreateDescCaps_15_SyncCell<T> {}

unsafe fn __static_init_CreateDescCaps_15() -> CreateDescCaps_15_SyncCell<u32> {
    CreateDescCaps_15_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static CreateDescCaps_15: std::sync::OnceLock<CreateDescCaps_15_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CreateDescCaps_15_get() -> &'static u32 {
    &CreateDescCaps_15.get_or_init(|| unsafe { __static_init_CreateDescCaps_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CreateDescCaps_15_get_mut() -> &'static mut u32 {
    let cell = CreateDescCaps_15.get_or_init(|| unsafe { __static_init_CreateDescCaps_15() });
    &mut (*(cell as *const CreateDescCaps_15_SyncCell<u32> as *mut CreateDescCaps_15_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CreateDescHeight_16_SyncCell<T>(T);
impl<T> std::ops::Deref for CreateDescHeight_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CreateDescHeight_16_SyncCell<T> {}
unsafe impl<T> Send for CreateDescHeight_16_SyncCell<T> {}

unsafe fn __static_init_CreateDescHeight_16() -> CreateDescHeight_16_SyncCell<u32> {
    CreateDescHeight_16_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static CreateDescHeight_16: std::sync::OnceLock<CreateDescHeight_16_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CreateDescHeight_16_get() -> &'static u32 {
    &CreateDescHeight_16.get_or_init(|| unsafe { __static_init_CreateDescHeight_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CreateDescHeight_16_get_mut() -> &'static mut u32 {
    let cell = CreateDescHeight_16.get_or_init(|| unsafe { __static_init_CreateDescHeight_16() });
    &mut (*(cell as *const CreateDescHeight_16_SyncCell<u32> as *mut CreateDescHeight_16_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CreateDescWidth_17_SyncCell<T>(T);
impl<T> std::ops::Deref for CreateDescWidth_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CreateDescWidth_17_SyncCell<T> {}
unsafe impl<T> Send for CreateDescWidth_17_SyncCell<T> {}

unsafe fn __static_init_CreateDescWidth_17() -> CreateDescWidth_17_SyncCell<u32> {
    CreateDescWidth_17_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static CreateDescWidth_17: std::sync::OnceLock<CreateDescWidth_17_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CreateDescWidth_17_get() -> &'static u32 {
    &CreateDescWidth_17.get_or_init(|| unsafe { __static_init_CreateDescWidth_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CreateDescWidth_17_get_mut() -> &'static mut u32 {
    let cell = CreateDescWidth_17.get_or_init(|| unsafe { __static_init_CreateDescWidth_17() });
    &mut (*(cell as *const CreateDescWidth_17_SyncCell<u32> as *mut CreateDescWidth_17_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CreateDescSize_18_SyncCell<T>(T);
impl<T> std::ops::Deref for CreateDescSize_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CreateDescSize_18_SyncCell<T> {}
unsafe impl<T> Send for CreateDescSize_18_SyncCell<T> {}

unsafe fn __static_init_CreateDescSize_18() -> CreateDescSize_18_SyncCell<u32> {
    CreateDescSize_18_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static CreateDescSize_18: std::sync::OnceLock<CreateDescSize_18_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CreateDescSize_18_get() -> &'static u32 {
    &CreateDescSize_18.get_or_init(|| unsafe { __static_init_CreateDescSize_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CreateDescSize_18_get_mut() -> &'static mut u32 {
    let cell = CreateDescSize_18.get_or_init(|| unsafe { __static_init_CreateDescSize_18() });
    &mut (*(cell as *const CreateDescSize_18_SyncCell<u32> as *mut CreateDescSize_18_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AddCalls_19_SyncCell<T>(T);
impl<T> std::ops::Deref for AddCalls_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AddCalls_19_SyncCell<T> {}
unsafe impl<T> Send for AddCalls_19_SyncCell<T> {}

unsafe fn __static_init_AddCalls_19() -> AddCalls_19_SyncCell<i32> {
    AddCalls_19_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static AddCalls_19: std::sync::OnceLock<AddCalls_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AddCalls_19_get() -> &'static i32 {
    &AddCalls_19.get_or_init(|| unsafe { __static_init_AddCalls_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AddCalls_19_get_mut() -> &'static mut i32 {
    let cell = AddCalls_19.get_or_init(|| unsafe { __static_init_AddCalls_19() });
    &mut (*(cell as *const AddCalls_19_SyncCell<i32> as *mut AddCalls_19_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemoveCalls_20_SyncCell<T>(T);
impl<T> std::ops::Deref for RemoveCalls_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RemoveCalls_20_SyncCell<T> {}
unsafe impl<T> Send for RemoveCalls_20_SyncCell<T> {}

unsafe fn __static_init_RemoveCalls_20() -> RemoveCalls_20_SyncCell<i32> {
    RemoveCalls_20_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RemoveCalls_20: std::sync::OnceLock<RemoveCalls_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemoveCalls_20_get() -> &'static i32 {
    &RemoveCalls_20.get_or_init(|| unsafe { __static_init_RemoveCalls_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemoveCalls_20_get_mut() -> &'static mut i32 {
    let cell = RemoveCalls_20.get_or_init(|| unsafe { __static_init_RemoveCalls_20() });
    &mut (*(cell as *const RemoveCalls_20_SyncCell<i32> as *mut RemoveCalls_20_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RestoreCalls_21_SyncCell<T>(T);
impl<T> std::ops::Deref for RestoreCalls_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RestoreCalls_21_SyncCell<T> {}
unsafe impl<T> Send for RestoreCalls_21_SyncCell<T> {}

unsafe fn __static_init_RestoreCalls_21() -> RestoreCalls_21_SyncCell<i32> {
    RestoreCalls_21_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RestoreCalls_21: std::sync::OnceLock<RestoreCalls_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RestoreCalls_21_get() -> &'static i32 {
    &RestoreCalls_21.get_or_init(|| unsafe { __static_init_RestoreCalls_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RestoreCalls_21_get_mut() -> &'static mut i32 {
    let cell = RestoreCalls_21.get_or_init(|| unsafe { __static_init_RestoreCalls_21() });
    &mut (*(cell as *const RestoreCalls_21_SyncCell<i32> as *mut RestoreCalls_21_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SurfaceLockCalls_22_SyncCell<T>(T);
impl<T> std::ops::Deref for SurfaceLockCalls_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SurfaceLockCalls_22_SyncCell<T> {}
unsafe impl<T> Send for SurfaceLockCalls_22_SyncCell<T> {}

unsafe fn __static_init_SurfaceLockCalls_22() -> SurfaceLockCalls_22_SyncCell<i32> {
    SurfaceLockCalls_22_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SurfaceLockCalls_22: std::sync::OnceLock<SurfaceLockCalls_22_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SurfaceLockCalls_22_get() -> &'static i32 {
    &SurfaceLockCalls_22.get_or_init(|| unsafe { __static_init_SurfaceLockCalls_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SurfaceLockCalls_22_get_mut() -> &'static mut i32 {
    let cell = SurfaceLockCalls_22.get_or_init(|| unsafe { __static_init_SurfaceLockCalls_22() });
    &mut (*(cell as *const SurfaceLockCalls_22_SyncCell<i32> as *mut SurfaceLockCalls_22_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SurfaceUnlockCalls_23_SyncCell<T>(T);
impl<T> std::ops::Deref for SurfaceUnlockCalls_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SurfaceUnlockCalls_23_SyncCell<T> {}
unsafe impl<T> Send for SurfaceUnlockCalls_23_SyncCell<T> {}

unsafe fn __static_init_SurfaceUnlockCalls_23() -> SurfaceUnlockCalls_23_SyncCell<i32> {
    SurfaceUnlockCalls_23_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SurfaceUnlockCalls_23: std::sync::OnceLock<SurfaceUnlockCalls_23_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SurfaceUnlockCalls_23_get() -> &'static i32 {
    &SurfaceUnlockCalls_23.get_or_init(|| unsafe { __static_init_SurfaceUnlockCalls_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SurfaceUnlockCalls_23_get_mut() -> &'static mut i32 {
    let cell = SurfaceUnlockCalls_23.get_or_init(|| unsafe { __static_init_SurfaceUnlockCalls_23() });
    &mut (*(cell as *const SurfaceUnlockCalls_23_SyncCell<i32> as *mut SurfaceUnlockCalls_23_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BltCalls_24_SyncCell<T>(T);
impl<T> std::ops::Deref for BltCalls_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BltCalls_24_SyncCell<T> {}
unsafe impl<T> Send for BltCalls_24_SyncCell<T> {}

unsafe fn __static_init_BltCalls_24() -> BltCalls_24_SyncCell<i32> {
    BltCalls_24_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BltCalls_24: std::sync::OnceLock<BltCalls_24_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BltCalls_24_get() -> &'static i32 {
    &BltCalls_24.get_or_init(|| unsafe { __static_init_BltCalls_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BltCalls_24_get_mut() -> &'static mut i32 {
    let cell = BltCalls_24.get_or_init(|| unsafe { __static_init_BltCalls_24() });
    &mut (*(cell as *const BltCalls_24_SyncCell<i32> as *mut BltCalls_24_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BltFlags_25_SyncCell<T>(T);
impl<T> std::ops::Deref for BltFlags_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BltFlags_25_SyncCell<T> {}
unsafe impl<T> Send for BltFlags_25_SyncCell<T> {}

unsafe fn __static_init_BltFlags_25() -> BltFlags_25_SyncCell<u32> {
    BltFlags_25_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static BltFlags_25: std::sync::OnceLock<BltFlags_25_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BltFlags_25_get() -> &'static u32 {
    &BltFlags_25.get_or_init(|| unsafe { __static_init_BltFlags_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BltFlags_25_get_mut() -> &'static mut u32 {
    let cell = BltFlags_25.get_or_init(|| unsafe { __static_init_BltFlags_25() });
    &mut (*(cell as *const BltFlags_25_SyncCell<u32> as *mut BltFlags_25_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BltDestLeft_26_SyncCell<T>(T);
impl<T> std::ops::Deref for BltDestLeft_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BltDestLeft_26_SyncCell<T> {}
unsafe impl<T> Send for BltDestLeft_26_SyncCell<T> {}

unsafe fn __static_init_BltDestLeft_26() -> BltDestLeft_26_SyncCell<i32> {
    BltDestLeft_26_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BltDestLeft_26: std::sync::OnceLock<BltDestLeft_26_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BltDestLeft_26_get() -> &'static i32 {
    &BltDestLeft_26.get_or_init(|| unsafe { __static_init_BltDestLeft_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BltDestLeft_26_get_mut() -> &'static mut i32 {
    let cell = BltDestLeft_26.get_or_init(|| unsafe { __static_init_BltDestLeft_26() });
    &mut (*(cell as *const BltDestLeft_26_SyncCell<i32> as *mut BltDestLeft_26_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BltDestTop_27_SyncCell<T>(T);
impl<T> std::ops::Deref for BltDestTop_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BltDestTop_27_SyncCell<T> {}
unsafe impl<T> Send for BltDestTop_27_SyncCell<T> {}

unsafe fn __static_init_BltDestTop_27() -> BltDestTop_27_SyncCell<i32> {
    BltDestTop_27_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BltDestTop_27: std::sync::OnceLock<BltDestTop_27_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BltDestTop_27_get() -> &'static i32 {
    &BltDestTop_27.get_or_init(|| unsafe { __static_init_BltDestTop_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BltDestTop_27_get_mut() -> &'static mut i32 {
    let cell = BltDestTop_27.get_or_init(|| unsafe { __static_init_BltDestTop_27() });
    &mut (*(cell as *const BltDestTop_27_SyncCell<i32> as *mut BltDestTop_27_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BltDestRight_28_SyncCell<T>(T);
impl<T> std::ops::Deref for BltDestRight_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BltDestRight_28_SyncCell<T> {}
unsafe impl<T> Send for BltDestRight_28_SyncCell<T> {}

unsafe fn __static_init_BltDestRight_28() -> BltDestRight_28_SyncCell<i32> {
    BltDestRight_28_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BltDestRight_28: std::sync::OnceLock<BltDestRight_28_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BltDestRight_28_get() -> &'static i32 {
    &BltDestRight_28.get_or_init(|| unsafe { __static_init_BltDestRight_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BltDestRight_28_get_mut() -> &'static mut i32 {
    let cell = BltDestRight_28.get_or_init(|| unsafe { __static_init_BltDestRight_28() });
    &mut (*(cell as *const BltDestRight_28_SyncCell<i32> as *mut BltDestRight_28_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BltDestBottom_29_SyncCell<T>(T);
impl<T> std::ops::Deref for BltDestBottom_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BltDestBottom_29_SyncCell<T> {}
unsafe impl<T> Send for BltDestBottom_29_SyncCell<T> {}

unsafe fn __static_init_BltDestBottom_29() -> BltDestBottom_29_SyncCell<i32> {
    BltDestBottom_29_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BltDestBottom_29: std::sync::OnceLock<BltDestBottom_29_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BltDestBottom_29_get() -> &'static i32 {
    &BltDestBottom_29.get_or_init(|| unsafe { __static_init_BltDestBottom_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BltDestBottom_29_get_mut() -> &'static mut i32 {
    let cell = BltDestBottom_29.get_or_init(|| unsafe { __static_init_BltDestBottom_29() });
    &mut (*(cell as *const BltDestBottom_29_SyncCell<i32> as *mut BltDestBottom_29_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BltSrcLeft_30_SyncCell<T>(T);
impl<T> std::ops::Deref for BltSrcLeft_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BltSrcLeft_30_SyncCell<T> {}
unsafe impl<T> Send for BltSrcLeft_30_SyncCell<T> {}

unsafe fn __static_init_BltSrcLeft_30() -> BltSrcLeft_30_SyncCell<i32> {
    BltSrcLeft_30_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BltSrcLeft_30: std::sync::OnceLock<BltSrcLeft_30_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BltSrcLeft_30_get() -> &'static i32 {
    &BltSrcLeft_30.get_or_init(|| unsafe { __static_init_BltSrcLeft_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BltSrcLeft_30_get_mut() -> &'static mut i32 {
    let cell = BltSrcLeft_30.get_or_init(|| unsafe { __static_init_BltSrcLeft_30() });
    &mut (*(cell as *const BltSrcLeft_30_SyncCell<i32> as *mut BltSrcLeft_30_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BltSrcTop_31_SyncCell<T>(T);
impl<T> std::ops::Deref for BltSrcTop_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BltSrcTop_31_SyncCell<T> {}
unsafe impl<T> Send for BltSrcTop_31_SyncCell<T> {}

unsafe fn __static_init_BltSrcTop_31() -> BltSrcTop_31_SyncCell<i32> {
    BltSrcTop_31_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BltSrcTop_31: std::sync::OnceLock<BltSrcTop_31_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BltSrcTop_31_get() -> &'static i32 {
    &BltSrcTop_31.get_or_init(|| unsafe { __static_init_BltSrcTop_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BltSrcTop_31_get_mut() -> &'static mut i32 {
    let cell = BltSrcTop_31.get_or_init(|| unsafe { __static_init_BltSrcTop_31() });
    &mut (*(cell as *const BltSrcTop_31_SyncCell<i32> as *mut BltSrcTop_31_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BltSrcRight_32_SyncCell<T>(T);
impl<T> std::ops::Deref for BltSrcRight_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BltSrcRight_32_SyncCell<T> {}
unsafe impl<T> Send for BltSrcRight_32_SyncCell<T> {}

unsafe fn __static_init_BltSrcRight_32() -> BltSrcRight_32_SyncCell<i32> {
    BltSrcRight_32_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BltSrcRight_32: std::sync::OnceLock<BltSrcRight_32_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BltSrcRight_32_get() -> &'static i32 {
    &BltSrcRight_32.get_or_init(|| unsafe { __static_init_BltSrcRight_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BltSrcRight_32_get_mut() -> &'static mut i32 {
    let cell = BltSrcRight_32.get_or_init(|| unsafe { __static_init_BltSrcRight_32() });
    &mut (*(cell as *const BltSrcRight_32_SyncCell<i32> as *mut BltSrcRight_32_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BltSrcBottom_33_SyncCell<T>(T);
impl<T> std::ops::Deref for BltSrcBottom_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BltSrcBottom_33_SyncCell<T> {}
unsafe impl<T> Send for BltSrcBottom_33_SyncCell<T> {}

unsafe fn __static_init_BltSrcBottom_33() -> BltSrcBottom_33_SyncCell<i32> {
    BltSrcBottom_33_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BltSrcBottom_33: std::sync::OnceLock<BltSrcBottom_33_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BltSrcBottom_33_get() -> &'static i32 {
    &BltSrcBottom_33.get_or_init(|| unsafe { __static_init_BltSrcBottom_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BltSrcBottom_33_get_mut() -> &'static mut i32 {
    let cell = BltSrcBottom_33.get_or_init(|| unsafe { __static_init_BltSrcBottom_33() });
    &mut (*(cell as *const BltSrcBottom_33_SyncCell<i32> as *mut BltSrcBottom_33_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ReleaseCalls_34_SyncCell<T>(T);
impl<T> std::ops::Deref for ReleaseCalls_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ReleaseCalls_34_SyncCell<T> {}
unsafe impl<T> Send for ReleaseCalls_34_SyncCell<T> {}

unsafe fn __static_init_ReleaseCalls_34() -> ReleaseCalls_34_SyncCell<i32> {
    ReleaseCalls_34_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static ReleaseCalls_34: std::sync::OnceLock<ReleaseCalls_34_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ReleaseCalls_34_get() -> &'static i32 {
    &ReleaseCalls_34.get_or_init(|| unsafe { __static_init_ReleaseCalls_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ReleaseCalls_34_get_mut() -> &'static mut i32 {
    let cell = ReleaseCalls_34.get_or_init(|| unsafe { __static_init_ReleaseCalls_34() });
    &mut (*(cell as *const ReleaseCalls_34_SyncCell<i32> as *mut ReleaseCalls_34_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AttachSurfaceCalls_35_SyncCell<T>(T);
impl<T> std::ops::Deref for AttachSurfaceCalls_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AttachSurfaceCalls_35_SyncCell<T> {}
unsafe impl<T> Send for AttachSurfaceCalls_35_SyncCell<T> {}

unsafe fn __static_init_AttachSurfaceCalls_35() -> AttachSurfaceCalls_35_SyncCell<i32> {
    AttachSurfaceCalls_35_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static AttachSurfaceCalls_35: std::sync::OnceLock<AttachSurfaceCalls_35_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AttachSurfaceCalls_35_get() -> &'static i32 {
    &AttachSurfaceCalls_35.get_or_init(|| unsafe { __static_init_AttachSurfaceCalls_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AttachSurfaceCalls_35_get_mut() -> &'static mut i32 {
    let cell = AttachSurfaceCalls_35.get_or_init(|| unsafe { __static_init_AttachSurfaceCalls_35() });
    &mut (*(cell as *const AttachSurfaceCalls_35_SyncCell<i32> as *mut AttachSurfaceCalls_35_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BlockCalls_36_SyncCell<T>(T);
impl<T> std::ops::Deref for BlockCalls_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BlockCalls_36_SyncCell<T> {}
unsafe impl<T> Send for BlockCalls_36_SyncCell<T> {}

unsafe fn __static_init_BlockCalls_36() -> BlockCalls_36_SyncCell<i32> {
    BlockCalls_36_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BlockCalls_36: std::sync::OnceLock<BlockCalls_36_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlockCalls_36_get() -> &'static i32 {
    &BlockCalls_36.get_or_init(|| unsafe { __static_init_BlockCalls_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlockCalls_36_get_mut() -> &'static mut i32 {
    let cell = BlockCalls_36.get_or_init(|| unsafe { __static_init_BlockCalls_36() });
    &mut (*(cell as *const BlockCalls_36_SyncCell<i32> as *mut BlockCalls_36_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnblockCalls_37_SyncCell<T>(T);
impl<T> std::ops::Deref for UnblockCalls_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnblockCalls_37_SyncCell<T> {}
unsafe impl<T> Send for UnblockCalls_37_SyncCell<T> {}

unsafe fn __static_init_UnblockCalls_37() -> UnblockCalls_37_SyncCell<i32> {
    UnblockCalls_37_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static UnblockCalls_37: std::sync::OnceLock<UnblockCalls_37_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnblockCalls_37_get() -> &'static i32 {
    &UnblockCalls_37.get_or_init(|| unsafe { __static_init_UnblockCalls_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnblockCalls_37_get_mut() -> &'static mut i32 {
    let cell = UnblockCalls_37.get_or_init(|| unsafe { __static_init_UnblockCalls_37() });
    &mut (*(cell as *const UnblockCalls_37_SyncCell<i32> as *mut UnblockCalls_37_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DirectDrawObject_0_SyncCell<T>(T);
impl<T> std::ops::Deref for DirectDrawObject_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DirectDrawObject_0_SyncCell<T> {}
unsafe impl<T> Send for DirectDrawObject_0_SyncCell<T> {}

unsafe fn __static_init_DirectDrawObject_0() -> DirectDrawObject_0_SyncCell<*mut DirectDrawStub> {
    DirectDrawObject_0_SyncCell(unsafe {
        (&raw mut (*StubDD_7_get_mut()) as *mut DirectDrawStub)

    })
}

/// The static, initialised exactly once.
pub static DirectDrawObject_0: std::sync::OnceLock<DirectDrawObject_0_SyncCell<*mut DirectDrawStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DirectDrawObject_0_get() -> &'static *mut DirectDrawStub {
    &DirectDrawObject_0.get_or_init(|| unsafe { __static_init_DirectDrawObject_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DirectDrawObject_0_get_mut() -> &'static mut *mut DirectDrawStub {
    let cell = DirectDrawObject_0.get_or_init(|| unsafe { __static_init_DirectDrawObject_0() });
    &mut (*(cell as *const DirectDrawObject_0_SyncCell<*mut DirectDrawStub> as *mut DirectDrawObject_0_SyncCell<*mut DirectDrawStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PaletteSurface_1_SyncCell<T>(T);
impl<T> std::ops::Deref for PaletteSurface_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PaletteSurface_1_SyncCell<T> {}
unsafe impl<T> Send for PaletteSurface_1_SyncCell<T> {}

unsafe fn __static_init_PaletteSurface_1() -> PaletteSurface_1_SyncCell<*mut DirectDrawSurfaceStub> {
    PaletteSurface_1_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static PaletteSurface_1: std::sync::OnceLock<PaletteSurface_1_SyncCell<*mut DirectDrawSurfaceStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PaletteSurface_1_get() -> &'static *mut DirectDrawSurfaceStub {
    &PaletteSurface_1.get_or_init(|| unsafe { __static_init_PaletteSurface_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PaletteSurface_1_get_mut() -> &'static mut *mut DirectDrawSurfaceStub {
    let cell = PaletteSurface_1.get_or_init(|| unsafe { __static_init_PaletteSurface_1() });
    &mut (*(cell as *const PaletteSurface_1_SyncCell<*mut DirectDrawSurfaceStub> as *mut PaletteSurface_1_SyncCell<*mut DirectDrawSurfaceStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Gbuffer_Focus_Loss_Function_3_SyncCell<T>(T);
impl<T> std::ops::Deref for Gbuffer_Focus_Loss_Function_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Gbuffer_Focus_Loss_Function_3_SyncCell<T> {}
unsafe impl<T> Send for Gbuffer_Focus_Loss_Function_3_SyncCell<T> {}

unsafe fn __static_init_Gbuffer_Focus_Loss_Function_3() -> Gbuffer_Focus_Loss_Function_3_SyncCell<Option<
unsafe fn()>> {
    Gbuffer_Focus_Loss_Function_3_SyncCell(unsafe {  None
    })
}

/// The static, initialised exactly once.
pub static Gbuffer_Focus_Loss_Function_3: std::sync::OnceLock<Gbuffer_Focus_Loss_Function_3_SyncCell<Option<
unsafe fn()>>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Gbuffer_Focus_Loss_Function_3_get() -> &'static Option<
unsafe fn()> {
    &Gbuffer_Focus_Loss_Function_3.get_or_init(|| unsafe { __static_init_Gbuffer_Focus_Loss_Function_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Gbuffer_Focus_Loss_Function_3_get_mut() -> &'static mut Option<
unsafe fn()> {
    let cell = Gbuffer_Focus_Loss_Function_3.get_or_init(|| unsafe { __static_init_Gbuffer_Focus_Loss_Function_3() });
    &mut (*(cell as *const Gbuffer_Focus_Loss_Function_3_SyncCell<Option<
unsafe fn()>> as *mut Gbuffer_Focus_Loss_Function_3_SyncCell<Option<
unsafe fn()>>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameInFocus_4_SyncCell<T>(T);
impl<T> std::ops::Deref for GameInFocus_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameInFocus_4_SyncCell<T> {}
unsafe impl<T> Send for GameInFocus_4_SyncCell<T> {}

unsafe fn __static_init_GameInFocus_4() -> GameInFocus_4_SyncCell<bool> {
    GameInFocus_4_SyncCell(unsafe {  true
    })
}

/// The static, initialised exactly once.
pub static GameInFocus_4: std::sync::OnceLock<GameInFocus_4_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameInFocus_4_get() -> &'static bool {
    &GameInFocus_4.get_or_init(|| unsafe { __static_init_GameInFocus_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameInFocus_4_get_mut() -> &'static mut bool {
    let cell = GameInFocus_4.get_or_init(|| unsafe { __static_init_GameInFocus_4() });
    &mut (*(cell as *const GameInFocus_4_SyncCell<bool> as *mut GameInFocus_4_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_5_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_5_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_5_SyncCell<T> {}

unsafe fn __static_init_LogicPage_5() -> LogicPage_5_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_5_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static LogicPage_5: std::sync::OnceLock<LogicPage_5_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_5_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_5.get_or_init(|| unsafe { __static_init_LogicPage_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_5_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_5.get_or_init(|| unsafe { __static_init_LogicPage_5() });
    &mut (*(cell as *const LogicPage_5_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_5_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllSurfaces_2_SyncCell<T>(T);
impl<T> std::ops::Deref for AllSurfaces_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllSurfaces_2_SyncCell<T> {}
unsafe impl<T> Send for AllSurfaces_2_SyncCell<T> {}

unsafe fn __static_init_AllSurfaces_2() -> AllSurfaces_2_SyncCell<SurfaceMonitorClass> {
    AllSurfaces_2_SyncCell(unsafe {
        {
            let mut __v: SurfaceMonitorClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static AllSurfaces_2: std::sync::OnceLock<AllSurfaces_2_SyncCell<SurfaceMonitorClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_2_get() -> &'static SurfaceMonitorClass {
    &AllSurfaces_2.get_or_init(|| unsafe { __static_init_AllSurfaces_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_2_get_mut() -> &'static mut SurfaceMonitorClass {
    let cell = AllSurfaces_2.get_or_init(|| unsafe { __static_init_AllSurfaces_2() });
    &mut (*(cell as *const AllSurfaces_2_SyncCell<SurfaceMonitorClass> as *mut AllSurfaces_2_SyncCell<SurfaceMonitorClass>)).0
}
impl DirectDrawSurfaceStub {
pub unsafe fn Lock(
        this: *mut Self,
        mut reserved1: *mut c_void,
        mut desc: *mut DDSURFACEDESC,
        mut flags: u64,
        mut reserved2: *mut c_void,
    ) -> i32 {
        (*SurfaceLockCalls_22_get_mut()).postfix_inc();
        if ((*StubLockResult_8_get_mut()) == (0))
            && (!(desc).is_null())
        {
            (*desc).lpSurface = (*StubSurfacePtr_11_get_mut());
            (*desc).lPitch =
                ((*StubPitchValue_12_get_mut()) as i64);
        }
        return ((*StubLockResult_8_get_mut()) as i32);
    }
pub unsafe fn Unlock(this: *mut Self, mut reserved: *mut c_void) -> i32 {
        (*SurfaceUnlockCalls_23_get_mut()).postfix_inc();
        return ((*StubUnlockResult_9_get_mut()) as i32);
    }
pub unsafe fn Blt(
        this: *mut Self,
        mut dest_rect: *mut tagRECT,
        mut src_surface: *mut DirectDrawSurfaceStub,
        mut src_rect: *mut tagRECT,
        mut flags: u64,
        mut reserved: *mut c_void,
    ) -> i32 {
        (*BltCalls_24_get_mut()).postfix_inc();
        (*BltFlags_25_get_mut()) = (flags as u32);
        if !(dest_rect).is_null() {
            (*BltDestLeft_26_get_mut()) =
                ((*dest_rect).left as i32);
            (*BltDestTop_27_get_mut()) =
                ((*dest_rect).top as i32);
            (*BltDestRight_28_get_mut()) =
                ((*dest_rect).right as i32);
            (*BltDestBottom_29_get_mut()) =
                ((*dest_rect).bottom as i32);
        }
        if !(src_rect).is_null() {
            (*BltSrcLeft_30_get_mut()) =
                ((*src_rect).left as i32);
            (*BltSrcTop_31_get_mut()) =
                ((*src_rect).top as i32);
            (*BltSrcRight_32_get_mut()) =
                ((*src_rect).right as i32);
            (*BltSrcBottom_33_get_mut()) =
                ((*src_rect).bottom as i32);
        }
        return ((*StubBltResult_10_get_mut()) as i32);
    }
pub unsafe fn AddAttachedSurface(
        this: *mut Self,
        mut surface: *mut DirectDrawSurfaceStub,
    ) -> i32 {
        (*AttachSurfaceCalls_35_get_mut()).postfix_inc();
        return (0);
    }
pub unsafe fn Release(this: *mut Self) {
        (*ReleaseCalls_34_get_mut()).postfix_inc();
    }
}

impl DirectDrawStub {
    pub unsafe fn CreateSurface(
        this: *mut Self,
        mut desc: *mut DDSURFACEDESC,
        mut surface: *mut *mut DirectDrawSurfaceStub,
        mut outer: *mut c_void,
    ) -> i32 {
        (*CreateCalls_13_get_mut()).postfix_inc();
        if !(desc).is_null() {
            (*CreateDescSize_18_get_mut()) =
                ((*desc).dwSize as u32);
            (*CreateDescFlags_14_get_mut()) =
                ((*desc).dwFlags as u32);
            (*CreateDescCaps_15_get_mut()) =
                ((*desc).ddsCaps.dwCaps as u32);
            (*CreateDescHeight_16_get_mut()) =
                ((*desc).dwHeight as u32);
            (*CreateDescWidth_17_get_mut()) =
                ((*desc).dwWidth as u32);
        }
        if !(surface).is_null() {
            (*surface) = (&raw mut (*StubSurface_6_get_mut())
                as *mut DirectDrawSurfaceStub);
        }
        return (0);
    }
}
impl SurfaceMonitorClass {
pub unsafe fn Add_DD_Surface(this: *mut Self, mut surface: *mut DirectDrawSurfaceStub) {
        (*AddCalls_19_get_mut()).postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    if !(!((*this).Surface[(i) as usize]).is_null()) {
                        (*this).Surface[(i) as usize] = surface;
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Remove_DD_Surface(this: *mut Self, mut surface: *mut DirectDrawSurfaceStub) {
        (*RemoveCalls_20_get_mut()).postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    if (((*this).Surface[(i) as usize]) == (surface)) {
                        (*this).Surface[(i) as usize] = std::ptr::null_mut();
                    }
                }
                i.postfix_inc();
            }
        }
    }
pub unsafe fn Got_Surface_Already(
        this: *mut Self,
        mut surface: *mut DirectDrawSurfaceStub,
    ) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    if (((*this).Surface[(i) as usize]) == (surface)) {
                        return (1);
                    }
                }
                i.postfix_inc();
            }
        }
        return (0);
    }
pub unsafe fn Restore_Surfaces(this: *mut Self) {
        (*RestoreCalls_21_get_mut()).postfix_inc();
    }
pub unsafe fn Set_Surface_Focus(this: *mut Self, mut in_focus: i32) {
        (*this).InFocus = in_focus;
    }
pub unsafe fn Release(this: *mut Self) {}
}

pub unsafe fn Block_Mouse(mut buffer: *mut GraphicBufferClass) {
    (*BlockCalls_36_get_mut()).postfix_inc();
}
pub unsafe fn Unblock_Mouse(mut buffer: *mut GraphicBufferClass) {
    (*UnblockCalls_37_get_mut()).postfix_inc();
}
pub unsafe fn CNC_GBUFFER_W32_TD_Reset() {
    (*StubLockResult_8_get_mut()) = 0;
    (*StubUnlockResult_9_get_mut()) = 0;
    (*StubBltResult_10_get_mut()) = 0;
    (*StubSurfacePtr_11_get_mut()) = std::ptr::null_mut();
    (*StubPitchValue_12_get_mut()) = 0;
    (*CreateCalls_13_get_mut()) = 0;
    (*CreateDescFlags_14_get_mut()) = 0_u32;
    (*CreateDescCaps_15_get_mut()) = 0_u32;
    (*CreateDescHeight_16_get_mut()) = 0_u32;
    (*CreateDescWidth_17_get_mut()) = 0_u32;
    (*CreateDescSize_18_get_mut()) = 0_u32;
    (*AddCalls_19_get_mut()) = 0;
    (*RemoveCalls_20_get_mut()) = 0;
    (*RestoreCalls_21_get_mut()) = 0;
    (*SurfaceLockCalls_22_get_mut()) = 0;
    (*SurfaceUnlockCalls_23_get_mut()) = 0;
    (*BltCalls_24_get_mut()) = 0;
    (*BltFlags_25_get_mut()) = 0_u32;
    (*BltDestLeft_26_get_mut()) = {
        (*BltDestTop_27_get_mut()) = {
            (*BltDestRight_28_get_mut()) = {
                (*BltDestBottom_29_get_mut()) = 0;
                (*BltDestBottom_29_get_mut())
            };
            (*BltDestRight_28_get_mut())
        };
        (*BltDestTop_27_get_mut())
    };
    (*BltSrcLeft_30_get_mut()) = {
        (*BltSrcTop_31_get_mut()) = {
            (*BltSrcRight_32_get_mut()) = {
                (*BltSrcBottom_33_get_mut()) = 0;
                (*BltSrcBottom_33_get_mut())
            };
            (*BltSrcRight_32_get_mut())
        };
        (*BltSrcTop_31_get_mut())
    };
    (*ReleaseCalls_34_get_mut()) = 0;
    (*AttachSurfaceCalls_35_get_mut()) = 0;
    (*BlockCalls_36_get_mut()) = 0;
    (*UnblockCalls_37_get_mut()) = 0;
    (*PaletteSurface_1_get_mut()) = std::ptr::null_mut();
    (*Gbuffer_Focus_Loss_Function_3_get_mut()) = None;
    (*GameInFocus_4_get_mut()) = true;
    (*LogicPage_5_get_mut()) = std::ptr::null_mut();
    (*DirectDrawObject_0_get_mut()) =
        (&raw mut (*StubDD_7_get_mut())
            as *mut DirectDrawStub);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (20)) {
            'for_body: {
                (*AllSurfaces_2_get_mut()).Surface
                    [(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn CNC_GBUFFER_W32_TD_SetGameInFocus(mut value: i32) {
    (*GameInFocus_4_get_mut()) = ((value) != (0));
}
pub unsafe fn CNC_GBUFFER_W32_TD_SetLockResult(mut value: i32) {
    (*StubLockResult_8_get_mut()) = value;
}
pub unsafe fn CNC_GBUFFER_W32_TD_SetUnlockResult(mut value: i32) {
    (*StubUnlockResult_9_get_mut()) = value;
}
pub unsafe fn CNC_GBUFFER_W32_TD_SetBltResult(mut value: i32) {
    (*StubBltResult_10_get_mut()) = value;
}
pub unsafe fn CNC_GBUFFER_W32_TD_SetSurfacePtr(mut ptr: *mut c_void) {
    (*StubSurfacePtr_11_get_mut()) = ptr;
}
pub unsafe fn CNC_GBUFFER_W32_TD_SetPitch(mut value: i32) {
    (*StubPitchValue_12_get_mut()) = value;
}
pub unsafe fn CNC_GBUFFER_W32_TD_CreateCalls() -> i32 {
    return (*CreateCalls_13_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_AddCalls() -> i32 {
    return (*AddCalls_19_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_RemoveCalls() -> i32 {
    return (*RemoveCalls_20_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_RestoreCalls() -> i32 {
    return (*RestoreCalls_21_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_SurfaceLockCalls() -> i32 {
    return (*SurfaceLockCalls_22_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_SurfaceUnlockCalls() -> i32 {
    return (*SurfaceUnlockCalls_23_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltCalls() -> i32 {
    return (*BltCalls_24_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltFlags() -> u32 {
    return (*BltFlags_25_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltDestLeft() -> i32 {
    return (*BltDestLeft_26_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltDestTop() -> i32 {
    return (*BltDestTop_27_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltDestRight() -> i32 {
    return (*BltDestRight_28_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltDestBottom() -> i32 {
    return (*BltDestBottom_29_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltSrcLeft() -> i32 {
    return (*BltSrcLeft_30_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltSrcTop() -> i32 {
    return (*BltSrcTop_31_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltSrcRight() -> i32 {
    return (*BltSrcRight_32_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltSrcBottom() -> i32 {
    return (*BltSrcBottom_33_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_ReleaseCalls() -> i32 {
    return (*ReleaseCalls_34_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_AttachSurfaceCalls() -> i32 {
    return (*AttachSurfaceCalls_35_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_BlockCalls() -> i32 {
    return (*BlockCalls_36_get_mut());
}
pub unsafe fn CNC_GBUFFER_W32_TD_UnblockCalls() -> i32 {
    return (*UnblockCalls_37_get_mut());
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TotalLocks_67_SyncCell<T>(T);
impl<T> std::ops::Deref for TotalLocks_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TotalLocks_67_SyncCell<T> {}
unsafe impl<T> Send for TotalLocks_67_SyncCell<T> {}

unsafe fn __static_init_TotalLocks_67() -> TotalLocks_67_SyncCell<i32> {
    TotalLocks_67_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static TotalLocks_67: std::sync::OnceLock<TotalLocks_67_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TotalLocks_67_get() -> &'static i32 {
    &TotalLocks_67.get_or_init(|| unsafe { __static_init_TotalLocks_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TotalLocks_67_get_mut() -> &'static mut i32 {
    let cell = TotalLocks_67.get_or_init(|| unsafe { __static_init_TotalLocks_67() });
    &mut (*(cell as *const TotalLocks_67_SyncCell<i32> as *mut TotalLocks_67_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllowHardwareBlitFills_68_SyncCell<T>(T);
impl<T> std::ops::Deref for AllowHardwareBlitFills_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllowHardwareBlitFills_68_SyncCell<T> {}
unsafe impl<T> Send for AllowHardwareBlitFills_68_SyncCell<T> {}

unsafe fn __static_init_AllowHardwareBlitFills_68() -> AllowHardwareBlitFills_68_SyncCell<i32> {
    AllowHardwareBlitFills_68_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static AllowHardwareBlitFills_68: std::sync::OnceLock<AllowHardwareBlitFills_68_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllowHardwareBlitFills_68_get() -> &'static i32 {
    &AllowHardwareBlitFills_68.get_or_init(|| unsafe { __static_init_AllowHardwareBlitFills_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllowHardwareBlitFills_68_get_mut() -> &'static mut i32 {
    let cell = AllowHardwareBlitFills_68.get_or_init(|| unsafe { __static_init_AllowHardwareBlitFills_68() });
    &mut (*(cell as *const AllowHardwareBlitFills_68_SyncCell<i32> as *mut AllowHardwareBlitFills_68_SyncCell<i32>)).0
}

pub unsafe fn Set_Logic_Page_Ptr(mut ptr: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    let mut old: *mut GraphicViewPortClass =
        (*LogicPage_5_get_mut());
    (*LogicPage_5_get_mut()) = ptr;
    return (old);
}
pub unsafe fn Set_Logic_Page_Ref(ptr: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    let mut old: *mut GraphicViewPortClass =
        (*LogicPage_5_get_mut());
    (*LogicPage_5_get_mut()) = (ptr);
    return (old);
}

pub unsafe fn __cpp2rust_init_globals() {
    *StubSurface_6_get();
    *StubDD_7_get();
    *StubLockResult_8_get();
    *StubUnlockResult_9_get();
    *StubBltResult_10_get();
    *StubSurfacePtr_11_get();
    *StubPitchValue_12_get();
    *CreateCalls_13_get();
    *CreateDescFlags_14_get();
    *CreateDescCaps_15_get();
    *CreateDescHeight_16_get();
    *CreateDescWidth_17_get();
    *CreateDescSize_18_get();
    *AddCalls_19_get();
    *RemoveCalls_20_get();
    *RestoreCalls_21_get();
    *SurfaceLockCalls_22_get();
    *SurfaceUnlockCalls_23_get();
    *BltCalls_24_get();
    *BltFlags_25_get();
    *BltDestLeft_26_get();
    *BltDestTop_27_get();
    *BltDestRight_28_get();
    *BltDestBottom_29_get();
    *BltSrcLeft_30_get();
    *BltSrcTop_31_get();
    *BltSrcRight_32_get();
    *BltSrcBottom_33_get();
    *ReleaseCalls_34_get();
    *AttachSurfaceCalls_35_get();
    *BlockCalls_36_get();
    *UnblockCalls_37_get();
    *DirectDrawObject_0_get();
    *PaletteSurface_1_get();
    *Gbuffer_Focus_Loss_Function_3_get();
    *GameInFocus_4_get();
    *LogicPage_5_get();
    *AllSurfaces_2_get();
    *TotalLocks_67_get();
    *AllowHardwareBlitFills_68_get();
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagRECT {
    pub left: i64,
    pub top: i64,
    pub right: i64,
    pub bottom: i64,
}

impl GraphicViewPortClass {
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).Offset = 0;
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).XAdd = 0;
        (*this).XPos = 0;
        (*this).YPos = 0;
        (*this).Pitch = 0;
        (*this).GraphicBuff = std::ptr::null_mut();
        (*this).IsDirectDraw = 0;
        (*this).LockCount = 0;
    }
    pub unsafe fn destroy_vp(this: *mut Self) {
        (*this).Offset = 0;
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).XAdd = 0;
        (*this).XPos = 0;
        (*this).YPos = 0;
        (*this).Pitch = 0;
        (*this).IsDirectDraw = 0;
        (*this).LockCount = 0;
        (*this).GraphicBuff = std::ptr::null_mut();
    }
}
impl BufferClass {
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).Buffer = std::ptr::null_mut();
        (*this).Size = 0;
        (*this).Allocated = 0;
    }
    pub unsafe fn destroy_buffer(this: *mut Self) {
        if ((*this).Allocated != 0) && !((*this).Buffer).is_null() {
            drop(::std::vec::Vec::from_raw_parts(
                (*this).Buffer as *mut u8,
                (*this).Size as usize,
                (*this).Size as usize,
            ));
        }
    }
}
impl GraphicBufferClass {
    pub unsafe fn construct_0(this: *mut Self) {
        GraphicViewPortClass::construct_0(this as *mut GraphicViewPortClass);
        BufferClass::construct_0((this as *mut u8).add(56) as *mut BufferClass);
        (*this).GraphicBuff = this;
        (*this).VideoSurfacePtr = std::ptr::null_mut();
        (*this).VideoSurfaceDescription = DDSURFACEDESC::default();
    }
    pub unsafe fn destroy_gb(this: *mut Self) {
        GraphicBufferClass::Un_Init(this);
        GraphicViewPortClass::destroy_vp(this as *mut GraphicViewPortClass);
        BufferClass::destroy_buffer((this as *mut u8).add(56) as *mut BufferClass);
    }
}
