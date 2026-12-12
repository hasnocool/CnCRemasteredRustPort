extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct IconCacheClass {
    pub TimesDrawn: i32,
    pub TimesFailed: i32,
    CacheSurface: *mut ::libc::c_void,
    IsCached: i32,
    SurfaceLost: i32,
    DrawFrequency: i32,
    IconSource: *mut ::libc::c_void,
}
impl DefaultConstructibleUnsafe for IconCacheClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).TimesDrawn).write(0_i32);
        (&raw mut (*this).TimesFailed).write(0_i32);
        (&raw mut (*this).CacheSurface).write(std::ptr::null_mut());
        (&raw mut (*this).IsCached).write(0_i32);
        (&raw mut (*this).SurfaceLost).write(0_i32);
        (&raw mut (*this).DrawFrequency).write(0_i32);
        (&raw mut (*this).IconSource).write(std::ptr::null_mut());
        (*this).IsCached = 0;
        (*this).SurfaceLost = 0;
        (*this).DrawFrequency = 0;
        (*this).CacheSurface = std::ptr::null_mut();
        (*this).IconSource = std::ptr::null_mut();
    }
}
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
pub struct tIconSetType {
    pub IconSetPtr: *mut ::libc::c_void,
    pub IconListOffset: i32,
}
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
pub struct IControl_Type {
    pub Width: i16,
    pub Height: i16,
    pub Count: i16,
    pub Allocated: i16,
    pub Size: i32,
    pub Icons: i32,
    pub Palettes: i32,
    pub Remaps: i32,
    pub TransFlag: i32,
    pub Map: i32,
}
impl DestructibleUnsafe for IconCacheClass {
    unsafe fn destroy(this: *mut Self) {}
}
pub static mut CachedIcons_2: std::cell::LazyCell<[IconCacheClass; 500]> =
    std::cell::LazyCell::new(|| unsafe {
        std::array::from_fn::<_, 500, _>(|_| {
            let mut __v: IconCacheClass = <IconCacheClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        })
    });
pub static mut IconSetList_3: std::cell::LazyCell<[tIconSetType; 100]> =
    std::cell::LazyCell::new(|| unsafe { [<tIconSetType>::default(); 100] });
pub static mut IconCacheLookup_4: std::cell::LazyCell<[i16; 3000]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 3000] });
pub static mut CachedIconsDrawn_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UnCachedIconsDrawn_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CacheMemoryExhausted_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn Invalidate_Cached_Icons_15() {}
pub unsafe fn Restore_Cached_Icons_16() {}
pub unsafe fn Register_Icon_Set_17(mut icon_data: *mut ::libc::c_void, mut pre_cache: i32) {}
pub unsafe fn Clear_Icon_Pointers_18() {}
pub unsafe fn Cache_Copy_Icon_19(
    mut icon_ptr: *const ::libc::c_void,
    mut _a1: *mut ::libc::c_void,
    mut _a2: i32,
) {
}
pub unsafe fn Is_Icon_Cached_20(mut icon_data: *const ::libc::c_void, mut icon: i32) -> i32 {
    return -1_i32;
}
pub unsafe fn Get_Icon_Index_21(mut icon_ptr: *mut ::libc::c_void) -> i32 {
    return 0;
}
pub unsafe fn Get_Free_Index_22() -> i32 {
    return 0;
}
pub unsafe fn Cache_New_Icon_23(mut icon_index: i32, mut icon_ptr: *mut ::libc::c_void) -> i32 {
    return -1_i32;
}
pub unsafe fn Get_Free_Cache_Slot_24() -> i32 {
    return -1_i32;
}
impl IconCacheClass {
    pub unsafe fn Draw_It(
        this: *mut Self,
        mut dest_surface: *mut ::libc::c_void,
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
    mut palette: *const ::libc::c_void,
    mut start_idx: i32,
    mut end_idx: i32,
) {
}
pub unsafe fn Buffer_Draw_Line_26(
    mut this_object: *mut ::libc::c_void,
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
                    'loop_: while ((phase) != (2)) {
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
                                    break 'loop_;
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
                let mut __tmp_0 = { (p as *mut ::libc::c_void) };
                let mut __tmp_1 = { (color as i32) };
                let byte_0 = __tmp_0 as *mut u8;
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
static mut _one_time_init_27: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut _clip_table_28: std::cell::LazyCell<[*mut ::libc::c_void; 16]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub unsafe fn Buffer_Fill_Rect_29(
    mut thisptr: *mut ::libc::c_void,
    mut sx: i32,
    mut sy: i32,
    mut dx: i32,
    mut dy: i32,
    mut color: u8,
) {
    let mut this_object: *mut ::libc::c_void = thisptr;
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
        let mut base: *mut u8 = ((((*vp).Offset as u32) as usize) as *mut u8);
        VPwidth = (*vp).Width;
        VPheight = (*vp).Height;
        VPxadd = (((*vp).XAdd) + ((*vp).Pitch));
        VPbpr = ((VPwidth) + (VPxadd));
        let mut eax: i32 = x1_pixel;
        let mut ebx: i32 = y1_pixel;
        let mut ecx: i32 = x2_pixel;
        let mut edx: i32 = y2_pixel;
        if !((eax) >= (ecx)) {
        } else {
            let mut t: i32 = eax;
            eax = ecx;
            ecx = t;
        }
        ecx -= eax;
        if !((ebx) >= (edx)) {
        } else {
            let mut t: i32 = ebx;
            ebx = edx;
            edx = t;
        }
        edx -= ebx;
        ecx += 1;
        edx += 1;
        if ((eax) >= (VPwidth)) {
            return;
        }
        if ((eax as u32) >= (VPwidth as u32)) {
            ecx += eax;
            eax = 0;
        }
        if ((ebx) >= (VPheight)) {
            return;
        }
        if ((ebx as u32) >= (VPheight as u32)) {
            edx += ebx;
            ebx = 0;
        }
        {
            let mut t: i32 = (((VPwidth) - (eax)) - (ecx));
            if !((t) >= (0)) {
                ecx += t;
            }
        }
        {
            let mut t: i32 = (((VPheight) - (ebx)) - (edx));
            if !((t) >= (0)) {
                edx += t;
            }
        }
        if ((ecx) == (0)) || ((edx) == (0)) {
            return;
        }
        if ((ecx as u32) > (VPwidth as u32)) {
            return;
        }
        if ((edx as u32) > (VPheight as u32)) {
            return;
        }
        let mut dst: *mut u8 = base
            .offset((eax as u32) as isize)
            .offset(((ebx as u32).wrapping_mul((VPbpr as u32))) as isize);
        let mut row_adj: i32 = ((VPxadd) - ((ecx) - (VPwidth)));
        {
            let mut r: i32 = 0;
            'loop_: while ((r) != (edx)) {
                'for_body: {
                    {
                        let mut __tmp_2 = { (dst as *mut ::libc::c_void) };
                        let mut __tmp_3 = { (color as i32) };
                        let byte_0 = __tmp_2 as *mut u8;
                        for offset in 0..(ecx as usize) {
                            *byte_0.offset(offset as isize) = __tmp_3 as u8;
                        }
                        __tmp_2
                    };
                    dst = (dst).wrapping_add((ecx as u32).wrapping_add((row_adj as u32)) as usize);
                }
                r.postfix_inc();
            }
        }
    }
}
pub unsafe fn Buffer_Clear_30(mut this_object: *mut ::libc::c_void, mut color: u8) {
    let mut local_color: u32 = (color as u32);
    {
        let mut vp: *mut GraphicViewPortClass = (this_object as *mut GraphicViewPortClass);
        let mut dst: *mut u8 = ((((*vp).Offset as u32) as usize) as *mut u8);
        let mut width: u32 = ((*vp).Width as u32);
        let mut xadd: u32 = ((((*vp).XAdd) + ((*vp).Pitch)) as u32);
        let mut h: u32 = ((*vp).Height as u32);
        let mut __do_while = true;
        'loop_: while __do_while || ((*h.prefix_dec()) != (0_u32)) {
            __do_while = false;
            {
                let mut __tmp_4 = { (dst as *mut ::libc::c_void) };
                let mut __tmp_5 = { (color as i32) };
                let byte_0 = __tmp_4 as *mut u8;
                for offset in 0..(width as usize) {
                    *byte_0.offset(offset as isize) = __tmp_5 as u8;
                }
                __tmp_4
            };
            dst = (dst).wrapping_add((width).wrapping_add(xadd) as usize);
        }
    }
}
pub unsafe fn Linear_Blit_To_Linear_31(
    mut this_object: *mut ::libc::c_void,
    mut dest: *mut ::libc::c_void,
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
                                'loop_: while ((c) >= (0)) {
                                    'for_body: {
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
                            'loop_: while ((c) >= (0)) {
                                'for_body: {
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
                            'loop_: while ((c) != (width)) {
                                'for_body: {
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
                            let mut __tmp_6 = { (dp as *mut ::libc::c_void) };
                            let mut __tmp_7 = { (sp as *const ::libc::c_void) };
                            let mut __tmp_8 = { (width as usize) };
                            if __tmp_8 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_7, __tmp_6, __tmp_8)
                            }
                            __tmp_6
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
    mut this_object: *mut ::libc::c_void,
    mut dest: *mut ::libc::c_void,
    mut src_x: i32,
    mut src_y: i32,
    mut dst_x: i32,
    mut dst_y: i32,
    mut src_width: i32,
    mut src_height: i32,
    mut dst_width: i32,
    mut dst_height: i32,
    mut trans: i32,
    mut remap: *mut libc::c_char,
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
                        'loop_: while ((cx) != (cols)) {
                            'for_body: {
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
pub static mut LastIconset_33: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut StampPtr_34: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut IsTrans_35: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut MapPtr_8: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut IconWidth_9: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut IconHeight_10: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut IconSize_11: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut IconCount_12: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub unsafe fn Init_Stamps_36(mut icondata: u32) {
    {
        if ((icondata) == (0_u32)) {
            return;
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastIconset_33)) == (icondata)) {
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastIconset_33)) = icondata;
        let mut ctl: *mut IControl_Type = ((icondata as usize) as *mut IControl_Type);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IconCount_12)) =
            (((*ctl).Count as u16) as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IconWidth_9)) =
            (((*ctl).Width as u16) as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IconHeight_10)) =
            (((*ctl).Height as u16) as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IconSize_11)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IconWidth_9))
                .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut IconHeight_10)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MapPtr_8)) =
            (icondata).wrapping_add(((*ctl).Map as u32));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StampPtr_34)) =
            (icondata).wrapping_add(((*ctl).Icons as u32));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTrans_35)) =
            (icondata).wrapping_add(((*ctl).TransFlag as u32));
    }
}
pub unsafe fn Buffer_Draw_Stamp_37(
    mut this_object: *const ::libc::c_void,
    mut icondata: *const ::libc::c_void,
    mut icon: i32,
    mut x_pixel: i32,
    mut y_pixel: i32,
    mut remap: *const ::libc::c_void,
) {
    let mut modulo: u32 = 0_u32;
    let mut iwidth: u32 = 0_u32;
    let mut doremap: u8 = 0_u8;
    {
        if (icondata).is_null() {
            return;
        }
        let mut icondata32: u32 = ((icondata as usize) as u32);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastIconset_33)) != (icondata32)) {
            (unsafe { Init_Stamps_36(icondata32) });
        }
        let mut iconv: u32 = (icon as u32);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapPtr_8)) != (0_u32)) {
            let mut mapp: *mut u8 =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut MapPtr_8)) as usize) as *mut u8);
            iconv = (((iconv) & (!255_u32)) | ((*mapp.offset((iconv) as isize)) as u32));
        }
        if ((iconv) >= (*std::cell::LazyCell::force_mut(&mut *&raw mut IconCount_12))) {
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
        modulo = (bpr).wrapping_sub((*std::cell::LazyCell::force_mut(&mut *&raw mut IconWidth_9)));
        let mut rows: u32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut IconHeight_10));
        iwidth = (*std::cell::LazyCell::force_mut(&mut *&raw mut IconWidth_9));
        let mut srcp: *const u8 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut StampPtr_34))
            as usize) as *const u8)
            .offset(
                ((iconv)
                    .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut IconSize_11))))
                    as isize,
            );
        if ((doremap as i32) != (0)) {
            let mut rm: *const u8 = (remap as *const u8);
            let mut r: u32 = rows;
            let mut __do_while = true;
            'loop_: while __do_while || ((*r.prefix_dec()) != (0_u32)) {
                __do_while = false;
                let mut c: u32 = iwidth;
                let mut __do_while = true;
                'loop_: while __do_while || ((*c.prefix_dec()) != (0_u32)) {
                    __do_while = false;
                    let mut v: u8 = (*rm.offset((*srcp.postfix_inc()) as isize));
                    if ((v as i32) != (0)) {
                        (*dst) = v;
                    }
                    dst.postfix_inc();
                }
                dst = (dst).wrapping_add(modulo as usize);
            }
        } else if (((*((((*std::cell::LazyCell::force_mut(&mut *&raw mut IsTrans_35))
            .wrapping_add(iconv)) as usize) as *const u8)) as i32)
            == (0))
        {
            let mut groups: u32 = (rows).wrapping_div((4_u32 as u32));
            let mut rowbytes: u32 =
                ((iwidth).wrapping_div((4_u32 as u32))).wrapping_mul((4_u32 as u32));
            let mut g: u32 = groups;
            let mut __do_while = true;
            'loop_: while __do_while || ((*g.prefix_dec()) != (0_u32)) {
                __do_while = false;
                {
                    let mut k: i32 = 0;
                    'loop_: while ((k) != (4)) {
                        'for_body: {
                            {
                                let mut __tmp_9 = { (dst as *mut ::libc::c_void) };
                                let mut __tmp_10 = { (srcp as *const ::libc::c_void) };
                                let mut __tmp_11 = { (rowbytes as usize) };
                                if __tmp_11 != 0 {
                                    ::std::ptr::copy_nonoverlapping(__tmp_10, __tmp_9, __tmp_11)
                                }
                                __tmp_9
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
            'loop_: while __do_while || ((*r.prefix_dec()) != (0_u32)) {
                __do_while = false;
                let mut c: u32 = iwidth;
                let mut __do_while = true;
                'loop_: while __do_while || ((*c.prefix_dec()) != (0_u32)) {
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
    mut this_object: *const ::libc::c_void,
    mut icondata: *const ::libc::c_void,
    mut icon: i32,
    mut x_pixel: i32,
    mut y_pixel: i32,
    mut remap: *const ::libc::c_void,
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
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastIconset_33)) != (icondata32)) {
            (unsafe { Init_Stamps_36(icondata32) });
        }
        let mut iconv: u32 = (icon as u32);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapPtr_8)) != (0_u32)) {
            let mut mapp: *mut u8 =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut MapPtr_8)) as usize) as *mut u8);
            iconv = (((iconv) & (!255_u32)) | ((*mapp.offset((iconv) as isize)) as u32));
        }
        if ((iconv) >= (*std::cell::LazyCell::force_mut(&mut *&raw mut IconCount_12))) {
            return;
        }
        icon = (iconv as i32);
        iwidth = (*std::cell::LazyCell::force_mut(&mut *&raw mut IconWidth_9));
        let mut rows: u32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut IconHeight_10));
        let mut srcp: *const u8 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut StampPtr_34))
            as usize) as *const u8)
            .offset(
                ((iconv)
                    .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut IconSize_11))))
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
            .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut IconHeight_10))))
            as i32)
            > (min_y))
        {
            return;
        }
        if !((((xp as u32)
            .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut IconWidth_9))))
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
        skip = (*std::cell::LazyCell::force_mut(&mut *&raw mut IconWidth_9)).wrapping_sub(iwidth);
        if ((((xp as u32).wrapping_add(iwidth)) as i32) > (maxx)) {
            let mut oldw: u32 = iwidth;
            iwidth = (((maxx) - (xp)) as u32);
            skip = (skip).wrapping_add((oldw).wrapping_sub(iwidth));
        }
        if !((yp) >= (min_y)) {
            let mut d: u32 = (((min_y) - (yp)) as u32);
            rows = (rows).wrapping_sub(d);
            srcp = (srcp).wrapping_add(
                (d).wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut IconWidth_9)))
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
            'loop_: while __do_while || ((*r.prefix_dec()) != (0_u32)) {
                __do_while = false;
                let mut c: u32 = iwidth;
                let mut __do_while = true;
                'loop_: while __do_while || ((*c.prefix_dec()) != (0_u32)) {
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
        } else if (((*((((*std::cell::LazyCell::force_mut(&mut *&raw mut IsTrans_35))
            .wrapping_add(iconv)) as usize) as *const u8)) as i32)
            == (0))
        {
            let mut r: u32 = rows;
            let mut __do_while = true;
            'loop_: while __do_while || ((*r.prefix_dec()) != (0_u32)) {
                __do_while = false;
                {
                    let mut __tmp_12 = { (dst as *mut ::libc::c_void) };
                    let mut __tmp_13 = { (srcp as *const ::libc::c_void) };
                    let mut __tmp_14 = { (iwidth as usize) };
                    if __tmp_14 != 0 {
                        ::std::ptr::copy_nonoverlapping(__tmp_13, __tmp_12, __tmp_14)
                    }
                    __tmp_12
                };
                dst = (dst).wrapping_add((iwidth).wrapping_add(modulo) as usize);
                srcp = (srcp).wrapping_add((iwidth).wrapping_add(skip) as usize);
            }
        } else {
            let mut r: u32 = rows;
            let mut __do_while = true;
            'loop_: while __do_while || ((*r.prefix_dec()) != (0_u32)) {
                __do_while = false;
                let mut c: u32 = iwidth;
                let mut __do_while = true;
                'loop_: while __do_while || ((*c.prefix_dec()) != (0_u32)) {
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
    mut this_object: *mut ::libc::c_void,
    mut sx: i32,
    mut sy: i32,
    mut width: i32,
    mut height: i32,
    mut remap: *mut ::libc::c_void,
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
        let mut base: *mut u8 = ((((*vp).Offset as u32) as usize) as *mut u8);
        x1_pixel = (x0_pixel).wrapping_add(region_width);
        y1_pixel = (y0_pixel).wrapping_add(region_height);
        let mut code0: u32 = 0_u32;
        let mut code1: u32 = 0_u32;
        code0 = ((((x0_pixel as i32) >> (31)) & (1)) as u32).wrapping_mul((8_u32 as u32));
        code0 |= ((((((x0_pixel).wrapping_sub(((((*vp).Width) + (1)) as u32))) as i32) >> (31))
            & (1)) as u32)
            .wrapping_mul((4_u32 as u32));
        code0 |= ((((y0_pixel as i32) >> (31)) & (1)) as u32).wrapping_mul((2_u32 as u32));
        code0 |= ((((((y0_pixel).wrapping_sub(((((*vp).Height) + (1)) as u32))) as i32) >> (31))
            & (1)) as u32);
        code0 ^= 5_u32;
        code1 = ((((x1_pixel as i32) >> (31)) & (1)) as u32).wrapping_mul((8_u32 as u32));
        code1 |= ((((((x1_pixel).wrapping_sub(((((*vp).Width) + (1)) as u32))) as i32) >> (31))
            & (1)) as u32)
            .wrapping_mul((4_u32 as u32));
        code1 |= ((((y1_pixel as i32) >> (31)) & (1)) as u32).wrapping_mul((2_u32 as u32));
        code1 |= ((((((y1_pixel).wrapping_sub(((((*vp).Height) + (1)) as u32))) as i32) >> (31))
            & (1)) as u32);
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
        let mut bpr: u32 = (((((*vp).XAdd) + ((*vp).Width)) + ((*vp).Pitch)) as u32);
        let mut w: i32 = (((x1_pixel).wrapping_sub(x0_pixel)) as i32);
        if !((w) > (0)) {
            return;
        }
        let mut h: i32 = (((y1_pixel).wrapping_sub(y0_pixel)) as i32);
        if !((h) > (0)) {
            return;
        }
        let mut dst: *mut u8 = base
            .offset((x0_pixel) as isize)
            .offset(((y0_pixel).wrapping_mul(bpr)) as isize);
        let mut rm: *const u8 = (remap as *const u8);
        {
            let mut r: i32 = 0;
            'loop_: while ((r) != (h)) {
                'for_body: {
                    let mut row: *mut u8 = dst;
                    {
                        let mut c: i32 = 0;
                        'loop_: while ((c) != (w)) {
                            'for_body: {
                                (*row.offset((c) as isize)) =
                                    (*rm.offset((*row.offset((c) as isize)) as isize));
                            }
                            c.postfix_inc();
                        }
                    }
                    dst = (dst).wrapping_add(bpr as usize);
                }
                r.postfix_inc();
            }
        }
    }
}
pub unsafe fn Apply_XOR_Delta_40(
    mut target: *mut libc::c_char,
    mut delta: *mut libc::c_char,
) -> u32 {
    {
        let mut dst: *mut u8 = (target as *mut u8);
        let mut src: *const u8 = (delta as *const u8);
        'loop_: while true {
            let mut op: u32 = ((*src.postfix_inc()) as u32);
            if ((op) == (0_u32)) {
                let mut count: u32 = ((*src.postfix_inc()) as u32);
                let mut val: u8 = (*src.postfix_inc());
                let mut __do_while = true;
                'loop_: while __do_while || ((*count.prefix_dec()) != (0_u32)) {
                    __do_while = false;
                    match ({ (val as i32) }, &mut (*dst.postfix_inc())) {
                        (__tmp_15, __tmp_16) => {
                            (*__tmp_16) = (((*__tmp_16) as i32) ^ __tmp_15) as u8;
                        }
                    };
                }
            } else if (((op as i8) as i32) > (0)) {
                let mut count: u32 = op;
                let mut __do_while = true;
                'loop_: while __do_while || ((*count.prefix_dec()) != (0_u32)) {
                    __do_while = false;
                    match ({ ((*src.postfix_inc()) as i32) }, &mut (*dst.postfix_inc())) {
                        (__tmp_17, __tmp_18) => {
                            (*__tmp_18) = (((*__tmp_18) as i32) ^ __tmp_17) as u8;
                        }
                    };
                }
            } else {
                let mut eax: u32 = (op).wrapping_sub((128_u32 as u32));
                if ((eax) != (0_u32)) {
                    dst = (dst).wrapping_add(eax as usize);
                    continue 'loop_;
                }
                let mut word: u32 = ((*src.offset((0) as isize)) as u32).wrapping_add(
                    ((*src.offset((1) as isize)) as u32).wrapping_mul((256_u32 as u32)),
                );
                src = (src).wrapping_add((2 as i32) as usize);
                if (((word as i16) as i32) > (0)) {
                    dst = (dst).wrapping_add(word as usize);
                    continue 'loop_;
                }
                if ((word) == (0_u32)) {
                    break;
                }
                eax = (word).wrapping_sub((32768_u32 as u32));
                if (((eax) & (16384_u32)) == (0_u32)) {
                    let mut count: u32 = eax;
                    let mut __do_while = true;
                    'loop_: while __do_while || ((*count.prefix_dec()) != (0_u32)) {
                        __do_while = false;
                        match ({ ((*src.postfix_inc()) as i32) }, &mut (*dst.postfix_inc())) {
                            (__tmp_19, __tmp_20) => {
                                (*__tmp_20) = (((*__tmp_20) as i32) ^ __tmp_19) as u8;
                            }
                        };
                    }
                } else {
                    eax = (eax).wrapping_sub((16384_u32 as u32));
                    let mut count: u32 = eax;
                    let mut val: u8 = (*src.postfix_inc());
                    let mut __do_while = true;
                    'loop_: while __do_while || ((*count.prefix_dec()) != (0_u32)) {
                        __do_while = false;
                        match ({ (val as i32) }, &mut (*dst.postfix_inc())) {
                            (__tmp_21, __tmp_22) => {
                                (*__tmp_22) = (((*__tmp_22) as i32) ^ __tmp_21) as u8;
                            }
                        };
                    }
                }
            };
        }
        return 0_u32;
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut cnc_delta_dst_41: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut cnc_delta_src_42: std::cell::LazyCell<*const u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut cnc_delta_width_43: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn Apply_XOR_Delta_To_Page_Or_Viewport_44(
    mut target: *mut ::libc::c_void,
    mut delta: *mut ::libc::c_void,
    mut width: i32,
    mut nextrow: i32,
    mut copy: i32,
) {
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_delta_dst_41)) = (target as *mut u8);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_delta_src_42)) = (delta as *const u8);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_delta_width_43)) = width;
        if ((copy) == (0)) {
            (unsafe { XOR_Delta_Buffer_45(nextrow) });
        } else {
            (unsafe { Copy_Delta_Buffer_46(nextrow) });
        }
    }
}
pub unsafe fn XOR_Delta_Buffer_45(mut nextrow: i32) {
    {
        let mut dst: *mut u8 = (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_delta_dst_41));
        let mut src: *const u8 = (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_delta_src_42));
        let mut col: u32 = 0_u32;
        let mut width: u32 =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_delta_width_43)) as u32);
        'loop_: while true {
            let mut op: u32 = ((*src.postfix_inc()) as u32);
            if ((op) == (0_u32)) {
                let mut count: u32 = ((*src.postfix_inc()) as u32);
                let mut val: u8 = (*src.postfix_inc());
                let mut __do_while = true;
                'loop_: while __do_while || ((*count.prefix_dec()) != (0_u32)) {
                    __do_while = false;
                    (*dst) = (((*dst) as i32) ^ (val as i32)) as u8;
                    col.postfix_inc();
                    dst.postfix_inc();
                    if ((col) == (width)) {
                        dst = (dst).wrapping_sub(col as usize);
                        col = 0_u32;
                        dst = (dst).wrapping_add((nextrow as u32) as usize);
                    }
                }
            } else if (((op as i8) as i32) > (0)) {
                let mut count: u32 = op;
                let mut __do_while = true;
                'loop_: while __do_while || ((*count.prefix_dec()) != (0_u32)) {
                    __do_while = false;
                    let mut val: u8 = (*src.postfix_inc());
                    (*dst) = (((*dst) as i32) ^ (val as i32)) as u8;
                    col.postfix_inc();
                    dst.postfix_inc();
                    if ((col) == (width)) {
                        dst = (dst).wrapping_sub(col as usize);
                        col = 0_u32;
                        dst = (dst).wrapping_add((nextrow as u32) as usize);
                    }
                }
            } else {
                let mut eax: u32 = (op).wrapping_sub((128_u32 as u32));
                if ((eax) != (0_u32)) {
                    dst = (dst).wrapping_sub(col as usize);
                    col = (col).wrapping_add(eax);
                    'loop_: while ((col) >= (width)) {
                        col = (col).wrapping_sub(width);
                        dst = (dst).wrapping_add((nextrow as u32) as usize);
                    }
                    dst = (dst).wrapping_add(col as usize);
                    continue 'loop_;
                }
                let mut word: u32 = ((*src.offset((0) as isize)) as u32).wrapping_add(
                    ((*src.offset((1) as isize)) as u32).wrapping_mul((256_u32 as u32)),
                );
                src = (src).wrapping_add((2 as i32) as usize);
                if (((word as i16) as i32) > (0)) {
                    dst = (dst).wrapping_sub(col as usize);
                    col = (col).wrapping_add(word);
                    'loop_: while ((col) >= (width)) {
                        col = (col).wrapping_sub(width);
                        dst = (dst).wrapping_add((nextrow as u32) as usize);
                    }
                    dst = (dst).wrapping_add(col as usize);
                    continue 'loop_;
                }
                if ((word) == (0_u32)) {
                    break;
                }
                eax = (word).wrapping_sub((32768_u32 as u32));
                if (((eax) & (16384_u32)) == (0_u32)) {
                    let mut count: u32 = eax;
                    let mut __do_while = true;
                    'loop_: while __do_while || ((*count.prefix_dec()) != (0_u32)) {
                        __do_while = false;
                        let mut val: u8 = (*src.postfix_inc());
                        (*dst) = (((*dst) as i32) ^ (val as i32)) as u8;
                        col.postfix_inc();
                        dst.postfix_inc();
                        if ((col) == (width)) {
                            dst = (dst).wrapping_sub(col as usize);
                            col = 0_u32;
                            dst = (dst).wrapping_add((nextrow as u32) as usize);
                        }
                    }
                } else {
                    eax = (eax).wrapping_sub((16384_u32 as u32));
                    let mut count: u32 = eax;
                    let mut val: u8 = (*src.postfix_inc());
                    let mut __do_while = true;
                    'loop_: while __do_while || ((*count.prefix_dec()) != (0_u32)) {
                        __do_while = false;
                        (*dst) = (((*dst) as i32) ^ (val as i32)) as u8;
                        col.postfix_inc();
                        dst.postfix_inc();
                        if ((col) == (width)) {
                            dst = (dst).wrapping_sub(col as usize);
                            col = 0_u32;
                            dst = (dst).wrapping_add((nextrow as u32) as usize);
                        }
                    }
                }
            };
        }
    }
}
pub unsafe fn Copy_Delta_Buffer_46(mut nextrow: i32) {
    {
        let mut dst: *mut u8 = (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_delta_dst_41));
        let mut src: *const u8 = (*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_delta_src_42));
        let mut col: u32 = 0_u32;
        let mut width: u32 =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut cnc_delta_width_43)) as u32);
        'loop_: while true {
            let mut op: u32 = ((*src.postfix_inc()) as u32);
            if ((op) == (0_u32)) {
                let mut count: u32 = ((*src.postfix_inc()) as u32);
                let mut val: u8 = (*src.postfix_inc());
                let mut __do_while = true;
                'loop_: while __do_while || ((*count.prefix_dec()) != (0_u32)) {
                    __do_while = false;
                    (*dst) = val;
                    col.postfix_inc();
                    dst.postfix_inc();
                    if ((col) == (width)) {
                        dst = (dst).wrapping_sub(col as usize);
                        col = 0_u32;
                        dst = (dst).wrapping_add((nextrow as u32) as usize);
                    }
                }
            } else if (((op as i8) as i32) > (0)) {
                let mut count: u32 = op;
                let mut __do_while = true;
                'loop_: while __do_while || ((*count.prefix_dec()) != (0_u32)) {
                    __do_while = false;
                    let mut val: u8 = (*src.postfix_inc());
                    (*dst) = val;
                    col.postfix_inc();
                    dst.postfix_inc();
                    if ((col) == (width)) {
                        dst = (dst).wrapping_sub(col as usize);
                        col = 0_u32;
                        dst = (dst).wrapping_add((nextrow as u32) as usize);
                    }
                }
            } else {
                let mut eax: u32 = (op).wrapping_sub((128_u32 as u32));
                if ((eax) != (0_u32)) {
                    dst = (dst).wrapping_sub(col as usize);
                    col = (col).wrapping_add(eax);
                    'loop_: while ((col) >= (width)) {
                        col = (col).wrapping_sub(width);
                        dst = (dst).wrapping_add((nextrow as u32) as usize);
                    }
                    dst = (dst).wrapping_add(col as usize);
                    continue 'loop_;
                }
                let mut word: u32 = ((*src.offset((0) as isize)) as u32).wrapping_add(
                    ((*src.offset((1) as isize)) as u32).wrapping_mul((256_u32 as u32)),
                );
                src = (src).wrapping_add((2 as i32) as usize);
                if (((word as i16) as i32) > (0)) {
                    dst = (dst).wrapping_sub(col as usize);
                    col = (col).wrapping_add(word);
                    'loop_: while ((col) >= (width)) {
                        col = (col).wrapping_sub(width);
                        dst = (dst).wrapping_add((nextrow as u32) as usize);
                    }
                    dst = (dst).wrapping_add(col as usize);
                    continue 'loop_;
                }
                if ((word) == (0_u32)) {
                    break;
                }
                eax = (word).wrapping_sub((32768_u32 as u32));
                if (((eax) & (16384_u32)) == (0_u32)) {
                    let mut count: u32 = eax;
                    let mut __do_while = true;
                    'loop_: while __do_while || ((*count.prefix_dec()) != (0_u32)) {
                        __do_while = false;
                        let mut val: u8 = (*src.postfix_inc());
                        (*dst) = val;
                        col.postfix_inc();
                        dst.postfix_inc();
                        if ((col) == (width)) {
                            dst = (dst).wrapping_sub(col as usize);
                            col = 0_u32;
                            dst = (dst).wrapping_add((nextrow as u32) as usize);
                        }
                    }
                } else {
                    eax = (eax).wrapping_sub((16384_u32 as u32));
                    let mut count: u32 = eax;
                    let mut val: u8 = (*src.postfix_inc());
                    let mut __do_while = true;
                    'loop_: while __do_while || ((*count.prefix_dec()) != (0_u32)) {
                        __do_while = false;
                        (*dst) = val;
                        col.postfix_inc();
                        dst.postfix_inc();
                        if ((col) == (width)) {
                            dst = (dst).wrapping_sub(col as usize);
                            col = 0_u32;
                            dst = (dst).wrapping_add((nextrow as u32) as usize);
                        }
                    }
                }
            };
        }
    }
}
pub unsafe fn Build_Fading_Table_47(
    mut palette: *const ::libc::c_void,
    mut dest: *const ::libc::c_void,
    mut color: i32,
    mut frac: i32,
) -> *mut ::libc::c_void {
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
            return (dest as *mut ::libc::c_void);
        }
        let mut fracv: u32 = (frac as u32);
        if ((fracv) >= (256_u32)) {
            fracv = 255_u32;
        }
        let mut pal: *const u8 = (palette as *const u8);
        let mut dst: *mut u8 = (dest as *mut u8);
        let mut tgt: *const u8 = pal.offset(((3_u32 as u32).wrapping_mul((color as u32))) as isize);
        targetred = (*tgt.offset((0) as isize));
        targetgreen = (*tgt.offset((1) as isize));
        targetblue = (*tgt.offset((2) as isize));
        (*dst.offset((0) as isize)) = 0_u8;
        let mut outp: *mut u8 = dst.offset((1) as isize);
        let mut half: i32 = (((fracv).wrapping_div((2_u32 as u32))) as i32);
        {
            let mut idx: i32 = 1;
            'loop_: while ((idx) != (256)) {
                'for_body: {
                    let mut src: *const u8 =
                        pal.offset(((3_u32 as u32).wrapping_mul((idx as u32))) as isize);
                    {
                        let mut d: i32 = ((((((*src.offset((0) as isize)) as i32)
                            - (targetred as i32)) as u8)
                            as i8) as i32);
                        let mut ax: u16 = (((d) * (half)) as u16);
                        ax = (((ax as u32).wrapping_mul((2_u32 as u32))) as u16);
                        idealred = ((((*src.offset((0) as isize)) as u32)
                            .wrapping_sub(((ax as u32).wrapping_div((256_u32 as u32)))))
                            as u8);
                    }
                    {
                        let mut d: i32 = ((((((*src.offset((1) as isize)) as i32)
                            - (targetgreen as i32))
                            as u8) as i8) as i32);
                        let mut ax: u16 = (((d) * (half)) as u16);
                        ax = (((ax as u32).wrapping_mul((2_u32 as u32))) as u16);
                        idealgreen = ((((*src.offset((1) as isize)) as u32)
                            .wrapping_sub(((ax as u32).wrapping_div((256_u32 as u32)))))
                            as u8);
                    }
                    {
                        let mut d: i32 = ((((((*src.offset((2) as isize)) as i32)
                            - (targetblue as i32))
                            as u8) as i8) as i32);
                        let mut ax: u16 = (((d) * (half)) as u16);
                        ax = (((ax as u32).wrapping_mul((2_u32 as u32))) as u16);
                        idealblue = ((((*src.offset((2) as isize)) as u32)
                            .wrapping_sub(((ax as u32).wrapping_div((256_u32 as u32)))))
                            as u8);
                    }
                    matchcolor = (color as u8);
                    matchvalue = -1_i32;
                    {
                        let mut bh: i32 = 1;
                        'loop_: while ((bh) != (256)) {
                            'for_body: {
                                if ((bh) == (idx)) {
                                    break 'for_body;
                                }
                                let mut entry: *const u8 =
                                    pal.offset(((3_u32 as u32).wrapping_mul((bh as u32))) as isize);
                                let mut edx: u32 = 0_u32;
                                {
                                    let mut dr: i32 = ((((((*entry.offset((0) as isize)) as i32)
                                        - (idealred as i32))
                                        as u8)
                                        as i8)
                                        as i32);
                                    edx = (edx).wrapping_add((((dr) * (dr)) as u32));
                                }
                                {
                                    let mut dg: i32 = ((((((*entry.offset((1) as isize)) as i32)
                                        - (idealgreen as i32))
                                        as u8)
                                        as i8)
                                        as i32);
                                    edx = (edx).wrapping_add((((dg) * (dg)) as u32));
                                }
                                {
                                    let mut db: i32 = ((((((*entry.offset((2) as isize)) as i32)
                                        - (idealblue as i32))
                                        as u8)
                                        as i8)
                                        as i32);
                                    edx = (edx).wrapping_add((((db) * (db)) as u32));
                                }
                                if ((edx) == (0_u32)) {
                                    matchcolor = (bh as u8);
                                    break 'loop_;
                                }
                                if !((edx) > (matchvalue as u32)) {
                                    matchvalue = (edx as i32);
                                    matchcolor = (bh as u8);
                                }
                            }
                            bh.postfix_inc();
                        }
                    }
                    (*outp.postfix_inc()) = matchcolor;
                }
                idx.postfix_inc();
            }
        }
        return (dest as *mut ::libc::c_void);
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut CurrentPalette_13: std::cell::LazyCell<[u8; 768]> =
    std::cell::LazyCell::new(|| unsafe {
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
    });
pub static mut PaletteTable_14: std::cell::LazyCell<[u8; 1024]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 1024] });
pub unsafe fn Set_Palette_Range_48(mut palette: *mut ::libc::c_void) {
    {
        let mut __tmp_23 = { (palette).cast_const() };
        if 768_usize != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_23,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_13)).as_mut_ptr()
                    as *mut ::libc::c_void),
                768_usize,
            )
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_13)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (unsafe { Set_DD_Palette_49(palette) });
}
pub unsafe fn Bump_Color_50(mut pal: *mut ::libc::c_void, mut color: i32, mut desired: i32) -> i32 {
    let mut short_color: i16 = (color as i16);
    let mut short_desired: i16 = (desired as i16);
    let mut changed: bool = false;
    {
        let mut palb: *mut u8 = (pal as *mut u8);
        let mut cur: *mut u8 =
            palb.offset(((3_u32 as u32).wrapping_mul(((short_color as u16) as u32))) as isize);
        let mut tgt: *mut u8 =
            palb.offset(((3_u32 as u32).wrapping_mul(((short_desired as u16) as u32))) as isize);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) != (3)) {
                'for_body: {
                    let mut al: u8 = (*tgt.offset((i) as isize));
                    let mut diff: u8 = (((al as i32) - ((*cur.offset((i) as isize)) as i32)) as u8);
                    if ((diff as i32) == (0)) {
                        break 'for_body;
                    }
                    changed = true;
                    if ((al as i32) >= ((*cur.offset((i) as isize)) as i32)) {
                        (*cur.offset((i) as isize)) =
                            ((((*cur.offset((i) as isize)) as i32) + (1)) as u8);
                    } else {
                        (*cur.offset((i) as isize)) =
                            ((((*cur.offset((i) as isize)) as i32) - (1)) as u8);
                    }
                }
                i.postfix_inc();
            }
        }
        return if changed { 1 } else { 0 };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Buffer_Put_Pixel_51(
    mut this_object: *mut ::libc::c_void,
    mut x_pixel: i32,
    mut y_pixel: i32,
    mut color: u8,
) {
    {
        let mut vp: *mut GraphicViewPortClass = (this_object as *mut GraphicViewPortClass);
        let mut base: *mut u8 = ((((*vp).Offset as u32) as usize) as *mut u8);
        if ((x_pixel as u32) >= ((*vp).Width as u32)) {
            return;
        }
        if ((y_pixel as u32) >= ((*vp).Height as u32)) {
            return;
        }
        let mut bpr: u32 = (((((*vp).Width) + ((*vp).XAdd)) + ((*vp).Pitch)) as u32);
        let mut p: *mut u8 = base
            .offset((x_pixel as i64) as isize)
            .offset(((y_pixel as i64) * (bpr as i64)) as isize);
        (*p) = color;
    }
}
pub unsafe fn Clip_Rect_52(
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
        let mut x1: i32 = (((x0 as u32).wrapping_add(((*w) as u32))) as i32);
        let mut y1: i32 = (((y0 as u32).wrapping_add(((*h) as u32))) as i32);
        let mut code0: u32 = 0_u32;
        let mut code1: u32 = 0_u32;
        code0 = (((((x0) >> (31)) & (1)) * (8)) as u32);
        code0 |= (((((((x0 as u32).wrapping_sub((((width) + (1)) as u32))) as i32) >> (31)) & (1))
            * (4)) as u32);
        code0 |= (((((y0) >> (31)) & (1)) * (2)) as u32);
        code0 |= ((((((y0 as u32).wrapping_sub((((height) + (1)) as u32))) as i32) >> (31)) & (1))
            as u32);
        code0 ^= 5_u32;
        code1 = (((((x1) >> (31)) & (1)) * (8)) as u32);
        code1 |= (((((((x1 as u32).wrapping_sub((((width) + (1)) as u32))) as i32) >> (31)) & (1))
            * (4)) as u32);
        code1 |= (((((y1) >> (31)) & (1)) * (2)) as u32);
        code1 |= ((((((y1 as u32).wrapping_sub((((height) + (1)) as u32))) as i32) >> (31)) & (1))
            as u32);
        code1 ^= 5_u32;
        if (((code0) & (code1)) != (0_u32)) {
            return -1_i32;
        }
        if (((code0) | (code1)) == (0_u32)) {
            return 0;
        }
        if (((code0) & (8_u32)) != (0_u32)) {
            (*w) = ((((*w) as u32).wrapping_add((x0 as u32))) as i32);
            (*x) = 0;
        }
        if (((code0) & (2_u32)) != (0_u32)) {
            (*h) = ((((*h) as u32).wrapping_add((y0 as u32))) as i32);
            (*y) = 0;
        }
        if (((code1) & (4_u32)) != (0_u32)) {
            (*w) = ((width) - (*x));
            if !((*w) > (0)) {
                return -1_i32;
            }
        }
        if (((code1) & (1_u32)) != (0_u32)) {
            (*h) = ((height) - (*y));
            if !((*h) > (0)) {
                return -1_i32;
            }
        }
        return 1;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Confine_Rect_53(
    mut x: *mut i32,
    mut y: *mut i32,
    mut w: i32,
    mut h: i32,
    mut width: i32,
    mut height: i32,
) -> i32 {
    {
        let mut eax_ret: i32 = 0;
        {
            let mut esi: i32 = -(*x);
            let mut edi: i32 = (((((w as u32).wrapping_add(((*x) as u32)))
                .wrapping_sub((width as u32)))
            .wrapping_sub((1_u32 as u32))) as i32);
            if (((esi) & (edi)) >= (0)) {
                eax_ret = 1;
                if ((esi) >= (0)) {
                    (*x) = 0;
                } else {
                    edi += 1;
                    (*x) = ((*x) - (edi));
                }
            }
        }
        {
            let mut esi: i32 = -(*y);
            let mut edi: i32 = (((((h as u32).wrapping_add(((*y) as u32)))
                .wrapping_sub((height as u32)))
            .wrapping_sub((1_u32 as u32))) as i32);
            if (((esi) & (edi)) >= (0)) {
                eax_ret = 1;
                if ((esi) >= (0)) {
                    (*y) = 0;
                } else {
                    edi += 1;
                    (*y) = ((*y) - (edi));
                }
            }
        }
        return eax_ret;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn LCW_Uncompress_54(
    mut source: *mut ::libc::c_void,
    mut dest: *mut ::libc::c_void,
    mut length_: u32,
) -> u32 {
    let mut a1stdest: u32 = 0_u32;
    let mut maxlen: u32 = 0_u32;
    let mut lastbyte: u32 = 0_u32;
    {
        let mut dst: *mut u8 = (dest as *mut u8);
        let mut dst_start: *mut u8 = dst;
        let mut srcp: *const u8 = (source as *const u8);
        let mut length32: u32 = (length_ as u32);
        'loop_: while true {
            let mut produced: u32 = ((((dst as usize - dst_start as usize)
                / ::std::mem::size_of::<u8>()) as i64) as u32);
            let mut remaining: u32 = (length32).wrapping_sub(produced);
            if ((remaining) == (0_u32)) {
                break;
            }
            let mut maxlen: u32 = remaining;
            let mut op: u32 = ((*srcp.postfix_inc()) as u32);
            if (((op as i8) as i32) >= (0)) {
                let mut count: u32 =
                    ((op).wrapping_div((16_u32 as u32))).wrapping_add((3_u32 as u32));
                if ((count) > (maxlen)) {
                    count = maxlen;
                }
                let mut off: u32 = (((op) & (15_u32)).wrapping_mul((256_u32 as u32)))
                    .wrapping_add(((*srcp.postfix_inc()) as u32));
                let mut copy_src: *mut u8 = dst.offset(-((off) as isize));
                {
                    let mut i: u32 = 0_u32;
                    'loop_: while ((i) != (count)) {
                        'for_body: {
                            (*dst.postfix_inc()) = (*copy_src.postfix_inc());
                        }
                        i.postfix_inc();
                    }
                }
            } else if (((op) & (64_u32)) == (0_u32)) {
                if ((op) == (128_u32)) {
                    break;
                }
                let mut count: u32 = ((op) & (63_u32));
                if ((count) > (maxlen)) {
                    count = maxlen;
                }
                {
                    let mut i: u32 = 0_u32;
                    'loop_: while ((i) != (count)) {
                        'for_body: {
                            (*dst.postfix_inc()) = (*srcp.postfix_inc());
                        }
                        i.postfix_inc();
                    }
                }
            } else if ((op) == (254_u32)) {
                let mut count: u32 = ((*srcp.offset((0) as isize)) as u32).wrapping_add(
                    ((*srcp.offset((1) as isize)) as u32).wrapping_mul((256_u32 as u32)),
                );
                let mut val: u8 = (*srcp.offset((2) as isize));
                srcp = (srcp).wrapping_add((3 as i32) as usize);
                if ((count) > (maxlen)) {
                    count = maxlen;
                }
                {
                    let mut __tmp_24 = { (dst as *mut ::libc::c_void) };
                    let mut __tmp_25 = { (val as i32) };
                    let byte_0 = __tmp_24 as *mut u8;
                    for offset in 0..(count as usize) {
                        *byte_0.offset(offset as isize) = __tmp_25 as u8;
                    }
                    __tmp_24
                };
                dst = (dst).wrapping_add(count as usize);
            } else {
                let mut count: u32 = 0_u32;
                let mut off: u32 = 0_u32;
                if ((op) == (255_u32)) {
                    count = ((*srcp.offset((0) as isize)) as u32).wrapping_add(
                        ((*srcp.offset((1) as isize)) as u32).wrapping_mul((256_u32 as u32)),
                    );
                    off = ((*srcp.offset((2) as isize)) as u32).wrapping_add(
                        ((*srcp.offset((3) as isize)) as u32).wrapping_mul((256_u32 as u32)),
                    );
                    srcp = (srcp).wrapping_add((4 as i32) as usize);
                } else {
                    count = ((op) & (63_u32)).wrapping_add((3_u32 as u32));
                    off = ((*srcp.offset((0) as isize)) as u32).wrapping_add(
                        ((*srcp.offset((1) as isize)) as u32).wrapping_mul((256_u32 as u32)),
                    );
                    srcp = (srcp).wrapping_add((2 as i32) as usize);
                }
                if ((count) > (maxlen)) {
                    count = maxlen;
                }
                let mut copy_src: *mut u8 = dst_start.offset((off) as isize);
                {
                    let mut i: u32 = 0_u32;
                    'loop_: while ((i) != (count)) {
                        'for_body: {
                            (*dst.postfix_inc()) = (*copy_src.postfix_inc());
                        }
                        i.postfix_inc();
                    }
                }
            };
        }
        return (((((dst as usize - dst_start as usize) / ::std::mem::size_of::<u8>()) as i64)
            as u32) as u32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Buffer_To_Page_55(
    mut x_pixel: i32,
    mut y_pixel: i32,
    mut pixel_width: i32,
    mut pixel_height: i32,
    mut src: *mut ::libc::c_void,
    mut dest: *mut ::libc::c_void,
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
                        let mut __tmp_26 = { (dptr as *mut ::libc::c_void) };
                        let mut __tmp_27 = { (sptr as *const ::libc::c_void) };
                        let mut __tmp_28 = { (width as usize) };
                        if __tmp_28 != 0 {
                            ::std::ptr::copy_nonoverlapping(__tmp_27, __tmp_26, __tmp_28)
                        }
                        __tmp_26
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
pub unsafe fn Buffer_Get_Pixel_56(
    mut this_object: *mut ::libc::c_void,
    mut x_pixel: i32,
    mut y_pixel: i32,
) -> i32 {
    {
        let mut vp: *mut GraphicViewPortClass = (this_object as *mut GraphicViewPortClass);
        let mut base: *mut u8 = ((((*vp).Offset as u32) as usize) as *mut u8);
        let mut eax: u32 = (x_pixel as u32);
        if ((eax) >= ((*vp).Width as u32)) {
            return (eax as i32);
        }
        eax = (y_pixel as u32);
        if ((eax) >= ((*vp).Height as u32)) {
            return (eax as i32);
        }
        let mut bpr: u32 = (((((*vp).Width) + ((*vp).XAdd)) + ((*vp).Pitch)) as u32);
        let mut p: *mut u8 = base
            .offset(((eax).wrapping_mul(bpr)) as isize)
            .offset((x_pixel as u32) as isize);
        return ((*p) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct GraphicBufferClass;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const CachedIcons_2);
    std::cell::LazyCell::force(&*&raw const IconSetList_3);
    std::cell::LazyCell::force(&*&raw const IconCacheLookup_4);
    std::cell::LazyCell::force(&*&raw const CachedIconsDrawn_5);
    std::cell::LazyCell::force(&*&raw const UnCachedIconsDrawn_6);
    std::cell::LazyCell::force(&*&raw const CacheMemoryExhausted_7);
    std::cell::LazyCell::force(&*&raw const LastIconset_33);
    std::cell::LazyCell::force(&*&raw const StampPtr_34);
    std::cell::LazyCell::force(&*&raw const IsTrans_35);
    std::cell::LazyCell::force(&*&raw const MapPtr_8);
    std::cell::LazyCell::force(&*&raw const IconWidth_9);
    std::cell::LazyCell::force(&*&raw const IconHeight_10);
    std::cell::LazyCell::force(&*&raw const IconSize_11);
    std::cell::LazyCell::force(&*&raw const IconCount_12);
    std::cell::LazyCell::force(&*&raw const cnc_delta_dst_41);
    std::cell::LazyCell::force(&*&raw const cnc_delta_src_42);
    std::cell::LazyCell::force(&*&raw const cnc_delta_width_43);
    std::cell::LazyCell::force(&*&raw const CurrentPalette_13);
    std::cell::LazyCell::force(&*&raw const PaletteTable_14);
}
