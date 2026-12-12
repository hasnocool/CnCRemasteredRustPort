use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {
    pub Offset: i32,
    pub Width: i32,
    pub Height: i32,
    pub XAdd: i32,
    pub XPos: i32,
    pub YPos: i32,
    pub Pitch: i32,
    pub GraphicBuff: *mut GraphicBufferClass,
    pub IsDirectDraw: i32,
    pub LockCount: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct IControl_Type {
    pub Width: i16,
    pub Height: i16,
    pub Count: i16,
    pub Allocated: i16,
    pub MapWidth: i16,
    pub MapHeight: i16,
    pub Size: i32,
    pub Icons: i32,
    pub Palettes: i32,
    pub Remaps: i32,
    pub TransFlag: i32,
    pub ColorMap: i32,
    pub Map: i32,
}
#[repr(C)]
#[derive(Clone)]
pub struct IconCacheClass {
    pub TimesDrawn: i32,
    pub TimesFailed: i32,
    CacheSurface: *mut c_void,
    IsCached: i32,
    SurfaceLost: i32,
    DrawFrequency: i32,
    IconSource: *mut c_void,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tIconSetType {
    pub IconSetPtr: *mut c_void,
    pub IconListOffset: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CachedIcons_2_SyncCell<T>(T);
impl<T> std::ops::Deref for CachedIcons_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CachedIcons_2_SyncCell<T> {}
unsafe impl<T> Send for CachedIcons_2_SyncCell<T> {}

unsafe fn __static_init_CachedIcons_2() -> CachedIcons_2_SyncCell<[IconCacheClass; 500]> {
    CachedIcons_2_SyncCell(unsafe {
        std::array::from_fn::<_, 500, _>(|_| {
            let mut __v: IconCacheClass = std::mem::zeroed();

            __v
        })

    })
}

/// The static, initialised exactly once.
pub static CachedIcons_2: std::sync::OnceLock<CachedIcons_2_SyncCell<[IconCacheClass; 500]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CachedIcons_2_get() -> &'static [IconCacheClass; 500] {
    &CachedIcons_2.get_or_init(|| unsafe { __static_init_CachedIcons_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CachedIcons_2_get_mut() -> &'static mut [IconCacheClass; 500] {
    let cell = CachedIcons_2.get_or_init(|| unsafe { __static_init_CachedIcons_2() });
    &mut (*(cell as *const CachedIcons_2_SyncCell<[IconCacheClass; 500]> as *mut CachedIcons_2_SyncCell<[IconCacheClass; 500]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IconSetList_3_SyncCell<T>(T);
impl<T> std::ops::Deref for IconSetList_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IconSetList_3_SyncCell<T> {}
unsafe impl<T> Send for IconSetList_3_SyncCell<T> {}

unsafe fn __static_init_IconSetList_3() -> IconSetList_3_SyncCell<[tIconSetType; 100]> {
    IconSetList_3_SyncCell(unsafe {  [<tIconSetType>::default(); 100]
    })
}

/// The static, initialised exactly once.
pub static IconSetList_3: std::sync::OnceLock<IconSetList_3_SyncCell<[tIconSetType; 100]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IconSetList_3_get() -> &'static [tIconSetType; 100] {
    &IconSetList_3.get_or_init(|| unsafe { __static_init_IconSetList_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IconSetList_3_get_mut() -> &'static mut [tIconSetType; 100] {
    let cell = IconSetList_3.get_or_init(|| unsafe { __static_init_IconSetList_3() });
    &mut (*(cell as *const IconSetList_3_SyncCell<[tIconSetType; 100]> as *mut IconSetList_3_SyncCell<[tIconSetType; 100]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IconCacheLookup_4_SyncCell<T>(T);
impl<T> std::ops::Deref for IconCacheLookup_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IconCacheLookup_4_SyncCell<T> {}
unsafe impl<T> Send for IconCacheLookup_4_SyncCell<T> {}

unsafe fn __static_init_IconCacheLookup_4() -> IconCacheLookup_4_SyncCell<[i16; 3000]> {
    IconCacheLookup_4_SyncCell(unsafe {  [0_i16; 3000]
    })
}

/// The static, initialised exactly once.
pub static IconCacheLookup_4: std::sync::OnceLock<IconCacheLookup_4_SyncCell<[i16; 3000]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IconCacheLookup_4_get() -> &'static [i16; 3000] {
    &IconCacheLookup_4.get_or_init(|| unsafe { __static_init_IconCacheLookup_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IconCacheLookup_4_get_mut() -> &'static mut [i16; 3000] {
    let cell = IconCacheLookup_4.get_or_init(|| unsafe { __static_init_IconCacheLookup_4() });
    &mut (*(cell as *const IconCacheLookup_4_SyncCell<[i16; 3000]> as *mut IconCacheLookup_4_SyncCell<[i16; 3000]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CachedIconsDrawn_5_SyncCell<T>(T);
impl<T> std::ops::Deref for CachedIconsDrawn_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CachedIconsDrawn_5_SyncCell<T> {}
unsafe impl<T> Send for CachedIconsDrawn_5_SyncCell<T> {}

unsafe fn __static_init_CachedIconsDrawn_5() -> CachedIconsDrawn_5_SyncCell<i32> {
    CachedIconsDrawn_5_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CachedIconsDrawn_5: std::sync::OnceLock<CachedIconsDrawn_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CachedIconsDrawn_5_get() -> &'static i32 {
    &CachedIconsDrawn_5.get_or_init(|| unsafe { __static_init_CachedIconsDrawn_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CachedIconsDrawn_5_get_mut() -> &'static mut i32 {
    let cell = CachedIconsDrawn_5.get_or_init(|| unsafe { __static_init_CachedIconsDrawn_5() });
    &mut (*(cell as *const CachedIconsDrawn_5_SyncCell<i32> as *mut CachedIconsDrawn_5_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnCachedIconsDrawn_6_SyncCell<T>(T);
impl<T> std::ops::Deref for UnCachedIconsDrawn_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnCachedIconsDrawn_6_SyncCell<T> {}
unsafe impl<T> Send for UnCachedIconsDrawn_6_SyncCell<T> {}

unsafe fn __static_init_UnCachedIconsDrawn_6() -> UnCachedIconsDrawn_6_SyncCell<i32> {
    UnCachedIconsDrawn_6_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static UnCachedIconsDrawn_6: std::sync::OnceLock<UnCachedIconsDrawn_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnCachedIconsDrawn_6_get() -> &'static i32 {
    &UnCachedIconsDrawn_6.get_or_init(|| unsafe { __static_init_UnCachedIconsDrawn_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnCachedIconsDrawn_6_get_mut() -> &'static mut i32 {
    let cell = UnCachedIconsDrawn_6.get_or_init(|| unsafe { __static_init_UnCachedIconsDrawn_6() });
    &mut (*(cell as *const UnCachedIconsDrawn_6_SyncCell<i32> as *mut UnCachedIconsDrawn_6_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CacheMemoryExhausted_7_SyncCell<T>(T);
impl<T> std::ops::Deref for CacheMemoryExhausted_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CacheMemoryExhausted_7_SyncCell<T> {}
unsafe impl<T> Send for CacheMemoryExhausted_7_SyncCell<T> {}

unsafe fn __static_init_CacheMemoryExhausted_7() -> CacheMemoryExhausted_7_SyncCell<i32> {
    CacheMemoryExhausted_7_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static CacheMemoryExhausted_7: std::sync::OnceLock<CacheMemoryExhausted_7_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CacheMemoryExhausted_7_get() -> &'static i32 {
    &CacheMemoryExhausted_7.get_or_init(|| unsafe { __static_init_CacheMemoryExhausted_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CacheMemoryExhausted_7_get_mut() -> &'static mut i32 {
    let cell = CacheMemoryExhausted_7.get_or_init(|| unsafe { __static_init_CacheMemoryExhausted_7() });
    &mut (*(cell as *const CacheMemoryExhausted_7_SyncCell<i32> as *mut CacheMemoryExhausted_7_SyncCell<i32>)).0
}
pub unsafe fn Invalidate_Cached_Icons_15() {}
pub unsafe fn Restore_Cached_Icons_16() {}
pub unsafe fn Register_Icon_Set_17(mut icon_data: *mut c_void, mut pre_cache: i32) {}
pub unsafe fn Clear_Icon_Pointers_18() {}
pub unsafe fn Cache_Copy_Icon_19(
    mut icon_ptr: *const c_void,
    mut _a1: *mut c_void,
    mut _a2: i32,
) {
}
pub unsafe fn Is_Icon_Cached_20(mut icon_data: *const c_void, mut icon: i32) -> i32 {
    return -1_i32;
}
pub unsafe fn Get_Icon_Index_21(mut icon_ptr: *mut c_void) -> i32 {
    return 0;
}
pub unsafe fn Get_Free_Index_22() -> i32 {
    return 0;
}
pub unsafe fn Cache_New_Icon_23(mut icon_index: i32, mut icon_ptr: *mut c_void) -> i32 {
    return -1_i32;
}
pub unsafe fn Get_Free_Cache_Slot_24() -> i32 {
    return -1_i32;
}
impl IconCacheClass {
    pub unsafe fn Draw_It(
        this: *mut Self,
        mut dest_surface: *mut c_void,
        mut x_pixel: i32,
        mut y_pixel: i32,
        mut window_left: i32,
        mut window_top: i32,
        mut window_width: i32,
        mut window_height: i32,
    ) {
    }
}
pub unsafe fn Set_Font_Palette_Range_25(
    mut palette: *const c_void,
    mut start_idx: i32,
    mut end_idx: i32,
) {
}
pub unsafe fn Buffer_Draw_Line_26(
    mut this_object: *mut c_void,
    mut sx: i32,
    mut sy: i32,
    mut dx: i32,
    mut dy: i32,
    mut color: u8,
) {
    let mut clip_min_x: u32 = 0_u32;
    let mut clip_max_x: u32 = 0_u32;
    let mut clip_min_y: u32 = 0_u32;
    let mut clip_max_y: u32 = 0_u32;
    let mut clip_var: u32 = 0_u32;
    let mut accum: u32 = 0_u32;
    let mut bpr: u32 = 0_u32;
    let mut int_color: u32 = (color as u32);
    let mut x1_pixel: u32 = (sx as u32);
    let mut y1_pixel: u32 = (sy as u32);
    let mut x2_pixel: u32 = (dx as u32);
    let mut y2_pixel: u32 = (dy as u32);
    {
        let mut vp: *mut GraphicViewPortClass = (this_object as *mut GraphicViewPortClass);
        let mut base: *mut u8 = ((((*vp).Offset as u32) as usize) as *mut u8);
        clip_min_x = 0_u32;
        clip_min_y = 0_u32;
        clip_max_x = ((*vp).Width as u32);
        bpr = (((((*vp).Width) + ((*vp).XAdd)) + ((*vp).Pitch)) as u32);
        clip_max_y = ((*vp).Height as u32);
        clip_max_x = (clip_max_x).wrapping_sub((1_u32 as u32));
        clip_max_y = (clip_max_y).wrapping_sub((1_u32 as u32));
        let mut eax: i32 = (x1_pixel as i32);
        let mut ebx: i32 = (y1_pixel as i32);
        let mut ecx: i32 = (x2_pixel as i32);
        let mut edx: i32 = (y2_pixel as i32);
        let mut cminx: i32 = (clip_min_x as i32);
        let mut cmaxx: i32 = (clip_max_x as i32);
        let mut cminy: i32 = (clip_min_y as i32);
        let mut cmaxy: i32 = (clip_max_y as i32);
        let mut need_clip: bool = false;
        if !((eax) >= (cminx)) {
            need_clip = true;
        }
        if ((eax) > (cmaxx)) {
            need_clip = true;
        }
        if !((ebx) >= (cminy)) {
            need_clip = true;
        }
        if ((ebx) > (cmaxy)) {
            need_clip = true;
        }
        if !((ecx) >= (cminx)) {
            need_clip = true;
        }
        if ((ecx) > (cmaxx)) {
            need_clip = true;
        }
        if !((edx) >= (cminy)) {
            need_clip = true;
        }
        if ((edx) > (cmaxy)) {
            need_clip = true;
        }
        if need_clip {
            'loop_: while true {
                let mut bits1: u32 = 0_u32;
                if !((ebx) >= (cminy)) {
                    bits1 |= 1_u32;
                }
                if ((ebx) > (cmaxy)) {
                    bits1 |= 2_u32;
                }
                if !((eax) >= (cminx)) {
                    bits1 |= 4_u32;
                }
                if ((eax) > (cmaxx)) {
                    bits1 |= 8_u32;
                }
                {
                    let mut t: i32 = eax;
                    eax = ecx;
                    ecx = t;
                    t = ebx;
                    ebx = edx;
                    edx = t;
                }
                let mut bits2: u32 = 0_u32;
                if !((ebx) >= (cminy)) {
                    bits2 |= 1_u32;
                }
                if ((ebx) > (cmaxy)) {
                    bits2 |= 2_u32;
                }
                if !((eax) >= (cminx)) {
                    bits2 |= 4_u32;
                }
                if ((eax) > (cmaxx)) {
                    bits2 |= 8_u32;
                }
                if (((bits1) | (bits2)) == (0_u32)) {
                    break;
                }
                if (((bits1) & (bits2)) != (0_u32)) {
                    return;
                }
                {
                    let mut phase: i32 = 0;
                    'loop__2: while ((phase) != (2)) {
                        'for_body: {
                            let mut dbits: u32 = if ((phase) == (0)) { bits2 } else { bits1 };
                            let mut carried: bool = false;
                            if ((dbits) == (1_u32)) || ((dbits) == (9_u32)) {
                                let mut esi: i32 = cminy;
                                let mut num: i32 = (((((esi) - (ebx)) as u32)
                                    .wrapping_mul((((ecx) - (eax)) as u32)))
                                    as i32);
                                eax = ((eax) + ((num) / ((edx) - (ebx))));
                                ebx = esi;
                                carried = true;
                            } else if ((dbits) == (2_u32)) || ((dbits) == (6_u32)) {
                                let mut esi: i32 = -cmaxy;
                                ebx = -ebx;
                                edx = -edx;
                                let mut num: i32 = (((((esi) - (ebx)) as u32)
                                    .wrapping_mul((((ecx) - (eax)) as u32)))
                                    as i32);
                                eax = ((eax) + ((num) / ((edx) - (ebx))));
                                ebx = esi;
                                ebx = -ebx;
                                edx = -edx;
                                carried = true;
                            } else if ((dbits) == (4_u32)) || ((dbits) == (5_u32)) {
                                let mut esi: i32 = cminx;
                                let mut num: i32 = (((((esi) - (eax)) as u32)
                                    .wrapping_mul((((edx) - (ebx)) as u32)))
                                    as i32);
                                ebx = ((ebx) + ((num) / ((ecx) - (eax))));
                                eax = esi;
                                carried = true;
                            } else if ((dbits) == (8_u32)) || ((dbits) == (10_u32)) {
                                let mut esi: i32 = -cmaxx;
                                eax = -eax;
                                ecx = -ecx;
                                let mut num: i32 = (((((esi) - (eax)) as u32)
                                    .wrapping_mul((((edx) - (ebx)) as u32)))
                                    as i32);
                                ebx = ((ebx) + ((num) / ((ecx) - (eax))));
                                eax = esi;
                                eax = -eax;
                                ecx = -ecx;
                                carried = true;
                            }
                            if ((phase) == (0)) {
                                if carried {
                                    break 'loop__2;
                                }
                                let mut t: i32 = eax;
                                eax = ecx;
                                ecx = t;
                                t = ebx;
                                ebx = edx;
                                edx = t;
                            }
                        }
                        phase.postfix_inc();
                    }
                };
            }
        }
        let mut dy: i32 = ((edx) - (ebx));
        if ((dy) == (0)) {
            if !((eax) >= (ecx)) {
            } else {
                let mut t: i32 = eax;
                eax = ecx;
                ecx = t;
            }
            let mut len: i32 = (((ecx) - (eax)) + (1));
            let mut p: *mut u8 = base
                .offset(((ebx as u32).wrapping_mul(bpr)) as isize)
                .offset((eax as u32) as isize);
            {
                let mut __tmp_0 = { (p as *mut c_void) };
                let mut __tmp_1 = { (color as i32) };
                let mut byte_0 = __tmp_0 as *mut u8;
                for offset in 0..(len as usize) {
                    *byte_0.offset(offset as isize) = __tmp_1 as u8;
                }
                __tmp_0
            };
            return;
        }
        if !((dy) > (0)) {
            edx = -dy;
            {
                let mut t: i32 = eax;
                eax = ecx;
                ecx = t;
            }
            ebx -= edx;
        } else {
            edx = dy;
        }
        let mut page: *mut u8 = base.offset(((ebx as u32).wrapping_mul(bpr)) as isize);
        let mut step: i32 = 1;
        let mut dx: i32 = ((ecx) - (eax));
        if ((dx) == (0)) {
            let mut count: i32 = ((edx) + (1));
            let mut p: *mut u8 = page.offset((eax as u32) as isize);
            {
                let mut i: i32 = 0;
                'loop_: while ((i) != (count)) {
                    'for_body: {
                        (*p) = color;
                        p = (p).wrapping_add(bpr as usize);
                    }
                    i.postfix_inc();
                }
            };
            return;
        }
        if !((dx) > (0)) {
            ecx = -dx;
            step = -1_i32;
        } else {
            ecx = dx;
        }
        if ((ecx) >= (edx)) {
            let mut greater: i32 = ecx;
            let mut acc: i32 = ((ecx) / (2));
            let mut p: *mut u8 = page.offset((eax as u32) as isize);
            let mut counter: i32 = ecx;
            'loop_: while true {
                (*p) = color;
                counter -= 1;
                if !((counter) >= (0)) {
                    break;
                }
                p = (p).wrapping_add(step as usize);
                acc -= edx;
                if ((acc) >= (0)) {
                    continue 'loop_;
                }
                acc += greater;
                p = (p).wrapping_add(bpr as usize);
            }
            return;
        }
        {
            let mut t: i32 = ecx;
            ecx = edx;
            edx = t;
        }
        {
            let mut greater: i32 = ecx;
            let mut acc: i32 = ((ecx) / (2));
            let mut p: *mut u8 = page.offset((eax as u32) as isize);
            let mut counter: i32 = ecx;
            'loop_: while true {
                (*p) = color;
                counter -= 1;
                if !((counter) >= (0)) {
                    break;
                }
                p = (p).wrapping_add(bpr as usize);
                acc -= edx;
                if ((acc) >= (0)) {
                    continue 'loop_;
                }
                acc += greater;
                p = (p).wrapping_add(step as usize);
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _one_time_init_27_SyncCell<T>(T);
impl<T> std::ops::Deref for _one_time_init_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _one_time_init_27_SyncCell<T> {}
unsafe impl<T> Send for _one_time_init_27_SyncCell<T> {}

unsafe fn __static_init__one_time_init_27() -> _one_time_init_27_SyncCell<i32> {
    _one_time_init_27_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static _one_time_init_27: std::sync::OnceLock<_one_time_init_27_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _one_time_init_27_get() -> &'static i32 {
    &_one_time_init_27.get_or_init(|| unsafe { __static_init__one_time_init_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _one_time_init_27_get_mut() -> &'static mut i32 {
    let cell = _one_time_init_27.get_or_init(|| unsafe { __static_init__one_time_init_27() });
    &mut (*(cell as *const _one_time_init_27_SyncCell<i32> as *mut _one_time_init_27_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _clip_table_28_SyncCell<T>(T);
impl<T> std::ops::Deref for _clip_table_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _clip_table_28_SyncCell<T> {}
unsafe impl<T> Send for _clip_table_28_SyncCell<T> {}

unsafe fn __static_init__clip_table_28() -> _clip_table_28_SyncCell<[*mut c_void; 16]> {
    _clip_table_28_SyncCell(unsafe {
        [
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        ]

    })
}

/// The static, initialised exactly once.
pub static _clip_table_28: std::sync::OnceLock<_clip_table_28_SyncCell<[*mut c_void; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _clip_table_28_get() -> &'static [*mut c_void; 16] {
    &_clip_table_28.get_or_init(|| unsafe { __static_init__clip_table_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _clip_table_28_get_mut() -> &'static mut [*mut c_void; 16] {
    let cell = _clip_table_28.get_or_init(|| unsafe { __static_init__clip_table_28() });
    &mut (*(cell as *const _clip_table_28_SyncCell<[*mut c_void; 16]> as *mut _clip_table_28_SyncCell<[*mut c_void; 16]>)).0
}
pub unsafe fn Buffer_Fill_Rect_29(
    mut thisptr: *mut c_void,
    mut sx: i32,
    mut sy: i32,
    mut dx: i32,
    mut dy: i32,
    mut color: u8,
) {
    let mut this_object: *mut c_void = thisptr;
    let mut x1_pixel: i32 = sx;
    let mut y1_pixel: i32 = sy;
    let mut x2_pixel: i32 = dx;
    let mut y2_pixel: i32 = dy;
    let mut VPwidth: i32 = 0_i32;
    let mut VPheight: i32 = 0_i32;
    let mut VPxadd: i32 = 0_i32;
    let mut VPbpr: i32 = 0_i32;
    let mut local_ebp: i32 = 0_i32;
    {
        let mut vp: *mut GraphicViewPortClass = (this_object as *mut GraphicViewPortClass);
        VPwidth = (*vp).Width;
        VPheight = (*vp).Height;
        VPxadd = (((*vp).XAdd) + ((*vp).Pitch));
        VPbpr = ((VPwidth) + (VPxadd));
        let mut eax: i32 = x1_pixel;
        let mut ebx: i32 = y1_pixel;
        let mut ecx: i32 = x2_pixel;
        let mut edx: i32 = y2_pixel;
        if ((eax) >= (ecx)) {
            let mut t: i32 = eax;
            eax = ecx;
            ecx = t;
        }
        ecx -= eax;
        if ((ebx) >= (edx)) {
            let mut t: i32 = ebx;
            ebx = edx;
            edx = t;
        }
        edx -= ebx;
        ecx.postfix_inc();
        edx.postfix_inc();
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            if ((eax) >= (VPwidth)) {
                break;
            }
            if !((eax as u32) < (VPwidth as u32)) {
                ecx += eax;
                eax = 0;
            }
            if ((ebx) >= (VPheight)) {
                break;
            }
            if !((ebx as u32) < (VPheight as u32)) {
                edx += ebx;
                ebx = 0;
            }
            {
                let mut t: i32 = (((VPwidth) - (eax)) - (ecx));
                if ((t) < (0)) {
                    ecx += t;
                }
            }
            {
                let mut t: i32 = (((VPheight) - (ebx)) - (edx));
                if ((t) < (0)) {
                    edx += t;
                }
            }
            if ((ecx) == (0)) {
                break;
            }
            if ((edx) == (0)) {
                break;
            }
            if ((ecx as u32) > (VPwidth as u32)) {
                break;
            }
            if ((edx as u32) > (VPheight as u32)) {
                break;
            }
            let mut edi: usize = ((((*vp).Offset as u32) as usize)
                .wrapping_add((((ebx as u32).wrapping_mul((VPbpr as u32))) as usize)))
            .wrapping_add(((eax as u32) as usize));
            let mut height: i32 = edx;
            VPxadd -= ((ecx) - (VPwidth));
            let mut pattern: u32 = (color as u32).wrapping_mul((16843009_u32 as u32));
            let mut width: u32 = (ecx as u32);
            if ((VPxadd) == (0)) {
                width = (pattern).wrapping_mul((height as u32));
                height = 1;
            }
            local_ebp = (width as i32);
            let mut dst: *mut u8 = (edi as *mut u8);
            if ((width as i32) < (14)) {
                let mut __do_while = true;
                'loop__3: while __do_while || (((height.prefix_dec_deref())) != (0)) {
                    __do_while = false;
                    let mut n: u32 = (local_ebp as u32);
                    'loop__4: while (n.postfix_dec() != 0) {
                        (*dst.postfix_inc()) = color;
                    }
                    dst = (dst).wrapping_add(VPxadd as usize);
                }
            } else {
                let mut align: u32 = ((edi as u32) & (3_u32));
                if ((align) != (0_u32)) {
                    align = ((align) ^ (3_u32)).wrapping_add(1_u32);
                    local_ebp -= (align as i32);
                }
                let mut __do_while = true;
                'loop__5: while __do_while || (((height.prefix_dec_deref())) != (0)) {
                    __do_while = false;
                    let mut n: u32 = align;
                    'loop__6: while (n.postfix_dec() != 0) {
                        (*dst.postfix_inc()) = color;
                    }
                    n = ((local_ebp as u32) >> (2));
                    'loop__7: while (n.postfix_dec() != 0) {
                        (*dst.postfix_inc()) = color;
                        (*dst.postfix_inc()) = color;
                        (*dst.postfix_inc()) = color;
                        (*dst.postfix_inc()) = color;
                    }
                    n = ((local_ebp as u32) & (3_u32));
                    'loop__8: while (n.postfix_dec() != 0) {
                        (*dst.postfix_inc()) = color;
                    }
                    dst = (dst).wrapping_add(VPxadd as usize);
                }
            }
        }
    }
}
pub unsafe fn Buffer_Clear_30(mut this_object: *mut c_void, mut color: u8) {
    let mut local_color: u32 = (color as u32);
    {
        let mut vp: *mut GraphicViewPortClass = (this_object as *mut GraphicViewPortClass);
        let mut dst: *mut u8 = ((((*vp).Offset as u32) as usize) as *mut u8);
        let mut height: i32 = (*vp).Height;
        let mut width: i32 = (*vp).Width;
        let mut xadd: i32 = (((*vp).XAdd) + ((*vp).Pitch));
        if ((width) >= (14)) {
            let mut __do_while = true;
            'loop_: while __do_while || (((height.prefix_dec_deref())) != (0)) {
                __do_while = false;
                let mut align: u32 = ((((dst as usize).wrapping_neg()) as u32) & (3_u32));
                let mut remaining: i32 = ((width) - (align as i32));
                let mut n: u32 = align;
                'loop__9: while (n.postfix_dec() != 0) {
                    (*dst.postfix_inc()) = color;
                }
                n = ((remaining as u32) >> (2));
                'loop__10: while (n.postfix_dec() != 0) {
                    (*dst.postfix_inc()) = color;
                    (*dst.postfix_inc()) = color;
                    (*dst.postfix_inc()) = color;
                    (*dst.postfix_inc()) = color;
                }
                n = ((remaining as u32) & (3_u32));
                'loop__11: while (n.postfix_dec() != 0) {
                    (*dst.postfix_inc()) = color;
                }
                dst = (dst).wrapping_add(xadd as usize);
            }
        } else {
            let mut __do_while = true;
            'loop_: while __do_while || (((height.prefix_dec_deref())) != (0)) {
                __do_while = false;
                let mut n: u32 = (width as u32);
                'loop__12: while (n.postfix_dec() != 0) {
                    (*dst.postfix_inc()) = color;
                }
                dst = (dst).wrapping_add(xadd as usize);
            }
        }
    }
}
pub unsafe fn Linear_Blit_To_Linear_31(
    mut this_object: *mut c_void,
    mut dest: *mut c_void,
    mut x_pixel: i32,
    mut y_pixel: i32,
    mut dest_x0: i32,
    mut dest_y0: i32,
    mut pixel_width: i32,
    mut pixel_height: i32,
    mut trans: i32,
) -> i32 {
    let mut x1_pixel: i32 = 0_i32;
    let mut y1_pixel: i32 = 0_i32;
    let mut dest_x1: i32 = 0_i32;
    let mut dest_y1: i32 = 0_i32;
    let mut scr_adjust_width: i32 = 0_i32;
    let mut dest_adjust_width: i32 = 0_i32;
    let mut source_area: i32 = 0_i32;
    let mut dest_area: i32 = 0_i32;
    {
        let mut svp: *mut GraphicViewPortClass = (this_object as *mut GraphicViewPortClass);
        let mut dvp: *mut GraphicViewPortClass = (dest as *mut GraphicViewPortClass);
        x1_pixel = (((x_pixel as u32).wrapping_add((pixel_width as u32))) as i32);
        y1_pixel = (((y_pixel as u32).wrapping_add((pixel_height as u32))) as i32);
        {
            let mut code0: u32 = 0_u32;
            let mut code1: u32 = 0_u32;
            code0 = (((((x_pixel) >> (31)) & (1)) * (8)) as u32);
            code0 |= (((((((x_pixel as u32).wrapping_sub(((((*svp).Width) + (1)) as u32)))
                as i32)
                >> (31))
                & (1))
                * (4)) as u32);
            code0 |= (((((y_pixel) >> (31)) & (1)) * (2)) as u32);
            code0 |= ((((((y_pixel as u32).wrapping_sub(((((*svp).Height) + (1)) as u32))) as i32)
                >> (31))
                & (1)) as u32);
            code0 ^= 5_u32;
            code1 = (((((x1_pixel) >> (31)) & (1)) * (8)) as u32);
            code1 |= (((((((x1_pixel as u32).wrapping_sub(((((*svp).Width) + (1)) as u32)))
                as i32)
                >> (31))
                & (1))
                * (4)) as u32);
            code1 |= (((((y1_pixel) >> (31)) & (1)) * (2)) as u32);
            code1 |= ((((((y1_pixel as u32).wrapping_sub(((((*svp).Height) + (1)) as u32)))
                as i32)
                >> (31))
                & (1)) as u32);
            code1 ^= 5_u32;
            if (((code0) & (code1)) != (0_u32)) {
                return ((((((y1_pixel as u32).wrapping_sub(((((*svp).Height) + (1)) as u32)))
                    & (!255_u32))
                    | ((code0) & (255_u32))) as i32) as i32);
            }
            if (((code0) | (code1)) != (0_u32)) {
                if (((code0) & (8_u32)) != (0_u32)) {
                    x_pixel = 0;
                }
                if (((code0) & (2_u32)) != (0_u32)) {
                    y_pixel = 0;
                }
                if (((code1) & (4_u32)) != (0_u32)) {
                    x1_pixel = (*svp).Width;
                }
                if (((code1) & (1_u32)) != (0_u32)) {
                    y1_pixel = (*svp).Height;
                }
            }
        }
        dest_x1 = ((((dest_x0 as u32).wrapping_sub((x_pixel as u32)))
            .wrapping_add((x1_pixel as u32))) as i32);
        dest_y1 = ((((dest_y0 as u32).wrapping_sub((y_pixel as u32)))
            .wrapping_add((y1_pixel as u32))) as i32);
        {
            let mut code0: u32 = 0_u32;
            let mut code1: u32 = 0_u32;
            code0 = (((((dest_x0) >> (31)) & (1)) * (8)) as u32);
            code0 |= (((((((dest_x0 as u32).wrapping_sub(((((*dvp).Width) + (1)) as u32)))
                as i32)
                >> (31))
                & (1))
                * (4)) as u32);
            code0 |= (((((dest_y0) >> (31)) & (1)) * (2)) as u32);
            code0 |= ((((((dest_y0 as u32).wrapping_sub(((((*dvp).Height) + (1)) as u32))) as i32)
                >> (31))
                & (1)) as u32);
            code0 ^= 5_u32;
            code1 = (((((dest_x1) >> (31)) & (1)) * (8)) as u32);
            code1 |= (((((((dest_x1 as u32).wrapping_sub(((((*dvp).Width) + (1)) as u32)))
                as i32)
                >> (31))
                & (1))
                * (4)) as u32);
            code1 |= (((((dest_y1) >> (31)) & (1)) * (2)) as u32);
            code1 |= ((((((dest_y1 as u32).wrapping_sub(((((*dvp).Height) + (1)) as u32))) as i32)
                >> (31))
                & (1)) as u32);
            code1 ^= 5_u32;
            if (((code0) & (code1)) != (0_u32)) {
                return ((((((dest_y1 as u32).wrapping_sub(((((*dvp).Height) + (1)) as u32)))
                    & (!255_u32))
                    | ((code0) & (255_u32))) as i32) as i32);
            }
            if (((code0) | (code1)) != (0_u32)) {
                if (((code0) & (8_u32)) != (0_u32)) {
                    let mut t: i32 = dest_x0;
                    dest_x0 = 0;
                    x_pixel = (((x_pixel as u32).wrapping_sub((t as u32))) as i32);
                }
                if (((code0) & (2_u32)) != (0_u32)) {
                    let mut t: i32 = dest_y0;
                    dest_y0 = 0;
                    y_pixel = (((y_pixel as u32).wrapping_sub((t as u32))) as i32);
                }
                if (((code1) & (4_u32)) != (0_u32)) {
                    let mut t: i32 = dest_x1;
                    dest_x1 = (*dvp).Width;
                    x1_pixel =
                        (((x1_pixel as u32).wrapping_sub((((t) - (dest_x1)) as u32))) as i32);
                }
                if (((code1) & (1_u32)) != (0_u32)) {
                    let mut t: i32 = dest_y1;
                    dest_y1 = (*dvp).Height;
                    y1_pixel =
                        (((y1_pixel as u32).wrapping_sub((((t) - (dest_y1)) as u32))) as i32);
                }
            }
        }
        let mut sbase: *mut u8 = ((((*svp).Offset as u32) as usize) as *mut u8);
        let mut dbase: *mut u8 = ((((*dvp).Offset as u32) as usize) as *mut u8);
        let mut src_bpr: u32 = (((((*svp).XAdd) + ((*svp).Width)) + ((*svp).Pitch)) as u32);
        let mut dst_bpr: u32 = (((((*dvp).XAdd) + ((*dvp).Width)) + ((*dvp).Pitch)) as u32);
        source_area = (src_bpr as i32);
        dest_area = (dst_bpr as i32);
        scr_adjust_width =
            ((((src_bpr).wrapping_add((x_pixel as u32))).wrapping_sub((x1_pixel as u32))) as i32);
        dest_adjust_width = (dst_bpr as i32);
        let mut srcp: *mut u8 = sbase
            .offset((x_pixel as u32) as isize)
            .offset(((y_pixel as u32).wrapping_mul(src_bpr)) as isize);
        let mut dstp: *mut u8 = dbase
            .offset((dest_x0 as u32) as isize)
            .offset(((dest_y0 as u32).wrapping_mul(dst_bpr)) as isize);
        let mut width: i32 = ((dest_x1) - (dest_x0));
        if !((width) > (0)) {
            return (width as i32);
        }
        dest_adjust_width = (((dst_bpr).wrapping_sub((width as u32))) as i32);
        let mut rows: i32 = ((dest_y1) - (dest_y0));
        if !((rows) > (0)) {
            return (width as i32);
        }
        let mut saddr: u32 = ((srcp as usize) as u32);
        let mut daddr: u32 = ((dstp as usize) as u32);
        if ((saddr) == (daddr)) {
            return (width as i32);
        }
        let mut is_trans: i32 = ((((trans) & (1)) != (0)) as i32);
        if ((saddr as i32) >= (daddr as i32)) {
            if (is_trans != 0) {
                {
                    let mut r: i32 = ((rows) - (1));
                    'loop_: while ((r) >= (0)) {
                        'for_body: {
                            let mut srow: *mut u8 =
                                srcp.offset(((r as u32).wrapping_mul(src_bpr)) as isize);
                            let mut drow: *mut u8 =
                                dstp.offset(((r as u32).wrapping_mul(dst_bpr)) as isize);
                            {
                                let mut c: i32 = ((width) - (1));
                                'loop__13: while ((c) >= (0)) {
                                    'for_body_2: {
                                        let mut v: u8 = (*srow.offset((c) as isize));
                                        if ((v as i32) != (0)) {
                                            (*drow.offset((c) as isize)) = v;
                                        }
                                    }
                                    c.postfix_dec();
                                }
                            }
                        }
                        r.postfix_dec();
                    }
                }
                return (((width) / (32)) as i32);
            }
            {
                let mut r: i32 = ((rows) - (1));
                'loop_: while ((r) >= (0)) {
                    'for_body: {
                        let mut srow: *mut u8 =
                            srcp.offset(((r as u32).wrapping_mul(src_bpr)) as isize);
                        let mut drow: *mut u8 =
                            dstp.offset(((r as u32).wrapping_mul(dst_bpr)) as isize);
                        {
                            let mut c: i32 = ((width) - (1));
                            'loop__14: while ((c) >= (0)) {
                                'for_body_3: {
                                    (*drow.offset((c) as isize)) = (*srow.offset((c) as isize));
                                }
                                c.postfix_dec();
                            }
                        }
                    }
                    r.postfix_dec();
                }
            }
            return (width as i32);
        }
        if (is_trans != 0) {
            let mut sp: *mut u8 = srcp;
            let mut dp: *mut u8 = dstp;
            {
                let mut r: i32 = 0;
                'loop_: while ((r) != (rows)) {
                    'for_body: {
                        {
                            let mut c: i32 = 0;
                            'loop__15: while ((c) != (width)) {
                                'for_body_4: {
                                    let mut v: u8 = (*sp.postfix_inc());
                                    if ((v as i32) != (0)) {
                                        (*dp) = v;
                                    }
                                    dp.postfix_inc();
                                }
                                c.postfix_inc();
                            }
                        }
                        sp = (sp).wrapping_add((scr_adjust_width as u32) as usize);
                        dp = (dp).wrapping_add((dest_adjust_width as u32) as usize);
                    }
                    r.postfix_inc();
                }
            }
            return (((width) / (32)) as i32);
        }
        {
            let mut sp: *mut u8 = srcp;
            let mut dp: *mut u8 = dstp;
            {
                let mut r: i32 = 0;
                'loop_: while ((r) != (rows)) {
                    'for_body: {
                        {
                            let mut __tmp_2 = { (dp as *mut c_void) };
                            let mut __tmp_3 = { (sp as *const c_void) };
                            let mut __tmp_4 = { (width as usize) };
                            if __tmp_4 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, __tmp_4)
                            }
                            __tmp_2
                        };
                        sp = (sp).wrapping_add(
                            (width as u32).wrapping_add((scr_adjust_width as u32)) as usize,
                        );
                        dp = (dp).wrapping_add(
                            (width as u32).wrapping_add((dest_adjust_width as u32)) as usize,
                        );
                    }
                    r.postfix_inc();
                }
            }
        }
        return (width as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Linear_Scale_To_Linear_32(
    mut this_object: *mut c_void,
    mut dest: *mut c_void,
    mut src_x: i32,
    mut src_y: i32,
    mut dst_x: i32,
    mut dst_y: i32,
    mut src_width: i32,
    mut src_height: i32,
    mut dst_width: i32,
    mut dst_height: i32,
    mut trans: i32,
    mut remap: *mut c_char,
) -> i32 {
    let mut src_x0: i32 = 0_i32;
    let mut src_y0: i32 = 0_i32;
    let mut src_x1: i32 = 0_i32;
    let mut src_y1: i32 = 0_i32;
    let mut dst_x0: i32 = 0_i32;
    let mut dst_y0: i32 = 0_i32;
    let mut dst_x1: i32 = 0_i32;
    let mut dst_y1: i32 = 0_i32;
    let mut src_win_width: i32 = 0_i32;
    let mut dst_win_width: i32 = 0_i32;
    let mut dy_intr: i32 = 0_i32;
    let mut dy_frac: i32 = 0_i32;
    let mut dy_acc: i32 = 0_i32;
    let mut dx_frac: i32 = 0_i32;
    let mut counter_x: i32 = 0_i32;
    let mut counter_y: i32 = 0_i32;
    let mut remap_counter: i32 = 0_i32;
    let mut entry: i32 = 0_i32;
    {
        if ((((dst_width) == (0)) || ((dst_height) == (0))) || ((src_width) == (0)))
            || ((src_height) == (0))
        {
            return 0;
        }
        src_x0 = src_x;
        src_y0 = src_y;
        src_x1 = (((src_x as u32).wrapping_add((src_width as u32))) as i32);
        src_y1 = (((src_y as u32).wrapping_add((src_height as u32))) as i32);
        dst_x0 = dst_x;
        dst_y0 = dst_y;
        dst_x1 = (((dst_x as u32).wrapping_add((dst_width as u32))) as i32);
        dst_y1 = (((dst_y as u32).wrapping_add((dst_height as u32))) as i32);
        let mut svp: *mut GraphicViewPortClass = (this_object as *mut GraphicViewPortClass);
        let mut dvp: *mut GraphicViewPortClass = (dest as *mut GraphicViewPortClass);
        {
            let mut code0: u32 = 0_u32;
            let mut code1: u32 = 0_u32;
            code0 = (((((src_x0) >> (31)) & (1)) * (8)) as u32);
            code0 |= (((((((src_x0 as u32).wrapping_sub(((((*svp).Width) + (1)) as u32))) as i32)
                >> (31))
                & (1))
                * (4)) as u32);
            code0 |= (((((src_y0) >> (31)) & (1)) * (2)) as u32);
            code0 |= ((((((src_y0 as u32).wrapping_sub(((((*svp).Height) + (1)) as u32))) as i32)
                >> (31))
                & (1)) as u32);
            code0 ^= 5_u32;
            code1 = (((((src_x1) >> (31)) & (1)) * (8)) as u32);
            code1 |= (((((((src_x1 as u32).wrapping_sub(((((*svp).Width) + (1)) as u32))) as i32)
                >> (31))
                & (1))
                * (4)) as u32);
            code1 |= (((((src_y1) >> (31)) & (1)) * (2)) as u32);
            code1 |= ((((((src_y1 as u32).wrapping_sub(((((*svp).Height) + (1)) as u32))) as i32)
                >> (31))
                & (1)) as u32);
            code1 ^= 5_u32;
            if (((code0) & (code1)) != (0_u32)) {
                return ((((((src_y1 as u32).wrapping_sub(((((*svp).Height) + (1)) as u32)))
                    & (!255_u32))
                    | ((code0) & (255_u32))) as i32) as i32);
            }
            if (((code0) | (code1)) != (0_u32)) {
                if (((code0) & (8_u32)) != (0_u32)) {
                    src_x0 = 0;
                    let mut t: i32 = ((((0_u32 as u32).wrapping_sub((src_x as u32)))
                        .wrapping_mul((dst_width as u32)))
                        as i32);
                    dst_x0 = ((dst_x) + ((t) / (src_width)));
                }
                if (((code0) & (2_u32)) != (0_u32)) {
                    src_y0 = 0;
                    let mut t: i32 = ((((0_u32 as u32).wrapping_sub((src_y as u32)))
                        .wrapping_mul((dst_height as u32)))
                        as i32);
                    dst_y0 = ((dst_y) + ((t) / (src_height)));
                }
                if (((code1) & (4_u32)) != (0_u32)) {
                    src_x1 = (*svp).Width;
                    let mut t: i32 = (((((*svp).Width as u32).wrapping_sub((src_x as u32)))
                        .wrapping_mul((dst_width as u32)))
                        as i32);
                    dst_x1 = ((dst_x) + ((t) / (src_width)));
                }
                if (((code1) & (1_u32)) != (0_u32)) {
                    src_y1 = (*svp).Height;
                    let mut t: i32 = (((((*svp).Height as u32).wrapping_sub((src_y as u32)))
                        .wrapping_mul((dst_height as u32)))
                        as i32);
                    dst_y1 = ((dst_y) + ((t) / (src_height)));
                }
            }
        }
        {
            let mut code0: u32 = 0_u32;
            let mut code1: u32 = 0_u32;
            code0 = (((((dst_x0) >> (31)) & (1)) * (8)) as u32);
            code0 |= (((((((dst_x0 as u32).wrapping_sub(((((*dvp).Width) + (1)) as u32))) as i32)
                >> (31))
                & (1))
                * (4)) as u32);
            code0 |= (((((dst_y0) >> (31)) & (1)) * (2)) as u32);
            code0 |= ((((((dst_y0 as u32).wrapping_sub(((((*dvp).Height) + (1)) as u32))) as i32)
                >> (31))
                & (1)) as u32);
            code0 ^= 5_u32;
            code1 = (((((dst_x1) >> (31)) & (1)) * (8)) as u32);
            code1 |= (((((((dst_x1 as u32).wrapping_sub(((((*dvp).Width) + (1)) as u32))) as i32)
                >> (31))
                & (1))
                * (4)) as u32);
            code1 |= (((((dst_y1) >> (31)) & (1)) * (2)) as u32);
            code1 |= ((((((dst_y1 as u32).wrapping_sub(((((*dvp).Height) + (1)) as u32))) as i32)
                >> (31))
                & (1)) as u32);
            code1 ^= 5_u32;
            if (((code0) & (code1)) != (0_u32)) {
                return ((((((dst_y1 as u32).wrapping_sub(((((*dvp).Height) + (1)) as u32)))
                    & (!255_u32))
                    | ((code0) & (255_u32))) as i32) as i32);
            }
            if (((code0) | (code1)) != (0_u32)) {
                if (((code0) & (8_u32)) != (0_u32)) {
                    dst_x0 = 0;
                    let mut t: i32 = ((((0_u32 as u32).wrapping_sub((dst_x as u32)))
                        .wrapping_mul((src_width as u32)))
                        as i32);
                    src_x0 = ((src_x) + ((t) / (dst_width)));
                }
                if (((code0) & (2_u32)) != (0_u32)) {
                    dst_y0 = 0;
                    let mut t: i32 = ((((0_u32 as u32).wrapping_sub((dst_y as u32)))
                        .wrapping_mul((src_height as u32)))
                        as i32);
                    src_y0 = ((src_y) + ((t) / (dst_height)));
                }
                if (((code1) & (4_u32)) != (0_u32)) {
                    dst_x1 = (*dvp).Width;
                    let mut t: i32 = (((((*dvp).Width as u32).wrapping_sub((dst_x as u32)))
                        .wrapping_mul((src_width as u32)))
                        as i32);
                    src_x1 = ((src_x) + ((t) / (dst_width)));
                }
                if (((code1) & (1_u32)) != (0_u32)) {
                    dst_y1 = (*dvp).Height;
                    let mut t: i32 = (((((*dvp).Height as u32).wrapping_sub((dst_y as u32)))
                        .wrapping_mul((src_height as u32)))
                        as i32);
                    src_y1 = ((src_y) + ((t) / (dst_height)));
                }
            }
        }
        let mut sbase: *mut u8 = ((((*svp).Offset as u32) as usize) as *mut u8);
        let mut dbase: *mut u8 = ((((*dvp).Offset as u32) as usize) as *mut u8);
        let mut src_bpr: u32 = (((((*svp).XAdd) + ((*svp).Width)) + ((*svp).Pitch)) as u32);
        let mut dst_bpr: u32 = (((((*dvp).XAdd) + ((*dvp).Width)) + ((*dvp).Pitch)) as u32);
        src_win_width = (src_bpr as i32);
        dst_win_width = (dst_bpr as i32);
        let mut srcp: *mut u8 = sbase
            .offset((src_x0 as u32) as isize)
            .offset(((src_y0 as u32).wrapping_mul(src_bpr)) as isize);
        let mut dstp: *mut u8 = dbase
            .offset((dst_x0 as u32) as isize)
            .offset(((dst_y0 as u32).wrapping_mul(dst_bpr)) as isize);
        dy_intr = (((((src_height) / (dst_height)) as u32).wrapping_mul(src_bpr)) as i32);
        dy_frac = ((src_height) % (dst_height));
        dy_acc = -dst_height;
        let mut q: i32 =
            ((((src_width as u32).wrapping_mul((65536_u32 as u32))) as i32) / (dst_width));
        let mut step: u64 = ((q as u32) as u64).wrapping_mul(65536_u64);
        let mut step_lo: u32 = (q as u32).wrapping_mul((65536_u32 as u32));
        let mut rows: i32 = ((dst_y1) - (dst_y0));
        let mut cols: i32 = ((dst_x1) - (dst_x0));
        if !((rows) > (0)) {
            return ((step_lo as i32) as i32);
        }
        if !((cols) > (0)) {
            return ((step_lo as i32) as i32);
        }
        counter_y = rows;
        let mut mode: i32 = 0;
        if ((trans) != (0)) {
            mode = if (!((remap).is_null())) { 3 } else { 2 };
        } else {
            mode = if (!((remap).is_null())) { 1 } else { 0 };
        }
        let mut eax_ret: u32 = if (((mode) == (1)) || ((mode) == (3))) {
            ((remap as usize) as u32)
        } else {
            step_lo
        };
        let mut rm: *const u8 = (remap as *const u8);
        {
            let mut ry: i32 = 0;
            'loop_: while ((ry) != (counter_y)) {
                'for_body: {
                    let mut srow: *mut u8 = srcp;
                    let mut drow: *mut u8 = dstp;
                    let mut sp: *mut u8 = srow;
                    let mut dp: *mut u8 = drow;
                    let mut acc: u64 = 0_u64;
                    {
                        let mut cx: i32 = 0;
                        'loop__16: while ((cx) != (cols)) {
                            'for_body_5: {
                                let mut v: u8 = (*sp);
                                acc = (acc).wrapping_add(step);
                                sp = (sp).wrapping_add(
                                    (((acc).wrapping_div((4294967296_u64 as u64))) as usize)
                                        as usize,
                                );
                                acc &= 4294967295_u64;
                                if ((mode) == (0)) {
                                    (*dp) = v;
                                } else if ((mode) == (1)) {
                                    (*dp) = (*rm.offset((v) as isize));
                                } else if ((mode) == (2)) {
                                    if ((v as i32) != (0)) {
                                        (*dp) = v;
                                    }
                                } else {
                                    if ((v as i32) != (0)) {
                                        (*dp) = (*rm.offset((v) as isize));
                                    }
                                }
                                dp.postfix_inc();
                            }
                            cx.postfix_inc();
                        }
                    }
                    dstp = drow.offset((dst_bpr) as isize);
                    srcp = srow.offset((dy_intr as u32) as isize);
                    let mut acc_y: i32 = ((dy_acc) + (dy_frac));
                    if ((acc_y) > (0)) {
                        srcp = (srcp).wrapping_add(src_bpr as usize);
                        acc_y -= dst_height;
                    }
                    dy_acc = acc_y;
                }
                ry.postfix_inc();
            }
        }
        return ((eax_ret as i32) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastIconset_33_SyncCell<T>(T);
impl<T> std::ops::Deref for LastIconset_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastIconset_33_SyncCell<T> {}
unsafe impl<T> Send for LastIconset_33_SyncCell<T> {}

unsafe fn __static_init_LastIconset_33() -> LastIconset_33_SyncCell<u32> {
    LastIconset_33_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static LastIconset_33: std::sync::OnceLock<LastIconset_33_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastIconset_33_get() -> &'static u32 {
    &LastIconset_33.get_or_init(|| unsafe { __static_init_LastIconset_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastIconset_33_get_mut() -> &'static mut u32 {
    let cell = LastIconset_33.get_or_init(|| unsafe { __static_init_LastIconset_33() });
    &mut (*(cell as *const LastIconset_33_SyncCell<u32> as *mut LastIconset_33_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StampPtr_34_SyncCell<T>(T);
impl<T> std::ops::Deref for StampPtr_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StampPtr_34_SyncCell<T> {}
unsafe impl<T> Send for StampPtr_34_SyncCell<T> {}

unsafe fn __static_init_StampPtr_34() -> StampPtr_34_SyncCell<u32> {
    StampPtr_34_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static StampPtr_34: std::sync::OnceLock<StampPtr_34_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StampPtr_34_get() -> &'static u32 {
    &StampPtr_34.get_or_init(|| unsafe { __static_init_StampPtr_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StampPtr_34_get_mut() -> &'static mut u32 {
    let cell = StampPtr_34.get_or_init(|| unsafe { __static_init_StampPtr_34() });
    &mut (*(cell as *const StampPtr_34_SyncCell<u32> as *mut StampPtr_34_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IsTrans_35_SyncCell<T>(T);
impl<T> std::ops::Deref for IsTrans_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IsTrans_35_SyncCell<T> {}
unsafe impl<T> Send for IsTrans_35_SyncCell<T> {}

unsafe fn __static_init_IsTrans_35() -> IsTrans_35_SyncCell<u32> {
    IsTrans_35_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static IsTrans_35: std::sync::OnceLock<IsTrans_35_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IsTrans_35_get() -> &'static u32 {
    &IsTrans_35.get_or_init(|| unsafe { __static_init_IsTrans_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IsTrans_35_get_mut() -> &'static mut u32 {
    let cell = IsTrans_35.get_or_init(|| unsafe { __static_init_IsTrans_35() });
    &mut (*(cell as *const IsTrans_35_SyncCell<u32> as *mut IsTrans_35_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MapPtr_8_SyncCell<T>(T);
impl<T> std::ops::Deref for MapPtr_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MapPtr_8_SyncCell<T> {}
unsafe impl<T> Send for MapPtr_8_SyncCell<T> {}

unsafe fn __static_init_MapPtr_8() -> MapPtr_8_SyncCell<u32> {
    MapPtr_8_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static MapPtr_8: std::sync::OnceLock<MapPtr_8_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MapPtr_8_get() -> &'static u32 {
    &MapPtr_8.get_or_init(|| unsafe { __static_init_MapPtr_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MapPtr_8_get_mut() -> &'static mut u32 {
    let cell = MapPtr_8.get_or_init(|| unsafe { __static_init_MapPtr_8() });
    &mut (*(cell as *const MapPtr_8_SyncCell<u32> as *mut MapPtr_8_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IconWidth_9_SyncCell<T>(T);
impl<T> std::ops::Deref for IconWidth_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IconWidth_9_SyncCell<T> {}
unsafe impl<T> Send for IconWidth_9_SyncCell<T> {}

unsafe fn __static_init_IconWidth_9() -> IconWidth_9_SyncCell<u32> {
    IconWidth_9_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static IconWidth_9: std::sync::OnceLock<IconWidth_9_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IconWidth_9_get() -> &'static u32 {
    &IconWidth_9.get_or_init(|| unsafe { __static_init_IconWidth_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IconWidth_9_get_mut() -> &'static mut u32 {
    let cell = IconWidth_9.get_or_init(|| unsafe { __static_init_IconWidth_9() });
    &mut (*(cell as *const IconWidth_9_SyncCell<u32> as *mut IconWidth_9_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IconHeight_10_SyncCell<T>(T);
impl<T> std::ops::Deref for IconHeight_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IconHeight_10_SyncCell<T> {}
unsafe impl<T> Send for IconHeight_10_SyncCell<T> {}

unsafe fn __static_init_IconHeight_10() -> IconHeight_10_SyncCell<u32> {
    IconHeight_10_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static IconHeight_10: std::sync::OnceLock<IconHeight_10_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IconHeight_10_get() -> &'static u32 {
    &IconHeight_10.get_or_init(|| unsafe { __static_init_IconHeight_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IconHeight_10_get_mut() -> &'static mut u32 {
    let cell = IconHeight_10.get_or_init(|| unsafe { __static_init_IconHeight_10() });
    &mut (*(cell as *const IconHeight_10_SyncCell<u32> as *mut IconHeight_10_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IconSize_11_SyncCell<T>(T);
impl<T> std::ops::Deref for IconSize_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IconSize_11_SyncCell<T> {}
unsafe impl<T> Send for IconSize_11_SyncCell<T> {}

unsafe fn __static_init_IconSize_11() -> IconSize_11_SyncCell<u32> {
    IconSize_11_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static IconSize_11: std::sync::OnceLock<IconSize_11_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IconSize_11_get() -> &'static u32 {
    &IconSize_11.get_or_init(|| unsafe { __static_init_IconSize_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IconSize_11_get_mut() -> &'static mut u32 {
    let cell = IconSize_11.get_or_init(|| unsafe { __static_init_IconSize_11() });
    &mut (*(cell as *const IconSize_11_SyncCell<u32> as *mut IconSize_11_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IconCount_12_SyncCell<T>(T);
impl<T> std::ops::Deref for IconCount_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IconCount_12_SyncCell<T> {}
unsafe impl<T> Send for IconCount_12_SyncCell<T> {}

unsafe fn __static_init_IconCount_12() -> IconCount_12_SyncCell<u32> {
    IconCount_12_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static IconCount_12: std::sync::OnceLock<IconCount_12_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IconCount_12_get() -> &'static u32 {
    &IconCount_12.get_or_init(|| unsafe { __static_init_IconCount_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IconCount_12_get_mut() -> &'static mut u32 {
    let cell = IconCount_12.get_or_init(|| unsafe { __static_init_IconCount_12() });
    &mut (*(cell as *const IconCount_12_SyncCell<u32> as *mut IconCount_12_SyncCell<u32>)).0
}
pub unsafe fn Init_Stamps_36(mut icondata: u32) {
    {
        if ((icondata) == (0_u32)) {
            return;
        }
        if ((*LastIconset_33_get_mut()) == (icondata)) {
            return;
        }
        (*LastIconset_33_get_mut()) = icondata;
        let mut ctl: *mut IControl_Type = ((icondata as usize) as *mut IControl_Type);
        (*IconCount_12_get_mut()) =
            (((*ctl).Count as u16) as u32);
        (*IconWidth_9_get_mut()) =
            (((*ctl).Width as u16) as u32);
        (*IconHeight_10_get_mut()) =
            (((*ctl).Height as u16) as u32);
        (*IconSize_11_get_mut()) =
            ((((*IconWidth_9_get_mut()) as u32).wrapping_mul(
                ((*IconHeight_10_get_mut()) as u32),
            )) as u32);
        (*MapPtr_8_get_mut()) =
            (((icondata as usize).wrapping_add((((*ctl).Map as u32) as usize))) as u32);
        (*StampPtr_34_get_mut()) =
            (((icondata as usize).wrapping_add((((*ctl).Icons as u32) as usize))) as u32);
        (*IsTrans_35_get_mut()) =
            (((icondata as usize).wrapping_add((((*ctl).TransFlag as u32) as usize))) as u32);
    }
}
pub unsafe fn Buffer_Draw_Stamp_37(
    mut this_object: *const c_void,
    mut icondata: *const c_void,
    mut icon: i32,
    mut x_pixel: i32,
    mut y_pixel: i32,
    mut remap: *const c_void,
) {
    let mut modulo: u32 = 0_u32;
    let mut iwidth: u32 = 0_u32;
    let mut doremap: u8 = 0_u8;
    {
        if (icondata).is_null() {
            return;
        }
        let mut icondata32: u32 = ((icondata as usize) as u32);
        if ((*LastIconset_33_get_mut()) != (icondata32)) {
            (unsafe { Init_Stamps_36(icondata32) });
        }
        let mut iconv: u32 = (icon as u32);
        if ((*MapPtr_8_get_mut()) != (0_u32)) {
            let mut mapp: *mut u8 =
                (((*MapPtr_8_get_mut()) as usize) as *mut u8);
            iconv = (((iconv) & (!255_u32)) | ((*mapp.offset((iconv) as isize)) as u32));
        }
        if ((iconv) >= (*IconCount_12_get_mut())) {
            return;
        }
        icon = (iconv as i32);
        doremap = (if (!((remap).is_null())) { 1 } else { 0 } as u8);
        let mut vp: *mut GraphicViewPortClass = (this_object as *mut GraphicViewPortClass);
        let mut base: *mut u8 = ((((*vp).Offset as u32) as usize) as *mut u8);
        let mut bpr: u32 = (((((*vp).Width) + ((*vp).XAdd)) + ((*vp).Pitch)) as u32);
        let mut dst: *mut u8 = base
            .offset((x_pixel as i64) as isize)
            .offset(((y_pixel as i64) * (bpr as i64)) as isize);
        modulo = (bpr).wrapping_sub((*IconWidth_9_get_mut()));
        let mut rows: u32 = (*IconHeight_10_get_mut());
        iwidth = (*IconWidth_9_get_mut());
        let mut srcp: *const u8 = (((*StampPtr_34_get_mut())
            as usize) as *const u8)
            .offset(
                ((iconv)
                    .wrapping_mul((*IconSize_11_get_mut())))
                    as isize,
            );
        if ((doremap as i32) != (0)) {
            let mut rm: *const u8 = (remap as *const u8);
            let mut r: u32 = rows;
            let mut __do_while = true;
            'loop_: while __do_while || (((r.prefix_dec_deref())) != (0_u32)) {
                __do_while = false;
                let mut c: u32 = iwidth;
                let mut __do_while = true;
                'loop__17: while __do_while || (((c.prefix_dec_deref())) != (0_u32)) {
                    __do_while = false;
                    let mut v: u8 = (*rm.offset((*srcp.postfix_inc()) as isize));
                    if ((v as i32) != (0)) {
                        (*dst) = v;
                    }
                    dst.postfix_inc();
                }
                dst = (dst).wrapping_add(modulo as usize);
            }
        } else if (((*((((*IsTrans_35_get_mut())
            .wrapping_add(iconv)) as usize) as *const u8)) as i32)
            == (0))
        {
            let mut groups: u32 = (rows).wrapping_div((4_u32 as u32));
            let mut rowbytes: u32 =
                ((iwidth).wrapping_div((4_u32 as u32))).wrapping_mul((4_u32 as u32));
            let mut g: u32 = groups;
            let mut __do_while = true;
            'loop_: while __do_while || (((g.prefix_dec_deref())) != (0_u32)) {
                __do_while = false;
                {
                    let mut k: i32 = 0;
                    'loop__18: while ((k) != (4)) {
                        'for_body: {
                            {
                                let mut __tmp_5 = { (dst as *mut c_void) };
                                let mut __tmp_6 = { (srcp as *const c_void) };
                                let mut __tmp_7 = { (rowbytes as usize) };
                                if __tmp_7 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_6, __tmp_5, __tmp_7)
                                }
                                __tmp_5
                            };
                            dst = (dst).wrapping_add((rowbytes).wrapping_add(modulo) as usize);
                            srcp = (srcp).wrapping_add(rowbytes as usize);
                        }
                        k.postfix_inc();
                    }
                }
            }
        } else {
            let mut r: u32 = rows;
            let mut __do_while = true;
            'loop_: while __do_while || (((r.prefix_dec_deref())) != (0_u32)) {
                __do_while = false;
                let mut c: u32 = iwidth;
                let mut __do_while = true;
                'loop__19: while __do_while || (((c.prefix_dec_deref())) != (0_u32)) {
                    __do_while = false;
                    let mut v: u8 = (*srcp.postfix_inc());
                    if ((v as i32) != (0)) {
                        (*dst) = v;
                    }
                    dst.postfix_inc();
                }
                dst = (dst).wrapping_add(modulo as usize);
            }
        }
    }
}
pub unsafe fn Buffer_Draw_Stamp_Clip_38(
    mut this_object: *const c_void,
    mut icondata: *const c_void,
    mut icon: i32,
    mut x_pixel: i32,
    mut y_pixel: i32,
    mut remap: *const c_void,
    mut min_x: i32,
    mut min_y: i32,
    mut max_x: i32,
    mut max_y: i32,
) {
    let mut modulo: u32 = 0_u32;
    let mut iwidth: u32 = 0_u32;
    let mut skip: u32 = 0_u32;
    let mut doremap: u8 = 0_u8;
    {
        if (icondata).is_null() {
            return;
        }
        let mut icondata32: u32 = ((icondata as usize) as u32);
        if ((*LastIconset_33_get_mut()) != (icondata32)) {
            (unsafe { Init_Stamps_36(icondata32) });
        }
        let mut iconv: u32 = (icon as u32);
        if ((*MapPtr_8_get_mut()) != (0_u32)) {
            let mut mapp: *mut u8 =
                (((*MapPtr_8_get_mut()) as usize) as *mut u8);
            iconv = (((iconv) & (!255_u32)) | ((*mapp.offset((iconv) as isize)) as u32));
        }
        if ((iconv) >= (*IconCount_12_get_mut())) {
            return;
        }
        icon = (iconv as i32);
        iwidth = (*IconWidth_9_get_mut());
        let mut rows: u32 = (*IconHeight_10_get_mut());
        let mut srcp: *const u8 = (((*StampPtr_34_get_mut())
            as usize) as *const u8)
            .offset(
                ((iconv)
                    .wrapping_mul((*IconSize_11_get_mut())))
                    as isize,
            );
        let mut xp: i32 = (((x_pixel as u32).wrapping_add((min_x as u32))) as i32);
        let mut yp: i32 = (((y_pixel as u32).wrapping_add((min_y as u32))) as i32);
        let mut maxx: i32 = (((max_x as u32).wrapping_add((min_x as u32))) as i32);
        let mut maxy: i32 = (((max_y as u32).wrapping_add((min_y as u32))) as i32);
        if ((xp) >= (maxx)) {
            return;
        }
        if ((yp) >= (maxy)) {
            return;
        }
        if !((((yp as u32)
            .wrapping_add((*IconHeight_10_get_mut())))
            as i32)
            > (min_y))
        {
            return;
        }
        if !((((xp as u32)
            .wrapping_add((*IconWidth_9_get_mut())))
            as i32)
            > (min_x))
        {
            return;
        }
        if !((xp) >= (min_x)) {
            let mut d: u32 = (((min_x) - (xp)) as u32);
            srcp = (srcp).wrapping_add(d as usize);
            iwidth = (iwidth).wrapping_sub(d);
            xp = min_x;
        }
        skip = (*IconWidth_9_get_mut()).wrapping_sub(iwidth);
        if ((((xp as u32).wrapping_add(iwidth)) as i32) > (maxx)) {
            let mut oldw: u32 = iwidth;
            iwidth = (((maxx) - (xp)) as u32);
            skip = (skip).wrapping_add((oldw).wrapping_sub(iwidth));
        }
        if !((yp) >= (min_y)) {
            let mut d: u32 = (((min_y) - (yp)) as u32);
            rows = (rows).wrapping_sub(d);
            srcp = (srcp).wrapping_add(
                (d).wrapping_mul((*IconWidth_9_get_mut()))
                    as usize,
            );
            yp = min_y;
        }
        if ((((yp as u32).wrapping_add(rows)) as i32) > (maxy)) {
            rows = (((maxy) - (yp)) as u32);
        }
        doremap = (if (!((remap).is_null())) { 1 } else { 0 } as u8);
        let mut vp: *mut GraphicViewPortClass = (this_object as *mut GraphicViewPortClass);
        let mut base: *mut u8 = ((((*vp).Offset as u32) as usize) as *mut u8);
        let mut bpr: u32 = (((((*vp).Width) + ((*vp).XAdd)) + ((*vp).Pitch)) as u32);
        let mut dst: *mut u8 = base
            .offset((xp as i64) as isize)
            .offset(((yp as i64) * (bpr as i64)) as isize);
        modulo = (bpr).wrapping_sub(iwidth);
        if ((doremap as i32) != (0)) {
            let mut rm: *const u8 = (remap as *const u8);
            let mut r: u32 = rows;
            let mut __do_while = true;
            'loop_: while __do_while || (((r.prefix_dec_deref())) != (0_u32)) {
                __do_while = false;
                let mut c: u32 = iwidth;
                let mut __do_while = true;
                'loop__20: while __do_while || (((c.prefix_dec_deref())) != (0_u32)) {
                    __do_while = false;
                    let mut v: u8 = (*rm.offset((*srcp.postfix_inc()) as isize));
                    if ((v as i32) != (0)) {
                        (*dst) = v;
                    }
                    dst.postfix_inc();
                }
                dst = (dst).wrapping_add(modulo as usize);
                srcp = (srcp).wrapping_add(skip as usize);
            }
        } else if (((*((((*IsTrans_35_get_mut())
            .wrapping_add(iconv)) as usize) as *const u8)) as i32)
            == (0))
        {
            let mut r: u32 = rows;
            let mut __do_while = true;
            'loop_: while __do_while || (((r.prefix_dec_deref())) != (0_u32)) {
                __do_while = false;
                {
                    let mut __tmp_8 = { (dst as *mut c_void) };
                    let mut __tmp_9 = { (srcp as *const c_void) };
                    let mut __tmp_10 = { (iwidth as usize) };
                    if __tmp_10 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_9, __tmp_8, __tmp_10)
                    }
                    __tmp_8
                };
                dst = (dst).wrapping_add((iwidth).wrapping_add(modulo) as usize);
                srcp = (srcp).wrapping_add((iwidth).wrapping_add(skip) as usize);
            }
        } else {
            let mut r: u32 = rows;
            let mut __do_while = true;
            'loop_: while __do_while || (((r.prefix_dec_deref())) != (0_u32)) {
                __do_while = false;
                let mut c: u32 = iwidth;
                let mut __do_while = true;
                'loop__21: while __do_while || (((c.prefix_dec_deref())) != (0_u32)) {
                    __do_while = false;
                    let mut v: u8 = (*srcp.postfix_inc());
                    if ((v as i32) != (0)) {
                        (*dst) = v;
                    }
                    dst.postfix_inc();
                }
                dst = (dst).wrapping_add(modulo as usize);
                srcp = (srcp).wrapping_add(skip as usize);
            }
        }
    }
}
pub unsafe fn Buffer_Remap_39(
    mut this_object: *mut c_void,
    mut sx: i32,
    mut sy: i32,
    mut width: i32,
    mut height: i32,
    mut remap: *mut c_void,
) {
    let mut x0_pixel: u32 = (sx as u32);
    let mut y0_pixel: u32 = (sy as u32);
    let mut region_width: u32 = (width as u32);
    let mut region_height: u32 = (height as u32);
    let mut x1_pixel: u32 = 0_u32;
    let mut y1_pixel: u32 = 0_u32;
    let mut win_width: u32 = 0_u32;
    let mut counter_x: u32 = 0_u32;
    {
        if (remap).is_null() {
            return;
        }
        let mut vp: *mut GraphicViewPortClass = (this_object as *mut GraphicViewPortClass);
        let mut vpwidth: u32 = ((*vp).Width as u32);
        let mut vpheight: u32 = ((*vp).Height as u32);
        x1_pixel = (x0_pixel).wrapping_add(region_width);
        y1_pixel = (y0_pixel).wrapping_add(region_height);
        let mut code0: u32 = (((((((x0_pixel) >> (31)) & (1_u32)) << (3))
            | (((((x0_pixel).wrapping_sub(((vpwidth).wrapping_add(1_u32)))) >> (31)) & (1_u32))
                << (2)))
            | ((((y0_pixel) >> (31)) & (1_u32)) << (1)))
            | (((y0_pixel).wrapping_sub(((vpheight).wrapping_add(1_u32)))) >> (31)));
        let mut code1: u32 = (((((((x1_pixel) >> (31)) & (1_u32)) << (3))
            | (((((x1_pixel).wrapping_sub(((vpwidth).wrapping_add(1_u32)))) >> (31)) & (1_u32))
                << (2)))
            | ((((y1_pixel) >> (31)) & (1_u32)) << (1)))
            | (((y1_pixel).wrapping_sub(((vpheight).wrapping_add(1_u32)))) >> (31)));
        code0 ^= 5_u32;
        code1 ^= 5_u32;
        if (((code0) & (code1)) != (0_u32)) {
            return;
        }
        if (((code0) | (code1)) != (0_u32)) {
            if (((code0) & (8_u32)) != (0_u32)) {
                x0_pixel = 0_u32;
            }
            if (((code0) & (2_u32)) != (0_u32)) {
                y0_pixel = 0_u32;
            }
            if (((code1) & (4_u32)) != (0_u32)) {
                x1_pixel = ((*vp).Width as u32);
            }
            if (((code1) & (1_u32)) != (0_u32)) {
                y1_pixel = ((*vp).Height as u32);
            }
        }
        let mut dst: *mut u8 = ((((*vp).Offset as u32) as usize) as *mut u8);
        let mut bpr: u32 =
            (((*vp).XAdd as u32).wrapping_add(vpwidth)).wrapping_add(((*vp).Pitch as u32));
        dst = (dst)
            .wrapping_add((((bpr).wrapping_mul(y0_pixel)) as u32).wrapping_add(x0_pixel) as usize);
        let mut wpix: i32 = (((x1_pixel).wrapping_sub(x0_pixel)) as i32);
        if ((wpix) <= (0)) {
            return;
        }
        let mut rowadd: u32 = (bpr).wrapping_sub((wpix as u32));
        let mut rows: i32 = (((y1_pixel).wrapping_sub(y0_pixel)) as i32);
        if ((rows) <= (0)) {
            return;
        }
        let mut remap_bytes: *mut u8 = (remap as *mut u8);
        counter_x = (wpix as u32);
        let mut __do_while = true;
        'loop_: while __do_while || (((rows.prefix_dec_deref())) != (0)) {
            __do_while = false;
            let mut n: u32 = counter_x;
            let mut __do_while = true;
            'loop__22: while __do_while || (((n.prefix_dec_deref())) != (0_u32)) {
                __do_while = false;
                (*dst) = (*remap_bytes.offset((*dst) as isize));
                dst.postfix_inc();
            }
            dst = (dst).wrapping_add(rowadd as usize);
        }
    }
}
pub unsafe fn Apply_XOR_Delta_40(
    mut target: *mut c_char,
    mut delta: *mut c_char,
) -> u32 {
    {
        let mut edi: *mut u8 = (target as *mut u8);
        let mut esi: *const u8 = (delta as *const u8);
        let mut ecx: u32 = 0_u32;
        'loop_: while true {
            let mut eax: u32 = ((*esi.postfix_inc()) as u32);
            if ((eax) == (0_u32)) {
                ecx = ((*esi.postfix_inc()) as u32);
                let mut al: u8 = (*esi.postfix_inc());
                let mut __do_while = true;
                'loop__23: while __do_while || (((ecx.prefix_dec_deref())) != (0_u32)) {
                    __do_while = false;
                    match ({ (al as i32) }, &mut (*edi.postfix_inc())) {
                        (__tmp_11, __tmp_12) => {
                            (*__tmp_12) = (((*__tmp_12) as i32) ^ __tmp_11) as u8;
                        }
                    };
                }
                continue 'loop_;
            }
            if (((eax as i8) as i32) < (0)) {
                eax = (eax).wrapping_sub(128_u32);
                if ((eax) != (0_u32)) {
                    edi = (edi).wrapping_add(eax as usize);
                    continue 'loop_;
                }
                let mut ax: u32 = (((*esi.offset((0) as isize)) as u32)
                    | (((*esi.offset((1) as isize)) as u32) << (8)));
                esi = (esi).wrapping_add((2 as i32) as usize);
                if (((ax as i16) as i32) > (0)) {
                    edi = (edi).wrapping_add(ax as usize);
                    continue 'loop_;
                }
                if ((ax) == (0_u32)) {
                    return 0_u32;
                }
                eax = (ax).wrapping_sub(32768_u32);
                if (((eax) & (16384_u32)) != (0_u32)) {
                    eax = (eax).wrapping_sub(16384_u32);
                    ecx = eax;
                    let mut al: u8 = (*esi.postfix_inc());
                    let mut __do_while = true;
                    'loop__24: while __do_while || (((ecx.prefix_dec_deref())) != (0_u32)) {
                        __do_while = false;
                        match ({ (al as i32) }, &mut (*edi.postfix_inc())) {
                            (__tmp_13, __tmp_14) => {
                                (*__tmp_14) = (((*__tmp_14) as i32) ^ __tmp_13) as u8;
                            }
                        };
                    }
                } else {
                    ecx = eax;
                    let mut __do_while = true;
                    'loop__25: while __do_while || (((ecx.prefix_dec_deref())) != (0_u32)) {
                        __do_while = false;
                        match ({ ((*esi.postfix_inc()) as i32) }, &mut (*edi.postfix_inc())) {
                            (__tmp_15, __tmp_16) => {
                                (*__tmp_16) = (((*__tmp_16) as i32) ^ __tmp_15) as u8;
                            }
                        };
                    }
                }
                continue 'loop_;
            }
            ecx = eax;
            let mut __do_while = true;
            'loop__26: while __do_while || (((ecx.prefix_dec_deref())) != (0_u32)) {
                __do_while = false;
                match ({ ((*esi.postfix_inc()) as i32) }, &mut (*edi.postfix_inc())) {
                    (__tmp_17, __tmp_18) => {
                        (*__tmp_18) = (((*__tmp_18) as i32) ^ __tmp_17) as u8;
                    }
                };
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_DrawMisc_Delta_State {
    pub edi: *mut u8,
    pub esi: *const u8,
    pub ebx: u32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_DrawMisc_DeltaState_41_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_DrawMisc_DeltaState_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_DrawMisc_DeltaState_41_SyncCell<T> {}
unsafe impl<T> Send for CNC_DrawMisc_DeltaState_41_SyncCell<T> {}

unsafe fn __static_init_CNC_DrawMisc_DeltaState_41() -> CNC_DrawMisc_DeltaState_41_SyncCell<CNC_DrawMisc_Delta_State> {
    CNC_DrawMisc_DeltaState_41_SyncCell(unsafe {  <CNC_DrawMisc_Delta_State>::default()
    })
}

/// The static, initialised exactly once.
pub static CNC_DrawMisc_DeltaState_41: std::sync::OnceLock<CNC_DrawMisc_DeltaState_41_SyncCell<CNC_DrawMisc_Delta_State>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_DrawMisc_DeltaState_41_get() -> &'static CNC_DrawMisc_Delta_State {
    &CNC_DrawMisc_DeltaState_41.get_or_init(|| unsafe { __static_init_CNC_DrawMisc_DeltaState_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_DrawMisc_DeltaState_41_get_mut() -> &'static mut CNC_DrawMisc_Delta_State {
    let cell = CNC_DrawMisc_DeltaState_41.get_or_init(|| unsafe { __static_init_CNC_DrawMisc_DeltaState_41() });
    &mut (*(cell as *const CNC_DrawMisc_DeltaState_41_SyncCell<CNC_DrawMisc_Delta_State> as *mut CNC_DrawMisc_DeltaState_41_SyncCell<CNC_DrawMisc_Delta_State>)).0
}
pub unsafe fn CNC_DrawMisc_Delta_Buffer_42(mut nextrow: i32, mut do_xor: i32) {
    let mut edi: *mut u8 =
        (*CNC_DrawMisc_DeltaState_41_get_mut()).edi;
    let mut esi: *const u8 =
        (*CNC_DrawMisc_DeltaState_41_get_mut()).esi;
    let mut ebx: u32 =
        (*CNC_DrawMisc_DeltaState_41_get_mut()).ebx;
    let mut edx: u32 = 0_u32;
    let mut ecx: u32 = 0_u32;
    'loop_: while true {
        let mut eax: u32 = ((*esi.postfix_inc()) as u32);
        if ((eax) == (0_u32)) {
            ecx = ((*esi.postfix_inc()) as u32);
            let mut al: u8 = (*esi.postfix_inc());
            let mut __do_while = true;
            'loop__27: while __do_while || (((ecx.prefix_dec_deref())) != (0_u32)) {
                __do_while = false;
                if (do_xor != 0) {
                    (*edi) = (((*edi) as i32) ^ (al as i32)) as u8;
                } else {
                    (*edi) = al;
                }
                edx.postfix_inc();
                edi.postfix_inc();
                if ((edx) == (ebx)) {
                    edi = (edi).wrapping_sub(edx as usize);
                    edx = 0_u32;
                    edi = (edi).wrapping_add((nextrow as u32) as usize);
                }
            }
            continue 'loop_;
        }
        if (((eax as i8) as i32) < (0)) {
            eax = (eax).wrapping_sub(128_u32);
            if ((eax) != (0_u32)) {
                edi = (edi).wrapping_sub(edx as usize);
                edx = (edx).wrapping_add(eax);
                'loop__28: while ((edx) >= (ebx)) {
                    edx = (edx).wrapping_sub(ebx);
                    edi = (edi).wrapping_add((nextrow as u32) as usize);
                }
                edi = (edi).wrapping_add(edx as usize);
                continue 'loop_;
            }
            let mut ax: u32 = (((*esi.offset((0) as isize)) as u32)
                | (((*esi.offset((1) as isize)) as u32) << (8)));
            esi = (esi).wrapping_add((2 as i32) as usize);
            if (((ax as i16) as i32) > (0)) {
                edi = (edi).wrapping_sub(edx as usize);
                edx = (edx).wrapping_add(ax);
                'loop__29: while ((edx) >= (ebx)) {
                    edx = (edx).wrapping_sub(ebx);
                    edi = (edi).wrapping_add((nextrow as u32) as usize);
                }
                edi = (edi).wrapping_add(edx as usize);
                continue 'loop_;
            }
            if ((ax) == (0_u32)) {
                break;
            }
            eax = (ax).wrapping_sub(32768_u32);
            if (((eax) & (16384_u32)) != (0_u32)) {
                eax = (eax).wrapping_sub(16384_u32);
                ecx = eax;
                let mut al: u8 = (*esi.postfix_inc());
                let mut __do_while = true;
                'loop__30: while __do_while || (((ecx.prefix_dec_deref())) != (0_u32)) {
                    __do_while = false;
                    if (do_xor != 0) {
                        (*edi) = (((*edi) as i32) ^ (al as i32)) as u8;
                    } else {
                        (*edi) = al;
                    }
                    edx.postfix_inc();
                    edi.postfix_inc();
                    if ((edx) == (ebx)) {
                        edi = (edi).wrapping_sub(ebx as usize);
                        edx = 0_u32;
                        edi = (edi).wrapping_add((nextrow as u32) as usize);
                    }
                }
            } else {
                ecx = eax;
                let mut __do_while = true;
                'loop__31: while __do_while || (((ecx.prefix_dec_deref())) != (0_u32)) {
                    __do_while = false;
                    let mut al: u8 = (*esi.postfix_inc());
                    if (do_xor != 0) {
                        (*edi) = (((*edi) as i32) ^ (al as i32)) as u8;
                    } else {
                        (*edi) = al;
                    }
                    edx.postfix_inc();
                    edi.postfix_inc();
                    if ((edx) == (ebx)) {
                        edi = (edi).wrapping_sub(edx as usize);
                        edx = 0_u32;
                        edi = (edi).wrapping_add((nextrow as u32) as usize);
                    }
                }
            }
            continue 'loop_;
        }
        ecx = eax;
        let mut __do_while = true;
        'loop__32: while __do_while || (((ecx.prefix_dec_deref())) != (0_u32)) {
            __do_while = false;
            let mut al: u8 = (*esi.postfix_inc());
            if (do_xor != 0) {
                (*edi) = (((*edi) as i32) ^ (al as i32)) as u8;
            } else {
                (*edi) = al;
            }
            edx.postfix_inc();
            edi.postfix_inc();
            if ((edx) == (ebx)) {
                edi = (edi).wrapping_sub(edx as usize);
                edx = 0_u32;
                edi = (edi).wrapping_add((nextrow as u32) as usize);
            }
        }
    }
    (*CNC_DrawMisc_DeltaState_41_get_mut()).edi = edi;
    (*CNC_DrawMisc_DeltaState_41_get_mut()).esi = esi;
}
pub unsafe fn Apply_XOR_Delta_To_Page_Or_Viewport_43(
    mut target: *mut c_void,
    mut delta: *mut c_void,
    mut width: i32,
    mut nextrow: i32,
    mut copy: i32,
) {
    {
        (*CNC_DrawMisc_DeltaState_41_get_mut()).edi =
            (target as *mut u8);
        (*CNC_DrawMisc_DeltaState_41_get_mut()).esi =
            (delta as *const u8);
        (*CNC_DrawMisc_DeltaState_41_get_mut()).ebx =
            (width as u32);
        if ((copy) == (0)) {
            (unsafe { XOR_Delta_Buffer_44(nextrow) });
        } else {
            (unsafe { Copy_Delta_Buffer_45(nextrow) });
        }
    }
}
pub unsafe fn XOR_Delta_Buffer_44(mut nextrow: i32) {
    {
        (unsafe { CNC_DrawMisc_Delta_Buffer_42(nextrow, 1) });
    }
}
pub unsafe fn Copy_Delta_Buffer_45(mut nextrow: i32) {
    {
        (unsafe { CNC_DrawMisc_Delta_Buffer_42(nextrow, 0) });
    }
}
pub unsafe fn Build_Fading_Table_46(
    mut palette: *const c_void,
    mut dest: *const c_void,
    mut color: i32,
    mut frac: i32,
) -> *mut c_void {
    let mut matchvalue: i32 = 0;
    let mut targetred: u8 = 0_u8;
    let mut targetgreen: u8 = 0_u8;
    let mut targetblue: u8 = 0_u8;
    let mut idealred: u8 = 0_u8;
    let mut idealgreen: u8 = 0_u8;
    let mut idealblue: u8 = 0_u8;
    let mut matchcolor: u8 = 0_u8;
    {
        if ((palette).is_null()) || ((dest).is_null()) {
            return (dest as *mut c_void);
        }
        if ((frac as u32) >= (256_u32)) {
            frac = 255;
        }
        let mut pal: *const u8 = (palette as *const u8);
        let mut out: *mut u8 = (dest as *mut u8);
        let mut color32: u32 = (color as u32);
        targetred = (*pal.offset(((color32).wrapping_mul(3_u32)) as isize));
        targetgreen = (*pal.offset((((color32).wrapping_mul(3_u32)).wrapping_add(1_u32)) as isize));
        targetblue = (*pal.offset((((color32).wrapping_mul(3_u32)).wrapping_add(2_u32)) as isize));
        (*out.postfix_inc()) = 0_u8;
        let mut half: u32 = ((frac as u32) >> (1));
        {
            let mut index: u32 = 1_u32;
            'loop_: while true {
                'for_body: {
                    let mut src: *const u8 = pal.offset(((index).wrapping_mul(3_u32)) as isize);
                    {
                        let mut ax: u16 = (((((((((*src.offset((0) as isize)) as i32)
                            - (targetred as i32))
                            as i8) as i16) as i32)
                            * (((((half) & (255_u32)) as i8) as i16) as i32))
                            << (1)) as u16);
                        idealred =
                            ((((*src.offset((0) as isize)) as i32) - ((ax as i32) >> (8))) as u8);
                    }
                    {
                        let mut ax: u16 = (((((((((*src.offset((1) as isize)) as i32)
                            - (targetgreen as i32))
                            as i8) as i16) as i32)
                            * (((((half) & (255_u32)) as i8) as i16) as i32))
                            << (1)) as u16);
                        idealgreen =
                            ((((*src.offset((1) as isize)) as i32) - ((ax as i32) >> (8))) as u8);
                    }
                    {
                        let mut ax: u16 = (((((((((*src.offset((2) as isize)) as i32)
                            - (targetblue as i32))
                            as i8) as i16) as i32)
                            * (((((half) & (255_u32)) as i8) as i16) as i32))
                            << (1)) as u16);
                        idealblue =
                            ((((*src.offset((2) as isize)) as i32) - ((ax as i32) >> (8))) as u8);
                    }
                    matchcolor = (color32 as u8);
                    matchvalue = -1_i32;
                    let mut bh: u8 = 1_u8;
                    let mut ecx: u32 = 255_u32;
                    let mut scan: *const u8 = pal.offset((3) as isize);
                    let mut perfect: i32 = 0;
                    let mut __do_while = true;
                    'loop__33: while __do_while || (((ecx.prefix_dec_deref())) != (0_u32)) {
                        __do_while = false;
                        if ((bh as i32) == ((index as u8) as i32)) {
                            scan = (scan).wrapping_add((3 as i32) as usize);
                        } else {
                            let mut d0: i32 = (((((*scan.offset((0) as isize)) as i32)
                                - (idealred as i32))
                                as i8) as i32);
                            let mut d1: i32 = (((((*scan.offset((1) as isize)) as i32)
                                - (idealgreen as i32))
                                as i8) as i32);
                            let mut d2: i32 = (((((*scan.offset((2) as isize)) as i32)
                                - (idealblue as i32))
                                as i8) as i32);
                            let mut edx: u32 = ((((d0) * (d0)) as u32)
                                .wrapping_add((((d1) * (d1)) as u32)))
                            .wrapping_add((((d2) * (d2)) as u32));
                            scan = (scan).wrapping_add((3 as i32) as usize);
                            if ((edx) == (0_u32)) {
                                perfect = 1;
                                break;
                            }
                            if ((edx) <= (matchvalue as u32)) {
                                matchvalue = (edx as i32);
                                matchcolor = bh;
                            }
                        }
                        bh.postfix_inc();
                    }
                    if !(perfect != 0) {
                        bh = matchcolor;
                    }
                    matchcolor = bh;
                    (*out.postfix_inc()) = matchcolor;
                    if ((index) == (255_u32)) {
                        break 'loop_;
                    }
                }
                index.postfix_inc();
            }
        }
        return (dest as *mut c_void);
    }
    panic!("ub: non-void function does not return a value")
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentPalette_13_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentPalette_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentPalette_13_SyncCell<T> {}
unsafe impl<T> Send for CurrentPalette_13_SyncCell<T> {}

unsafe fn __static_init_CurrentPalette_13() -> CurrentPalette_13_SyncCell<[u8; 768]> {
    CurrentPalette_13_SyncCell(unsafe {
        [
            255_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        ]

    })
}

/// The static, initialised exactly once.
pub static CurrentPalette_13: std::sync::OnceLock<CurrentPalette_13_SyncCell<[u8; 768]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentPalette_13_get() -> &'static [u8; 768] {
    &CurrentPalette_13.get_or_init(|| unsafe { __static_init_CurrentPalette_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentPalette_13_get_mut() -> &'static mut [u8; 768] {
    let cell = CurrentPalette_13.get_or_init(|| unsafe { __static_init_CurrentPalette_13() });
    &mut (*(cell as *const CurrentPalette_13_SyncCell<[u8; 768]> as *mut CurrentPalette_13_SyncCell<[u8; 768]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PaletteTable_14_SyncCell<T>(T);
impl<T> std::ops::Deref for PaletteTable_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PaletteTable_14_SyncCell<T> {}
unsafe impl<T> Send for PaletteTable_14_SyncCell<T> {}

unsafe fn __static_init_PaletteTable_14() -> PaletteTable_14_SyncCell<[u8; 1024]> {
    PaletteTable_14_SyncCell(unsafe {  [0_u8; 1024]
    })
}

/// The static, initialised exactly once.
pub static PaletteTable_14: std::sync::OnceLock<PaletteTable_14_SyncCell<[u8; 1024]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PaletteTable_14_get() -> &'static [u8; 1024] {
    &PaletteTable_14.get_or_init(|| unsafe { __static_init_PaletteTable_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PaletteTable_14_get_mut() -> &'static mut [u8; 1024] {
    let cell = PaletteTable_14.get_or_init(|| unsafe { __static_init_PaletteTable_14() });
    &mut (*(cell as *const PaletteTable_14_SyncCell<[u8; 1024]> as *mut PaletteTable_14_SyncCell<[u8; 1024]>)).0
}
pub unsafe fn Set_Palette_Range_47(mut palette: *mut c_void) {
    {
        let mut __tmp_19 = { (palette).cast_const() };
        if 768_usize != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_19,
                ((*CurrentPalette_13_get_mut()).as_mut_ptr()
                    as *mut c_void),
                768_usize,
            )
        }
        ((*CurrentPalette_13_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (unsafe { crate::Set_DD_Palette(palette) });
}
pub unsafe fn Bump_Color_49(mut pal: *mut c_void, mut color: i32, mut desired: i32) -> i32 {
    let mut short_color: i16 = (color as i16);
    let mut short_desired: i16 = (desired as i16);
    let mut changed: bool = false;
    {
        let mut changeable: *mut u8 =
            (pal as *mut u8).offset(((3_u32).wrapping_mul(((short_color as u16) as u32))) as isize);
        let mut target: *mut u8 = (pal as *mut u8)
            .offset(((3_u32).wrapping_mul(((short_desired as u16) as u32))) as isize);
        changed = false;
        {
            let mut gun: i32 = 0;
            'loop_: while ((gun) < (3)) {
                'for_body: {
                    let mut al: u8 = (*target);
                    let mut ch: u8 = (*changeable);
                    if ((al as i32) != (ch as i32)) {
                        changed = true;
                        (*changeable) = (((ch as i32) + (1)) as u8);
                        if ((al as i32) < (ch as i32)) {
                            (*changeable) = ((((*changeable) as i32) - (2)) as u8);
                        }
                    }
                    changeable.postfix_inc();
                    target.postfix_inc();
                }
                gun.postfix_inc();
            }
        }
        return if changed { 1 } else { 0 };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Buffer_Put_Pixel_50(
    mut this_object: *mut c_void,
    mut x_pixel: i32,
    mut y_pixel: i32,
    mut color: u8,
) {
    {
        let mut vp: *mut GraphicViewPortClass = (this_object as *mut GraphicViewPortClass);
        let mut offset: u32 = ((*vp).Offset as u32);
        let mut height: u32 = ((*vp).Height as u32);
        let mut width: u32 = ((*vp).Width as u32);
        if ((x_pixel as u32) >= (width)) {
            return;
        }
        offset = (offset).wrapping_add((x_pixel as u32));
        if ((y_pixel as u32) >= (height)) {
            return;
        }
        let mut stride: u32 =
            ((width).wrapping_add(((*vp).XAdd as u32))).wrapping_add(((*vp).Pitch as u32));
        offset = (offset).wrapping_add((stride).wrapping_mul((y_pixel as u32)));
        (*((offset as usize) as *mut u8)) = color;
    }
}
pub unsafe fn Clip_Rect_51(
    mut x: *mut i32,
    mut y: *mut i32,
    mut w: *mut i32,
    mut h: *mut i32,
    mut width: i32,
    mut height: i32,
) -> i32 {
    {
        let mut x0: i32 = (*x);
        let mut y0: i32 = (*y);
        let mut x1: i32 = ((x0) + (*w));
        let mut y1: i32 = ((y0) + (*h));
        let mut code0: u32 = (((((((x0 as u32) >> (31)) & (1_u32)) << (3))
            | (((((((x0) - (width)) - (1)) as u32) >> (31)) & (1_u32)) << (2)))
            | ((((y0 as u32) >> (31)) & (1_u32)) << (1)))
            | (((((y0) - (height)) - (1)) as u32) >> (31)));
        let mut code1: u32 = (((((((x1 as u32) >> (31)) & (1_u32)) << (3))
            | (((((((x1) - (width)) - (1)) as u32) >> (31)) & (1_u32)) << (2)))
            | ((((y1 as u32) >> (31)) & (1_u32)) << (1)))
            | (((((y1) - (height)) - (1)) as u32) >> (31)));
        code0 ^= 5_u32;
        code1 ^= 5_u32;
        if (((code0) & (code1)) != (0_u32)) {
            return -1_i32;
        }
        if (((code0) | (code1)) == (0_u32)) {
            return 0;
        }
        if (((code0) & (8_u32)) != (0_u32)) {
            (*w) += (*x);
            (*x) = 0;
        }
        if (((code0) & (2_u32)) != (0_u32)) {
            (*h) += (*y);
            (*y) = 0;
        }
        if (((code1) & (4_u32)) != (0_u32)) {
            (*w) = ((width) - (*x));
            if ((*w) <= (0)) {
                return -1_i32;
            }
        }
        if (((code1) & (1_u32)) != (0_u32)) {
            (*h) = ((height) - (*y));
            if ((*h) <= (0)) {
                return -1_i32;
            }
        }
        return 1;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Confine_Rect_52(
    mut x: *mut i32,
    mut y: *mut i32,
    mut w: i32,
    mut h: i32,
    mut width: i32,
    mut height: i32,
) -> i32 {
    {
        let mut result: i32 = 0;
        {
            let mut edi: u32 = (((w as u32).wrapping_add(((*x) as u32)))
                .wrapping_sub((width as u32)))
            .wrapping_sub(1_u32);
            let mut esi: u32 = ((-((*x) as i32)) as u32);
            if ((((esi) & (edi)) >> (31)) == (0_u32)) {
                result = 1;
                if ((esi as i32) < (0)) {
                    edi.postfix_inc();
                    (*x) = ((((*x) as u32).wrapping_sub(edi)) as i32);
                } else {
                    (*x) = 0;
                }
            }
        }
        {
            let mut edi: u32 = (((h as u32).wrapping_add(((*y) as u32)))
                .wrapping_sub((height as u32)))
            .wrapping_sub(1_u32);
            let mut esi: u32 = ((-((*y) as i32)) as u32);
            if ((((esi) & (edi)) >> (31)) == (0_u32)) {
                result = 1;
                if ((esi as i32) < (0)) {
                    edi.postfix_inc();
                    (*y) = ((((*y) as u32).wrapping_sub(edi)) as i32);
                } else {
                    (*y) = 0;
                }
            }
        }
        return result;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Buffer_To_Page_53(
    mut x_pixel: i32,
    mut y_pixel: i32,
    mut pixel_width: i32,
    mut pixel_height: i32,
    mut src: *mut c_void,
    mut dest: *mut c_void,
) -> i32 {
    let mut x1_pixel: u32 = 0_u32;
    let mut y1_pixel: u32 = 0_u32;
    let mut scr_x: u32 = 0_u32;
    let mut scr_y: u32 = 0_u32;
    let mut dest_ajust_width: u32 = 0_u32;
    let mut scr_ajust_width: u32 = 0_u32;
    {
        if (src).is_null() {
            return 0;
        }
        let mut dvp: *mut GraphicViewPortClass = (dest as *mut GraphicViewPortClass);
        let mut dbase: *mut u8 = ((((*dvp).Offset as u32) as usize) as *mut u8);
        let mut scrx: u32 = 0_u32;
        let mut scry: u32 = 0_u32;
        let mut x1p: u32 = (x_pixel as u32).wrapping_add((pixel_width as u32));
        let mut y1p: u32 = (y_pixel as u32).wrapping_add((pixel_height as u32));
        let mut code0: u32 = 0_u32;
        let mut code1: u32 = 0_u32;
        code0 = ((((x_pixel as i32) >> (31)) & (1)) as u32).wrapping_mul((8_u32 as u32));
        code0 |= ((((((x_pixel as u32).wrapping_sub(((((*dvp).Width) + (1)) as u32))) as i32)
            >> (31))
            & (1)) as u32)
            .wrapping_mul((4_u32 as u32));
        code0 |= ((((y_pixel as i32) >> (31)) & (1)) as u32).wrapping_mul((2_u32 as u32));
        code0 |= ((((((y_pixel as u32).wrapping_sub(((((*dvp).Height) + (1)) as u32))) as i32)
            >> (31))
            & (1)) as u32);
        code0 ^= 5_u32;
        code1 = ((((x1p as i32) >> (31)) & (1)) as u32).wrapping_mul((8_u32 as u32));
        code1 |= ((((((x1p).wrapping_sub(((((*dvp).Width) + (1)) as u32))) as i32) >> (31)) & (1))
            as u32)
            .wrapping_mul((4_u32 as u32));
        code1 |= ((((y1p as i32) >> (31)) & (1)) as u32).wrapping_mul((2_u32 as u32));
        code1 |= ((((((y1p).wrapping_sub(((((*dvp).Height) + (1)) as u32))) as i32) >> (31)) & (1))
            as u32);
        code1 ^= 5_u32;
        if (((code0) & (code1)) != (0_u32)) {
            return ((((((y1p).wrapping_sub(((((*dvp).Height) + (1)) as u32))) & (!255_u32))
                | ((code0) & (255_u32))) as i32) as i32);
        }
        if (((code0) | (code1)) != (0_u32)) {
            if (((code0) & (8_u32)) != (0_u32)) {
                scrx = ((-(x_pixel as i32)) as u32);
                x_pixel = 0;
            }
            if (((code0) & (2_u32)) != (0_u32)) {
                scry = ((-(y_pixel as i32)) as u32);
                y_pixel = 0;
            }
            if (((code1) & (4_u32)) != (0_u32)) {
                x1p = ((*dvp).Width as u32);
            }
            if (((code1) & (1_u32)) != (0_u32)) {
                y1p = ((*dvp).Height as u32);
            }
        }
        let mut dst_bpr: u32 = (((((*dvp).XAdd) + ((*dvp).Width)) + ((*dvp).Pitch)) as u32);
        let mut dptr: *mut u8 = dbase
            .offset((x_pixel as u32) as isize)
            .offset(((y_pixel as u32).wrapping_mul(dst_bpr)) as isize);
        let mut dest_adj: u32 = ((dst_bpr).wrapping_add((x_pixel as u32))).wrapping_sub(x1p);
        let mut sptr: *mut u8 = (src as *mut u8)
            .offset(((scry).wrapping_mul((pixel_width as u32))) as isize)
            .offset((scrx) as isize);
        let mut scr_adj: u32 =
            ((pixel_width as u32).wrapping_sub(x1p)).wrapping_add((x_pixel as u32));
        let mut rows: i32 = (((y1p).wrapping_sub((y_pixel as u32))) as i32);
        if !((rows) > (0)) {
            return ((x1p as i32) as i32);
        }
        let mut width: i32 = (((x1p).wrapping_sub((x_pixel as u32))) as i32);
        if !((width) > (0)) {
            return (width as i32);
        }
        {
            let mut r: i32 = 0;
            'loop_: while ((r) != (rows)) {
                'for_body: {
                    {
                        let mut __tmp_20 = { (dptr as *mut c_void) };
                        let mut __tmp_21 = { (sptr as *const c_void) };
                        let mut __tmp_22 = { (width as usize) };
                        if __tmp_22 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_21, __tmp_20, __tmp_22)
                        }
                        __tmp_20
                    };
                    sptr = (sptr).wrapping_add((width as u32).wrapping_add(scr_adj) as usize);
                    dptr = (dptr).wrapping_add((width as u32).wrapping_add(dest_adj) as usize);
                }
                r.postfix_inc();
            }
        }
        return (width as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Buffer_Get_Pixel_54(
    mut this_object: *mut c_void,
    mut x_pixel: i32,
    mut y_pixel: i32,
) -> i32 {
    {
        let mut vp: *mut GraphicViewPortClass = (this_object as *mut GraphicViewPortClass);
        let mut offset: u32 = ((*vp).Offset as u32);
        let mut height: u32 = ((*vp).Height as u32);
        let mut width: u32 = ((*vp).Width as u32);
        if ((x_pixel as u32) >= (width)) {
            return x_pixel;
        }
        offset = (offset).wrapping_add((x_pixel as u32));
        if ((y_pixel as u32) >= (height)) {
            return y_pixel;
        }
        let mut stride: u32 =
            ((width).wrapping_add(((*vp).XAdd as u32))).wrapping_add(((*vp).Pitch as u32));
        offset = (offset).wrapping_add((stride).wrapping_mul((y_pixel as u32)));
        return ((*((offset as usize) as *mut u8)) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(Clone, Copy, Default)]
pub struct GraphicBufferClass;
pub unsafe fn __cpp2rust_init_globals() {
    let _ = CachedIcons_2_get();
    *IconSetList_3_get();
    *IconCacheLookup_4_get();
    *CachedIconsDrawn_5_get();
    *UnCachedIconsDrawn_6_get();
    *CacheMemoryExhausted_7_get();
    *LastIconset_33_get();
    *StampPtr_34_get();
    *IsTrans_35_get();
    *MapPtr_8_get();
    *IconWidth_9_get();
    *IconHeight_10_get();
    *IconSize_11_get();
    *IconCount_12_get();
    *CNC_DrawMisc_DeltaState_41_get();
    *CurrentPalette_13_get();
    *PaletteTable_14_get();
}
