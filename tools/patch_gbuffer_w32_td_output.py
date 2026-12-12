#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/GBUFFER.CPP (cnc_gbuffer_w32_td).

cpp2rust flattens the multiple inheritance away: the generated
GraphicBufferClass carries only its own fields, so base-class field
accesses in Init/Attach/Lock do not resolve (and would land at wrong
offsets). Restore the shipped layout (GraphicViewPortClass fields, then
BufferClass fields, then own fields -- same offsets as the C++ object).
The default constructors and all destructors are restored from the
shipped bodies (the normaliser drops their trait impls). Base-class
call sites get explicit pointer casts (BufferClass sits at offset 56
in the flattened layout), and the shim tagRECT type the normaliser
drops is defined here. Stable names
for the suffixed free/stub/recorder functions.
"""
import re, sys
from pathlib import Path
NAMES = ("Block_Mouse", "Unblock_Mouse")
OLD_STRUCT = """pub struct GraphicBufferClass {
    pub VideoSurfacePtr: *mut DirectDrawSurfaceStub,
    pub VideoSurfaceDescription: DDSURFACEDESC,
}"""
NEW_STRUCT = """pub struct GraphicBufferClass {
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
}"""
POSTLUDE = '''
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
'''
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert text.count(OLD_STRUCT) == 1, "GraphicBufferClass struct shape"
    text = text.replace(OLD_STRUCT, NEW_STRUCT)
    assert text.count("Set_Logic_Page_69") == 1 and text.count("Set_Logic_Page_70") == 1, "Set_Logic_Page overloads"
    text = text.replace("Set_Logic_Page_69", "Set_Logic_Page_Ptr")
    text = text.replace("Set_Logic_Page_70", "Set_Logic_Page_Ref")
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
    assert "CNC_GBUFFER_W32_TD_Reset" in text, "recorder missing"
    text = re.sub(r"\b(CNC_GBUFFER_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    assert "destroy_gb" not in text, "destroy already present"
    text = re.sub(r"GraphicViewPortClass::([A-Za-z_]+)\(this(?=[,)])", r"GraphicViewPortClass::\1(this as *mut GraphicViewPortClass", text)
    text = re.sub(r"GraphicViewPortClass::([A-Za-z_]+)\(&raw mut \(\*gbuffer\)\)", r"GraphicViewPortClass::\1(&raw mut (*(gbuffer as *mut GraphicViewPortClass)))", text)
    text = re.sub(r"(?<![A-Za-z0-9_])BufferClass::([A-Za-z_]+)\(this(?=[,)])", r"BufferClass::\1((this as *mut u8).add(56) as *mut BufferClass", text)
    assert text.count("((this) != ((*this).GraphicBuff))") == 2, "GraphicBuff comparisons"
    text = text.replace("((this) != ((*this).GraphicBuff))", "((this) != (((*this).GraphicBuff) as *mut GraphicViewPortClass))")
    old_ggb = "((this) == (unsafe { GraphicViewPortClass::Get_Graphic_Buffer(this as *mut GraphicViewPortClass) }))"
    assert text.count(old_ggb) == 2, "Get_Graphic_Buffer comparisons"
    text = text.replace(old_ggb, "((this) == ((unsafe { GraphicViewPortClass::Get_Graphic_Buffer(this as *mut GraphicViewPortClass) }) as *mut GraphicViewPortClass))")
    assert text.count("(*this).Offset = (Default::default() as i32);") == 2, "Offset default assignments"
    text = text.replace("(*this).Offset = (Default::default() as i32);", "(*this).Offset = 0;")
    assert text.count("    pub Offset: i32,\n    pub Width: i32,") == 1, "VP Offset field"
    text = text.replace("    pub Offset: i32,\n    pub Width: i32,", "    pub Offset: i64,\n    pub Width: i32,")
    assert text.count("    pub Pitch: i32,\n    pub GraphicBuff:") == 1, "VP Pitch field"
    text = text.replace("    pub Pitch: i32,\n    pub GraphicBuff:", "    pub Pitch: i64,\n    pub GraphicBuff:")
    assert text.count("    pub Size: i32,\n    pub Allocated: i32,") == 1, "Buffer Size field"
    text = text.replace("    pub Size: i32,\n    pub Allocated: i32,", "    pub Size: i64,\n    pub Allocated: i32,")
    assert text.count("pub unsafe fn Get_Offset(this: *mut Self) -> i32 {") == 1, "Get_Offset sig"
    text = text.replace("pub unsafe fn Get_Offset(this: *mut Self) -> i32 {", "pub unsafe fn Get_Offset(this: *mut Self) -> i64 {")
    assert text.count("pub unsafe fn Get_Pitch(this: *mut Self) -> i32 {") == 1, "Get_Pitch sig"
    text = text.replace("pub unsafe fn Get_Pitch(this: *mut Self) -> i32 {", "pub unsafe fn Get_Pitch(this: *mut Self) -> i64 {")
    assert text.count("pub unsafe fn Get_Size(this: *mut Self) -> i32 {") == 1, "Get_Size sig"
    text = text.replace("pub unsafe fn Get_Size(this: *mut Self) -> i32 {", "pub unsafe fn Get_Size(this: *mut Self) -> i64 {")
    assert text.count("(&raw mut (*this).Offset).write(0_i32);") == 1, "VP Offset write"
    text = text.replace("(&raw mut (*this).Offset).write(0_i32);", "(&raw mut (*this).Offset).write(0_i64);")
    assert text.count("(&raw mut (*this).Pitch).write(0_i32);") == 1, "VP Pitch write"
    text = text.replace("(&raw mut (*this).Pitch).write(0_i32);", "(&raw mut (*this).Pitch).write(0_i64);")
    assert text.count("(&raw mut (*this).Size).write(0_i32);") == 2, "Buffer Size writes"
    text = text.replace("(&raw mut (*this).Size).write(0_i32);", "(&raw mut (*this).Size).write(0_i64);")
    assert text.count("(*this).Size = size;") == 3, "Size assignments"
    text = text.replace("(*this).Size = size;", "(*this).Size = size as i64;")
    assert text.count("(*this).Size = ((w) * (h));") == 1, "Size product"
    text = text.replace("(*this).Size = ((w) * (h));", "(*this).Size = ((w) * (h)) as i64;")
    assert text.count("(*this).Offset = ((*this).Buffer as i32).clone();") == 1, "Offset buffer"
    text = text.replace("(*this).Offset = ((*this).Buffer as i32).clone();", "(*this).Offset = ((*this).Buffer as i64).clone();")
    assert text.count("((*this).VideoSurfaceDescription.lpSurface as u32) as i32") == 1, "Lock Offset"
    text = text.replace("((*this).VideoSurfaceDescription.lpSurface as u32) as i32", "((*this).VideoSurfaceDescription.lpSurface as u64) as i64")
    assert text.count("(*this).Pitch = ((*this).VideoSurfaceDescription.lPitch as i32);") == 1, "Lock Pitch"
    text = text.replace("(*this).Pitch = ((*this).VideoSurfaceDescription.lPitch as i32);", "(*this).Pitch = ((*this).VideoSurfaceDescription.lPitch as i64);")
    assert text.count("(*this).Pitch -= (*this).Width;") == 1, "Pitch subtract"
    text = text.replace("(*this).Pitch -= (*this).Width;", "(*this).Pitch -= (*this).Width as i64;")
    attach_pat = r"\(\*this\)\.Offset = \(\(\(unsafe \{ GraphicViewPortClass::Get_Offset.*?\+ \(x\)\);"
    assert re.search(attach_pat, text, re.S), "Attach Offset calc"
    attach_new = "(*this).Offset = (unsafe { GraphicViewPortClass::Get_Offset(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) }) + (((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) }) as i64) + (unsafe { GraphicViewPortClass::Get_Pitch(&raw mut (*(gbuffer as *mut GraphicViewPortClass))) })) * (y as i64) + (x as i64);"
    text = re.sub(attach_pat, attach_new, text, count=1, flags=re.S)
    text = text.rstrip() + "\n" + POSTLUDE
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
