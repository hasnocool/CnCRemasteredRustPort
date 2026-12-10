#!/usr/bin/env python3
"""Post-cpp2rust fixes for TIBERIANDAWN/WIN32LIB/MOUSEWW.CPP (cnc_mouseww_w32_td).

The normaliser drops the Destructible impl, taking ~WWMouseClass with
it; restore it from the shipped body (note: the shipped destructor does
not free EraseBuffer -- replicated). Stable names for the suffixed free
and stub functions. The shim tagPOINT type is also missing from the
generated crate (normaliser drops it as external); define it here.
Width pin: DWORD callback/timeSetEvent parameters are pinned to uint32_t
in prepare; the restored tagPOINT LONG fields are i32 here. The stub
cursor globals stay i64 (recorder API), cast at the GetCursorPos writes.
"""
import re, sys
from pathlib import Path
NAMES = ("Block_Mouse", "Unblock_Mouse", "Process_Mouse", "Hide_Mouse", "Show_Mouse",
         "Conditional_Hide_Mouse", "Conditional_Show_Mouse", "Get_Mouse_State",
         "Set_Mouse_Cursor", "Get_Mouse_X", "Get_Mouse_Y",
         "InitializeCriticalSection", "DeleteCriticalSection", "EnterCriticalSection",
         "LeaveCriticalSection", "GetCursorPos", "timeBeginPeriod", "timeEndPeriod",
         "timeSetEvent", "timeKillEvent")
POSTLUDE = '''
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagPOINT {
    pub x: i32,
    pub y: i32,
}

impl WWMouseClass {
    pub unsafe fn destroy_mouse(this: *mut Self) {
        (*this).MouseUpdate += 1;
        if !((*this).MouseCursor).is_null() {
            drop(::std::vec::Vec::from_raw_parts(
                (*this).MouseCursor,
                ((*this).MaxWidth * (*this).MaxHeight) as usize,
                ((*this).MaxWidth * (*this).MaxHeight) as usize,
            ));
        }
        if !((*this).MouseBuffer).is_null() {
            drop(::std::vec::Vec::from_raw_parts(
                (*this).MouseBuffer,
                ((*this).MaxWidth * (*this).MaxHeight) as usize,
                ((*this).MaxWidth * (*this).MaxHeight) as usize,
            ));
        }
        if ((*this).TimerHandle != 0) {
            timeKillEvent((*this).TimerHandle);
            (*this).TimerHandle = 0;
        }
        timeEndPeriod((1000_u32).wrapping_div(60));
        DeleteCriticalSection(&raw mut (*this).MouseCriticalSection);
        WWMouseClass::Clear_Cursor_Clip(this);
    }
}
'''
def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    for name in NAMES:
        assert re.search(r"\b%s_\d+\b" % name, text), f"{name} missing"
    assert "CNC_MOUSEWW_W32_TD_Reset" in text, "recorder missing"
    assert "destroy_mouse" not in text, "destroy already present"
    for name in NAMES:
        text = re.sub(r"\b%s_\d+\b" % name, name, text)
    text = re.sub(r"\b(CNC_MOUSEWW_W32_TD_[A-Za-z]+?)_\d+\b", r"\1", text)
    # Pinned tagPOINT is i32; stub cursor globals stay i64 (recorder API).
    for stub, field in (("StubCursorX_1", "x"), ("StubCursorY_2", "y")):
        old = "(*pt).%s = (*%s_get_mut());" % (field, stub)
        assert text.count(old) == 1, f"GetCursorPos {field} cast site missing"
        text = text.replace(old, "(*pt).%s = ((*%s_get_mut()) as i32);" % (field, stub))
    text = text.rstrip() + "\n" + POSTLUDE
    dst.write_text(text)
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
