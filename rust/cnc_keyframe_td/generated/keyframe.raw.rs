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
pub type KeyFrameType = u32;
pub const KeyFrameType_KF_NUMBER: KeyFrameType = 8;
pub const KeyFrameType_KF_UNCOMP: KeyFrameType = 16;
pub const KeyFrameType_KF_DELTA: KeyFrameType = 32;
pub const KeyFrameType_KF_KEYDELTA: KeyFrameType = 64;
pub const KeyFrameType_KF_KEYFRAME: KeyFrameType = 128;
pub const KeyFrameType_KF_MASK: KeyFrameType = 240;
pub unsafe fn Add_Long_To_Pointer_0(
    mut ptr: *const ::libc::c_void,
    mut size: i32,
) -> *mut ::libc::c_void {
    return (((ptr as *const libc::c_char).offset((size) as isize)) as *mut ::libc::c_void);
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
pub struct _MEMORYSTATUS {
    pub dwLength: u32,
    pub dwMemoryLoad: u32,
    pub dwTotalPhys: usize,
    pub dwAvailPhys: usize,
    pub dwTotalPageFile: usize,
    pub dwAvailPageFile: usize,
    pub dwTotalVirtual: usize,
    pub dwAvailVirtual: usize,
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
pub struct KeyFrameHeaderType {
    pub frames: u16,
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
    pub largest_frame_size: u16,
    pub flags: i16,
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
pub struct tShapeHeaderType {
    pub draw_flags: u32,
    pub shape_data: *mut libc::c_char,
    pub shape_buffer: i32,
}
pub static mut BigShapeBufferLength_3: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((12000) * (1024)) as u32) });
pub static mut TheaterShapeBufferLength_4: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1000) * (1024)) as u32) });
pub static mut BigShapeBufferStart_6: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut TheaterShapeBufferStart_7: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut UseBigShapeBuffer_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut IsTheaterShape_8: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut BigShapeBufferPtr_9: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut TotalBigShapes_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ReallocShapeBufferFlag_11: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut OriginalUseBigShapeBuffer_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut TheaterShapeBufferPtr_13: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut TotalTheaterShapes_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut KeyFrameSlots_15: std::cell::LazyCell<[*mut *mut libc::c_char; 1500]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 1500] });
pub static mut TotalSlotsUsed_16: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TheaterSlotsUsed_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1000 });
pub static mut Length_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn Get_Shape_Header_Data_19(mut ptr: *mut ::libc::c_void) -> *mut ::libc::c_void {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut UseBigShapeBuffer_5)) != 0) {
        let mut header: *mut tShapeHeaderType = (ptr as *mut tShapeHeaderType);
        return (((*header).shape_data.offset(
            ((if ((*header).shape_buffer != 0) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferStart_7))
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferStart_6))
            }) as i32) as isize,
        )) as *mut ::libc::c_void);
    } else {
        return (ptr);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn Get_Last_Frame_Length_20() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut Length_18));
}
pub unsafe fn Reset_Theater_Shapes_21() {
    {
        let mut i: i32 = 1000;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterSlotsUsed_17)))
        {
            'for_body: {
                {
                    let __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyFrameSlots_15))
                        [(i) as usize];
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<*mut libc::c_char>(),
                        )))
                    }
                };
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferPtr_13)) =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferStart_7));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalTheaterShapes_14)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterSlotsUsed_17)) = 1000;
}
pub unsafe fn Reallocate_Big_Shape_Buffer_22() {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ReallocShapeBufferFlag_11)) != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferLength_3)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferLength_3))
                .wrapping_add((((200) * (1024)) as u32));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9)).wrapping_sub(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferStart_6)) as u32)
                    as usize,
            );
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Error_1)) = None;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferStart_6)) = ((unsafe {
            Resize_Alloc_23(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferStart_6))
                    as *mut ::libc::c_void),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferLength_3)),
            )
        })
            as *mut libc::c_char);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Memory_Error_1)) =
            (Some(Memory_Error_Handler_24));
        if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferStart_6)).is_null()) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UseBigShapeBuffer_5)) = (false as i32);
            return;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9)) =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9)).wrapping_add(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferStart_6)) as u32)
                    as usize,
            );
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ReallocShapeBufferFlag_11)) = 0;
    }
}
pub unsafe fn Check_Use_Compressed_Shapes_25() {
    let mut mem_info: _MEMORYSTATUS = <_MEMORYSTATUS>::default();
    mem_info.dwLength = (::std::mem::size_of::<_MEMORYSTATUS>() as u32);
    (unsafe { GlobalMemoryStatus_26((&mut mem_info as *mut _MEMORYSTATUS)) });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UseBigShapeBuffer_5)) =
        if ((mem_info.dwTotalPhys) > ((((16) * (1024)) * (1024)) as usize)) {
            1
        } else {
            0
        };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalUseBigShapeBuffer_12)) =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut UseBigShapeBuffer_5)) != 0);
}
pub unsafe fn Disable_Uncompressed_Shapes_27() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UseBigShapeBuffer_5)) = (false as i32);
}
pub unsafe fn Enable_Uncompressed_Shapes_28() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UseBigShapeBuffer_5)) =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalUseBigShapeBuffer_12)) as i32);
}
pub unsafe fn Build_Frame_29(
    mut dataptr: *const ::libc::c_void,
    mut framenumber: u16,
    mut buffptr: *mut ::libc::c_void,
) -> u32 {
    let mut ptr: *mut libc::c_char = std::ptr::null_mut();
    let mut offcurr: u32 = 0_u32;
    let mut offdiff: u32 = 0_u32;
    let mut offset: [u32; 7] = [0_u32; 7];
    let mut keyfr: *mut KeyFrameHeaderType = std::ptr::null_mut();
    let mut buffsize: u16 = 0_u16;
    let mut currframe: u16 = 0_u16;
    let mut subframe: u16 = 0_u16;
    let mut length: u32 = 0_u32;
    let mut frameflags: libc::c_char = (0 as libc::c_char);
    let mut return_value: u32 = 0_u32;
    let mut temp_shape_ptr: *mut libc::c_char = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Length_18)) = 0;
    if (!(!(dataptr).is_null())) || (!(!(buffptr).is_null())) {
        return ((0) as u32);
    }
    keyfr = (dataptr as *mut KeyFrameHeaderType);
    if ((framenumber as i32) >= ((*keyfr).frames as i32)) {
        return ((0) as u32);
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut UseBigShapeBuffer_5)) != 0) {
        if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferStart_6)).is_null()) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferStart_6)) = ((unsafe {
                Alloc_30(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferLength_3)),
                    0,
                )
            })
                as *mut libc::c_char);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferStart_6));
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferStart_7)) = ((unsafe {
                Alloc_30(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferLength_4)),
                    0,
                )
            })
                as *mut libc::c_char);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferPtr_13)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferStart_7));
        };
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_2)) & (255)) == (0)) {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut show_info_31)) {
                let mut debugstr: [libc::c_char; 128] = [(0 as libc::c_char); 128];
                (unsafe {
                    sprintf_32(
                        debugstr.as_mut_ptr(),
                        c"C&C95 - Big shape buffer is now %d Kb.\n".as_ptr(),
                        Box::new([((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut BigShapeBufferLength_3,
                        ))
                        .wrapping_div(1024_u32))
                        .into()]),
                    )
                });
                (unsafe { CCDebugString_33(debugstr.as_mut_ptr()) });
                (unsafe {
                    sprintf_32(
                        debugstr.as_mut_ptr(),
                        c"C&C95 - %d Kb Used in big shape buffer.\n".as_ptr(),
                        Box::new([((((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut BigShapeBufferPtr_9,
                        )) as u32)
                            .wrapping_sub(
                                ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut BigShapeBufferStart_6,
                                )) as u32),
                            ))
                        .wrapping_div(1024_u32))
                        .into()]),
                    )
                });
                (unsafe { CCDebugString_33(debugstr.as_mut_ptr()) });
                (unsafe {
                    sprintf_32(
                        debugstr.as_mut_ptr(),
                        c"C&C95 - %d Kb Used in theater shape buffer.\n".as_ptr(),
                        Box::new([((((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut TheaterShapeBufferPtr_13,
                        )) as u32)
                            .wrapping_sub(
                                ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TheaterShapeBufferStart_7,
                                )) as u32),
                            ))
                        .wrapping_div(1024_u32))
                        .into()]),
                    )
                });
                (unsafe { CCDebugString_33(debugstr.as_mut_ptr()) });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut show_info_31)) = false;
            }
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut show_info_31)) = true;
        }
        if (((((*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferStart_6)) as u32)
            .wrapping_add(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferLength_3)),
            ))
        .wrapping_sub(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9)) as u32),
        )) < (((128) * (1024)) as u32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ReallocShapeBufferFlag_11)) = 1;
        }
        if (((*keyfr).x as i32) != (56789)) {
            (*keyfr).x = 56789_u16;
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_8)) {
                (*keyfr).y =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterSlotsUsed_17)) as u16);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterSlotsUsed_17)).postfix_inc();
            } else {
                (*keyfr).y =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut TotalSlotsUsed_16)) as u16);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalSlotsUsed_16)).postfix_inc();
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyFrameSlots_15))
                [((*keyfr).y) as usize] = Box::leak(
                (0..((*keyfr).frames as usize))
                    .map(|_| std::ptr::null_mut())
                    .collect::<Box<[*mut libc::c_char]>>(),
            );
            {
                let mut __tmp_0 = {
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut KeyFrameSlots_15))
                        [((*keyfr).y) as usize] as *mut ::libc::c_void)
                };
                let byte_0 = __tmp_0 as *mut u8;
                for offset in 0..((((*keyfr).frames as i32) * (4)) as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_0
            };
        }
        if !(*((*std::cell::LazyCell::force_mut(&mut *&raw mut KeyFrameSlots_15))
            [((*keyfr).y) as usize]
            .offset((framenumber as i32) as isize)))
        .is_null()
        {
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_8)) {
                return ( ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferStart_7)) as u32 ) ) . wrapping_add ( ( ( * ( (*std::cell::LazyCell::force_mut(&mut *&raw mut KeyFrameSlots_15)) [ ( ( * keyfr ) . y ) as usize ] . offset ( ( ( framenumber as i32 ) ) as isize ) ) ) as u32 ) ) ) ;
            } else {
                return (((*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferStart_6))
                    as u32)
                    .wrapping_add(
                        ((*((*std::cell::LazyCell::force_mut(&mut *&raw mut KeyFrameSlots_15))
                            [((*keyfr).y) as usize]
                            .offset((framenumber as i32) as isize)))
                            as u32),
                    ));
            }
        }
    }
    buffsize = ((((*keyfr).width as i32) * ((*keyfr).height as i32)) as u16);
    ptr = ((unsafe {
        Add_Long_To_Pointer_0(
            dataptr,
            (((((framenumber as u32) << (3)) as usize)
                .wrapping_add((::std::mem::size_of::<KeyFrameHeaderType>() as usize)))
                as i32),
        )
    }) as *mut libc::c_char);
    (unsafe {
        Mem_Copy_34(
            (ptr as *const ::libc::c_void),
            ((&mut offset[(0) as usize] as *mut u32) as *mut ::libc::c_void),
            12_u32,
        )
    });
    frameflags = (((offset[(0) as usize]) >> (24)) as libc::c_char);
    if (((frameflags as i32) & (KeyFrameType_KF_KEYFRAME as i32)) != 0) {
        ptr = ((unsafe {
            Add_Long_To_Pointer_0(
                dataptr,
                (((offset[(0) as usize] as i64) & (16777215_i64)) as i32),
            )
        }) as *mut libc::c_char);
        if ((((*keyfr).flags as i32) & (1)) != 0) {
            ptr = ((unsafe { Add_Long_To_Pointer_0((ptr as *const ::libc::c_void), 768_i32) })
                as *mut libc::c_char);
        }
        length = (unsafe {
            LCW_Uncompress_35((ptr as *mut ::libc::c_void), buffptr, (buffsize as u32))
        });
    } else {
        if (((frameflags as i32) & (KeyFrameType_KF_DELTA as i32)) != 0) {
            currframe = (offset[(1) as usize] as u16);
            ptr = ((unsafe {
                Add_Long_To_Pointer_0(
                    dataptr,
                    (((((currframe as u32) << (3)) as usize)
                        .wrapping_add((::std::mem::size_of::<KeyFrameHeaderType>() as usize)))
                        as i32),
                )
            }) as *mut libc::c_char);
            (unsafe {
                Mem_Copy_34(
                    (ptr as *const ::libc::c_void),
                    ((&mut offset[(0) as usize] as *mut u32) as *mut ::libc::c_void),
                    ((((7_usize).wrapping_mul((::std::mem::size_of::<u32>() as usize))) as i32)
                        as u32),
                )
            });
        }
        offcurr = (((offset[(1) as usize] as i64) & (16777215_i64)) as u32);
        offdiff = ((((offset[(0) as usize] as i64) & (16777215_i64)) - (offcurr as i64)) as u32);
        ptr = ((unsafe { Add_Long_To_Pointer_0(dataptr, (offcurr as i32)) }) as *mut libc::c_char);
        if ((((*keyfr).flags as i32) & (1)) != 0) {
            ptr = ((unsafe { Add_Long_To_Pointer_0((ptr as *const ::libc::c_void), 768_i32) })
                as *mut libc::c_char);
        }
        length = (unsafe {
            LCW_Uncompress_35((ptr as *mut ::libc::c_void), buffptr, (buffsize as u32))
        });
        if ((length) > (buffsize as u32)) {
            return ((0) as u32);
        }
        length = (buffsize as u32);
        (unsafe {
            Apply_XOR_Delta_36(
                ((buffptr) as *mut libc::c_char),
                ((unsafe {
                    Add_Long_To_Pointer_0((ptr as *const ::libc::c_void), (offdiff as i32))
                }) as *mut libc::c_char),
            )
        });
        if (((frameflags as i32) & (KeyFrameType_KF_DELTA as i32)) != 0) {
            currframe.postfix_inc();
            subframe = 2_u16;
            'loop_: while ((currframe as i32) <= (framenumber as i32)) {
                offdiff = ((((offset[(subframe) as usize] as i64) & (16777215_i64))
                    - (offcurr as i64)) as u32);
                length = (buffsize as u32);
                (unsafe {
                    Apply_XOR_Delta_36(
                        ((buffptr) as *mut libc::c_char),
                        ((unsafe {
                            Add_Long_To_Pointer_0((ptr as *const ::libc::c_void), (offdiff as i32))
                        }) as *mut libc::c_char),
                    )
                });
                currframe.postfix_inc();
                subframe = ((subframe as i32) + 2) as u16;
                if ((subframe as i32) >= ((7) - (1)))
                    && ((currframe as i32) <= (framenumber as i32))
                {
                    (unsafe {
                        Mem_Copy_34(
                            (unsafe {
                                Add_Long_To_Pointer_0(
                                    dataptr,
                                    (((((currframe as u32) << (3)) as usize).wrapping_add(
                                        (::std::mem::size_of::<KeyFrameHeaderType>() as usize),
                                    )) as i32),
                                )
                            })
                            .cast_const(),
                            ((&mut offset[(0) as usize] as *mut u32) as *mut ::libc::c_void),
                            ((((7_usize).wrapping_mul((::std::mem::size_of::<u32>() as usize)))
                                as i32) as u32),
                        )
                    });
                    subframe = 0_u16;
                }
            }
        }
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut UseBigShapeBuffer_5)) != 0) {
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_8)) {
            return_value =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferPtr_13)) as u32)
                    .clone();
            temp_shape_ptr =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferPtr_13))
                    .offset(((*keyfr).height as i32) as isize)
                    .offset((::std::mem::size_of::<tShapeHeaderType>()) as isize);
            if (((3_u32) & (temp_shape_ptr as u32)) != 0) {
                temp_shape_ptr = ((((temp_shape_ptr.offset((3) as isize)) as u32)
                    & (4294967292_u32)) as *mut libc::c_char);
            }
            {
                let mut __tmp_1 = { (temp_shape_ptr as *mut ::libc::c_void) };
                let mut __tmp_2 = { (buffptr).cast_const() };
                let mut __tmp_3 = { (length as usize) };
                if __tmp_3 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_2, __tmp_1, __tmp_3)
                }
                __tmp_1
            };
            (*((*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferPtr_13))
                as *mut tShapeHeaderType))
                .draw_flags = (-1_i32 as u32);
            (*((*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferPtr_13))
                as *mut tShapeHeaderType))
                .shape_data = temp_shape_ptr.offset(
                -(((*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferStart_7))
                    as u32) as isize),
            );
            (*((*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferPtr_13))
                as *mut tShapeHeaderType))
                .shape_buffer = 1;
            (*((*std::cell::LazyCell::force_mut(&mut *&raw mut KeyFrameSlots_15))
                [((*keyfr).y) as usize]
                .offset((framenumber as i32) as isize))) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferPtr_13)).offset(
                    -(((*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferStart_7))
                        as u32) as isize),
                );
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferPtr_13)) =
                (((length).wrapping_add((temp_shape_ptr as u32))) as *mut libc::c_char);
            if (((3_u32)
                & ((*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferPtr_13))
                    as u32))
                != 0)
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferPtr_13)) =
                    (((((*std::cell::LazyCell::force_mut(&mut *&raw mut TheaterShapeBufferPtr_13))
                        .offset((3) as isize)) as u32)
                        & (4294967292_u32)) as *mut libc::c_char);
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Length_18)) = (length as i32);
            return (return_value);
        } else {
            return_value = ((*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9))
                as u32)
                .clone();
            temp_shape_ptr = (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9))
                .offset(((*keyfr).height as i32) as isize)
                .offset((::std::mem::size_of::<tShapeHeaderType>()) as isize);
            if (((3_u32) & (temp_shape_ptr as u32)) != 0) {
                temp_shape_ptr = ((((temp_shape_ptr.offset((3) as isize)) as u32)
                    & (4294967292_u32)) as *mut libc::c_char);
            }
            {
                let mut __tmp_4 = { (temp_shape_ptr as *mut ::libc::c_void) };
                let mut __tmp_5 = { (buffptr).cast_const() };
                let mut __tmp_6 = { (length as usize) };
                if __tmp_6 != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, __tmp_6)
                }
                __tmp_4
            };
            (*((*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9))
                as *mut tShapeHeaderType))
                .draw_flags = (-1_i32 as u32);
            (*((*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9))
                as *mut tShapeHeaderType))
                .shape_data = temp_shape_ptr.offset(
                -(((*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferStart_6)) as u32)
                    as isize),
            );
            (*((*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9))
                as *mut tShapeHeaderType))
                .shape_buffer = 0;
            (*((*std::cell::LazyCell::force_mut(&mut *&raw mut KeyFrameSlots_15))
                [((*keyfr).y) as usize]
                .offset((framenumber as i32) as isize))) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9)).offset(
                    -(((*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferStart_6))
                        as u32) as isize),
                );
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9)) =
                (((length).wrapping_add((temp_shape_ptr as u32))) as *mut libc::c_char);
            if (((3_u32)
                & ((*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9)) as u32))
                != 0)
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9)) =
                    (((((*std::cell::LazyCell::force_mut(&mut *&raw mut BigShapeBufferPtr_9))
                        .offset((3) as isize)) as u32)
                        & (4294967292_u32)) as *mut libc::c_char);
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Length_18)) = (length as i32);
            return (return_value);
        }
    } else {
        return (buffptr as u32);
    }
    panic!("ub: non-void function does not return a value")
}
static mut show_info_31: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
pub unsafe fn Get_Build_Frame_Count_37(mut dataptr: *const ::libc::c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).frames);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_X_38(mut dataptr: *const ::libc::c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).x);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Y_39(mut dataptr: *const ::libc::c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).y);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Width_40(mut dataptr: *const ::libc::c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).width);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Height_41(mut dataptr: *const ::libc::c_void) -> u16 {
    if !(dataptr).is_null() {
        return ((*(dataptr as *const KeyFrameHeaderType)).height);
    }
    return ((0) as u16);
}
pub unsafe fn Get_Build_Frame_Palette_42(
    mut dataptr: *const ::libc::c_void,
    mut palette: *mut ::libc::c_void,
) -> bool {
    if (!(dataptr).is_null())
        && ((((*(dataptr as *const KeyFrameHeaderType)).flags as i32) & (1)) != 0)
    {
        let mut ptr: *const libc::c_char = ((unsafe {
            let _ptr: *const ::libc::c_void = dataptr;
            let _size: i32 = (((((((::std::mem::size_of::<u32>() as i32) << (1))
                * ((*(dataptr as *mut KeyFrameHeaderType)).frames as i32))
                + (16)) as usize)
                .wrapping_add((::std::mem::size_of::<KeyFrameHeaderType>() as usize)))
                as i32);
            Add_Long_To_Pointer_0(_ptr, _size)
        }) as *const libc::c_char);
        {
            let mut __tmp_7 = { (ptr as *const ::libc::c_void) };
            if 768_usize != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_7, palette, 768_usize)
            }
            palette
        };
        return (true);
    }
    return (false);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const BigShapeBufferLength_3);
    std::cell::LazyCell::force(&*&raw const TheaterShapeBufferLength_4);
    std::cell::LazyCell::force(&*&raw const BigShapeBufferStart_6);
    std::cell::LazyCell::force(&*&raw const TheaterShapeBufferStart_7);
    std::cell::LazyCell::force(&*&raw const UseBigShapeBuffer_5);
    std::cell::LazyCell::force(&*&raw const IsTheaterShape_8);
    std::cell::LazyCell::force(&*&raw const BigShapeBufferPtr_9);
    std::cell::LazyCell::force(&*&raw const TotalBigShapes_10);
    std::cell::LazyCell::force(&*&raw const ReallocShapeBufferFlag_11);
    std::cell::LazyCell::force(&*&raw const OriginalUseBigShapeBuffer_12);
    std::cell::LazyCell::force(&*&raw const TheaterShapeBufferPtr_13);
    std::cell::LazyCell::force(&*&raw const TotalTheaterShapes_14);
    std::cell::LazyCell::force(&*&raw const KeyFrameSlots_15);
    std::cell::LazyCell::force(&*&raw const TotalSlotsUsed_16);
    std::cell::LazyCell::force(&*&raw const TheaterSlotsUsed_17);
    std::cell::LazyCell::force(&*&raw const Length_18);
}
