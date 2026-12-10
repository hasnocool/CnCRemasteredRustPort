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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct Shape_Type {
    pub ShapeType: u16,
    pub Height: u8,
    pub Width: u16,
    pub OriginalHeight: u8,
    pub ShapeSize: u16,
    pub DataLength: u16,
    pub Colortable: [u8; 16],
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
)]
pub struct ShapeBlock_Type {
    pub NumShapes: u16,
    pub Offsets: [i32; 0],
}
impl Default for ShapeBlock_Type {
    fn default() -> Self {
        unsafe {
            ShapeBlock_Type {
                NumShapes: 0_u16,
                Offsets: [],
            }
        }
    }
}
pub unsafe fn Get_Shape_Size_0(mut shape: *const ::libc::c_void) -> i32 {
    let mut shp: *mut Shape_Type = (shape as *mut Shape_Type);
    if !(!(shape).is_null()) {
        return (0);
    }
    return (((*shp).ShapeSize) as i32);
}
pub unsafe fn Get_Shape_Uncomp_Size_1(mut shape: *const ::libc::c_void) -> i32 {
    let mut shp: *mut Shape_Type = (shape as *mut Shape_Type);
    return (((*shp).DataLength) as i32);
}
pub unsafe fn Get_Shape_Data_2(mut shape: *const ::libc::c_void, mut data: u16) -> u16 {
    let mut word_ptr: *mut u16 = (shape as *mut u16);
    let mut retval: u16 = 0_u16;
    retval = (*(word_ptr.offset(-(((data as i32) + (1)) as isize))));
    return (retval);
}
pub unsafe fn Extract_Shape_Count_3(mut buffer: *const ::libc::c_void) -> i32 {
    let mut block: *mut ShapeBlock_Type = (buffer as *mut ShapeBlock_Type);
    return (((*block).NumShapes) as i32);
}
pub unsafe fn Extract_Shape_4(
    mut buffer: *const ::libc::c_void,
    mut shape: i32,
) -> *mut ::libc::c_void {
    let mut block: *mut ShapeBlock_Type = (buffer as *mut ShapeBlock_Type);
    let mut offset: i32 = 0_i32;
    let mut bytebuf: *mut libc::c_char = (buffer as *mut libc::c_char);
    if ((!(!(buffer).is_null())) || ((shape) < (0))) || ((shape) >= ((*block).NumShapes as i32)) {
        return std::ptr::null_mut();
    }
    offset = (*(*block).Offsets.as_mut_ptr().add((shape) as usize));
    return ((bytebuf.offset((2) as isize).offset((offset) as isize)) as *mut ::libc::c_void);
}
pub unsafe fn Get_Shape_Width_5(mut shape: *const ::libc::c_void) -> i32 {
    let mut shp: *mut Shape_Type = (shape as *mut Shape_Type);
    return (((*shp).Width) as i32);
}
pub unsafe fn Get_Shape_Height_6(mut shape: *const ::libc::c_void) -> i32 {
    let mut shp: *mut Shape_Type = (shape as *mut Shape_Type);
    return (((*shp).Height) as i32);
}
pub unsafe fn Set_Shape_Height_7(mut shape: *const ::libc::c_void, mut newheight: u16) -> i32 {
    let mut shp: *mut Shape_Type = (shape as *mut Shape_Type);
    let mut oldheight: u16 = 0_u16;
    oldheight = ((*shp).Height as u16);
    (*shp).Height = (newheight as u8);
    return ((oldheight) as i32);
}
pub unsafe fn Restore_Shape_Height_8(mut shape: *mut ::libc::c_void) -> i32 {
    let mut shp: *mut Shape_Type = (shape as *mut Shape_Type);
    let mut oldheight: u16 = 0_u16;
    oldheight = ((*shp).Height as u16);
    (*shp).Height = (*shp).OriginalHeight;
    return ((oldheight) as i32);
}
pub unsafe fn Get_Shape_Original_Height_9(mut shape: *const ::libc::c_void) -> i32 {
    let mut shp: *mut Shape_Type = (shape as *mut Shape_Type);
    return (((*shp).OriginalHeight) as i32);
}
pub unsafe fn __cpp2rust_init_globals() {}
